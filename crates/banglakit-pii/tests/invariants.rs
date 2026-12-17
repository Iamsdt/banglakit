//! Property tests for the public `Scanner` API.

use banglakit_pii::{Confidence, Config, Locale, PiiKind, Redaction, Scanner};
use proptest::prelude::*;

fn all_kinds(locale: Locale, min: Confidence) -> Scanner {
    let config = {
        let mut c = Config::default();
        c.kinds = Some(PiiKind::ALL.to_vec());
        c.min_confidence = min;
        c
    };
    Scanner::new(locale, config)
}

/// Text built from PII-shaped fragments, keywords, separators and noise, so
/// detections, overlaps and near-misses are common.
fn text() -> impl Strategy<Value = String> {
    let fragment = prop_oneof![
        "[0-9০-৯]{1,18}",
        "[ .,/+()@_-]{1,3}",
        "[A-Za-z]{1,4}",
        "[অ-হা-ৌ্ং]{1,4}",
        "[A-Z]{1,3}[0-9]{6,8}",
        "[A-Z]{3}[ABCFGHJLPT][A-Z][0-9]{4}[A-Z]",
        "(\\+|00)?88?0?[ -]?01[3-9][0-9]{8}",
        "(\\+91[ -]?|0)?[6-9][0-9]{4} ?[0-9]{5}",
        "[2-9][0-9]{3}[ -]?[0-9]{4}[ -]?[0-9]{4}",
        "(\\+880[ -]?|\\(?0)[2-9][0-9]{0,3}\\)?[ -]?[0-9]{3,4}[ -]?[0-9]{3,5}",
        "(\\+91[ -]?|0)[1-8][0-9]{1,3}[ -]?[2-7][0-9]{2,3}[ -]?[0-9]{3,4}",
        "[a-z0-9.+]{1,6}@[a-z]{1,5}\\.[a-z]{2,3}",
        Just("NID ".to_owned()),
        Just("জন্ম নিবন্ধন ".to_owned()),
        Just("মোবাইল ".to_owned()),
        Just("Aadhaar ".to_owned()),
        Just("passport ".to_owned()),
        Just("\u{200D}".to_owned()),
        Just("😀".to_owned()),
    ];
    prop::collection::vec(fragment, 0..10).prop_map(|v| v.concat())
}

proptest! {
    #[test]
    fn spans_index_the_original_text(s in text()) {
        for locale in [Locale::BnBd, Locale::BnIn] {
            let found = all_kinds(locale, Confidence::Low).scan(&s);
            let mut last_end = 0;
            for d in &found {
                prop_assert!(s.is_char_boundary(d.start) && s.is_char_boundary(d.end));
                prop_assert_eq!(&s[d.start..d.end], d.text.as_str());
                let by_chars: String = s
                    .chars()
                    .skip(d.char_start)
                    .take(d.char_end - d.char_start)
                    .collect();
                prop_assert_eq!(&by_chars, &d.text);
                prop_assert!(d.start >= last_end, "sorted and disjoint");
                last_end = d.end;
            }
        }
    }

    #[test]
    fn any_string_never_panics(s in "\\PC{0,64}") {
        for locale in [Locale::BnBd, Locale::BnIn] {
            let sc = all_kinds(locale, Confidence::Low);
            for d in sc.scan(&s) {
                prop_assert_eq!(&s[d.start..d.end], d.text.as_str());
            }
            let _ = sc.redact(&s, &Redaction::Label);
        }
    }

    #[test]
    fn redacted_text_has_nothing_left(s in text()) {
        for locale in [Locale::BnBd, Locale::BnIn] {
            let sc = all_kinds(locale, Confidence::Low);
            for style in [Redaction::Label, Redaction::Remove, Redaction::Mask { ch: '*', keep_last: 0 }] {
                let out = sc.redact(&s, &style);
                prop_assert!(sc.scan(&out).is_empty(), "{:?} -> {:?}: {:?}", s, out, sc.scan(&out));
            }
        }
    }

    #[test]
    fn redaction_removes_medium_and_verified_text(s in text()) {
        for locale in [Locale::BnBd, Locale::BnIn] {
            let sc = all_kinds(locale, Confidence::Medium);
            let out = sc.redact(&s, &Redaction::Label);
            for d in sc.scan(&s) {
                prop_assert!(d.confidence >= Confidence::Medium);
                // Only meaningful when the text occurs once in the input:
                // a second, undetected copy (e.g. inside a longer digit run) may stay.
                if s.matches(d.text.as_str()).count() == 1 {
                    prop_assert!(!out.contains(d.text.as_str()), "{:?} -> {:?}", s, out);
                }
            }
        }
    }

    #[test]
    fn no_digit_and_no_at_means_nothing(s in "[^0-9০-৯@]{0,64}") {
        for locale in [Locale::BnBd, Locale::BnIn] {
            prop_assert_eq!(all_kinds(locale, Confidence::Low).scan(&s).len(), 0);
        }
    }

    #[test]
    fn scan_batch_equals_map_scan(v in prop::collection::vec(text(), 0..80)) {
        let sc = all_kinds(Locale::BnBd, Confidence::Low);
        let single: Vec<_> = v.iter().map(|t| sc.scan(t)).collect();
        prop_assert_eq!(sc.scan_batch(&v), single);
    }
}

#[test]
fn every_kind_is_found_somewhere() {
    // Constructed values only; the Aadhaar one has a computed Verhoeff digit.
    let text = "NID 1234567890, জন্ম নিবন্ধন 20051234567890123, মোবাইল ০১৭১২৩৪৫৬৭৮, \
                passport AB1234567; phone +91 98765 43210, Aadhaar 2345 6789 0124, \
                PAN ABCPD1234E, passport J1234567, EPIC ABC1234567, mail a@b.co, \
                ফ্যাক্স ০২-৯৫৬৭৮৯০, fax +91 33 2412 3456";
    let found = all_kinds(Locale::BnBd, Confidence::Low).scan(text);
    let mut kinds: Vec<PiiKind> = found.iter().map(|d| d.kind).collect();
    kinds.sort();
    let mut want = PiiKind::ALL.to_vec();
    want.sort();
    assert_eq!(kinds, want, "{found:#?}");
}
