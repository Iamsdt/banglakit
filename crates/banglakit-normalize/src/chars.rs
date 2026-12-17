//! Bengali and emoji code point constants and predicates, shared by all rules.
//!
//! Everything here is `pub(crate)`: rules use these helpers so that the
//! character classes are defined once.

use std::cmp::Ordering;

mod emoji_table;

pub(crate) use emoji_table::{EMOJI_PRESENTATION, EXTENDED_PICTOGRAPHIC};

/// U+09CD BENGALI SIGN VIRAMA (hasanta).
pub(crate) const HASANTA: char = '\u{09CD}';
/// U+09BC BENGALI SIGN NUKTA.
pub(crate) const NUKTA: char = '\u{09BC}';
/// U+0981 BENGALI SIGN CANDRABINDU.
pub(crate) const CHANDRABINDU: char = '\u{0981}';
/// U+0982 BENGALI SIGN ANUSVARA.
pub(crate) const ANUSVARA: char = '\u{0982}';
/// U+0983 BENGALI SIGN VISARGA.
pub(crate) const VISARGA: char = '\u{0983}';
/// U+09CE BENGALI LETTER KHANDA TA.
pub(crate) const KHANDA_TA: char = '\u{09CE}';
/// U+09A4 BENGALI LETTER TA (base of the old khanda-ta spelling ত + hasanta + ZWJ).
pub(crate) const TA: char = '\u{09A4}';
/// U+09AF BENGALI LETTER YA.
pub(crate) const YA: char = '\u{09AF}';
/// U+09A1 BENGALI LETTER DDA.
pub(crate) const DDA: char = '\u{09A1}';
/// U+09A2 BENGALI LETTER DDHA.
pub(crate) const DDHA: char = '\u{09A2}';
/// U+09DF BENGALI LETTER YYA (precomposed ya + nukta).
pub(crate) const YYA: char = '\u{09DF}';
/// U+09DC BENGALI LETTER RRA (precomposed dda + nukta).
pub(crate) const RRA: char = '\u{09DC}';
/// U+09DD BENGALI LETTER RHA (precomposed ddha + nukta).
pub(crate) const RHA: char = '\u{09DD}';
/// U+0964 DEVANAGARI DANDA, used as the Bengali dari (full stop).
pub(crate) const DARI: char = '\u{0964}';
/// U+0965 DEVANAGARI DOUBLE DANDA, the Bengali double dari.
pub(crate) const DOUBLE_DARI: char = '\u{0965}';
/// U+200D ZERO WIDTH JOINER.
pub(crate) const ZWJ: char = '\u{200D}';
/// U+200C ZERO WIDTH NON-JOINER.
pub(crate) const ZWNJ: char = '\u{200C}';
/// U+FE0F VARIATION SELECTOR-16 (emoji presentation).
pub(crate) const VS16: char = '\u{FE0F}';
/// U+FE0E VARIATION SELECTOR-15 (text presentation).
pub(crate) const VS15: char = '\u{FE0E}';
/// U+20E3 COMBINING ENCLOSING KEYCAP.
pub(crate) const KEYCAP: char = '\u{20E3}';
/// Bengali digits zero to nine (U+09E6..=U+09EF), indexed by value.
pub(crate) const BENGALI_DIGITS: [char; 10] = ['০', '১', '২', '৩', '৪', '৫', '৬', '৭', '৮', '৯'];

/// True for line breaks: LF, CR, NEL (U+0085), LINE SEPARATOR (U+2028) and
/// PARAGRAPH SEPARATOR (U+2029).
pub(crate) const fn is_line_break(c: char) -> bool {
    matches!(c, '\n' | '\r' | '\u{0085}' | '\u{2028}' | '\u{2029}')
}

/// True for Unicode whitespace that is not a line break (space, tab, NBSP,
/// thin space, ideographic space, ...). The whitespace rule turns each of
/// these into one ASCII space.
pub(crate) fn is_horizontal_space(c: char) -> bool {
    c.is_whitespace() && !is_line_break(c)
}

/// True for any code point in the Bengali block (U+0980..=U+09FF), assigned or not.
pub(crate) const fn is_bengali(c: char) -> bool {
    matches!(c, '\u{0980}'..='\u{09FF}')
}

/// True for the Bengali block plus U+1CF5 VEDIC SIGN JIHVAMULIYA and U+1CF6 VEDIC
/// SIGN UPADHMANIYA, which Bengali writes before ZWNJ + consonant (Unicode ch. 12).
pub(crate) const fn is_bengali_extended(c: char) -> bool {
    is_bengali(c) || matches!(c, '\u{1CF5}' | '\u{1CF6}')
}

/// True for Bengali consonant letters that can carry vowel signs, including the
/// precomposed nukta letters (U+09DC, U+09DD, U+09DF) and Assamese ra/wa
/// (U+09F0, U+09F1). Khanda ta (U+09CE) is excluded: it never takes a sign.
pub(crate) const fn is_bengali_consonant(c: char) -> bool {
    matches!(
        c,
        '\u{0995}'..='\u{09A8}'
            | '\u{09AA}'..='\u{09B0}'
            | '\u{09B2}'
            | '\u{09B6}'..='\u{09B9}'
            | '\u{09DC}'
            | '\u{09DD}'
            | '\u{09DF}'
            | '\u{09F0}'
            | '\u{09F1}'
    )
}

/// True for Bengali dependent vowel signs (kar), including the au length mark
/// U+09D7 and the vocalic l/ll signs U+09E2, U+09E3.
pub(crate) const fn is_bengali_vowel_sign(c: char) -> bool {
    matches!(
        c,
        '\u{09BE}'
            ..='\u{09C4}'
                | '\u{09C7}'
                | '\u{09C8}'
                | '\u{09CB}'
                | '\u{09CC}'
                | '\u{09D7}'
                | '\u{09E2}'
                | '\u{09E3}'
    )
}

/// True for chandrabindu, anusvara and visarga (U+0981..=U+0983).
pub(crate) const fn is_bengali_nasal_sign(c: char) -> bool {
    matches!(c, CHANDRABINDU | ANUSVARA | VISARGA)
}

/// True for assigned Bengali letters (vowels, consonants, khanda ta, avagraha)
/// and combining signs (vowel signs, hasanta, nukta, U+0981..=U+0983, U+09FE).
/// False for digits, currency, fractions, punctuation and unassigned code points.
pub(crate) const fn is_bengali_letter_or_sign(c: char) -> bool {
    matches!(
        c,
        '\u{0980}'..='\u{0983}'
            | '\u{0985}'..='\u{098C}'
            | '\u{098F}'
            | '\u{0990}'
            | '\u{0993}'..='\u{09A8}'
            | '\u{09AA}'..='\u{09B0}'
            | '\u{09B2}'
            | '\u{09B6}'..='\u{09B9}'
            | '\u{09BC}'..='\u{09C4}'
            | '\u{09C7}'
            | '\u{09C8}'
            | '\u{09CB}'..='\u{09CE}'
            | '\u{09D7}'
            | '\u{09DC}'
            | '\u{09DD}'
            | '\u{09DF}'..='\u{09E3}'
            | '\u{09F0}'
            | '\u{09F1}'
            | '\u{09FC}'
            | '\u{09FE}'
    )
}

/// True for Bengali digits U+09E6..=U+09EF.
pub(crate) const fn is_bengali_digit(c: char) -> bool {
    matches!(c, '\u{09E6}'..='\u{09EF}')
}

/// True if `c` can start an emoji: `Extended_Pictographic=Yes` (Unicode
/// `emoji-data.txt`, see [`EXTENDED_PICTOGRAPHIC`]) or a regional indicator
/// (U+1F1E6..=U+1F1FF, the halves of flag pairs).
///
/// Digits, `#` and `*` are false: they are emoji only inside keycap sequences.
pub(crate) fn is_emoji_start(c: char) -> bool {
    c >= '\u{00A9}' && (is_regional_indicator(c) || in_table(EXTENDED_PICTOGRAPHIC, c))
}

/// True if `c` has `Extended_Pictographic=Yes`. Unlike [`is_emoji_start`] this
/// excludes regional indicators: only these chars join emoji ZWJ sequences
/// (UAX #29 rule GB11).
pub(crate) fn is_extended_pictographic(c: char) -> bool {
    c >= '\u{00A9}' && in_table(EXTENDED_PICTOGRAPHIC, c)
}

/// True if `c` has `Emoji_Presentation=Yes` (shown as emoji by default).
pub(crate) fn is_emoji_presentation(c: char) -> bool {
    c >= '\u{231A}' && in_table(EMOJI_PRESENTATION, c)
}

/// Binary search in a sorted table of disjoint inclusive ranges.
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
const fn is_keycap_base(c: char) -> bool {
    matches!(c, '0'..='9' | '#' | '*')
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
pub(crate) fn is_emoji_cluster(g: &str) -> bool {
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
    if !(is_emoji_start(first) || is_emoji_presentation(first) || is_emoji_modifier(first)) {
        return false;
    }
    let pictographic = is_emoji_start(first);
    let mut prev = first;
    for c in g.chars() {
        if is_emoji_presentation(c) || is_emoji_modifier(c) {
            return true;
        }
        if pictographic && (c == VS16 || (prev == ZWJ && is_emoji_start(c))) {
            return true;
        }
        prev = c;
    }
    false
}

/// True for regional indicator symbols U+1F1E6..=U+1F1FF.
pub(crate) const fn is_regional_indicator(c: char) -> bool {
    matches!(c, '\u{1F1E6}'..='\u{1F1FF}')
}

/// True for the skin tone modifiers U+1F3FB..=U+1F3FF.
pub(crate) const fn is_emoji_modifier(c: char) -> bool {
    matches!(c, '\u{1F3FB}'..='\u{1F3FF}')
}

/// True for the variation selectors VS15 (U+FE0E) and VS16 (U+FE0F).
pub(crate) const fn is_variation_selector(c: char) -> bool {
    matches!(c, VS15 | VS16)
}

/// True for code points that continue an emoji but never start one: skin tone
/// modifiers, VS16, the keycap mark U+20E3 and tag characters U+E0020..=U+E007F.
/// ZWJ is not included; callers decide about joiners themselves.
pub(crate) const fn is_emoji_component(c: char) -> bool {
    is_emoji_modifier(c) || matches!(c, VS16 | KEYCAP | '\u{E0020}'..='\u{E007F}')
}

/// True if `c` can be part of an emoji sequence (a start or a component).
pub(crate) fn is_emoji_part(c: char) -> bool {
    is_emoji_start(c) || is_emoji_component(c)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emoji_start() {
        assert!(is_emoji_start('👍'));
        assert!(is_emoji_start('🇧'), "regional indicator");
        assert!(is_emoji_start('©'), "Extended_Pictographic");
        assert!(is_emoji_start('👨'));
        assert!(!is_emoji_start('1'));
        assert!(!is_emoji_start('#'));
        assert!(!is_emoji_start('*'));
        assert!(!is_emoji_start('ক'));
        assert!(!is_emoji_start('a'));
        assert!(!is_emoji_start(ZWJ));
        assert!(
            !is_emoji_start('\u{1F3FD}'),
            "skin tone is a modifier, not a start"
        );
    }

    #[test]
    fn emoji_tables_are_sorted_and_disjoint() {
        for table in [EXTENDED_PICTOGRAPHIC, EMOJI_PRESENTATION] {
            for w in table.windows(2) {
                assert!(w[0].0 <= w[0].1 && w[0].1 < w[1].0, "{w:?}");
            }
        }
    }

    #[test]
    fn emoji_clusters() {
        for g in [
            "\u{1F44D}",                                   // 👍 Emoji_Presentation
            "\u{1F44D}\u{1F3FD}",                          // 👍🏽 modifier
            "\u{2764}\u{FE0F}",                            // ❤️ text-default + VS16
            "\u{00A9}\u{FE0F}",                            // ©️
            "\u{2764}\u{FE0F}\u{200D}\u{1F525}",           // ❤️‍🔥
            "\u{1F3F3}\u{FE0F}\u{200D}\u{1F308}",          // 🏳️‍🌈
            "\u{1F469}\u{1F3FD}\u{200D}\u{1F4BB}",         // 👩🏽‍💻
            "\u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467}", // 👨‍👩‍👧
            "\u{0023}\u{FE0F}\u{20E3}",                    // #️⃣
            "\u{0031}\u{20E3}",                            // 1⃣ keycap without VS16
            "\u{1F1E7}\u{1F1E9}",                          // 🇧🇩
        ] {
            assert!(is_emoji_cluster(g), "{g:?} should be emoji");
        }
        for g in [
            "",
            "1",
            "#",
            "*",
            "a",
            "\u{0995}", // ক
            "\u{00A9}",
            "\u{00AE}",
            "\u{2122}",
            "\u{203C}",
            "\u{2194}",
            "\u{25B6}",
            "\u{263A}",
            "\u{2764}\u{FE0E}",         // ❤︎ text presentation requested
            "\u{231A}\u{FE0E}",         // ⌚︎ Emoji_Presentation but text requested
            "\u{0995}\u{FE0F}",         // VS16 on a Bengali letter
            "1\u{FE0F}",                // VS16 digit without keycap mark
            "\u{0995}\u{09CD}\u{200D}", // Bengali ZWJ
            "\u{0985}\u{1F3FD}",        // skin tone glued to a Bengali letter
        ] {
            assert!(!is_emoji_cluster(g), "{g:?} should not be emoji");
        }
    }

    #[test]
    fn bengali_extended() {
        assert!(is_bengali_extended('\u{0995}'));
        assert!(is_bengali_extended('\u{1CF5}'));
        assert!(is_bengali_extended('\u{1CF6}'));
        assert!(!is_bengali_extended('\u{1CF4}'));
        assert!(!is_bengali_extended('\u{0915}'));
    }

    #[test]
    fn emoji_components() {
        assert!(is_emoji_modifier('\u{1F3FB}'));
        assert!(is_emoji_modifier('\u{1F3FF}'));
        assert!(!is_emoji_modifier('\u{1F3FA}'));
        assert!(is_emoji_component(VS16));
        assert!(is_emoji_component('\u{1F3FD}'));
        assert!(is_emoji_component('\u{20E3}'), "keycap");
        assert!(is_emoji_component('\u{E0062}'), "tag");
        assert!(!is_emoji_component(ZWJ), "joiners are handled by callers");
        assert!(!is_emoji_component('a'));
    }

    #[test]
    fn bengali_block() {
        assert!(is_bengali('\u{0980}'));
        assert!(is_bengali('\u{09FF}'));
        assert!(!is_bengali('\u{097F}'));
        assert!(!is_bengali('\u{0A00}'));
    }

    #[test]
    fn bengali_consonants() {
        for c in [
            'ক', 'ঙ', 'ন', 'প', 'র', 'ল', 'শ', 'হ', '\u{09DC}', '\u{09DD}', '\u{09DF}',
        ] {
            assert!(is_bengali_consonant(c), "{c} U+{:04X}", c as u32);
        }
        for c in ['অ', 'া', HASANTA, KHANDA_TA, '১', '\u{09A9}', 'क'] {
            assert!(!is_bengali_consonant(c), "{c} U+{:04X}", c as u32);
        }
    }

    #[test]
    fn bengali_vowel_signs() {
        for c in [
            '\u{09BE}', '\u{09BF}', '\u{09C4}', '\u{09C7}', '\u{09CB}', '\u{09CC}', '\u{09D7}',
            '\u{09E2}',
        ] {
            assert!(is_bengali_vowel_sign(c), "U+{:04X}", c as u32);
        }
        for c in [HASANTA, NUKTA, CHANDRABINDU, 'ক', '\u{09C5}'] {
            assert!(!is_bengali_vowel_sign(c), "U+{:04X}", c as u32);
        }
    }

    #[test]
    fn bengali_letters_and_signs() {
        for c in [
            'অ',
            'ক',
            'া',
            HASANTA,
            NUKTA,
            CHANDRABINDU,
            ANUSVARA,
            VISARGA,
            KHANDA_TA,
            '\u{09DF}',
        ] {
            assert!(is_bengali_letter_or_sign(c), "U+{:04X}", c as u32);
        }
        for c in ['১', DARI, '৳', '\u{0984}', 'a', ZWJ, 'क'] {
            assert!(!is_bengali_letter_or_sign(c), "U+{:04X}", c as u32);
        }
    }

    #[test]
    fn bengali_digits() {
        assert_eq!(BENGALI_DIGITS.len(), 10);
        assert_eq!(BENGALI_DIGITS[0], '০');
        assert_eq!(BENGALI_DIGITS[9], '৯');
        assert!(is_bengali_digit('৫'));
        assert!(!is_bengali_digit('5'));
    }

    #[test]
    fn named_code_points() {
        assert_eq!(HASANTA, '\u{09CD}');
        assert_eq!(NUKTA, '\u{09BC}');
        assert_eq!(ZWJ, '\u{200D}');
        assert_eq!(ZWNJ, '\u{200C}');
        assert_eq!(KHANDA_TA, 'ৎ');
        assert_eq!(DARI, '।');
        assert_eq!(DOUBLE_DARI, '॥');
    }
}
