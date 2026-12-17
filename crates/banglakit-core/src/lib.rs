//! Shared types for banglakit: locales and errors, plus the shared [`emoji`] helpers.

pub mod emoji;
mod error;
mod locale;

pub use error::Error;
pub use locale::Locale;

/// Convenience result alias.
pub type Result<T> = std::result::Result<T, Error>;
