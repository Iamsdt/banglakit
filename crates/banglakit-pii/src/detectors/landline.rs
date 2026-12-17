//! Landline (fixed-line) numbers: Bangladesh and India.
//!
//! Both countries write a landline as trunk `0` + area code + subscriber
//! number, or `+880` / `+91` + area code + subscriber number. The area code
//! has no fixed length and there is no checksum, so the shape alone is weak;
//! the rules below keep only shapes that dates, ranges and amounts do not take.

use std::sync::LazyLock;

use regex::Regex;

use super::{Pattern, has_international_prefix, regex};
use crate::boundary::is_isolated;
use crate::detector::{Candidate, Context, Detector};
use crate::kind::{Confidence, PiiKind};

/// Optional `+880` / `+88` / `00880` (optionally in parentheses) with an
/// optional trunk `0`, or a trunk `0` alone; then a digit 2–9 and digit
/// groups joined by one space or hyphen, or a closing parenthesis.
static BD_LANDLINE: Pattern = LazyLock::new(|| {
    regex(r"(?:\(?(?:\+|00)880?\)?[ -]?\(?0?|\(?0)[2-9][0-9]*(?:\)?[ -]?[0-9]+)*")
});

/// Same as [`BD_LANDLINE`] with `+91` / `0091` and a first digit 1–8.
static IN_LANDLINE: Pattern =
    LazyLock::new(|| regex(r"(?:\(?(?:\+|00)91\)?[ -]?\(?0?|\(?0)[1-8][0-9]*(?:\)?[ -]?[0-9]+)*"));

/// The numbering rules of one country, checked on a candidate's digit groups.
struct Plan {
    /// Country code digits (`"88"` for Bangladesh, whose `+880` is `88` + trunk `0`).
    country: &'static str,
    /// Allowed length of the national number (after the trunk `0`).
    national_len: (usize, usize),
    /// Allowed first digit of the national number.
    first: (u8, u8),
    /// Allowed length of the area code (without trunk `0`) when it is written
    /// as its own group.
    code_len: (usize, usize),
    /// Allowed first digit of the subscriber number when the area code is
    /// written as its own group; `None` = not checked.
    subscriber_first: Option<(u8, u8)>,
    /// National numbers starting with one of these 2-digit prefixes are
    /// rejected (shapes another country's mobile numbers take).
    reject_prefixes: &'static [&'static str],
}

const BD_PLAN: Plan = Plan {
    country: "88",
    national_len: (8, 10),
    first: (b'2', b'9'),
    code_len: (1, 4),
    subscriber_first: None,
    reject_prefixes: &[],
};

const IN_PLAN: Plan = Plan {
    country: "91",
    national_len: (10, 10),
    first: (b'1', b'8'),
    code_len: (2, 4),
    subscriber_first: Some((b'2', b'7')),
    // STD codes 13x-19x (Punjab, Haryana, Himachal, J&K, Uttarakhand, parts
    // of Rajasthan) give `01[3-9]` + 8 digits: a Bangladeshi mobile number,
    // far more common in Bengali text. Delhi (11) and 12x are kept.
    reject_prefixes: &["13", "14", "15", "16", "17", "18", "19"],
};

fn in_range(b: Option<&u8>, (lo, hi): (u8, u8)) -> bool {
    b.is_some_and(|b| (lo..=hi).contains(b))
}

impl Plan {
    /// The confidence of a landline written as `s`, or `None` if `s` is not one.
    fn judge(&self, s: &str) -> Option<Confidence> {
        // At most one pair of parentheses, opened before it is closed.
        let (open, close) = (s.find('('), s.find(')'));
        let parens_ok = match (open, close) {
            (None, None) => true,
            (Some(o), Some(c)) => {
                o < c && s.matches('(').count() == 1 && s.matches(')').count() == 1
            }
            _ => false,
        };
        if !parens_ok {
            return None;
        }
        let intl = has_international_prefix(s);
        let mut groups: Vec<&str> = s
            .split(|c: char| !c.is_ascii_digit())
            .filter(|g| !g.is_empty())
            .collect();
        let first = groups.first_mut()?;
        if intl {
            let g = first.strip_prefix("00").unwrap_or(first);
            *first = g.strip_prefix(self.country)?;
            if first.is_empty() {
                groups.remove(0);
            }
        }
        // Trunk 0: required without a country code, optional with one.
        let first = groups.first_mut()?;
        match first.strip_prefix('0') {
            Some(rest) => *first = rest,
            None if intl => {}
            None => return None,
        }
        if first.is_empty() {
            groups.remove(0);
        }
        let national: String = groups.concat();
        let n = national.as_bytes();
        let len_ok = (self.national_len.0..=self.national_len.1).contains(&n.len());
        if !len_ok
            || !in_range(n.first(), self.first)
            || self.reject_prefixes.iter().any(|p| national.starts_with(p))
        {
            return None;
        }
        // Area code + at most two subscriber groups of 3 or more digits.
        let (code, rest) = groups.split_first()?;
        if rest.len() > 2 || rest.iter().any(|g| g.len() < 3) {
            return None;
        }
        if !rest.is_empty() {
            if !(self.code_len.0..=self.code_len.1).contains(&code.len()) {
                return None;
            }
            if let Some(range) = self.subscriber_first {
                if !in_range(rest.first().and_then(|g| g.as_bytes().first()), range) {
                    return None;
                }
            }
        }
        Some(if intl {
            Confidence::Medium
        } else {
            Confidence::Low
        })
    }
}

/// Byte offsets in `m` where a digit group ends, longest first.
fn group_ends(m: &str) -> Vec<usize> {
    let mut ends: Vec<usize> = m
        .char_indices()
        .zip(m.chars().skip(1).map(Some).chain([None]))
        .filter(|((_, c), next)| c.is_ascii_digit() && !next.is_some_and(|n| n.is_ascii_digit()))
        .map(|((i, c), _)| i + c.len_utf8())
        .collect();
    ends.reverse();
    ends
}

/// Finds landlines: for each regex match, the longest prefix that ends at a
/// digit group, stands alone and passes `plan`. A match with no such prefix
/// is retried one char later.
fn find_landlines(re: &Regex, folded: &str, plan: &Plan) -> Vec<Candidate> {
    let mut out = Vec::new();
    let mut pos = 0;
    while let Some(m) = re.find_at(folded, pos) {
        let hit = group_ends(m.as_str()).into_iter().find_map(|len| {
            let end = m.start() + len;
            if !is_isolated(folded, m.start(), end) {
                return None;
            }
            plan.judge(folded.get(m.start()..end)?)
                .map(|c| Candidate::new(m.start(), end, c))
        });
        if let Some(c) = hit {
            pos = c.end;
            out.push(c);
        } else {
            pos = m.start()
                + folded
                    .get(m.start()..)
                    .and_then(|s| s.chars().next())
                    .map_or(1, char::len_utf8);
        }
        if pos > folded.len() {
            break;
        }
    }
    out
}

/// Bangladesh landline: `0` + area code (2–5 digits with the `0`) +
/// subscriber number, 8–10 digits after the `0`, first digit 2–9; or the same
/// after `+880` / `+88 0` / `00880`. Includes BTCL's 10-digit `02…` numbers
/// and IP-telephony `096…` numbers.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct BdLandlineDetector;

impl Detector for BdLandlineDetector {
    fn id(&self) -> PiiKind {
        PiiKind::BdLandline
    }

    fn description(&self) -> &'static str {
        "Bangladesh landline: 0 + area code + subscriber, 8-10 digits after the 0 (first 2-9), or +880."
    }

    fn keywords(&self) -> &'static [&'static str] {
        LANDLINE_KEYWORDS
    }

    fn find(&self, folded: &str, _ctx: &Context) -> Vec<Candidate> {
        find_landlines(&BD_LANDLINE, folded, &BD_PLAN)
    }
}

/// Indian landline: `0` + STD code (2–4 digits) + subscriber number, 10
/// digits after the `0` (first 1–8); or the same after `+91` / `0091`.
/// STD codes 13x–19x are not detected: `01[3-9]` + 8 digits is a
/// Bangladeshi mobile number.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct InLandlineDetector;

impl Detector for InLandlineDetector {
    fn id(&self) -> PiiKind {
        PiiKind::InLandline
    }

    fn description(&self) -> &'static str {
        "Indian landline: 0 + STD code (2-4 digits) + subscriber, 10 digits after the 0, or +91."
    }

    fn keywords(&self) -> &'static [&'static str] {
        LANDLINE_KEYWORDS
    }

    fn find(&self, folded: &str, _ctx: &Context) -> Vec<Candidate> {
        find_landlines(&IN_LANDLINE, folded, &IN_PLAN)
    }
}

/// Context words for both landline detectors.
const LANDLINE_KEYWORDS: &[&str] = &[
    "phone",
    "tel",
    "telephone",
    "landline",
    "fax",
    "pabx",
    "contact",
    "call",
    "ফোন",
    "টেলিফোন",
    "ফ্যাক্স",
    "ল্যান্ডলাইন",
    "যোগাযোগ",
    "দূরালাপনী",
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::detectors::test_util::{found, texts};

    #[test]
    fn bd_landline_formats() {
        let d = BdLandlineDetector;
        for (s, want, conf) in [
            ("02-9567890", "02-9567890", Confidence::Low),
            ("ফোন: 02-9567890।", "02-9567890", Confidence::Low),
            ("029567890", "029567890", Confidence::Low),
            ("02-55012345", "02-55012345", Confidence::Low),
            ("02-223381234", "02-223381234", Confidence::Low),
            ("(02) 9567890", "(02) 9567890", Confidence::Low),
            ("02 9567 890", "02 9567 890", Confidence::Low),
            ("031-2345678", "031-2345678", Confidence::Low),
            ("031-712345", "031-712345", Confidence::Low),
            ("0721-772345", "0721-772345", Confidence::Low),
            ("09612-345678", "09612-345678", Confidence::Low),
            ("09612345678", "09612345678", Confidence::Low),
            ("+880 2 9567890", "+880 2 9567890", Confidence::Medium),
            ("+880-2-9567890", "+880-2-9567890", Confidence::Medium),
            ("+88 02-9567890", "+88 02-9567890", Confidence::Medium),
            ("+8802223381234", "+8802223381234", Confidence::Medium),
            ("00880 31 2345678", "00880 31 2345678", Confidence::Medium),
            ("(+880) 2-9567890", "(+880) 2-9567890", Confidence::Medium),
        ] {
            assert_eq!(found(&d, s), vec![(want.to_owned(), conf)], "{s}");
        }
    }

    #[test]
    fn bd_landline_rejects() {
        let d = BdLandlineDetector;
        for s in [
            "01712345678",       // mobile: no area code starts with 1
            "017-1234-5678",     // mobile, grouped
            "02-956789",         // 7 digits after 0
            "02-95678901234",    // 13 digits after 0
            "12-03-2024",        // date
            "05-12-2024",        // date with leading 0
            "05-12-2024 10",     // date and a number
            "05.12.2024",        // dotted date
            "15-20",             // range
            "05-10",             // range
            "2024",              // year
            "02,500",            // amount
            "1234567890",        // bare 10 digits (NID shape)
            "x02-9567890",       // glued to a letter
            "12-02-9567890",     // continues a number
            "02-9567890-12",     // continues into a short group
            "0 2 9 5 6 7 8 9 0", // single-digit groups
            "02-12-20241",       // date-like groups
            "880 2 9567890",     // bare country code without + / 00
            "+44 20 7946 0958",  // other country
        ] {
            assert!(texts(&d, s).is_empty(), "{s}: {:?}", texts(&d, s));
        }
    }

    #[test]
    fn bd_landline_trims_trailing_groups() {
        let d = BdLandlineDetector;
        assert_eq!(
            texts(&d, "ফোন 02-9567890 ও 031-712345"),
            ["02-9567890", "031-712345"]
        );
        // A longer run that is not a landline does not hide the landline before it.
        assert_eq!(
            texts(&d, "02-9567890, 02-9567891"),
            ["02-9567890", "02-9567891"]
        );
    }

    #[test]
    fn in_landline_formats() {
        let d = InLandlineDetector;
        for (s, want, conf) in [
            ("033-24123456", "033-24123456", Confidence::Low),
            ("033 2412 3456", "033 2412 3456", Confidence::Low),
            ("(033) 2412-3456", "(033) 2412-3456", Confidence::Low),
            ("011-23386789", "011-23386789", Confidence::Low),
            ("0361-2345678", "0361-2345678", Confidence::Low),
            ("03192-234567", "03192-234567", Confidence::Low),
            ("03324123456", "03324123456", Confidence::Low),
            ("+91 33 2412 3456", "+91 33 2412 3456", Confidence::Medium),
            ("+91-11-23386789", "+91-11-23386789", Confidence::Medium),
            ("0091 361 2345678", "0091 361 2345678", Confidence::Medium),
            ("(+91) 33 24123456", "(+91) 33 24123456", Confidence::Medium),
        ] {
            assert_eq!(found(&d, s), vec![(want.to_owned(), conf)], "{s}");
        }
    }

    #[test]
    fn in_landline_rejects() {
        let d = InLandlineDetector;
        for s in [
            "09876543210",      // mobile: national number starts with 9
            "098765 43210",     // mobile, grouped (code would be 5 digits)
            "033-14123456",     // subscriber starts with 1
            "033-84123456",     // subscriber starts with 8
            "033-2412345",      // 9 digits after 0
            "033-241234567",    // 11 digits after 0
            "03-12-2024",       // date
            "3324123456",       // no trunk 0, no country code
            "033-24-123456",    // 2-digit group after the code
            "x033-24123456",    // glued
            "033-24123456-7",   // continues
            "+880 33 24123456", // other country code
            "01711962768",      // BD mobile shape (STD codes 13x-19x collide with it)
            "0171-3030997",     // the same, grouped
            "016 2500 2500",    // BD mobile 016
        ] {
            assert!(texts(&d, s).is_empty(), "{s}: {:?}", texts(&d, s));
        }
    }
}
