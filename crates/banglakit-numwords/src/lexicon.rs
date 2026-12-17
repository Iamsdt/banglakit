//! Word lists the verbalizers match around numbers. All Bengali strings are
//! NFC (য় ড় ঢ় as base letter + nukta U+09BC); the scanner also matches the
//! composed letters U+09DF, U+09DC, U+09DD in the text.

use banglakit_core::Locale;

use crate::config::RupeeWord;

/// A Gregorian month: the spellings recognized in text, and the canonical
/// Bengali name used when the text has the English name.
pub(crate) struct Month {
    pub(crate) bengali: &'static [&'static str],
    pub(crate) english: &'static str,
    pub(crate) canonical: &'static str,
}

/// Gregorian months. Bengali spellings are kept as written; English names
/// (full names only: "May", "March" are too ambiguous as 3-letter abbreviations
/// would be) are replaced by the canonical Bengali name.
pub(crate) const MONTHS: [Month; 12] = [
    Month {
        bengali: &["জানুয়ারি", "জানুয়ারী"],
        english: "january",
        canonical: "জানুয়ারি",
    },
    Month {
        bengali: &["ফেব্রুয়ারি", "ফেব্রুয়ারী"],
        english: "february",
        canonical: "ফেব্রুয়ারি",
    },
    Month {
        bengali: &["মার্চ"],
        english: "march",
        canonical: "মার্চ",
    },
    Month {
        bengali: &["এপ্রিল"],
        english: "april",
        canonical: "এপ্রিল",
    },
    Month {
        bengali: &["মে"],
        english: "may",
        canonical: "মে",
    },
    Month {
        bengali: &["জুন"],
        english: "june",
        canonical: "জুন",
    },
    Month {
        bengali: &["জুলাই"],
        english: "july",
        canonical: "জুলাই",
    },
    Month {
        bengali: &["আগস্ট", "আগষ্ট", "অগাস্ট", "অগস্ট"],
        english: "august",
        canonical: "আগস্ট",
    },
    Month {
        bengali: &["সেপ্টেম্বর"],
        english: "september",
        canonical: "সেপ্টেম্বর",
    },
    Month {
        bengali: &["অক্টোবর"],
        english: "october",
        canonical: "অক্টোবর",
    },
    Month {
        bengali: &["নভেম্বর"],
        english: "november",
        canonical: "নভেম্বর",
    },
    Month {
        bengali: &["ডিসেম্বর"],
        english: "december",
        canonical: "ডিসেম্বর",
    },
];

/// Bengali calendar (বঙ্গাব্দ) months, for "day before month" dates
/// (১লা বৈশাখ, ২৫ বৈশাখ → পঁচিশে বৈশাখ).
pub(crate) const BENGALI_MONTHS: [&str; 15] = [
    "বৈশাখ",
    "জ্যৈষ্ঠ",
    "জৈষ্ঠ",
    "আষাঢ়",
    "শ্রাবণ",
    "ভাদ্র",
    "আশ্বিন",
    "কার্তিক",
    "কার্ত্তিক",
    "অগ্রহায়ণ",
    "পৌষ",
    "মাঘ",
    "ফাল্গুন",
    "ফাগুন",
    "চৈত্র",
];

/// Endings a Bengali month name may carry and still count as the month
/// (ডিসেম্বরে, ডিসেম্বরের, বৈশাখেই). Anything else glued on (মেয়ে) does not.
pub(crate) const MONTH_ENDINGS: [&str; 4] = ["\u{09C7}র", "\u{09C7}ই", "\u{09C7}", ""];

/// Words after a 4-digit number that make it a year (`১৯৭১ সালে`).
pub(crate) const YEAR_WORDS: [&str; 8] = [
    "সাল",
    "সন",
    "খ্রিস্টাব্দ",
    "খ্রিষ্টাব্দ",
    "খ্রি",
    "বঙ্গাব্দ",
    "হিজরি",
    "ইং",
];

/// Endings allowed after a year word (সালে, সালের, খ্রি.).
pub(crate) const YEAR_WORD_ENDINGS: [&str; 7] =
    ["\u{09C7}র", "\u{09C7}ই", "\u{09C7}", "টি", "টা", ".", ""];

/// Date-day suffixes written after the digits: ১লা, ২রা, ৪ঠা, ৫ই, ২১শে.
pub(crate) const DAY_SUFFIXES: [&str; 5] = ["লা", "রা", "ঠা", "শে", "ই"];

/// Ordinal suffixes written after the digits (CLDR `%digits-ordinal`:
/// ম য় র্থ ষ্ঠ তম). Longest first.
pub(crate) const ORDINAL_SUFFIXES: [&str; 5] = ["র্থ", "ষ্ঠ", "তম", "য়", "ম"];

/// English ordinal suffixes (1st, 2nd, 3rd, 4th), matched case-insensitively.
pub(crate) const ASCII_ORDINAL_SUFFIXES: [&str; 4] = ["st", "nd", "rd", "th"];

/// Classifiers glued to a number (৫টা, ১০টি, ৩জন). Longest first.
pub(crate) const CLASSIFIERS: [&str; 10] =
    ["খানা", "খানি", "গুলো", "গুলি", "জন", "টা", "টি", "টে", "টো", "গাছা"];

/// Scale words read after an amount (`৳৫ কোটি`): text form → spoken form.
pub(crate) const SCALE_WORDS: [(&str, &str); 13] = [
    ("হাজার", "হাজার"),
    ("লাখ", "লাখ"),
    ("লক্ষ", "লক্ষ"),
    ("কোটি", "কোটি"),
    ("মিলিয়ন", "মিলিয়ন"),
    ("বিলিয়ন", "বিলিয়ন"),
    ("ট্রিলিয়ন", "ট্রিলিয়ন"),
    ("thousand", "হাজার"),
    ("lakh", "লাখ"),
    ("crore", "কোটি"),
    ("million", "মিলিয়ন"),
    ("billion", "বিলিয়ন"),
    ("trillion", "ট্রিলিয়ন"),
];

/// Day-period words that may precede a time (রাত ১০:৩০); if present, the time
/// verbalizer adds none of its own.
pub(crate) const PERIOD_WORDS: [&str; 7] = ["সকাল", "দুপুর", "বিকেল", "বিকাল", "সন্ধ্যা", "রাত", "ভোর"];

/// am / pm markers after a time: (text, is pm). ASCII ones match
/// case-insensitively; Bengali ones (পূর্বাহ্ণ, অপরাহ্ণ, with the common ন and
/// short-u spellings) may carry an ending (অপরাহ্ণে).
pub(crate) const AM_PM: [(&str, bool); 14] = [
    ("পূর্বাহ্ণ", false),
    ("পূর্বাহ্ন", false),
    ("পুর্বাহ্ণ", false),
    ("পুর্বাহ্ন", false),
    ("অপরাহ্ণ", true),
    ("অপরাহ্ন", true),
    ("a.m.", false),
    ("p.m.", true),
    ("am", false),
    ("pm", true),
    ("এ.এম.", false),
    ("পি.এম.", true),
    ("এএম", false),
    ("পিএম", true),
];

/// The day period spoken before a time, by 24-hour clock hour.
pub(crate) fn period_word(hour24: u32) -> &'static str {
    match hour24 {
        4..=5 => "ভোর",
        6..=11 => "সকাল",
        12..=14 => "দুপুর",
        15..=17 => "বিকেল",
        18..=19 => "সন্ধ্যা",
        _ => "রাত",
    }
}

/// The clock-hour word for `hour12` (1–12): একটা, দুইটা … (bn-BD);
/// একটা, দুটো, তিনটে … (bn-IN, West Bengal forms).
pub(crate) fn hour_word(hour12: u32, locale: Locale) -> &'static str {
    const BD: [&str; 12] = [
        "একটা",
        "দুইটা",
        "তিনটা",
        "চারটা",
        "পাঁচটা",
        "ছয়টা",
        "সাতটা",
        "আটটা",
        "নয়টা",
        "দশটা",
        "এগারোটা",
        "বারোটা",
    ];
    const IN: [&str; 12] = [
        "একটা",
        "দুটো",
        "তিনটে",
        "চারটে",
        "পাঁচটা",
        "ছটা",
        "সাতটা",
        "আটটা",
        "নটা",
        "দশটা",
        "এগারোটা",
        "বারোটা",
    ];
    let table = match locale {
        Locale::BnIn => &IN,
        _ => &BD,
    };
    usize::try_from(hour12)
        .ok()
        .and_then(|h| h.checked_sub(1))
        .and_then(|i| table.get(i))
        .copied()
        .unwrap_or("বারোটা")
}

/// A currency the verbalizer knows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Currency {
    Taka,
    Rupee,
    Dollar,
    Euro,
    Pound,
}

impl Currency {
    /// (unit, sub-unit) words.
    pub(crate) fn words(self, rupee: RupeeWord) -> (&'static str, &'static str) {
        match self {
            Self::Taka => ("টাকা", "পয়সা"),
            Self::Rupee => (rupee.word(), "পয়সা"),
            Self::Dollar => ("ডলার", "সেন্ট"),
            Self::Euro => ("ইউরো", "সেন্ট"),
            Self::Pound => ("পাউন্ড", "পেনি"),
        }
    }
}

/// Currency marks written before an amount (`৳৫০০`, `Tk 500`, `Rs. 50`).
/// ASCII ones must start a word. Longest first where one is a prefix of another.
pub(crate) const CURRENCY_PREFIXES: [(&str, Currency); 16] = [
    ("৳", Currency::Taka),
    ("Tk.", Currency::Taka),
    ("Tk", Currency::Taka),
    ("TK", Currency::Taka),
    ("BDT", Currency::Taka),
    ("₹", Currency::Rupee),
    ("Rs.", Currency::Rupee),
    ("Rs", Currency::Rupee),
    ("INR", Currency::Rupee),
    ("US$", Currency::Dollar),
    ("$", Currency::Dollar),
    ("USD", Currency::Dollar),
    ("€", Currency::Euro),
    ("EUR", Currency::Euro),
    ("£", Currency::Pound),
    ("GBP", Currency::Pound),
];

/// Currency marks written after an amount (`৫০০৳`, `500 Tk`, `১২.৫০ টাকা`).
/// For Bengali words the word is kept as written (and may be inflected:
/// টাকার, টাকায়); ASCII ones must end a word.
pub(crate) const CURRENCY_SUFFIXES: [(&str, Currency); 15] = [
    ("৳", Currency::Taka),
    ("Tk", Currency::Taka),
    ("TK", Currency::Taka),
    ("BDT", Currency::Taka),
    ("টাকা", Currency::Taka),
    ("₹", Currency::Rupee),
    ("INR", Currency::Rupee),
    ("রুপি", Currency::Rupee),
    ("রুপী", Currency::Rupee),
    ("USD", Currency::Dollar),
    ("ডলার", Currency::Dollar),
    ("EUR", Currency::Euro),
    ("ইউরো", Currency::Euro),
    ("GBP", Currency::Pound),
    ("পাউন্ড", Currency::Pound),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hour_words_by_locale() {
        assert_eq!(hour_word(2, Locale::BnBd), "দুইটা");
        assert_eq!(hour_word(2, Locale::BnIn), "দুটো");
        assert_eq!(hour_word(12, Locale::BnIn), "বারোটা");
        assert_eq!(hour_word(0, Locale::BnBd), "বারোটা");
    }

    #[test]
    fn periods_cover_the_day() {
        let got: Vec<&str> = (0..24).map(period_word).collect();
        assert_eq!(got[0], "রাত");
        assert_eq!(got[5], "ভোর");
        assert_eq!(got[10], "সকাল");
        assert_eq!(got[13], "দুপুর");
        assert_eq!(got[16], "বিকেল");
        assert_eq!(got[19], "সন্ধ্যা");
        assert_eq!(got[22], "রাত");
    }

    #[test]
    fn lexicon_strings_are_nfc_and_nonempty() {
        // No composed nukta letters: the scanner decomposes text before comparing.
        let all = MONTHS
            .iter()
            .flat_map(|m| m.bengali.iter().copied().chain([m.canonical]))
            .chain(BENGALI_MONTHS)
            .chain(YEAR_WORDS)
            .chain(CLASSIFIERS)
            .chain(ORDINAL_SUFFIXES)
            .chain(PERIOD_WORDS);
        for w in all {
            assert_ne!(w, "");
            assert!(!w.contains(['\u{09DC}', '\u{09DD}', '\u{09DF}']), "{w}");
        }
    }
}
