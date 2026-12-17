//! Bengali sentence and word tokenizer (dari `।` aware), for `bn-BD` and `bn-IN`.
//!
//! Two single-pass scanners, no regular expressions:
//! - [`sentences`] splits at `। ॥ ? ! . …` (and `|` used as a dari), keeps
//!   closing quotes and brackets with their sentence, and does not split after
//!   abbreviations (`ডা.`, `মো.`, `Dr.`), initials, decimals, list numbers or
//!   inside URLs;
//! - [`words`] returns zero-copy [`Token`]s (`&str` slices with a
//!   [`TokenKind`] and byte + char offsets): Bengali words stay intact with
//!   ZWJ / ZWNJ, hasanta, nukta and khanda ta; numbers (`১,২৫,০০০.৫০`), URLs,
//!   e-mail addresses and emoji sequences are single tokens.
//!
//! Every decision is a named rule ([`RuleId`]) that a [`Config`] can switch
//! on or off. Rules, defaults and the abbreviation list are documented in
//! `docs/tokenize.md`.
//!
//! ```
//! use banglakit_tokenize::{Config, Locale, Tokenizer};
//!
//! let t = Tokenizer::new(Locale::BnBd, Config::default());
//! let s: Vec<&str> = t
//!     .sentences("মো. করিম বললেন, “আজ ছুটি।” সবাই খুশি!")
//!     .iter()
//!     .map(|s| s.text)
//!     .collect();
//! assert_eq!(s, ["মো. করিম বললেন, “আজ ছুটি।”", "সবাই খুশি!"]);
//!
//! let w: Vec<&str> = t.words("দাম ৳১,২৫০।").iter().map(|t| t.text).collect();
//! assert_eq!(w, ["দাম", "৳", "১,২৫০", "।"]);
//! ```

mod abbrev;
mod chars;
mod config;
mod emoji;
mod emoji_table;
mod sentence;
mod tokenizer;
mod web;
mod word;

pub use abbrev::abbreviations;
pub use banglakit_core::{Error, Locale};
pub use config::{Config, NewlineMode, RuleId};
pub use tokenizer::{Span, Token, TokenKind, Tokenizer, sentences, words};
