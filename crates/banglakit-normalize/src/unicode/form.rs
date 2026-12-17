//! `form` rule: Unicode normalization to NFC or NFKC (UAX #15).

use std::borrow::Cow;
use std::sync::LazyLock;

use crate::config::Form;
use crate::rule::{Context, Rule, RuleId};
use unicode_normalization::char::{
    canonical_combining_class, compose, decompose_canonical, decompose_compatible,
};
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
        //
        // Speed: the text is cut into chunks at normalization boundaries (UAX #15: before a
        // starter whose quick-check value is Yes, which nothing before it can combine with),
        // and only chunks that may not be normal are normalized. A quick-check "Maybe" char
        // (e.g. U+09BE, U+09D7, which only combine with U+09C7) does not force normalization
        // when the char just before it is a starter that has no decomposition and does not
        // compose with it, which is the common case in Bengali text.
        let table = self.table();
        let mut out = Chunked::new(text);
        let mut chunk_start = 0;
        let mut needs_norm = false;
        let mut last_ccc = 0u8;
        // The previous char, if it is a boundary starter with no decomposition.
        let mut prev_simple: Option<char> = None;
        for (i, c) in text.char_indices() {
            if c.is_ascii() {
                if needs_norm {
                    out.normalize(chunk_start..i, self.form);
                    needs_norm = false;
                }
                chunk_start = i;
                last_ccc = 0;
                prev_simple = Some(c);
                continue;
            }
            if is_nukta_letter(c) {
                // Kept as-is, and the text on each side is normalized on its own.
                if needs_norm {
                    out.normalize(chunk_start..i, self.form);
                    needs_norm = false;
                }
                chunk_start = i + c.len_utf8();
                last_ccc = 0;
                prev_simple = None;
                continue;
            }
            let p = table.get(c);
            if p.ccc == 0 && p.qc == Qc::Yes {
                if needs_norm {
                    out.normalize(chunk_start..i, self.form);
                    needs_norm = false;
                }
                chunk_start = i;
                last_ccc = 0;
                prev_simple = (!p.decomposes).then_some(c);
                continue;
            }
            if p.ccc != 0 && last_ccc > p.ccc {
                needs_norm = true;
            }
            match p.qc {
                Qc::Yes => {}
                Qc::No => needs_norm = true,
                Qc::Maybe => {
                    if p.decomposes || prev_simple.is_none_or(|s| compose(s, c).is_some()) {
                        needs_norm = true;
                    }
                }
            }
            last_ccc = p.ccc;
            prev_simple = None;
        }
        if needs_norm {
            out.normalize(chunk_start..text.len(), self.form);
        }
        out.finish()
    }
}

const fn is_nukta_letter(c: char) -> bool {
    matches!(c, '\u{09DC}' | '\u{09DD}' | '\u{09DF}')
}

impl FormRule {
    fn table(&self) -> &'static PropsTable {
        match self.form {
            Form::Nfc => &NFC_TABLE,
            Form::Nfkc => &NFKC_TABLE,
        }
    }
}

/// Output built lazily: stays borrowed until a chunk actually changes.
struct Chunked<'a> {
    text: &'a str,
    out: Option<String>,
    /// Bytes of `text` already accounted for in `out`.
    copied: usize,
}

impl<'a> Chunked<'a> {
    const fn new(text: &'a str) -> Self {
        Self {
            text,
            out: None,
            copied: 0,
        }
    }

    /// Normalizes `text[range]`; records it only if it changed.
    fn normalize(&mut self, range: std::ops::Range<usize>, form: Form) {
        let chunk = &self.text[range.clone()];
        let changed = match form {
            Form::Nfc => !chunk.nfc().eq(chunk.chars()),
            Form::Nfkc => !chunk.nfkc().eq(chunk.chars()),
        };
        if !changed {
            return;
        }
        let out = self
            .out
            .get_or_insert_with(|| String::with_capacity(self.text.len() + 16));
        out.push_str(&self.text[self.copied..range.start]);
        match form {
            Form::Nfc => out.extend(chunk.nfc()),
            Form::Nfkc => out.extend(chunk.nfkc()),
        }
        self.copied = range.end;
    }

    fn finish(self) -> Cow<'a, str> {
        match self.out {
            None => Cow::Borrowed(self.text),
            Some(mut out) => {
                out.push_str(&self.text[self.copied..]);
                Cow::Owned(out)
            }
        }
    }
}

/// Quick-check value of one char (UAX #15).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Qc {
    Yes,
    Maybe,
    No,
}

/// What the chunking loop needs to know about one char, for one form.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Props {
    ccc: u8,
    qc: Qc,
    /// The char's own decomposition (canonical for NFC, compatibility for NFKC) is not itself.
    decomposes: bool,
}

impl Props {
    fn compute(c: char, form: Form) -> Self {
        let quick = match form {
            Form::Nfc => is_nfc_quick(std::iter::once(c)),
            Form::Nfkc => is_nfkc_quick(std::iter::once(c)),
        };
        let qc = match quick {
            IsNormalized::Yes => Qc::Yes,
            IsNormalized::Maybe => Qc::Maybe,
            IsNormalized::No => Qc::No,
        };
        let mut count = 0;
        let mut same = true;
        let emit = |d: char| {
            count += 1;
            same &= d == c;
        };
        match form {
            Form::Nfc => decompose_canonical(c, emit),
            Form::Nfkc => decompose_compatible(c, emit),
        }
        Self {
            ccc: canonical_combining_class(c),
            qc,
            decomposes: !(count == 1 && same),
        }
    }

    const fn pack(self) -> u16 {
        let qc = match self.qc {
            Qc::Yes => 0,
            Qc::Maybe => 1,
            Qc::No => 2,
        };
        self.ccc as u16 | qc << 8 | (self.decomposes as u16) << 10
    }

    const fn unpack(v: u16) -> Self {
        Self {
            #[expect(clippy::cast_possible_truncation, reason = "low 8 bits are the ccc")]
            ccc: v as u8,
            qc: match (v >> 8) & 3 {
                0 => Qc::Yes,
                1 => Qc::Maybe,
                _ => Qc::No,
            },
            decomposes: v & (1 << 10) != 0,
        }
    }
}

/// Chars below this have their [`Props`] precomputed (Latin to Bengali and beyond).
const TABLE_END: u32 = 0x3000;

/// Precomputed [`Props`] for chars below [`TABLE_END`]; others are computed on demand.
struct PropsTable {
    form: Form,
    packed: Box<[u16]>,
}

impl PropsTable {
    fn build(form: Form) -> Self {
        let packed = (0..TABLE_END)
            .map(|u| char::from_u32(u).map_or(0, |c| Props::compute(c, form).pack()))
            .collect();
        Self { form, packed }
    }

    fn get(&self, c: char) -> Props {
        match self.packed.get(c as usize) {
            Some(&v) => Props::unpack(v),
            None => Props::compute(c, self.form),
        }
    }
}

static NFC_TABLE: LazyLock<PropsTable> = LazyLock::new(|| PropsTable::build(Form::Nfc));
static NFKC_TABLE: LazyLock<PropsTable> = LazyLock::new(|| PropsTable::build(Form::Nfkc));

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

    /// The plain implementation the fast path must match: NFC/NFKC of each segment
    /// between the nukta letters, which are kept as-is.
    fn reference(form: Form, text: &str) -> String {
        let norm = |seg: &str| -> String {
            match form {
                Form::Nfc => seg.nfc().collect(),
                Form::Nfkc => seg.nfkc().collect(),
            }
        };
        let mut out = String::new();
        let mut rest = text;
        while let Some(pos) = rest.find(is_nukta_letter) {
            out.push_str(&norm(&rest[..pos]));
            let letter = rest[pos..].chars().next().unwrap_or_default();
            out.push(letter);
            rest = &rest[pos + letter.len_utf8()..];
        }
        out.push_str(&norm(rest));
        out
    }

    /// Chars that exercise composition, reordering and compatibility mappings:
    /// two-part vowel signs (Bengali, Oriya, Tamil, Kannada, Malayalam, Sinhala),
    /// nukta and hasanta, Latin with combining marks, Hangul jamo, kana voicing
    /// marks, singletons and compatibility chars.
    const TRICKY: &[char] = &[
        '\u{0995}',
        '\u{09AF}',
        '\u{09A1}',
        '\u{09A2}',
        '\u{09BC}',
        '\u{09BE}',
        '\u{09C7}',
        '\u{09C8}',
        '\u{09CB}',
        '\u{09CC}',
        '\u{09CD}',
        '\u{09D7}',
        '\u{09DC}',
        '\u{09DD}',
        '\u{09DF}',
        '\u{0981}',
        '\u{09C1}',
        '\u{200C}',
        '\u{200D}',
        '\u{0B47}',
        '\u{0B3E}',
        '\u{0B56}',
        '\u{0B57}',
        '\u{0BC6}',
        '\u{0BC7}',
        '\u{0BBE}',
        '\u{0BD7}',
        '\u{0CBF}',
        '\u{0CC6}',
        '\u{0CC2}',
        '\u{0CD5}',
        '\u{0CD6}',
        '\u{0D46}',
        '\u{0D3E}',
        '\u{0D57}',
        '\u{0DD9}',
        '\u{0DCF}',
        '\u{0DDF}',
        '\u{0DCA}',
        '\u{1025}',
        '\u{102E}',
        'a',
        'e',
        'o',
        'A',
        '\u{00E9}',
        '\u{00C5}',
        '\u{212B}',
        '\u{2126}',
        '\u{0301}',
        '\u{0300}',
        '\u{0323}',
        '\u{0302}',
        '\u{0344}',
        '\u{0F73}',
        '\u{1E9B}',
        '\u{1100}',
        '\u{1161}',
        '\u{11A8}',
        '\u{AC00}',
        '\u{AC01}',
        '\u{304B}',
        '\u{3099}',
        '\u{309A}',
        '\u{FF76}',
        '\u{FF9E}',
        '\u{0626}',
        '\u{0627}',
        '\u{0654}',
        '\u{FF21}',
        '\u{FB01}',
        '\u{00A0}',
        '\u{2026}',
        '\u{1D15E}',
        '\u{1D165}',
        '\u{0915}',
        '\u{093C}',
        '\u{0958}',
    ];

    fn tricky_string() -> impl proptest::strategy::Strategy<Value = String> {
        use proptest::prelude::*;
        let ch = prop_oneof![
            8 => proptest::sample::select(TRICKY),
            1 => any::<char>(),
            1 => proptest::char::range('\u{0980}', '\u{09FF}'),
        ];
        proptest::collection::vec(ch, 0..24).prop_map(|v| v.into_iter().collect())
    }

    proptest::proptest! {
        #![proptest_config(proptest::test_runner::Config {
            cases: std::env::var("PROPTEST_CASES")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(2048),
            failure_persistence: None,
            ..proptest::test_runner::Config::default()
        })]

        #[test]
        fn fast_path_matches_reference(s in tricky_string()) {
            for form in [Form::Nfc, Form::Nfkc] {
                let got = run(form, &s);
                let want = reference(form, &s);
                proptest::prop_assert_eq!(got.as_ref(), want.as_str(), "{:?}", form);
                // Borrowed exactly when unchanged.
                proptest::prop_assert_eq!(matches!(got, Cow::Borrowed(_)), got == s.as_str());
            }
        }
    }

    #[test]
    fn every_table_char_after_and_before_common_chars() {
        // Each char of the precomputed range, between chars that compose or reorder.
        for form in [Form::Nfc, Form::Nfkc] {
            for u in 0x80..TABLE_END {
                let Some(c) = char::from_u32(u) else { continue };
                for (a, b) in [
                    ("\u{0995}", "\u{09BE}"),
                    ("\u{09C7}", "\u{09D7}"),
                    ("e", "\u{0301}"),
                    ("\u{0B47}", "\u{0323}"),
                ] {
                    let s = format!("{a}{c}{b}{c}");
                    assert_eq!(
                        run(form, &s),
                        reference(form, &s).as_str(),
                        "{form:?} {s:?}"
                    );
                }
            }
        }
    }
}
