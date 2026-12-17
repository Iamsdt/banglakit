//! Bengali and emoji code point constants and predicates, shared by all rules.
//!
//! Everything here is `pub(crate)`: rules use these helpers so that the
//! character classes are defined once.

// Emoji classes live in `banglakit_core::emoji`, shared with the tokenizer.
pub(crate) use banglakit_core::emoji::{
    is_cluster as is_emoji_cluster, is_extended_pictographic, is_modifier as is_emoji_modifier,
    is_part as is_emoji_part, is_presentation as is_emoji_presentation, is_start as is_emoji_start,
    is_variation_selector,
};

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bengali_extended() {
        assert!(is_bengali_extended('\u{0995}'));
        assert!(is_bengali_extended('\u{1CF5}'));
        assert!(is_bengali_extended('\u{1CF6}'));
        assert!(!is_bengali_extended('\u{1CF4}'));
        assert!(!is_bengali_extended('\u{0915}'));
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
