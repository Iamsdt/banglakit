//! `email` rule: removes or replaces e-mail addresses.

use std::borrow::Cow;

use crate::config::Replace;
use crate::rule::{Context, Rule, RuleId};
use regex::Regex;
use std::sync::LazyLock;

/// Practical subset of RFC 5322: ASCII local part, dotted ASCII domain, TLD of 2+ letters.
///
/// Bengali digits (U+09E6..=U+09EF) count as digits: `digits` (which runs later)
/// may turn them into ASCII, and an address must be found the same way on a
/// second `clean`. ZWJ/ZWNJ glued to the end belong to the address: `zero_width`
/// keeps a joiner after a Latin letter, and once the address is replaced that
/// joiner would be stray. The URL pattern absorbs them too.
static EMAIL: LazyLock<Regex> = LazyLock::new(|| {
    const D: &str = r"0-9\x{09E6}-\x{09EF}";
    let pattern = format!(
        r"[A-Za-z{D}._%+\-]+@(?:[A-Za-z{D}](?:[A-Za-z{D}\-]*[A-Za-z{D}])?\.)+[A-Za-z]{{2,}}[\x{{200C}}\x{{200D}}]*"
    );
    Regex::new(&pattern).expect("email pattern is valid")
});

/// Removes e-mail addresses or replaces each one with a token, as configured.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmailRule {
    replace: Replace,
}

impl EmailRule {
    /// A rule that applies `replace`.
    pub fn new(replace: Replace) -> Self {
        Self { replace }
    }

    /// What this rule does with each e-mail address.
    pub fn replace(&self) -> &Replace {
        &self.replace
    }
}

impl Rule for EmailRule {
    fn id(&self) -> RuleId {
        RuleId::Email
    }

    fn description(&self) -> &'static str {
        "Removes e-mail addresses or replaces each one with a token, as configured."
    }

    fn apply<'a>(&self, text: &'a str, _ctx: &Context) -> Cow<'a, str> {
        let replacement = match &self.replace {
            Replace::Keep => return Cow::Borrowed(text),
            Replace::Remove => " ",
            Replace::Token(t) => t.as_str(),
        };
        // Fast path: no '@', no e-mail.
        if !text.contains('@') {
            return Cow::Borrowed(text);
        }
        EMAIL.replace_all(text, regex::NoExpand(replacement))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use banglakit_core::Locale;

    #[test]
    fn id_and_description() {
        let rule = EmailRule::new(Replace::Token("<EMAIL>".into()));
        assert_eq!(rule.id(), RuleId::Email);
        assert!(rule.description().ends_with('.'));
    }

    fn run(replace: Replace, text: &str) -> String {
        EmailRule::new(replace)
            .apply(text, &Context::new(Locale::BnBd))
            .into_owned()
    }

    fn token() -> Replace {
        Replace::Token("<EMAIL>".into())
    }

    #[test]
    fn token_replaces() {
        assert_eq!(run(token(), "mail me@example.com now"), "mail <EMAIL> now");
        assert_eq!(
            run(
                token(),
                "\u{0987}\u{09AE}\u{09C7}\u{0987}\u{09B2}: info@shop.com.bd\u{0964}"
            ),
            "\u{0987}\u{09AE}\u{09C7}\u{0987}\u{09B2}: <EMAIL>\u{0964}"
        );
        assert_eq!(run(token(), "a.b+c@x-y.co.uk."), "<EMAIL>.");
    }

    #[test]
    fn bengali_digits_count_as_digits() {
        // Regression (proptest): "a@b০0www.b.org" was no address until Digits
        // made the ০ ASCII; a second pass then found one.
        assert_eq!(run(token(), "a@b\u{09E6}0www.b.org"), "<EMAIL>");
        assert_eq!(run(token(), "\u{09E7}\u{09E8}@x.com"), "<EMAIL>");
    }

    #[test]
    fn trailing_joiners_go_with_the_address() {
        assert_eq!(
            run(token(), "me@x.com\u{200D}\u{200C}\u{0995}"),
            "<EMAIL>\u{0995}"
        );
    }

    #[test]
    fn remove_leaves_one_space() {
        assert_eq!(
            run(Replace::Remove, "mail me@example.com now"),
            "mail   now"
        );
        assert_eq!(run(Replace::Remove, "a@b.com"), " ");
    }

    #[test]
    fn keep_and_non_emails_are_borrowed() {
        for t in [
            "mail me@example.com",
            "@rahim",
            "a @ b.com",
            "no at sign",
            "x@y",
            "",
        ] {
            let out = EmailRule::new(token()).apply(t, &Context::new(Locale::BnBd));
            if t == "mail me@example.com" {
                assert!(matches!(out, Cow::Owned(_)));
            } else {
                assert!(matches!(out, Cow::Borrowed(_)), "{t:?}");
            }
        }
        assert_eq!(run(Replace::Keep, "me@example.com"), "me@example.com");
    }

    #[test]
    fn idempotent() {
        for t in ["mail me@example.com now", "a@b.com b@c.org", "x"] {
            for r in [token(), Replace::Remove] {
                let once = run(r.clone(), t);
                assert_eq!(run(r, &once), once);
            }
        }
    }
}
