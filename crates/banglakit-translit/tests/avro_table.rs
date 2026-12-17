//! Reference table: Avro phonetic input and the output of the reference Avro
//! grammar (the `OmicronLab` rules as published in `jsAvroPhonetic`), produced by
//! running that grammar as a black-box oracle on 2026-12-17 and checked to
//! equal okkhor's output. See `docs/translit.md`.

#![expect(
    clippy::unicode_not_nfc,
    reason = "Avro output writes য় ড় ঢ় as single code points, which NFC would split"
)]

use banglakit_translit::{Config, Locale, Transliterator, avro_to_bengali};

const TABLE: &[(&str, &str)] = &[
    ("ami", "আমি"),
    ("tumi", "তুমি"),
    ("apni", "আপ্নি"),
    ("amra", "আম্রা"),
    ("tomra", "তম্রা"),
    ("bangla", "বাংলা"),
    ("bangladesh", "বাংলাদেশ"),
    ("bharot", "ভারত"),
    ("bhalo", "ভাল"),
    ("bhalO", "ভালো"),
    ("valO", "ভালো"),
    ("kemon acho", "কেমন আছ"),
    ("kemon achO", "কেমন আছো"),
    ("ami bhalo achi", "আমি ভাল আছি"),
    ("shuvo", "শুভ"),
    ("shubho", "শুভ"),
    ("nOtun", "নোতুন"),
    ("notun", "নতুন"),
    ("bochor", "বছর"),
    ("amar sOnar bangla", "আমার সোনার বাংলা"),
    ("ami tOmay bhalobashi", "আমি তোমায় ভালবাশি"),
    ("ami tomake bhalobasi", "আমি তমাকে ভালবাসি"),
    ("khub", "খুব"),
    ("kotha", "কথা"),
    ("Thik ache", "ঠিক আছে"),
    ("Dhaka", "ঢাকা"),
    ("Dhaka bishwobiddaloy", "ঢাকা বিশ্ববিদ্দালয়"),
    ("kolkata", "কল্কাতা"),
    ("chaTTogram", "ছাট্টগ্রাম"),
    ("rajshahi", "রাজশাহি"),
    ("khulna", "খুলনা"),
    ("borishal", "বরিশাল"),
    ("rongpur", "রংপুর"),
    ("ma", "মা"),
    ("baba", "বাবা"),
    ("bhai", "ভাই"),
    ("bOn", "বোন"),
    ("bondhu", "বন্ধু"),
    ("pani", "পানি"),
    ("jol", "জল"),
    ("khabar", "খাবার"),
    ("bhat", "ভাত"),
    ("mach", "মাছ"),
    ("Dal", "ডাল"),
    ("cha", "ছা"),
    ("dudh", "দুধ"),
    ("ghor", "ঘর"),
    ("bari", "বারি"),
    ("shohor", "শহর"),
    ("gram", "গ্রাম"),
    ("desh", "দেশ"),
    ("manush", "মানুশ"),
    ("meye", "মেয়ে"),
    ("chele", "ছেলে"),
    ("boi", "বই"),
    ("pORa", "পোড়া"),
    ("lekha", "লেখা"),
    ("likhi", "লিখি"),
    ("bola", "বলা"),
    ("kaj", "কাজ"),
    ("kori", "করি"),
    ("korchi", "করছি"),
    ("jacchi", "জাচ্ছি"),
    ("khao", "খাও"),
    ("din", "দিন"),
    ("rat", "রাত"),
    ("sokal", "সকাল"),
    ("bikel", "বিকেল"),
    ("shondha", "শন্ধা"),
    ("aj", "আজ"),
    ("kal", "কাল"),
    ("porshu", "পরশু"),
    ("shomoy", "শময়"),
    ("ghonTa", "ঘন্টা"),
    ("kkhoma", "ক্ষমা"),
    ("kShoma", "ক্ষমা"),
    ("kxoma", "ক্ষমা"),
    ("lokkho", "লক্ষ"),
    ("shikkha", "শিক্ষা"),
    ("shikSha", "শিক্ষা"),
    ("porikkha", "পরিক্ষা"),
    ("ggan", "জ্ঞান"),
    ("jNGan", "জ্ঞান"),
    ("biggan", "বিজ্ঞান"),
    ("rrito", "ঋত"),
    ("rritu", "ঋতু"),
    ("krrishok", "কৃশক"),
    ("pRithibi", "পড়িথিবি"),
    ("shree", "শ্রী"),
    ("Sri", "শ্রি"),
    ("ongko", "অংক"),
    ("oNgko", "অঙ্ক"),
    ("rong", "রং"),
    ("ranga", "রাঙ্গা"),
    ("bangali", "বাঙ্গালি"),
    ("ingreji", "ইংরেজি"),
    ("inglish", "ইংলিশ"),
    ("o", "অ"),
    ("ore", "অরে"),
    ("oi", "অই"),
    ("OI", "ঐ"),
    ("OU", "ঔ"),
    ("OUShodh", "ঔষধ"),
    ("ai", "আই"),
    ("ei", "এই"),
    ("iu", "ইউ"),
    ("ghoTOt``kc", "ঘটোৎকচ"),
    ("ut``sob", "উৎসব"),
    ("bidyut``", "বিদ্যুৎ"),
    ("mot``sho", "মৎশ"),
    ("korrkoT", "কর্কট"),
    ("rrk", "র্ক"),
    ("aRa", "আড়া"),
    ("paRa", "পাড়া"),
    ("baRi", "বাড়ি"),
    ("aShaRh", "আষাঢ়"),
    ("kOrZo", "কোর\u{200D}্য"),
    ("kZ", "ক্য"),
    ("byakoron", "ব্যাকরন"),
    ("bZakoron", "ব্যাকরন"),
    ("zoti", "যতি"),
    ("kalI", "কালী"),
    ("nodI", "নদী"),
    ("nodee", "নদী"),
    ("kee", "কী"),
    ("kI", "কী"),
    ("kU", "কূ"),
    ("shUnno", "শূন্ন"),
    ("shUnZo", "শূন্য"),
    ("NGc", "ঞ্চ"),
    ("Ng", "ঙ"),
    ("NG", "ঞ"),
    ("anondo", "আনন্দ"),
    ("kanna", "কান্না"),
    ("ghoRa", "ঘড়া"),
    ("gaRi", "গাড়ি"),
    ("haoya", "হাওয়া"),
    ("khaoa", "খাওয়া"),
    ("deya", "দেয়া"),
    ("kheye", "খেয়ে"),
    ("kheyechi", "খেয়েছি"),
    ("abar", "আবার"),
    ("x", "এক্স"),
    ("bax", "বাক্স"),
    ("taxi", "তাক্সি"),
    ("kOmpiuTar", "কোম্পিউটার"),
    ("aishwarya", "আইশ্বার\u{200D}্যা"),
    ("okkhor. ami bangla likhi.", "অক্ষর। আমি বাংলা লিখি।"),
    (
        "amader valObasa hoye gel ghas, kheye gel goru ar diye gelo ba^sh",
        "আমাদের ভালোবাসা হয়ে গেল ঘাস, খেয়ে গেল গরু আর দিয়ে গেল বাঁশ",
    ),
    ("ami banglay gan gai", "আমি বাংলায় গান গাই"),
    ("ba^sh", "বাঁশ"),
    ("ca^d", "চাঁদ"),
    ("du:kho", "দুঃখ"),
    ("du:`kho", "দু:খ"),
    ("du,,kho", "দু্\u{200C}খ"),
    ("$100", "৳১০০"),
    ("1.5", "১.৫"),
    ("1.ek", "১।এক"),
    ("...", "..."),
    (".`", "."),
    ("..", "।।"),
    ("BANGLA", "বাঞলা"),
    ("Bangla", "বাংলা"),
    ("AMI", "আমী"),
    ("aa", "আআ"),
    ("oo", "উ"),
    ("w", "ও"),
    ("wa", "ওয়া"),
    ("y", "ইয়"),
    ("Y", "য়"),
    ("aYna", "আয়না"),
];

#[test]
fn table_has_at_least_100_entries() {
    assert!(TABLE.len() >= 100, "{}", TABLE.len());
}

#[test]
fn reference_table_bn_bd() {
    let t = Transliterator::new(Locale::BnBd, Config::default());
    let mut bad = Vec::new();
    for (input, want) in TABLE {
        let got = t.transliterate(input);
        if got != *want {
            bad.push(format!("{input:?}: got {got:?}, want {want:?}"));
        }
    }
    assert!(
        bad.is_empty(),
        "{} mismatches:\n{}",
        bad.len(),
        bad.join("\n")
    );
}

#[test]
fn reference_table_bn_in_is_the_same() {
    for (input, want) in TABLE {
        assert_eq!(avro_to_bengali(input, Locale::BnIn), *want, "{input:?}");
    }
}

#[test]
fn colon_before_digit_is_kept() {
    // Reference grammar: `:` followed by a digit stays `:` (okkhor writes ঃ).
    for (input, want) in [
        ("10:30", "১০:৩০"),
        (":5", ":৫"),
        ("somoy 10:30", "সম\u{9DF} ১০:৩০"),
        ("::5", "ঃ:৫"),
        ("du:kho 1:2", "দুঃখ ১:২"),
    ] {
        assert_eq!(avro_to_bengali(input, Locale::BnBd), want, "{input:?}");
    }
}
