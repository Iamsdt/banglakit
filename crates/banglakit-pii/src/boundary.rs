//! Match boundaries. The `regex` crate has no look-around, so detectors find a
//! candidate with a plain regex and this module decides whether it stands alone
//! or is part of something longer (a longer digit run, a word, a decimal or a
//! grouped number such as a 16-digit card number written in fours).

use regex::Regex;

use crate::kind::Confidence;

/// True if the char glues a match to its neighbour: ASCII letters, digits, `_`.
const fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// Punctuation that, with a digit on its other side, continues a number
/// (`12.5`, `1,234`, `12/34`, `123-456`).
const fn is_number_joiner(c: char) -> bool {
    matches!(c, '.' | ',' | '/' | '-')
}

/// True if `chars` starts with a run of 1–4 ASCII digits (then a non-digit or the end).
fn short_group(chars: impl Iterator<Item = char>) -> bool {
    let n = chars.take(5).take_while(char::is_ascii_digit).count();
    (1..=4).contains(&n)
}

/// True if `text[start..end]` stands alone. `start..end` must be char
/// boundaries of `text`; anything else is rejected.
///
/// Rules (each checked on both sides, so two neighbours reject each other or
/// neither, and redacting one never makes the other appear):
/// - no ASCII letter, digit or `_` directly before or after, and no `+` before;
/// - if the match starts (ends) with a digit: no `.`, `,`, `/` or `-` before
///   (after) it that has a digit on its other side (`12.5`, `1,234`, `12-34`);
/// - if the match is grouped with spaces: no group of 1–4 digits across a
///   single space before or after it (a 16-digit card `1234 5678 9012 3456`
///   holds no 12-digit match).
pub(crate) fn is_isolated(text: &str, start: usize, end: usize) -> bool {
    let (Some(before), Some(inner), Some(after)) =
        (text.get(..start), text.get(start..end), text.get(end..))
    else {
        return false;
    };
    let mut back = before.chars().rev();
    let mut fwd = after.chars();
    let (b1, b2) = (back.next(), back.next());
    let (a1, a2) = (fwd.next(), fwd.next());
    let digit = |c: Option<char>| c.is_some_and(|c| c.is_ascii_digit());
    if b1.is_some_and(is_word) || a1.is_some_and(is_word) {
        return false;
    }
    // A `+` the match did not take is a country code we do not know.
    if b1 == Some('+') {
        return false;
    }
    if digit(inner.chars().next()) && b1.is_some_and(is_number_joiner) && digit(b2) {
        return false;
    }
    if digit(inner.chars().next_back()) && a1.is_some_and(is_number_joiner) && digit(a2) {
        return false;
    }
    if inner.contains(' ') {
        let group_before = b1 == Some(' ') && short_group(before.chars().rev().skip(1));
        let group_after = a1 == Some(' ') && short_group(after.chars().skip(1));
        if group_before || group_after {
            return false;
        }
    }
    true
}

/// Runs `re` over `text`, keeping isolated matches for which `judge` returns a
/// confidence. A rejected match is retried one char after its start, so a
/// shorter valid match inside it can still be found.
pub(crate) fn find_isolated(
    re: &Regex,
    text: &str,
    judge: impl FnMut(&str) -> Option<Confidence>,
) -> Vec<(usize, usize, Confidence)> {
    find_with(re, text, is_isolated, judge)
}

/// [`find_isolated`] with a custom boundary check `isolated(text, start, end)`.
pub(crate) fn find_with(
    re: &Regex,
    text: &str,
    isolated: impl Fn(&str, usize, usize) -> bool,
    mut judge: impl FnMut(&str) -> Option<Confidence>,
) -> Vec<(usize, usize, Confidence)> {
    let mut out = Vec::new();
    let mut pos = 0;
    while let Some(m) = re.find_at(text, pos) {
        let accepted = if isolated(text, m.start(), m.end()) {
            judge(m.as_str())
        } else {
            None
        };
        if let Some(c) = accepted {
            out.push((m.start(), m.end(), c));
            pos = m.end();
        } else {
            // Next char boundary after the match start.
            pos = m.start()
                + text
                    .get(m.start()..)
                    .and_then(|s| s.chars().next())
                    .map_or(1, char::len_utf8);
        }
        if pos > text.len() {
            break;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn iso(text: &str, needle: &str) -> bool {
        let start = text.find(needle).unwrap();
        is_isolated(text, start, start + needle.len())
    }

    #[test]
    fn boundaries() {
        assert!(iso("call 01712345678 now", "01712345678"));
        assert!(iso("01712345678", "01712345678"));
        assert!(
            iso("নম্বর01712345678।", "01712345678"),
            "Bengali letters may touch"
        );
        assert!(!iso("x01712345678", "01712345678"));
        assert!(!iso("01712345678a", "01712345678"));
        assert!(!iso("901712345678", "01712345678"));
        assert!(!iso("3.01712345678", "01712345678"), "decimal");
        assert!(!iso("01712345678,5", "01712345678"));
        assert!(!iso("12-01712345678", "01712345678"));
        assert!(iso("end. 01712345678", "01712345678"));
        assert!(!iso("+44 7911 123456", "7911 123456"));
        // Grouped continuation: a 16-digit card is not a 12-digit Aadhaar.
        assert!(!iso("1234 5678 9012 3456", "1234 5678 9012"));
        assert!(!iso("0000 1234 5678 9012", "1234 5678 9012"));
        // Two ungrouped numbers separated by one space are both fine.
        assert!(iso("01712345678 01812345678", "01712345678"));
        assert!(iso("01712345678 01812345678", "01812345678"));
        assert!(iso("1234 5678 9012 ok", "1234 5678 9012"));
        // A long number before a grouped one is a separate number.
        assert!(iso("01712345678 2345 6789 0124", "2345 6789 0124"));
        assert!(iso("12345 2345 6789 0124", "2345 6789 0124"));
        // Joiners only matter next to a digit of the match.
        assert!(iso("A0000000,A0000000", "A0000000"));
        assert!(is_isolated("A0000000,A0000000", 9, 17));
    }

    #[test]
    fn non_boundary_offsets_are_rejected() {
        assert!(!is_isolated("১২", 1, 3));
        assert!(!is_isolated("ab", 1, 9));
    }

    #[test]
    fn retry_finds_shorter_match() {
        let re = Regex::new(r"\d{3}").unwrap();
        // "1234" is never isolated as a 3-digit run; "567" is.
        let found = find_isolated(&re, "1234 567", |_| Some(Confidence::Low));
        assert_eq!(found, vec![(5, 8, Confidence::Low)]);
        let none = find_isolated(&re, "567", |_| None);
        assert_eq!(none.len(), 0);
    }
}
