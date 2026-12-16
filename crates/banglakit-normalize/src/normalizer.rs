//! [`Normalizer`]: runs an ordered list of rules over text.

use std::borrow::Cow;
use std::fmt;

use banglakit_core::Locale;
use rayon::prelude::*;

use crate::config::{Config, DigitStyle, Profile, PunctStyle, Replace};
use crate::rule::{Context, Rule, RuleId};
use crate::text::{DigitsRule, PunctuationRule, WhitespaceRule};
use crate::unicode::{FormRule, KhandaTaRule, NuktaRule, SignOrderRule, ZeroWidthRule};
use crate::web::{EmailRule, EmojiRule, UrlRule};

/// Batches smaller than this run on the calling thread; rayon overhead is not worth it.
const PARALLEL_MIN: usize = 64;

/// One step reported by [`Normalizer::explain`]: a rule that changed the text.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Change {
    /// The rule that made the change.
    pub rule: RuleId,
    /// Text before the rule ran.
    pub before: String,
    /// Text after the rule ran.
    pub after: String,
}

/// Cleans text by running an ordered list of [`Rule`]s.
///
/// Built from a [`Config`] with [`Normalizer::new`] (rules in the fixed order of
/// [`RuleId::ALL`]), or from any list of rules with [`Normalizer::with_rules`].
/// Build it once and reuse it; it is `Send + Sync`.
///
/// ```
/// use banglakit_normalize::{Config, Locale, Normalizer, Profile};
///
/// let n = Normalizer::new(Locale::BnBd, Config::from_profile(Profile::Standard));
/// let out = n.clean("বাংলা");
/// assert_eq!(out, "বাংলা");
/// for (id, what) in n.rules() {
///     println!("{id}: {what}");
/// }
/// ```
pub struct Normalizer {
    ctx: Context,
    rules: Vec<Box<dyn Rule>>,
}

impl Normalizer {
    /// A normalizer with the built-in rules that `config` enables, in this fixed order:
    /// `form`, `khanda_ta`, `zero_width`, `sign_order`, `nukta`, `email`, `url`,
    /// `emoji`, `digits`, `punctuation`, `whitespace` (see [`RuleId::ALL`]).
    ///
    /// Options set to `Keep` (and `collapse_whitespace = false`) do not build their
    /// rule; rules in `config.disabled` are skipped.
    pub fn new(locale: Locale, config: Config) -> Self {
        let Config {
            form,
            nukta,
            digits,
            emails,
            urls,
            emoji,
            punctuation,
            collapse_whitespace,
            disabled,
        } = config;
        // Order here is the pipeline order; keep it equal to `RuleId::ALL`.
        let candidates: [(RuleId, Option<Box<dyn Rule>>); 11] = [
            (RuleId::Form, Some(Box::new(FormRule::new(form)))),
            (RuleId::KhandaTa, Some(Box::new(KhandaTaRule::new()))),
            (RuleId::ZeroWidth, Some(Box::new(ZeroWidthRule::new()))),
            (RuleId::SignOrder, Some(Box::new(SignOrderRule::new()))),
            (RuleId::Nukta, Some(Box::new(NuktaRule::new(nukta)))),
            (RuleId::Email, replace_rule(emails, EmailRule::new)),
            (RuleId::Url, replace_rule(urls, UrlRule::new)),
            (RuleId::Emoji, replace_rule(emoji, EmojiRule::new)),
            (
                RuleId::Digits,
                (digits != DigitStyle::Keep).then(|| boxed(DigitsRule::new(digits))),
            ),
            (
                RuleId::Punctuation,
                (punctuation != PunctStyle::Keep).then(|| boxed(PunctuationRule::new(punctuation))),
            ),
            (
                RuleId::Whitespace,
                collapse_whitespace.then(|| boxed(WhitespaceRule::new())),
            ),
        ];
        let rules = candidates
            .into_iter()
            .filter(|(id, _)| !disabled.contains(id))
            .filter_map(|(_, rule)| rule)
            .collect();
        Self::with_rules(locale, rules)
    }

    /// A normalizer that runs exactly `rules`, in the given order.
    ///
    /// Use it to reorder, drop or add rules, built-in ones (e.g.
    /// [`unicode::FormRule`](crate::unicode::FormRule)) or your own.
    pub fn with_rules(locale: Locale, rules: Vec<Box<dyn Rule>>) -> Self {
        Self {
            ctx: Context::new(locale),
            rules,
        }
    }

    /// The locale passed to every rule.
    pub const fn locale(&self) -> Locale {
        self.ctx.locale
    }

    /// Cleans `text`. Returns `Cow::Borrowed` when no rule changed it.
    pub fn clean<'a>(&self, text: &'a str) -> Cow<'a, str> {
        let mut out = Cow::Borrowed(text);
        for rule in &self.rules {
            out = match out {
                Cow::Borrowed(s) => rule.apply(s, &self.ctx),
                Cow::Owned(s) => match rule.apply(&s, &self.ctx) {
                    Cow::Borrowed(_) => Cow::Owned(s),
                    Cow::Owned(changed) => Cow::Owned(changed),
                },
            };
        }
        out
    }

    /// Cleans every text, in parallel for large batches. Output order and
    /// content equal calling [`clean`](Self::clean) on each item.
    pub fn clean_batch<S: AsRef<str> + Sync>(&self, texts: &[S]) -> Vec<String> {
        let one = |t: &S| self.clean(t.as_ref()).into_owned();
        if texts.len() < PARALLEL_MIN {
            texts.iter().map(one).collect()
        } else {
            texts.par_iter().map(one).collect()
        }
    }

    /// Runs the pipeline and lists each rule that changed the text, in order.
    /// The last `after` (if any) equals [`clean`](Self::clean)'s output.
    pub fn explain(&self, text: &str) -> Vec<Change> {
        let mut changes = Vec::new();
        let mut current = text.to_owned();
        for rule in &self.rules {
            if let Cow::Owned(after) = rule.apply(&current, &self.ctx) {
                if after != current {
                    let before = std::mem::replace(&mut current, after);
                    changes.push(Change {
                        rule: rule.id(),
                        before,
                        after: current.clone(),
                    });
                }
            }
        }
        changes
    }

    /// The rules this normalizer runs, in order, as `(id, description)`.
    pub fn rules(&self) -> Vec<(RuleId, &'static str)> {
        self.rules
            .iter()
            .map(|r| (r.id(), r.description()))
            .collect()
    }
}

impl fmt::Debug for Normalizer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let ids: Vec<RuleId> = self.rules.iter().map(|r| r.id()).collect();
        f.debug_struct("Normalizer")
            .field("locale", &self.ctx.locale)
            .field("rules", &ids)
            .finish()
    }
}

fn boxed<R: Rule + 'static>(rule: R) -> Box<dyn Rule> {
    Box::new(rule)
}

/// The rule for a `Replace` option, or `None` for `Keep`.
fn replace_rule<R: Rule + 'static>(r: Replace, make: fn(Replace) -> R) -> Option<Box<dyn Rule>> {
    match r {
        Replace::Keep => None,
        other => Some(boxed(make(other))),
    }
}

/// Cleans `text` with the `Standard` profile. Build a [`Normalizer`] once
/// instead when cleaning many texts.
///
/// ```
/// use banglakit_normalize::{clean, Locale};
///
/// assert_eq!(clean("বাংলা", Locale::BnBd), "বাংলা");
/// ```
pub fn clean(text: &str, locale: Locale) -> String {
    Normalizer::new(locale, Config::from_profile(Profile::Standard))
        .clean(text)
        .into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Test-only rule: ASCII-uppercases the text.
    struct Upper;

    impl Rule for Upper {
        fn id(&self) -> RuleId {
            RuleId::Custom("upper")
        }
        fn description(&self) -> &'static str {
            "Uppercase ASCII letters."
        }
        fn apply<'a>(&self, text: &'a str, _ctx: &Context) -> Cow<'a, str> {
            if text.bytes().any(|b| b.is_ascii_lowercase()) {
                Cow::Owned(text.to_ascii_uppercase())
            } else {
                Cow::Borrowed(text)
            }
        }
    }

    fn standard() -> Normalizer {
        Normalizer::new(Locale::BnBd, Config::from_profile(Profile::Standard))
    }

    #[test]
    fn empty_input() {
        assert_eq!(standard().clean(""), "");
        assert_eq!(standard().explain(""), Vec::<Change>::new());
    }

    #[test]
    fn blank_input_becomes_empty() {
        assert_eq!(standard().clean("   "), "");
        assert_eq!(standard().clean(" \t\r\n "), "");
    }

    #[test]
    fn clean_text_is_borrowed() {
        let n = Normalizer::with_rules(Locale::BnBd, vec![Box::new(Upper)]);
        let out = n.clean("ABC");
        assert!(matches!(out, Cow::Borrowed("ABC")));
    }

    #[test]
    fn changed_text_is_owned() {
        let n = Normalizer::with_rules(Locale::BnBd, vec![Box::new(Upper)]);
        assert_eq!(n.clean("abc"), "ABC");
    }

    #[test]
    fn explain_lists_only_changing_rules() {
        let n = Normalizer::with_rules(Locale::BnBd, vec![Box::new(Upper), Box::new(Upper)]);
        let changes = n.explain("ab");
        assert_eq!(
            changes,
            vec![Change {
                rule: RuleId::Custom("upper"),
                before: "ab".into(),
                after: "AB".into(),
            }]
        );
    }

    #[test]
    fn rule_order_is_fixed() {
        for p in [Profile::Minimal, Profile::Standard, Profile::Mt] {
            let n = Normalizer::new(Locale::BnBd, Config::from_profile(p));
            let ids: Vec<RuleId> = n.rules().into_iter().map(|(id, _)| id).collect();
            let mut pos = 0;
            for id in &ids {
                let found = RuleId::ALL[pos..].iter().position(|x| x == id);
                assert!(found.is_some(), "{ids:?} is not in pipeline order");
                pos += found.unwrap_or(0) + 1;
            }
        }
    }

    #[test]
    fn all_options_on_builds_every_rule_in_order() {
        let mut c = Config::from_profile(Profile::Mt);
        c.digits = DigitStyle::Ascii;
        c.emails = Replace::Remove;
        c.urls = Replace::Token("<URL>".into());
        c.emoji = Replace::Remove;
        let n = Normalizer::new(Locale::BnIn, c);
        let ids: Vec<RuleId> = n.rules().into_iter().map(|(id, _)| id).collect();
        assert_eq!(
            ids,
            vec![
                RuleId::Form,
                RuleId::KhandaTa,
                RuleId::ZeroWidth,
                RuleId::SignOrder,
                RuleId::Nukta,
                RuleId::Email,
                RuleId::Url,
                RuleId::Emoji,
                RuleId::Digits,
                RuleId::Punctuation,
                RuleId::Whitespace,
            ]
        );
        assert_eq!(ids, RuleId::ALL.to_vec());
        assert_eq!(n.locale(), Locale::BnIn);
    }

    #[test]
    fn keep_options_skip_their_rules() {
        let n = Normalizer::new(Locale::BnBd, Config::from_profile(Profile::Minimal));
        let ids: Vec<RuleId> = n.rules().into_iter().map(|(id, _)| id).collect();
        assert_eq!(
            ids,
            vec![
                RuleId::Form,
                RuleId::KhandaTa,
                RuleId::ZeroWidth,
                RuleId::SignOrder,
                RuleId::Nukta
            ]
        );
    }

    #[test]
    fn disabled_rules_are_skipped() {
        let mut c = Config::from_profile(Profile::Standard);
        c.disabled = vec![RuleId::ZeroWidth, RuleId::Whitespace];
        let n = Normalizer::new(Locale::BnBd, c);
        let ids: Vec<RuleId> = n.rules().into_iter().map(|(id, _)| id).collect();
        assert!(!ids.contains(&RuleId::ZeroWidth));
        assert!(!ids.contains(&RuleId::Whitespace));
        assert!(ids.contains(&RuleId::Form));
    }

    #[test]
    fn every_rule_has_a_description() {
        let mut c = Config::from_profile(Profile::Mt);
        c.digits = DigitStyle::Bengali;
        c.emails = Replace::Remove;
        c.urls = Replace::Remove;
        c.emoji = Replace::Remove;
        for (id, d) in Normalizer::new(Locale::BnBd, c).rules() {
            assert!(d.ends_with('.') && d.len() > 15, "{id}: {d:?}");
        }
    }

    #[test]
    fn clean_batch_matches_clean() {
        let n = Normalizer::with_rules(Locale::BnBd, vec![Box::new(Upper)]);
        let inputs: Vec<String> = (0..1000)
            .map(|i| {
                if i % 3 == 0 {
                    format!("abc {i}")
                } else {
                    format!("বাংলা {i}")
                }
            })
            .collect();
        let batch = n.clean_batch(&inputs);
        let single: Vec<String> = inputs.iter().map(|s| n.clean(s).into_owned()).collect();
        assert_eq!(batch, single);
        assert_eq!(n.clean_batch::<&str>(&[]), Vec::<String>::new());
    }

    #[test]
    fn free_clean_uses_standard_profile() {
        assert_eq!(clean("বাংলা", Locale::BnBd), standard().clean("বাংলা"));
    }

    #[test]
    fn normalizer_is_send_sync() {
        const fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<Normalizer>();
        assert_send_sync::<Config>();
        assert_send_sync::<Change>();
    }

    #[test]
    fn debug_lists_rules() {
        let n = Normalizer::with_rules(Locale::BnBd, vec![Box::new(Upper)]);
        let s = format!("{n:?}");
        assert!(s.contains("upper") && s.contains("BnBd"), "{s}");
    }
}
