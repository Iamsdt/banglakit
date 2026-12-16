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
        if !text.chars().any(|c| is_candidate(c, ascii)) {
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

/// True if `c` could be changed by this rule (cheap pre-scan).
fn is_candidate(c: char, ascii: bool) -> bool {
    matches!(c, '|' | DARI | DOUBLE_DARI)
        || (ascii
            && matches!(
                c,
                '\u{201C}'
                    | '\u{201D}'
                    | '\u{2018}'
                    | '\u{2019}'
                    | '\u{2014}'
                    | '\u{2013}'
                    | '\u{2026}'
            ))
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
}
