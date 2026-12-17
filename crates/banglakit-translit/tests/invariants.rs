//! Property tests for the transliterator.

use std::borrow::Cow;

use banglakit_translit::{Config, Locale, SegmentKind, Transliterator};
use proptest::prelude::*;

/// Every combination of the four boolean options, both locales.
fn transliterators() -> Vec<Transliterator> {
    let mut out = Vec::new();
    for bits in 0..16u8 {
        let mut c = Config::default();
        c.keep_urls = bits & 1 != 0;
        c.keep_emails = bits & 2 != 0;
        c.keep_digits = bits & 4 != 0;
        c.verbatim = bits & 8 != 0;
        for l in [Locale::BnBd, Locale::BnIn] {
            out.push(Transliterator::new(l, c));
        }
    }
    out
}

/// Fragments of mixed text: Banglish, Avro punctuation, numbers, Bengali,
/// URLs, e-mails, braces, emoji and arbitrary characters.
fn fragment() -> BoxedStrategy<String> {
    prop_oneof![
        3 => "[a-zA-Z]{1,8}",
        2 => "[ .,:^`$\\-]{1,3}",
        1 => "[0-9০-৯]{1,4}([.,:][0-9০-৯]{1,3})?",
        1 => "[অ-হা-ৌ্ংঁ]{1,4}",
        1 => "(https?|ftp|HTTP)://[a-z.]{1,8}[/()?=.]{0,3}",
        1 => "www\\.[a-z]{0,5}\\.?(com|bd)?[.,)]?",
        1 => "[a-z]{1,4}\\.(com|in|bd|xyz|tumi)[./]?",
        1 => "[a-z.+]{0,5}@[a-z.-]{0,6}",
        1 => "[{}]",
        1 => "[\u{200C}\u{200D}\u{00A0}😀é\t\n]",
        1 => "\\PC{1,3}",
    ]
    .boxed()
}

fn text() -> impl Strategy<Value = String> {
    prop::collection::vec(fragment(), 0..12).prop_map(|v| v.concat())
}

proptest! {
    #[test]
    fn never_panics_and_explain_tiles(s in text()) {
        for t in transliterators() {
            let out = t.transliterate(&s);
            let segs = t.explain(&s);
            let mut pos = 0;
            let mut chars = 0;
            let mut joined = String::new();
            for seg in &segs {
                prop_assert_eq!(seg.start, pos);
                prop_assert_eq!(seg.char_start, chars);
                prop_assert!(seg.end > seg.start);
                prop_assert_eq!(s.get(seg.start..seg.end), Some(seg.text.as_str()));
                if seg.kind == SegmentKind::Phonetic {
                    prop_assert!(seg.text.is_ascii());
                }
                pos = seg.end;
                chars = seg.char_end;
                joined.push_str(&seg.output);
            }
            prop_assert_eq!(pos, s.len());
            prop_assert_eq!(chars, s.chars().count());
            prop_assert_eq!(joined.as_str(), out.as_ref());
        }
    }

    #[test]
    fn arbitrary_unicode_never_panics(s in any::<String>()) {
        for t in transliterators() {
            let _ = t.transliterate(&s);
            let _ = t.explain(&s);
        }
    }

    #[test]
    fn ascii_free_input_is_returned_unchanged(s in "[^\u{0}-\u{7F}]*") {
        for t in transliterators() {
            let out = t.transliterate(&s);
            prop_assert!(matches!(out, Cow::Borrowed(_)));
            prop_assert_eq!(out.as_ref(), s.as_str());
        }
    }

    /// With no protection, splitting at numbers and non-ASCII text gives what
    /// okkhor gives for the whole ASCII string (`:` excluded: we keep `:`
    /// before a digit, okkhor does not).
    #[test]
    fn split_equals_okkhor(s in "[a-zA-Z0-9 .,^`$\\-]{0,30}") {
        let mut c = Config::default();
        c.keep_urls = false;
        c.keep_emails = false;
        let t = Transliterator::new(Locale::BnBd, c);
        let whole = okkhor::parser::Parser::new_phonetic().convert(&s);
        let ours = t.transliterate(&s);
        prop_assert_eq!(ours.as_ref(), whole.as_str());
    }

    /// okkhor itself never panics on ASCII (it does on multi-byte chars,
    /// which is why only ASCII reaches it).
    #[test]
    fn okkhor_ascii_never_panics(s in "[\u{0}-\u{7F}]{0,40}") {
        let _ = okkhor::parser::Parser::new_phonetic().convert(&s);
    }

    #[test]
    fn batch_equals_map(v in prop::collection::vec(text(), 0..80)) {
        let t = Transliterator::new(Locale::BnBd, Config::default());
        let want: Vec<String> = v.iter().map(|s| t.transliterate(s).into_owned()).collect();
        prop_assert_eq!(t.transliterate_batch(&v), want);
    }
}
