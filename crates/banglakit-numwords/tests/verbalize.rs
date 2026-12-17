//! Example-based tests of the text verbalizer, one group per verbalizer.

use std::borrow::Cow;

use banglakit_numwords::{Config, Locale, RupeeWord, TimeStyle, Verbalizer, VerbalizerId};

fn bd(text: &str) -> String {
    Verbalizer::new(Locale::BnBd, Config::default())
        .verbalize(text)
        .into_owned()
}

fn inn(text: &str) -> String {
    Verbalizer::new(Locale::BnIn, Config::default())
        .verbalize(text)
        .into_owned()
}

fn with(locale: Locale, f: impl FnOnce(&mut Config), text: &str) -> String {
    let mut c = Config::default();
    f(&mut c);
    Verbalizer::new(locale, c).verbalize(text).into_owned()
}

fn check(cases: &[(&str, &str)], run: impl Fn(&str) -> String) {
    for (input, want) in cases {
        assert_eq!(run(input), *want, "input: {input:?}");
    }
}

#[test]
fn no_digits_is_borrowed() {
    let v = Verbalizer::new(Locale::BnBd, Config::default());
    for t in ["", "বাংলা ভাষা", "৳ টাকা % Tk", "rahim@example.com"] {
        assert!(matches!(v.verbalize(t), Cow::Borrowed(_)), "{t:?}");
    }
}

#[test]
fn ids_are_read_digit_by_digit() {
    check(
        &[
            (
                "মোবাইল ০১৭১২-৩৪৫৬৭৮।",
                "মোবাইল শূন্য এক সাত এক দুই তিন চার পাঁচ ছয় সাত আট।",
            ),
            (
                "ফোন +880 1712-345678",
                "ফোন প্লাস আট আট শূন্য এক সাত এক দুই তিন চার পাঁচ ছয় সাত আট",
            ),
            (
                "এনআইডি ১২৩৪৫৬৭৮৯০",
                "এনআইডি এক দুই তিন চার পাঁচ ছয় সাত আট নয় শূন্য",
            ),
        ],
        bd,
    );
    check(
        &[
            (
                "আধার 2345 6789 0124",
                "আধার দুই তিন চার পাঁচ ছয় সাত আট নয় শূন্য এক দুই চার",
            ),
            ("PAN ABCPD1234E", "PAN ABCPD এক দুই তিন চার E"),
        ],
        inn,
    );
}

#[test]
fn emails_are_left_alone() {
    // "০–০a@a.aa.0@a.aa": proptest regression (a number running into an address).
    for t in [
        "ইমেইল rahim12@example.com",
        "লিখুন a.12@x.com এ",
        "12@x.org",
        "১–০a@a.aa",
    ] {
        assert_eq!(bd(t), t);
    }
}

#[test]
fn dates() {
    check(
        &[
            ("17/12/2026", "সতেরোই ডিসেম্বর দুই হাজার ছাব্বিশ"),
            ("২০২৬-১২-১৭", "সতেরোই ডিসেম্বর দুই হাজার ছাব্বিশ"),
            ("০৫.০৩.২০২৫", "পাঁচই মার্চ দুই হাজার পঁচিশ"),
            ("17/12/26", "সতেরোই ডিসেম্বর ছাব্বিশ"),
            ("১৭ ডিসেম্বর ২০২৬", "সতেরোই ডিসেম্বর দুই হাজার ছাব্বিশ"),
            ("১৭ই ডিসেম্বর", "সতেরোই ডিসেম্বর"),
            ("17 December 2026", "সতেরোই ডিসেম্বর দুই হাজার ছাব্বিশ"),
            ("ডিসেম্বর ১৭, ২০২৬", "ডিসেম্বর সতেরো, দুই হাজার ছাব্বিশ"),
            ("জানুয়ারি ২০২৬", "জানুয়ারি দুই হাজার ছাব্বিশ"),
            ("১লা বৈশাখ", "পয়লা বৈশাখ"),
            ("২৫ বৈশাখ", "পঁচিশে বৈশাখ"),
            ("২১শে ফেব্রুয়ারি", "একুশে ফেব্রুয়ারি"),
            ("৪ঠা জুলাই", "চৌঠা জুলাই"),
            ("১৫ই আগস্টের", "পনেরোই আগস্টের"),
            ("১০-১২ ডিসেম্বর", "দশই থেকে বারোই ডিসেম্বর"),
            ("১৯৭১ সালের ১৬ ডিসেম্বর", "উনিশশো একাত্তর সালের ষোলোই ডিসেম্বর"),
            ("৫ মেয়ে", "পাঁচ মেয়ে"),
            ("32/13/2026", "বত্রিশ/তেরো/দুই হাজার ছাব্বিশ"),
        ],
        bd,
    );
    assert_eq!(inn("১৪ এপ্রিল"), "চোদ্দোই এপ্রিল");
}

#[test]
fn times() {
    check(
        &[
            ("10:30", "দশটা ত্রিশ মিনিট"),
            ("১০:৩০", "দশটা ত্রিশ মিনিট"),
            ("10:00", "দশটা"),
            ("10:05", "দশটা পাঁচ মিনিট"),
            ("10:30:15", "দশটা ত্রিশ মিনিট পনেরো সেকেন্ড"),
            ("2:30 pm", "দুপুর দুইটা ত্রিশ মিনিট"),
            ("7:00 AM", "সকাল সাতটা"),
            ("5:15am", "ভোর পাঁচটা পনেরো মিনিট"),
            ("11:59 p.m.", "রাত এগারোটা উনষাট মিনিট"),
            ("14:05", "দুপুর দুইটা পাঁচ মিনিট"),
            ("18:30", "সন্ধ্যা ছয়টা ত্রিশ মিনিট"),
            ("00:15", "রাত বারোটা পনেরো মিনিট"),
            ("12:00", "বারোটা"),
            ("রাত ১০:৩০", "রাত দশটা ত্রিশ মিনিট"),
            ("রাত ২২:০০", "রাত দশটা"),
            ("১০:০০-১২:০০", "দশটা থেকে বারোটা"),
            ("25:00", "পঁচিশ:শূন্য শূন্য"),
            // Bengali am/pm words (corpus finding), with ণ and ন spellings.
            ("৯:১৩ অপরাহ্ন", "রাত নয়টা তেরো মিনিট"),
            ("১১:৪৫ পূর্বাহ্ণ", "সকাল এগারোটা পঁয়তাল্লিশ মিনিট"),
            ("২:০৫ অপরাহ্ণে", "দুপুর দুইটা পাঁচ মিনিটে"),
        ],
        bd,
    );
    assert_eq!(inn("2:30 pm"), "দুপুর দুটো ত্রিশ মিনিট");
    let colloquial = |t: &str| with(Locale::BnBd, |c| c.time = TimeStyle::Colloquial, t);
    check(
        &[
            ("10:30", "সাড়ে দশটা"),
            ("10:15", "সোয়া দশটা"),
            ("10:45", "পৌনে এগারোটা"),
            ("12:45", "পৌনে একটা"),
            ("1:30", "দেড়টা"),
            ("2:30 pm", "দুপুর আড়াইটা"),
            ("10:20", "দশটা বিশ মিনিট"),
        ],
        colloquial,
    );
}

#[test]
fn currency() {
    check(
        &[
            ("৳১২.৫০", "বারো টাকা পঞ্চাশ পয়সা"),
            ("৳ ৫০০", "পাঁচশো টাকা"),
            ("Tk 500", "পাঁচশো টাকা"),
            ("Tk.500", "পাঁচশো টাকা"),
            ("Tk500", "পাঁচশো টাকা"),
            ("500 Tk", "পাঁচশো টাকা"),
            ("৫০০৳", "পাঁচশো টাকা"),
            ("৫০০ টাকা", "পাঁচশো টাকা"),
            ("১২.৫০ টাকার", "বারো টাকা পঞ্চাশ পয়সার"),
            ("৳১,২৫,০০০", "এক লাখ পঁচিশ হাজার টাকা"),
            ("৳১০.০০", "দশ টাকা"),
            ("৳১০.৫", "দশ টাকা পঞ্চাশ পয়সা"),
            ("৳০.৫০", "পঞ্চাশ পয়সা"),
            ("৳১০.১২৫", "দশ দশমিক এক দুই পাঁচ টাকা"),
            ("৳৫ কোটি", "পাঁচ কোটি টাকা"),
            ("$1.5 billion", "এক দশমিক পাঁচ বিলিয়ন ডলার"),
            ("$5.99", "পাঁচ ডলার নিরানব্বই সেন্ট"),
            ("€20", "বিশ ইউরো"),
            ("£3", "তিন পাউন্ড"),
            ("₹1,200", "এক হাজার দুইশো রুপি"),
            ("Rs. 50", "পঞ্চাশ রুপি"),
            ("১০ রুপী", "দশ রুপী"),
        ],
        bd,
    );
    assert_eq!(inn("₹1,200"), "এক হাজার দুইশো টাকা");
    assert_eq!(inn("Rs 1,20,000"), "এক লক্ষ কুড়ি হাজার টাকা");
    assert_eq!(
        with(Locale::BnIn, |c| c.rupee = Some(RupeeWord::Rupi), "₹1,200"),
        "এক হাজার দুইশো রুপি"
    );
}

#[test]
fn percent() {
    check(
        &[
            ("৫০%", "পঞ্চাশ শতাংশ"),
            ("১২.৫ %", "বারো দশমিক পাঁচ শতাংশ"),
            ("-৫%", "মাইনাস পাঁচ শতাংশ"),
            ("১০-১২%", "দশ থেকে বারো শতাংশ"),
        ],
        bd,
    );
}

#[test]
fn ordinals() {
    check(
        &[
            ("১ম", "প্রথম"),
            ("২য়", "দ্বিতীয়"),
            ("২\u{09DF}", "দ্বিতীয়"), // composed য় U+09DF
            ("৩য় স্থান", "তৃতীয় স্থান"),
            ("৪র্থ", "চতুর্থ"),
            ("৬ষ্ঠ", "ষষ্ঠ"),
            ("১০ম শ্রেণি", "দশম শ্রেণি"),
            ("১১তম", "এগারোতম"),
            ("১০০তম", "একশোতম"),
            ("21st", "একুশতম"),
            ("2nd", "দ্বিতীয়"),
        ],
        bd,
    );
}

#[test]
fn years() {
    check(
        &[
            ("১৯৭১ সালে", "উনিশশো একাত্তর সালে"),
            ("২০২৫ সালের", "দুই হাজার পঁচিশ সালের"),
            ("১৪৩১ বঙ্গাব্দ", "চৌদ্দশো একত্রিশ বঙ্গাব্দ"),
            ("1757 খ্রিস্টাব্দে", "সতেরোশো সাতান্ন খ্রিস্টাব্দে"),
            ("১৯৭১", "এক হাজার নয়শো একাত্তর"),
        ],
        bd,
    );
}

#[test]
fn counters() {
    check(
        &[
            ("৫টা", "পাঁচটা"),
            ("১০টি", "দশটি"),
            ("২টি", "দুটি"),
            ("৩জন", "তিনজন"),
            ("২টা", "দুইটা"),
            ("১০০টি", "একশোটি"),
            ("৫টায়", "পাঁচটায়"),
            ("১০-১২টা", "দশ থেকে বারোটা"),
        ],
        bd,
    );
    assert_eq!(inn("২টা"), "দুটো");
}

#[test]
fn ranges() {
    check(
        &[
            ("১০-১২", "দশ থেকে বারো"),
            ("১০–১২", "দশ থেকে বারো"),
            ("৩-১", "তিন-এক"),
            ("২০২৫-২৬", "দুই হাজার পঁচিশ থেকে ছাব্বিশ"),
            ("১-১০", "এক থেকে দশ"),
            // Corpus findings: a landline (leading 0) and a number plate are not ranges.
            ("০৮২১-৭২৬৫২৭", "শূন্য আট দুই এক সাত দুই ছয় পাঁচ দুই সাত"),
            ("ব-১৪-১৯৪৪", "ব-চৌদ্দ-এক হাজার নয়শো চুয়াল্লিশ"),
        ],
        bd,
    );
}

#[test]
fn numbers() {
    check(
        &[
            ("১,০০,০০০", "এক লাখ"),
            ("100,000", "এক লাখ"),
            ("1,234,567", "বারো লাখ চৌত্রিশ হাজার পাঁচশো সাতষট্টি"),
            ("1,2,3", "এক,দুই,তিন"),
            ("3.14", "তিন দশমিক এক চার"),
            ("১.২.৩", "এক.দুই.তিন"),
            ("তাপমাত্রা -৫ ডিগ্রি", "তাপমাত্রা মাইনাস পাঁচ ডিগ্রি"),
            ("(-২)", "(মাইনাস দুই)"),
            ("০০৭", "শূন্য শূন্য সাত"),
            ("0", "শূন্য"),
            ("12345678901", "এক দুই তিন চার পাঁচ ছয় সাত আট নয় শূন্য এক"),
            ("দাম ১০.", "দাম দশ."),
            ("পৃষ্ঠা ২০", "পৃষ্ঠা বিশ"),
            ("COVID-19", "COVID-উনিশ"),
            ("৫ থেকে ১০", "পাঁচ থেকে দশ"),
            // Corpus findings: segments split at / keep decimals; dash-joined
            // digit runs of 7+ digits (or after +) are phone numbers.
            ("5.0/5", "পাঁচ দশমিক শূন্য/পাঁচ"),
            ("৩৪৫/১", "তিনশো পঁয়তাল্লিশ/এক"),
            ("৫+৩-২", "পাঁচ+তিন-দুই"),
            ("৮৮-০২-৭৯১৪৩০৮", "আট আট-শূন্য দুই-সাত নয় এক চার তিন শূন্য আট"),
            ("৮৪৩২৩৬১-৩", "আট চার তিন দুই তিন ছয় এক-তিন"),
            ("+৮৮০-২-৮৩১১৫৮৬", "প্লাস আট আট শূন্য দুই আট তিন এক এক পাঁচ আট ছয়"),
        ],
        bd,
    );
    assert_eq!(inn("পৃষ্ঠা ২০"), "পৃষ্ঠা কুড়ি");
    assert_eq!(inn("১,২০,০০০ জন"), "এক লক্ষ কুড়ি হাজার জন");
}

#[test]
fn glued_to_ascii_words_is_left_alone() {
    // "12BDT০", "০Tk5": proptest regressions (an ASCII code touching a Bengali digit).
    for t in [
        "MP3",
        "H2O",
        "5G",
        "v1.2",
        "abc123def",
        "5Tk12",
        "12BDT০",
        "০Tk5",
    ] {
        assert_eq!(bd(t), t, "{t:?}");
    }
}

#[test]
fn disable_falls_through() {
    let off = |id: &str, t: &str| with(Locale::BnBd, |c| c.disable(id).unwrap(), t);
    assert_eq!(off("date", "17/12/2026"), "সতেরো/বারো/দুই হাজার ছাব্বিশ");
    assert_eq!(off("number", "১২৩ টি"), "১২৩ টি");
    assert_eq!(off("currency", "৳৫০"), "৳পঞ্চাশ");
    assert_eq!(off("range", "১০-১২"), "দশ-বারো");
    assert_eq!(off("ordinal", "১ম"), "একম");
    assert_eq!(
        off("ids", "০১৭১২৩৪৫৬৭৮"),
        "শূন্য এক সাত এক দুই তিন চার পাঁচ ছয় সাত আট"
    );
    assert_eq!(off("year", "১৯৭১ সালে"), "এক হাজার নয়শো একাত্তর সালে");
}

#[test]
fn explain_reports_spans() {
    let v = Verbalizer::new(Locale::BnBd, Config::default());
    let text = "দাম ৳৫০, ছাড় ১০%";
    let found = v.explain(text);
    assert_eq!(found.len(), 2);
    assert_eq!(found[0].verbalizer, VerbalizerId::Currency);
    assert_eq!(found[0].text, "৳৫০");
    assert_eq!(found[0].spoken, "পঞ্চাশ টাকা");
    assert_eq!(&text[found[0].start..found[0].end], "৳৫০");
    assert_eq!((found[0].char_start, found[0].char_end), (4, 7));
    assert_eq!(found[1].verbalizer, VerbalizerId::Percent);
    assert_eq!(found[1].text, "১০%");
    assert_eq!(found[1].spoken, "দশ শতাংশ");
}

#[test]
fn verbalizers_lists_enabled_in_order() {
    let mut c = Config::default();
    c.disable("range").unwrap();
    let v = Verbalizer::new(Locale::BnIn, c);
    let ids: Vec<VerbalizerId> = v.verbalizers().into_iter().map(|(id, _)| id).collect();
    let mut want = VerbalizerId::ALL.to_vec();
    want.retain(|id| *id != VerbalizerId::Range);
    assert_eq!(ids, want);
    assert_eq!(v.locale(), Locale::BnIn);
    assert!(format!("{v:?}").contains("BnIn"));
}

#[test]
fn batch_matches_single() {
    let v = Verbalizer::new(Locale::BnBd, Config::default());
    let inputs: Vec<String> = (0..500)
        .map(|i| format!("{i} জন, ৳{i}.{:02}, {}:{:02}", i % 100, i % 24, i % 60))
        .collect();
    let single: Vec<String> = inputs.iter().map(|t| v.verbalize(t).into_owned()).collect();
    assert_eq!(v.verbalize_batch(&inputs), single);
    assert_eq!(v.verbalize_batch::<&str>(&[]), Vec::<String>::new());
}

#[test]
fn verbalizer_is_send_sync() {
    const fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<Verbalizer>();
    assert_send_sync::<Config>();
    assert_send_sync::<banglakit_numwords::Replacement>();
}

#[test]
fn free_function_uses_default_config() {
    assert_eq!(banglakit_numwords::verbalize("৫টা", Locale::BnBd), "পাঁচটা");
}

#[test]
fn spoken_unit_is_not_doubled() {
    check(
        &[
            ("৯:৪৫ মিনিটে", "নয়টা পঁয়তাল্লিশ মিনিটে"),
            ("৯:৪৫ মিনিট", "নয়টা পঁয়তাল্লিশ মিনিট"),
            ("৯:৪৫ মিনিটের", "নয়টা পঁয়তাল্লিশ মিনিটের"),
            ("১০:৩০:১৫ সেকেন্ডে", "দশটা ত্রিশ মিনিট পনেরো সেকেন্ডে"),
            ("৳৫০০ টাকা", "পাঁচশো টাকা"),
            ("৳৫০০ টাকার", "পাঁচশো টাকার"),
            ("৳ ৫০০ টাকা", "পাঁচশো টাকা"),
            ("$৫ ডলার", "পাঁচ ডলার"),
            ("২০% শতাংশ", "বিশ শতাংশ"),
            ("২০%শতাংশ", "বিশ শতাংশ"),
            ("১০-১২% শতাংশ", "দশ থেকে বারো শতাংশ"),
            ("১০:৩০টা", "দশটা ত্রিশ মিনিট"),
            ("১০:০০টায়", "দশটায়"),
            ("১০:৩০টায়", "দশটা ত্রিশ মিনিটে"),
        ],
        bd,
    );
}

#[test]
fn space_is_added_next_to_letters() {
    check(
        &[
            ("১০০%সবাই পাবেন", "একশো শতাংশ সবাই পাবেন"),
            ("সবাই১০০", "সবাই একশো"),
            ("সবাই১০০%সবাই", "সবাই একশো শতাংশ সবাই"),
            ("৳৫০টাকা", "পঞ্চাশ টাকা"),
            ("৫০০৳দাম", "পাঁচশো টাকা দাম"),
            ("১০:৩০সকাল", "দশটা ত্রিশ মিনিট সকাল"),
            ("১০০% সবাই", "একশো শতাংশ সবাই"),
            ("৫টাও", "পাঁচটাও"),
        ],
        bd,
    );
    assert_eq!(inn("১০০%সবাই"), "একশো শতাংশ সবাই");
}

#[test]
fn price_suffix_is_dropped() {
    check(
        &[
            ("৫০০/- টাকা", "পাঁচশো টাকা"),
            ("৫০০/= টাকা", "পাঁচশো টাকা"),
            ("৳৫০০/-", "পাঁচশো টাকা"),
            ("৳৫০০/- মাত্র", "পাঁচশো টাকা মাত্র"),
            ("Tk 1,200/-", "এক হাজার দুইশো টাকা"),
            ("দাম ৫০০/-।", "দাম পাঁচশো।"),
        ],
        bd,
    );
    assert_eq!(inn("₹১,২০০/-"), "এক হাজার দুইশো টাকা");
    let v = Verbalizer::new(Locale::BnBd, Config::default());
    let text = "৳৫০০/- টাকা";
    let found = v.explain(text);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].text, text);
    assert_eq!(found[0].spoken, "পাঁচশো টাকা");
}
