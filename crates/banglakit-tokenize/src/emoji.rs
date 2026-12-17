//! Emoji cluster test. Same definition as `banglakit-normalize`'s emoji rule
//! (that crate keeps its helpers private), on the same generated tables.

use std::cmp::Ordering;

use unicode_segmentation::UnicodeSegmentation;

use crate::emoji_table::{EMOJI_PRESENTATION, EXTENDED_PICTOGRAPHIC};

const VS15: char = '\u{FE0E}';
const VS16: char = '\u{FE0F}';
const KEYCAP: char = '\u{20E3}';
const ZWJ: char = '\u{200D}';

fn in_table(table: &[(char, char)], c: char) -> bool {
    table
        .binary_search_by(|&(lo, hi)| {
            if hi < c {
                Ordering::Less
            } else if lo > c {
                Ordering::Greater
            } else {
                Ordering::Equal
            }
        })
        .is_ok()
}

const fn is_regional_indicator(c: char) -> bool {
    matches!(c, '\u{1F1E6}'..='\u{1F1FF}')
}

const fn is_modifier(c: char) -> bool {
    matches!(c, '\u{1F3FB}'..='\u{1F3FF}')
}

const fn is_keycap_base(c: char) -> bool {
    matches!(c, '0'..='9' | '#' | '*')
}

/// `Extended_Pictographic=Yes` or a regional indicator.
fn is_start(c: char) -> bool {
    c >= '\u{00A9}' && (is_regional_indicator(c) || in_table(EXTENDED_PICTOGRAPHIC, c))
}

fn is_presentation(c: char) -> bool {
    c >= '\u{231A}' && in_table(EMOJI_PRESENTATION, c)
}

/// True if an emoji cluster may start at `c` (followed by `next`): cheap
/// pre-check before grapheme segmentation.
pub(crate) fn may_start(c: char, next: Option<char>) -> bool {
    if c.is_ascii() {
        return is_keycap_base(c) && matches!(next, Some(VS16 | KEYCAP));
    }
    is_start(c) || is_presentation(c) || is_modifier(c)
}

/// True if the grapheme cluster `g` is shown as an emoji: an `Emoji_Presentation`
/// char or skin tone modifier, a pictograph with VS16 or a ZWJ join to another
/// pictograph, a flag (regional indicator pair), or a keycap. Text-default
/// pictographs alone (`©`, `❤`) and anything with VS15 are not.
fn is_cluster(g: &str) -> bool {
    let mut chars = g.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if g.contains(VS15) {
        return false;
    }
    if is_keycap_base(first) {
        let rest = chars.as_str();
        let rest = rest.strip_prefix(VS16).unwrap_or(rest);
        return rest == "\u{20E3}";
    }
    if is_regional_indicator(first) {
        return true;
    }
    if !(is_start(first) || is_presentation(first) || is_modifier(first)) {
        return false;
    }
    let pictographic = is_start(first);
    let mut prev = first;
    for c in g.chars() {
        if is_presentation(c) || is_modifier(c) {
            return true;
        }
        if pictographic && (c == VS16 || (prev == ZWJ && is_start(c))) {
            return true;
        }
        prev = c;
    }
    false
}

/// Byte length of the emoji cluster at the start of `rest`, if there is one.
///
/// A skin tone glued to something that cannot take it (`"👍🏽"` is fine, but
/// `"#️⃣🏽"` is one grapheme cluster) is cut before the modifier, so the head
/// and the modifier become two emoji tokens.
pub(crate) fn cluster_len(rest: &str) -> Option<usize> {
    let g = rest.graphemes(true).next()?;
    if is_cluster(g) {
        return Some(g.len());
    }
    let (i, _) = g.char_indices().skip(1).find(|(_, c)| is_modifier(*c))?;
    is_cluster(g.get(..i)?).then_some(i)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clusters() {
        for g in [
            "\u{1F44D}",
            "\u{1F44D}\u{1F3FD}",
            "\u{2764}\u{FE0F}",
            "\u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467}",
            "\u{0023}\u{FE0F}\u{20E3}",
            "\u{0031}\u{20E3}",
            "\u{1F1E7}\u{1F1E9}",
            "\u{1F3FD}",
        ] {
            assert_eq!(cluster_len(g), Some(g.len()), "{g:?}");
        }
        for g in [
            "",
            "a",
            "1",
            "#",
            "\u{00A9}",
            "\u{2764}",
            "\u{2764}\u{FE0E}",
            "ক",
        ] {
            assert_eq!(cluster_len(g), None, "{g:?}");
        }
        assert_eq!(cluster_len("\u{1F600}\u{1F600}"), Some(4));
        // Keycap + skin tone is one grapheme cluster: cut before the modifier.
        assert_eq!(cluster_len("#\u{FE0F}\u{20E3}\u{1F3FD}"), Some(7));
    }

    #[test]
    fn may_start_cheap_check() {
        assert!(may_start('\u{1F600}', None));
        assert!(may_start('1', Some('\u{20E3}')));
        assert!(may_start('#', Some(VS16)));
        assert!(!may_start('1', Some('2')));
        assert!(!may_start('ক', None));
        assert!(may_start('\u{1F3FD}', None));
    }
}
