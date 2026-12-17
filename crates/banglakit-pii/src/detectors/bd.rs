//! Bangladesh: NID, birth registration number, mobile number, passport number.

use std::sync::LazyLock;

use super::{Pattern, candidates, digits, has_international_prefix, plausible_groups, regex};
use crate::detector::{Candidate, Context, Detector};
use crate::kind::{Confidence, PiiKind};

/// True if the first 4 digits are a plausible birth year (1900–2099).
fn starts_with_year(d: &str) -> bool {
    d.get(..4)
        .and_then(|y| y.parse::<u16>().ok())
        .is_some_and(|y| (1900..=2099).contains(&y))
}

static NID: Pattern = LazyLock::new(|| regex(r"[0-9]{17}|[0-9]{13}|[0-9]{10}"));
static SEVENTEEN: Pattern = LazyLock::new(|| regex(r"[0-9]{17}"));

/// Bangladesh national ID: 10 digits (smart card), 13 digits (old card) or
/// 17 digits (birth year + 13). No checksum, so always `Low` without a keyword.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct BdNidDetector;

impl Detector for BdNidDetector {
    fn id(&self) -> PiiKind {
        PiiKind::BdNid
    }

    fn description(&self) -> &'static str {
        "Bangladesh national ID number: 10, 13 or 17 digits (17 = birth year + 13 digits)."
    }

    fn keywords(&self) -> &'static [&'static str] {
        &[
            "nid",
            "national id",
            "id card",
            "id no",
            "voter id",
            "smart card",
            "এনআইডি",
            "জাতীয় পরিচয়",
            "পরিচয়পত্র",
            "আইডি কার্ড",
            "আইডি নম্বর",
            "আইডি নং",
            "ভোটার আইডি",
            "স্মার্ট কার্ড",
        ]
    }

    fn find(&self, folded: &str, _ctx: &Context) -> Vec<Candidate> {
        candidates(&NID, folded, |m| {
            (m.len() != 17 || starts_with_year(m)).then_some(Confidence::Low)
        })
    }
}

/// Bangladesh birth registration number (BRN): 17 digits starting with the
/// birth year. Same shape as a 17-digit NID; see `docs/pii.md` for how the
/// scanner tells them apart.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct BdBirthRegDetector;

impl Detector for BdBirthRegDetector {
    fn id(&self) -> PiiKind {
        PiiKind::BdBirthReg
    }

    fn description(&self) -> &'static str {
        "Bangladesh birth registration number: 17 digits starting with the birth year."
    }

    fn keywords(&self) -> &'static [&'static str] {
        &[
            "birth registration",
            "birth reg",
            "birth certificate",
            "brn",
            "bdris",
            "জন্ম নিবন্ধন",
            "জন্মনিবন্ধন",
            "জন্ম সনদ",
            "জন্মসনদ",
        ]
    }

    fn find(&self, folded: &str, _ctx: &Context) -> Vec<Candidate> {
        candidates(&SEVENTEEN, folded, |m| {
            starts_with_year(m).then_some(Confidence::Low)
        })
    }
}

/// Optional country code (`+880`, `00880`, `880`, `+88` before a trunk `0`,
/// optionally in parentheses), then `01[3-9]` + 8 digits, with at most one
/// space, hyphen or dot between digits.
static BD_PHONE: Pattern =
    LazyLock::new(|| regex(r"(?:\(?(?:\+|00)?880?\)?[ .-]?)?0?1[3-9](?:[ .-]?[0-9]){8}"));

/// Bangladesh mobile number (`01[3-9]` + 8 digits, or `+880 1[3-9]` + 8 digits).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct BdPhoneDetector;

impl Detector for BdPhoneDetector {
    fn id(&self) -> PiiKind {
        PiiKind::BdPhone
    }

    fn description(&self) -> &'static str {
        "Bangladesh mobile number: 01[3-9] + 8 digits, optionally with +880 / 880 / 00880."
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
            "imo",
            "bkash",
            "nagad",
            "মোবাইল",
            "ফোন",
            "যোগাযোগ",
            "হোয়াটসঅ্যাপ",
            "বিকাশ",
            "নগদ",
        ]
    }

    fn find(&self, folded: &str, _ctx: &Context) -> Vec<Candidate> {
        candidates(&BD_PHONE, folded, |m| {
            let d = digits(m);
            let d = d.strip_prefix("00").unwrap_or(&d);
            let national = match d.len() {
                11 => d,
                // "+880 1712…" and "+88 01712…" both give 880 + 1….
                13 => d.strip_prefix("88").unwrap_or_default(),
                _ => return None,
            };
            let ok = national.len() == 11
                && national.starts_with("01")
                && national
                    .as_bytes()
                    .get(2)
                    .is_some_and(|b| (b'3'..=b'9').contains(b));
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

static BD_PASSPORT: Pattern = LazyLock::new(|| regex(r"[A-Z]{2}[0-9]{7}|[A-Z][0-9]{8}"));

/// Bangladesh passport number: 2 letters + 7 digits (machine-readable
/// passport) or 1 letter + 8 digits (e-passport). Uppercase only. Format-only,
/// so `Low` without a keyword.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct BdPassportDetector;

impl Detector for BdPassportDetector {
    fn id(&self) -> PiiKind {
        PiiKind::BdPassport
    }

    fn description(&self) -> &'static str {
        "Bangladesh passport number: 2 letters + 7 digits, or 1 letter + 8 digits."
    }

    fn keywords(&self) -> &'static [&'static str] {
        &["passport", "pp no", "পাসপোর্ট"]
    }

    fn find(&self, folded: &str, _ctx: &Context) -> Vec<Candidate> {
        candidates(&BD_PASSPORT, folded, |_| Some(Confidence::Low))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::detectors::test_util::{found, texts};

    #[test]
    fn nid_lengths() {
        let d = BdNidDetector;
        assert_eq!(texts(&d, "NID 1234567890."), ["1234567890"]);
        assert_eq!(texts(&d, "1234567890123"), ["1234567890123"]);
        assert_eq!(texts(&d, "19901234567890123"), ["19901234567890123"]);
        assert!(texts(&d, "12345678901").is_empty(), "11 digits");
        assert!(texts(&d, "123456789012").is_empty(), "12 digits");
        assert!(texts(&d, "123456789012345").is_empty(), "15 digits");
        assert!(
            texts(&d, "12341234567890123").is_empty(),
            "17 digits, bad year"
        );
        assert_eq!(
            found(&d, "1234567890"),
            vec![("1234567890".to_owned(), Confidence::Low)]
        );
    }

    #[test]
    fn birth_reg_needs_year() {
        let d = BdBirthRegDetector;
        assert_eq!(texts(&d, "BRN: 20051234567890123"), ["20051234567890123"]);
        assert_eq!(texts(&d, "12051234567890123").len(), 0);
        assert_eq!(texts(&d, "1234567890123").len(), 0);
    }

    #[test]
    fn bd_phone_formats() {
        let d = BdPhoneDetector;
        for (s, want, conf) in [
            ("01712345678", "01712345678", Confidence::Low),
            ("call 01312-345678 now", "01312-345678", Confidence::Low),
            ("017 1234 5678", "017 1234 5678", Confidence::Low),
            ("+8801712345678", "+8801712345678", Confidence::Medium),
            ("+880 1712-345678", "+880 1712-345678", Confidence::Medium),
            ("+88 01912345678", "+88 01912345678", Confidence::Medium),
            ("+88-01912345678", "+88-01912345678", Confidence::Medium),
            ("00880 1512345678", "00880 1512345678", Confidence::Medium),
            ("(+880) 1612345678", "(+880) 1612345678", Confidence::Medium),
            ("8801812345678", "8801812345678", Confidence::Low),
            ("01412.345.678", "01412.345.678", Confidence::Low),
        ] {
            assert_eq!(found(&d, s), vec![(want.to_owned(), conf)], "{s}");
        }
    }

    #[test]
    fn bd_phone_rejects() {
        let d = BdPhoneDetector;
        for s in [
            "01212345678",  // 012 not a mobile prefix
            "01112345678",  // 011 closed
            "0171234567",   // 10 digits
            "017123456789", // 12 digits
            "1712345678",   // no trunk 0, no country code
            "x01712345678",
            "01712345678x",
            "3.01712345678",
            "0 1 7 1 2 3 4 5 6 7 8",
        ] {
            assert!(texts(&d, s).is_empty(), "{s}");
        }
        assert_eq!(
            texts(&d, "01712345678 01812345678"),
            ["01712345678", "01812345678"]
        );
    }

    #[test]
    fn bd_passport() {
        let d = BdPassportDetector;
        assert_eq!(texts(&d, "passport AB1234567"), ["AB1234567"]);
        assert_eq!(texts(&d, "A01234567"), ["A01234567"]);
        assert!(texts(&d, "ab1234567").is_empty(), "lowercase");
        assert!(texts(&d, "ABC1234567").is_empty(), "inside a longer token");
        assert_eq!(texts(&d, "AB12345678").len(), 0);
    }
}
