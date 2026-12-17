//! India: mobile number, Aadhaar, PAN, passport number, voter ID (EPIC).

use std::sync::LazyLock;

use super::{Pattern, candidates, digits, has_international_prefix, plausible_groups, regex};
use crate::detector::{Candidate, Context, Detector};
use crate::kind::{Confidence, PiiKind};
use crate::verhoeff;

/// Optional `+91` / `0091` / `91` (optionally in parentheses) or trunk `0`,
/// then `[6-9]` + 9 digits, with at most one space, hyphen or dot between digits.
static IN_PHONE: Pattern =
    LazyLock::new(|| regex(r"(?:\(?(?:\+|00)?91\)?[ .-]?|0)?[6-9](?:[ .-]?[0-9]){9}"));

/// Indian mobile number: `[6-9]` + 9 digits, optionally with `+91` / `0`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct InPhoneDetector;

impl Detector for InPhoneDetector {
    fn id(&self) -> PiiKind {
        PiiKind::InPhone
    }

    fn description(&self) -> &'static str {
        "Indian mobile number: [6-9] + 9 digits, optionally with +91 / 0091 / 91 / 0."
    }

    fn keywords(&self) -> &'static [&'static str] {
        &[
            "phone",
            "mobile",
            "mob",
            "cell",
            "tel",
            "contact",
            "call",
            "whatsapp",
            "upi",
            "paytm",
            "মোবাইল",
            "ফোন",
            "যোগাযোগ",
            "হোয়াটসঅ্যাপ",
        ]
    }

    fn find(&self, folded: &str, _ctx: &Context) -> Vec<Candidate> {
        candidates(&IN_PHONE, folded, |m| {
            let d = digits(m);
            let d = d.strip_prefix("00").unwrap_or(&d);
            let national = match d.len() {
                10 => d,
                11 => d.strip_prefix('0').unwrap_or_default(),
                12 => d.strip_prefix("91").unwrap_or_default(),
                _ => return None,
            };
            let ok = national.len() == 10
                && national
                    .as_bytes()
                    .first()
                    .is_some_and(|b| (b'6'..=b'9').contains(b));
            (ok && plausible_groups(m)).then(|| {
                if has_international_prefix(m) {
                    Confidence::Medium
                } else {
                    Confidence::Low
                }
            })
        })
    }
}

static AADHAAR: Pattern = LazyLock::new(|| regex(r"[2-9][0-9]{3}[ -]?[0-9]{4}[ -]?[0-9]{4}"));

/// Aadhaar number: 12 digits, first digit 2–9, last digit a Verhoeff check
/// digit; written plain or in groups of 4 (`dddd dddd dddd`, same separator
/// twice). Matches only when the checksum passes, always `Verified`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct AadhaarDetector;

impl Detector for AadhaarDetector {
    fn id(&self) -> PiiKind {
        PiiKind::Aadhaar
    }

    fn description(&self) -> &'static str {
        "Aadhaar number: 12 digits, first digit 2-9, valid Verhoeff check digit."
    }

    fn keywords(&self) -> &'static [&'static str] {
        &["aadhaar", "aadhar", "uidai", "uid", "আধার"]
    }

    fn find(&self, folded: &str, _ctx: &Context) -> Vec<Candidate> {
        candidates(&AADHAAR, folded, |m| {
            // Separators after the 4th and 8th digit must be the same (or both absent).
            let seps: Vec<char> = m.chars().filter(|c| !c.is_ascii_digit()).collect();
            let consistent = match seps.as_slice() {
                [] => true,
                [a, b] => a == b,
                _ => false,
            };
            let d = digits(m);
            (consistent && verhoeff::is_valid(d.as_bytes())).then_some(Confidence::Verified)
        })
    }
}

/// 3 letters, holder-type letter, letter, 4 digits, letter.
static PAN: Pattern = LazyLock::new(|| regex(r"[A-Z]{3}[ABCFGHJLPT][A-Z][0-9]{4}[A-Z]"));

/// Indian PAN: `AAAAA9999A` where the 4th letter is the holder type
/// (P person, C company, H HUF, F firm, A AOP, T trust, B BOI, L local
/// authority, J artificial juridical person, G government). Uppercase only.
/// The shape is specific enough to be `Medium` on its own.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct PanDetector;

impl Detector for PanDetector {
    fn id(&self) -> PiiKind {
        PiiKind::Pan
    }

    fn description(&self) -> &'static str {
        "Indian PAN: 5 letters (4th = holder type) + 4 digits + 1 letter."
    }

    fn keywords(&self) -> &'static [&'static str] {
        &["pan", "permanent account", "income tax", "প্যান"]
    }

    fn find(&self, folded: &str, _ctx: &Context) -> Vec<Candidate> {
        candidates(&PAN, folded, |_| Some(Confidence::Medium))
    }
}

static IN_PASSPORT: Pattern = LazyLock::new(|| regex(r"[A-Z][0-9]{7}"));

/// Indian passport number: 1 letter + 7 digits. Uppercase only. `Low` without a keyword.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct InPassportDetector;

impl Detector for InPassportDetector {
    fn id(&self) -> PiiKind {
        PiiKind::InPassport
    }

    fn description(&self) -> &'static str {
        "Indian passport number: 1 letter + 7 digits."
    }

    fn keywords(&self) -> &'static [&'static str] {
        &["passport", "pp no", "পাসপোর্ট"]
    }

    fn find(&self, folded: &str, _ctx: &Context) -> Vec<Candidate> {
        candidates(&IN_PASSPORT, folded, |_| Some(Confidence::Low))
    }
}

static EPIC: Pattern = LazyLock::new(|| regex(r"[A-Z]{3}[0-9]{7}"));

/// Indian voter ID (EPIC) number: 3 letters + 7 digits. Uppercase only. `Low`
/// without a keyword.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct EpicDetector;

impl Detector for EpicDetector {
    fn id(&self) -> PiiKind {
        PiiKind::Epic
    }

    fn description(&self) -> &'static str {
        "Indian voter ID (EPIC) number: 3 letters + 7 digits."
    }

    fn keywords(&self) -> &'static [&'static str] {
        &["epic", "voter", "elector", "ভোটার", "সচিত্র পরিচয়পত্র"]
    }

    fn find(&self, folded: &str, _ctx: &Context) -> Vec<Candidate> {
        candidates(&EPIC, folded, |_| Some(Confidence::Low))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::detectors::test_util::{found, texts};

    /// A constructed (not real) Aadhaar-shaped number: `body` + Verhoeff digit.
    fn aadhaar(body: &str) -> String {
        let c = verhoeff::check_digit(body.as_bytes()).unwrap();
        format!("{body}{}", char::from(c))
    }

    #[test]
    fn in_phone_formats() {
        let d = InPhoneDetector;
        for (s, want, conf) in [
            ("9876543210", "9876543210", Confidence::Low),
            ("call 98765 43210", "98765 43210", Confidence::Low),
            ("09876543210", "09876543210", Confidence::Low),
            ("+91 98765 43210", "+91 98765 43210", Confidence::Medium),
            ("+91-9876543210", "+91-9876543210", Confidence::Medium),
            ("0091 9876543210", "0091 9876543210", Confidence::Medium),
            ("(+91) 7012345678", "(+91) 7012345678", Confidence::Medium),
            ("919876543210", "919876543210", Confidence::Low),
            ("6012-345-678", "6012-345-678", Confidence::Low),
        ] {
            assert_eq!(found(&d, s), vec![(want.to_owned(), conf)], "{s}");
        }
        for s in [
            "5876543210",
            "987654321",
            "98765432101",
            "x9876543210",
            "96 2 22 22 20 2", // single-digit groups: noise, not a phone
            "+88 081 67119",   // a foreign country code we did not consume
        ] {
            assert!(texts(&d, s).is_empty(), "{s}");
        }
    }

    #[test]
    fn aadhaar_checksum_and_groups() {
        let d = AadhaarDetector;
        let n = aadhaar("23456789012");
        assert_eq!(found(&d, &n), vec![(n.clone(), Confidence::Verified)]);
        let spaced = format!("{} {} {}", &n[..4], &n[4..8], &n[8..]);
        assert_eq!(texts(&d, &format!("Aadhaar: {spaced}")), [spaced.as_str()]);
        let dashed = spaced.replace(' ', "-");
        assert_eq!(texts(&d, &dashed), [dashed.as_str()]);
        let mixed = format!("{} {}-{}", &n[..4], &n[4..8], &n[8..]);
        assert!(texts(&d, &mixed).is_empty(), "mixed separators");
        // Wrong check digit.
        let mut bad = n.clone().into_bytes();
        bad[11] = if bad[11] == b'9' { b'0' } else { bad[11] + 1 };
        assert_eq!(texts(&d, std::str::from_utf8(&bad).unwrap()).len(), 0);
        // First digit 0/1 is never an Aadhaar number, even with a valid check digit.
        let low = aadhaar("12345678901");
        assert_eq!(texts(&d, &low).len(), 0);
        // Part of a 16-digit grouped number.
        assert_eq!(texts(&d, &format!("{spaced} 1234")).len(), 0);
    }

    #[test]
    fn pan_holder_type() {
        let d = PanDetector;
        assert_eq!(
            found(&d, "PAN: ABCPD1234E."),
            vec![("ABCPD1234E".to_owned(), Confidence::Medium)]
        );
        for t in [
            "ABCCD1234E",
            "ABCHD1234E",
            "ABCFD1234E",
            "ABCTD1234E",
            "ABCGD1234E",
        ] {
            assert_eq!(texts(&d, t), [t]);
        }
        assert!(texts(&d, "ABCXD1234E").is_empty(), "X is not a holder type");
        assert_eq!(texts(&d, "abcpd1234e").len(), 0);
        assert_eq!(texts(&d, "ABCPD1234EF").len(), 0);
    }

    #[test]
    fn in_passport_and_epic() {
        assert_eq!(
            texts(&InPassportDetector, "passport J1234567"),
            ["J1234567"]
        );
        assert_eq!(texts(&InPassportDetector, "J12345678").len(), 0);
        assert_eq!(texts(&EpicDetector, "EPIC: ABC1234567"), ["ABC1234567"]);
        assert_eq!(texts(&EpicDetector, "ABCD1234567").len(), 0);
        assert_eq!(texts(&InPassportDetector, "ABC1234567").len(), 0);
    }
}
