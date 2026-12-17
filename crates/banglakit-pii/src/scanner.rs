//! [`Scanner`]: runs detectors, applies context keywords, resolves overlaps and
//! maps spans back to the original text.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::fmt;

use banglakit_core::Locale;
use rayon::prelude::*;

use crate::context::keyword_distance;
use crate::detector::{Context, Detector};
use crate::detectors::builtin;
use crate::fold::Folded;
use crate::kind::{Confidence, PiiKind};
use crate::redact::Redaction;

/// Batches smaller than this run on the calling thread.
const PARALLEL_MIN: usize = 64;

/// Upper bound on scan-and-replace passes in [`Scanner::redact`].
pub const MAX_REDACT_PASSES: usize = 4;

/// Default number of chars searched for context keywords on each side of a match.
pub const DEFAULT_CONTEXT_WINDOW: usize = 30;

/// One identifier found in a text.
///
/// `start..end` are byte offsets into the scanned text (`&text[d.start..d.end] == d.text`);
/// `char_start..char_end` are the same span in chars (Unicode scalar values),
/// which is what Python string indexing uses.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Detection {
    /// What was found.
    pub kind: PiiKind,
    /// How sure the detection is.
    pub confidence: Confidence,
    /// Start byte offset in the original text.
    pub start: usize,
    /// End byte offset (exclusive) in the original text.
    pub end: usize,
    /// Start char offset in the original text.
    pub char_start: usize,
    /// End char offset (exclusive) in the original text.
    pub char_end: usize,
    /// The matched text, exactly as written (Bengali digits kept).
    pub text: String,
}

/// Options of a [`Scanner`].
///
/// ```
/// use banglakit_pii::{Confidence, Config, PiiKind};
///
/// let mut config = Config::default();
/// config.kinds = Some(vec![PiiKind::Aadhaar, PiiKind::Email]);
/// config.min_confidence = Confidence::Medium;
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Config {
    /// Kinds to detect; `None` = the locale's defaults (see [`default_kinds`]).
    pub kinds: Option<Vec<PiiKind>>,
    /// Detections below this confidence are dropped (after overlap resolution).
    pub min_confidence: Confidence,
    /// Chars searched for context keywords on each side of a match.
    pub context_window: usize,
}

impl Default for Config {
    /// Locale default kinds, `min_confidence = Low`, a 30-char keyword window.
    fn default() -> Self {
        Self {
            kinds: None,
            min_confidence: Confidence::Low,
            context_window: DEFAULT_CONTEXT_WINDOW,
        }
    }
}

/// The kinds a locale detects by default: `bn-BD` → Bangladeshi identifiers
/// and e-mail; `bn-IN` → Indian identifiers and e-mail.
pub fn default_kinds(locale: Locale) -> &'static [PiiKind] {
    const BD: &[PiiKind] = &[
        PiiKind::BdNid,
        PiiKind::BdBirthReg,
        PiiKind::BdPhone,
        PiiKind::BdLandline,
        PiiKind::BdPassport,
        PiiKind::Email,
    ];
    const IN: &[PiiKind] = &[
        PiiKind::InPhone,
        PiiKind::InLandline,
        PiiKind::Aadhaar,
        PiiKind::Pan,
        PiiKind::InPassport,
        PiiKind::Epic,
        PiiKind::Email,
    ];
    match locale {
        Locale::BnIn => IN,
        _ => BD,
    }
}

/// Finds personal identifiers in text.
///
/// Build it once and reuse it; it is `Send + Sync`.
///
/// ```
/// use banglakit_pii::{Config, Confidence, Locale, PiiKind, Redaction, Scanner};
///
/// let s = Scanner::new(Locale::BnBd, Config::default());
/// let found = s.scan("আমার মোবাইল ০১৭১২৩৪৫৬৭৮।");
/// assert_eq!(found[0].kind, PiiKind::BdPhone);
/// assert_eq!(found[0].confidence, Confidence::Medium); // keyword "মোবাইল"
/// assert_eq!(found[0].text, "০১৭১২৩৪৫৬৭৮");
/// assert_eq!(s.redact("মোবাইল ০১৭১২৩৪৫৬৭৮", &Redaction::Label), "মোবাইল <BD_PHONE>");
/// ```
pub struct Scanner {
    ctx: Context,
    detectors: Vec<Box<dyn Detector>>,
    min_confidence: Confidence,
    context_window: usize,
}

impl Scanner {
    /// A scanner with the built-in detectors for `config.kinds` (or the
    /// locale's [`default_kinds`]). Custom kinds in `config.kinds` are ignored.
    pub fn new(locale: Locale, config: Config) -> Self {
        let Config {
            kinds,
            min_confidence,
            context_window,
        } = config;
        let mut kinds = kinds.unwrap_or_else(|| default_kinds(locale).to_vec());
        kinds.sort_unstable();
        kinds.dedup();
        let detectors = kinds.into_iter().filter_map(builtin).collect();
        Self::with_detectors(
            locale,
            detectors,
            Config {
                kinds: None,
                min_confidence,
                context_window,
            },
        )
    }

    /// A scanner that runs exactly `detectors` (built-in ones from
    /// [`detectors`](crate::detectors) or your own). `config.kinds` is ignored.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "takes Config by value like Scanner::new"
    )]
    pub fn with_detectors(
        locale: Locale,
        detectors: Vec<Box<dyn Detector>>,
        config: Config,
    ) -> Self {
        let Config {
            min_confidence,
            context_window,
            ..
        } = config;
        Self {
            ctx: Context::new(locale),
            detectors,
            min_confidence,
            context_window,
        }
    }

    /// The locale passed to every detector.
    pub const fn locale(&self) -> Locale {
        self.ctx.locale
    }

    /// Detections below this confidence are dropped.
    pub const fn min_confidence(&self) -> Confidence {
        self.min_confidence
    }

    /// The detectors this scanner runs, as `(kind, description)`.
    pub fn detectors(&self) -> Vec<(PiiKind, &'static str)> {
        self.detectors
            .iter()
            .map(|d| (d.id(), d.description()))
            .collect()
    }

    /// Finds identifiers in `text`, sorted by start offset, never overlapping.
    ///
    /// Bengali digits ০-৯ count as digits; spans refer to `text` as given.
    pub fn scan(&self, text: &str) -> Vec<Detection> {
        let folded = Folded::new(text);
        let f = folded.as_str();

        let mut found: Vec<Found> = Vec::new();
        for d in &self.detectors {
            for c in d.find(f, &self.ctx) {
                let valid = c.start < c.end && f.get(c.start..c.end).is_some();
                if !valid {
                    continue;
                }
                let distance =
                    keyword_distance(f, c.start, c.end, self.context_window, d.keywords());
                let confidence = if distance.is_some() {
                    c.confidence.max(Confidence::Medium)
                } else {
                    c.confidence
                };
                found.push(Found {
                    start: c.start,
                    end: c.end,
                    confidence,
                    kind: d.id(),
                    keyword_distance: distance.unwrap_or(usize::MAX),
                });
            }
        }

        let kept = resolve_overlaps(found);
        let mut out = Vec::with_capacity(kept.len());
        // Char offsets: count chars incrementally (kept is sorted by start).
        let (mut byte_pos, mut char_pos) = (0usize, 0usize);
        let mut chars_to = |target: usize| -> usize {
            char_pos += f.get(byte_pos..target).map_or(0, |s| s.chars().count());
            byte_pos = target;
            char_pos
        };
        for Found {
            start: s,
            end: e,
            confidence,
            kind,
            ..
        } in kept
        {
            if confidence < self.min_confidence {
                continue;
            }
            let char_start = chars_to(s);
            let char_end = chars_to(e);
            let (start, end) = (folded.original_offset(s), folded.original_offset(e));
            let Some(matched) = text.get(start..end) else {
                continue;
            };
            out.push(Detection {
                kind,
                confidence,
                start,
                end,
                char_start,
                char_end,
                text: matched.to_owned(),
            });
        }
        out
    }

    /// Scans every text, in parallel for large batches. Output order and
    /// content equal calling [`scan`](Self::scan) on each item.
    pub fn scan_batch<S: AsRef<str> + Sync>(&self, texts: &[S]) -> Vec<Vec<Detection>> {
        let one = |t: &S| self.scan(t.as_ref());
        if texts.len() < PARALLEL_MIN {
            texts.iter().map(one).collect()
        } else {
            texts.par_iter().map(one).collect()
        }
    }

    /// Replaces every detection [`scan`](Self::scan) returns. Returns
    /// `Cow::Borrowed` when nothing was found.
    ///
    /// Replacing one detection changes the neighbourhood of the next one (a
    /// match glued to another is rejected until its neighbour is gone), so the
    /// result is scanned again and redacted again until nothing is found or
    /// the text stops changing, at most [`MAX_REDACT_PASSES`] times.
    pub fn redact<'a>(&self, text: &'a str, redaction: &Redaction) -> Cow<'a, str> {
        let mut out = Cow::Borrowed(text);
        for _ in 0..MAX_REDACT_PASSES {
            let found = self.scan(&out);
            if found.is_empty() {
                break;
            }
            let next = replace_all(&out, &found, *redaction);
            if next == *out {
                break;
            }
            out = Cow::Owned(next);
        }
        out
    }

    /// Redacts every text, in parallel for large batches.
    pub fn redact_batch<S: AsRef<str> + Sync>(
        &self,
        texts: &[S],
        redaction: &Redaction,
    ) -> Vec<String> {
        let one = |t: &S| self.redact(t.as_ref(), redaction).into_owned();
        if texts.len() < PARALLEL_MIN {
            texts.iter().map(one).collect()
        } else {
            texts.par_iter().map(one).collect()
        }
    }
}

/// `text` with every detection replaced.
fn replace_all(text: &str, found: &[Detection], redaction: Redaction) -> String {
    let mut out = String::with_capacity(text.len());
    let mut last = 0;
    for d in found {
        out.push_str(text.get(last..d.start).unwrap_or_default());
        redaction.replacement(d.kind, &d.text, &mut out);
        last = d.end;
    }
    out.push_str(text.get(last..).unwrap_or_default());
    out
}

/// A candidate after keyword lookup, in folded-text offsets.
#[derive(Debug, Clone, Copy)]
struct Found {
    start: usize,
    end: usize,
    confidence: Confidence,
    kind: PiiKind,
    /// Chars to the nearest context keyword; `usize::MAX` if none.
    keyword_distance: usize,
}

/// Keeps the best candidate of every group of overlapping ones: highest
/// confidence, then nearest context keyword, then most specific kind
/// ([`PiiKind::priority`]), then longest, then leftmost. Returns the kept ones
/// sorted by start.
fn resolve_overlaps(mut found: Vec<Found>) -> Vec<Found> {
    found.sort_by(|a, b| {
        b.confidence
            .cmp(&a.confidence)
            .then(a.keyword_distance.cmp(&b.keyword_distance))
            .then(b.kind.priority().cmp(&a.kind.priority()))
            .then((b.end - b.start).cmp(&(a.end - a.start)))
            .then(a.start.cmp(&b.start))
            .then(a.kind.cmp(&b.kind))
    });
    // Kept spans by start; they never overlap each other.
    let mut kept: BTreeMap<usize, Found> = BTreeMap::new();
    for f in found {
        let overlaps = kept
            .range(..f.end)
            .next_back()
            .is_some_and(|(_, k)| k.end > f.start);
        if !overlaps {
            kept.insert(f.start, f);
        }
    }
    kept.into_values().collect()
}

impl fmt::Debug for Scanner {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let ids: Vec<PiiKind> = self.detectors.iter().map(|d| d.id()).collect();
        f.debug_struct("Scanner")
            .field("locale", &self.ctx.locale)
            .field("detectors", &ids)
            .field("min_confidence", &self.min_confidence)
            .field("context_window", &self.context_window)
            .finish()
    }
}

/// Finds identifiers in `text` with the locale's default kinds (all confidences).
/// Build a [`Scanner`] once instead when scanning many texts.
///
/// ```
/// use banglakit_pii::{scan, Locale, PiiKind};
///
/// let found = scan("PAN: ABCPD1234E", Locale::BnIn);
/// assert_eq!(found[0].kind, PiiKind::Pan);
/// ```
pub fn scan(text: &str, locale: Locale) -> Vec<Detection> {
    Scanner::new(locale, Config::default()).scan(text)
}

/// Replaces identifiers of `Medium` or higher confidence with `<KIND>` labels,
/// using the locale's default kinds.
///
/// ```
/// use banglakit_pii::{redact, Locale};
///
/// assert_eq!(redact("+880 1712-345678", Locale::BnBd), "<BD_PHONE>");
/// ```
pub fn redact(text: &str, locale: Locale) -> String {
    let config = Config {
        min_confidence: Confidence::Medium,
        ..Config::default()
    };
    Scanner::new(locale, config)
        .redact(text, &Redaction::Label)
        .into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scanner(locale: Locale) -> Scanner {
        Scanner::new(locale, Config::default())
    }

    fn kinds(found: &[Detection]) -> Vec<PiiKind> {
        found.iter().map(|d| d.kind).collect()
    }

    fn with_kinds(locale: Locale, k: &[PiiKind]) -> Scanner {
        let config = Config {
            kinds: Some(k.to_vec()),
            ..Config::default()
        };
        Scanner::new(locale, config)
    }

    #[test]
    fn locale_defaults() {
        let bd: Vec<PiiKind> = scanner(Locale::BnBd)
            .detectors()
            .into_iter()
            .map(|d| d.0)
            .collect();
        assert_eq!(
            bd,
            [
                PiiKind::BdNid,
                PiiKind::BdBirthReg,
                PiiKind::BdPhone,
                PiiKind::BdLandline,
                PiiKind::BdPassport,
                PiiKind::Email
            ]
        );
        let ind: Vec<PiiKind> = scanner(Locale::BnIn)
            .detectors()
            .into_iter()
            .map(|d| d.0)
            .collect();
        assert_eq!(
            ind,
            [
                PiiKind::InPhone,
                PiiKind::InLandline,
                PiiKind::Aadhaar,
                PiiKind::Pan,
                PiiKind::InPassport,
                PiiKind::Epic,
                PiiKind::Email
            ]
        );
        // A bn-IN identifier is not looked for in bn-BD by default.
        assert_eq!(scanner(Locale::BnBd).scan("PAN ABCPD1234E").len(), 0);
        assert_eq!(
            kinds(&scanner(Locale::BnIn).scan("PAN ABCPD1234E")),
            [PiiKind::Pan]
        );
    }

    #[test]
    fn explicit_kinds_override_locale() {
        let s = with_kinds(
            Locale::BnBd,
            &[PiiKind::Pan, PiiKind::Pan, PiiKind::Custom("x")],
        );
        assert_eq!(s.detectors().len(), 1);
        assert_eq!(kinds(&s.scan("ABCPD1234E 01712345678")), [PiiKind::Pan]);
    }

    #[test]
    fn bengali_digit_offsets() {
        let text = "নাম: রহিম, মোবাইল: ০১৭১২-৩৪৫৬৭৮, ইমেইল a@b.co";
        let found = scanner(Locale::BnBd).scan(text);
        assert_eq!(kinds(&found), [PiiKind::BdPhone, PiiKind::Email]);
        for d in &found {
            assert_eq!(&text[d.start..d.end], d.text);
            let by_chars: String = text
                .chars()
                .skip(d.char_start)
                .take(d.char_end - d.char_start)
                .collect();
            assert_eq!(by_chars, d.text);
        }
        assert_eq!(found[0].text, "০১৭১২-৩৪৫৬৭৮");
        assert_eq!(found[0].confidence, Confidence::Medium);
        assert_eq!(
            found[0].char_start,
            text.chars().position(|c| c == '০').unwrap()
        );
    }

    #[test]
    fn keyword_raises_low_to_medium() {
        let s = scanner(Locale::BnBd);
        assert_eq!(s.scan("1234567890")[0].confidence, Confidence::Low);
        assert_eq!(s.scan("NID: 1234567890")[0].confidence, Confidence::Medium);
        assert_eq!(
            s.scan("এনআইডি নং ১২৩৪৫৬৭৮৯০")[0].confidence,
            Confidence::Medium
        );
        // A phone keyword does not make a 10-digit run an NID with Medium.
        assert_eq!(s.scan("phone 1234567890")[0].confidence, Confidence::Low);
    }

    #[test]
    fn seventeen_digit_resolution() {
        let s = scanner(Locale::BnBd);
        let n = "19901234567890123";
        let bare = s.scan(n);
        assert_eq!(
            (bare.len(), bare[0].kind, bare[0].confidence),
            (1, PiiKind::BdNid, Confidence::Low)
        );
        let nid = s.scan(&format!("জাতীয় পরিচয়পত্র নম্বর {n}"));
        assert_eq!(
            (nid[0].kind, nid[0].confidence),
            (PiiKind::BdNid, Confidence::Medium)
        );
        let brn = s.scan(&format!("জন্ম নিবন্ধন নম্বর {n}"));
        assert_eq!(
            (brn.len(), brn[0].kind, brn[0].confidence),
            (1, PiiKind::BdBirthReg, Confidence::Medium)
        );
        let only_brn = with_kinds(Locale::BnBd, &[PiiKind::BdBirthReg]).scan(n);
        assert_eq!(kinds(&only_brn), [PiiKind::BdBirthReg]);
    }

    #[test]
    fn nearest_keyword_decides_between_equal_confidence() {
        let s = scanner(Locale::BnBd);
        let n = "19901234567890123";
        let found = s.scan(&format!("NID 1234567890, জন্ম নিবন্ধন {n}"));
        assert_eq!(kinds(&found), [PiiKind::BdNid, PiiKind::BdBirthReg]);
        let found = s.scan(&format!("birth reg {n}, NID 1234567890"));
        assert_eq!(kinds(&found), [PiiKind::BdBirthReg, PiiKind::BdNid]);
    }

    #[test]
    fn overlaps() {
        // 13 digits "880…" is both a 13-digit NID shape and a BD phone with country code.
        let s = scanner(Locale::BnBd);
        assert_eq!(kinds(&s.scan("+8801712345678")), [PiiKind::BdPhone]);
        // Bare 8801712345678: both Low; the phone is more specific.
        assert_eq!(kinds(&s.scan("8801712345678")), [PiiKind::BdPhone]);
        // A 10-digit IN phone vs a 10-digit BD NID, both enabled: phone wins the tie.
        let both = with_kinds(Locale::BnBd, &[PiiKind::BdNid, PiiKind::InPhone]);
        assert_eq!(kinds(&both.scan("9876543210")), [PiiKind::InPhone]);
        // But an NID keyword lifts the NID above the bare phone.
        assert_eq!(kinds(&both.scan("NID 9876543210")), [PiiKind::BdNid]);
    }

    #[test]
    fn landlines() {
        let bd = scanner(Locale::BnBd);
        let found = bd.scan("ফোন: ০২-৯৫৬৭৮৯০");
        assert_eq!(kinds(&found), [PiiKind::BdLandline]);
        assert_eq!(found[0].text, "০২-৯৫৬৭৮৯০");
        assert_eq!(found[0].confidence, Confidence::Medium);
        assert_eq!(bd.scan("০২-৯৫৬৭৮৯০")[0].confidence, Confidence::Low);
        assert_eq!(
            bd.redact("ফ্যাক্স ০২-৯৫৬৭৮৯০", &Redaction::Label),
            "ফ্যাক্স <BD_LANDLINE>"
        );
        // Dates, ranges and mobiles are not landlines.
        for t in [
            "১২-০৩-২০২৪",
            "০৫-১২-২০২৪",
            "১৫-২০",
            "০৫-১০",
            "২০২৪",
            "৳ ০২,৫০০",
        ] {
            assert!(bd.scan(t).is_empty(), "{t}");
        }
        assert_eq!(kinds(&bd.scan("ফোন ০১৭১২-৩৪৫৬৭৮")), [PiiKind::BdPhone]);
        let ind = scanner(Locale::BnIn);
        let found = ind.scan("ফোন: ০৩৩-২৪১২ ৩৪৫৬");
        assert_eq!(kinds(&found), [PiiKind::InLandline]);
        assert_eq!(found[0].confidence, Confidence::Medium);
        // `080 2345 6789` is also a mobile shape with trunk 0: the mobile wins
        // the tie, a landline-only keyword lifts the landline.
        assert_eq!(kinds(&ind.scan("080 2345 6789")), [PiiKind::InPhone]);
        assert_eq!(kinds(&ind.scan("ফোন 080 2345 6789")), [PiiKind::InPhone]);
        assert_eq!(kinds(&ind.scan("fax 080 2345 6789")), [PiiKind::InLandline]);
        // All kinds on: a BD mobile is never also a landline.
        let all = with_kinds(Locale::BnBd, &PiiKind::ALL);
        assert_eq!(kinds(&all.scan("01712345678")), [PiiKind::BdPhone]);
    }

    #[test]
    fn min_confidence_filters_after_resolution() {
        let low = scanner(Locale::BnBd);
        let med = Scanner::new(
            Locale::BnBd,
            Config {
                min_confidence: Confidence::Medium,
                ..Config::default()
            },
        );
        let text = "01712345678, NID 1234567890, a@b.co, 1990123456789012 3";
        let want: Vec<Detection> = low
            .scan(text)
            .into_iter()
            .filter(|d| d.confidence >= Confidence::Medium)
            .collect();
        assert_eq!(med.scan(text), want);
        assert_eq!(kinds(&want), [PiiKind::BdNid, PiiKind::Email]);
    }

    #[test]
    fn output_is_sorted_and_disjoint() {
        let text = "a@b.co 01712345678 1234567890 AB1234567 x@y.org";
        let found = scanner(Locale::BnBd).scan(text);
        assert_eq!(found.len(), 5);
        assert!(found.windows(2).all(|w| w[0].end <= w[1].start));
    }

    #[test]
    fn redact_styles() {
        let s = scanner(Locale::BnBd);
        let text = "ফোন ০১৭১২৩৪৫৬৭৮ ও a@b.co";
        assert_eq!(
            s.redact(text, &Redaction::Label),
            "ফোন <BD_PHONE> ও <EMAIL>"
        );
        assert_eq!(s.redact(text, &Redaction::Remove), "ফোন  ও ");
        assert_eq!(
            s.redact(
                text,
                &Redaction::Mask {
                    ch: '*',
                    keep_last: 2
                }
            ),
            "ফোন *********৭৮ ও *@*.co"
        );
        assert!(matches!(
            s.redact("কিছু নেই", &Redaction::Label),
            Cow::Borrowed(_)
        ));
        // Found by proptest: the e-mail glued to the Aadhaar-shaped number only
        // stands alone once the number is replaced; a second pass catches it.
        let all = with_kinds(Locale::BnIn, &PiiKind::ALL);
        let glued = "801788374229.@a.aaNID ";
        assert_eq!(kinds(&all.scan(glued)), [PiiKind::Aadhaar]);
        assert_eq!(all.redact(glued, &Redaction::Label), "<AADHAAR><EMAIL> ");
        // Mask keeping everything converges instead of looping.
        let keep = Redaction::Mask {
            ch: '*',
            keep_last: 99,
        };
        assert_eq!(s.redact("a@b.co", &keep), "a@b.co");
        assert_eq!(
            s.redact_batch(&[text, "x"], &Redaction::Label),
            [
                s.redact(text, &Redaction::Label).into_owned(),
                "x".to_owned()
            ]
        );
    }

    #[test]
    fn free_functions() {
        assert_eq!(kinds(&scan("aadhaar", Locale::BnIn)), []);
        assert_eq!(
            redact("01712345678 or +8801712345678", Locale::BnBd),
            "01712345678 or <BD_PHONE>"
        );
    }

    #[test]
    fn scan_batch_matches_scan() {
        let s = scanner(Locale::BnBd);
        let inputs: Vec<String> = (0..500)
            .map(|i| format!("মোবাইল ০১৭১২৩৪{i:04} নং {i}"))
            .collect();
        let batch = s.scan_batch(&inputs);
        let single: Vec<Vec<Detection>> = inputs.iter().map(|t| s.scan(t)).collect();
        assert_eq!(batch, single);
        assert_eq!(s.scan_batch::<&str>(&[]).len(), 0);
    }

    #[test]
    fn misbehaving_custom_detector_is_ignored() {
        use crate::detector::Candidate;
        struct Bad;
        impl Detector for Bad {
            fn id(&self) -> PiiKind {
                PiiKind::Custom("bad")
            }
            fn description(&self) -> &'static str {
                "Returns invalid spans."
            }
            fn find(&self, _f: &str, _c: &Context) -> Vec<Candidate> {
                vec![
                    Candidate::new(1, 2, Confidence::Low),
                    Candidate::new(5, 3, Confidence::Low),
                    Candidate::new(0, 999, Confidence::Low),
                ]
            }
        }
        let s = Scanner::with_detectors(Locale::BnBd, vec![Box::new(Bad)], Config::default());
        assert_eq!(s.scan("বাংলা").len(), 0);
    }

    #[test]
    fn types_are_send_sync() {
        const fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<Scanner>();
        assert_send_sync::<Detection>();
        assert_send_sync::<Config>();
        assert_send_sync::<Redaction>();
    }

    #[test]
    fn debug_lists_detectors() {
        let d = format!("{:?}", scanner(Locale::BnIn));
        assert!(d.contains("Aadhaar") && d.contains("BnIn"), "{d}");
    }
}
