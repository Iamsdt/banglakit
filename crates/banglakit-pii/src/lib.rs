//! PII detection for Bangladeshi (`bn-BD`) and Indian (`bn-IN`) Bengali text.
//!
//! Every identifier type is a named [`Detector`]. A [`Scanner`] runs the
//! detectors its locale (or [`Config::kinds`]) enables and returns
//! [`Detection`]s with a [`PiiKind`], a [`Confidence`] and the span in the
//! original text (byte and char offsets). Bengali digits ০-৯ are recognized
//! without normalizing the text first.
//!
//! ```
//! use banglakit_pii::{Config, Confidence, Locale, PiiKind, Redaction, Scanner};
//!
//! let s = Scanner::new(Locale::BnIn, Config::default());
//! let found = s.scan("প্যান: ABCPD1234E, ফোন +91 98765 43210");
//! assert_eq!(found[0].kind, PiiKind::Pan);
//! assert_eq!(found[1].kind, PiiKind::InPhone);
//! assert_eq!(found[1].confidence, Confidence::Medium);
//! let masked = s.redact("ফোন +91 98765 43210", &"mask:4".parse::<Redaction>()?);
//! assert_eq!(masked, "ফোন +** ***** *3210");
//! # Ok::<(), banglakit_pii::Error>(())
//! ```
//!
//! Confidence: [`Confidence::Verified`] = checksum passed (Aadhaar);
//! [`Confidence::Medium`] = a context keyword is near, or the shape identifies
//! the kind by itself (e-mail, PAN, phone with `+880`/`+91`);
//! [`Confidence::Low`] = shape only. Formats and sources: `docs/pii.md`.

mod boundary;
mod context;
mod detector;
mod fold;
mod kind;
mod redact;
mod scanner;
mod verhoeff;

pub mod detectors;

pub use banglakit_core::{Error, Locale};
pub use detector::{Candidate, Context, Detector};
pub use kind::{Confidence, PiiKind};
pub use redact::Redaction;
pub use scanner::{
    Config, DEFAULT_CONTEXT_WINDOW, Detection, MAX_REDACT_PASSES, Scanner, default_kinds, redact,
    scan,
};
