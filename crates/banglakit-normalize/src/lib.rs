//! Bengali text normalization: Unicode cleanup and LLM / machine-translation cleanup.
//!
//! Every cleanup step is a named [`Rule`]. A [`Normalizer`] runs the rules a
//! [`Config`] enables, in a fixed order, and can [`explain`](Normalizer::explain)
//! which rules changed a text. Text that needs no change is returned borrowed.
//!
//! ```
//! use banglakit_normalize::{Config, Locale, Normalizer, Profile};
//!
//! let mut config = Config::from_profile(Profile::Mt);
//! config.set_option("digits", "ascii")?;
//! let n = Normalizer::new(Locale::BnBd, config);
//! let cleaned = n.clean("বাংলা");
//! # let _ = cleaned;
//! # Ok::<(), banglakit_normalize::Error>(())
//! ```
//!
//! The built-in rules live in [`unicode`], [`text`] and [`web`]; pass them (or your
//! own) to [`Normalizer::with_rules`] to build a custom pipeline.

mod chars;
mod config;
mod normalizer;
mod rule;

pub mod text;
pub mod unicode;
pub mod web;

pub use banglakit_core::{Error, Locale};
pub use config::{Config, DigitStyle, Form, NuktaStyle, Profile, PunctStyle, Replace};
pub use normalizer::{Change, Normalizer, clean};
pub use rule::{Context, Rule, RuleId};
