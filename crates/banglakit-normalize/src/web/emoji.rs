//! `emoji` rule: removes or replaces emoji, one whole emoji sequence at a time.

use std::borrow::Cow;

use crate::config::Replace;
use crate::rule::{Context, Rule, RuleId};
use unicode_segmentation::UnicodeSegmentation;

use crate::chars;

/// True if `c` can be part of an emoji cluster; used to skip text with no emoji quickly.
fn may_be_emoji(c: char) -> bool {
    !c.is_ascii()
        && (chars::is_emoji_start(c)
            || chars::is_emoji_presentation(c)
            || c == '\u{20E3}'
            || c == '\u{FE0F}')
}

/// Same answer as `text.chars().any(may_be_emoji)`, without decoding most chars.
///
/// Every char that [`may_be_emoji`] accepts is U+00A9, U+00AE (UTF-8 lead byte 0xC2)
/// or at least U+203C (lead byte 0xE2 or above), so only chars with those lead bytes
/// are decoded; Bengali letters (lead byte 0xE0) and ASCII are skipped byte by byte.
fn has_emoji_candidate(text: &str) -> bool {
    text.bytes().enumerate().any(|(i, b)| {
        (b == 0xC2 || b >= 0xE2) && text[i..].chars().next().is_some_and(may_be_emoji)
    })
}

/// Removes emoji or replaces each emoji sequence (with modifiers, flags and ZWJ joins) with a token, as configured.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmojiRule {
    replace: Replace,
}

impl EmojiRule {
    /// A rule that applies `replace`.
    pub fn new(replace: Replace) -> Self {
        Self { replace }
    }

    /// What this rule does with each emoji sequence.
    pub fn replace(&self) -> &Replace {
        &self.replace
    }
}

impl Rule for EmojiRule {
    fn id(&self) -> RuleId {
        RuleId::Emoji
    }

    fn description(&self) -> &'static str {
        "Removes emoji or replaces each emoji sequence (with modifiers, flags and ZWJ joins) with a token, as configured."
    }

    fn apply<'a>(&self, text: &'a str, _ctx: &Context) -> Cow<'a, str> {
        let replacement = match &self.replace {
            Replace::Keep => return Cow::Borrowed(text),
            Replace::Remove => " ",
            Replace::Token(t) => t.as_str(),
        };
        if !has_emoji_candidate(text) {
            return Cow::Borrowed(text);
        }
        let mut out = String::with_capacity(text.len());
        let mut changed = false;
        // Each emoji cluster gets its own replacement; adjacent emoji are not merged.
        for g in text.graphemes(true) {
            if chars::is_emoji_cluster(g) {
                out.push_str(replacement);
                changed = true;
            } else if let Some(i) = g.find(chars::is_emoji_modifier) {
                // A skin tone glued to something that cannot take one (`"অ🏽"`,
                // `"#️⃣🏽"` are single clusters): the part before it is judged on
                // its own (it has no modifier, so it is a whole cluster), and the
                // modifier tail is its own emoji. A second pass sees the same split.
                let head = &g[..i];
                if chars::is_emoji_cluster(head) {
                    out.push_str(replacement);
                } else {
                    out.push_str(head);
                }
                out.push_str(replacement);
                changed = true;
            } else {
                out.push_str(g);
            }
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

    #[test]
    fn id_and_description() {
        let rule = EmojiRule::new(Replace::Token("<EMOJI>".into()));
        assert_eq!(rule.id(), RuleId::Emoji);
        assert!(rule.description().ends_with('.'));
    }

    fn run(replace: Replace, text: &str) -> String {
        EmojiRule::new(replace)
            .apply(text, &Context::new(Locale::BnBd))
            .into_owned()
    }

    fn token() -> Replace {
        Replace::Token("<EMOJI>".into())
    }

    #[test]
    fn skin_tone_glued_to_a_letter_keeps_the_letter() {
        // Regression (proptest): "অ\u{200C}অ🏽" lost the second অ (one grapheme
        // with the modifier), leaving a stray ZWNJ for a second pass to remove.
        assert_eq!(run(token(), "\u{0985}\u{1F3FD}"), "\u{0985}<EMOJI>");
        assert_eq!(run(token(), "a\u{1F3FD}b"), "a<EMOJI>b");
        assert_eq!(run(Replace::Remove, "\u{0985}\u{1F3FD}"), "\u{0985} ");
        assert_eq!(run(token(), "#\u{FE0F}\u{20E3}\u{1F3FD}"), "<EMOJI><EMOJI>");
    }

    #[test]
    fn token_replaces_whole_sequences() {
        assert_eq!(
            run(
                token(),
                "\u{09AD}\u{09BE}\u{09B2}\u{09CB} \u{1F44D}\u{1F3FD}"
            ),
            "\u{09AD}\u{09BE}\u{09B2}\u{09CB} <EMOJI>"
        );
        for e in [
            "\u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467}",
            "\u{1F1E7}\u{1F1E9}",
            "#\u{FE0F}\u{20E3}",
            "\u{2764}\u{FE0F}\u{200D}\u{1F525}",
            "\u{1F600}",
        ] {
            assert_eq!(run(token(), &format!("a{e}b")), "a<EMOJI>b", "{e:?}");
        }
    }

    #[test]
    fn consecutive_emoji_each_get_a_token() {
        assert_eq!(run(token(), "\u{1F600}\u{1F600}"), "<EMOJI><EMOJI>");
        assert_eq!(run(Replace::Remove, "\u{1F600}\u{1F600}"), "  ");
    }

    #[test]
    fn remove_leaves_one_space() {
        assert_eq!(run(Replace::Remove, "a\u{1F44D}b"), "a b");
    }

    #[test]
    fn text_symbols_and_plain_text_untouched() {
        for t in [
            "\u{00A9} \u{00AE} \u{2122}",
            "123 # *",
            "\u{09B0}\u{200D}\u{09CD}\u{09AF}\u{09BE}\u{09AC}",
            "\u{09B0}\u{09CD}\u{200D}\u{09AF}",
            "plain text",
            "",
        ] {
            let out = EmojiRule::new(token()).apply(t, &Context::new(Locale::BnBd));
            assert!(matches!(out, Cow::Borrowed(_)), "{t:?}");
        }
        assert_eq!(run(Replace::Keep, "\u{1F600}"), "\u{1F600}");
    }

    #[test]
    fn candidate_scan_matches_char_check() {
        // Exhaustive over all scalar values, alone and after a Bengali letter.
        for c in (0..=0x10_FFFF).filter_map(char::from_u32) {
            let alone = c.to_string();
            assert_eq!(has_emoji_candidate(&alone), may_be_emoji(c), "{c:?}");
            let after = format!("\u{0995}{c}a");
            assert_eq!(has_emoji_candidate(&after), may_be_emoji(c), "{c:?}");
        }
    }

    #[test]
    fn idempotent() {
        for t in ["a\u{1F44D}\u{1F3FD} b \u{1F1E7}\u{1F1E9}", "\u{00A9}", "x"] {
            for r in [token(), Replace::Remove] {
                let once = run(r.clone(), t);
                assert_eq!(run(r, &once), once);
            }
        }
    }
}
