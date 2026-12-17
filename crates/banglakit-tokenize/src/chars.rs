//! Character classes used by both scanners.

use unicode_normalization::char::is_combining_mark;

/// U+200D ZERO WIDTH JOINER.
pub(crate) const ZWJ: char = '\u{200D}';
/// U+200C ZERO WIDTH NON-JOINER.
pub(crate) const ZWNJ: char = '\u{200C}';
/// U+0964 DEVANAGARI DANDA, the Bengali dari.
pub(crate) const DARI: char = '\u{0964}';
/// U+0965 DEVANAGARI DOUBLE DANDA, the Bengali double dari.
pub(crate) const DOUBLE_DARI: char = '\u{0965}';
/// U+2026 HORIZONTAL ELLIPSIS.
pub(crate) const ELLIPSIS: char = '\u{2026}';

/// True for chars that make up words: letters and digits of any script
/// (`char::is_alphanumeric`) and combining marks (Bengali vowel signs,
/// hasanta U+09CD, nukta U+09BC, chandrabindu, visarga, variation selectors).
/// ZWJ / ZWNJ are handled by the word scanner (inside a word only).
pub(crate) fn is_word_char(c: char) -> bool {
    if c.is_ascii() {
        return c.is_ascii_alphanumeric();
    }
    // Fast path for the Bengali block (U+0980..=U+09FF): everything except the
    // currency signs ৲ ৳ ৻, the isshar ৺ and the abbreviation sign ৽ (unassigned
    // code points count as word chars, like the letters around them).
    if matches!(c, '\u{0980}'..='\u{09FF}') {
        return !matches!(
            c,
            '\u{09F2}' | '\u{09F3}' | '\u{09FA}' | '\u{09FB}' | '\u{09FD}'
        );
    }
    c.is_alphanumeric() || is_combining_mark(c)
}

/// True for numeric chars (`char::is_numeric`: Bengali and ASCII digits, other
/// scripts' digits, fractions).
pub(crate) fn is_digit(c: char) -> bool {
    if c.is_ascii() {
        c.is_ascii_digit()
    } else if matches!(c, '\u{0980}'..='\u{09FF}') {
        matches!(c, '\u{09E6}'..='\u{09EF}' | '\u{09F4}'..='\u{09F9}')
    } else {
        c.is_numeric()
    }
}

/// Script of a letter, for the `split_scripts` rule.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Script {
    Bengali,
    Latin,
}

/// The script of `c` if it is a Bengali letter / sign or an ASCII letter;
/// `None` for digits, marks of other blocks and other scripts.
pub(crate) fn script(c: char) -> Option<Script> {
    if c.is_ascii_alphabetic() {
        Some(Script::Latin)
    } else if matches!(c, '\u{0980}'..='\u{09E5}' | '\u{09F0}'..='\u{09FF}') {
        Some(Script::Bengali)
    } else {
        None
    }
}

/// True for line breaks: LF, VT, FF, CR, NEL, LINE SEPARATOR, PARAGRAPH SEPARATOR.
pub(crate) const fn is_line_break(c: char) -> bool {
    matches!(
        c,
        '\n' | '\u{000B}' | '\u{000C}' | '\r' | '\u{0085}' | '\u{2028}' | '\u{2029}'
    )
}

/// True for punctuation: the ASCII chars with Unicode general category P
/// (`! " # % & ' ( ) * , - . / : ; ? @ [ \ ] _ { }`), `|` (used as a dari),
/// and the non-ASCII punctuation of the Latin-1, Devanagari (dandas),
/// General Punctuation, Supplemental Punctuation, CJK and full-width blocks.
pub(crate) const fn is_punct(c: char) -> bool {
    matches!(
        c,
        '!'..='#'
            | '%'..='*'
            | ','..='/'
            | ':'
            | ';'
            | '?'
            | '@'
            | '['..=']'
            | '_'
            | '{'
            | '|'
            | '}'
            | '\u{00A1}'
            | '\u{00A7}'
            | '\u{00AB}'
            | '\u{00B6}'
            | '\u{00B7}'
            | '\u{00BB}'
            | '\u{00BF}'
            | '\u{037E}'
            | '\u{0387}'
            | '\u{055A}'..='\u{055F}'
            | '\u{0589}'
            | '\u{060C}'
            | '\u{061B}'
            | '\u{061F}'
            | '\u{06D4}'
            | '\u{0964}'
            | '\u{0965}'
            | '\u{0970}'
            | '\u{09FD}'
            | '\u{2010}'..='\u{2027}'
            | '\u{2030}'..='\u{2043}'
            | '\u{2045}'..='\u{2051}'
            | '\u{2053}'..='\u{205E}'
            | '\u{207D}'
            | '\u{207E}'
            | '\u{208D}'
            | '\u{208E}'
            | '\u{2308}'..='\u{230B}'
            | '\u{2329}'
            | '\u{232A}'
            | '\u{2768}'..='\u{2775}'
            | '\u{27C5}'
            | '\u{27C6}'
            | '\u{27E6}'..='\u{27EF}'
            | '\u{2983}'..='\u{2998}'
            | '\u{29D8}'..='\u{29DB}'
            | '\u{29FC}'
            | '\u{29FD}'
            | '\u{2E00}'..='\u{2E4F}'
            | '\u{3001}'..='\u{3003}'
            | '\u{3008}'..='\u{3011}'
            | '\u{3014}'..='\u{301F}'
            | '\u{3030}'
            | '\u{303D}'
            | '\u{FE10}'..='\u{FE19}'
            | '\u{FE30}'..='\u{FE52}'
            | '\u{FE54}'..='\u{FE61}'
            | '\u{FE63}'
            | '\u{FE68}'
            | '\u{FE6A}'
            | '\u{FE6B}'
            | '\u{FF01}'..='\u{FF03}'
            | '\u{FF05}'..='\u{FF0A}'
            | '\u{FF0C}'..='\u{FF0F}'
            | '\u{FF1A}'
            | '\u{FF1B}'
            | '\u{FF1F}'
            | '\u{FF20}'
            | '\u{FF3B}'..='\u{FF3D}'
            | '\u{FF3F}'
            | '\u{FF5B}'
            | '\u{FF5D}'
            | '\u{FF5F}'..='\u{FF65}'
    )
}

/// True for chars that become an Other token: controls, invisible format
/// chars (soft hyphen, ZWSP, ZWJ / ZWNJ outside a word, direction marks, word
/// joiner, BOM, tags), private use and noncharacters.
pub(crate) fn is_other(c: char) -> bool {
    c.is_control()
        || matches!(
            c,
            '\u{00AD}'
                | '\u{034F}'
                | '\u{061C}'
                | '\u{180E}'
                | '\u{200B}'..='\u{200F}'
                | '\u{202A}'..='\u{202E}'
                | '\u{2060}'..='\u{206F}'
                | '\u{E000}'..='\u{F8FF}'
                | '\u{FDD0}'..='\u{FDEF}'
                | '\u{FEFF}'
                | '\u{FFF9}'..='\u{FFFB}'
                | '\u{FFFE}'
                | '\u{FFFF}'
                | '\u{E0000}'..='\u{E007F}'
                | '\u{F0000}'..='\u{10FFFF}'
        )
}

/// True for chars that end a sentence with the `question` rule.
pub(crate) const fn is_question(c: char) -> bool {
    matches!(
        c,
        '?' | '!'
            | '\u{203C}'
            | '\u{2047}'
            | '\u{2048}'
            | '\u{2049}'
            | '\u{061F}'
            | '\u{FF01}'
            | '\u{FF1F}'
    )
}

/// True for chars that may continue a terminator run: `। ॥ ? ! . …` and the
/// other question / exclamation marks. `|` is added by the scanner when the
/// `pipe` rule is on.
pub(crate) const fn is_terminator_char(c: char) -> bool {
    matches!(c, DARI | DOUBLE_DARI | '.' | ELLIPSIS) || is_question(c)
}

/// True for closing quotes and brackets that always close (curly quotes,
/// guillemets, brackets). ASCII `"` and `'` are checked by the scanner: they
/// only close when no word follows them directly.
pub(crate) const fn is_closer(c: char) -> bool {
    matches!(
        c,
        ')' | ']'
            | '}'
            | '\u{2019}'
            | '\u{201D}'
            | '\u{00BB}'
            | '\u{203A}'
            | '\u{300D}'
            | '\u{300F}'
            | '\u{3009}'
            | '\u{300B}'
            | '\u{3011}'
            | '\u{3015}'
            | '\u{FF09}'
            | '\u{FF3D}'
            | '\u{FF5D}'
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn word_chars() {
        for c in [
            'a', 'Z', '7', 'ক', 'া', '\u{09CD}', '\u{09BC}', '\u{0981}', '\u{0983}', 'ৎ', '৫',
            '\u{FE0F}', 'é', 'ж',
        ] {
            assert!(is_word_char(c), "U+{:04X}", c as u32);
        }
        for c in [
            ' ', '.', '।', '৳', '৲', '৺', '\u{09FD}', '-', ZWJ, ZWNJ, '😀', '\u{200B}',
        ] {
            assert!(!is_word_char(c), "U+{:04X}", c as u32);
        }
    }

    #[test]
    fn digits_and_scripts() {
        assert!(is_digit('৭') && is_digit('7') && !is_digit('ক'));
        assert!(is_digit('৴') && is_digit('৹') && !is_digit('৳'));
        // The Bengali fast path agrees with the general tables on assigned chars.
        for c in ('\u{0980}'..='\u{09FF}').filter(|c| c.is_alphanumeric()) {
            assert!(is_word_char(c), "U+{:04X}", c as u32);
            assert_eq!(is_digit(c), c.is_numeric(), "U+{:04X}", c as u32);
        }
        assert!(script('ক') == Some(Script::Bengali));
        assert!(script('\u{09CD}') == Some(Script::Bengali));
        assert!(script('x') == Some(Script::Latin));
        assert!(script('৭').is_none() && script('7').is_none() && script('é').is_none());
    }

    #[test]
    fn punct_symbol_other() {
        for c in [
            '!', '"', '#', '%', '&', '\'', '(', ')', '*', ',', '-', '.', '/', ':', ';', '?', '@',
            '[', '\\', ']', '_', '{', '}', '|', '।', '॥', '“', '”', '‘', '’', '—', '–', '…', '«',
            '»', '¿', '\u{09FD}', '、', '！',
        ] {
            assert!(is_punct(c), "{c}");
        }
        for c in [
            '$', '+', '<', '=', '>', '^', '`', '~', '৳', '₹', '©', '°', 'a', '১',
        ] {
            assert!(!is_punct(c), "{c}");
        }
        for c in [
            '\u{0000}', '\u{0007}', '\u{200B}', ZWJ, '\u{FEFF}', '\u{E000}', '\u{00AD}',
        ] {
            assert!(is_other(c), "U+{:04X}", c as u32);
        }
        assert!(!is_other('a') && !is_other(' ') && !is_other('৳'));
    }

    #[test]
    fn terminators_and_closers() {
        for c in ['।', '॥', '?', '!', '.', '…', '‼', '？'] {
            assert!(is_terminator_char(c), "{c}");
        }
        assert!(!is_terminator_char('|') && !is_terminator_char(','));
        for c in [')', ']', '”', '’', '»'] {
            assert!(is_closer(c), "{c}");
        }
        assert!(!is_closer('"') && !is_closer('(') && !is_closer('“'));
        assert!(is_line_break('\n') && is_line_break('\u{2029}') && !is_line_break(' '));
    }
}
