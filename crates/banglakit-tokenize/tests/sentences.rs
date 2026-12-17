//! Sentence splitting examples, both locales.

use banglakit_tokenize::{Config, Locale, NewlineMode, Tokenizer, sentences};

/// Sentences of `text` with `config`; asserts bn-BD and bn-IN agree.
fn split_with(text: &str, config: &Config) -> Vec<String> {
    let bd: Vec<String> = sentences(text, Locale::BnBd, config)
        .iter()
        .map(|s| s.text.to_owned())
        .collect();
    let ind: Vec<String> = sentences(text, Locale::BnIn, config)
        .iter()
        .map(|s| s.text.to_owned())
        .collect();
    assert_eq!(bd, ind, "locales differ on {text:?}");
    bd
}

fn split(text: &str) -> Vec<String> {
    split_with(text, &Config::default())
}

fn without(rule: &str) -> Config {
    let mut c = Config::default();
    c.disable(rule).unwrap();
    c
}

#[test]
fn dari_and_question() {
    assert_eq!(split("আমি ভাত খাই। তুমি কী খাও?"), ["আমি ভাত খাই।", "তুমি কী খাও?"]);
    assert_eq!(
        split("কী সুন্দর!!! তুমি কি দেখেছ?! আমি দেখিনি।"),
        ["কী সুন্দর!!!", "তুমি কি দেখেছ?!", "আমি দেখিনি।"]
    );
    // Glued sentences still split at a dari.
    assert_eq!(split("ভালো আছি।তুমি?"), ["ভালো আছি।", "তুমি?"]);
    assert_eq!(split("জয় হোক॥ বাংলার জয়॥"), ["জয় হোক॥", "বাংলার জয়॥"]);
    assert_eq!(split("দুই দাঁড়ি।। পরের অংশ"), ["দুই দাঁড়ি।।", "পরের অংশ"]);
}

#[test]
fn dari_verse_numbers_stay() {
    assert_eq!(
        split("ধনধান্য পুষ্প ভরা আমাদের এই বসুন্ধরা ॥১॥ তাহার মাঝে আছে দেশ এক ॥২॥"),
        ["ধনধান্য পুষ্প ভরা আমাদের এই বসুন্ধরা ॥১॥", "তাহার মাঝে আছে দেশ এক ॥২॥"]
    );
}

#[test]
fn closing_quotes_and_brackets() {
    assert_eq!(
        split("সে বলল, “আমি যাব।” তারপর চলে গেল।"),
        ["সে বলল, “আমি যাব।”", "তারপর চলে গেল।"]
    );
    assert_eq!(
        split("(এটি একটি উদাহরণ।) পরের বাক্য।"),
        ["(এটি একটি উদাহরণ।)", "পরের বাক্য।"]
    );
    assert_eq!(
        split("সে বলল \"যাও।\" আমি গেলাম।"),
        ["সে বলল \"যাও।\"", "আমি গেলাম।"]
    );
    assert_eq!(split("‘কেন?’ সে জানতে চাইল।"), ["‘কেন?’", "সে জানতে চাইল।"]);
    // A curly closing quote after a space still closes (CC-100: "কিছু …. ”").
    assert_eq!(
        split("সে বলল, “কারণ কিছু …. ” তারপর থামল।"),
        ["সে বলল, “কারণ কিছু …. ”", "তারপর থামল।"]
    );
    assert_eq!(split("দেখো। ’৭১ সালে"), ["দেখো।", "’৭১ সালে"]);
    // An ASCII quote glued to the next word opens the next sentence.
    assert_eq!(
        split("আমরা খাই।\"নতুন\" কথা শুনুন।"),
        ["আমরা খাই।", "\"নতুন\" কথা শুনুন।"]
    );
    assert_eq!(
        split_with("“আমি যাব।” তারপর", &without("closing_quotes")),
        ["“আমি যাব।", "” তারপর"]
    );
}

#[test]
fn bengali_abbreviations() {
    assert_eq!(
        split("ডা. মো. রহিম উদ্দিন আজ ঢাকায় আসবেন। তিনি একজন চিকিৎসক।"),
        ["ডা. মো. রহিম উদ্দিন আজ ঢাকায় আসবেন।", "তিনি একজন চিকিৎসক।"]
    );
    assert_eq!(
        split("ড. মুহাম্মদ ইউনূস ২০০৬ সালে নোবেল পুরস্কার পান. তিনি গ্রামীণ ব্যাংকের প্রতিষ্ঠাতা."),
        [
            "ড. মুহাম্মদ ইউনূস ২০০৬ সালে নোবেল পুরস্কার পান.",
            "তিনি গ্রামীণ ব্যাংকের প্রতিষ্ঠাতা."
        ]
    );
    assert_eq!(
        split("মহানবী হযরত মুহাম্মদ (সা.) বলেছেন, জ্ঞান অর্জন করা ফরজ। হযরত আলী (রা.) ছিলেন চতুর্থ খলিফা।"),
        [
            "মহানবী হযরত মুহাম্মদ (সা.) বলেছেন, জ্ঞান অর্জন করা ফরজ।",
            "হযরত আলী (রা.) ছিলেন চতুর্থ খলিফা।"
        ]
    );
    assert_eq!(
        split("মোসা. রহিমা খাতুন ও লে. কর্নেল (অব.) করিম উপস্থিত ছিলেন।"),
        ["মোসা. রহিমা খাতুন ও লে. কর্নেল (অব.) করিম উপস্থিত ছিলেন।"]
    );
    assert_eq!(
        split("রহিম ট্রেডার্স প্রা. লি. গত বছর ৫০০ খ্রি. পূর্বের মুদ্রা কিনেছে।"),
        ["রহিম ট্রেডার্স প্রা. লি. গত বছর ৫০০ খ্রি. পূর্বের মুদ্রা কিনেছে।"]
    );
    // Visarga as abbreviation mark is part of the word, never a terminator.
    assert_eq!(
        split("মোঃ করিম (৪৫) গতকাল গ্রেপ্তার হন। ডাঃ সেন বললেন।"),
        ["মোঃ করিম (৪৫) গতকাল গ্রেপ্তার হন।", "ডাঃ সেন বললেন।"]
    );
    assert_eq!(
        split_with("মোসা. রহিমা এলেন।", &without("abbreviations")),
        ["মোসা.", "রহিমা এলেন।"]
    );
}

#[test]
fn extra_abbreviations() {
    let mut c = Config::default();
    c.abbreviations.push("সহ".to_owned());
    assert_eq!(split_with("সহ. সভাপতি এলেন।", &c), ["সহ. সভাপতি এলেন।"]);
    assert_eq!(split("সহ. সভাপতি এলেন।"), ["সহ.", "সভাপতি এলেন।"]);
}

#[test]
fn english_abbreviations() {
    assert_eq!(
        split("Dr. Rahman arrived. He said hello."),
        ["Dr. Rahman arrived.", "He said hello."]
    );
    assert_eq!(
        split("Md. Karim and Mst. Rahima met Prof. Sen at 5 p.m. on Monday."),
        ["Md. Karim and Mst. Rahima met Prof. Sen at 5 p.m. on Monday."]
    );
    assert_eq!(
        split("Use tools, e.g. this one. Fine."),
        ["Use tools, e.g. this one.", "Fine."]
    );
    // Lower-case "no." is the word "no".
    assert_eq!(split("I said no. Then left."), ["I said no.", "Then left."]);
    assert_eq!(split("See No. 5 here."), ["See No. 5 here."]);
}

#[test]
fn initials() {
    assert_eq!(
        split("শেরে বাংলা এ. কে. ফজলুল হক ছিলেন প্রধানমন্ত্রী। তিনি বরিশালে জন্মগ্রহণ করেন।"),
        [
            "শেরে বাংলা এ. কে. ফজলুল হক ছিলেন প্রধানমন্ত্রী।",
            "তিনি বরিশালে জন্মগ্রহণ করেন।"
        ]
    );
    assert_eq!(
        split("এ.কে.এম. শামসুজ্জামান বি.এ. পাস করার পর এম.এ. পড়েন।"),
        ["এ.কে.এম. শামসুজ্জামান বি.এ. পাস করার পর এম.এ. পড়েন।"]
    );
    assert_eq!(
        split("J. K. Rowling wrote it. Then rest."),
        ["J. K. Rowling wrote it.", "Then rest."]
    );
    // Sentence-final particles are not initials.
    assert_eq!(
        split("আমি যাব না. তুমি যাও. সে কি. আমি তো."),
        ["আমি যাব না.", "তুমি যাও.", "সে কি.", "আমি তো."]
    );
    assert_eq!(
        split_with("এ. কে. ফজলুল", &without("initials")),
        ["এ.", "কে.", "ফজলুল"]
    );
}

#[test]
fn dari_list_enumerators() {
    assert_eq!(
        split("নিয়মাবলী: ১। প্রথম নিয়ম। ২। দ্বিতীয় নিয়ম।"),
        ["নিয়মাবলী:", "১। প্রথম নিয়ম।", "২। দ্বিতীয় নিয়ম।"]
    );
    assert_eq!(
        split("৩। গ্রাহক ১ জিবি ডাটা পাবেন।"),
        ["৩। গ্রাহক ১ জিবি ডাটা পাবেন।"]
    );
    assert_eq!(split("১। প্রথম। ২। দ্বিতীয়।"), ["১। প্রথম।", "২। দ্বিতীয়।"]);
    assert_eq!(split("1। first। 2। second।"), ["1। first।", "2। second।"]);
    assert_eq!(split("ক। প্রথম। খ। দ্বিতীয়।"), ["ক। প্রথম।", "খ। দ্বিতীয়।"]);
    assert_eq!(split("তালিকা\n২। স্যানিটেশন"), ["তালিকা\n২। স্যানিটেশন"]);
    // A number ending a sentence is not an enumerator.
    assert_eq!(
        split("তার বয়স ২৫। সে ঢাকায় থাকে।"),
        ["তার বয়স ২৫।", "সে ঢাকায় থাকে।"]
    );
    assert_eq!(split("১। প্রথম।"), ["১। প্রথম।"]);
    assert_eq!(
        split_with("১। প্রথম", &without("list_numbers")),
        ["১।", "প্রথম"]
    );
}

#[test]
fn numbers_and_lists() {
    assert_eq!(
        split("পাইয়ের মান প্রায় ৩.১৪। আবার 3.14 লিখলেও চলে।"),
        ["পাইয়ের মান প্রায় ৩.১৪।", "আবার 3.14 লিখলেও চলে।"]
    );
    assert_eq!(
        split("১. প্রথমে চাল ধুয়ে নিন। ২. তারপর পানি দিন।"),
        ["১. প্রথমে চাল ধুয়ে নিন।", "২. তারপর পানি দিন।"]
    );
    assert_eq!(
        split_with("১. প্রথমে", &without("list_numbers")),
        ["১.", "প্রথমে"]
    );
    // Enumerators after `:` / `,` / `;` / `(` / a dash, or at the start of a line (CC-100).
    assert_eq!(
        split("নীতিমালা আছে: ১. জেন্ডার পলিসি, ২. ঋণ নীতিমালা,৩. শিশু সুরক্ষা।"),
        ["নীতিমালা আছে: ১. জেন্ডার পলিসি, ২. ঋণ নীতিমালা,৩. শিশু সুরক্ষা।"]
    );
    assert_eq!(split("তালিকা\n২. স্যানিটেশন"), ["তালিকা\n২. স্যানিটেশন"]);
    // A number that is not first in the sentence ends it.
    assert_eq!(split("আমার বয়স ২৫. তোমার?"), ["আমার বয়স ২৫.", "তোমার?"]);
}

#[test]
fn urls_and_emails() {
    assert_eq!(
        split("বিস্তারিত দেখুন https://www.prothomalo.com/bangladesh?id=12&x=!. ধন্যবাদ।"),
        [
            "বিস্তারিত দেখুন https://www.prothomalo.com/bangladesh?id=12&x=!.",
            "ধন্যবাদ।"
        ]
    );
    assert_eq!(
        split_with("দেখুন www.a.com/?q=1 এখানে", &without("urls")),
        ["দেখুন www.a.com/?", "q=1 এখানে"]
    );
    assert_eq!(
        split("যোগাযোগ: info@example.com.bd. অফিস খোলা থাকবে।"),
        ["যোগাযোগ: info@example.com.bd.", "অফিস খোলা থাকবে।"]
    );
}

#[test]
fn ellipsis() {
    assert_eq!(
        split("সে চলে গেল… আর ফিরল না।"),
        ["সে চলে গেল…", "আর ফিরল না।"]
    );
    assert_eq!(
        split("সে চলে গেল... আর ফিরল না।"),
        ["সে চলে গেল...", "আর ফিরল না।"]
    );
    assert_eq!(split("অপেক্ষা...আর না।"), ["অপেক্ষা...আর না।"]);
    // A spaced ellipsis stays one terminator run (CC-100: "আমি . . .").
    assert_eq!(
        split("বিবর্ণ আকাশ এবং আমি . . . তারপর।"),
        ["বিবর্ণ আকাশ এবং আমি . . .", "তারপর।"]
    );
    assert_eq!(split("শেষ। . ."), ["শেষ। . ."]);
    assert_eq!(split("শেষ। .NET ভালো"), ["শেষ।", ".NET ভালো"]);
    assert_eq!(
        split_with("সে চলে গেল… আর ফিরল না।", &without("ellipsis")),
        ["সে চলে গেল… আর ফিরল না।"]
    );
}

#[test]
fn pipe_as_dari() {
    assert_eq!(
        split("আমি ভাত খাই| তুমি কী খাও||"),
        ["আমি ভাত খাই|", "তুমি কী খাও||"]
    );
    assert_eq!(split("a | b"), ["a | b"]);
    assert_eq!(split_with("আমি খাই| তুমি", &without("pipe")), ["আমি খাই| তুমি"]);
}

#[test]
fn newlines() {
    let text = "প্রথম লাইন\nএকই বাক্য।\n\nনতুন অনুচ্ছেদ\r\n\r\nশেষ";
    assert_eq!(split(text), ["প্রথম লাইন\nএকই বাক্য।", "নতুন অনুচ্ছেদ", "শেষ"]);
    let mut c = Config::default();
    c.newlines = NewlineMode::Line;
    assert_eq!(
        split_with(text, &c),
        ["প্রথম লাইন", "একই বাক্য।", "নতুন অনুচ্ছেদ", "শেষ"]
    );
    // Blank line with spaces in it, and U+2029 PARAGRAPH SEPARATOR.
    assert_eq!(split("এক\n  \t\nদুই\u{2029}তিন"), ["এক", "দুই", "তিন"]);
    assert_eq!(split("এক\r\nদুই"), ["এক\r\nদুই"]);
}

#[test]
fn disabled_terminators() {
    assert_eq!(split_with("আমি খাই। তুমি", &without("dari")), ["আমি খাই। তুমি"]);
    assert_eq!(
        split_with("কেন? জানি না", &without("question")),
        ["কেন? জানি না"]
    );
    assert_eq!(split_with("শেষ. শুরু", &without("period")), ["শেষ. শুরু"]);
}

#[test]
fn edge_inputs() {
    assert_eq!(split(""), Vec::<String>::new());
    assert_eq!(split(" \n\t "), Vec::<String>::new());
    assert_eq!(split("শিরোনাম ছাড়া"), ["শিরোনাম ছাড়া"]);
    assert_eq!(split("  ।  "), ["।"]);
    assert_eq!(split("।।। ???"), ["।।।", "???"]);
    assert_eq!(
        split("Hello world. How are you?"),
        ["Hello world.", "How are you?"]
    );
}

#[test]
fn bn_in_examples() {
    assert_eq!(
        split("শ্রী অমিত মিত্র পশ্চিমবঙ্গের অর্থমন্ত্রী ছিলেন। তাঁর বাড়ি কলকাতায়।"),
        ["শ্রী অমিত মিত্র পশ্চিমবঙ্গের অর্থমন্ত্রী ছিলেন।", "তাঁর বাড়ি কলকাতায়।"]
    );
    assert_eq!(
        split("ড. অমর্ত্য সেন ১৯৯৮ সালে নোবেল পান। কলকাতা থেকে ৫ কি.মি. দূরে তাঁর স্কুল।"),
        [
            "ড. অমর্ত্য সেন ১৯৯৮ সালে নোবেল পান।",
            "কলকাতা থেকে ৫ কি.মি. দূরে তাঁর স্কুল।"
        ]
    );
}

#[test]
fn offsets() {
    let text = "  আমি খাই।  তুমি?";
    let t = Tokenizer::new(Locale::BnBd, Config::default());
    let s = t.sentences(text);
    assert_eq!(s.len(), 2);
    assert_eq!((s[0].start, s[0].char_start), (2, 2));
    assert_eq!(&text[s[1].start..s[1].end], "তুমি?");
    assert_eq!(s[1].char_start, 12);
    assert_eq!(s[1].char_end, 17);
    assert_eq!(s[1].end, text.len());
}
