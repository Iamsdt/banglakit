//! Built-in detectors, one per [`PiiKind`].
//!
//! Each is a unit struct implementing [`Detector`]; pass them
//! (or your own) to [`Scanner::with_detectors`](crate::Scanner::with_detectors)
//! to build a custom scanner. Formats and sources: `docs/pii.md`.

use std::sync::LazyLock;

use regex::Regex;

use crate::boundary::find_isolated;
use crate::detector::{Candidate, Detector};
use crate::kind::{Confidence, PiiKind};

mod bd;
mod email;
mod india;
mod landline;

pub use bd::{BdBirthRegDetector, BdNidDetector, BdPassportDetector, BdPhoneDetector};
pub use email::EmailDetector;
pub use india::{AadhaarDetector, EpicDetector, InPassportDetector, InPhoneDetector, PanDetector};
pub use landline::{BdLandlineDetector, InLandlineDetector};

/// Compiles a constant pattern. Every static regex is touched by a unit test.
#[expect(clippy::expect_used, reason = "constant patterns, covered by tests")]
fn regex(pattern: &str) -> Regex {
    Regex::new(pattern).expect("static regex is valid")
}

/// A lazily compiled static regex.
type Pattern = LazyLock<Regex>;

/// Runs `re` with boundary checks and turns the kept matches into candidates.
fn candidates(
    re: &Regex,
    folded: &str,
    judge: impl FnMut(&str) -> Option<Confidence>,
) -> Vec<Candidate> {
    find_isolated(re, folded, judge)
        .into_iter()
        .map(|(s, e, c)| Candidate::new(s, e, c))
        .collect()
}

/// The ASCII digits of `s`, in order.
fn digits(s: &str) -> String {
    s.chars().filter(char::is_ascii_digit).collect()
}

/// True if `s` (a phone match) starts with an explicit international prefix:
/// `+` or `00`, optionally after `(`.
fn has_international_prefix(s: &str) -> bool {
    let s = s.trim_start_matches(['(', ' ']);
    s.starts_with('+') || s.starts_with("00")
}

/// True if every digit group of a phone match (split at spaces, hyphens,
/// dots, `+` and parentheses) has at least 2 digits: `017 12 34 56 78` is a
/// phone, `9 6 2 2 2 2 2 2 0 2` is noise.
fn plausible_groups(s: &str) -> bool {
    s.split(|c: char| !c.is_ascii_digit())
        .filter(|g| !g.is_empty())
        .all(|g| g.len() >= 2)
}

/// The built-in detector for `kind`, or `None` for a custom kind.
pub(crate) fn builtin(kind: PiiKind) -> Option<Box<dyn Detector>> {
    Some(match kind {
        PiiKind::BdNid => Box::new(BdNidDetector),
        PiiKind::BdBirthReg => Box::new(BdBirthRegDetector),
        PiiKind::BdPhone => Box::new(BdPhoneDetector),
        PiiKind::InPhone => Box::new(InPhoneDetector),
        PiiKind::BdLandline => Box::new(BdLandlineDetector),
        PiiKind::InLandline => Box::new(InLandlineDetector),
        PiiKind::Aadhaar => Box::new(AadhaarDetector),
        PiiKind::Pan => Box::new(PanDetector),
        PiiKind::BdPassport => Box::new(BdPassportDetector),
        PiiKind::InPassport => Box::new(InPassportDetector),
        PiiKind::Epic => Box::new(EpicDetector),
        PiiKind::Email => Box::new(EmailDetector),
        PiiKind::Custom(_) => return None,
    })
}

#[cfg(test)]
pub(crate) mod test_util {
    use crate::detector::{Context, Detector};
    use crate::kind::Confidence;

    /// `(matched text, confidence)` for every candidate of `d` in `s`.
    pub(crate) fn found(d: &dyn Detector, s: &str) -> Vec<(String, Confidence)> {
        d.find(s, &Context::default())
            .into_iter()
            .map(|c| (s[c.start..c.end].to_owned(), c.confidence))
            .collect()
    }

    /// The matched texts only.
    pub(crate) fn texts(d: &dyn Detector, s: &str) -> Vec<String> {
        found(d, s).into_iter().map(|(t, _)| t).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_builtin_kind_has_a_detector_with_its_id() {
        for k in PiiKind::ALL {
            let d = builtin(k).unwrap();
            assert_eq!(d.id(), k);
            assert!(d.description().ends_with('.') && d.description().len() > 15);
            for kw in d.keywords() {
                assert_eq!(*kw, kw.to_lowercase(), "keywords are lowercase");
                assert!(
                    !kw.contains(['\u{09DF}', '\u{09DC}', '\u{09DD}']),
                    "keywords are NFC: {kw}"
                );
            }
        }
        assert!(builtin(PiiKind::Custom("x")).is_none());
    }

    #[test]
    fn phone_groups() {
        assert!(plausible_groups("+880 1712-345678"));
        assert!(plausible_groups("017 12 34 56 78"));
        assert!(!plausible_groups("9 6 2 22 22 20 2"));
        assert!(!plausible_groups("0 1712345678"));
    }

    #[test]
    fn international_prefix() {
        assert!(has_international_prefix("+8801712345678"));
        assert!(has_international_prefix("(+880) 1712"));
        assert!(has_international_prefix("00880 1712"));
        assert!(!has_international_prefix("8801712345678"));
        assert!(!has_international_prefix("01712345678"));
    }
}
