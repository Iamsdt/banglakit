//! Property tests for the number functions and the verbalizer.

use banglakit_numwords::{Config, Locale, Options, TimeStyle, Verbalizer, to_words};
use proptest::prelude::*;

const LOCALES: [Locale; 2] = [Locale::BnBd, Locale::BnIn];

fn verbalizers() -> Vec<Verbalizer> {
    let mut colloquial = Config::default();
    colloquial.time = TimeStyle::Colloquial;
    LOCALES
        .iter()
        .flat_map(|l| {
            [
                Verbalizer::new(*l, Config::default()),
                Verbalizer::new(*l, colloquial.clone()),
            ]
        })
        .collect()
}

/// Number-shaped fragments, separators, currency and unit marks and Bengali
/// context words, with no ASCII letter and no `@`.
fn numeric_fragment() -> BoxedStrategy<String> {
    prop_oneof![
        "[0-9০-৯]{1,12}",
        "[0-9০-৯]{1,3}([,.:/–-][0-9০-৯]{1,4}){1,4}",
        "[ .,:/+()%৳₹$€£–−-]{1,3}",
        "[অ-হা-ৌ্ংঁ]{1,4}",
        "\u{09DF}|\u{09AF}\u{09BC}",
        Just(" ".to_owned()),
        Just("টা".to_owned()),
        Just("টি".to_owned()),
        Just("ম".to_owned()),
        Just("য়".to_owned()),
        Just("ই".to_owned()),
        Just("শে".to_owned()),
        Just("লা".to_owned()),
        Just(" ডিসেম্বর ".to_owned()),
        Just(" বৈশাখ ".to_owned()),
        Just(" সালে ".to_owned()),
        Just(" টাকা".to_owned()),
        Just(" কোটি ".to_owned()),
        Just("রাত ".to_owned()),
        Just("এএম".to_owned()),
        Just("\u{00A0}".to_owned()),
    ]
    .boxed()
}

/// Anything: the numeric fragments plus ASCII words, e-mails, PII shapes.
fn any_fragment() -> BoxedStrategy<String> {
    prop_oneof![
        3 => numeric_fragment(),
        1 => "[A-Za-z]{1,5}",
        1 => "(Tk|Rs|BDT|USD|am|pm|st|th|nd|million)",
        1 => "[a-z0-9.]{1,6}@[a-z]{1,5}\\.[a-z]{2,3}",
        1 => "(\\+|00)?88?0?[ -]?01[3-9][0-9]{8}",
        1 => "[A-Z]{3}[ABCFGHJLPT][A-Z][0-9]{4}[A-Z]",
        1 => "\\PC{1,3}",
    ]
    .boxed()
}

fn text(fragment: BoxedStrategy<String>) -> impl Strategy<Value = String> {
    prop::collection::vec(fragment, 0..12).prop_map(|v| v.concat())
}

fn has_digit(s: &str) -> bool {
    s.chars()
        .any(|c| c.is_ascii_digit() || ('\u{09E6}'..='\u{09EF}').contains(&c))
}

proptest! {
    #[test]
    fn to_words_is_injective(a in any::<i64>(), b in any::<i64>()) {
        prop_assume!(a != b);
        for l in LOCALES {
            let o = Options::default();
            prop_assert_ne!(to_words(a.into(), l, &o), to_words(b.into(), l, &o));
        }
    }

    #[test]
    fn to_words_is_injective_on_neighbours(n in 0i128..10_000_000_000_000_000) {
        let o = Options::default();
        let w = to_words(n, Locale::BnBd, &o);
        prop_assert_ne!(&w, &to_words(n + 1, Locale::BnBd, &o));
        prop_assert!(!has_digit(&w) && !w.contains("  ") && !w.starts_with(' ') && !w.ends_with(' '));
    }

    #[test]
    fn explain_spans_index_the_input(s in text(any_fragment())) {
        for v in verbalizers() {
            let mut last = 0;
            for r in v.explain(&s) {
                prop_assert!(s.is_char_boundary(r.start) && s.is_char_boundary(r.end));
                prop_assert!(r.start >= last && r.start < r.end, "sorted, disjoint, non-empty");
                prop_assert_eq!(&s[r.start..r.end], r.text.as_str());
                let by_chars: String =
                    s.chars().skip(r.char_start).take(r.char_end - r.char_start).collect();
                prop_assert_eq!(&by_chars, &r.text);
                last = r.end;
            }
        }
    }

    #[test]
    fn numbers_leave_no_digits(s in text(numeric_fragment())) {
        for v in verbalizers() {
            let out = v.verbalize(&s);
            prop_assert!(!has_digit(&out), "{:?} -> {:?}", s, out);
        }
    }

    #[test]
    fn verbalize_is_idempotent(s in text(any_fragment())) {
        for v in verbalizers() {
            let once = v.verbalize(&s).into_owned();
            let twice = v.verbalize(&once);
            prop_assert_eq!(&twice, &once, "input {:?}", s);
        }
    }

    #[test]
    fn batch_equals_map(v in prop::collection::vec(text(any_fragment()), 0..80)) {
        let z = Verbalizer::new(Locale::BnBd, Config::default());
        let single: Vec<String> = v.iter().map(|t| z.verbalize(t).into_owned()).collect();
        prop_assert_eq!(z.verbalize_batch(&v), single);
    }
}
