//! Context keywords: words near a match that say what it is ("NID", "মোবাইল").

use std::borrow::Cow;

/// The text within `window` chars before `start` and after `end`, as two
/// separate slices (a keyword must not be formed across the match).
fn windows(text: &str, start: usize, end: usize, window: usize) -> (&str, &str) {
    let before = text.get(..start).unwrap_or_default();
    let after = text.get(end..).unwrap_or_default();
    let from = before
        .char_indices()
        .rev()
        .nth(window.saturating_sub(1))
        .map_or(0, |(i, _)| i);
    let to = after
        .char_indices()
        .nth(window)
        .map_or(after.len(), |(i, _)| i);
    let before = if window == 0 {
        ""
    } else {
        before.get(from..).unwrap_or_default()
    };
    (before, after.get(..to).unwrap_or_default())
}

/// ASCII-lowercased, with the nukta letters U+09DF, U+09DC, U+09DD decomposed
/// (base letter + U+09BC, their NFC form), so keywords match either spelling.
fn fold_window(s: &str) -> Cow<'_, str> {
    let needs_lower = s.bytes().any(|b| b.is_ascii_uppercase());
    let needs_nukta = s.contains(['\u{09DF}', '\u{09DC}', '\u{09DD}']);
    if !needs_lower && !needs_nukta {
        return Cow::Borrowed(s);
    }
    let mut out = s.to_ascii_lowercase();
    if needs_nukta {
        out = out
            .replace('\u{09DF}', "\u{09AF}\u{09BC}")
            .replace('\u{09DC}', "\u{09A1}\u{09BC}")
            .replace('\u{09DD}', "\u{09A2}\u{09BC}");
    }
    Cow::Owned(out)
}

/// Byte offsets of the occurrences of `keyword` in `hay`; an ASCII keyword
/// must sit at word boundaries (`pan` does not match inside `panel` or
/// `bd_pan`) and not be a redaction label (`<PAN>`).
fn occurrences<'h>(hay: &'h str, keyword: &'h str) -> impl Iterator<Item = usize> + 'h {
    hay.match_indices(keyword)
        .filter(move |(i, k)| {
            if !keyword.is_ascii() {
                return true;
            }
            let before = hay.get(..*i).and_then(|s| s.chars().next_back());
            let after = hay.get(i + k.len()..).and_then(|s| s.chars().next());
            let word = |c: Option<char>| c.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_');
            // `<PAN>` / `<BD_PHONE>` are our own redaction labels, not context.
            let label = before == Some('<') && after == Some('>');
            !word(before) && !word(after) && !label
        })
        .map(|(i, _)| i)
}

/// Distance in chars between the match `start..end` in `text` and the nearest
/// of `keywords` (lowercase, NFC) within `window` chars
/// before or after it; `None` if no keyword is in the window.
pub(crate) fn keyword_distance(
    text: &str,
    start: usize,
    end: usize,
    window: usize,
    keywords: &[&str],
) -> Option<usize> {
    if keywords.is_empty() || window == 0 {
        return None;
    }
    let (before, after) = windows(text, start, end, window);
    let (before, after) = (fold_window(before), fold_window(after));
    let mut best: Option<usize> = None;
    for k in keywords {
        for i in occurrences(&before, k) {
            let gap = before.get(i + k.len()..).map_or(0, |s| s.chars().count());
            best = Some(best.map_or(gap, |b| b.min(gap)));
        }
        if let Some(i) = occurrences(&after, k).next() {
            let gap = after.get(..i).map_or(0, |s| s.chars().count());
            best = Some(best.map_or(gap, |b| b.min(gap)));
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(text: &str, needle: &str, window: usize, kws: &[&str]) -> bool {
        let start = text.find(needle).unwrap();
        keyword_distance(text, start, start + needle.len(), window, kws).is_some()
    }

    #[test]
    fn distance_is_to_the_nearest_keyword() {
        let d = |text: &str, needle: &str, kws: &[&str]| {
            let start = text.find(needle).unwrap();
            keyword_distance(text, start, start + needle.len(), 30, kws)
        };
        assert_eq!(d("NID: 123", "123", &["nid"]), Some(2));
        assert_eq!(d("nid 1, nid 123", "123", &["nid"]), Some(1));
        assert_eq!(d("123 nid", "123", &["nid"]), Some(1));
        assert_eq!(d("123", "123", &["nid"]), None);
    }

    #[test]
    fn keyword_before_or_after() {
        assert!(near("NID: 1234567890", "1234567890", 30, &["nid"]));
        assert!(near("1234567890 is my nid", "1234567890", 30, &["nid"]));
        assert!(near("আমার এনআইডি ১২৩", "১২৩", 30, &["এনআইডি"]));
        assert!(!near("NID: 1234567890", "1234567890", 30, &["passport"]));
    }

    #[test]
    fn window_limits_distance() {
        let text = format!("nid{}1234567890", " ".repeat(40));
        assert!(!near(&text, "1234567890", 30, &["nid"]));
        assert!(near(&text, "1234567890", 43, &["nid"]));
        assert!(!near("nid 1", "1", 0, &["nid"]));
        // Exactly `window` chars before: "nid " is 4 chars.
        assert!(near("nid 1", "1", 4, &["nid"]));
        assert!(!near("nid 1", "1", 3, &["nid"]));
    }

    #[test]
    fn ascii_keywords_need_word_boundaries() {
        assert!(!near("panel 1234", "1234", 30, &["pan"]));
        assert!(near("PAN-1234", "1234", 30, &["pan"]));
        assert!(!near("xPAN 1234", "1234", 30, &["pan"]));
        // Redaction labels are not context.
        assert!(!near("<BD_PHONE> 1234", "1234", 30, &["phone"]));
        assert!(!near("<EPIC> 1234", "1234", 30, &["epic"]));
        assert!(near("প্যান কার্ড 1234", "1234", 30, &["প্যান"]));
    }

    #[test]
    fn composed_nukta_matches_nfc_keyword() {
        // পরিচয় written with য় as one code point (U+09DF), as keyboards produce.
        let text = "জাতী\u{09DF} পরিচ\u{09DF}পত্র ১২৩";
        assert!(near(text, "১২৩", 30, &["জাতীয় পরিচয়"]));
    }
}
