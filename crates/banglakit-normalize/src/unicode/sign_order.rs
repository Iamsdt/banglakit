//! `sign_order` rule: puts Bengali signs in their canonical order and removes duplicated signs.
//!
//! Written from the Unicode Standard, ch. 12.1 (R9, R10) and 12.2 (Tables 12-11, 12-12);
//! see `docs/rules.md`, section `sign_order`. No third-party code is ported.

use std::borrow::Cow;

use crate::chars::{
    HASANTA, NUKTA, is_bengali_consonant, is_bengali_nasal_sign, is_bengali_vowel_sign,
};
use crate::rule::{Context, Rule, RuleId};

/// U+09C7 BENGALI VOWEL SIGN E, first half of the two-part vowel signs.
const SIGN_E: char = '\u{09C7}';
/// U+09BE BENGALI VOWEL SIGN AA.
const SIGN_AA: char = '\u{09BE}';
/// U+09D7 BENGALI AU LENGTH MARK.
const AU_LENGTH: char = '\u{09D7}';
/// U+09CB BENGALI VOWEL SIGN O (= e + aa).
const SIGN_O: char = '\u{09CB}';
/// U+09CC BENGALI VOWEL SIGN AU (= e + au length mark).
const SIGN_AU: char = '\u{09CC}';

/// Moves nukta right after its consonant and chandrabindu/anusvara/visarga after the vowel sign, and collapses a sign repeated back-to-back.
///
/// Also composes a split ো/ৌ (`U+09C7 U+09BE`, `U+09C7 U+09D7`) so the output stays
/// NFC, and replaces the "do not use" sequences of Unicode Table 12-11
/// (অ+া → আ, ঋ+ৃ → ৠ, ঌ+ৢ → ৡ). Two different vowel signs are left alone.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SignOrderRule;

impl SignOrderRule {
    /// The rule (it has no options).
    pub const fn new() -> Self {
        Self
    }
}

impl Rule for SignOrderRule {
    fn id(&self) -> RuleId {
        RuleId::SignOrder
    }

    fn description(&self) -> &'static str {
        "Moves nukta right after its consonant and chandrabindu/anusvara/visarga after the vowel sign, and collapses a sign repeated back-to-back."
    }

    fn apply<'a>(&self, text: &'a str, _ctx: &Context) -> Cow<'a, str> {
        // Bengali code points are all 3-byte UTF-8 starting with E0 A6 or E0 A7.
        if !text
            .as_bytes()
            .windows(2)
            .any(|w| w[0] == 0xE0 && matches!(w[1], 0xA6 | 0xA7))
        {
            return Cow::Borrowed(text);
        }
        let mut out: Option<String> = None;
        // Byte offset in `text` up to which `out` (if any) is already filled.
        let mut copied = 0;
        let mut base: Option<(usize, char)> = None;
        let mut chars = text.char_indices().peekable();
        while let Some((i, c)) = chars.next() {
            if !is_mark(c) {
                base = is_base(c).then_some((i, c));
                continue;
            }
            // `c` starts a run of marks; find where it ends.
            let mut end = i + c.len_utf8();
            while let Some(&(j, d)) = chars.peek() {
                if !is_mark(d) {
                    break;
                }
                end = j + d.len_utf8();
                chars.next();
            }
            let marks = &text[i..end];
            let start = base.map_or(i, |(b, _)| b);
            let base_char = base.map(|(_, b)| b);
            base = None;
            if !run_needs_fix(base_char, marks) {
                continue;
            }
            let fixed = fix_run(base_char, marks);
            if fixed == text[start..end] {
                continue;
            }
            let buf = out.get_or_insert_with(|| String::with_capacity(text.len()));
            buf.push_str(&text[copied..start]);
            buf.push_str(&fixed);
            copied = end;
        }
        match out {
            Some(mut buf) => {
                buf.push_str(&text[copied..]);
                Cow::Owned(buf)
            }
            None => Cow::Borrowed(text),
        }
    }
}

/// Combining signs this rule looks at: vowel signs, hasanta, nukta, U+0981..=U+0983.
const fn is_mark(c: char) -> bool {
    is_bengali_vowel_sign(c) || is_bengali_nasal_sign(c) || matches!(c, NUKTA | HASANTA)
}

/// Letters that carry a run of marks: consonants and independent vowels.
const fn is_base(c: char) -> bool {
    is_bengali_consonant(c) || is_independent_vowel(c)
}

/// Bengali independent vowels (U+0985..=U+0994 assigned, U+09E0, U+09E1).
const fn is_independent_vowel(c: char) -> bool {
    matches!(
        c,
        '\u{0985}'
            ..='\u{098C}'
                | '\u{098F}'
                | '\u{0990}'
                | '\u{0993}'
                | '\u{0994}'
                | '\u{09E0}'
                | '\u{09E1}'
    )
}

/// The precomposed vowel for a Table 12-11 "do not use" pair, if `(base, sign)` is one.
const fn table_12_11(base: char, sign: char) -> Option<char> {
    match (base, sign) {
        ('\u{0985}', '\u{09BE}') => Some('\u{0986}'),
        ('\u{098B}', '\u{09C3}') => Some('\u{09E0}'),
        ('\u{098C}', '\u{09E2}') => Some('\u{09E1}'),
        _ => None,
    }
}

/// Cheap, allocation-free test: could [`fix_run`] change this run?
fn run_needs_fix(base: Option<char>, marks: &str) -> bool {
    let mut prev: Option<char> = None;
    let mut seen_nasal = false;
    for (k, c) in marks.chars().enumerate() {
        if prev == Some(SIGN_E) && matches!(c, SIGN_AA | AU_LENGTH) {
            return true;
        }
        if base.is_some() {
            if prev == Some(c)
                || (seen_nasal && is_bengali_vowel_sign(c))
                || (c == NUKTA && k > 0 && base.is_some_and(is_bengali_consonant))
            {
                return true;
            }
            if k == 0 && base.is_some_and(|b| table_12_11(b, c).is_some()) {
                return true;
            }
        }
        seen_nasal |= is_bengali_nasal_sign(c);
        prev = Some(c);
    }
    false
}

/// Returns the fixed base (if any) followed by the fixed marks.
fn fix_run(base: Option<char>, marks: &str) -> String {
    let mut m: Vec<char> = marks.chars().collect();
    let mut base = base;
    if base.is_some() {
        // Nukta goes right after a consonant base.
        if base.is_some_and(is_bengali_consonant) && m.contains(&NUKTA) {
            let n = m.iter().filter(|&&c| c == NUKTA).count();
            m.retain(|&c| c != NUKTA);
            m.splice(0..0, std::iter::repeat_n(NUKTA, n));
        }
        // Bindus and visarga go after the last vowel sign, keeping their order.
        if let Some(last) = m.iter().rposition(|&c| is_bengali_vowel_sign(c)) {
            let (head, tail) = m.split_at(last + 1);
            let mut moved: Vec<char> = head
                .iter()
                .copied()
                .filter(|&c| !is_bengali_nasal_sign(c))
                .collect();
            moved.extend(head.iter().copied().filter(|&c| is_bengali_nasal_sign(c)));
            moved.extend_from_slice(tail);
            m = moved;
            // Moving a bindu can make hasanta and nukta adjacent; put them in
            // canonical order (nukta, ccc 7, before hasanta, ccc 9) as NFC does.
            for k in 1..m.len() {
                if m[k] == NUKTA && m[k - 1] == HASANTA {
                    let mut j = k;
                    while j > 0 && m[j - 1] == HASANTA {
                        m.swap(j - 1, j);
                        j -= 1;
                    }
                }
            }
        }
        m.dedup();
    }
    // Compose split o/au (NFC), then drop a duplicate this may create.
    let mut composed: Vec<char> = Vec::with_capacity(m.len());
    for c in m {
        let joined = match c {
            SIGN_AA => SIGN_O,
            AU_LENGTH => SIGN_AU,
            _ => c,
        };
        match composed.last_mut() {
            Some(last) if *last == SIGN_E && joined != c => *last = joined,
            _ => composed.push(c),
        }
    }
    let mut m = composed;
    if base.is_some() {
        m.dedup();
    }
    if let (Some(b), Some(&first)) = (base, m.first())
        && let Some(v) = table_12_11(b, first)
    {
        base = Some(v);
        m.remove(0);
    }
    base.into_iter().chain(m).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    use unicode_normalization::UnicodeNormalization;

    fn run(text: &str) -> Cow<'_, str> {
        SignOrderRule::new().apply(text, &Context::default())
    }

    /// (input, expected output) pairs; every input is NFC except where noted.
    const CASES: &[(&str, &str)] = &[
        // Plan Task 6.
        ("\u{0995}\u{0981}\u{09BE}", "\u{0995}\u{09BE}\u{0981}"),
        ("\u{09AF}\u{09BE}\u{09BC}", "\u{09AF}\u{09BC}\u{09BE}"),
        ("\u{0995}\u{09BE}\u{09BE}", "\u{0995}\u{09BE}"),
        ("\u{0995}\u{09CD}\u{09CD}", "\u{0995}\u{09CD}"),
        ("\u{0995}\u{0981}\u{0981}", "\u{0995}\u{0981}"),
        // docs/rules.md examples.
        (
            "\u{099A}\u{0981}\u{09BE}\u{09A6}",
            "\u{099A}\u{09BE}\u{0981}\u{09A6}",
        ),
        (
            "\u{0995}\u{09C7}\u{0981}\u{09BE}",
            "\u{0995}\u{09CB}\u{0981}",
        ),
        // Anusvara / visarga move too; relative order of bindus is kept.
        ("\u{0995}\u{0982}\u{09BF}", "\u{0995}\u{09BF}\u{0982}"),
        ("\u{0995}\u{0983}\u{09BE}", "\u{0995}\u{09BE}\u{0983}"),
        (
            "\u{0995}\u{0981}\u{09BE}\u{0981}",
            "\u{0995}\u{09BE}\u{0981}",
        ),
        // Duplicate nukta, duplicate after reorder.
        (
            "\u{09AF}\u{09BC}\u{09BC}\u{09BE}",
            "\u{09AF}\u{09BC}\u{09BE}",
        ),
        (
            "\u{09AF}\u{09BE}\u{09BC}\u{09BC}",
            "\u{09AF}\u{09BC}\u{09BE}",
        ),
        // F1: split o/au recomposed after any change, and on its own.
        ("\u{0995}\u{09C7}\u{09BE}", "\u{0995}\u{09CB}"),
        ("\u{0995}\u{09C7}\u{09D7}", "\u{0995}\u{09CC}"),
        ("\u{0995}\u{09C7}\u{09C7}\u{09BE}", "\u{0995}\u{09CB}"),
        ("\u{0995}\u{09C7}\u{09BE}\u{09BE}", "\u{0995}\u{09CB}"),
        (
            "\u{0995}\u{0981}\u{09C7}\u{09D7}",
            "\u{0995}\u{09CC}\u{0981}",
        ),
        // S1: Table 12-11 "do not use" sequences.
        ("\u{0985}\u{09BE}", "\u{0986}"),
        ("\u{098B}\u{09C3}", "\u{09E0}"),
        ("\u{098C}\u{09E2}", "\u{09E1}"),
        ("\u{0985}\u{09BE}\u{09B0}", "\u{0986}\u{09B0}"),
        ("\u{0985}\u{0981}\u{09BE}", "\u{0986}\u{0981}"),
        ("\u{0985}\u{09BE}\u{09BE}", "\u{0986}"),
        // Bindu moved out from between hasanta and nukta: keep canonical (NFC) order.
        (
            "\u{0985}\u{09CD}\u{0981}\u{09BC}\u{09BE}",
            "\u{0985}\u{09BC}\u{09CD}\u{09BE}\u{0981}",
        ),
        // In a sentence, around other scripts.
        (
            "abc \u{099A}\u{0981}\u{09BE}\u{09A6} \u{0915}\u{093C}",
            "abc \u{099A}\u{09BE}\u{0981}\u{09A6} \u{0915}\u{093C}",
        ),
    ];

    /// Inputs the rule must leave alone (borrowed).
    const UNCHANGED: &[&str] = &[
        "",
        "hello, world",
        "\u{09AC}\u{09BE}\u{0982}\u{09B2}\u{09BE}\u{09A6}\u{09C7}\u{09B6}", // বাংলাদেশ
        "\u{0995}\u{09BF}\u{09BE}",                                         // কিা
        "\u{0995}\u{09C7}\u{09C1}",                                         // কেু
        "\u{0986}\u{09BE}",                 // vowel sign after independent vowel
        "\u{0995}\u{09CD}\u{09BE}",         // hasanta + vowel sign
        "\u{0995}\u{09BE}\u{0981}\u{0982}", // two bindus, order kept
        "\u{0995}\u{09CB}",                 // কো
        "\u{0995}\u{09CC}",                 // কৌ
        "\u{0989}\u{09BE}",                 // উা (Kokborok)
        "\u{0985}\u{09D7}",                 // অৗ (Kokborok)
        "\u{09BE}\u{09BE}",                 // marks with no base
        " \u{0981}\u{09BE}",                // marks with no base
        "\u{0995}\u{09CD}\u{09B7}\u{09C7}\u{09A4}\u{09CD}\u{09B0}", // ক্ষেত্র
        "\u{09B0}\u{09CD}\u{200D}\u{09AF}", // র‍্য
        "\u{09AF}\u{09BC}\u{09BE}",         // decomposed nukta, correct order
        "\u{0915}\u{093E}\u{093E}",         // Devanagari duplicate: not ours
        "\u{0995}\u{0982}\u{0995}\u{09BE}\u{09B0}\u{0983}",
    ];

    #[test]
    fn id_and_description() {
        let rule = SignOrderRule::new();
        assert_eq!(rule.id(), RuleId::SignOrder);
        assert!(rule.description().ends_with('.'));
    }

    #[test]
    fn fixes_cases() {
        for &(input, expected) in CASES {
            let out = run(input);
            assert!(matches!(out, Cow::Owned(_)), "{input:?} should change");
            assert_eq!(out, expected, "input {input:?}");
        }
    }

    #[test]
    fn leaves_clean_and_ambiguous_text_borrowed() {
        for &input in UNCHANGED {
            let out = run(input);
            assert!(matches!(out, Cow::Borrowed(_)), "{input:?} -> {out:?}");
        }
    }

    #[test]
    fn idempotent_on_every_example() {
        let all = CASES
            .iter()
            .flat_map(|&(a, b)| [a, b])
            .chain(UNCHANGED.iter().copied());
        for input in all {
            let once = run(input).into_owned();
            let twice = run(&once);
            assert!(matches!(twice, Cow::Borrowed(_)), "{input:?} -> {once:?}");
        }
    }

    #[test]
    fn output_is_nfc_stable() {
        let all = CASES
            .iter()
            .flat_map(|&(a, b)| [a, b])
            .chain(UNCHANGED.iter().copied());
        for input in all {
            let out = run(input);
            // Decomposed nukta letters stay decomposed under NFC (composition exclusions).
            let nfc: String = out.nfc().collect();
            assert_eq!(nfc, out, "input {input:?}");
        }
    }

    proptest::proptest! {
        #[test]
        fn idempotent_and_nfc_stable_on_random_signs(
            v in proptest::collection::vec(proptest::sample::select(vec![
                '\u{0995}', '\u{09AF}', '\u{0985}', '\u{098B}', '\u{098C}', '\u{0989}',
                '\u{09BE}', '\u{09BF}', '\u{09C3}', '\u{09C7}', '\u{09D7}', '\u{09E2}',
                '\u{09CB}', '\u{09CD}', '\u{09BC}', '\u{0981}', '\u{0982}', '\u{0983}',
                '\u{200D}', ' ', 'a', '\u{093C}',
            ]), 0..12)
        ) {
            let input: String = v.into_iter().collect::<String>().nfc().collect();
            let once = run(&input).into_owned();
            let twice = run(&once);
            proptest::prop_assert!(matches!(twice, Cow::Borrowed(_)), "{:?} -> {:?} -> {:?}", input, once, twice);
            let nfc: String = once.nfc().collect();
            proptest::prop_assert_eq!(nfc, once);
        }
    }

    #[test]
    fn never_panics_on_odd_input() {
        for input in [
            "\u{09BC}",
            "\u{0981}\u{0981}\u{0981}",
            "\u{0985}",
            "\u{0995}\u{09BC}\u{09BC}\u{09BC}\u{09BC}\u{0981}\u{09BE}\u{09BE}\u{09C7}",
            "\u{09FF}\u{0980}\u{09E2}\u{09E3}",
        ] {
            let once = run(input).into_owned();
            assert_eq!(run(&once), once);
        }
    }
}
