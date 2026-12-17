//! `zero_width` rule: removes stray zero-width characters and keeps meaningful ZWJ/ZWNJ.

use std::borrow::Cow;

use unicode_normalization::char::is_combining_mark;

use crate::chars::{
    ZWJ, ZWNJ, is_bengali_extended, is_bengali_letter_or_sign, is_emoji_modifier, is_emoji_part,
    is_extended_pictographic, is_variation_selector,
};
use crate::config::Form;
use crate::rule::{Context, Rule, RuleId};
use crate::unicode::FormRule;

/// Invisible characters that are always deleted: ZERO WIDTH SPACE, ZERO WIDTH
/// NO-BREAK SPACE (BOM), WORD JOINER, SOFT HYPHEN.
const fn is_removable(c: char) -> bool {
    matches!(c, '\u{200B}' | '\u{FEFF}' | '\u{2060}' | '\u{00AD}')
}

const fn is_joiner(c: char) -> bool {
    matches!(c, ZWJ | ZWNJ)
}

/// True if `text` has any character this rule may delete.
fn has_candidate(text: &str) -> bool {
    text.chars().any(|c| is_removable(c) || is_joiner(c))
}

/// True for code points that may follow an emoji base before a ZWJ: VS15/VS16,
/// skin tone modifiers and tag characters.
fn is_emoji_trailer(c: char) -> bool {
    is_variation_selector(c) || is_emoji_modifier(c) || matches!(c, '\u{E0020}'..='\u{E007F}')
}

/// True for a letter or combining mark of a script other than Bengali, that is
/// not part of an emoji (VS16, keycap mark and pictographs such as U+24C2 are
/// excluded). Joiners after such a char belong to that script (Persian ZWNJ,
/// Malayalam chillu ZWJ, Latin ligature control) and are left alone.
fn is_foreign_letter_or_mark(c: char) -> bool {
    (c.is_alphabetic() || is_combining_mark(c))
        && !is_bengali_extended(c)
        && !is_emoji_part(c)
        && !is_emoji_trailer(c)
}

/// Decides whether `joiner` between the visible chars `before` (everything up to
/// it, invisibles already removed) and `next` does a job in Bengali or emoji text.
fn keeps(joiner: char, before: &[char], next: Option<char>) -> bool {
    let (Some(&prev), Some(next)) = (before.last(), next) else {
        return false;
    };
    // (a) Bengali: Bengali letter or sign (incl. U+1CF5/U+1CF6) before, Bengali
    // letter or sign after. A Bengali digit, currency sign or other symbol before
    // the joiner is not enough: nothing shapes across it, and Digits may later
    // turn it into ASCII.
    if (is_bengali_letter_or_sign(prev) || matches!(prev, '\u{1CF5}' | '\u{1CF6}'))
        && is_bengali_letter_or_sign(next)
    {
        return true;
    }
    // (b) emoji ZWJ sequence: skip VS16 / skin tone / tags back to the base.
    // Both sides must be Extended_Pictographic, exactly as UAX #29 GB11 joins
    // them, so the ZWJ ends up inside the cluster the emoji rule replaces.
    // Regional indicators (flags) never join a ZWJ sequence.
    joiner == ZWJ
        && is_extended_pictographic(next)
        && before
            .iter()
            .rev()
            .find(|&&c| !is_emoji_trailer(c))
            .is_some_and(|&c| is_extended_pictographic(c))
}

/// Removes zero-width space, BOM, word joiner and soft hyphen, and drops ZWJ/ZWNJ unless they join Bengali letters or an emoji sequence or follow a letter of another script.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ZeroWidthRule;

impl ZeroWidthRule {
    /// The rule (it has no options).
    pub const fn new() -> Self {
        Self
    }
}

impl Rule for ZeroWidthRule {
    fn id(&self) -> RuleId {
        RuleId::ZeroWidth
    }

    fn description(&self) -> &'static str {
        "Removes zero-width space, BOM, word joiner and soft hyphen, and drops ZWJ/ZWNJ unless they join Bengali letters or an emoji sequence or follow a letter of another script."
    }

    fn apply<'a>(&self, text: &'a str, ctx: &Context) -> Cow<'a, str> {
        if !has_candidate(text) {
            return Cow::Borrowed(text);
        }
        // Joiner decisions look at the text with the removable invisibles gone,
        // so `"ক্\u{200B}\u{200C}ষ"` keeps its ZWNJ.
        let chars: Vec<char> = text.chars().filter(|&c| !is_removable(c)).collect();
        let mut changed = chars.len() != text.chars().count();
        let mut out: Vec<char> = Vec::with_capacity(chars.len());
        let mut i = 0;
        while let Some(&c) = chars.get(i) {
            if !is_joiner(c) {
                out.push(c);
                i += 1;
                continue;
            }
            // A run of joiners shares the same visible neighbours.
            let end = chars[i..]
                .iter()
                .position(|&c| !is_joiner(c))
                .map_or(chars.len(), |p| i + p);
            // Foreign text (Persian, Malayalam, Latin, ...) is never changed:
            // the library only rewrites Bengali and emoji joiners.
            if out.last().is_some_and(|&p| is_foreign_letter_or_mark(p)) {
                out.extend(&chars[i..end]);
                i = end;
                continue;
            }
            let next = chars.get(end).copied();
            let before = out.len();
            for &j in &chars[i..end] {
                let dup = out.len() > before && out.last() == Some(&j);
                if !dup && keeps(j, &out[..before], next) {
                    out.push(j);
                } else {
                    changed = true;
                }
            }
            i = end;
        }
        if !changed {
            return Cow::Borrowed(text);
        }
        let out: String = out.into_iter().collect();
        Cow::Owned(keep_nfc(text, out, *ctx))
    }
}

/// Deleting an invisible char can join two runs of combining marks, or a base
/// and a mark, that NFC would reorder or compose (`"\u{09CD}\u{200D}\u{093C}"`
/// becomes `"\u{09CD}\u{093C}"`, whose NFC is `"\u{093C}\u{09CD}"`). Then a
/// second `clean` (Form runs first) would change the text again. So if the input
/// was in NFC (as Form leaves it, nukta letters aside), the output is put back
/// into NFC; only the joins can differ. Text that was not NFC (Form disabled)
/// is left as it is. NFKC input stays NFKC: composing NFKC pieces never creates
/// a compatibility character.
fn keep_nfc(input: &str, out: String, ctx: Context) -> String {
    let nfc = FormRule::new(Form::Nfc);
    if matches!(nfc.apply(input, &ctx), Cow::Owned(_)) {
        return out;
    }
    match nfc.apply(&out, &ctx) {
        Cow::Owned(fixed) => fixed,
        Cow::Borrowed(_) => out,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn id_and_description() {
        let rule = ZeroWidthRule::new();
        assert_eq!(rule.id(), RuleId::ZeroWidth);
        assert!(rule.description().ends_with('.'));
    }

    fn run(text: &str) -> Cow<'_, str> {
        ZeroWidthRule::new().apply(text, &Context::default())
    }

    /// Checks `input -> expected`, that a second pass changes nothing, and that
    /// an unchanged result is borrowed.
    fn check(input: &str, expected: &str) {
        let out = run(input);
        assert_eq!(out, expected, "input {input:?}");
        assert_eq!(
            matches!(out, Cow::Borrowed(_)),
            input == expected,
            "Cow::Borrowed iff unchanged, input {input:?}"
        );
        let again = run(&out);
        assert!(
            matches!(again, Cow::Borrowed(_)),
            "not idempotent: {input:?} -> {out:?} -> {again:?}"
        );
    }

    fn unchanged(input: &str) {
        check(input, input);
    }

    #[test]
    fn removes_zero_width_space() {
        check("বাং\u{200B}লা", "বাংলা");
    }

    #[test]
    fn removes_bom_word_joiner_soft_hyphen() {
        check("\u{FEFF}বাংলা", "বাংলা");
        check("বাং\u{2060}লা", "বাংলা");
        check("বাং\u{00AD}লা", "বাংলা");
        check("ab\u{00AD}c\u{200B}\u{FEFF}\u{2060}d", "abcd");
        check("\u{200B}", "");
        check("\u{200B}\u{FEFF}\u{2060}\u{00AD}", "");
    }

    #[test]
    fn keeps_ra_zwj_ya_phalaa() {
        unchanged("\u{09B0}\u{200D}\u{09CD}\u{09AF}");
        unchanged("\u{09B0}\u{200D}\u{09CD}\u{09AF}\u{09BE}\u{09AC}");
    }

    #[test]
    fn keeps_ra_zwnj_ya_phalaa() {
        unchanged("\u{09B0}\u{200C}\u{09CD}\u{09AF}");
    }

    #[test]
    fn keeps_zwnj_after_hasanta() {
        unchanged("\u{0995}\u{09CD}\u{200C}\u{09B7}");
    }

    #[test]
    fn removes_stray_zwj_after_space() {
        check(" \u{200D}ক", " ক");
        check(" \u{200C}ক", " ক");
    }

    #[test]
    fn removes_stray_joiners_at_ends() {
        check("\u{200D}ক", "ক");
        check("ক\u{200D}", "ক");
        check("ক\u{09CD}\u{200C}", "ক\u{09CD}");
        check("\u{200D}", "");
        check("\u{200C}\u{200D}", "");
        check("ক\u{200D} খ", "ক খ");
    }

    #[test]
    fn leaves_joiner_in_latin() {
        // ZWNJ after a Latin letter controls ligatures (German "Auf\u{200C}lage").
        unchanged("abc\u{200D}def");
        unchanged("Auf\u{200C}lage");
    }

    #[test]
    fn leaves_persian_zwnj() {
        unchanged("\u{0645}\u{06CC}\u{200C}\u{062E}\u{0648}\u{0627}\u{0647}\u{0645}"); // می‌خواهم
        unchanged("\u{0645}\u{06CC}\u{200C}\u{200C} x"); // foreign runs stay byte for byte
    }

    #[test]
    fn leaves_malayalam_chillu_zwj() {
        unchanged("\u{0D28}\u{0D4D}\u{200D} "); // ന്‍ (old chillu n), word-final
        unchanged("\u{0D28}\u{0D4D}\u{200D}");
    }

    #[test]
    fn deleting_a_joiner_keeps_nfc_text_nfc() {
        // Regression (proptest): hasanta (ccc 9) + ZWJ + Devanagari nukta (ccc 7).
        // Without the ZWJ the marks must be in canonical order, or Form reorders
        // them on a second pass.
        check("\u{09CD}\u{200D}\u{093C}", "\u{093C}\u{09CD}");
        check("e\u{200B}\u{0301}", "\u{00E9}");
        // Non-NFC input (Form disabled): only the invisible goes.
        check("e\u{0301}\u{200B}x", "e\u{0301}x");
    }

    #[test]
    fn removes_joiner_after_bengali_digit() {
        // Regression (proptest): kept after ০, Digits made it 0, then a second
        // pass removed it.
        check("\u{09E6}\u{200C}\u{0985}", "\u{09E6}\u{0985}");
        check("\u{09F3}\u{200D}\u{0995}", "\u{09F3}\u{0995}"); // ৳
    }

    #[test]
    fn removes_joiner_after_punctuation_or_digit() {
        check("\u{0964}\u{200D}\u{0915}", "\u{0964}\u{0915}"); // danda
        check("a,\u{200C}b", "a,b");
        check("1\u{200D}a", "1a");
        check("\u{0966}\u{200D}\u{0915}", "\u{0966}\u{0915}"); // Devanagari digit
    }

    #[test]
    fn collapses_duplicate_joiners() {
        check("ক\u{09CD}\u{200C}\u{200C}ষ", "ক\u{09CD}\u{200C}ষ");
        check(
            "\u{09B0}\u{200D}\u{200D}\u{200D}\u{09CD}\u{09AF}",
            "\u{09B0}\u{200D}\u{09CD}\u{09AF}",
        );
        check(
            "\u{1F468}\u{200D}\u{200D}\u{1F469}",
            "\u{1F468}\u{200D}\u{1F469}",
        );
    }

    #[test]
    fn keeps_mixed_joiner_run_between_bengali() {
        unchanged("ক\u{09CD}\u{200D}\u{200C}ষ");
    }

    #[test]
    fn joiner_context_ignores_removed_invisibles() {
        check("ক\u{09CD}\u{200B}\u{200C}ষ", "ক\u{09CD}\u{200C}ষ");
        check("ক\u{09CD}\u{200C}\u{200B}ষ", "ক\u{09CD}\u{200C}ষ");
        check("ক\u{09CD}\u{200C}\u{200B}\u{200C}ষ", "ক\u{09CD}\u{200C}ষ");
        check(" \u{200B}\u{200D}ক", " ক");
        check(
            "\u{1F468}\u{FEFF}\u{200D}\u{1F469}",
            "\u{1F468}\u{200D}\u{1F469}",
        );
    }

    #[test]
    fn keeps_zwnj_after_jihvamuliya_upadhmaniya() {
        unchanged("\u{1CF5}\u{200C}\u{0995}");
        unchanged("\u{1CF6}\u{200C}\u{09AA}");
    }

    #[test]
    fn keeps_devanagari_zwj() {
        unchanged("\u{0915}\u{094D}\u{200D}\u{0937}");
        unchanged("\u{0915}\u{094D}\u{200C}\u{0937}");
    }

    #[test]
    fn removes_joiner_between_different_scripts() {
        // After Devanagari the joiner belongs to Devanagari text: untouched.
        unchanged("\u{0915}\u{094D}\u{200D}\u{0995}");
        check(
            "\u{0995}\u{09CD}\u{200D}\u{0915}",
            "\u{0995}\u{09CD}\u{0915}",
        );
        check("\u{0995}\u{200D}a", "\u{0995}a");
        check("\u{0995}\u{200D}\u{09E7}", "\u{0995}\u{09E7}"); // digit after
        check("\u{0995}\u{200C}\u{0964}", "\u{0995}\u{0964}"); // dari after
    }

    #[test]
    fn keeps_other_indic_zwnj() {
        // Tamil and Malayalam use joiners too (same block on both sides).
        unchanged("\u{0B95}\u{0BCD}\u{200C}\u{0BB7}");
        unchanged("\u{0D28}\u{0D4D}\u{200D}\u{0D2E}");
    }

    #[test]
    fn keeps_emoji_zwj_sequence() {
        unchanged("👨\u{200D}👩\u{200D}👧");
    }

    #[test]
    fn keeps_emoji_zwj_after_vs16_or_skin_tone() {
        unchanged("\u{2764}\u{FE0F}\u{200D}\u{1F525}"); // ❤️‍🔥
        unchanged("\u{1F3F3}\u{FE0F}\u{200D}\u{1F308}"); // 🏳️‍🌈
        unchanged("\u{1F469}\u{1F3FD}\u{200D}\u{1F4BB}"); // 👩🏽‍💻
        unchanged("\u{1F3F3}\u{FE0F}\u{200D}\u{26A7}\u{FE0F}"); // 🏳️‍⚧️
        unchanged("আমি \u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467} ভালো");
    }

    #[test]
    fn removes_zwj_next_to_a_flag() {
        // Regression (proptest): "©\u{200D}🇧🇩" kept the ZWJ (RI counted as emoji),
        // but grapheme rules do not join it, so Emoji replaced only the flag and a
        // second pass removed the ZWJ.
        check(
            "\u{00A9}\u{200D}\u{1F1E7}\u{1F1E9}",
            "\u{00A9}\u{1F1E7}\u{1F1E9}",
        );
        check(
            "\u{1F1E7}\u{1F1E9}\u{200D}\u{1F44D}",
            "\u{1F1E7}\u{1F1E9}\u{1F44D}",
        );
    }

    #[test]
    fn removes_zwj_around_single_emoji() {
        check("\u{1F44D}\u{200D}", "\u{1F44D}");
        check("\u{1F44D}\u{200D}a", "\u{1F44D}a");
        check("ক\u{200D}\u{1F44D}", "ক\u{1F44D}");
        check("\u{1F44D}\u{200C}\u{1F44D}", "\u{1F44D}\u{1F44D}");
    }

    #[test]
    fn clean_text_is_borrowed() {
        for s in ["", "বাংলা", "hello world", "\u{FE0F}", "\u{1F44D}"] {
            assert!(matches!(run(s), Cow::Borrowed(_)), "{s:?}");
        }
    }

    #[test]
    fn never_panics_on_odd_input() {
        for s in [
            "\u{200D}\u{200C}\u{200D}\u{200C}",
            "\u{FE0F}\u{200D}\u{1F525}",
            "\u{1F3FD}\u{200D}\u{1F4BB}",
            "\u{E0062}\u{200D}\u{1F4BB}",
            "\u{09CD}\u{200C}",
            "\u{200C}\u{09CD}",
        ] {
            let out = run(s);
            assert_eq!(run(&out), out, "{s:?}");
        }
    }
}
