//! `whitespace` rule: collapses spaces, unifies line endings and trims the text.

use std::borrow::Cow;

use crate::chars::{is_horizontal_space, is_line_break};
use crate::rule::{Context, Rule, RuleId};

/// Turns Unicode spaces into ASCII space, CRLF into LF, collapses runs of spaces and blank lines, and trims each line and the whole text.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WhitespaceRule;

impl WhitespaceRule {
    /// The rule (it has no options).
    pub const fn new() -> Self {
        Self
    }
}

impl Rule for WhitespaceRule {
    fn id(&self) -> RuleId {
        RuleId::Whitespace
    }

    fn description(&self) -> &'static str {
        "Turns Unicode spaces into ASCII space, CRLF into LF, collapses runs of spaces and blank lines, and trims each line and the whole text."
    }

    fn apply<'a>(&self, text: &'a str, _ctx: &Context) -> Cow<'a, str> {
        if is_clean(text) {
            return Cow::Borrowed(text);
        }
        Cow::Owned(collapse(text))
    }
}

/// What a character is for line cleanup.
enum Kind {
    Newline,
    Space,
    Other,
}

fn kind(c: char) -> Kind {
    match c {
        c if is_line_break(c) => Kind::Newline,
        c if is_horizontal_space(c) => Kind::Space,
        _ => Kind::Other,
    }
}

/// True if `text` is already in cleaned form (so no allocation is needed).
fn is_clean(text: &str) -> bool {
    let mut prev: Option<char> = None;
    let mut newlines = 0usize;
    for c in text.chars() {
        match c {
            ' ' => {
                if matches!(prev, None | Some(' ' | '\n')) {
                    return false;
                }
            }
            '\n' => {
                if matches!(prev, None | Some(' ')) {
                    return false;
                }
                newlines += 1;
                if newlines > 2 {
                    return false;
                }
            }
            c if c.is_whitespace() => return false,
            _ => {}
        }
        if c != '\n' {
            newlines = 0;
        }
        prev = Some(c);
    }
    !matches!(prev, Some(' ' | '\n'))
}

fn collapse(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut pending_space = false;
    let mut pending_newlines = 0usize;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match kind(c) {
            Kind::Newline => {
                if c == '\r' && chars.peek() == Some(&'\n') {
                    continue; // the LF of this CRLF counts
                }
                pending_newlines += 1;
                pending_space = false;
            }
            Kind::Space => pending_space = true,
            Kind::Other => {
                if !out.is_empty() {
                    if pending_newlines > 0 {
                        out.push('\n');
                        if pending_newlines > 1 {
                            out.push('\n');
                        }
                    } else if pending_space {
                        out.push(' ');
                    }
                }
                pending_space = false;
                pending_newlines = 0;
                out.push(c);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn id_and_description() {
        let rule = WhitespaceRule::new();
        assert_eq!(rule.id(), RuleId::Whitespace);
        assert!(rule.description().ends_with('.'));
    }

    fn ws(s: &str) -> String {
        let rule = WhitespaceRule::new();
        let ctx = Context::default();
        let once = rule.apply(s, &ctx).into_owned();
        let twice = rule.apply(&once, &ctx);
        assert!(matches!(twice, Cow::Borrowed(_)), "not idempotent on {s:?}");
        once
    }

    #[test]
    fn collapses_runs() {
        assert_eq!(ws("এক  \t দুই"), "এক দুই");
        assert_eq!(ws("  a  "), "a");
    }

    #[test]
    fn crlf_and_unicode_spaces() {
        assert_eq!(ws("এক\u{00A0}দুই"), "এক দুই");
        assert_eq!(ws("এক\u{2009}দুই"), "এক দুই");
        assert_eq!(ws("এক\u{3000}দুই"), "এক দুই");
        assert_eq!(ws("a\r\nb"), "a\nb");
        assert_eq!(ws("a\rb"), "a\nb");
        assert_eq!(ws("a\u{2028}b\u{2029}c\u{0085}d"), "a\nb\nc\nd");
        assert_eq!(ws("a\u{000B}b\u{000C}c"), "a b c");
        assert_eq!(ws("a\r\n\r\n\r\nb"), "a\n\nb");
    }

    #[test]
    fn newlines_and_trimming() {
        assert_eq!(ws("a\n\n\n\nb"), "a\n\nb");
        assert_eq!(ws("a\n\nb"), "a\n\nb");
        assert_eq!(ws("a \n b \n\n \n c"), "a\nb\n\nc");
        assert_eq!(ws("\n\n a \n\n"), "a");
    }

    #[test]
    fn blank_input_becomes_empty() {
        assert_eq!(ws("   "), "");
        assert_eq!(ws("\n\t "), "");
        assert_eq!(ws(" \t\r\n "), "");
        assert_eq!(ws(""), "");
    }

    #[test]
    fn joiners_are_not_whitespace() {
        let s = "\u{09B0}\u{200D}\u{09CD}\u{09AF} \u{200C} \u{200B}";
        assert_eq!(ws(s), s.trim_end_matches(' '));
        assert_eq!(ws("\u{200D}"), "\u{200D}");
        assert_eq!(ws(" \u{200D} "), "\u{200D}");
    }

    #[test]
    fn clean_text_is_borrowed() {
        let ctx = Context::default();
        for s in ["", "a b", "a\nb", "a\n\nb", "বাংলা"] {
            assert!(
                matches!(WhitespaceRule::new().apply(s, &ctx), Cow::Borrowed(_)),
                "{s:?}"
            );
        }
    }
}
