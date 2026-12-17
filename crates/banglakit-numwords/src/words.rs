//! The 0–99 word table, locale variants and the number [`Options`].
//!
//! Primary source: Unicode CLDR RBNF `common/rbnf/bn.xml` (`%spellout-cardinal`),
//! Unicode License v3 (see `THIRD_PARTY_NOTICES.md`). Cross-checked against
//! Wiktionary's Bengali number list; the differences and our choices are listed
//! in `docs/numwords.md`.

use std::fmt;
use std::str::FromStr;

use banglakit_core::{Error, Locale};

/// Defines a fieldless option enum with `as_str`, `word`, `Display` and `FromStr`.
/// `FromStr` accepts the ASCII keyword (case-insensitive, trimmed) or the Bengali word.
macro_rules! option_enum {
    (
        $(#[$meta:meta])*
        $name:ident, option = $opt:literal,
        { $( $(#[$vmeta:meta])* $variant:ident => $s:literal, $word:literal ),+ $(,)? }
    ) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        #[non_exhaustive]
        pub enum $name {
            $(
                $(#[$vmeta])*
                #[doc = concat!("String form: `\"", $s, "\"` or `\"", $word, "\"`.")]
                $variant,
            )+
        }

        impl $name {
            /// The ASCII keyword used by `Display`, `FromStr` and the Python API.
            pub const fn as_str(self) -> &'static str {
                match self {
                    $( Self::$variant => $s, )+
                }
            }

            /// The Bengali text this choice produces.
            pub const fn word(self) -> &'static str {
                match self {
                    $( Self::$variant => $word, )+
                }
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.pad(self.as_str())
            }
        }

        impl FromStr for $name {
            type Err = Error;

            #[doc = concat!(
                "Parses the ASCII keyword (case-insensitive, trimmed) or the Bengali word.\n\n",
                "# Errors\n\n",
                "[`Error::UnknownOption`] with name `\"", $opt, "\"` for any other value."
            )]
            fn from_str(s: &str) -> Result<Self, Error> {
                let k = s.trim();
                $(
                    if k.eq_ignore_ascii_case($s) || k == $word {
                        return Ok(Self::$variant);
                    }
                )+
                Err(Error::UnknownOption { name: $opt.to_owned(), value: s.to_owned() })
            }
        }
    };
}
pub(crate) use option_enum;

option_enum! {
    /// The word for 1,00,000 (10^5).
    LakhWord, option = "lakh", {
        /// লাখ: the spoken form; default for `bn-BD`.
        Lakh => "lakh", "লাখ",
        /// লক্ষ: the formal form; default for `bn-IN`.
        Lakkho => "lakkho", "লক্ষ",
    }
}

option_enum! {
    /// The word for 20.
    TwentyWord, option = "twenty", {
        /// বিশ: default for `bn-BD`.
        Bish => "bish", "বিশ",
        /// কুড়ি: default for `bn-IN` (and CLDR's choice).
        Kuri => "kuri", "কুড়ি",
    }
}

option_enum! {
    /// The word read before a negative number.
    NegativeWord, option = "negative", {
        /// মাইনাস: the spoken form (temperatures, scores); default for both locales.
        Minus => "minus", "মাইনাস",
        /// ঋণ: CLDR's form.
        Rin => "rin", "ঋণ",
    }
}

/// Options of the number functions. `None` means the locale's default.
///
/// ```
/// use banglakit_numwords::{to_words, LakhWord, Locale, Options};
///
/// let mut o = Options::default();
/// o.lakh = Some(LakhWord::Lakkho);
/// assert_eq!(to_words(200_000, Locale::BnBd, &o), "দুই লক্ষ");
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Options {
    /// Word for 10^5: `bn-BD` লাখ, `bn-IN` লক্ষ.
    pub lakh: Option<LakhWord>,
    /// Word for 20: `bn-BD` বিশ, `bn-IN` কুড়ি.
    pub twenty: Option<TwentyWord>,
    /// Word before negative numbers: মাইনাস in both locales.
    pub negative: Option<NegativeWord>,
}

impl Options {
    /// Sets one option from strings: `lakh`, `twenty` or `negative`.
    ///
    /// # Errors
    ///
    /// [`Error::UnknownOption`] if the name is unknown or the value invalid.
    /// The options are unchanged on error.
    pub fn set_option(&mut self, name: &str, value: &str) -> Result<(), Error> {
        let err = || Error::UnknownOption {
            name: name.to_owned(),
            value: value.to_owned(),
        };
        match name {
            "lakh" => self.lakh = Some(value.parse().map_err(|_| err())?),
            "twenty" => self.twenty = Some(value.parse().map_err(|_| err())?),
            "negative" => self.negative = Some(value.parse().map_err(|_| err())?),
            _ => return Err(err()),
        }
        Ok(())
    }

    /// The lakh word for `locale` after applying the option.
    pub(crate) fn lakh_word(self, locale: Locale) -> &'static str {
        self.lakh
            .unwrap_or(match locale {
                Locale::BnIn => LakhWord::Lakkho,
                _ => LakhWord::Lakh,
            })
            .word()
    }

    pub(crate) fn negative_word(self) -> &'static str {
        self.negative.unwrap_or(NegativeWord::Minus).word()
    }

    fn twenty_word(self, locale: Locale) -> &'static str {
        self.twenty
            .unwrap_or(match locale {
                Locale::BnIn => TwentyWord::Kuri,
                _ => TwentyWord::Bish,
            })
            .word()
    }
}

/// 0–99 as in CLDR `bn.xml` `%spellout-cardinal`, except:
/// 20 (chosen by [`TwentyWord`]), 88 (অষ্টাশি, CLDR অষ্টআশি) and the `bn-IN`
/// spellings of 14 and 52 (see [`below_100`]).
const BELOW_100: [&str; 100] = [
    "শূন্য",
    "এক",
    "দুই",
    "তিন",
    "চার",
    "পাঁচ",
    "ছয়",
    "সাত",
    "আট",
    "নয়",
    "দশ",
    "এগারো",
    "বারো",
    "তেরো",
    "চৌদ্দ",
    "পনেরো",
    "ষোলো",
    "সতেরো",
    "আঠারো",
    "উনিশ",
    "বিশ",
    "একুশ",
    "বাইশ",
    "তেইশ",
    "চব্বিশ",
    "পঁচিশ",
    "ছাব্বিশ",
    "সাতাশ",
    "আঠাশ",
    "উনত্রিশ",
    "ত্রিশ",
    "একত্রিশ",
    "বত্রিশ",
    "তেত্রিশ",
    "চৌত্রিশ",
    "পঁয়ত্রিশ",
    "ছত্রিশ",
    "সাঁইত্রিশ",
    "আটত্রিশ",
    "উনচল্লিশ",
    "চল্লিশ",
    "একচল্লিশ",
    "বিয়াল্লিশ",
    "তেতাল্লিশ",
    "চুয়াল্লিশ",
    "পঁয়তাল্লিশ",
    "ছেচল্লিশ",
    "সাতচল্লিশ",
    "আটচল্লিশ",
    "উনপঞ্চাশ",
    "পঞ্চাশ",
    "একান্ন",
    "বায়ান্ন",
    "তিপান্ন",
    "চুয়ান্ন",
    "পঞ্চান্ন",
    "ছাপান্ন",
    "সাতান্ন",
    "আটান্ন",
    "উনষাট",
    "ষাট",
    "একষট্টি",
    "বাষট্টি",
    "তেষট্টি",
    "চৌষট্টি",
    "পঁয়ষট্টি",
    "ছেষট্টি",
    "সাতষট্টি",
    "আটষট্টি",
    "উনসত্তর",
    "সত্তর",
    "একাত্তর",
    "বাহাত্তর",
    "তিয়াত্তর",
    "চুয়াত্তর",
    "পঁচাত্তর",
    "ছিয়াত্তর",
    "সাতাত্তর",
    "আটাত্তর",
    "উনআশি",
    "আশি",
    "একাশি",
    "বিরাশি",
    "তিরাশি",
    "চুরাশি",
    "পঁচাশি",
    "ছিয়াশি",
    "সাতাশি",
    "অষ্টাশি",
    "উননব্বই",
    "নব্বই",
    "একানব্বই",
    "বিরানব্বই",
    "তিরানব্বই",
    "চুরানব্বই",
    "পঁচানব্বই",
    "ছিয়ানব্বই",
    "সাতানব্বই",
    "আটানব্বই",
    "নিরানব্বই",
];

/// The word for `n` (0–99) in `locale`; `None` for `n >= 100`.
pub(crate) fn below_100(n: u128, locale: Locale, options: Options) -> Option<&'static str> {
    let i = usize::try_from(n).ok()?;
    match (i, locale) {
        (20, _) => Some(options.twenty_word(locale)),
        (14, Locale::BnIn) => Some("চোদ্দো"),
        (52, Locale::BnIn) => Some("বাহান্ন"),
        _ => BELOW_100.get(i).copied(),
    }
}

/// Bengali words for the digits 0–9 (digit-by-digit reading).
pub(crate) const DIGITS: [&str; 10] =
    ["শূন্য", "এক", "দুই", "তিন", "চার", "পাঁচ", "ছয়", "সাত", "আট", "নয়"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn option_strings_roundtrip_with_bengali_aliases() {
        assert_eq!("lakh".parse(), Ok(LakhWord::Lakh));
        assert_eq!(" LAKKHO ".parse(), Ok(LakhWord::Lakkho));
        assert_eq!("লক্ষ".parse(), Ok(LakhWord::Lakkho));
        assert_eq!("kuri".parse(), Ok(TwentyWord::Kuri));
        assert_eq!("বিশ".parse(), Ok(TwentyWord::Bish));
        assert_eq!("rin".parse(), Ok(NegativeWord::Rin));
        assert_eq!(LakhWord::Lakkho.to_string(), "lakkho");
        assert_eq!(NegativeWord::Minus.word(), "মাইনাস");
        assert_eq!(
            "x".parse::<TwentyWord>(),
            Err(Error::UnknownOption {
                name: "twenty".into(),
                value: "x".into()
            })
        );
    }

    #[test]
    fn set_option_by_name() {
        let mut o = Options::default();
        o.set_option("lakh", "lakkho").unwrap();
        o.set_option("twenty", "kuri").unwrap();
        o.set_option("negative", "ঋণ").unwrap();
        assert_eq!(o.lakh, Some(LakhWord::Lakkho));
        assert_eq!(o.twenty, Some(TwentyWord::Kuri));
        assert_eq!(o.negative, Some(NegativeWord::Rin));
        let before = o;
        assert!(o.set_option("lakh", "million").is_err());
        assert!(o.set_option("colour", "red").is_err());
        assert_eq!(o, before);
    }

    #[test]
    fn locale_defaults() {
        let o = Options::default();
        assert_eq!(o.lakh_word(Locale::BnBd), "লাখ");
        assert_eq!(o.lakh_word(Locale::BnIn), "লক্ষ");
        assert_eq!(below_100(20, Locale::BnBd, o), Some("বিশ"));
        assert_eq!(below_100(20, Locale::BnIn, o), Some("কুড়ি"));
        assert_eq!(below_100(14, Locale::BnIn, o), Some("চোদ্দো"));
        assert_eq!(below_100(52, Locale::BnIn, o), Some("বাহান্ন"));
        assert_eq!(below_100(100, Locale::BnBd, o), None);
    }
}
