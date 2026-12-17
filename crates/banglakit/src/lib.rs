//! banglakit: Bengali (Bangla) text toolkit. Umbrella crate.

pub use banglakit_core as core;

#[cfg(feature = "normalize")]
pub use banglakit_normalize as normalize;

#[cfg(feature = "pii")]
pub use banglakit_pii as pii;

#[cfg(feature = "numwords")]
pub use banglakit_numwords as numwords;

#[cfg(feature = "translit")]
pub use banglakit_translit as translit;

#[cfg(feature = "tokenize")]
pub use banglakit_tokenize as tokenize;
