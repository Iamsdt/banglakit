//! Emoji code point classes and cluster detection, shared by the banglakit crates.
//!
//! This is an internal-ish utility: `banglakit-normalize` and `banglakit-tokenize`
//! use it so that "what is an emoji" is defined once, on one set of generated
//! Unicode tables ([`table`]). It is public only so those crates can share it;
//! its API may change in any minor release.

use std::cmp::Ordering;

use unicode_segmentation::UnicodeSegmentation;

pub mod table;

use table::{EMOJI_PRESENTATION, EXTENDED_PICTOGRAPHIC};

const VS15: char = '\u{FE0E}';
const VS16: char = '\u{FE0F}';
const KEYCAP: char = '\u{20E3}';
const ZWJ: char = '\u{200D}';

/// Binary search in a sorted table of disjoint inclusive ranges.
#[inline]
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

/// True for the keycap bases `0`-`9`, `#` and `*`.
#[inline]
const fn is_keycap_base(c: char) -> bool {
    matches!(c, '0'..='9' | '#' | '*')
}

/// True for regional indicator symbols U+1F1E6..=U+1F1FF.
#[inline]
pub const fn is_regional_indicator(c: char) -> bool {
    matches!(c, '\u{1F1E6}'..='\u{1F1FF}')
}

/// True for the skin tone modifiers U+1F3FB..=U+1F3FF.
#[inline]
pub const fn is_modifier(c: char) -> bool {
    matches!(c, '\u{1F3FB}'..='\u{1F3FF}')
}

/// True for the variation selectors VS15 (U+FE0E) and VS16 (U+FE0F).
#[inline]
pub const fn is_variation_selector(c: char) -> bool {
    matches!(c, VS15 | VS16)
}

/// True if `c` can start an emoji: `Extended_Pictographic=Yes` (Unicode
/// `emoji-data.txt`) or a regional indicator (the halves of flag pairs).
///
/// Digits, `#` and `*` are false: they are emoji only inside keycap sequences.
#[inline]
pub fn is_start(c: char) -> bool {
    c >= '\u{00A9}' && (is_regional_indicator(c) || in_table(EXTENDED_PICTOGRAPHIC, c))
}

/// True if `c` has `Extended_Pictographic=Yes`. Unlike [`is_start`] this
/// excludes regional indicators: only these chars join emoji ZWJ sequences
/// (UAX #29 rule GB11).
#[inline]
pub fn is_extended_pictographic(c: char) -> bool {
    c >= '\u{00A9}' && in_table(EXTENDED_PICTOGRAPHIC, c)
}

/// True if `c` has `Emoji_Presentation=Yes` (shown as emoji by default).
#[inline]
pub fn is_presentation(c: char) -> bool {
    c >= '\u{231A}' && in_table(EMOJI_PRESENTATION, c)
}

/// True for code points that continue an emoji but never start one: skin tone
/// modifiers, VS16, the keycap mark U+20E3 and tag characters U+E0020..=U+E007F.
/// ZWJ is not included; callers decide about joiners themselves.
#[inline]
pub const fn is_component(c: char) -> bool {
    is_modifier(c) || matches!(c, VS16 | KEYCAP | '\u{E0020}'..='\u{E007F}')
}

/// True if `c` can be part of an emoji sequence (a start or a component).
#[inline]
pub fn is_part(c: char) -> bool {
    is_start(c) || is_component(c)
}

/// True if the grapheme cluster `g` is shown as an emoji.
///
/// Text-default pictographs such as `©`, `™`, `▶` count only with VS16 (U+FE0F);
/// a cluster with VS15 (U+FE0E, text presentation requested) is never emoji.
/// True when any of these holds:
/// - it contains an `Emoji_Presentation` char (covers single regional indicators);
/// - it starts with a pictograph or keycap base and contains VS16;
/// - it contains a skin tone modifier U+1F3FB..=U+1F3FF;
/// - it is a ZWJ sequence: starts with a pictograph and has ZWJ + pictograph;
/// - it is a regional-indicator pair (flag);
/// - it is a keycap: `[0-9#*]`, optional VS16, U+20E3.
///
/// The first char must be a pictograph, an `Emoji_Presentation` char, a skin
/// tone modifier, a keycap base or a regional indicator: a letter followed by a
/// modifier is not an emoji cluster.
///
/// Callers pass clusters from `unicode-segmentation` (`graphemes(true)`).
pub fn is_cluster(g: &str) -> bool {
    let mut chars = g.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if g.contains(VS15) {
        return false;
    }
    // Keycap: base, optional VS16, U+20E3, nothing else.
    if is_keycap_base(first) {
        let rest = chars.as_str();
        let rest = rest.strip_prefix(VS16).unwrap_or(rest);
        return rest == "\u{20E3}";
    }
    if is_regional_indicator(first) {
        return true;
    }
    // A cluster based on a letter (`"\u{0985}\u{1F3FD}"`: a skin tone glued to a
    // Bengali letter) is text; callers split the emoji tail off themselves.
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

/// True if an emoji cluster may start at `c` (followed by `next`): cheap
/// pre-check before grapheme segmentation.
#[inline]
pub fn may_start(c: char, next: Option<char>) -> bool {
    if c.is_ascii() {
        return is_keycap_base(c) && matches!(next, Some(VS16 | KEYCAP));
    }
    is_start(c) || is_presentation(c) || is_modifier(c)
}

/// Byte length of the emoji cluster at the start of `rest`, if there is one.
///
/// A skin tone glued to something that cannot take it (`"👍🏽"` is fine, but
/// `"#️⃣🏽"` is one grapheme cluster) is cut before the modifier, so the head
/// and the modifier become two emoji.
pub fn cluster_len(rest: &str) -> Option<usize> {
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
    fn emoji_start() {
        assert!(is_start('👍'));
        assert!(is_start('🇧'), "regional indicator");
        assert!(is_start('©'), "Extended_Pictographic");
        assert!(!is_start('1'));
        assert!(!is_start('#'));
        assert!(!is_start('ক'));
        assert!(!is_start(ZWJ));
        assert!(!is_start('\u{1F3FD}'), "skin tone modifier");
    }

    #[test]
    fn tables_are_sorted_and_disjoint() {
        for t in [EXTENDED_PICTOGRAPHIC, EMOJI_PRESENTATION] {
            for w in t.windows(2) {
                assert!(w[0].0 <= w[0].1 && w[0].1 < w[1].0, "{w:?}");
            }
        }
    }

    #[test]
    fn components() {
        assert!(is_modifier('\u{1F3FB}'));
        assert!(is_modifier('\u{1F3FF}'));
        assert!(!is_modifier('\u{1F3FA}'));
        assert!(is_component(VS16));
        assert!(is_component('\u{20E3}'));
        assert!(is_component('\u{E0062}'));
        assert!(!is_component(ZWJ));
        assert!(!is_component('a'));
    }

    #[test]
    fn clusters() {
        for g in [
            "\u{1F44D}",
            "\u{1F44D}\u{1F3FD}",
            "\u{2764}\u{FE0F}",
            "\u{00A9}\u{FE0F}",
            "\u{2764}\u{FE0F}\u{200D}\u{1F525}",
            "\u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467}",
            "\u{0023}\u{FE0F}\u{20E3}",
            "\u{0031}\u{20E3}",
            "\u{1F1E7}\u{1F1E9}",
            "\u{1F3FD}",
        ] {
            assert!(is_cluster(g), "{g:?}");
            assert_eq!(cluster_len(g), Some(g.len()), "{g:?}");
        }
        for g in [
            "",
            "a",
            "1",
            "#",
            "*",
            "ক",
            "\u{00A9}",
            "\u{2122}",
            "\u{2764}",
            "\u{2764}\u{FE0E}",
            "\u{231A}\u{FE0E}",
            "\u{0995}\u{FE0F}",
            "1\u{FE0F}",
            "\u{0985}\u{1F3FD}",
        ] {
            assert!(!is_cluster(g), "{g:?}");
            assert_eq!(cluster_len(g), None, "{g:?}");
        }
        assert_eq!(cluster_len("\u{1F600}\u{1F600}"), Some(4));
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
