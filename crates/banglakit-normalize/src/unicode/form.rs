//! `form` rule: Unicode normalization to NFC or NFKC (UAX #15).

use std::borrow::Cow;

use crate::config::Form;
use crate::rule::{Context, Rule, RuleId};
use unicode_normalization::{IsNormalized, UnicodeNormalization, is_nfc_quick, is_nfkc_quick};

/// Applies Unicode normalization (NFC, or NFKC when configured) so that equal text has one encoding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormRule {
    form: Form,
}

impl FormRule {
    /// A rule that applies `form`.
    pub const fn new(form: Form) -> Self {
        Self { form }
    }

    /// The normalization form this rule applies.
    pub const fn form(&self) -> Form {
        self.form
    }
}

impl Rule for FormRule {
    fn id(&self) -> RuleId {
        RuleId::Form
    }

    fn description(&self) -> &'static str {
        "Applies Unicode normalization (NFC, or NFKC when configured) so that equal text has one encoding."
    }

    fn apply<'a>(&self, text: &'a str, _ctx: &Context) -> Cow<'a, str> {
        // U+09DC/09DD/09DF are composition exclusions: strict NFC would split them on every
        // pass and the `nukta` rule would join them again, so clean text would never be a
        // fixed point. They are starters, so normalizing the segments between them and
        // keeping them as-is equals NFC up to those three letters; `nukta` then picks the style.
        if !text.contains(is_nukta_letter) {
            return self.normalize_segment(text);
        }
        let mut out = String::with_capacity(text.len());
        let mut changed = false;
        let mut rest = text;
        while let Some(pos) = rest.find(is_nukta_letter) {
            let (seg, tail) = rest.split_at(pos);
            let norm = self.normalize_segment(seg);
            changed |= matches!(norm, Cow::Owned(_));
            out.push_str(&norm);
            let letter = tail.chars().next().unwrap_or_default();
            out.push(letter);
            rest = &tail[letter.len_utf8()..];
        }
        let norm = self.normalize_segment(rest);
        changed |= matches!(norm, Cow::Owned(_));
        out.push_str(&norm);
        if changed {
            Cow::Owned(out)
        } else {
            Cow::Borrowed(text)
        }
    }
}

const fn is_nukta_letter(c: char) -> bool {
    matches!(c, '\u{09DC}' | '\u{09DD}' | '\u{09DF}')
}

impl FormRule {
    fn normalize_segment<'a>(&self, text: &'a str) -> Cow<'a, str> {
        // Fast path: the quick check answers "yes" for most already-normal text.
        let quick = match self.form {
            Form::Nfc => is_nfc_quick(text.chars()),
            Form::Nfkc => is_nfkc_quick(text.chars()),
        };
        if quick == IsNormalized::Yes {
            return Cow::Borrowed(text);
        }
        let normalized: String = match self.form {
            Form::Nfc => text.nfc().collect(),
            Form::Nfkc => text.nfkc().collect(),
        };
        // "Maybe" can still be normal; keep the input borrowed when nothing changed.
        if normalized == text {
            Cow::Borrowed(text)
        } else {
            Cow::Owned(normalized)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use banglakit_core::Locale;

    fn run(form: Form, s: &str) -> Cow<'_, str> {
        FormRule::new(form).apply(s, &Context::new(Locale::BnBd))
    }

    #[test]
    fn id_and_description() {
        let rule = FormRule::new(Form::Nfc);
        assert_eq!(rule.id(), RuleId::Form);
        assert!(rule.description().ends_with('.'));
        assert_eq!(rule.form(), Form::Nfc);
    }

    #[test]
    fn composes_two_part_vowel_signs() {
        assert_eq!(
            run(Form::Nfc, "\u{0995}\u{09C7}\u{09BE}"),
            "\u{0995}\u{09CB}"
        );
        assert_eq!(
            run(Form::Nfc, "\u{0995}\u{09C7}\u{09D7}"),
            "\u{0995}\u{09CC}"
        );
    }

    #[test]
    fn keeps_precomposed_nukta_letters() {
        // Composition exclusions are left for the `nukta` rule; the rest is still normalized.
        assert!(matches!(run(Form::Nfc, "\u{09DF}"), Cow::Borrowed(_)));
        assert!(matches!(
            run(Form::Nfc, "বা\u{09DC}ি \u{09DD}"),
            Cow::Borrowed(_)
        ));
        assert_eq!(
            run(Form::Nfc, "\u{09DF}\u{0995}\u{09C7}\u{09BE}"),
            "\u{09DF}\u{0995}\u{09CB}"
        );
        assert_eq!(run(Form::Nfc, "\u{09AF}\u{09BC}"), "\u{09AF}\u{09BC}");
    }

    #[test]
    fn reorders_nukta_before_hasanta() {
        assert_eq!(
            run(Form::Nfc, "\u{0995}\u{09CD}\u{09BC}"),
            "\u{0995}\u{09BC}\u{09CD}"
        );
    }

    #[test]
    fn nfkc_folds_compatibility_chars() {
        assert_eq!(run(Form::Nfkc, "\u{FF21}"), "A");
        assert_eq!(run(Form::Nfkc, "\u{FF21}\u{FF11}"), "A1");
        assert_eq!(
            run(Form::Nfkc, "\u{09E7}\u{00A0}\u{099F}"),
            "\u{09E7} \u{099F}"
        );
        assert_eq!(
            run(Form::Nfc, "\u{FF21}"),
            "\u{FF21}",
            "NFC keeps compatibility chars"
        );
    }

    #[test]
    fn already_normal_is_borrowed() {
        for form in [Form::Nfc, Form::Nfkc] {
            for s in [
                "",
                "বাংলাদেশ",
                "hello",
                "\u{0995}\u{09CB}",
                "ক\u{09CD}\u{200D}ষ",
            ] {
                assert!(matches!(run(form, s), Cow::Borrowed(_)), "{form:?} {s:?}");
            }
        }
    }

    #[test]
    fn idempotent() {
        for form in [Form::Nfc, Form::Nfkc] {
            for s in [
                "\u{0995}\u{09C7}\u{09BE}",
                "\u{0995}\u{09C7}\u{09D7}",
                "\u{09DF}\u{09DC}\u{09DD}",
                "\u{0995}\u{09CD}\u{09BC}",
                "\u{FF21}\u{FF11}\u{00A0}\u{2026}\u{FB01}",
                "বাংলা",
            ] {
                let once = run(form, s).into_owned();
                assert_eq!(run(form, &once), once.as_str(), "{form:?} {s:?}");
            }
        }
    }
}
