//! Avro phonetic transliteration: romanized Bengali ("Banglish") typed with
//! the Avro phonetic rules becomes Bengali script, for `bn-BD` and `bn-IN`.
//!
//! ```
//! use banglakit_translit::{avro_to_bengali, Config, Locale, Transliterator};
//!
//! assert_eq!(avro_to_bengali("ami bangla likhi.", Locale::BnBd), "আমি বাংলা লিখি।");
//!
//! let t = Transliterator::new(Locale::BnBd, Config::default());
//! assert_eq!(
//!     t.transliterate("ami banglakit use kori https://x.com"),
//!     "আমি বাংলাকিত উসে করি https://x.com"
//! );
//! ```
//!
//! The Avro rules come from the [`okkhor`](https://crates.io/crates/okkhor)
//! crate (MIT). This crate splits the input into named segments
//! ([`SegmentKind`]) first: only ASCII text is converted; URLs, e-mail
//! addresses, Bengali and other non-ASCII text are kept; ASCII digits become
//! ০–৯ (unless [`Config::keep_digits`]); `{...}` spans can be kept verbatim.
//! [`Transliterator::explain`] lists the segments. Evaluation of okkhor,
//! deviations from the reference Avro grammar and limits: `docs/translit.md`.

mod config;
mod scan;
mod translit;

pub use banglakit_core::{Error, Locale};
pub use config::{Config, SegmentKind};
pub use translit::{Segment, Transliterator, avro_to_bengali};
