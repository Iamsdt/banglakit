//! Property tests for pipeline-wide invariants (plan Task 10).
//!
//! For several configurations and both locales, on strings drawn from a weighted
//! alphabet of Bengali, joiners, odd spaces, emoji, Devanagari and web fragments:
//! no panic, idempotence, `clean_batch` equals mapping `clean`, no invisible
//! characters left, a cleaned text is a borrowed fixed point, and `explain`
//! agrees with `clean`.
//!
//! Case count: 512 by default, override with the `PROPTEST_CASES` env variable.

use std::borrow::Cow;

use banglakit_normalize::{Config, Locale, Normalizer, Profile};
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;

const FORBIDDEN: [char; 4] = ['\u{200B}', '\u{FEFF}', '\u{2060}', '\u{00AD}'];

fn cases() -> u32 {
    std::env::var("PROPTEST_CASES")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(512)
}

fn set(c: &mut Config, name: &str, value: &str) {
    c.set_option(name, value).expect("valid option");
}

/// Named configurations the properties run against.
fn configs() -> Vec<(String, Config)> {
    let mut out = Vec::new();
    for (name, p) in [
        ("minimal", Profile::Minimal),
        ("standard", Profile::Standard),
        ("mt", Profile::Mt),
    ] {
        out.push((name.to_owned(), Config::from_profile(p)));
    }

    let mut all = Config::from_profile(Profile::Standard);
    set(&mut all, "digits", "bengali");
    set(&mut all, "emails", "token:<EMAIL>");
    set(&mut all, "urls", "token:<URL>");
    set(&mut all, "emoji", "token:<EMOJI>");
    set(&mut all, "punctuation", "ascii");
    set(&mut all, "form", "nfkc");
    set(&mut all, "collapse_whitespace", "true");
    out.push(("everything-on".to_owned(), all));

    let mut rm = Config::from_profile(Profile::Standard);
    set(&mut rm, "digits", "ascii");
    set(&mut rm, "emails", "remove");
    set(&mut rm, "urls", "remove");
    set(&mut rm, "emoji", "remove");
    out.push(("ascii-digits-remove".to_owned(), rm));
    out
}

fn normalizers() -> Vec<(String, Normalizer)> {
    let mut v = Vec::new();
    for (name, cfg) in configs() {
        for loc in [Locale::BnBd, Locale::BnIn] {
            v.push((format!("{name}/{loc:?}"), Normalizer::new(loc, cfg.clone())));
        }
    }
    v
}

/// One alphabet entry: a string fragment.
fn alphabet() -> impl Strategy<Value = String> {
    let bengali_letters = "অআইঈউঊঋএঐওঔকখগঘঙচছজঝঞটঠডঢণতথদধনপফবভমযরলশষসহড়ঢ়য়ৎ";
    let signs = "ািীুূৃেৈোৌ্ঁংঃ\u{09BC}";
    let letters: Vec<String> = bengali_letters.chars().map(String::from).collect();
    let signs: Vec<String> = signs.chars().map(String::from).collect();
    let digits: Vec<String> = "০১২৩৪৫৬৭৮৯".chars().map(String::from).collect();
    let ascii: Vec<String> = ('!'..='~').map(String::from).collect();
    let dev: Vec<String> = "अआइकखगचजतदनपमरलवशसह\u{093C}\u{200D}\u{1CF5}"
        .chars()
        .map(String::from)
        .collect();
    let odd = [
        "\u{200B}",
        "\u{200C}",
        "\u{200D}",
        "\u{FEFF}",
        "\u{2060}",
        "\u{00AD}",
        "\u{00A0}",
        "\u{2009}",
        "\u{3000}",
        "\r\n",
        "\r",
        "\n",
        "\t",
        " ",
        "  ",
        "|",
        "।",
        "॥",
        "।।",
        "\u{2018}",
        "\u{2019}",
        "\u{201C}",
        "\u{201D}",
        "\u{2014}",
        "\u{2013}",
        "\u{2026}",
        "ত্\u{200D}",
        "ত\u{09CD}",
        "ত\u{09CD}\u{200D}",
        "\u{09AF}\u{09BC}",
        "\u{09A1}\u{09BC}",
        "\u{09A2}\u{09BC}",
        "\u{09C7}\u{09BE}",
        "\u{09C7}\u{09D7}",
        "\u{FF21}",
        "\u{FB01}",
    ];
    let emoji = [
        "👍",
        "🏽",
        "👍🏽",
        "\u{FE0F}",
        "\u{FE0E}",
        "👨\u{200D}👩\u{200D}👧",
        "🇧🇩",
        "#\u{FE0F}\u{20E3}",
        "©",
        "😀",
    ];
    let frags = [
        "https://a.com/x1",
        "www.b.org",
        "me@x.com",
        "http://",
        "a@b",
        "x.y.z/",
    ];
    let pick = |v: &[&str]| -> Vec<String> { v.iter().map(|s| (*s).to_owned()).collect() };
    prop_oneof![
        8 => prop::sample::select(letters),
        4 => prop::sample::select(signs),
        2 => prop::sample::select(digits),
        3 => prop::sample::select(ascii),
        2 => prop::sample::select(dev),
        4 => prop::sample::select(pick(&odd)),
        2 => prop::sample::select(pick(&emoji)),
        1 => prop::sample::select(pick(&frags)),
    ]
}

/// Strings of 0..64 fragments.
fn text() -> impl Strategy<Value = String> {
    prop::collection::vec(alphabet(), 0..64).prop_map(|v| v.concat())
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: cases(),
        // Integration tests have no lib.rs next to them, so the default
        // `SourceParallel` lookup fails; point at the seed file directly.
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/invariants.proptest-regressions"
        )))),
        ..ProptestConfig::default()
    })]

    /// (a) no panic, (b) idempotent, (d) no invisible characters, (e) borrowed fixed point.
    #[test]
    fn clean_is_total_idempotent_and_tidy(x in text()) {
        for (name, n) in normalizers() {
            let once = n.clean(&x).into_owned();
            let twice = n.clean(&once);
            prop_assert_eq!(&*twice, once.as_str(), "not idempotent: {} on {:?}", name, x);
            prop_assert!(
                matches!(twice, Cow::Borrowed(_)),
                "fixed point returned owned: {} on {:?}", name, x
            );
            for c in FORBIDDEN {
                prop_assert!(!once.contains(c), "{:?} left by {} on {:?}", c, name, x);
            }
        }
    }

    /// (c) clean_batch equals mapping clean (also across the parallel threshold).
    #[test]
    fn batch_equals_map(xs in prop::collection::vec(text(), 0..80)) {
        for (name, n) in normalizers() {
            let expected: Vec<String> = xs.iter().map(|x| n.clean(x).into_owned()).collect();
            prop_assert_eq!(n.clean_batch(&xs), expected, "batch mismatch: {}", name);
        }
    }

    /// (f) explain agrees with clean.
    #[test]
    fn explain_matches_clean(x in text()) {
        for (name, n) in normalizers() {
            let cleaned = n.clean(&x).into_owned();
            let changes = n.explain(&x);
            if let Some(last) = changes.last() {
                prop_assert_eq!(&last.after, &cleaned, "explain tail: {} on {:?}", name, x);
            } else {
                prop_assert_eq!(&cleaned, &x, "no changes but clean differs: {}", name);
            }
            let mut prev = x.as_str();
            for c in &changes {
                prop_assert_eq!(&c.before, prev, "explain chain broken: {}", name);
                prop_assert_ne!(&c.before, &c.after);
                prev = &c.after;
            }
        }
    }
}

// ---- deterministic regression inputs ----

fn check_fixed(x: &str) {
    for (name, n) in normalizers() {
        let once = n.clean(x).into_owned();
        assert_eq!(n.clean(&once), once, "idempotence: {name} on {x:?}");
        assert!(
            matches!(n.clean(&once), Cow::Borrowed(_)),
            "borrowed: {name} on {x:?}"
        );
        assert_eq!(n.clean_batch(&[x]), vec![once.clone()], "batch: {name}");
        for c in FORBIDDEN {
            assert!(!once.contains(c), "{c:?} left: {name} on {x:?}");
        }
        if let Some(l) = n.explain(x).last() {
            assert_eq!(l.after, once, "explain: {name}");
        } else {
            assert_eq!(once, x, "explain: {name}");
        }
    }
}

#[test]
fn every_profile_builds_and_cleans_empty_text() {
    for p in [Profile::Minimal, Profile::Standard, Profile::Mt] {
        let n = Normalizer::new(Locale::BnBd, Config::from_profile(p));
        assert_eq!(n.clean(""), "");
        assert!(matches!(n.clean(""), Cow::Borrowed(_)));
    }
}

#[test]
fn regression_empty_and_blank() {
    check_fixed("");
    check_fixed("   ");
    check_fixed("\t\n \u{00A0}\u{3000}");
}

#[test]
fn regression_mixed_scripts_and_emoji() {
    check_fixed("বাংলা हिन्दी क\u{093C} 👍🏽 🇧🇩 ত\u{09CD}\u{200D} \u{1CF5} #\u{FE0F}\u{20E3} ©");
    check_fixed("আমি\u{200D}\u{200C}\u{200B} 👨\u{200D}👩\u{200D}👧 ভালো\u{FEFF}\u{2060}\u{00AD}");
}

#[test]
fn regression_crlf_and_unicode_spaces() {
    check_fixed("প্রথম\u{00A0}লাইন\r\nদ্বিতীয়\u{2009}লাইন\u{3000}শেষ\r\n\r\n");
    check_fixed("তিনি বললেন | আসি। https://a.com/x1 www.b.org me@x.com ১২৩ 123");
}

/// Shrunk proptest failures from the integration pass; each one crossed two rules.
#[test]
fn regression_cross_rule_idempotence() {
    for x in [
        "অ\u{00A0}।",                 // punctuation vs whitespace (NBSP before dari)
        "০\u{200C}অ",                 // zero_width vs digits (joiner after a Bengali digit)
        "0।অＡ",                      // digits vs punctuation (space added after dari)
        "http://০অ",                  // url vs digits (Bengali digit ended the URL)
        "http://\u{2018}০",           // url vs ASCII punctuation (curly quote ended the URL)
        "👍\u{9be}https://a.com/x1",  // url vs emoji (word boundary after a vowel sign)
        "অ\u{200C}অ🏽",               // emoji ate a letter glued to a skin tone
        "#\u{FE0F}\u{20E3}🏽",        // keycap + skin tone in one cluster
        "\u{9CD}\u{200D}\u{93C}",     // zero_width vs form (marks reorder after deletion)
        "ত\u{9CD}\u{9CD}\u{200D}অ",   // khanda_ta vs sign_order (repeated hasanta)
        "©\u{200D}🇧🇩",                // zero_width vs emoji (ZWJ before a flag)
        "me@x.com\u{200D}ক",          // zero_width vs email (joiner after Latin kept)
        "a@b০0www.b.org",             // email vs digits (Bengali digit ended the address)
        "می\u{200C}خواهم ന്\u{200D} ", // foreign joiners stay
    ] {
        check_fixed(x);
    }
}
