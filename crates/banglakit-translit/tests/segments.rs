//! Segment scanner: what is converted, what is kept, and `explain`.

use std::borrow::Cow;

use banglakit_translit::{Config, Locale, SegmentKind, Transliterator};

fn tr(config: Config) -> Transliterator {
    Transliterator::new(Locale::BnBd, config)
}

fn avro(text: &str) -> String {
    tr(Config::default()).transliterate(text).into_owned()
}

fn kinds(t: &Transliterator, text: &str) -> Vec<(SegmentKind, String, String)> {
    t.explain(text)
        .into_iter()
        .map(|s| (s.kind, s.text, s.output))
        .collect()
}

fn config(f: impl FnOnce(&mut Config)) -> Config {
    let mut c = Config::default();
    f(&mut c);
    c
}

// ------------------------------------------------------------ non-ASCII

#[test]
fn bengali_is_untouched() {
    assert_eq!(avro("আমি বাংলায় গান গাই।"), "আমি বাংলায় গান গাই।");
    assert_eq!(avro("আমি ami"), "আমি আমি");
    assert_eq!(avro("amiআমিtumi"), "আমিআমিতুমি");
}

#[test]
fn other_non_ascii_is_untouched() {
    assert_eq!(avro("ami 😀 tumi"), "আমি 😀 তুমি");
    assert_eq!(avro("café"), "চাফé");
    assert_eq!(avro("ami\u{00A0}tumi"), "আমি\u{00A0}তুমি");
    assert_eq!(avro("১২৩ ami"), "১২৩ আমি");
}

#[test]
fn whitespace_and_newlines_kept() {
    assert_eq!(avro("ami\ttumi\nse  o"), "আমি\tতুমি\nসে  অ");
    assert_eq!(avro(""), "");
    assert_eq!(avro("   "), "   ");
}

#[test]
fn borrowed_when_nothing_changes() {
    let t = tr(Config::default());
    for s in ["", "আমি", "  \n", "😀 —", "...", "- + = ( )", "১০:৩০"] {
        assert!(matches!(t.transliterate(s), Cow::Borrowed(_)), "{s:?}");
    }
    assert!(matches!(t.transliterate("ami"), Cow::Owned(_)));
    // `.` and `:` before a Bengali digit are kept (the reference grammar only
    // knows ASCII digits and would write ১০ঃ৩০ / ১।৫).
    assert_eq!(t.transliterate("১০:৩০ ১.৫ :৫"), "১০:৩০ ১.৫ :৫");
    assert_eq!(t.transliterate("১০: ৫."), "১০ঃ ৫।");
}

// ------------------------------------------------------------ numbers

#[test]
fn numbers() {
    for (input, want) in [
        ("10:30", "১০:৩০"),
        ("1.5", "১.৫"),
        ("1,000", "১,০০০"),
        ("1,00,000.50", "১,০০,০০০.৫০"),
        (".5", ".৫"),
        ("..5", "।।৫"),
        ("...5", "...৫"),
        ("1.ek", "১।এক"),
        ("1.", "১।"),
        ("mp3", "ম্প৩"),
        ("a.5", "আ.৫"),
        ("50%", "৫০%"),
        ("$100", "৳১০০"),
        ("2026-12-17", "২০২৬-১২-১৭"),
    ] {
        assert_eq!(avro(input), want, "{input:?}");
    }
}

#[test]
fn keep_digits() {
    let t = tr(config(|c| c.keep_digits = true));
    assert_eq!(t.transliterate("ami 10:30 e jabo"), "আমি 10:30 এ জাব");
    assert_eq!(t.transliterate("1.5 kg"), "1.5 কগ");
    assert_eq!(t.transliterate("1.ek"), "1।এক");
    assert!(matches!(t.transliterate("10:30"), Cow::Borrowed(_)));
}

#[test]
fn number_segments() {
    let t = tr(Config::default());
    assert_eq!(
        kinds(&t, "ami 10:30"),
        vec![
            (SegmentKind::Phonetic, "ami ".into(), "আমি ".into()),
            (SegmentKind::Number, "10:30".into(), "১০:৩০".into()),
        ]
    );
}

// ------------------------------------------------------------ URLs

#[test]
fn urls_kept() {
    for (input, want) in [
        (
            "ami banglakit use kori https://x.com",
            "আমি বাংলাকিত উসে করি https://x.com",
        ),
        (
            "dekho http://a.b/c?d=1&e=f#g.",
            "দেখ http://a.b/c?d=1&e=f#g।",
        ),
        ("(https://x.com/a_(b))", "(https://x.com/a_(b))"),
        ("(https://x.com)", "(https://x.com)"),
        ("link: www.example.org, ok", "লিঙ্কঃ www.example.org, অক"),
        ("HTTPS://X.COM", "HTTPS://X.COM"),
        ("ftp://files.x.net/a", "ftp://files.x.net/a"),
        // ASCII `:` is Avro visarga even next to Bengali text (see docs, Limits).
        ("লিংক:https://x.com দেখ", "লিংকঃhttps://x.com দেখ"),
        ("site:x.com ache", "সিতেঃx.com আছে"),
        ("x.com e jao", "x.com এ জাও"),
        ("prothom-alo.com.bd te", "prothom-alo.com.bd তে"),
        ("example.com/path?q=1 dekho", "example.com/path?q=1 দেখ"),
        ("ami.tumi", "আমি।তুমি"),
        ("ki.hobe", "কি।হবে"),
        ("https://", "হত্তপ্সঃ//"),
        ("www.", "ও্ব্ব।"),
    ] {
        assert_eq!(avro(input), want, "{input:?}");
    }
}

#[test]
fn url_segment_and_option() {
    let t = tr(Config::default());
    assert_eq!(
        kinds(&t, "dekho https://x.com."),
        vec![
            (SegmentKind::Phonetic, "dekho ".into(), "দেখ ".into()),
            (
                SegmentKind::Url,
                "https://x.com".into(),
                "https://x.com".into()
            ),
            (SegmentKind::Phonetic, ".".into(), "।".into()),
        ]
    );
    let off = tr(config(|c| c.keep_urls = false));
    assert_eq!(off.transliterate("x.com"), "এক্স।চম");
}

// ------------------------------------------------------------ e-mail

#[test]
fn emails_kept() {
    for (input, want) in [
        ("email: a@b.com", "এমাইলঃ a@b.com"),
        ("mail:a.b+c@x-y.co.uk.", "মাইলঃa.b+c@x-y.co.uk।"),
        ("<me@site.org>", "<me@site.org>"),
        ("ami@ghore", "আমি@ঘরে"),
        ("@home", "@হমে"),
        ("a@b", "আ@ব"),
    ] {
        assert_eq!(avro(input), want, "{input:?}");
    }
    let t = tr(Config::default());
    assert_eq!(
        kinds(&t, "a@b.com")[0].0,
        SegmentKind::Email,
        "{:?}",
        kinds(&t, "a@b.com")
    );
    let off = tr(config(|c| c.keep_emails = false));
    assert_eq!(off.transliterate("a@b.com"), "আ@ব।চম");
}

// ------------------------------------------------------------ verbatim

#[test]
fn verbatim_off_by_default() {
    assert_eq!(avro("ami {use} kori"), "আমি {উসে} করি");
}

#[test]
fn verbatim_on() {
    let t = tr(config(|c| c.verbatim = true));
    for (input, want) in [
        ("ami {banglakit} use kori", "আমি banglakit উসে করি"),
        ("{two words} ok", "two words অক"),
        ("{}", ""),
        ("{ami", "{আমি"),
        ("ami}", "আমি}"),
        ("{a}{b}", "ab"),
        ("{{x}}", "{x}"),
        ("{https://x.com}", "https://x.com"),
    ] {
        assert_eq!(t.transliterate(input), want, "{input:?}");
    }
    assert_eq!(
        kinds(&t, "{x} ami"),
        vec![
            (SegmentKind::Verbatim, "{x}".into(), "x".into()),
            (SegmentKind::Phonetic, " ami".into(), " আমি".into()),
        ]
    );
}

// ------------------------------------------------------------ explain

#[test]
fn explain_offsets_and_concat() {
    let t = tr(config(|c| c.verbatim = true));
    let text = "আমি ami 10:30 {x} a@b.com https://x.com 😀 tumi.";
    let segs = t.explain(text);
    let mut byte = 0;
    let mut chr = 0;
    let mut out = String::new();
    for s in &segs {
        assert_eq!(s.start, byte, "{s:?}");
        assert_eq!(s.char_start, chr, "{s:?}");
        assert_eq!(text.get(s.start..s.end), Some(s.text.as_str()));
        assert_eq!(s.char_end - s.char_start, s.text.chars().count());
        byte = s.end;
        chr = s.char_end;
        out.push_str(&s.output);
    }
    assert_eq!(byte, text.len());
    assert_eq!(out, t.transliterate(text));
    let ks: Vec<SegmentKind> = segs.iter().map(|s| s.kind).collect();
    assert_eq!(
        ks,
        [
            SegmentKind::NonAscii,
            SegmentKind::Phonetic,
            SegmentKind::Number,
            SegmentKind::Phonetic,
            SegmentKind::Verbatim,
            SegmentKind::Phonetic,
            SegmentKind::Email,
            SegmentKind::Phonetic,
            SegmentKind::Url,
            SegmentKind::Phonetic,
            SegmentKind::NonAscii,
            SegmentKind::Phonetic,
        ]
    );
}

#[test]
fn explain_empty() {
    assert_eq!(tr(Config::default()).explain(""), Vec::new());
}

// ------------------------------------------------------------ types

#[test]
fn segment_kind_strings() {
    for k in SegmentKind::ALL {
        assert_eq!(k.as_str().parse::<SegmentKind>(), Ok(k));
        assert_eq!(k.to_string(), k.as_str());
    }
    let names: Vec<&str> = SegmentKind::ALL.iter().map(|k| k.as_str()).collect();
    assert_eq!(
        names,
        [
            "phonetic",
            "number",
            "non_ascii",
            "url",
            "email",
            "verbatim"
        ]
    );
    assert!("nope".parse::<SegmentKind>().is_err());
}

#[test]
fn config_defaults() {
    let c = Config::default();
    assert!(c.keep_urls && c.keep_emails && !c.keep_digits && !c.verbatim);
}

#[test]
fn batch_equals_map() {
    let t = tr(Config::default());
    let texts: Vec<String> = (0..200).map(|i| format!("ami {i} bar a@b.com")).collect();
    let want: Vec<String> = texts
        .iter()
        .map(|s| t.transliterate(s).into_owned())
        .collect();
    assert_eq!(t.transliterate_batch(&texts), want);
    assert_eq!(t.transliterate_batch(&texts[..3]), want[..3]);
    assert_eq!(t.transliterate_batch::<&str>(&[]), Vec::<String>::new());
}

#[test]
fn locale_and_debug() {
    let t = Transliterator::new(Locale::BnIn, Config::default());
    assert_eq!(t.locale(), Locale::BnIn);
    assert_eq!(*t.config(), Config::default());
    let d = format!("{t:?}");
    assert!(d.contains("BnIn") && d.contains("keep_urls"), "{d}");
}

const fn assert_send_sync<T: Send + Sync>() {}
const _: () = assert_send_sync::<Transliterator>();
