//! Spoken-form Bengali for text-to-speech: numbers, dates, times, currency,
//! percentages and ID numbers become Bengali words, for `bn-BD` and `bn-IN`.
//!
//! Two layers:
//! - number functions: [`to_words`], [`number_words`], [`ordinal`],
//!   [`year_words`], [`date_day_words`], [`digits_words`];
//! - a [`Verbalizer`] that finds numbers in running text and replaces them,
//!   using named verbalizers ([`VerbalizerId`]) that can be disabled one by one
//!   and an [`explain`](Verbalizer::explain) mode listing every replacement.
//!
//! ```
//! use banglakit_numwords::{to_words, Config, Locale, Options, Verbalizer};
//!
//! assert_eq!(to_words(150_000, Locale::BnBd, &Options::default()), "এক লাখ পঞ্চাশ হাজার");
//! assert_eq!(to_words(150_000, Locale::BnIn, &Options::default()), "এক লক্ষ পঞ্চাশ হাজার");
//!
//! let v = Verbalizer::new(Locale::BnBd, Config::default());
//! assert_eq!(
//!     v.verbalize("২১শে ফেব্রুয়ারি সকাল ১০:৩০, টিকিট ৳৫০"),
//!     "একুশে ফেব্রুয়ারি সকাল দশটা ত্রিশ মিনিট, টিকিট পঞ্চাশ টাকা"
//! );
//! ```
//!
//! Number words come from Unicode CLDR (`bn.xml` spell-out rules), with the
//! documented exceptions in `docs/numwords.md`. Output is NFC (য় ড় ঢ় written
//! as base letter + nukta U+09BC). Phone and ID numbers are found with
//! `banglakit-pii` (this crate depends on it) and read digit by digit; e-mail
//! addresses are left unchanged.

mod cardinal;
mod config;
mod lexicon;
mod scan;
mod verbalizer;
mod words;

pub use banglakit_core::{Error, Locale};
pub use cardinal::{date_day_words, digits_words, number_words, ordinal, to_words, year_words};
pub use config::{Config, RupeeWord, TimeStyle, VerbalizerId};
pub use verbalizer::{Replacement, Verbalizer, verbalize};
pub use words::{LakhWord, NegativeWord, Options, TwentyWord};
