//! `khanda_ta` rule: the old spelling ta + hasanta + ZWJ becomes khanda ta (U+09CE).

use std::borrow::Cow;

use crate::chars::{HASANTA, KHANDA_TA, TA, ZWJ};
use crate::rule::{Context, Rule, RuleId};

/// Replaces ta + hasanta + ZWJ (U+09A4 U+09CD U+200D) with khanda ta (U+09CE).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct KhandaTaRule;

impl KhandaTaRule {
    /// The rule (it has no options).
    pub const fn new() -> Self {
        Self
    }
}

/// True for invisible characters that `zero_width` deletes (U+200B, U+FEFF, U+2060, U+00AD).
const fn is_removable_invisible(c: char) -> bool {
    matches!(c, '\u{200B}' | '\u{FEFF}' | '\u{2060}' | '\u{00AD}')
}

/// Skips removable invisibles from `i`; returns the index of the first other char.
fn skip_invisibles(chars: &[char], mut i: usize) -> usize {
    while chars.get(i).is_some_and(|&c| is_removable_invisible(c)) {
        i += 1;
    }
    i
}

/// Matches `TA I* HASANTA (HASANTA | I)* ZWJ (ZWJ | I)*` at `start`; returns the end index.
///
/// A repeated hasanta is accepted because `sign_order` (which runs later)
/// collapses it; otherwise `ত্্‍` would become `ত্‍` and only a second `clean`
/// would turn it into khanda ta.
fn match_old_khanda_ta(chars: &[char], start: usize) -> Option<usize> {
    let mut i = skip_invisibles(chars, start + 1);
    if chars.get(i) != Some(&HASANTA) {
        return None;
    }
    while chars
        .get(i)
        .is_some_and(|&c| c == HASANTA || is_removable_invisible(c))
    {
        i += 1;
    }
    if chars.get(i) != Some(&ZWJ) {
        return None;
    }
    i += 1;
    while chars
        .get(i)
        .is_some_and(|&c| c == ZWJ || is_removable_invisible(c))
    {
        i += 1;
    }
    Some(i)
}

impl Rule for KhandaTaRule {
    fn id(&self) -> RuleId {
        RuleId::KhandaTa
    }

    fn description(&self) -> &'static str {
        "Replaces ta + hasanta + ZWJ (U+09A4 U+09CD U+200D) with khanda ta (U+09CE)."
    }

    fn apply<'a>(&self, text: &'a str, _ctx: &Context) -> Cow<'a, str> {
        // Fast path: the old spelling needs both a ta and a ZWJ.
        if !(text.contains(TA) && text.contains(ZWJ)) {
            return Cow::Borrowed(text);
        }
        let chars: Vec<char> = text.chars().collect();
        let mut out = String::with_capacity(text.len());
        let mut changed = false;
        let mut i = 0;
        while i < chars.len() {
            if chars[i] == TA {
                if let Some(end) = match_old_khanda_ta(&chars, i) {
                    out.push(KHANDA_TA);
                    changed = true;
                    i = end;
                    continue;
                }
            }
            out.push(chars[i]);
            i += 1;
        }
        if changed {
            Cow::Owned(out)
        } else {
            Cow::Borrowed(text)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use banglakit_core::Locale;

    fn run(s: &str) -> Cow<'_, str> {
        KhandaTaRule::new().apply(s, &Context::new(Locale::BnBd))
    }

    #[test]
    fn id_and_description() {
        let rule = KhandaTaRule::new();
        assert_eq!(rule.id(), RuleId::KhandaTa);
        assert!(rule.description().ends_with('.'));
    }

    #[test]
    fn converts_old_spelling() {
        assert_eq!(run("উ\u{09A4}\u{09CD}\u{200D}সব"), "উৎসব");
        assert_eq!(
            run("\u{09B9}\u{09A0}\u{09BE}\u{09A4}\u{09CD}\u{200D}"),
            "\u{09B9}\u{09A0}\u{09BE}\u{09CE}"
        );
        assert_eq!(
            run("\u{09A4}\u{09CD}\u{200D}\u{09A4}\u{09CD}\u{200D}"),
            "\u{09CE}\u{09CE}"
        );
    }

    #[test]
    fn k1_skips_invisibles_and_repeated_zwj() {
        assert_eq!(run("\u{09A4}\u{09CD}\u{200D}\u{200D}"), "\u{09CE}");
        assert_eq!(run("\u{09A4}\u{09CD}\u{200B}\u{200D}"), "\u{09CE}");
        assert_eq!(
            run("\u{09A4}\u{200B}\u{09CD}\u{FEFF}\u{200D}\u{2060}\u{00AD}\u{200D}x"),
            "\u{09CE}x"
        );
    }

    #[test]
    fn accepts_repeated_hasanta() {
        // Regression (proptest): sign_order collapsed the hasanta pair after this
        // rule had run, so only a second clean made khanda ta.
        assert_eq!(
            run("\u{09A4}\u{09CD}\u{09CD}\u{200D}\u{0985}"),
            "\u{09CE}\u{0985}"
        );
        assert_eq!(run("\u{09A4}\u{09CD}\u{200B}\u{09CD}\u{200D}"), "\u{09CE}");
    }

    #[test]
    fn leaves_other_sequences() {
        for s in [
            "\u{09A4}\u{09CD}\u{09A4}",
            "\u{09A4}\u{09CD}\u{200C}\u{09A4}",
            "\u{09A4}\u{09CD}",
            "\u{09A4}\u{200D}",
            "\u{0995}\u{09CD}\u{200D}\u{09B7}",
            "\u{09A4}\u{09CD}\u{200C}\u{200D}",
            "\u{0924}\u{094D}\u{200D}",
            "বাংলা",
            "",
        ] {
            assert!(matches!(run(s), Cow::Borrowed(_)), "{s:?}");
        }
    }

    #[test]
    fn idempotent() {
        for s in [
            "উ\u{09A4}\u{09CD}\u{200D}সব",
            "\u{09A4}\u{09CD}\u{200D}\u{200D}",
            "\u{09A4}\u{09CD}\u{200B}\u{200D}",
            "\u{09A4}\u{09A4}\u{09CD}\u{200D}\u{09CD}\u{200D}",
            "\u{09A4}\u{09CD}\u{09A4}",
        ] {
            let once = run(s).into_owned();
            assert_eq!(run(&once), once.as_str(), "{s:?}");
        }
    }
}
