//! Word tokenization examples, both locales.

use banglakit_tokenize::{Config, Locale, Token, TokenKind, Tokenizer, words};

use TokenKind::{Email, Emoji, Number, Other, Punct, Symbol, Url, Word};

fn tokens_with<'a>(text: &'a str, config: &Config) -> Vec<Token<'a>> {
    let bd = words(text, Locale::BnBd, config);
    assert_eq!(
        bd,
        words(text, Locale::BnIn, config),
        "locales differ on {text:?}"
    );
    bd
}

fn texts_with<'a>(text: &'a str, config: &Config) -> Vec<&'a str> {
    tokens_with(text, config).iter().map(|t| t.text).collect()
}

fn texts(text: &str) -> Vec<&str> {
    texts_with(text, &Config::default())
}

fn kinds(text: &str) -> Vec<(&str, TokenKind)> {
    tokens_with(text, &Config::default())
        .iter()
        .map(|t| (t.text, t.kind))
        .collect()
}

fn with(rule: &str, on: bool) -> Config {
    let mut c = Config::default();
    if on {
        c.enable(rule).unwrap();
    } else {
        c.disable(rule).unwrap();
    }
    c
}

#[test]
fn simple_sentence() {
    assert_eq!(
        kinds("আমি বাংলায় গান গাই।"),
        [
            ("আমি", Word),
            ("বাংলায়", Word),
            ("গান", Word),
            ("গাই", Word),
            ("।", Punct)
        ]
    );
    assert_eq!(
        texts("তুমি কেমন আছ? ভালো, ধন্যবাদ!"),
        ["তুমি", "কেমন", "আছ", "?", "ভালো", ",", "ধন্যবাদ", "!"]
    );
}

#[test]
fn bengali_words_stay_intact() {
    // র‍্যাব: ra + ZWJ + hasanta + ya (the ZWJ makes the ya-phala form).
    let rab = "\u{09B0}\u{200D}\u{09CD}\u{09AF}\u{09BE}\u{09AC}";
    assert_eq!(texts(&format!("{rab} সদস্য")), [rab, "সদস্য"]);
    // ZWNJ inside a word (ক্‌ষ: ka + hasanta + ZWNJ + ssa).
    let ksa = "\u{0995}\u{09CD}\u{200C}\u{09B7}";
    assert_eq!(texts(ksa), [ksa]);
    // Decomposed nukta ya (য + U+09BC) and precomposed U+09DF.
    let decomposed = "\u{09AC}\u{09BE}\u{0982}\u{09B2}\u{09BE}\u{09AF}\u{09BC}";
    assert_eq!(texts(decomposed), [decomposed]);
    assert_eq!(texts("বাংলা\u{09DF}"), ["বাংলা\u{09DF}"]);
    // Khanda ta, and the old spelling ta + hasanta + ZWJ.
    assert_eq!(texts("উৎসব"), ["উৎসব"]);
    let old = "\u{0989}\u{09A4}\u{09CD}\u{200D}\u{09B8}\u{09AC}";
    assert_eq!(texts(old), [old]);
    // Word-final ta + hasanta + ZWJ.
    let final_zwj = "\u{09B9}\u{09A0}\u{09BE}\u{09A4}\u{09CD}\u{200D}";
    assert_eq!(texts(&format!("{final_zwj} এল")), [final_zwj, "এল"]);
    // Visarga used as an abbreviation mark, chandrabindu, conjuncts.
    assert_eq!(texts("মোঃ রহিম চাঁদ দেখলেন"), ["মোঃ", "রহিম", "চাঁদ", "দেখলেন"]);
}

#[test]
fn numbers() {
    assert_eq!(
        kinds("দাম ১,২৫,০০০.৫০ টাকা।"),
        [
            ("দাম", Word),
            ("১,২৫,০০০.৫০", Number),
            ("টাকা", Word),
            ("।", Punct)
        ]
    );
    assert_eq!(texts("3.14, 1,000."), ["3.14", ",", "1,000", "."]);
    assert_eq!(kinds("১০টি আম")[0], ("১০টি", Word));
    assert_eq!(kinds("২য় স্থান")[0], ("২য়", Word));
    assert_eq!(kinds("MP3 ফাইল")[0], ("MP3", Word));
    assert_eq!(
        texts_with("১,২৫০", &with("numbers", false)),
        ["১", ",", "২৫০"]
    );
    assert_eq!(texts("১০-১২ জন"), ["১০", "-", "১২", "জন"]);
    // Regression (proptest): a joiner after a digit is not part of the number.
    assert_eq!(
        kinds("০\u{200C}0"),
        [("০", Number), ("\u{200C}", Other), ("0", Number)]
    );
}

#[test]
fn punctuation() {
    assert_eq!(
        kinds("“হ্যাঁ”—সে বলল..."),
        [
            ("“", Punct),
            ("হ্যাঁ", Word),
            ("”", Punct),
            ("—", Punct),
            ("সে", Word),
            ("বলল", Word),
            ("...", Punct)
        ]
    );
    assert_eq!(
        texts("(ক) [খ] {গ}"),
        ["(", "ক", ")", "[", "খ", "]", "{", "গ", "}"]
    );
    assert_eq!(texts("কেন?!"), ["কেন", "?", "!"]);
    assert_eq!(
        texts_with("আমি, তুমি। সে…", &{
            let mut c = Config::default();
            c.punct = false;
            c
        }),
        ["আমি", "তুমি", "সে"]
    );
}

#[test]
fn symbols_and_other() {
    assert_eq!(
        kinds("৳৫০০ + ১০% ©"),
        [
            ("৳", Symbol),
            ("৫০০", Number),
            ("+", Symbol),
            ("১০", Number),
            ("%", Punct),
            ("©", Symbol)
        ]
    );
    assert_eq!(
        kinds("ক\u{200B}খ"),
        [("ক", Word), ("\u{200B}", Other), ("খ", Word)]
    );
    assert_eq!(kinds("\u{0007}")[0].1, Other);
    assert_eq!(kinds("\u{200D}ক")[0], ("\u{200D}", Other));
    assert_eq!(kinds("২৫°C")[1], ("°", Symbol));
}

#[test]
fn emoji() {
    assert_eq!(
        kinds("ভালো👍🏽 👨\u{200D}👩\u{200D}👧 🇧🇩 #\u{FE0F}\u{20E3} ❤\u{FE0F} ❤"),
        [
            ("ভালো", Word),
            ("👍🏽", Emoji),
            ("👨\u{200D}👩\u{200D}👧", Emoji),
            ("🇧🇩", Emoji),
            ("#\u{FE0F}\u{20E3}", Emoji),
            ("❤\u{FE0F}", Emoji),
            ("❤", Symbol)
        ]
    );
    assert_eq!(texts("😀😀"), ["😀", "😀"]);
    assert_eq!(
        tokens_with("👍🏽", &with("emoji", false))
            .iter()
            .map(|t| t.kind)
            .collect::<Vec<_>>(),
        [Symbol, Symbol]
    );
}

#[test]
fn urls_and_emails() {
    assert_eq!(
        kinds("দেখুন https://bn.wikipedia.org/wiki/Dhaka?x=1, এবং www.example.com।"),
        [
            ("দেখুন", Word),
            ("https://bn.wikipedia.org/wiki/Dhaka?x=1", Url),
            (",", Punct),
            ("এবং", Word),
            ("www.example.com", Url),
            ("।", Punct)
        ]
    );
    assert_eq!(
        kinds("(https://en.wikipedia.org/wiki/Bengal_(region))")[1],
        ("https://en.wikipedia.org/wiki/Bengal_(region)", Url)
    );
    assert_eq!(
        kinds("ইমেইল:rahim.uddin@example.com.bd."),
        [
            ("ইমেইল", Word),
            (":", Punct),
            ("rahim.uddin@example.com.bd", Email),
            (".", Punct)
        ]
    );
    assert_eq!(kinds("a@b")[0], ("a", Word));
    assert_eq!(
        texts_with("www.a.com", &with("urls", false)),
        ["www", ".", "a", ".", "com"]
    );
    assert_eq!(
        texts_with("x@y.com", &with("emails", false)),
        ["x", "@", "y", ".", "com"]
    );
}

#[test]
fn split_scripts() {
    assert_eq!(
        kinds("দেখুনhttps://a.com/x"),
        [("দেখুন", Word), ("https://a.com/x", Url)]
    );
    assert_eq!(texts("ফেসবুকFacebook"), ["ফেসবুক", "Facebook"]);
    assert_eq!(
        texts_with("ফেসবুকFacebook", &with("split_scripts", false)),
        ["ফেসবুকFacebook"]
    );
    assert_eq!(texts("১০টি10টা"), ["১০টি10টা"]);
}

#[test]
fn apostrophes_and_hyphens() {
    assert_eq!(texts("don't it’s"), ["don't", "it’s"]);
    // Bengali elisions (CC-100): দু’জন, আ’লীগ; a closing quote is not joined.
    assert_eq!(texts("দু’জন আ'লীগ"), ["দু’জন", "আ'লীগ"]);
    assert_eq!(texts("‘জলদস্যু’ নিহত"), ["‘", "জলদস্যু", "’", "নিহত"]);
    assert_eq!(texts("১’২"), ["১", "’", "২"]);
    assert_eq!(
        texts_with("don't", &with("apostrophes", false)),
        ["don", "'", "t"]
    );
    assert_eq!(texts("খেলা-ধুলা"), ["খেলা", "-", "ধুলা"]);
    assert_eq!(
        texts_with("খেলা-ধুলা ১০-১২ well-known -x", &with("hyphenated", true)),
        ["খেলা-ধুলা", "১০", "-", "১২", "well-known", "-", "x"]
    );
}

#[test]
fn abbreviations_keep_their_dot() {
    assert_eq!(
        kinds("ডা. রহিম ও Dr. Sen এলেন."),
        [
            ("ডা.", Word),
            ("রহিম", Word),
            ("ও", Word),
            ("Dr.", Word),
            ("Sen", Word),
            ("এলেন", Word),
            (".", Punct)
        ]
    );
    assert_eq!(
        texts_with("ডা. রহিম", &with("abbreviations", false)),
        ["ডা", ".", "রহিম"]
    );
    let mut c = Config::default();
    c.abbreviations.push("সহ".to_owned());
    assert_eq!(texts_with("সহ. সভাপতি", &c), ["সহ.", "সভাপতি"]);
}

#[test]
fn offsets() {
    let text = "আমি  ভাত।";
    let t = Tokenizer::new(Locale::BnBd, Config::default());
    let w = t.words(text);
    assert_eq!(w.len(), 3);
    assert_eq!((w[1].start, w[1].end), (11, 20));
    assert_eq!((w[1].char_start, w[1].char_end), (5, 8));
    assert_eq!((w[2].char_start, w[2].char_end), (8, 9));
    for tok in &w {
        assert_eq!(&text[tok.start..tok.end], tok.text);
    }
}

#[test]
fn edge_inputs() {
    assert_eq!(texts(""), Vec::<&str>::new());
    assert_eq!(texts(" \n\t\u{00A0}"), Vec::<&str>::new());
    assert_eq!(texts("Hello, world!"), ["Hello", ",", "world", "!"]);
    // A combining sign with no base is kept as a word.
    assert_eq!(kinds("\u{09BE}")[0], ("\u{09BE}", Word));
}
