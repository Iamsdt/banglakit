//! Sentence scanner: one pass over the chars, no allocation besides the output.

use crate::abbrev::{is_abbreviation, is_initial};
use crate::chars::{
    DARI, DOUBLE_DARI, ELLIPSIS, ZWJ, ZWNJ, is_closer, is_digit, is_line_break, is_question,
    is_terminator_char, is_word_char,
};
use crate::config::{Config, NewlineMode, RuleId};
use crate::tokenizer::Span;
use crate::web;

/// What a terminator char at the current position does.
enum Decision {
    /// A sentence ends after the terminator run that starts here.
    End,
    /// Not an end; the next `n` bytes (a run of dots) are ordinary content.
    Skip(usize),
    /// Not a terminator here.
    No,
}

/// The open sentence and the output.
struct Builder<'a> {
    text: &'a str,
    out: Vec<Span<'a>>,
    /// Byte and char offset of the open sentence's first char.
    start: Option<(usize, usize)>,
    /// Byte and char offset just past the open sentence's last non-whitespace char.
    end: (usize, usize),
}

impl Builder<'_> {
    fn close(&mut self) {
        if let Some((s, cs)) = self.start.take() {
            let (e, ce) = self.end;
            if let Some(text) = self.text.get(s..e).filter(|t| !t.is_empty()) {
                self.out.push(Span {
                    text,
                    start: s,
                    end: e,
                    char_start: cs,
                    char_end: ce,
                });
            }
        }
    }
}

/// Splits `text` into sentences (see [`crate::sentences`]).
pub(crate) fn split<'a>(text: &'a str, cfg: &Config) -> Vec<Span<'a>> {
    let mut b = Builder {
        text,
        out: Vec::new(),
        start: None,
        end: (0, 0),
    };
    let mut breaks = 0u32;
    let mut prev: Option<char> = None;
    let mut last_content: Option<char> = None;
    let (mut i, mut ci) = (0usize, 0usize);
    while let Some(c) = text.get(i..).and_then(|r| r.chars().next()) {
        let len = c.len_utf8();
        if c.is_whitespace() {
            if is_line_break(c) && !(c == '\n' && prev == Some('\r')) {
                breaks += if c == '\u{2029}' { 2 } else { 1 };
                if cfg.newlines == NewlineMode::Line || breaks >= 2 {
                    b.close();
                }
            }
            prev = Some(c);
            i += len;
            ci += 1;
            continue;
        }
        breaks = 0;
        if b.start.is_none() {
            b.start = Some((i, ci));
        }
        let mut sentence_start = b.start.map_or(i, |(s, _)| s);
        // `নিয়মাবলী: ১। প্রথম`: an enumerator after a colon opens a new sentence.
        if cfg.is_enabled(RuleId::ListNumbers)
            && last_content == Some(':')
            && sentence_start < i
            && is_digit(c)
            && prev.is_some_and(char::is_whitespace)
            && text.get(i..).is_some_and(digits_then_dari)
        {
            b.close();
            b.start = Some((i, ci));
            sentence_start = i;
        }

        // A URL is skipped as a whole: `?`, `!` and `.` inside it never end a sentence.
        let url = (cfg.is_enabled(RuleId::Urls)
            && web::may_start_url(c)
            && !prev.is_some_and(|p| p.is_ascii_alphanumeric()))
        .then(|| {
            text.get(i..)
                .and_then(|r| web::url_len(r).and_then(|n| r.get(..n)))
        })
        .flatten();
        if let Some(url) = url {
            i += url.len();
            ci += url.chars().count();
            b.end = (i, ci);
            prev = url.chars().next_back();
            last_content = prev;
            continue;
        }

        match decide(text, i, c, sentence_start, last_content, cfg) {
            Decision::End => {
                let run = run_end(text, i, cfg);
                let consumed = text.get(i..run).unwrap_or("");
                i = run;
                ci += consumed.chars().count();
                b.end = (i, ci);
                b.close();
                prev = consumed.chars().next_back();
                last_content = prev;
            }
            Decision::Skip(n) => {
                i += n;
                ci += n; // a run of ASCII dots: one byte per char
                b.end = (i, ci);
                prev = Some('.');
                last_content = prev;
            }
            Decision::No => {
                i += len;
                ci += 1;
                b.end = (i, ci);
                prev = Some(c);
                last_content = prev;
            }
        }
    }
    b.close();
    b.out
}

/// Decides whether the char `c` at byte `i` ends the sentence that started at
/// byte `sentence_start`. `last_content` is the last non-whitespace char before `i`.
fn decide(
    text: &str,
    i: usize,
    c: char,
    sentence_start: usize,
    last_content: Option<char>,
    cfg: &Config,
) -> Decision {
    let on = |r| cfg.is_enabled(r);
    let after = |n: usize| text.get(i + n..).and_then(|r| r.chars().next());
    let yes = |b: bool| if b { Decision::End } else { Decision::No };
    match c {
        DARI => yes(on(RuleId::Dari)
            && !(on(RuleId::ListNumbers) && dari_enumerator(text, i, sentence_start))),
        DOUBLE_DARI => yes(on(RuleId::Dari)),
        '|' => {
            yes(on(RuleId::Pipe)
                && last_content.is_some_and(|p| matches!(p, '\u{0980}'..='\u{09FF}')))
        }
        ELLIPSIS => yes(on(RuleId::Ellipsis) && ellipsis_ends(text, i + c.len_utf8(), cfg)),
        '.' => {
            let dots = text
                .get(i..)
                .map_or(1, |r| r.bytes().take_while(|b| *b == b'.').count());
            if dots >= 2 {
                if on(RuleId::Ellipsis) && ellipsis_ends(text, i + dots, cfg) {
                    Decision::End
                } else {
                    Decision::Skip(dots)
                }
            } else {
                yes(on(RuleId::Period) && period_ends(text, i, after(1), sentence_start, cfg))
            }
        }
        c if is_question(c) => yes(on(RuleId::Question)),
        _ => Decision::No,
    }
}

/// True if `next` (the char after a `.` or ellipsis) lets the sentence end
/// there: the end of the text, whitespace, a closer, a quote or another terminator.
fn ends_before(next: Option<char>) -> bool {
    next.is_none_or(|n| {
        n.is_whitespace() || is_closer(n) || matches!(n, '"' | '\'' | '|') || is_terminator_char(n)
    })
}

/// True if the first non-space char from byte `from` on is an ASCII lowercase letter.
fn lowercase_follows(text: &str, from: usize) -> bool {
    text.get(from..)
        .and_then(|r| r.chars().find(|c| !c.is_whitespace() || is_line_break(*c)))
        .is_some_and(|c| c.is_ascii_lowercase())
}

/// The ellipsis ending at byte `after` ends a sentence.
fn ellipsis_ends(text: &str, after: usize, cfg: &Config) -> bool {
    let next = text.get(after..).and_then(|r| r.chars().next());
    ends_before(next) && !(cfg.is_enabled(RuleId::LowercaseNext) && lowercase_follows(text, after))
}

/// The word (word chars, ZWJ, ZWNJ) that ends at byte `i`.
fn word_before(text: &str, i: usize) -> (usize, &str) {
    let Some(head) = text.get(..i) else {
        return (i, "");
    };
    let start = head
        .char_indices()
        .rev()
        .take_while(|(_, c)| is_word_char(*c) || matches!(*c, ZWJ | ZWNJ))
        .last()
        .map_or(i, |(k, _)| k);
    (start, head.get(start..).unwrap_or(""))
}

/// True if the single `.` at byte `i` (followed by `next`) ends a sentence.
fn period_ends(
    text: &str,
    i: usize,
    next: Option<char>,
    sentence_start: usize,
    cfg: &Config,
) -> bool {
    if !ends_before(next) {
        return false;
    }
    let (w_start, word) = word_before(text, i);
    if cfg.is_enabled(RuleId::Abbreviations) && is_abbreviation(word, &cfg.abbreviations) {
        return false;
    }
    let glued = w_start > 0 && text.get(..w_start).is_some_and(|h| h.ends_with('.'));
    if cfg.is_enabled(RuleId::Initials) && is_initial(word, glued) {
        return false;
    }
    if cfg.is_enabled(RuleId::ListNumbers)
        && !word.is_empty()
        && word.chars().count() <= 3
        && word.chars().all(is_digit)
        && enumerator_position(text, w_start, sentence_start)
    {
        return false;
    }
    !(cfg.is_enabled(RuleId::LowercaseNext) && lowercase_follows(text, i + 1))
}

/// True if the dari at byte `i` follows a list enumerator: 1-3 digits in an
/// enumerator position, or one Bengali consonant letter (ক খ ...) that starts
/// the sentence.
fn dari_enumerator(text: &str, i: usize, sentence_start: usize) -> bool {
    let (w_start, word) = word_before(text, i);
    if word.is_empty() || w_start < sentence_start {
        return false;
    }
    let mut chars = word.chars();
    match (chars.next(), chars.next()) {
        (Some('\u{0995}'..='\u{09B9}'), None) => w_start == sentence_start,
        _ => {
            word.chars().count() <= 3
                && word.chars().all(is_digit)
                && enumerator_position(text, w_start, sentence_start)
        }
    }
}

/// True if a number starting at byte `w_start` is in an enumerator position:
/// first in the sentence, first on its line, or after `, ; : ( -` or a dash.
fn enumerator_position(text: &str, w_start: usize, sentence_start: usize) -> bool {
    if w_start == sentence_start {
        return true;
    }
    let Some(head) = text.get(sentence_start..w_start) else {
        return false;
    };
    let mut before = head
        .chars()
        .rev()
        .skip_while(|c| c.is_whitespace() && !is_line_break(*c));
    match before.next() {
        Some(c) if is_line_break(c) => true,
        Some(c) => {
            let c = if c.is_whitespace() {
                before.find(|c| !c.is_whitespace()).unwrap_or(c)
            } else {
                c
            };
            matches!(c, ',' | ';' | ':' | '(' | '-' | '\u{2013}' | '\u{2014}')
        }
        None => true,
    }
}

/// End (byte) of the terminator run starting at byte `i`: terminators, `|`
/// with the pipe rule, closers with the `closing_quotes` rule, and a verse
/// number between dandas (`॥১॥`) with the dari rule.
fn run_end(text: &str, i: usize, cfg: &Config) -> usize {
    let closers = cfg.is_enabled(RuleId::ClosingQuotes);
    let pipe = cfg.is_enabled(RuleId::Pipe);
    let dari = cfg.is_enabled(RuleId::Dari);
    let char_at = |k: usize| text.get(k..).and_then(|r| r.chars().next());
    let mut j = i;
    let mut after_dari = false;
    while let Some(c) = char_at(j) {
        let len = c.len_utf8();
        if is_terminator_char(c) || (pipe && c == '|') {
            after_dari = matches!(c, DARI | DOUBLE_DARI);
            j += len;
            continue;
        }
        if closers && (is_closer(c) || (matches!(c, '"' | '\'') && ends_before(char_at(j + len)))) {
            after_dari = false;
            j += len;
            continue;
        }
        if dari && after_dari && is_digit(c) {
            let digits = text.get(j..).map_or(0, |r| {
                r.chars()
                    .take_while(|d| is_digit(*d))
                    .map(char::len_utf8)
                    .sum()
            });
            if matches!(char_at(j + digits), Some(DARI | DOUBLE_DARI)) {
                j += digits;
                continue;
            }
        }
        // A spaced ellipsis (`. . .`, `। . .`): spaces + a lone `.` / `…`
        // continue a run that ends in a terminator.
        if text
            .get(..j)
            .and_then(|h| h.chars().next_back())
            .is_some_and(is_terminator_char)
        {
            let spaces: usize = text.get(j..).map_or(0, |r| {
                r.chars()
                    .take_while(|s| s.is_whitespace() && !is_line_break(*s))
                    .map(char::len_utf8)
                    .sum()
            });
            let dot = char_at(j + spaces).filter(|d| matches!(*d, '.' | ELLIPSIS));
            if spaces > 0 && dot.is_some_and(|d| ends_before(char_at(j + spaces + d.len_utf8()))) {
                j += spaces;
                continue;
            }
            // A curly closing quote or guillemet after spaces (`খাই। ”`) still
            // closes this sentence: those never open one.
            let quote =
                char_at(j + spaces).filter(|q| matches!(*q, '\u{201D}' | '\u{2019}' | '\u{00BB}'));
            if closers
                && spaces > 0
                && quote.is_some_and(|q| ends_before(char_at(j + spaces + q.len_utf8())))
            {
                j += spaces;
                continue;
            }
        }
        break;
    }
    j
}

/// True if `r` starts with 1-3 digits followed directly by a dari.
fn digits_then_dari(r: &str) -> bool {
    let n = r.chars().take_while(|c| is_digit(*c)).count();
    (1..=3).contains(&n) && r.chars().nth(n) == Some(DARI)
}
