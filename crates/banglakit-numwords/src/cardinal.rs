//! Number-to-words functions: cardinals, decimals, ordinals, years, date days, digits.
//!
//! Composition follows CLDR `%spellout-cardinal` for Bengali: `<n>শো` for
//! hundreds, then `হাজার` (10^3), লাখ/লক্ষ (10^5) and `কোটি` (10^7), each group
//! separated by one space. Above 10^7 the crore count is itself read with these
//! rules (একশো কোটি, এক কোটি কোটি) instead of CLDR's আরব/খরব, which are Hindi
//! and not used in Bengali.

use banglakit_core::{Error, Locale};

use crate::words::{DIGITS, Options, below_100};

const CRORE: u128 = 10_000_000;
const LAKH: u128 = 100_000;

/// Read between the integer part and the fraction digits.
const DECIMAL_POINT: &str = "দশমিক";

/// Appends `word` to `out`, with a space if `out` is not empty.
fn push_word(out: &mut String, word: &str) {
    if !out.is_empty() {
        out.push(' ');
    }
    out.push_str(word);
}

/// Words for `n < 1000`, appended to `out`. Nothing for 0.
fn push_below_1000(out: &mut String, n: u128, locale: Locale, o: Options) {
    let (h, r) = (n / 100, n % 100);
    if h > 0 {
        push_word(out, below_100(h, locale, o).unwrap_or_default());
        out.push_str("শো");
    }
    if r > 0 {
        push_word(out, below_100(r, locale, o).unwrap_or_default());
    }
}

/// Words for `n > 0`, appended to `out`.
fn push_positive(out: &mut String, n: u128, locale: Locale, o: Options) {
    let crores = n / CRORE;
    let rest = n % CRORE;
    if crores > 0 {
        push_positive(out, crores, locale, o);
        push_word(out, "কোটি");
    }
    let (lakhs, rest) = (rest / LAKH, rest % LAKH);
    if lakhs > 0 {
        push_word(out, below_100(lakhs, locale, o).unwrap_or_default());
        push_word(out, o.lakh_word(locale));
    }
    let (thousands, rest) = (rest / 1000, rest % 1000);
    if thousands > 0 {
        push_word(out, below_100(thousands, locale, o).unwrap_or_default());
        push_word(out, "হাজার");
    }
    push_below_1000(out, rest, locale, o);
}

/// Words for a non-negative integer.
fn unsigned_words(n: u128, locale: Locale, o: Options) -> String {
    let mut out = String::new();
    if n == 0 {
        out.push_str(below_100(0, locale, o).unwrap_or_default());
    } else {
        push_positive(&mut out, n, locale, o);
    }
    out
}

/// An integer in Bengali words, with Indian grouping (হাজার, লাখ/লক্ষ, কোটি).
///
/// Never panics; works for every `i128`, including `i128::MIN`.
///
/// ```
/// use banglakit_numwords::{to_words, Locale, Options};
///
/// let o = Options::default();
/// assert_eq!(to_words(12_345_678, Locale::BnBd, &o), "এক কোটি তেইশ লাখ পঁয়তাল্লিশ হাজার ছয়শো আটাত্তর");
/// assert_eq!(to_words(120_000, Locale::BnIn, &o), "এক লক্ষ কুড়ি হাজার");
/// assert_eq!(to_words(-5, Locale::BnBd, &o), "মাইনাস পাঁচ");
/// ```
pub fn to_words(n: i128, locale: Locale, options: &Options) -> String {
    let words = unsigned_words(n.unsigned_abs(), locale, *options);
    if n < 0 {
        format!("{} {words}", options.negative_word())
    } else {
        words
    }
}

/// Value of an ASCII or Bengali digit.
pub(crate) fn digit_value(c: char) -> Option<u8> {
    match c {
        '0'..='9' => u8::try_from(c as u32 - '0' as u32).ok(),
        '\u{09E6}'..='\u{09EF}' => u8::try_from(c as u32 - 0x09E6).ok(),
        _ => None,
    }
}

/// True for ASCII and Bengali digits.
pub(crate) fn is_digit(c: char) -> bool {
    digit_value(c).is_some()
}

/// The digits of `s` as ASCII (`s` must be digits only).
pub(crate) fn ascii_digits(s: &str) -> String {
    s.chars()
        .filter_map(digit_value)
        .map(|d| char::from(b'0' + d))
        .collect()
}

/// True if `groups` (split at `,`) is a valid Indian (`12,34,567`) or
/// Western (`1,234,567`) digit grouping. A single group is always valid.
pub(crate) fn valid_grouping(groups: &[&str]) -> bool {
    let Some((first, rest)) = groups.split_first() else {
        return false;
    };
    let Some((last, middle)) = rest.split_last() else {
        return !first.is_empty();
    };
    let n = |g: &&str| g.chars().count();
    let first_ok = (1..=3).contains(&n(first));
    let western = first_ok && n(last) == 3 && middle.iter().all(|g| n(g) == 3);
    let indian = (1..=2).contains(&n(first)) && n(last) == 3 && middle.iter().all(|g| n(g) == 2);
    western || indian
}

/// Words for a run of digits (ASCII or Bengali): cardinal if it fits in a
/// `u128`, else digit by digit.
pub(crate) fn integer_digits_words(digits: &str, locale: Locale, o: Options) -> String {
    match ascii_digits(digits).parse::<u128>() {
        Ok(n) => unsigned_words(n, locale, o),
        Err(_) => digits_words(digits, locale),
    }
}

/// `"দশমিক"` followed by each digit of `fraction`.
pub(crate) fn push_fraction(out: &mut String, fraction: &str) {
    push_word(out, DECIMAL_POINT);
    for d in fraction.chars().filter_map(digit_value) {
        push_word(out, DIGITS.get(usize::from(d)).copied().unwrap_or_default());
    }
}

/// A number written as text, in words: optional sign (`-`, `+`, U+2212 `−`),
/// digits (ASCII or Bengali) with optional `,` grouping (Indian `1,00,000` or
/// Western `100,000`), optional `.` and fraction digits read one by one after
/// দশমিক. Surrounding spaces are ignored. Integers too large for `u128` are
/// read digit by digit.
///
/// ```
/// use banglakit_numwords::{number_words, Locale, Options};
///
/// let o = Options::default();
/// assert_eq!(number_words("১,২৫,০০০", Locale::BnBd, &o)?, "এক লাখ পঁচিশ হাজার");
/// assert_eq!(number_words("-3.14", Locale::BnBd, &o)?, "মাইনাস তিন দশমিক এক চার");
/// # Ok::<(), banglakit_numwords::Error>(())
/// ```
///
/// # Errors
///
/// [`Error::InvalidNumber`] if `s` is not a number in that form.
pub fn number_words(s: &str, locale: Locale, options: &Options) -> Result<String, Error> {
    let invalid = || Error::InvalidNumber(s.to_owned());
    let t = s.trim();
    let (negative, body) = if let Some(b) = t.strip_prefix(['-', '\u{2212}']) {
        (true, b)
    } else {
        (false, t.strip_prefix('+').unwrap_or(t))
    };
    let (int_part, fraction) = match body.split_once('.') {
        Some((i, f)) => (i, Some(f)),
        None => (body, None),
    };
    let groups: Vec<&str> = int_part.split(',').collect();
    let all_digits = |g: &str| !g.is_empty() && g.chars().all(is_digit);
    if !groups.iter().all(|g| all_digits(g)) || !valid_grouping(&groups) {
        return Err(invalid());
    }
    if fraction.is_some_and(|f| !all_digits(f)) {
        return Err(invalid());
    }
    let mut out = String::new();
    if negative {
        out.push_str(options.negative_word());
    }
    push_word(
        &mut out,
        &integer_digits_words(&groups.concat(), locale, *options),
    );
    if let Some(f) = fraction {
        push_fraction(&mut out, f);
    }
    Ok(out)
}

/// The ordinal of `n`: প্রথম, দ্বিতীয়, তৃতীয়, চতুর্থ, পঞ্চম, ষষ্ঠ, সপ্তম,
/// অষ্টম, নবম, দশম for 1–10 (শূন্যতম for 0), then the cardinal + `তম`
/// (এগারোতম, একুশতম), as in CLDR `%spellout-ordinal`.
///
/// ```
/// use banglakit_numwords::{ordinal, Locale, Options};
///
/// assert_eq!(ordinal(2, Locale::BnBd, &Options::default()), "দ্বিতীয়");
/// assert_eq!(ordinal(21, Locale::BnBd, &Options::default()), "একুশতম");
/// ```
pub fn ordinal(n: u128, locale: Locale, options: &Options) -> String {
    const FIRST_TEN: [&str; 11] = [
        "শূন্যতম",
        "প্রথম",
        "দ্বিতীয়",
        "তৃতীয়",
        "চতুর্থ",
        "পঞ্চম",
        "ষষ্ঠ",
        "সপ্তম",
        "অষ্টম",
        "নবম",
        "দশম",
    ];
    if let Some(word) = usize::try_from(n).ok().and_then(|i| FIRST_TEN.get(i)) {
        (*word).to_owned()
    } else {
        let mut out = unsigned_words(n, locale, *options);
        out.push_str("তম");
        out
    }
}

/// A year as it is spoken: 1100–1999 in hundreds (১৯৭১ → উনিশশো একাত্তর,
/// ১৪৩১ বঙ্গাব্দ → চৌদ্দশো একত্রিশ), every other year as a cardinal
/// (২০২৫ → দুই হাজার পঁচিশ).
///
/// ```
/// use banglakit_numwords::{year_words, Locale, Options};
///
/// assert_eq!(year_words(1971, Locale::BnBd, &Options::default()), "উনিশশো একাত্তর");
/// assert_eq!(year_words(2025, Locale::BnBd, &Options::default()), "দুই হাজার পঁচিশ");
/// ```
pub fn year_words(year: u32, locale: Locale, options: &Options) -> String {
    let y = u128::from(year);
    if (1100..=1999).contains(&y) {
        let mut out = String::from(below_100(y / 100, locale, *options).unwrap_or_default());
        out.push_str("শো");
        if y % 100 > 0 {
            push_word(
                &mut out,
                below_100(y % 100, locale, *options).unwrap_or_default(),
            );
        }
        out
    } else {
        unsigned_words(y, locale, *options)
    }
}

/// The spoken day of the month (১লা, ২রা, ৫ই, ২১শে …): পয়লা, দোসরা, তেসরা,
/// চৌঠা for 1–4, cardinal + `ই` for 5–18 (পাঁচই, সতেরোই), cardinal + `-এ` for
/// 19–31 (উনিশে, একুশে). 20 is always বিশে (the `-শে` form is built on বিশ).
/// `None` outside 1–31.
///
/// ```
/// use banglakit_numwords::{date_day_words, Locale, Options};
///
/// let o = Options::default();
/// assert_eq!(date_day_words(1, Locale::BnBd, &o).as_deref(), Some("পয়লা"));
/// assert_eq!(date_day_words(21, Locale::BnBd, &o).as_deref(), Some("একুশে"));
/// ```
pub fn date_day_words(day: u8, locale: Locale, options: &Options) -> Option<String> {
    let word = |n: u8| below_100(u128::from(n), locale, *options).unwrap_or_default();
    match day {
        1 => Some("পয়লা".to_owned()),
        2 => Some("দোসরা".to_owned()),
        3 => Some("তেসরা".to_owned()),
        4 => Some("চৌঠা".to_owned()),
        5..=18 => Some(format!("{}ই", word(day))),
        20 => Some("বিশে".to_owned()),
        // Every cardinal 19–31 except কুড়ি ends in a consonant: add the vowel sign এ (U+09C7).
        19..=31 => Some(format!("{}\u{09C7}", word(day))),
        _ => None,
    }
}

/// Reads every digit (ASCII or Bengali) on its own, for phone numbers and IDs:
/// `"০১৭"` → `"শূন্য এক সাত"`. `+` is read প্লাস; letters are kept (runs of
/// letters stay together); spaces, hyphens, dots and other separators only
/// separate words. The result has single spaces and no leading/trailing space.
/// Same output in both locales.
///
/// ```
/// use banglakit_numwords::{digits_words, Locale};
///
/// assert_eq!(digits_words("+880 1712", Locale::BnBd), "প্লাস আট আট শূন্য এক সাত এক দুই");
/// ```
pub fn digits_words(text: &str, locale: Locale) -> String {
    let _ = locale;
    let mut out = String::with_capacity(text.len() * 4);
    let mut in_word = false;
    for c in text.chars() {
        if let Some(d) = digit_value(c) {
            push_word(
                &mut out,
                DIGITS.get(usize::from(d)).copied().unwrap_or_default(),
            );
            in_word = false;
        } else if c == '+' {
            push_word(&mut out, "প্লাস");
            in_word = false;
        } else if c.is_alphanumeric() || is_mark(c) {
            if !in_word && !out.is_empty() {
                out.push(' ');
            }
            out.push(c);
            in_word = true;
        } else {
            in_word = false;
        }
    }
    out
}

/// Combining marks of the Bengali block (vowel signs, nukta, hasanta …), which
/// `char::is_alphanumeric` does not count as letters.
pub(crate) fn is_mark(c: char) -> bool {
    matches!(c, '\u{0981}'..='\u{0983}' | '\u{09BC}' | '\u{09BE}'..='\u{09CD}' | '\u{09D7}' | '\u{09E2}' | '\u{09E3}' | '\u{200C}' | '\u{200D}')
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::words::{LakhWord, NegativeWord, TwentyWord};

    const BD: Locale = Locale::BnBd;
    const IN: Locale = Locale::BnIn;

    fn w(n: i128) -> String {
        to_words(n, BD, &Options::default())
    }

    /// CLDR `common/rbnf/bn.xml` `%spellout-cardinal` rules 0–99, copied
    /// verbatim (main branch, fetched 2026-12-17). Our overrides are asserted
    /// separately below, so this table stays a faithful copy of the source.
    const CLDR_0_99: [&str; 100] = [
        "শূন্য",
        "এক",
        "দুই",
        "তিন",
        "চার",
        "পাঁচ",
        "ছয়",
        "সাত",
        "আট",
        "নয়",
        "দশ",
        "এগারো",
        "বারো",
        "তেরো",
        "চৌদ্দ",
        "পনেরো",
        "ষোলো",
        "সতেরো",
        "আঠারো",
        "উনিশ",
        "কুড়ি",
        "একুশ",
        "বাইশ",
        "তেইশ",
        "চব্বিশ",
        "পঁচিশ",
        "ছাব্বিশ",
        "সাতাশ",
        "আঠাশ",
        "উনত্রিশ",
        "ত্রিশ",
        "একত্রিশ",
        "বত্রিশ",
        "তেত্রিশ",
        "চৌত্রিশ",
        "পঁয়ত্রিশ",
        "ছত্রিশ",
        "সাঁইত্রিশ",
        "আটত্রিশ",
        "উনচল্লিশ",
        "চল্লিশ",
        "একচল্লিশ",
        "বিয়াল্লিশ",
        "তেতাল্লিশ",
        "চুয়াল্লিশ",
        "পঁয়তাল্লিশ",
        "ছেচল্লিশ",
        "সাতচল্লিশ",
        "আটচল্লিশ",
        "উনপঞ্চাশ",
        "পঞ্চাশ",
        "একান্ন",
        "বায়ান্ন",
        "তিপান্ন",
        "চুয়ান্ন",
        "পঞ্চান্ন",
        "ছাপান্ন",
        "সাতান্ন",
        "আটান্ন",
        "উনষাট",
        "ষাট",
        "একষট্টি",
        "বাষট্টি",
        "তেষট্টি",
        "চৌষট্টি",
        "পঁয়ষট্টি",
        "ছেষট্টি",
        "সাতষট্টি",
        "আটষট্টি",
        "উনসত্তর",
        "সত্তর",
        "একাত্তর",
        "বাহাত্তর",
        "তিয়াত্তর",
        "চুয়াত্তর",
        "পঁচাত্তর",
        "ছিয়াত্তর",
        "সাতাত্তর",
        "আটাত্তর",
        "উনআশি",
        "আশি",
        "একাশি",
        "বিরাশি",
        "তিরাশি",
        "চুরাশি",
        "পঁচাশি",
        "ছিয়াশি",
        "সাতাশি",
        "অষ্টআশি",
        "উননব্বই",
        "নব্বই",
        "একানব্বই",
        "বিরানব্বই",
        "তিরানব্বই",
        "চুরানব্বই",
        "পঁচানব্বই",
        "ছিয়ানব্বই",
        "সাতানব্বই",
        "আটানব্বই",
        "নিরানব্বই",
    ];

    /// Where we deliberately differ from CLDR: (number, locale, our word).
    /// Reasons in `docs/numwords.md`.
    const OVERRIDES: [(i128, Locale, &str); 5] = [
        (20, BD, "বিশ"),
        (88, BD, "অষ্টাশি"),
        (88, IN, "অষ্টাশি"),
        (14, IN, "চোদ্দো"),
        (52, IN, "বাহান্ন"),
    ];

    #[test]
    fn cardinal_0_to_100_matches_cldr() {
        for locale in [BD, IN] {
            for (n, cldr) in (0i128..).zip(CLDR_0_99) {
                let want = OVERRIDES
                    .iter()
                    .find(|(m, l, _)| *m == n && *l == locale)
                    .map_or(cldr, |(_, _, word)| *word);
                assert_eq!(
                    to_words(n, locale, &Options::default()),
                    want,
                    "{n} {locale}"
                );
            }
            assert_eq!(to_words(100, locale, &Options::default()), "একশো");
        }
    }

    /// Independent spot checks against Wiktionary's Bengali number list and
    /// en/bn Wikipedia "Bengali numerals" (not CLDR).
    #[test]
    fn spot_checks_from_other_sources() {
        for (n, word) in [
            (11, "এগারো"),
            (16, "ষোলো"),
            (19, "উনিশ"),
            (21, "একুশ"),
            (29, "উনত্রিশ"),
            (30, "ত্রিশ"),
            (42, "বিয়াল্লিশ"),
            (73, "তিয়াত্তর"),
            (79, "উনআশি"),
            (88, "অষ্টাশি"),
            (89, "উননব্বই"),
            (99, "নিরানব্বই"),
        ] {
            assert_eq!(w(n), word, "{n}");
        }
    }

    #[test]
    fn hundreds_thousands_lakhs_crores() {
        assert_eq!(w(101), "একশো এক");
        assert_eq!(w(200), "দুইশো");
        assert_eq!(w(999), "নয়শো নিরানব্বই");
        assert_eq!(w(1000), "এক হাজার");
        assert_eq!(w(1001), "এক হাজার এক");
        assert_eq!(w(2025), "দুই হাজার পঁচিশ");
        assert_eq!(w(10_000), "দশ হাজার");
        assert_eq!(w(99_999), "নিরানব্বই হাজার নয়শো নিরানব্বই");
        assert_eq!(w(100_000), "এক লাখ");
        assert_eq!(w(150_000), "এক লাখ পঞ্চাশ হাজার");
        assert_eq!(w(10_000_000), "এক কোটি");
        assert_eq!(w(12_345_678), "এক কোটি তেইশ লাখ পঁয়তাল্লিশ হাজার ছয়শো আটাত্তর");
        assert_eq!(w(1_000_000_000), "একশো কোটি");
        assert_eq!(w(10_000_000_000), "এক হাজার কোটি");
        assert_eq!(w(100_000_000_000_000), "এক কোটি কোটি");
        assert_eq!(w(9_900_000_000_000_000), "নিরানব্বই কোটি কোটি");
        assert_eq!(
            w(9_999_999_999_999_999),
            "নিরানব্বই কোটি নিরানব্বই লাখ নিরানব্বই হাজার নয়শো নিরানব্বই কোটি নিরানব্বই লাখ নিরানব্বই হাজার নয়শো নিরানব্বই"
        );
    }

    #[test]
    fn negatives_and_extremes() {
        assert_eq!(w(-5), "মাইনাস পাঁচ");
        assert_eq!(w(-100_000), "মাইনাস এক লাখ");
        let o = Options {
            negative: Some(NegativeWord::Rin),
            ..Options::default()
        };
        assert_eq!(to_words(-5, BD, &o), "ঋণ পাঁচ");
        assert!(w(i128::MIN).starts_with("মাইনাস "));
        assert!(w(i128::MAX).ends_with("সাতশো সাতাশ"), "{}", w(i128::MAX)); // ...727
        assert!(!w(i128::MAX).contains("  "));
    }

    #[test]
    fn locale_and_options() {
        let d = Options::default();
        assert_eq!(to_words(120_000, IN, &d), "এক লক্ষ কুড়ি হাজার");
        assert_eq!(to_words(14, IN, &d), "চোদ্দো");
        let mut o = Options {
            lakh: Some(LakhWord::Lakkho),
            twenty: Some(TwentyWord::Kuri),
            ..Options::default()
        };
        assert_eq!(to_words(120_000, BD, &o), "এক লক্ষ কুড়ি হাজার");
        o.lakh = Some(LakhWord::Lakh);
        o.twenty = Some(TwentyWord::Bish);
        assert_eq!(to_words(120_000, IN, &o), "এক লাখ বিশ হাজার");
    }

    #[test]
    fn number_strings() {
        let n = |s: &str| number_words(s, BD, &Options::default());
        assert_eq!(n("3.14").unwrap(), "তিন দশমিক এক চার");
        assert_eq!(n("০.৫").unwrap(), "শূন্য দশমিক পাঁচ");
        assert_eq!(n("-12.05").unwrap(), "মাইনাস বারো দশমিক শূন্য পাঁচ");
        assert_eq!(n("1,00,000").unwrap(), "এক লাখ");
        assert_eq!(n("১,২৫,০০০.৫০").unwrap(), "এক লাখ পঁচিশ হাজার দশমিক পাঁচ শূন্য");
        assert_eq!(n("100,000").unwrap(), "এক লাখ");
        assert_eq!(n("+7").unwrap(), "সাত");
        assert_eq!(n(" 42 ").unwrap(), "বিয়াল্লিশ");
        assert_eq!(n("−3").unwrap(), "মাইনাস তিন"); // U+2212 minus sign
        for bad in [
            "", "-", "1.2.3", "1,2,3", "12a", "1e5", ".5", "5.", "NaN", "1,0000",
        ] {
            assert_eq!(n(bad), Err(Error::InvalidNumber(bad.to_owned())), "{bad:?}");
        }
        // Too large for i128: read digit by digit instead of failing.
        let big = "1".repeat(45);
        assert!(n(&big).unwrap().starts_with("এক এক এক"));
    }

    #[test]
    fn ordinals() {
        let o = |n| ordinal(n, BD, &Options::default());
        let want = [
            "শূন্যতম",
            "প্রথম",
            "দ্বিতীয়",
            "তৃতীয়",
            "চতুর্থ",
            "পঞ্চম",
            "ষষ্ঠ",
            "সপ্তম",
            "অষ্টম",
            "নবম",
            "দশম",
            "এগারোতম",
        ];
        for (n, word) in (0u128..).zip(want) {
            assert_eq!(o(n), word, "{n}");
        }
        assert_eq!(o(20), "বিশতম");
        assert_eq!(o(21), "একুশতম");
        assert_eq!(o(100), "একশোতম");
        assert_eq!(o(1000), "এক হাজারতম");
        assert_eq!(ordinal(20, IN, &Options::default()), "কুড়িতম");
    }

    #[test]
    fn years() {
        let y = |n| year_words(n, BD, &Options::default());
        assert_eq!(y(1971), "উনিশশো একাত্তর");
        assert_eq!(y(1900), "উনিশশো");
        assert_eq!(y(1905), "উনিশশো পাঁচ");
        assert_eq!(y(1100), "এগারোশো");
        assert_eq!(y(1431), "চৌদ্দশো একত্রিশ"); // Bengali calendar year
        assert_eq!(y(1099), "এক হাজার নিরানব্বই");
        assert_eq!(y(2000), "দুই হাজার");
        assert_eq!(y(2025), "দুই হাজার পঁচিশ");
        assert_eq!(y(2100), "দুই হাজার একশো");
        assert_eq!(y(476), "চারশো ছিয়াত্তর");
        assert_eq!(year_words(1431, IN, &Options::default()), "চোদ্দোশো একত্রিশ");
    }

    #[test]
    fn date_days() {
        let d = |n| date_day_words(n, BD, &Options::default());
        let want = [
            "পয়লা",
            "দোসরা",
            "তেসরা",
            "চৌঠা",
            "পাঁচই",
            "ছয়ই",
            "সাতই",
            "আটই",
            "নয়ই",
            "দশই",
            "এগারোই",
            "বারোই",
            "তেরোই",
            "চৌদ্দই",
            "পনেরোই",
            "ষোলোই",
            "সতেরোই",
            "আঠারোই",
            "উনিশে",
            "বিশে",
            "একুশে",
            "বাইশে",
            "তেইশে",
            "চব্বিশে",
            "পঁচিশে",
            "ছাব্বিশে",
            "সাতাশে",
            "আঠাশে",
            "উনত্রিশে",
            "ত্রিশে",
            "একত্রিশে",
        ];
        for (n, word) in (1u8..).zip(want) {
            assert_eq!(d(n).as_deref(), Some(word), "{n}");
        }
        assert_eq!(d(0), None);
        assert_eq!(d(32), None);
        // bn-IN: same forms, 14 with its West Bengal spelling; 20 stays বিশে.
        assert_eq!(
            date_day_words(14, IN, &Options::default()).as_deref(),
            Some("চোদ্দোই")
        );
        assert_eq!(
            date_day_words(20, IN, &Options::default()).as_deref(),
            Some("বিশে")
        );
    }

    #[test]
    fn digits() {
        assert_eq!(digits_words("০১৭", BD), "শূন্য এক সাত");
        assert_eq!(
            digits_words("+880 1712-345", IN),
            "প্লাস আট আট শূন্য এক সাত এক দুই তিন চার পাঁচ"
        );
        assert_eq!(digits_words("ABCPD1234E", BD), "ABCPD এক দুই তিন চার E");
        assert_eq!(digits_words("", BD), "");
    }
}
