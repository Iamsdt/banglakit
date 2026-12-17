//! Built-in abbreviations, initials and the sentence-final particle stop list.
//!
//! The list is our own compilation of abbreviations written with a final `.`
//! in Bengali news and official text (titles, honorifics, military ranks,
//! company forms, dates and references, units, the Bengali names of Latin
//! letters), checked against the first 20 MB of CC-100 Bengali; see
//! `docs/tokenize.md` for each group and the counts. No list was copied from
//! another project.

use banglakit_core::Locale;
use unicode_segmentation::UnicodeSegmentation;

/// Built-in abbreviations without their dot. Bengali entries are matched
/// exactly; ASCII entries exactly or in all capitals (`DR.`).
static ABBREVIATIONS: &[&str] = &[
    // Titles and name parts.
    "ডা",    // ডাক্তার
    "ড",    // ডক্টর
    "প্রফে", // প্রফেসর
    "প্রফ",  // প্রফেসর
    "প্রো",  // প্রফেসর
    "অধ্যা",  // অধ্যাপক
    "অধ্য",  // অধ্যক্ষ / অধ্যাপক
    "মো",   // মোহাম্মদ
    "মোহা",  // মোহাম্মদ
    "মু",    // মুহাম্মদ
    "মুহা",   // মুহাম্মদ
    "মোসা",  // মোসাম্মৎ
    "মোছা",  // মোছাম্মৎ
    "মি",   // মিস্টার (also মিটার)
    "সৈ",   // সৈয়দ
    "ইঞ্জি", // ইঞ্জিনিয়ার
    "ইঞ্জ",  // ইঞ্জিনিয়ার
    "অ্যাড",  // অ্যাডভোকেট
    "অ্যাডভ", // অ্যাডভোকেট
    "এড",   // এডভোকেট
    "ব্যারি", // ব্যারিস্টার
    // Islamic honorifics, usually in brackets: (সা.) (রা.) (আ.) (রহ.)
    "সা",
    "রা",
    "আ",
    "রহ",
    // Military and police ranks.
    "লে",    // লেফটেন্যান্ট
    "লেফ",   // লেফটেন্যান্ট
    "মে",    // মেজর
    "মেজ",   // মেজর
    "জে",    // জেনারেল
    "জেনা",   // জেনারেল
    "ক্যা",    // ক্যাপ্টেন
    "ক্যাপ্ট",  // ক্যাপ্টেন
    "কর্নে",  // কর্নেল
    "ব্রি",   // ব্রিগেডিয়ার
    "ব্রিগে", // ব্রিগেডিয়ার
    "কমা",    // কমান্ডার
    "স্কো",   // স্কোয়াড্রন
    "অব",    // অবসরপ্রাপ্ত, as in (অব.)
    // Company forms.
    "লি",  // লিমিটেড (also লিটার)
    "প্রা",  // প্রাইভেট
    "কোং", // কোম্পানি
    "কো",  // কোম্পানি
    // Dates, eras and references.
    "খ্রি",   // খ্রিস্টাব্দ
    "খ্রিস্টা", // খ্রিস্টাব্দ
    "খ্রিষ্টা", // খ্রিষ্টাব্দ
    "খৃ",     // খৃস্টাব্দ
    "খৃষ্টা",   // খৃষ্টাব্দ
    "বঙ্গা",   // বঙ্গাব্দ
    "হি",    // হিজরি
    "ইং",    // ইংরেজি (date)
    "বাং",    // বাংলা (date)
    "তাং",    // তারিখ
    "পৃ",     // পৃষ্ঠা
    "সং",    // সংখ্যা / সংস্করণ
    "অনু",    // অনুচ্ছেদ / অনুবাদ
    "দ্র",    // দ্রষ্টব্য (বি.দ্র.)
    "নং",    // নম্বর
    "ক্র",    // ক্রমিক
    "সম্পা",   // সম্পাদক
    "পূ",     // পূর্ব (খ্রি.পূ.)
    // Units.
    "গ্রা", // গ্রাম
    // Bengali names of Latin letters that are not ordinary words.
    "এফ",
    "এইচ",
    "এম",
    "এন",
    "কিউ",
    "ডব্লিউ",
    "এক্স",
    "জেড",
    // English.
    "Mr",
    "Mrs",
    "Ms",
    "Dr",
    "Prof",
    "Sr",
    "Jr",
    "St",
    "Mt",
    "vs",
    "etc",
    "al",
    "Inc",
    "Ltd",
    "Co",
    "Corp",
    "No",
    "Nos",
    "Vol",
    "pp",
    "Fig",
    "Jan",
    "Feb",
    "Mar",
    "Apr",
    "Jun",
    "Jul",
    "Aug",
    "Sep",
    "Sept",
    "Oct",
    "Nov",
    "Dec",
    "Dept",
    "Govt",
    "Gen",
    "Col",
    "Lt",
    "Capt",
    "Maj",
    "Sgt",
    "Rev",
    "Hon",
    "Adv",
    "Engr",
    "approx",
    "Md",
    "Mst",
    "Mohd",
];

/// Single-grapheme Bengali words that often end a sentence; `.` after them is
/// a full stop, not an initial.
static PARTICLES: &[&str] = &[
    "না",
    "তো",
    "কি",
    "কী",
    "যে",
    "সে",
    "গো",
    "রে",
    "হে",
    "তা",
    "নি",
    "ও",
    "বা",
    "ছি",
    "যা",
    "খা",
    "নে",
    "দে",
    "হাঁ",
    "হ্যাঁ",
];

/// The built-in abbreviations (without the final dot) for `locale`.
///
/// Both locales share one list today. Bengali entries match exactly; ASCII
/// entries match exactly or in all capitals. Add your own with
/// [`Config::abbreviations`](crate::Config::abbreviations).
///
/// ```
/// use banglakit_tokenize::{Locale, abbreviations};
///
/// assert!(abbreviations(Locale::BnBd).contains(&"ডা"));
/// assert_eq!(abbreviations(Locale::BnBd), abbreviations(Locale::BnIn));
/// ```
pub fn abbreviations(locale: Locale) -> &'static [&'static str] {
    let _ = locale;
    ABBREVIATIONS
}

fn matches(entry: &str, word: &str) -> bool {
    let entry = entry.strip_suffix('.').unwrap_or(entry);
    entry == word
        || (entry.is_ascii()
            && word.len() > 1
            && word.bytes().all(|b| b.is_ascii_uppercase())
            && entry.eq_ignore_ascii_case(word))
}

/// True if `word` (without its dot) is a built-in or an `extra` abbreviation.
pub(crate) fn is_abbreviation(word: &str, extra: &[String]) -> bool {
    !word.is_empty()
        && (ABBREVIATIONS.iter().any(|e| matches(e, word))
            || extra.iter().any(|e| matches(e, word)))
}

/// True if `word` + `.` is an initial: one ASCII capital (`J`), or one
/// grapheme cluster with a letter that is not a sentence-final particle
/// (`এ`, `কে`). With `glued` (the char before `word` is a `.`), also a
/// Bengali word of up to 3 grapheme clusters (`বি.এ`, `পি.এইচ.ডি`), one ASCII
/// letter (`e.g`, `p.m`) or up to 3 ASCII capitals (`U.S.A`); lowercase ASCII
/// words (`example.com`) are not initials.
pub(crate) fn is_initial(word: &str, glued: bool) -> bool {
    if !word.chars().next().is_some_and(char::is_alphabetic) {
        return false;
    }
    let count = word.graphemes(true).take(4).count();
    if word.is_ascii() {
        let upper = word.bytes().all(|b| b.is_ascii_uppercase());
        return count == 1 && (upper || glued) || glued && upper && count <= 3;
    }
    if glued && count <= 3 {
        return true;
    }
    count == 1 && !PARTICLES.contains(&word)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list_has_no_duplicates_or_dots() {
        let mut seen = std::collections::HashSet::new();
        for a in ABBREVIATIONS {
            assert!(seen.insert(*a), "duplicate {a}");
            assert!(!a.contains('.') && !a.is_empty() && !a.contains(' '), "{a}");
        }
        for p in PARTICLES {
            assert!(!ABBREVIATIONS.contains(p), "{p} is both");
            assert_eq!(p.graphemes(true).count(), 1, "{p}");
        }
    }

    #[test]
    fn abbreviation_lookup() {
        assert!(is_abbreviation("ডা", &[]));
        assert!(is_abbreviation("Dr", &[]));
        assert!(is_abbreviation("DR", &[]));
        assert!(!is_abbreviation("dr", &[]));
        assert!(!is_abbreviation("no", &[]));
        assert!(is_abbreviation("No", &[]));
        assert!(!is_abbreviation("সহ", &[]));
        assert!(is_abbreviation("সহ", &["সহ".to_owned()]));
        assert!(
            is_abbreviation("সহ", &["সহ.".to_owned()]),
            "a trailing dot is ignored"
        );
        assert!(!is_abbreviation("", &[String::new()]));
    }

    #[test]
    fn initials() {
        assert!(is_initial("এ", false));
        assert!(is_initial("কে", false));
        assert!(is_initial("J", false));
        assert!(!is_initial("j", false));
        assert!(!is_initial("না", false));
        assert!(!is_initial("তো", false));
        assert!(!is_initial("যাও", false));
        assert!(is_initial("এইচ", true));
        assert!(is_initial("m", true));
        assert!(!is_initial("ভালোবাসা", true));
        assert!(!is_initial("", true));
        assert!(!is_initial("১", false), "digits are not initials");
        assert!(!is_initial("com", true));
        assert!(is_initial("USA", true));
        assert!(!is_initial("USA", false));
    }

    #[test]
    fn locales_share_the_list() {
        assert_eq!(abbreviations(Locale::BnBd), abbreviations(Locale::BnIn));
        assert!(abbreviations(Locale::BnIn).contains(&"মো"));
    }
}
