//! The chunk scanner and the verbalizers.
//!
//! A *numeric chunk* is a maximal run of digits (ASCII or Bengali) where
//! `, . : / - –` may appear between two digits (`1,00,000`, `10:30`,
//! `17/12/2026`, `10-12`). Each chunk is read by the first enabled verbalizer
//! (in [`VerbalizerId::ALL`] order) that matches its shape and the text around
//! it. A chunk glued to an ASCII letter (`MP3`, `H2O`) is left alone, because
//! it is a code or a word, not a number.

use banglakit_core::Locale;
use banglakit_pii::{Detection, PiiKind};

use crate::cardinal::{
    date_day_words, digit_value, digits_words, integer_digits_words, is_digit, is_mark, ordinal,
    push_fraction, to_words, valid_grouping, year_words,
};
use crate::config::{Config, RupeeWord, TimeStyle, VerbalizerId};
use crate::lexicon::{
    AM_PM, ASCII_ORDINAL_SUFFIXES, BENGALI_MONTHS, CLASSIFIERS, CURRENCY_PREFIXES,
    CURRENCY_SUFFIXES, Currency, DAY_SUFFIXES, MONTH_ENDINGS, MONTHS, ORDINAL_SUFFIXES,
    PERIOD_WORDS, SCALE_WORDS, YEAR_WORD_ENDINGS, YEAR_WORDS, hour_word, period_word,
};
use crate::words::Options;

/// Plain (ungrouped) integers longer than this are read digit by digit: they
/// are account numbers, IDs or codes, not amounts.
pub(crate) const MAX_PLAIN_DIGITS: usize = 10;

/// One verbalized span, in char offsets of the scanned text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Found {
    pub(crate) id: VerbalizerId,
    pub(crate) start: usize,
    pub(crate) end: usize,
    pub(crate) spoken: String,
}

/// A span found by `banglakit-pii`: IDs are read digit by digit, e-mail
/// addresses are left unchanged.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Protected {
    pub(crate) start: usize,
    pub(crate) end: usize,
    pub(crate) email: bool,
}

impl Protected {
    pub(crate) fn from_detection(d: &Detection) -> Self {
        Self {
            start: d.char_start,
            end: d.char_end,
            email: d.kind == PiiKind::Email,
        }
    }
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || is_mark(c)
}

fn is_ascii_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

fn is_space(c: char) -> bool {
    c == ' ' || c == '\u{00A0}'
}

fn is_dash(c: char) -> bool {
    c == '-' || c == '\u{2013}'
}

/// The composed nukta letters and their NFC (decomposed) forms.
fn decompose(c: char) -> Option<(char, char)> {
    match c {
        '\u{09DC}' => Some(('\u{09A1}', '\u{09BC}')),
        '\u{09DD}' => Some(('\u{09A2}', '\u{09BC}')),
        '\u{09DF}' => Some(('\u{09AF}', '\u{09BC}')),
        _ => None,
    }
}

/// Appends `word` with a separating space.
fn push(out: &mut String, word: &str) {
    if !out.is_empty() && !word.is_empty() {
        out.push(' ');
    }
    out.push_str(word);
}

/// A number made of one or more digit groups: `1,00,000.50`.
#[derive(Debug, Clone)]
struct Num {
    /// Integer digits, ASCII, grouping commas removed.
    int: String,
    /// Fraction digits, ASCII.
    frac: Option<String>,
    /// Written with grouping commas.
    grouped: bool,
}

impl Num {
    fn plain_int(&self) -> bool {
        !self.grouped && self.frac.is_none()
    }

    fn value(&self) -> Option<u128> {
        self.int.parse().ok()
    }
}

/// One numeric chunk: digit groups (char ranges) and the separators between them.
#[derive(Debug, Clone)]
struct Chunk {
    start: usize,
    end: usize,
    groups: Vec<(usize, usize)>,
    seps: Vec<char>,
}

/// Scanner state for one text.
struct Scan<'a> {
    c: &'a [char],
    locale: Locale,
    cfg: &'a Config,
    o: Options,
    rupee: RupeeWord,
    /// Replacements may not start before this (end of the previous one).
    floor: usize,
    /// Matching may not run past this (start of the next protected span).
    limit: usize,
}

/// Finds every verbalizable span of `chars`, left to right, non-overlapping.
/// `protected` must be sorted by start.
pub(crate) fn find(
    chars: &[char],
    locale: Locale,
    cfg: &Config,
    protected: &[Protected],
) -> Vec<Found> {
    let mut s = Scan {
        c: chars,
        locale,
        cfg,
        o: cfg.numbers,
        rupee: cfg.rupee.unwrap_or(RupeeWord::default_for(locale)),
        floor: 0,
        limit: chars.len(),
    };
    let mut out = Vec::new();
    let mut spans = protected.iter().peekable();
    let mut i = 0;
    while i < chars.len() {
        // Drop spans that start inside text already handled.
        while spans.peek().is_some_and(|p| p.start < i) {
            spans.next();
        }
        if let Some(p) = spans.peek().copied().filter(|p| p.start == i) {
            spans.next();
            let end = p.end.min(chars.len()).max(i + 1);
            if !p.email && cfg.enabled(VerbalizerId::Ids) {
                let text: String = chars.get(i..end).unwrap_or_default().iter().collect();
                out.push(Found {
                    id: VerbalizerId::Ids,
                    start: i,
                    end,
                    spoken: digits_words(&text, locale),
                });
                s.floor = end;
            }
            i = end;
            continue;
        }
        if !chars.get(i).copied().is_some_and(is_digit) {
            i += 1;
            continue;
        }
        s.limit = spans
            .peek()
            .map_or(chars.len(), |p| p.start.min(chars.len()));
        let chunk = s.chunk(i);
        let next = chunk.end.max(i + 1);
        // A number that runs into an e-mail address (`১–০a@b.com`) is left
        // alone: whether the address is found depends on its neighbours, so
        // reading half of the number could change what the next pass finds.
        let next_is_email = spans.peek().is_some_and(|p| p.email);
        let runs_into_span = next_is_email && {
            let limit = std::mem::replace(&mut s.limit, chars.len());
            let full_end = s.chunk(i).end;
            s.limit = limit;
            full_end > limit
        };
        if runs_into_span {
            i = next;
        } else if let Some(mut found) = s.verbalize(&chunk) {
            s.separate(&mut found, out.last().map_or(0, |f: &Found| f.end));
            i = found.end.max(next);
            s.floor = found.end;
            out.push(found);
        } else {
            i = next;
        }
    }
    out
}

impl Scan<'_> {
    fn ch(&self, i: usize) -> Option<char> {
        self.c.get(i).copied()
    }

    fn word_at(&self, i: usize) -> bool {
        self.ch(i).is_some_and(is_word)
    }

    fn ascii_word_at(&self, i: usize) -> bool {
        self.ch(i).is_some_and(is_ascii_word)
    }

    fn text(&self, a: usize, b: usize) -> String {
        self.c.get(a..b).unwrap_or_default().iter().collect()
    }

    /// ASCII digits of a group.
    fn digits(&self, g: (usize, usize)) -> String {
        self.c
            .get(g.0..g.1)
            .unwrap_or_default()
            .iter()
            .filter_map(|c| digit_value(*c))
            .map(|d| char::from(b'0' + d))
            .collect()
    }

    /// If `word` (NFC) is written at `i` (composed or decomposed nukta letters),
    /// the index after it. Never reads at or past `limit`.
    fn match_at(&self, i: usize, word: &str, limit: usize) -> Option<usize> {
        let mut ti = i;
        let mut pending: Option<char> = None;
        for wc in word.chars() {
            let tc = if let Some(p) = pending.take() {
                p
            } else {
                if ti >= limit {
                    return None;
                }
                let c = self.ch(ti)?;
                ti += 1;
                match decompose(c) {
                    Some((a, b)) => {
                        pending = Some(b);
                        a
                    }
                    None => c,
                }
            };
            if tc != wc {
                return None;
            }
        }
        pending.is_none().then_some(ti)
    }

    /// Like `match_at`, ASCII case-insensitive.
    fn match_ci_at(&self, i: usize, word: &str, limit: usize) -> Option<usize> {
        let mut ti = i;
        for wc in word.chars() {
            if ti >= limit || !self.ch(ti)?.eq_ignore_ascii_case(&wc) {
                return None;
            }
            ti += 1;
        }
        Some(ti)
    }

    /// Keeps a spoken form from running into a neighbouring letter: adds one
    /// space after it when a letter follows, and before it when a letter
    /// precedes (`১০০%সবাই` → `একশো শতাংশ সবাই`). Counters (`৫টাও`) read the
    /// glued suffix as part of the word, so they are left as they are.
    fn separate(&self, f: &mut Found, prev_end: usize) {
        if f.id == VerbalizerId::Counter {
            return;
        }
        let word_char = |c: char| is_word(c) && !is_digit(c);
        // A span that ends in a letter consumed a word (`টাকা`, `মিনিট`): what
        // follows is its inflection (`টাকার`), not a new word. The same goes
        // for a classifier or ordinal suffix left unread (`১ম` with ordinals off).
        let ends_in_word = f.end > 0 && self.ch(f.end - 1).is_some_and(word_char);
        let suffix = CLASSIFIERS
            .iter()
            .chain(ORDINAL_SUFFIXES.iter())
            .chain(DAY_SUFFIXES.iter())
            .any(|w| self.match_at(f.end, w, self.limit).is_some());
        let letter = |c: char| c.is_alphabetic() && !is_mark(c);
        if !ends_in_word && !suffix && f.end < self.limit && self.ch(f.end).is_some_and(letter) {
            f.spoken.push(' ');
        }
        if f.start > prev_end && f.start > 0 && self.ch(f.start - 1).is_some_and(word_char) {
            f.spoken.insert(0, ' ');
        }
    }

    /// End of a BD price suffix (`/-`, `/=`) written right after `end`, else `end`.
    fn price_suffix_end(&self, end: usize) -> usize {
        let marked = self.ch(end) == Some('/')
            && matches!(self.ch(end + 1), Some('-' | '='))
            && end + 2 <= self.limit;
        let after = end + 2;
        let ends_here = after >= self.limit
            || !self
                .ch(after)
                .is_some_and(|c| is_word(c) || c == '-' || c == '=');
        if marked && ends_here { after } else { end }
    }

    /// End of `word` written after `end` (one space allowed), else `end`.
    /// An inflection after the word stays outside the span.
    fn word_after(&self, end: usize, word: &str) -> Option<usize> {
        let p = self.skip_one_space(end);
        self.match_at(p, word, self.limit)
    }

    /// `i + 1` if a space is at `i`, else `i`.
    fn skip_one_space(&self, i: usize) -> usize {
        if i < self.limit && self.ch(i).is_some_and(is_space) {
            i + 1
        } else {
            i
        }
    }

    /// Start of the run of word chars (no digits) ending at `end`.
    fn letters_start_before(&self, end: usize) -> usize {
        let mut s = end;
        while s > 0 && self.ch(s - 1).is_some_and(|c| is_word(c) && !is_digit(c)) {
            s -= 1;
        }
        s
    }

    // ------------------------------------------------------------ chunks

    fn chunk(&self, i: usize) -> Chunk {
        let mut groups = Vec::new();
        let mut seps = Vec::new();
        let mut j = i;
        loop {
            let g = j;
            while j < self.limit && self.ch(j).is_some_and(is_digit) {
                j += 1;
            }
            groups.push((g, j));
            let sep = self
                .ch(j)
                .filter(|c| matches!(c, ',' | '.' | ':' | '/') || is_dash(*c));
            let digit_follows = j + 1 < self.limit && self.ch(j + 1).is_some_and(is_digit);
            match sep {
                Some(c) if digit_follows => {
                    seps.push(c);
                    j += 1;
                }
                _ => break,
            }
        }
        Chunk {
            start: i,
            end: j,
            groups,
            seps,
        }
    }

    /// Parses `groups`/`seps` as one number (`,` grouping, one `.` fraction).
    fn num(&self, groups: &[(usize, usize)], seps: &[char]) -> Option<Num> {
        let (int_groups, frac) = match seps.iter().position(|c| *c == '.') {
            Some(p) if p + 1 == seps.len() => {
                (groups.get(..=p)?, Some(self.digits(*groups.last()?)))
            }
            Some(_) => return None,
            None => (groups, None),
        };
        if !seps
            .iter()
            .take(int_groups.len().saturating_sub(1))
            .all(|c| *c == ',')
        {
            return None;
        }
        let strings: Vec<String> = int_groups.iter().map(|g| self.digits(*g)).collect();
        let refs: Vec<&str> = strings.iter().map(String::as_str).collect();
        if !valid_grouping(&refs) {
            return None;
        }
        Some(Num {
            int: strings.concat(),
            frac,
            grouped: int_groups.len() > 1,
        })
    }

    /// Words for a number (no sign).
    fn num_words(&self, n: &Num) -> String {
        let leading_zero = n.int.len() > 1 && n.int.starts_with('0');
        if n.plain_int() && (leading_zero || n.int.len() > MAX_PLAIN_DIGITS) {
            return digits_words(&n.int, self.locale);
        }
        let mut out = integer_digits_words(&n.int, self.locale, self.o);
        if let Some(f) = &n.frac {
            push_fraction(&mut out, f);
        }
        out
    }

    fn signed_words(&self, n: &Num, negative: bool) -> String {
        let words = self.num_words(n);
        if negative {
            format!("{} {words}", self.o.negative_word())
        } else {
            words
        }
    }

    /// Index of a minus sign written just before the chunk, if it is a sign
    /// (start of text, or after a space or opening bracket) and not consumed.
    fn sign_before(&self, i: usize) -> Option<usize> {
        let s = i.checked_sub(1)?;
        if s < self.floor || !matches!(self.ch(s)?, '-' | '\u{2212}') {
            return None;
        }
        let ok = s == 0
            || self
                .ch(s - 1)
                .is_some_and(|c| c.is_whitespace() || "([{=:;,/".contains(c));
        ok.then_some(s)
    }

    // ------------------------------------------------------------ context

    /// A month name starting at `i` (before `limit`), with an allowed ending:
    /// `(end, canonical Bengali name if the text has the English name)`.
    fn month_at(&self, i: usize, limit: usize) -> Option<(usize, Option<&'static str>)> {
        let bengali_end = |name: &str| -> Option<usize> {
            let e = self.match_at(i, name, limit)?;
            MONTH_ENDINGS.iter().find_map(|ending| {
                self.match_at(e, ending, limit)
                    .filter(|e2| *e2 >= limit || !self.word_at(*e2))
            })
        };
        for m in &MONTHS {
            if let Some(e) = m.bengali.iter().find_map(|b| bengali_end(b)) {
                return Some((e, None));
            }
            if let Some(e) = self.match_ci_at(i, m.english, limit) {
                if !self.ascii_word_at(e) {
                    return Some((e, Some(m.canonical)));
                }
            }
        }
        BENGALI_MONTHS
            .iter()
            .find_map(|b| bengali_end(b))
            .map(|e| (e, None))
    }

    /// True if a month name ends exactly at `end`.
    fn month_ends_at(&self, end: usize) -> bool {
        let s = self.letters_start_before(end);
        s < end && self.month_at(s, end).is_some_and(|(e, _)| e == end)
    }

    /// True if the 4-digit number at `i` follows a month (`ডিসেম্বর ২০২৬`,
    /// `ডিসেম্বর ১৭, ২০২৬`, `১৭ ডিসেম্বর ২০২৬`).
    fn follows_month(&self, i: usize) -> bool {
        let skip_back = |mut p: usize, f: &dyn Fn(char) -> bool| {
            while p > 0 && self.ch(p - 1).is_some_and(f) {
                p -= 1;
            }
            p
        };
        let q = skip_back(i, &|c| is_space(c) || c == ',');
        if q == i || q == 0 {
            return false;
        }
        if self.month_ends_at(q) {
            return true;
        }
        // "<month> <day>[suffix], <year>"
        let after_suffix = self.letters_start_before(q);
        let day_start = skip_back(after_suffix, &is_digit);
        let day_len = after_suffix - day_start;
        if !(1..=2).contains(&day_len) {
            return false;
        }
        let before_day = skip_back(day_start, &is_space);
        before_day < day_start && self.month_ends_at(before_day)
    }

    /// True if a day-period word (সকাল, রাত ...) is the word before `i`.
    fn period_before(&self, i: usize) -> bool {
        let mut q = i;
        while q > 0 && self.ch(q - 1).is_some_and(is_space) {
            q -= 1;
        }
        let s = self.letters_start_before(q);
        s < q
            && PERIOD_WORDS
                .iter()
                .any(|w| self.match_at(s, w, q).is_some())
    }

    /// A currency mark before the chunk at `i`: `(start, currency)`.
    fn currency_before(&self, i: usize) -> Option<(usize, Currency)> {
        let mut q = i;
        if q > self.floor && self.ch(q - 1).is_some_and(is_space) {
            q -= 1;
        }
        CURRENCY_PREFIXES.iter().find_map(|(tok, cur)| {
            let s = q.checked_sub(tok.chars().count())?;
            if s < self.floor || self.match_at(s, tok, q) != Some(q) {
                return None;
            }
            let ascii = tok.starts_with(|c: char| c.is_ascii_alphabetic());
            // An ASCII code must start a word: not glued to any letter or digit.
            if ascii && s > 0 && self.word_at(s - 1) {
                return None;
            }
            Some((s, *cur))
        })
    }

    /// A currency mark or word after `end`: `(end of mark, currency, written word)`.
    fn currency_after(&self, end: usize) -> Option<(usize, Currency, String)> {
        let p = self.skip_one_space(end);
        CURRENCY_SUFFIXES.iter().find_map(|(tok, cur)| {
            let e = self.match_at(p, tok, self.limit)?;
            let ascii = tok.starts_with(|c: char| c.is_ascii_alphabetic());
            if ascii && self.word_at(e) {
                return None;
            }
            Some((e, *cur, self.text(p, e)))
        })
    }

    /// A scale word (কোটি, million ...) after `end`: `(end, spoken word)`.
    fn scale_after(&self, end: usize) -> Option<(usize, &'static str)> {
        if !self.ch(end).is_some_and(is_space) {
            return None;
        }
        SCALE_WORDS.iter().find_map(|(tok, spoken)| {
            let e = if tok.is_ascii() {
                self.match_ci_at(end + 1, tok, self.limit)?
            } else {
                self.match_at(end + 1, tok, self.limit)?
            };
            (!self.word_at(e)).then_some((e, *spoken))
        })
    }

    /// `%` after `end` (one space allowed): the end of the sign.
    fn percent_after(&self, end: usize) -> Option<usize> {
        let p = self.skip_one_space(end);
        (p < self.limit && matches!(self.ch(p)?, '%' | '\u{066A}')).then_some(p + 1)
    }

    /// True if the ASCII word glued after a chunk ending at `end` is a suffix
    /// some verbalizer reads (21st, 10am, 500Tk).
    fn allowed_ascii_suffix(&self, end: usize) -> bool {
        let words = ASCII_ORDINAL_SUFFIXES
            .iter()
            .copied()
            .chain(AM_PM.iter().map(|(w, _)| *w).filter(|w| w.is_ascii()))
            .chain(
                CURRENCY_SUFFIXES
                    .iter()
                    .map(|(w, _)| *w)
                    .filter(|w| w.is_ascii()),
            );
        let mut found = false;
        for w in words {
            if let Some(e) = self.match_ci_at(end, w, self.limit) {
                found |= !self.word_at(e);
            }
        }
        found
    }

    // ------------------------------------------------------------ verbalizers

    fn enabled(&self, id: VerbalizerId) -> bool {
        self.cfg.enabled(id)
    }

    fn verbalize(&self, ch: &Chunk) -> Option<Found> {
        // Glued to an ASCII word on the left (H2O, MP3, v1.2) unless it is a
        // currency code (Tk500, Rs500).
        if ch.start > 0 && self.ascii_word_at(ch.start - 1) {
            let currency_glued = self.currency_before(ch.start).is_some();
            if !currency_glued || !self.enabled(VerbalizerId::Currency) {
                return None;
            }
        }
        if self.ascii_word_at(ch.end) && !self.allowed_ascii_suffix(ch.end) {
            return None;
        }

        if self.enabled(VerbalizerId::Date) {
            if let Some(f) = self.numeric_date(ch) {
                return Some(f);
            }
        }
        if self.enabled(VerbalizerId::Time) {
            if let Some(f) = self.time(ch) {
                return Some(f);
            }
        }
        let number_like = ch.seps.iter().all(|c| matches!(c, ',' | '.'));
        if number_like {
            if let Some(n) = self.num(&ch.groups, &ch.seps) {
                if let Some(f) = self.single(ch, &n) {
                    return Some(f);
                }
            }
        }
        if let Some(f) = self.range(ch) {
            return Some(f);
        }
        self.enabled(VerbalizerId::Number)
            .then(|| self.fallback(ch))
    }

    /// `17/12/2026`, `17-12-26`, `17.12.2026`, `2026-12-17`, `2026/12/17`.
    fn numeric_date(&self, ch: &Chunk) -> Option<Found> {
        let [g0, g1, g2] = ch.groups.as_slice() else {
            return None;
        };
        let [s0, s1] = ch.seps.as_slice() else {
            return None;
        };
        if s0 != s1 || !matches!(s0, '/' | '-' | '.') {
            return None;
        }
        let len = |g: &(usize, usize)| g.1 - g.0;
        let (d, m, y) =
            if (1..=2).contains(&len(g0)) && (1..=2).contains(&len(g1)) && matches!(len(g2), 2 | 4)
            {
                (g0, g1, g2)
            } else if len(g0) == 4
                && (1..=2).contains(&len(g1))
                && (1..=2).contains(&len(g2))
                && matches!(s0, '-' | '/')
            {
                (g2, g1, g0)
            } else {
                return None;
            };
        let day: u8 = self.digits(*d).parse().ok()?;
        let month: usize = self.digits(*m).parse().ok()?;
        let year: u32 = self.digits(*y).parse().ok()?;
        let month_name = MONTHS.get(month.checked_sub(1)?)?.canonical;
        let mut spoken = date_day_words(day, self.locale, &self.o)?;
        push(&mut spoken, month_name);
        if len(y) == 4 {
            push(&mut spoken, &year_words(year, self.locale, &self.o));
        } else {
            push(
                &mut spoken,
                &to_words(i128::from(year), self.locale, &self.o),
            );
        }
        Some(Found {
            id: VerbalizerId::Date,
            start: ch.start,
            end: ch.end,
            spoken,
        })
    }

    /// `h:mm` or `h:mm:ss`, optional am/pm.
    fn parse_time(
        &self,
        groups: &[(usize, usize)],
        seps: &[char],
    ) -> Option<(u32, u32, Option<u32>)> {
        if !seps.iter().all(|c| *c == ':') || !(2..=3).contains(&groups.len()) {
            return None;
        }
        let len = |g: &(usize, usize)| g.1 - g.0;
        let num = |g: &(usize, usize)| self.digits(*g).parse::<u32>().ok();
        let h_g = groups.first()?;
        let m_g = groups.get(1)?;
        if !(1..=2).contains(&len(h_g)) || len(m_g) != 2 {
            return None;
        }
        let (h, m) = (num(h_g)?, num(m_g)?);
        let s = match groups.get(2) {
            Some(g) if len(g) == 2 => Some(num(g)?),
            Some(_) => return None,
            None => None,
        };
        (h <= 24
            && m <= 59
            && s.is_none_or(|s| s <= 59)
            && (h < 24 || (m == 0 && s.unwrap_or(0) == 0)))
            .then_some((h, m, s))
    }

    /// am/pm after `end`: `(end, is_pm)`.
    fn am_pm_after(&self, end: usize) -> Option<(usize, bool)> {
        let p = self.skip_one_space(end);
        AM_PM.iter().find_map(|(w, pm)| {
            if w.is_ascii() {
                let e = self.match_ci_at(p, w, self.limit)?;
                (!self.word_at(e)).then_some((e, *pm))
            } else {
                self.match_at(p, w, self.limit).map(|e| (e, *pm))
            }
        })
    }

    fn time_words(
        &self,
        h: u32,
        m: u32,
        s: Option<u32>,
        am_pm: Option<bool>,
        start: usize,
    ) -> String {
        let hour24 = match am_pm {
            Some(pm) => h % 12 + if pm { 12 } else { 0 },
            None => h % 24,
        };
        let add_period =
            (am_pm.is_some() || hour24 >= 13 || hour24 == 0) && !self.period_before(start);
        let hour12 = |h24: u32| if h24 % 12 == 0 { 12 } else { h24 % 12 };
        let mut out = String::new();
        if add_period {
            out.push_str(period_word(hour24));
        }
        let words = |n: u32| to_words(i128::from(n), self.locale, &self.o);
        if self.cfg.time == TimeStyle::Colloquial && s.is_none() {
            let h12 = hour12(hour24);
            let colloquial = match m {
                15 => Some(format!("সোয়া {}", hour_word(h12, self.locale))),
                30 if h12 == 1 => Some("দেড়টা".to_owned()),
                30 if h12 == 2 => Some("আড়াইটা".to_owned()),
                30 => Some(format!("সাড়ে {}", hour_word(h12, self.locale))),
                45 => Some(format!(
                    "পৌনে {}",
                    hour_word(hour12(hour24 + 1), self.locale)
                )),
                _ => None,
            };
            if let Some(c) = colloquial {
                push(&mut out, &c);
                return out;
            }
        }
        push(&mut out, hour_word(hour12(hour24), self.locale));
        if m > 0 || s.is_some_and(|s| s > 0) {
            push(&mut out, &words(m));
            push(&mut out, "মিনিট");
        }
        if let Some(s) = s.filter(|s| *s > 0) {
            push(&mut out, &words(s));
            push(&mut out, "সেকেন্ড");
        }
        out
    }

    fn time(&self, ch: &Chunk) -> Option<Found> {
        let (h, m, s) = self.parse_time(&ch.groups, &ch.seps)?;
        let am_pm = self.am_pm_after(ch.end).filter(|_| (1..=12).contains(&h));
        let mut end = am_pm.map_or(ch.end, |(e, _)| e);
        let mut spoken = self.time_words(h, m, s, am_pm.map(|(_, pm)| pm), ch.start);
        // `৯:৪৫ মিনিটে`: the written unit word is the one we would add.
        for unit in ["মিনিট", "সেকেন্ড"] {
            if spoken.ends_with(unit) {
                if let Some(e) = self.word_after(end, unit) {
                    end = e;
                }
            }
        }
        // `১০:৩০টা`, `১০:০০টায়`: the clock word is already in the spoken form.
        if am_pm.is_none() {
            let locative = self.match_at(end, "\u{99F}\u{9BE}\u{9AF}\u{9BC}", self.limit);
            if let Some(e) = locative {
                end = e;
                spoken.push_str(if spoken.ends_with("মিনিট") {
                    "ে"
                } else {
                    "য়"
                });
            } else if let Some(e) = self.match_at(end, "টা", self.limit) {
                end = e;
            }
        }
        Some(Found {
            id: VerbalizerId::Time,
            start: ch.start,
            end,
            spoken,
        })
    }

    /// One number with its surroundings: currency, percent, ordinal, date
    /// day, year, counter, plain number.
    fn single(&self, ch: &Chunk, n: &Num) -> Option<Found> {
        let found = |id, start, end, spoken| {
            Some(Found {
                id,
                start,
                end,
                spoken,
            })
        };
        let sign = self.sign_before(ch.start);

        if self.enabled(VerbalizerId::Currency) {
            if let Some(f) = self.currency(ch, n, sign) {
                return Some(f);
            }
        }
        if self.enabled(VerbalizerId::Percent) {
            if let Some(e) = self.percent_after(ch.end) {
                let e = self.word_after(e, "শতাংশ").unwrap_or(e);
                let spoken = format!("{} শতাংশ", self.signed_words(n, sign.is_some()));
                return found(VerbalizerId::Percent, sign.unwrap_or(ch.start), e, spoken);
            }
        }
        let value = n.value().filter(|_| n.plain_int() && sign.is_none());
        if let (true, Some(v)) = (self.enabled(VerbalizerId::Ordinal), value) {
            if let Some(e) = self.ordinal_suffix(ch.end) {
                return found(
                    VerbalizerId::Ordinal,
                    ch.start,
                    e,
                    ordinal(v, self.locale, &self.o),
                );
            }
        }
        if let (true, Some(v)) = (self.enabled(VerbalizerId::Date), value) {
            if let Some(f) = self.day_of_month(ch, v) {
                return Some(f);
            }
            if n.int.len() == 4 && self.follows_month(ch.start) {
                let spoken = year_words(u32::try_from(v).ok()?, self.locale, &self.o);
                return found(VerbalizerId::Date, ch.start, ch.end, spoken);
            }
        }
        if let (true, Some(v)) = (self.enabled(VerbalizerId::Year), value) {
            if n.int.len() == 4 && self.year_word_after(ch.end) {
                let spoken = year_words(u32::try_from(v).ok()?, self.locale, &self.o);
                return found(VerbalizerId::Year, ch.start, ch.end, spoken);
            }
        }
        if self.enabled(VerbalizerId::Counter) && n.frac.is_none() && sign.is_none() {
            if let Some(f) = self.counter(ch, n) {
                return Some(f);
            }
        }
        if self.enabled(VerbalizerId::Number) {
            return found(
                VerbalizerId::Number,
                sign.unwrap_or(ch.start),
                self.price_suffix_end(ch.end),
                self.signed_words(n, sign.is_some()),
            );
        }
        None
    }

    fn currency(&self, ch: &Chunk, n: &Num, sign: Option<usize>) -> Option<Found> {
        let before = self.currency_before(ch.start);
        let amount_end = self.price_suffix_end(ch.end);
        let (start, end, cur, unit_text, scale) = if let Some((s, cur)) = before {
            let scale = self.scale_after(ch.end);
            let mut end = scale.map_or(amount_end, |(e, _)| e);
            // `৳৫০০ টাকা`: the written word is the one we would add.
            let mut written = None;
            if let Some((e, c, w)) = self.currency_after(end) {
                if c == cur {
                    end = e;
                    written = Some(w);
                }
            }
            (s, end, cur, written, scale.map(|(_, w)| w))
        } else {
            let (e, cur, written) = self.currency_after(amount_end)?;
            (sign.unwrap_or(ch.start), e, cur, Some(written), None)
        };
        let negative = before.is_none() && sign.is_some();
        let (unit, sub_unit) = cur.words(self.rupee);
        let unit = unit_text
            .as_deref()
            .filter(|w| !w.is_ascii() && !matches!(*w, "৳" | "₹"))
            .unwrap_or(unit);
        let mut spoken = String::new();
        if negative {
            spoken.push_str(self.o.negative_word());
        }
        match (&n.frac, scale) {
            (_, Some(scale)) => {
                push(&mut spoken, &self.num_words(n));
                push(&mut spoken, scale);
                push(&mut spoken, unit);
            }
            (Some(f), None) if (1..=2).contains(&f.len()) => {
                let sub: u32 = format!("{f:0<2}").parse().ok()?;
                let int_zero = n.int.chars().all(|c| c == '0');
                if !(int_zero && sub > 0) {
                    let int = Num {
                        frac: None,
                        ..n.clone()
                    };
                    push(&mut spoken, &self.num_words(&int));
                    push(&mut spoken, unit);
                }
                if sub > 0 {
                    push(
                        &mut spoken,
                        &to_words(i128::from(sub), self.locale, &self.o),
                    );
                    push(&mut spoken, sub_unit);
                }
            }
            _ => {
                push(&mut spoken, &self.num_words(n));
                push(&mut spoken, unit);
            }
        }
        Some(Found {
            id: VerbalizerId::Currency,
            start,
            end,
            spoken,
        })
    }

    /// End of an ordinal suffix glued after `end` (১ম, ২য়, 21st).
    fn ordinal_suffix(&self, end: usize) -> Option<usize> {
        let bengali = ORDINAL_SUFFIXES.iter().find_map(|w| {
            let e = self.match_at(end, w, self.limit)?;
            (*w == "তম" || !self.word_at(e)).then_some(e)
        });
        bengali.or_else(|| {
            ASCII_ORDINAL_SUFFIXES.iter().find_map(|w| {
                let e = self.match_ci_at(end, w, self.limit)?;
                (!self.word_at(e)).then_some(e)
            })
        })
    }

    /// `১লা`, `২১শে`, `১৭ ডিসেম্বর`, `25 December` → day words (and the
    /// Bengali month name for an English one).
    fn day_of_month(&self, ch: &Chunk, v: u128) -> Option<Found> {
        if ch.end - ch.start > 2 {
            return None;
        }
        let day = u8::try_from(v).ok()?;
        let mut spoken = date_day_words(day, self.locale, &self.o)?;
        let suffix_end = DAY_SUFFIXES.iter().find_map(|w| {
            let e = self.match_at(ch.end, w, self.limit)?;
            (!self.word_at(e)).then_some(e)
        });
        let after = suffix_end.unwrap_or(ch.end);
        let month = if self.ch(after).is_some_and(is_space) {
            self.month_at(after + 1, self.limit)
        } else {
            None
        };
        let end = match month {
            Some((e, Some(canonical))) => {
                push(&mut spoken, canonical);
                e
            }
            Some((_, None)) => after,
            None if suffix_end.is_some() => after,
            None => return None,
        };
        Some(Found {
            id: VerbalizerId::Date,
            start: ch.start,
            end,
            spoken,
        })
    }

    /// True if a year word (সাল, খ্রিস্টাব্দ ...) follows `end`.
    fn year_word_after(&self, end: usize) -> bool {
        let p = self.skip_one_space(end);
        YEAR_WORDS.iter().any(|w| {
            self.match_at(p, w, self.limit).is_some_and(|e| {
                YEAR_WORD_ENDINGS.iter().any(|ending| {
                    self.match_at(e, ending, self.limit)
                        .is_some_and(|e2| !self.word_at(e2))
                })
            })
        })
    }

    /// `৫টা`, `১০টি`, `৩জন`: the number and its classifier read as one word.
    fn counter(&self, ch: &Chunk, n: &Num) -> Option<Found> {
        let (word, e) = CLASSIFIERS
            .iter()
            .find_map(|w| Some((*w, self.match_at(ch.end, w, self.limit)?)))?;
        let mut spoken = match (n.int.as_str(), word, self.locale) {
            ("2", "টি" | "টো", _) | ("2", "টা", Locale::BnIn) => "দু".to_owned(),
            _ => self.num_words(n),
        };
        spoken.push_str(
            if n.int == "2" && word == "টা" && self.locale == Locale::BnIn {
                "টো"
            } else {
                word
            },
        );
        Some(Found {
            id: VerbalizerId::Counter,
            start: ch.start,
            end: e,
            spoken,
        })
    }

    /// `a-b` with a < b: numbers (১০-১২ → দশ থেকে বারো), times
    /// (১০:০০-১২:০০) or days before a month (১০-১২ ডিসেম্বর).
    fn range(&self, ch: &Chunk) -> Option<Found> {
        let dash = ch.seps.iter().position(|c| is_dash(*c))?;
        if ch.seps.iter().filter(|c| is_dash(**c)).count() != 1 {
            return None;
        }
        let (lg, rg) = ch.groups.split_at(dash + 1);
        let (ls, rs) = (ch.seps.get(..dash)?, ch.seps.get(dash + 1..)?);
        let join = |a: String, b: String| format!("{a} থেকে {b}");

        if self.enabled(VerbalizerId::Time) {
            if let (Some((h1, m1, s1)), Some((h2, m2, s2))) =
                (self.parse_time(lg, ls), self.parse_time(rg, rs))
            {
                let spoken = join(
                    self.time_words(h1, m1, s1, None, ch.start),
                    self.time_words(h2, m2, s2, None, ch.start),
                );
                return Some(Found {
                    id: VerbalizerId::Time,
                    start: ch.start,
                    end: ch.end,
                    spoken,
                });
            }
        }
        let (a, b) = (self.num(lg, ls)?, self.num(rg, rs)?);
        let key = |n: &Num| -> Option<(u128, String)> {
            Some((n.value()?, n.frac.clone().unwrap_or_default()))
        };
        // A leading zero means a code or a phone number (০৮২১-৭২৬৫২৭), and
        // sides of very different length a code too (ব-১৪-১৯৪৪): not ranges.
        let leading_zero = |n: &Num| n.int.len() > 1 && n.int.starts_with('0');
        if leading_zero(&a) || leading_zero(&b) {
            return None;
        }
        // `২০২৫-২৬`: the second part abbreviates a year in the same century.
        let year_pair = a.plain_int() && b.plain_int() && a.int.len() == 4 && b.int.len() == 2;
        if !year_pair && b.int.len() > a.int.len() + 1 {
            return None;
        }
        let (ka, mut kb) = (key(&a)?, key(&b)?);
        if year_pair {
            kb.0 += ka.0 - ka.0 % 100;
        }
        if ka >= kb {
            return None;
        }
        if self.enabled(VerbalizerId::Date) && a.plain_int() && b.plain_int() {
            let day = |n: &Num| u8::try_from(n.value()?).ok();
            let month = self
                .ch(ch.end)
                .filter(|c| is_space(*c))
                .and_then(|_| self.month_at(ch.end + 1, self.limit));
            if let (Some(d1), Some(d2), Some((me, canonical))) = (day(&a), day(&b), month) {
                if let (Some(w1), Some(w2)) = (
                    date_day_words(d1, self.locale, &self.o),
                    date_day_words(d2, self.locale, &self.o),
                ) {
                    let mut spoken = join(w1, w2);
                    let end = match canonical {
                        Some(c) => {
                            push(&mut spoken, c);
                            me
                        }
                        None => ch.end,
                    };
                    return Some(Found {
                        id: VerbalizerId::Date,
                        start: ch.start,
                        end,
                        spoken,
                    });
                }
            }
        }
        if !self.enabled(VerbalizerId::Range) {
            return None;
        }
        let mut spoken = join(self.num_words(&a), self.num_words(&b));
        let mut end = ch.end;
        if self.enabled(VerbalizerId::Percent) {
            if let Some(e) = self.percent_after(ch.end) {
                spoken.push_str(" শতাংশ");
                end = self.word_after(e, "শতাংশ").unwrap_or(e);
            }
        }
        Some(Found {
            id: VerbalizerId::Range,
            start: ch.start,
            end,
            spoken,
        })
    }

    /// Any other chunk. It is split at `/ : - –` into segments; a segment
    /// that is one number (`5.0`, `1,200`) is read as such, otherwise each
    /// digit group on its own (`1,2,3` → এক,দুই,তিন). Separators are kept.
    ///
    /// A chunk that looks like a phone number or code is read digit by digit:
    /// it starts with `0` (`০৮২১-৭২৬৫২৭`), or it has 7 or more digits in all
    /// and follows a `+` or only has dashes between groups (`৮৪৩২৩৬১-৩`).
    fn fallback(&self, ch: &Chunk) -> Found {
        let first = ch
            .groups
            .first()
            .map(|g| self.digits(*g))
            .unwrap_or_default();
        let total: usize = ch.groups.iter().map(|g| g.1 - g.0).sum();
        let plus = ch
            .start
            .checked_sub(1)
            .filter(|p| total >= 7 && *p >= self.floor && self.ch(*p) == Some('+'));
        let dashes = !ch.seps.is_empty() && ch.seps.iter().all(|c| is_dash(*c));
        let code =
            (first.len() > 1 && first.starts_with('0')) || plus.is_some() || (dashes && total >= 7);
        let mut spoken = String::new();
        if plus.is_some() {
            spoken.push_str("প্লাস ");
        }
        let mut k = 0;
        while k < ch.groups.len() {
            // Segment: groups k..=e joined by `,` / `.` only.
            let mut e = k;
            while ch.seps.get(e).is_some_and(|c| matches!(c, ',' | '.')) {
                e += 1;
            }
            let groups = ch.groups.get(k..=e).unwrap_or_default();
            let seps = ch.seps.get(k..e).unwrap_or_default();
            let whole = if code { None } else { self.num(groups, seps) };
            if let Some(n) = whole {
                spoken.push_str(&self.num_words(&n));
            } else {
                for (j, g) in groups.iter().enumerate() {
                    let digits = self.digits(*g);
                    if code {
                        spoken.push_str(&digits_words(&digits, self.locale));
                    } else {
                        let n = Num {
                            int: digits,
                            frac: None,
                            grouped: false,
                        };
                        spoken.push_str(&self.num_words(&n));
                    }
                    if let Some(sep) = seps.get(j) {
                        spoken.push(*sep);
                    }
                }
            }
            if let Some(sep) = ch.seps.get(e) {
                spoken.push(*sep);
            }
            k = e + 1;
        }
        Found {
            id: VerbalizerId::Number,
            start: plus.unwrap_or(ch.start),
            end: ch.end,
            spoken,
        }
    }
}
