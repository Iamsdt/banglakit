//! `digits` rule: converts digits between Bengali (০-৯) and ASCII (0-9).

use std::borrow::Cow;

use crate::chars::{BENGALI_DIGITS, DARI, DOUBLE_DARI, is_bengali_digit};
use crate::config::DigitStyle;
use crate::rule::{Context, Rule, RuleId};

/// Converts Bengali digits to ASCII digits, or ASCII digits to Bengali digits, as configured.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DigitsRule {
    style: DigitStyle,
}

impl DigitsRule {
    /// A rule that applies `style`.
    pub const fn new(style: DigitStyle) -> Self {
        Self { style }
    }

    /// The digit style this rule produces.
    pub const fn style(&self) -> DigitStyle {
        self.style
    }
}

impl Rule for DigitsRule {
    fn id(&self) -> RuleId {
        RuleId::Digits
    }

    fn description(&self) -> &'static str {
        "Converts Bengali digits to ASCII digits, or ASCII digits to Bengali digits, as configured."
    }

    fn apply<'a>(&self, text: &'a str, _ctx: &Context) -> Cow<'a, str> {
        match self.style {
            DigitStyle::Keep => Cow::Borrowed(text),
            DigitStyle::Ascii => to_ascii(text),
            DigitStyle::Bengali => to_bengali(text),
        }
    }
}

/// ASCII digit to the Bengali digit with the same value.
fn bengali_digit(c: char) -> char {
    BENGALI_DIGITS[usize::from(c as u8 - b'0')]
}

fn to_ascii(text: &str) -> Cow<'_, str> {
    if !text.chars().any(is_bengali_digit) {
        return Cow::Borrowed(text);
    }
    Cow::Owned(
        text.chars()
            .map(|c| {
                if is_bengali_digit(c) {
                    // U+09E6 + n has the value n; the offset is at most 9.
                    char::from_digit(c as u32 - 0x09E6, 10).unwrap_or(c)
                } else {
                    c
                }
            })
            .collect(),
    )
}

/// True if a whitespace-delimited token looks like (part of) a URL or e-mail
/// address, or has an ASCII letter (so `COVID-19`, `A4`, `mp3` stay as written).
fn is_protected_token(token: &str) -> bool {
    token.contains("://")
        || token.contains("www.")
        || token.contains('@')
        || token.bytes().any(|b| b.is_ascii_alphabetic())
}

/// True for chars that end a token: whitespace and dari / double dari. Dari
/// counts because Punctuation (which runs later) adds or removes spaces next to
/// it; with dari as a separator those edits never change a token, so a second
/// `clean` makes the same decisions.
fn is_separator(c: char) -> bool {
    c.is_whitespace() || c == DARI || c == DOUBLE_DARI
}

fn to_bengali(text: &str) -> Cow<'_, str> {
    if !text.bytes().any(|b| b.is_ascii_digit()) {
        return Cow::Borrowed(text);
    }
    let mut out = String::with_capacity(text.len() + text.len() / 4);
    let mut changed = false;
    let mut rest = text;
    while !rest.is_empty() {
        // One separator run, then one token.
        let ws_end = rest.find(|c: char| !is_separator(c)).unwrap_or(rest.len());
        out.push_str(&rest[..ws_end]);
        rest = &rest[ws_end..];
        let tok_end = rest.find(is_separator).unwrap_or(rest.len());
        let token = &rest[..tok_end];
        if !is_protected_token(token) && token.bytes().any(|b| b.is_ascii_digit()) {
            changed = true;
            out.extend(token.chars().map(|c| {
                if c.is_ascii_digit() {
                    bengali_digit(c)
                } else {
                    c
                }
            }));
        } else {
            out.push_str(token);
        }
        rest = &rest[tok_end..];
    }
    if changed {
        Cow::Owned(out)
    } else {
        Cow::Borrowed(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn id_and_description() {
        let rule = DigitsRule::new(DigitStyle::Ascii);
        assert_eq!(rule.id(), RuleId::Digits);
        assert!(rule.description().ends_with('.'));
    }

    #[track_caller]
    fn run(style: DigitStyle, s: &str) -> String {
        let rule = DigitsRule::new(style);
        let ctx = Context::default();
        let once = rule.apply(s, &ctx).into_owned();
        let twice = rule.apply(&once, &ctx);
        assert!(matches!(twice, Cow::Borrowed(_)), "not idempotent on {s:?}");
        once
    }

    #[test]
    fn ascii_converts_bengali_digits() {
        assert_eq!(run(DigitStyle::Ascii, "১২৩"), "123");
        assert_eq!(
            run(DigitStyle::Ascii, "\u{09F3}\u{09EB}\u{09E6}\u{09E6}"),
            "\u{09F3}500"
        );
        assert_eq!(
            run(DigitStyle::Ascii, "https://a.com/২০২৬"),
            "https://a.com/2026"
        );
    }

    #[test]
    fn bengali_converts_ascii_digits() {
        assert_eq!(run(DigitStyle::Bengali, "123"), "১২৩");
        assert_eq!(run(DigitStyle::Bengali, "সাল 2026-এ"), "সাল ২০২৬-এ");
        assert_eq!(run(DigitStyle::Bengali, "(123)"), "(১২৩)");
    }

    #[test]
    fn bengali_skips_urls_and_emails() {
        for s in [
            "https://a.com/2026",
            "see www.a.com/2026 ok",
            "user12@x.com",
            "x@y.com 7",
        ] {
            let out = run(DigitStyle::Bengali, s);
            if s.ends_with(" 7") {
                assert_eq!(out, "x@y.com ৭");
            } else {
                assert_eq!(out, s);
            }
        }
    }

    #[test]
    fn bengali_skips_latin_adjacent_digits() {
        for s in ["COVID-19", "A4", "mp3", "H2O", "(COVID-19)", "3D"] {
            assert_eq!(run(DigitStyle::Bengali, s), s);
        }
        assert_eq!(run(DigitStyle::Bengali, "iPhone 15"), "iPhone ১৫");
    }

    #[test]
    fn dari_separates_tokens() {
        // Regression (proptest): "0।অA" kept 0 (one token with a Latin letter);
        // Punctuation then added a space after the dari and a second pass
        // converted it.
        assert_eq!(
            run(DigitStyle::Bengali, "0\u{0964}\u{0985}A"),
            "০\u{0964}\u{0985}A"
        );
        assert_eq!(
            run(DigitStyle::Bengali, "0\u{0965}https://a.com"),
            "০\u{0965}https://a.com"
        );
        assert_eq!(run(DigitStyle::Bengali, "A4\u{0964}"), "A4\u{0964}");
    }

    #[test]
    fn untouched_things_stay_borrowed() {
        let ctx = Context::default();
        for (style, s) in [
            (DigitStyle::Ascii, "no digits"),
            (DigitStyle::Ascii, "123 \u{0966}"),
            (DigitStyle::Bengali, "১২৩ বাংলা"),
            (DigitStyle::Keep, "১২৩ 123"),
            (DigitStyle::Bengali, ""),
        ] {
            assert!(matches!(
                DigitsRule::new(style).apply(s, &ctx),
                Cow::Borrowed(_)
            ));
        }
        // Devanagari digits and full-width digits stay.
        assert_eq!(
            run(DigitStyle::Ascii, "\u{0967}\u{FF11}"),
            "\u{0967}\u{FF11}"
        );
    }

    #[test]
    fn whitespace_preserved_in_bengali_mode() {
        assert_eq!(
            run(DigitStyle::Bengali, " 1\t2\n\u{00A0}3 "),
            " ১\t২\n\u{00A0}৩ "
        );
    }
}
