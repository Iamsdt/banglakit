//! [`Span`], [`Token`], [`TokenKind`], [`Tokenizer`] and the free functions.

use std::fmt;
use std::str::FromStr;

use banglakit_core::{Error, Locale};
use rayon::prelude::*;

use crate::config::{Config, RuleId};
use crate::{sentence, word};

/// One sentence: a slice of the input with its offsets.
///
/// `start`/`end` are UTF-8 byte offsets (`&text[s.start..s.end] == s.text`);
/// `char_start`/`char_end` count chars (Unicode scalar values) from the start
/// of the text, as Python string indices do. A span never starts or ends with
/// whitespace and is never empty.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Span<'a> {
    /// The sentence text, borrowed from the input.
    pub text: &'a str,
    /// Byte offset of the first byte.
    pub start: usize,
    /// Byte offset one past the last byte.
    pub end: usize,
    /// Char offset of the first char.
    pub char_start: usize,
    /// Char offset one past the last char.
    pub char_end: usize,
}

/// What a [`Token`] is.
///
/// `Display` / `FromStr` use the lowercase names in the variant docs (the
/// Python `Token.kind` values).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
pub enum TokenKind {
    /// `"word"`: letters (any script) with their signs, ZWJ / ZWNJ, possibly
    /// mixed with digits (`১০টি`, `MP3`), or an abbreviation with its dot (`ডা.`).
    Word,
    /// `"number"`: digits only (Bengali or ASCII or any other script), with
    /// `,` / `.` between digits (`১,২৫,০০০.৫০`).
    Number,
    /// `"punct"`: one punctuation char (`।`, `,`, `“`, `—`), or a run of `.` (`...`).
    Punct,
    /// `"url"`: a URL starting with `http://`, `https://`, `ftp://` or `www.`.
    Url,
    /// `"email"`: an e-mail address.
    Email,
    /// `"emoji"`: one emoji sequence (with skin tone, ZWJ joins, flag pair, keycap).
    Emoji,
    /// `"symbol"`: a symbol char (`৳`, `$`, `+`, `©`, `°`), with any combining marks after it.
    Symbol,
    /// `"other"`: a control or format char on its own (ZWSP, a stray ZWJ, BOM), or private use.
    Other,
}

impl TokenKind {
    /// All kinds.
    pub const ALL: [Self; 8] = [
        Self::Word,
        Self::Number,
        Self::Punct,
        Self::Url,
        Self::Email,
        Self::Emoji,
        Self::Symbol,
        Self::Other,
    ];

    /// The lowercase name (e.g. `"word"`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Word => "word",
            Self::Number => "number",
            Self::Punct => "punct",
            Self::Url => "url",
            Self::Email => "email",
            Self::Emoji => "emoji",
            Self::Symbol => "symbol",
            Self::Other => "other",
        }
    }
}

impl fmt::Display for TokenKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(self.as_str())
    }
}

impl FromStr for TokenKind {
    type Err = Error;

    /// Parses a kind name (exact lowercase match).
    ///
    /// # Errors
    ///
    /// [`Error::UnknownOption`] with name `"kind"` for any other value.
    fn from_str(s: &str) -> Result<Self, Error> {
        Self::ALL
            .into_iter()
            .find(|k| k.as_str() == s)
            .ok_or_else(|| Error::UnknownOption {
                name: "kind".to_owned(),
                value: s.to_owned(),
            })
    }
}

/// One word-level token: a slice of the input with its kind and offsets.
///
/// Offsets work as in [`Span`]. Whitespace is never part of a token.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Token<'a> {
    /// The token text, borrowed from the input.
    pub text: &'a str,
    /// What the token is.
    pub kind: TokenKind,
    /// Byte offset of the first byte.
    pub start: usize,
    /// Byte offset one past the last byte.
    pub end: usize,
    /// Char offset of the first char.
    pub char_start: usize,
    /// Char offset one past the last char.
    pub char_end: usize,
}

/// Splits Bengali text into sentences and word tokens. Thread-safe; build once
/// and reuse.
///
/// ```
/// use banglakit_tokenize::{Config, Locale, TokenKind, Tokenizer};
///
/// let t = Tokenizer::new(Locale::BnBd, Config::default());
/// let s: Vec<&str> = t.sentences("ডা. রহিম এসেছেন। আপনি কেমন আছেন?").iter().map(|s| s.text).collect();
/// assert_eq!(s, ["ডা. রহিম এসেছেন।", "আপনি কেমন আছেন?"]);
///
/// let w = t.words("দাম ১,২৫০ টাকা।");
/// assert_eq!(w[1].text, "১,২৫০");
/// assert_eq!(w[1].kind, TokenKind::Number);
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Tokenizer {
    locale: Locale,
    config: Config,
}

impl Tokenizer {
    /// A tokenizer for `locale` with `config`.
    pub fn new(locale: Locale, config: Config) -> Self {
        Self { locale, config }
    }

    /// The sentences of `text`, in order (see [`Span`] for the guarantees).
    pub fn sentences<'a>(&self, text: &'a str) -> Vec<Span<'a>> {
        sentences(text, self.locale, &self.config)
    }

    /// The word tokens of `text`, in order.
    pub fn words<'a>(&self, text: &'a str) -> Vec<Token<'a>> {
        words(text, self.locale, &self.config)
    }

    /// [`Tokenizer::sentences`] for every text, in parallel; order is preserved.
    pub fn sentences_batch<'a, S: AsRef<str> + Sync>(&self, texts: &'a [S]) -> Vec<Vec<Span<'a>>> {
        texts
            .par_iter()
            .map(|t| self.sentences(t.as_ref()))
            .collect()
    }

    /// [`Tokenizer::words`] for every text, in parallel; order is preserved.
    pub fn words_batch<'a, S: AsRef<str> + Sync>(&self, texts: &'a [S]) -> Vec<Vec<Token<'a>>> {
        texts.par_iter().map(|t| self.words(t.as_ref())).collect()
    }

    /// The enabled rules, in [`RuleId::ALL`] order, with their descriptions.
    pub fn rules(&self) -> Vec<(RuleId, &'static str)> {
        RuleId::ALL
            .into_iter()
            .filter(|r| self.config.is_enabled(*r))
            .map(|r| (r, r.description()))
            .collect()
    }

    /// The locale.
    pub const fn locale(&self) -> Locale {
        self.locale
    }

    /// The configuration.
    pub const fn config(&self) -> &Config {
        &self.config
    }
}

/// The sentences of `text` (see [`Span`] and [`Tokenizer`]).
///
/// The locale is accepted for API symmetry; `bn-BD` and `bn-IN` give the same
/// result today (one shared abbreviation list).
///
/// ```
/// use banglakit_tokenize::{Config, Locale, sentences};
///
/// let s = sentences("সে বলল, “আমি যাব।” তারপর চলে গেল।", Locale::BnIn, &Config::default());
/// assert_eq!(s[0].text, "সে বলল, “আমি যাব।”");
/// assert_eq!(s[1].text, "তারপর চলে গেল।");
/// ```
pub fn sentences<'a>(text: &'a str, locale: Locale, config: &Config) -> Vec<Span<'a>> {
    let _ = locale;
    sentence::split(text, config)
}

/// The word tokens of `text` (see [`Token`] and [`Tokenizer`]).
///
/// The locale is accepted for API symmetry; `bn-BD` and `bn-IN` give the same
/// result today.
///
/// ```
/// use banglakit_tokenize::{Config, Locale, words};
///
/// let w: Vec<&str> = words("আমি বাংলায় গান গাই।", Locale::BnBd, &Config::default())
///     .iter()
///     .map(|t| t.text)
///     .collect();
/// assert_eq!(w, ["আমি", "বাংলায়", "গান", "গাই", "।"]);
/// ```
pub fn words<'a>(text: &'a str, locale: Locale, config: &Config) -> Vec<Token<'a>> {
    let _ = locale;
    word::split(text, config)
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn assert_send_sync<T: Send + Sync>() {}
    const _: () = assert_send_sync::<Tokenizer>();
    const _: () = assert_send_sync::<Config>();
    const _: () = assert_send_sync::<Token<'static>>();
    const _: () = assert_send_sync::<Span<'static>>();

    #[test]
    fn kind_strings_roundtrip() {
        let names = [
            "word", "number", "punct", "url", "email", "emoji", "symbol", "other",
        ];
        for (k, n) in TokenKind::ALL.into_iter().zip(names) {
            assert_eq!(k.to_string(), n);
            assert_eq!(n.parse::<TokenKind>(), Ok(k));
        }
        assert!("Word".parse::<TokenKind>().is_err());
    }

    #[test]
    fn rules_lists_enabled_in_order() {
        let mut c = Config::default();
        c.disable("pipe").unwrap();
        let t = Tokenizer::new(Locale::BnIn, c);
        let ids: Vec<RuleId> = t.rules().into_iter().map(|(r, _)| r).collect();
        assert!(!ids.contains(&RuleId::Pipe) && !ids.contains(&RuleId::Hyphenated));
        assert_eq!(ids.first(), Some(&RuleId::Dari));
        assert_eq!(ids.len(), RuleId::ALL.len() - 2);
        assert_eq!(t.locale(), Locale::BnIn);
        assert!(!t.config().is_enabled(RuleId::Pipe));
        assert!(format!("{t:?}").contains("BnIn"));
    }
}
