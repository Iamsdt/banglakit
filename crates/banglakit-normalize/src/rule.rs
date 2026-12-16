//! The [`Rule`] trait, rule ids and the per-call [`Context`].

use std::borrow::Cow;
use std::fmt;
use std::str::FromStr;

use banglakit_core::{Error, Locale};

/// Identifies a rule. Built-in ids are listed in pipeline order in [`RuleId::ALL`].
///
/// `Display` and `FromStr` use the `snake_case` names shown in each variant's docs;
/// these are the names the Python API uses (e.g. in `disable=[...]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
pub enum RuleId {
    /// `"form"`: Unicode normalization form (NFC or NFKC).
    Form,
    /// `"khanda_ta"`: ta + hasanta + ZWJ becomes khanda ta (U+09CE).
    KhandaTa,
    /// `"zero_width"`: drops stray zero-width characters, keeps meaningful joiners.
    ZeroWidth,
    /// `"sign_order"`: fixes the order of Bengali signs and drops duplicated signs.
    SignOrder,
    /// `"nukta"`: composes or decomposes the nukta letters (U+09DC, U+09DD, U+09DF).
    Nukta,
    /// `"email"`: removes or replaces e-mail addresses.
    Email,
    /// `"url"`: removes or replaces URLs.
    Url,
    /// `"emoji"`: removes or replaces emoji.
    Emoji,
    /// `"digits"`: converts digits between Bengali and ASCII.
    Digits,
    /// `"punctuation"`: normalizes dari and other punctuation.
    Punctuation,
    /// `"whitespace"`: collapses spaces, unifies line endings, trims.
    Whitespace,
    /// A user-defined rule passed to [`Normalizer::with_rules`](crate::Normalizer::with_rules);
    /// the string is its display name. Never produced by `FromStr`.
    Custom(&'static str),
}

impl RuleId {
    /// All built-in rules, in the fixed order the pipeline runs them.
    pub const ALL: [Self; 11] = [
        Self::Form,
        Self::KhandaTa,
        Self::ZeroWidth,
        Self::SignOrder,
        Self::Nukta,
        Self::Email,
        Self::Url,
        Self::Emoji,
        Self::Digits,
        Self::Punctuation,
        Self::Whitespace,
    ];

    /// The `snake_case` name of this rule (e.g. `"khanda_ta"`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Form => "form",
            Self::KhandaTa => "khanda_ta",
            Self::ZeroWidth => "zero_width",
            Self::SignOrder => "sign_order",
            Self::Nukta => "nukta",
            Self::Digits => "digits",
            Self::Email => "email",
            Self::Url => "url",
            Self::Emoji => "emoji",
            Self::Punctuation => "punctuation",
            Self::Whitespace => "whitespace",
            Self::Custom(name) => name,
        }
    }
}

impl fmt::Display for RuleId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(self.as_str())
    }
}

impl FromStr for RuleId {
    type Err = Error;

    /// Parses a built-in rule name (exact `snake_case` match).
    ///
    /// # Errors
    ///
    /// [`Error::UnknownRule`] if `s` is not the name of a built-in rule.
    fn from_str(s: &str) -> Result<Self, Error> {
        Self::ALL
            .into_iter()
            .find(|id| id.as_str() == s)
            .ok_or_else(|| Error::UnknownRule(s.to_owned()))
    }
}

/// Per-call information passed to every rule.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Context {
    /// Locale of the text being cleaned.
    pub locale: Locale,
}

impl Context {
    /// A context for `locale`.
    pub const fn new(locale: Locale) -> Self {
        Self { locale }
    }
}

/// One named, documented cleanup step.
///
/// Contract for implementors:
/// - `apply` returns `Cow::Borrowed` exactly when the text is unchanged, so clean
///   text costs no allocation and [`explain`](crate::Normalizer::explain) can tell
///   which rules acted;
/// - `apply` never panics, for any input;
/// - `apply` is idempotent: applying it to its own output changes nothing.
///
/// # Examples
///
/// ```
/// use std::borrow::Cow;
/// use banglakit_normalize::{Context, Locale, Normalizer, Rule, RuleId};
///
/// struct Lowercase;
///
/// impl Rule for Lowercase {
///     fn id(&self) -> RuleId {
///         RuleId::Custom("lowercase")
///     }
///     fn description(&self) -> &'static str {
///         "Lowercases ASCII letters."
///     }
///     fn apply<'a>(&self, text: &'a str, _ctx: &Context) -> Cow<'a, str> {
///         if text.bytes().any(|b| b.is_ascii_uppercase()) {
///             Cow::Owned(text.to_ascii_lowercase())
///         } else {
///             Cow::Borrowed(text)
///         }
///     }
/// }
///
/// let n = Normalizer::with_rules(Locale::BnBd, vec![Box::new(Lowercase)]);
/// assert_eq!(n.clean("ABC বাংলা"), "abc বাংলা");
/// ```
pub trait Rule: Send + Sync {
    /// The rule's id, used by [`explain`](crate::Normalizer::explain) and to disable it.
    fn id(&self) -> RuleId;
    /// One sentence saying what the rule changes.
    fn description(&self) -> &'static str;
    /// Applies the rule; returns `Cow::Borrowed(text)` iff nothing changed.
    fn apply<'a>(&self, text: &'a str, ctx: &Context) -> Cow<'a, str>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rule_id_display_is_snake_case() {
        let expected = [
            (RuleId::Form, "form"),
            (RuleId::KhandaTa, "khanda_ta"),
            (RuleId::ZeroWidth, "zero_width"),
            (RuleId::SignOrder, "sign_order"),
            (RuleId::Nukta, "nukta"),
            (RuleId::Email, "email"),
            (RuleId::Url, "url"),
            (RuleId::Emoji, "emoji"),
            (RuleId::Digits, "digits"),
            (RuleId::Punctuation, "punctuation"),
            (RuleId::Whitespace, "whitespace"),
        ];
        assert_eq!(RuleId::ALL.len(), expected.len());
        for (id, s) in expected {
            assert_eq!(id.to_string(), s);
            assert_eq!(s.parse::<RuleId>(), Ok(id));
        }
    }

    #[test]
    fn rule_id_all_is_pipeline_order() {
        let mut sorted = RuleId::ALL;
        sorted.sort();
        assert_eq!(sorted, RuleId::ALL);
        assert_eq!(RuleId::ALL[0], RuleId::Form);
        assert_eq!(RuleId::ALL[10], RuleId::Whitespace);
        // Digits runs after the web rules so it never rewrites digits inside URLs/e-mails.
        let pos = |id| RuleId::ALL.iter().position(|x| *x == id);
        assert!(pos(RuleId::Digits) > pos(RuleId::Emoji));
        assert_eq!(pos(RuleId::Digits), Some(8));
    }

    #[test]
    fn rule_id_rejects_unknown() {
        assert_eq!(
            "nope".parse::<RuleId>(),
            Err(Error::UnknownRule("nope".into()))
        );
        assert!("Form".parse::<RuleId>().is_err());
    }

    #[test]
    fn custom_rule_id_displays_its_name() {
        assert_eq!(RuleId::Custom("lowercase").to_string(), "lowercase");
    }

    #[test]
    fn context_carries_locale() {
        assert_eq!(Context::new(Locale::BnIn).locale, Locale::BnIn);
        assert_eq!(Context::default().locale, Locale::BnBd);
    }
}
