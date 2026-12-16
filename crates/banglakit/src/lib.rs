//! banglakit: Bengali (Bangla) text toolkit. Umbrella crate.

pub use banglakit_core as core;

#[cfg(feature = "normalize")]
pub use banglakit_normalize as normalize;
