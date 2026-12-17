//! `url` rule: removes or replaces URLs.

use std::borrow::Cow;

use crate::config::Replace;
use crate::rule::{Context, Rule, RuleId};
use regex::Regex;
use std::sync::LazyLock;

/// A scheme (`http://`, `https://`) or `www.` prefix, then URL characters. The match cannot
/// contain whitespace, Bengali letters or signs, danda, `<`, `>`, double quotes (ASCII or
/// curly), U+201A/U+201B/U+201E/U+201F or guillemets, and cannot end in
/// `. , ; : ! ? ) ] '` or a curly single quote, so trailing punctuation stays outside.
///
/// Later rules must not move the end of a URL, or a second `clean` finds a different
/// one: Bengali digits are allowed (Digits may make them ASCII), and curly single
/// quotes behave exactly like `'` (ASCII punctuation style maps them to it).
///
/// The start needs an ASCII word boundary: `xhttp://` is not a URL, but one glued
/// to Bengali text (`দেখুনhttps://...`) or to an emoji is. A Unicode `\b` would
/// skip URLs after a Bengali vowel sign and then find them on a second `clean`,
/// once Emoji has replaced the char before.
static URL: LazyLock<Regex> = LazyLock::new(|| {
    const STOP: &str = r#"\s\x{0964}\x{0965}\x{0980}-\x{09E5}\x{09F0}-\x{09FF}<>"\x{201A}-\x{201F}\x{00AB}\x{00BB}"#;
    let pattern = format!(
        r"(?i)(?-u:\b)(?:https?://|www\.)(?:[^{STOP}]*[^{STOP}.,;:!?)\]'\x{{2018}}\x{{2019}}])"
    );
    Regex::new(&pattern).expect("url pattern is valid")
});

/// True if `text` contains `www` in any letter case.
fn has_www(text: &str) -> bool {
    text.as_bytes()
        .windows(3)
        .any(|w| w.eq_ignore_ascii_case(b"www"))
}

/// Removes URLs (with a scheme or starting with www.) or replaces each one with a token, as configured.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UrlRule {
    replace: Replace,
}

impl UrlRule {
    /// A rule that applies `replace`.
    pub fn new(replace: Replace) -> Self {
        Self { replace }
    }

    /// What this rule does with each URL.
    pub fn replace(&self) -> &Replace {
        &self.replace
    }
}

impl Rule for UrlRule {
    fn id(&self) -> RuleId {
        RuleId::Url
    }

    fn description(&self) -> &'static str {
        "Removes URLs (with a scheme or starting with www.) or replaces each one with a token, as configured."
    }

    fn apply<'a>(&self, text: &'a str, _ctx: &Context) -> Cow<'a, str> {
        let replacement = match &self.replace {
            Replace::Keep => return Cow::Borrowed(text),
            Replace::Remove => " ",
            Replace::Token(t) => t.as_str(),
        };
        // Fast path: a URL needs "://" (so ':') or "www".
        if !text.contains(':') && !has_www(text) {
            return Cow::Borrowed(text);
        }
        URL.replace_all(text, regex::NoExpand(replacement))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use banglakit_core::Locale;

    #[test]
    fn id_and_description() {
        let rule = UrlRule::new(Replace::Token("<URL>".into()));
        assert_eq!(rule.id(), RuleId::Url);
        assert!(rule.description().ends_with('.'));
    }

    fn run(replace: Replace, text: &str) -> String {
        UrlRule::new(replace)
            .apply(text, &Context::new(Locale::BnBd))
            .into_owned()
    }

    fn token() -> Replace {
        Replace::Token("<URL>".into())
    }

    #[test]
    fn token_replaces() {
        assert_eq!(
            run(
                token(),
                "\u{09A6}\u{09C7}\u{0996}\u{09C1}\u{09A8} https://example.com/x?a=1 \u{098F}\u{0996}\u{09BE}\u{09A8}\u{09C7}"
            ),
            "\u{09A6}\u{09C7}\u{0996}\u{09C1}\u{09A8} <URL> \u{098F}\u{0996}\u{09BE}\u{09A8}\u{09C7}"
        );
        assert_eq!(run(token(), "www.example.com"), "<URL>");
        assert_eq!(run(token(), "WWW.Example.com HTTP://A.com"), "<URL> <URL>");
        assert_eq!(run(token(), "http://a.b/c_(d)"), "<URL>)");
    }

    #[test]
    fn trailing_punctuation_excluded() {
        assert_eq!(run(token(), "https://a.com\u{0964}"), "<URL>\u{0964}");
        assert_eq!(run(token(), "https://a.com\u{0965}"), "<URL>\u{0965}");
        assert_eq!(run(token(), "(https://a.com)"), "(<URL>)");
        assert_eq!(run(token(), "[https://a.com]"), "[<URL>]");
        for p in [".", ",", ";", ":", "!", "?", "'", "\"", "\u{201D}"] {
            assert_eq!(
                run(token(), &format!("see https://a.com/x{p} ok")),
                format!("see <URL>{p} ok"),
                "{p}"
            );
        }
        assert_eq!(run(token(), "https://a.com/x?.,"), "<URL>?.,");
    }

    #[test]
    fn url_glued_to_bengali_or_emoji() {
        // Regression (proptest): "👍\u{09BE}https://a.com/x1" was not a URL until
        // Emoji replaced the cluster before it.
        assert_eq!(
            run(token(), "\u{1F44D}\u{09BE}https://a.com/x1"),
            "\u{1F44D}\u{09BE}<URL>"
        );
        assert_eq!(
            run(
                token(),
                "\u{09A6}\u{09C7}\u{0996}\u{09C1}\u{09A8}https://a.com"
            ),
            "\u{09A6}\u{09C7}\u{0996}\u{09C1}\u{09A8}<URL>"
        );
        assert_eq!(run(token(), "xhttps://a.com"), "xhttps://a.com");
    }

    #[test]
    fn curly_single_quotes_act_like_apostrophe() {
        // Regression (proptest): "http://\u{2018}০" was no URL, ASCII punctuation
        // made it "http://'0" and a second pass found one.
        assert_eq!(run(token(), "http://\u{2018}\u{09E6}"), "<URL>");
        assert_eq!(
            run(token(), "\u{2018}https://a.com\u{2019}"),
            "\u{2018}<URL>\u{2019}"
        );
        assert_eq!(run(token(), "https://a.com/it\u{2019}s"), "<URL>");
    }

    #[test]
    fn bengali_digits_belong_to_the_url() {
        // Regression (proptest): "http://০অ" was no URL, Digits made it "http://0অ",
        // and a second pass found one.
        assert_eq!(run(token(), "http://\u{09E6}\u{0985}"), "<URL>\u{0985}");
        assert_eq!(run(token(), "https://a.com/\u{09E8}\u{09E6}"), "<URL>");
    }

    #[test]
    fn bengali_letters_stop_a_url() {
        assert_eq!(
            run(
                token(),
                "https://a.com/x\u{098F}\u{0996}\u{09BE}\u{09A8}\u{09C7}"
            ),
            "<URL>\u{098F}\u{0996}\u{09BE}\u{09A8}\u{09C7}"
        );
    }

    #[test]
    fn remove_leaves_one_space() {
        assert_eq!(run(Replace::Remove, "see https://a.com now"), "see   now");
        assert_eq!(run(Replace::Remove, "www.a.com"), " ");
    }

    #[test]
    fn not_urls_are_borrowed() {
        for t in [
            "example.com",
            "U.S.A.",
            "http",
            "https://",
            "www.",
            "a: b",
            "",
            "wwwx",
        ] {
            let out = UrlRule::new(token()).apply(t, &Context::new(Locale::BnBd));
            assert!(matches!(out, Cow::Borrowed(_)), "{t:?}");
        }
        assert_eq!(run(Replace::Keep, "https://a.com"), "https://a.com");
    }

    #[test]
    fn idempotent() {
        for t in ["see https://a.com/x. ok", "www.a.com, http://b.org", "x"] {
            for r in [token(), Replace::Remove] {
                let once = run(r.clone(), t);
                assert_eq!(run(r, &once), once);
            }
        }
    }
}
