//! Property tests: no panics, offsets, the sentence gap invariant, coverage,
//! batch == map.

use banglakit_tokenize::{Config, Locale, NewlineMode, RuleId, TokenKind, Tokenizer};
use proptest::prelude::*;

fn configs() -> Vec<Config> {
    let mut line = Config::default();
    line.newlines = NewlineMode::Line;
    let mut all_off = Config::default();
    for r in RuleId::ALL {
        all_off.set_rule(r, false);
    }
    let mut all_on = Config::default();
    all_on.set_rule(RuleId::Hyphenated, true);
    all_on.abbreviations.push("সহ".to_owned());
    let mut no_punct = Config::default();
    no_punct.punct = false;
    vec![Config::default(), line, all_off, all_on, no_punct]
}

/// Bengali-text-shaped fragments: words, signs, joiners, digits, terminators,
/// quotes, abbreviations, URLs, e-mails, emoji, whitespace of all kinds.
fn fragment() -> BoxedStrategy<String> {
    prop_oneof![
        3 => "[অ-হা-ৌ্ংঃঁ়ৎ]{1,6}",
        1 => "[০-৯0-9]{1,4}([,.][০-৯0-9]{1,3}){0,2}",
        3 => "[ \n\r\t\u{00A0}\u{2029}]{1,3}",
        3 => "[।॥?!.…|,;:\"'“”‘’()\\[\\]{}«»-]{1,3}",
        1 => "[\u{200C}\u{200D}\u{200B}\u{FE0F}\u{20E3}\u{1F3FD}]",
        1 => "(ডা|মো|ড|সা|এ|কে|না|Dr|No|Mr|e|g|J|U|S|A|সহ|এম)\\.",
        1 => "(https?://|www\\.|ftp://)[a-z0-9./?=&()_-]{0,12}",
        1 => "[a-z0-9._+-]{1,5}@[a-z0-9-]{1,5}\\.[a-z]{1,3}",
        1 => "(😀|👍🏽|👨\u{200D}👩\u{200D}👧|🇧🇩|#\u{FE0F}\u{20E3}|❤\u{FE0F}|❤|©)",
        1 => "[A-Za-z]{1,5}",
        1 => "\\PC{1,3}",
        1 => ".{1,2}",
    ]
    .boxed()
}

fn text() -> impl Strategy<Value = String> {
    prop::collection::vec(fragment(), 0..16).prop_map(|v| v.concat())
}

fn any_text() -> impl Strategy<Value = String> {
    prop_oneof![3 => text(), 1 => any::<String>()]
}

fn char_offset(text: &str, byte: usize) -> usize {
    text.get(..byte).map_or(usize::MAX, |h| h.chars().count())
}

fn all_whitespace(s: Option<&str>) -> bool {
    s.is_some_and(|s| s.chars().all(char::is_whitespace))
}

fn check_sentences(text: &str, t: &Tokenizer) -> Result<(), TestCaseError> {
    let spans = t.sentences(text);
    let mut pos = 0;
    for s in &spans {
        prop_assert!(s.start >= pos && s.end > s.start, "{spans:?}");
        prop_assert_eq!(text.get(s.start..s.end), Some(s.text));
        prop_assert!(!s.text.starts_with(char::is_whitespace), "{:?}", s.text);
        prop_assert!(!s.text.ends_with(char::is_whitespace), "{:?}", s.text);
        prop_assert!(
            all_whitespace(text.get(pos..s.start)),
            "gap before {:?}",
            s.text
        );
        prop_assert_eq!(s.char_start, char_offset(text, s.start));
        prop_assert_eq!(s.char_end, char_offset(text, s.end));
        pos = s.end;
    }
    prop_assert!(all_whitespace(text.get(pos..)), "tail after {spans:?}");
    // Hence: whitespace-free text is preserved.
    let squash = |s: &str| s.chars().filter(|c| !c.is_whitespace()).collect::<String>();
    let joined: String = spans.iter().map(|s| s.text).collect();
    prop_assert_eq!(squash(&joined), squash(text));
    Ok(())
}

fn check_words(text: &str, t: &Tokenizer) -> Result<(), TestCaseError> {
    let tokens = t.words(text);
    let mut pos = 0;
    for tok in &tokens {
        prop_assert!(tok.start >= pos && tok.end > tok.start, "{tokens:?}");
        prop_assert_eq!(text.get(tok.start..tok.end), Some(tok.text));
        prop_assert!(!tok.text.contains(char::is_whitespace), "{tok:?}");
        prop_assert_eq!(tok.char_start, char_offset(text, tok.start));
        prop_assert_eq!(tok.char_end, char_offset(text, tok.end));
        let gap = text.get(pos..tok.start).unwrap_or("x");
        if t.config().punct {
            prop_assert!(
                gap.chars().all(char::is_whitespace),
                "gap {gap:?} before {tok:?}"
            );
        } else {
            prop_assert!(tok.kind != TokenKind::Punct);
        }
        match tok.kind {
            TokenKind::Number => prop_assert!(
                tok.text
                    .chars()
                    .all(|c| c.is_numeric() || c == ',' || c == '.'),
                "{tok:?}"
            ),
            TokenKind::Email => prop_assert!(tok.text.contains('@')),
            TokenKind::Url => prop_assert!(
                tok.text.to_ascii_lowercase().starts_with("http")
                    || tok.text.to_ascii_lowercase().starts_with("www.")
                    || tok.text.to_ascii_lowercase().starts_with("ftp")
            ),
            _ => {}
        }
        pos = tok.end;
    }
    if t.config().punct {
        prop_assert!(all_whitespace(text.get(pos..)), "tail after {tokens:?}");
    }
    Ok(())
}

proptest! {
    #[test]
    fn sentence_invariants(s in any_text()) {
        for c in configs() {
            check_sentences(&s, &Tokenizer::new(Locale::BnBd, c))?;
        }
    }

    #[test]
    fn word_invariants(s in any_text()) {
        for c in configs() {
            check_words(&s, &Tokenizer::new(Locale::BnBd, c))?;
        }
    }

    #[test]
    fn locales_agree(s in text()) {
        let bd = Tokenizer::new(Locale::BnBd, Config::default());
        let ind = Tokenizer::new(Locale::BnIn, Config::default());
        prop_assert_eq!(bd.sentences(&s), ind.sentences(&s));
        prop_assert_eq!(bd.words(&s), ind.words(&s));
    }

    #[test]
    fn batch_is_map(texts in prop::collection::vec(text(), 0..80)) {
        let t = Tokenizer::new(Locale::BnBd, Config::default());
        let s: Vec<_> = texts.iter().map(|x| t.sentences(x)).collect();
        prop_assert_eq!(t.sentences_batch(&texts), s);
        let w: Vec<_> = texts.iter().map(|x| t.words(x)).collect();
        prop_assert_eq!(t.words_batch(&texts), w);
    }
}
