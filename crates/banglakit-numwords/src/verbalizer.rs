//! [`Verbalizer`]: replaces numbers in text with Bengali words.

use std::borrow::Cow;
use std::fmt;

use banglakit_core::Locale;
use banglakit_pii::{Confidence, PiiKind, Scanner};
use rayon::prelude::*;

use crate::cardinal::is_digit;
use crate::config::{Config, VerbalizerId};
use crate::scan::{Protected, find};

/// Batches smaller than this run on the calling thread.
const PARALLEL_MIN: usize = 64;

/// One span [`Verbalizer::explain`] replaced.
///
/// `start..end` are byte offsets into the input (`&text[r.start..r.end] == r.text`);
/// `char_start..char_end` are the same span in chars, which is what Python
/// string indexing uses.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Replacement {
    /// The verbalizer that read the span.
    pub verbalizer: VerbalizerId,
    /// Start byte offset in the input.
    pub start: usize,
    /// End byte offset (exclusive) in the input.
    pub end: usize,
    /// Start char offset in the input.
    pub char_start: usize,
    /// End char offset (exclusive) in the input.
    pub char_end: usize,
    /// The replaced text, as written.
    pub text: String,
    /// What it was replaced with.
    pub spoken: String,
}

/// Replaces numbers, dates, times, amounts, percentages and ID numbers in
/// Bengali text with Bengali words, for text-to-speech.
///
/// Build it once and reuse it; it is `Send + Sync`.
///
/// ```
/// use banglakit_numwords::{Config, Locale, Verbalizer};
///
/// let v = Verbalizer::new(Locale::BnBd, Config::default());
/// assert_eq!(v.verbalize("দাম ৳১২.৫০"), "দাম বারো টাকা পঞ্চাশ পয়সা");
/// assert_eq!(v.verbalize("১৯৭১ সালে"), "উনিশশো একাত্তর সালে");
/// for r in v.explain("সভা ১৭/১২/২০২৬ তারিখে") {
///     println!("{}: {} -> {}", r.verbalizer, r.text, r.spoken);
/// }
/// ```
pub struct Verbalizer {
    locale: Locale,
    config: Config,
    pii: Scanner,
}

impl Verbalizer {
    /// A verbalizer for `locale` with `config`.
    pub fn new(locale: Locale, config: Config) -> Self {
        let mut pii_config = banglakit_pii::Config::default();
        pii_config.min_confidence = Confidence::Low;
        pii_config.kinds = Some(if config.enabled(VerbalizerId::Ids) {
            PiiKind::ALL.to_vec()
        } else {
            vec![PiiKind::Email]
        });
        Self {
            locale,
            pii: Scanner::new(locale, pii_config),
            config,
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

    /// The verbalizers this one runs, in the order they are tried, as `(id, description)`.
    pub fn verbalizers(&self) -> Vec<(VerbalizerId, &'static str)> {
        VerbalizerId::ALL
            .into_iter()
            .filter(|id| self.config.enabled(*id))
            .map(|id| (id, id.description()))
            .collect()
    }

    /// Every span that [`verbalize`](Self::verbalize) replaces, in order.
    pub fn explain(&self, text: &str) -> Vec<Replacement> {
        if !text.chars().any(is_digit) {
            return Vec::new();
        }
        let chars: Vec<char> = text.chars().collect();
        // byte offset of each char index, plus the end.
        let mut bytes: Vec<usize> = text.char_indices().map(|(i, _)| i).collect();
        bytes.push(text.len());
        let mut protected: Vec<Protected> = self
            .pii
            .scan(text)
            .iter()
            .map(Protected::from_detection)
            .collect();
        protected.sort_by_key(|p| p.start);
        find(&chars, self.locale, &self.config, &protected)
            .into_iter()
            .filter_map(|f| {
                let (start, end) = (*bytes.get(f.start)?, *bytes.get(f.end)?);
                Some(Replacement {
                    verbalizer: f.id,
                    start,
                    end,
                    char_start: f.start,
                    char_end: f.end,
                    text: text.get(start..end)?.to_owned(),
                    spoken: f.spoken,
                })
            })
            .collect()
    }

    /// `text` with numbers read out as words. Returns `Cow::Borrowed` when
    /// nothing was replaced (always for text without digits).
    pub fn verbalize<'a>(&self, text: &'a str) -> Cow<'a, str> {
        let found = self.explain(text);
        if found.is_empty() {
            return Cow::Borrowed(text);
        }
        let mut out = String::with_capacity(text.len() * 2);
        let mut last = 0;
        for r in &found {
            out.push_str(text.get(last..r.start).unwrap_or_default());
            out.push_str(&r.spoken);
            last = r.end;
        }
        out.push_str(text.get(last..).unwrap_or_default());
        Cow::Owned(out)
    }

    /// Verbalizes every text, in parallel for large batches. Output order and
    /// content equal calling [`verbalize`](Self::verbalize) on each item.
    pub fn verbalize_batch<S: AsRef<str> + Sync>(&self, texts: &[S]) -> Vec<String> {
        let one = |t: &S| self.verbalize(t.as_ref()).into_owned();
        if texts.len() < PARALLEL_MIN {
            texts.iter().map(one).collect()
        } else {
            texts.par_iter().map(one).collect()
        }
    }
}

impl fmt::Debug for Verbalizer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Verbalizer")
            .field("locale", &self.locale)
            .field("config", &self.config)
            .finish_non_exhaustive()
    }
}

/// Verbalizes `text` with the default [`Config`]. Build a [`Verbalizer`] once
/// instead when processing many texts.
///
/// ```
/// use banglakit_numwords::{verbalize, Locale};
///
/// assert_eq!(verbalize("৫০% ছাড়", Locale::BnBd), "পঞ্চাশ শতাংশ ছাড়");
/// ```
pub fn verbalize(text: &str, locale: Locale) -> String {
    Verbalizer::new(locale, Config::default())
        .verbalize(text)
        .into_owned()
}
