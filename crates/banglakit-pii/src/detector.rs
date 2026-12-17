//! The [`Detector`] trait, its [`Candidate`] output and the per-call [`Context`].

use banglakit_core::Locale;

use crate::kind::{Confidence, PiiKind};

/// Per-call information passed to every detector.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Context {
    /// Locale of the text being scanned.
    pub locale: Locale,
}

impl Context {
    /// A context for `locale`.
    pub const fn new(locale: Locale) -> Self {
        Self { locale }
    }
}

/// One match found by a [`Detector`], as byte offsets into the text the
/// detector was given (the folded text, see [`Detector::find`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Candidate {
    /// Start byte offset (a char boundary).
    pub start: usize,
    /// End byte offset, exclusive (a char boundary).
    pub end: usize,
    /// Confidence before context keywords are applied.
    pub confidence: Confidence,
}

impl Candidate {
    /// A candidate for `start..end` with `confidence`.
    pub const fn new(start: usize, end: usize, confidence: Confidence) -> Self {
        Self {
            start,
            end,
            confidence,
        }
    }
}

/// One named, documented kind of identifier and how to find it.
///
/// Contract for implementors:
/// - `find` gets the *folded* text: the original with Bengali digits ০-৯
///   replaced by ASCII 0-9 (one char for one char). The [`Scanner`](crate::Scanner)
///   maps the returned offsets back to the original text;
/// - returned offsets are char boundaries of the folded text, `start < end`;
/// - `find` never panics, for any input.
///
/// If a candidate's confidence is [`Confidence::Low`] and one of
/// [`keywords`](Detector::keywords) is near it, the scanner raises it to
/// [`Confidence::Medium`].
///
/// # Examples
///
/// ```
/// use banglakit_pii::{Candidate, Confidence, Config, Context, Detector, Locale, PiiKind, Scanner};
///
/// /// Finds the literal "SECRET-" followed by 4 ASCII digits.
/// struct Secret;
///
/// impl Detector for Secret {
///     fn id(&self) -> PiiKind {
///         PiiKind::Custom("secret")
///     }
///     fn description(&self) -> &'static str {
///         "Finds SECRET-dddd codes."
///     }
///     fn find(&self, folded: &str, _ctx: &Context) -> Vec<Candidate> {
///         folded
///             .match_indices("SECRET-")
///             .filter(|(i, _)| {
///                 folded.get(i + 7..i + 11).is_some_and(|d| d.bytes().all(|b| b.is_ascii_digit()))
///             })
///             .map(|(i, _)| Candidate::new(i, i + 11, Confidence::Medium))
///             .collect()
///     }
/// }
///
/// let s = Scanner::with_detectors(Locale::BnBd, vec![Box::new(Secret)], Config::default());
/// let found = s.scan("কোড SECRET-১২৩৪");
/// assert_eq!(found[0].text, "SECRET-১২৩৪");
/// ```
pub trait Detector: Send + Sync {
    /// The kind of identifier this detector finds.
    fn id(&self) -> PiiKind;
    /// One sentence saying what the detector finds.
    fn description(&self) -> &'static str;
    /// Context words (lowercase, NFC: য় ড় ঢ় as base letter + nukta U+09BC) that raise a
    /// `Low` candidate to `Medium` when near it. ASCII words must appear at
    /// word boundaries.
    fn keywords(&self) -> &'static [&'static str] {
        &[]
    }
    /// Finds candidates in `folded` (Bengali digits already ASCII).
    fn find(&self, folded: &str, ctx: &Context) -> Vec<Candidate>;
}
