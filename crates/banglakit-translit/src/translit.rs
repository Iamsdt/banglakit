//! [`Transliterator`]: Avro phonetic conversion of mixed text.

use std::borrow::Cow;
use std::fmt;

use banglakit_core::Locale;
use okkhor::parser::Parser;
use rayon::prelude::*;

use crate::config::{Config, SegmentKind};
use crate::scan::{Piece, scan};

/// Batches smaller than this run on the calling thread.
const PARALLEL_MIN: usize = 64;

/// Bengali digits ০–৯.
const BENGALI_DIGITS: [char; 10] = ['০', '১', '২', '৩', '৪', '৫', '৬', '৭', '৮', '৯'];

/// One span of the input, as [`Transliterator::explain`] reports it.
///
/// `start..end` are byte offsets into the input (`&text[s.start..s.end] == s.text`);
/// `char_start..char_end` are the same span in chars, which is what Python
/// string indexing uses. The segments tile the input, and their `output`s
/// joined are what [`Transliterator::transliterate`] returns.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Segment {
    /// Why the span was converted or kept.
    pub kind: SegmentKind,
    /// Start byte offset in the input.
    pub start: usize,
    /// End byte offset (exclusive) in the input.
    pub end: usize,
    /// Start char offset in the input.
    pub char_start: usize,
    /// End char offset (exclusive) in the input.
    pub char_end: usize,
    /// The span as written.
    pub text: String,
    /// What it became.
    pub output: String,
}

/// Converts romanized Bengali typed with the Avro phonetic rules into Bengali
/// script, keeping URLs, e-mail addresses and non-ASCII text (Bengali, emoji)
/// as they are.
///
/// Build it once and reuse it; it is `Send + Sync`.
///
/// ```
/// use banglakit_translit::{Config, Locale, Transliterator};
///
/// let t = Transliterator::new(Locale::BnBd, Config::default());
/// assert_eq!(t.transliterate("ami bangla likhi."), "আমি বাংলা লিখি।");
/// assert_eq!(t.transliterate("dekho https://x.com"), "দেখ https://x.com");
/// for s in t.explain("ami 10:30 e") {
///     println!("{}: {:?} -> {:?}", s.kind, s.text, s.output);
/// }
/// ```
pub struct Transliterator {
    locale: Locale,
    config: Config,
    parser: Parser,
}

impl Transliterator {
    /// A transliterator for `locale` with `config`. Avro phonetic is the same
    /// for `bn-BD` and `bn-IN`; the locale is kept for the API contract.
    pub fn new(locale: Locale, config: Config) -> Self {
        Self {
            locale,
            config,
            parser: Parser::new_phonetic(),
        }
    }

    /// The locale.
    pub const fn locale(&self) -> Locale {
        self.locale
    }

    /// The options.
    pub const fn config(&self) -> &Config {
        &self.config
    }

    /// `text` in Bengali script. Returns `Cow::Borrowed` when nothing changed
    /// (always for text without ASCII letters, digits or Avro punctuation).
    pub fn transliterate<'a>(&self, text: &'a str) -> Cow<'a, str> {
        if !needs_work(text) {
            return Cow::Borrowed(text);
        }
        let mut out = String::with_capacity(text.len() * 3);
        let mut buf = String::new();
        for p in scan(text, self.config) {
            self.render(text, p, &mut out, &mut buf);
        }
        if out == text {
            Cow::Borrowed(text)
        } else {
            Cow::Owned(out)
        }
    }

    /// Transliterates every text, in parallel for large batches. Output order
    /// and content equal calling [`transliterate`](Self::transliterate) on each item.
    pub fn transliterate_batch<S: AsRef<str> + Sync>(&self, texts: &[S]) -> Vec<String> {
        let one = |t: &S| self.transliterate(t.as_ref()).into_owned();
        if texts.len() < PARALLEL_MIN {
            texts.iter().map(one).collect()
        } else {
            texts.par_iter().map(one).collect()
        }
    }

    /// The segments of `text`: what was converted, what was kept, and why.
    pub fn explain(&self, text: &str) -> Vec<Segment> {
        let mut chars = 0;
        let mut buf = String::new();
        scan(text, self.config)
            .into_iter()
            .map(|p| {
                let part = text.get(p.start..p.end).unwrap_or_default();
                let n = part.chars().count();
                let mut output = String::new();
                self.render(text, p, &mut output, &mut buf);
                let s = Segment {
                    kind: p.kind,
                    start: p.start,
                    end: p.end,
                    char_start: chars,
                    char_end: chars + n,
                    text: part.to_owned(),
                    output,
                };
                chars += n;
                s
            })
            .collect()
    }

    /// Appends the output for piece `p` of `text` to `out` (`buf` is scratch).
    fn render(&self, text: &str, p: Piece, out: &mut String, buf: &mut String) {
        let part = text.get(p.start..p.end).unwrap_or_default();
        match p.kind {
            // okkhor panics inside multi-byte chars; the scanner only gives it
            // ASCII, and this check keeps that true even if the scanner changes.
            SegmentKind::Phonetic if part.is_ascii() => {
                self.parser.convert_into(part, buf);
                out.push_str(buf);
            }
            SegmentKind::Number if !self.config.keep_digits => {
                out.extend(part.chars().map(|c| {
                    match c.to_digit(10) {
                        Some(d) => BENGALI_DIGITS
                            .get(usize::try_from(d).unwrap_or(0))
                            .copied()
                            .unwrap_or(c),
                        None => c,
                    }
                }));
            }
            SegmentKind::Verbatim => {
                let inner = part
                    .strip_prefix('{')
                    .and_then(|s| s.strip_suffix('}'))
                    .unwrap_or(part);
                out.push_str(inner);
            }
            _ => out.push_str(part),
        }
    }
}

/// Whether `text` has a byte the conversion can change.
fn needs_work(text: &str) -> bool {
    text.bytes().any(|b| {
        b.is_ascii_alphanumeric() || matches!(b, b'.' | b':' | b'^' | b',' | b'$' | b'`' | b'{')
    })
}

impl fmt::Debug for Transliterator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Transliterator")
            .field("locale", &self.locale)
            .field("config", &self.config)
            .finish_non_exhaustive()
    }
}

/// Converts Avro phonetic `text` to Bengali script with the default [`Config`].
/// Build a [`Transliterator`] once instead when processing many texts.
///
/// ```
/// use banglakit_translit::{avro_to_bengali, Locale};
///
/// assert_eq!(avro_to_bengali("amar sOnar bangla", Locale::BnBd), "আমার সোনার বাংলা");
/// ```
pub fn avro_to_bengali(text: &str, locale: Locale) -> String {
    Transliterator::new(locale, Config::default())
        .transliterate(text)
        .into_owned()
}
