//! `punctuation` rule: normalizes dari and, in ASCII style, quotes, dashes and ellipsis.

use std::borrow::Cow;

use crate::chars::{DARI, DOUBLE_DARI, is_bengali, is_horizontal_space};
use crate::config::PunctStyle;
use crate::rule::{Context, Rule, RuleId};

/// Fixes dari spacing and look-alikes of dari and double dari, and in ASCII style maps curly quotes, dashes and ellipsis to ASCII.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PunctuationRule {
    style: PunctStyle,
}

impl PunctuationRule {
    /// A rule that applies `style`.
    pub const fn new(style: PunctStyle) -> Self {
        Self { style }
    }

    /// The punctuation style this rule applies.
    pub const fn style(&self) -> PunctStyle {
        self.style
    }
}

impl Rule for PunctuationRule {
    fn id(&self) -> RuleId {
        RuleId::Punctuation
    }

    fn description(&self) -> &'static str {
        "Fixes dari spacing and look-alikes of dari and double dari, and in ASCII style maps curly quotes, dashes and ellipsis to ASCII."
    }

    fn apply<'a>(&self, text: &'a str, _ctx: &Context) -> Cow<'a, str> {
        if self.style == PunctStyle::Keep {
            return Cow::Borrowed(text);
        }
        let ascii = self.style == PunctStyle::Ascii;
        if !may_change(text, ascii) {
            return Cow::Borrowed(text);
        }
        let out = rewrite(text, ascii);
        if out == text {
            Cow::Borrowed(text)
        } else {
            Cow::Owned(out)
        }
    }
}

/// False only if [`rewrite`] would return `text` unchanged (cheap, allocation-free
/// pre-check; true may still mean "no change").
///
/// Scans bytes for `|`, dari and double dari (UTF-8 `E0 A5 A4`/`E0 A5 A5`) and, in
/// ASCII style, the curly quotes, dashes and ellipsis (`E2 80 xx`). The rewrite can
/// only change text around one of these:
/// - a `|` becomes a dari only after a Bengali char;
/// - spaces are dropped only right before a dari;
/// - two daris merge only when one directly follows another dari, or follows spaces
///   (dropped first), or a `|` that became one;
/// - a space is added only after a dari followed by a letter.
///
/// Every stage after the first sees the input unchanged unless an earlier stage
/// already acted, which this check reports, so checking these spots in the input
/// is enough.
fn may_change(text: &str, ascii: bool) -> bool {
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'|' {
            if text[..i].chars().next_back().is_some_and(is_bengali) {
                return true;
            }
        } else if b == 0xE0 && bytes.get(i + 1) == Some(&0xA5) {
            if matches!(bytes.get(i + 2), Some(0xA4 | 0xA5)) {
                let prev = text[..i].chars().next_back();
                if prev.is_some_and(|p| p.is_whitespace() || p == '|' || is_dari(p)) {
                    return true;
                }
                let next = text[i + 3..].chars().next();
                if next.is_some_and(char::is_alphabetic) {
                    return true;
                }
            }
        } else if ascii
            && b == 0xE2
            && bytes.get(i + 1) == Some(&0x80)
            && matches!(
                bytes.get(i + 2),
                Some(0x9C | 0x9D | 0x98 | 0x99 | 0x94 | 0x93 | 0xA6)
            )
        {
            return true;
        }
        i += 1;
    }
    false
}

fn is_dari(c: char) -> bool {
    c == DARI || c == DOUBLE_DARI
}

#[allow(clippy::many_single_char_names)]
fn rewrite(text: &str, ascii: bool) -> String {
    let chars: Vec<char> = text.chars().collect();

    // Stage 1: pipe as dari (decided on the input), and ASCII-style look-alikes.
    let mut a = String::with_capacity(text.len());
    for (i, &c) in chars.iter().enumerate() {
        match c {
            '|' if i > 0
                && is_bengali(chars[i - 1])
                && chars.get(i + 1).is_none_or(|n| n.is_whitespace()) =>
            {
                a.push(DARI);
            }
            '\u{201C}' | '\u{201D}' if ascii => a.push('"'),
            '\u{2018}' | '\u{2019}' if ascii => a.push('\''),
            '\u{2014}' | '\u{2013}' if ascii => a.push('-'),
            '\u{2026}' if ascii => a.push_str("..."),
            _ => a.push(c),
        }
    }

    // Stage 2: drop horizontal spaces (any Unicode whitespace except line
    // breaks, so NBSP and thin space count) before a dari that follows
    // non-space text.
    let chars: Vec<char> = a.chars().collect();
    let mut b: Vec<char> = Vec::with_capacity(chars.len());
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if is_horizontal_space(c) {
            let mut j = i;
            while j < chars.len() && is_horizontal_space(chars[j]) {
                j += 1;
            }
            let before_ok = b.last().is_some_and(|p| !p.is_whitespace());
            if before_ok && j < chars.len() && is_dari(chars[j]) {
                i = j;
                continue;
            }
        }
        b.push(c);
        i += 1;
    }

    // Stage 3: exactly two dari in a row become one double dari.
    let mut c3: Vec<char> = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == DARI {
            let mut j = i;
            while j < b.len() && b[j] == DARI {
                j += 1;
            }
            if j - i == 2 {
                c3.push(DOUBLE_DARI);
            } else {
                c3.extend(&b[i..j]);
            }
            i = j;
        } else {
            c3.push(b[i]);
            i += 1;
        }
    }

    // Stage 4: one space after a dari when a letter follows directly.
    let mut out = String::with_capacity(text.len() + 8);
    for (i, &c) in c3.iter().enumerate() {
        out.push(c);
        if is_dari(c) && c3.get(i + 1).is_some_and(|n| n.is_alphabetic()) {
            out.push(' ');
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn id_and_description() {
        let rule = PunctuationRule::new(PunctStyle::Standard);
        assert_eq!(rule.id(), RuleId::Punctuation);
        assert!(rule.description().ends_with('.'));
    }

    #[track_caller]
    fn run(style: PunctStyle, s: &str) -> String {
        let rule = PunctuationRule::new(style);
        let ctx = Context::default();
        let once = rule.apply(s, &ctx).into_owned();
        let twice = rule.apply(&once, &ctx);
        assert!(matches!(twice, Cow::Borrowed(_)), "not idempotent on {s:?}");
        once
    }

    fn std(s: &str) -> String {
        run(PunctStyle::Standard, s)
    }

    #[test]
    fn standard_space_before_dari() {
        assert_eq!(std("কথা ।"), "কথা।");
        assert_eq!(std("কথা   ।"), "কথা।");
        assert_eq!(std("কথা ॥"), "কথা॥");
        assert_eq!(std("\n ।"), "\n ।");
    }

    #[test]
    fn unicode_spaces_before_dari() {
        // Regression (proptest): NBSP before dari survived, then Whitespace made
        // it a space, so the pipeline was not idempotent.
        assert_eq!(std("অ\u{00A0}।"), "অ।");
        assert_eq!(std("কথা\u{2009}\u{3000} ॥"), "কথা॥");
        assert_eq!(std("কথা\n।"), "কথা\n।");
    }

    #[test]
    fn standard_space_after_dari() {
        assert_eq!(std("কথা।এরপর"), "কথা। এরপর");
        assert_eq!(std("কথা। এরপর"), "কথা। এরপর");
        assert_eq!(std("কথা।\u{201D}"), "কথা।\u{201D}");
        assert_eq!(std("কথা।১২"), "কথা।১২");
        assert_eq!(std("কথা।"), "কথা।");
    }

    #[test]
    fn standard_pipe_as_dari() {
        assert_eq!(std("কথা|"), "কথা।");
        assert_eq!(std("কথা| এরপর"), "কথা। এরপর");
        assert_eq!(std("কথা|\nএরপর"), "কথা।\nএরপর");
        assert_eq!(std("a|b"), "a|b");
        assert_eq!(std("কথা |"), "কথা |");
        assert_eq!(std("কথা|বার"), "কথা|বার");
        assert_eq!(std("a|"), "a|");
    }

    #[test]
    fn standard_double_dari() {
        assert_eq!(std("।।"), "॥");
        assert_eq!(std("কথা ।।"), "কথা॥");
        assert_eq!(std("কথা। ।"), "কথা॥");
        assert_eq!(std("।।।"), "।।।");
        assert_eq!(std("কথা||"), "কথা||");
    }

    #[test]
    fn standard_leaves_quotes_and_dashes() {
        assert_eq!(
            std("\u{201C}হ্যাঁ\u{201D} \u{2014} \u{2026}"),
            "\u{201C}হ্যাঁ\u{201D} \u{2014} \u{2026}"
        );
    }

    #[test]
    fn ascii_style_maps_quotes_dashes_ellipsis() {
        let a = |s| run(PunctStyle::Ascii, s);
        assert_eq!(a("\u{201C}হ্যাঁ\u{201D}"), "\"হ্যাঁ\"");
        assert_eq!(a("\u{2018}x\u{2019} don\u{2019}t"), "'x' don't");
        assert_eq!(a("a\u{2014}b\u{2013}c"), "a-b-c");
        assert_eq!(a("wait\u{2026}"), "wait...");
        assert_eq!(a("কথা ।"), "কথা।");
        assert_eq!(a("কথা। \u{201D}"), "কথা। \"");
    }

    #[test]
    fn keep_and_clean_text_are_borrowed() {
        let ctx = Context::default();
        let keep = PunctuationRule::new(PunctStyle::Keep);
        assert!(matches!(keep.apply("কথা ।", &ctx), Cow::Borrowed(_)));
        let st = PunctuationRule::new(PunctStyle::Standard);
        for s in ["", "কথা। এরপর", "plain", "কথা॥", "a|b"] {
            assert!(matches!(st.apply(s, &ctx), Cow::Borrowed(_)), "{s:?}");
        }
    }

    fn punct_string() -> impl proptest::strategy::Strategy<Value = String> {
        use proptest::prelude::*;
        let ch = prop_oneof![
            8 => proptest::sample::select(&[
                DARI, DOUBLE_DARI, '|', ' ', ' ', '\u{00A0}', '\u{2009}', '\n', '\t', '\u{0995}',
                '\u{09BE}', '\u{09E7}', '\u{0985}', 'a', '1', '.', '\u{201C}', '\u{201D}',
                '\u{2018}', '\u{2019}', '\u{2014}', '\u{2013}', '\u{2026}', '\u{0965}',
                '\u{0966}', '\u{0915}', '\u{00E9}',
            ][..]),
            1 => any::<char>(),
        ];
        proptest::collection::vec(ch, 0..16).prop_map(|v| v.into_iter().collect())
    }

    proptest::proptest! {
        #![proptest_config(proptest::test_runner::Config {
            cases: std::env::var("PROPTEST_CASES")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(4096),
            failure_persistence: None,
            ..proptest::test_runner::Config::default()
        })]

        #[test]
        fn pre_check_never_misses_a_change(s in punct_string()) {
            for ascii in [false, true] {
                if !may_change(&s, ascii) {
                    proptest::prop_assert_eq!(rewrite(&s, ascii), s.clone(), "ascii={}", ascii);
                }
            }
        }
    }
}
