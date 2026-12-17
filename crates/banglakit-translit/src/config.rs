//! [`Config`] (options) and [`SegmentKind`] (what the scanner found).

use std::fmt;
use std::str::FromStr;

use banglakit_core::Error;

/// Options for a [`Transliterator`](crate::Transliterator).
///
/// `#[non_exhaustive]`: start from [`Config::default`] and set fields.
///
/// ```
/// use banglakit_translit::Config;
///
/// let mut config = Config::default();
/// config.keep_digits = true;
/// config.verbatim = true;
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[expect(
    clippy::struct_excessive_bools,
    reason = "independent on/off switches, mirrored as Python bool keywords"
)]
pub struct Config {
    /// Keep URLs (`https://…`, `www.…`) and bare domains (`x.com`) as typed. Default `true`.
    pub keep_urls: bool,
    /// Keep e-mail addresses as typed. Default `true`.
    pub keep_emails: bool,
    /// Keep ASCII digits instead of writing ০–৯ (Avro's behaviour). Default `false`.
    pub keep_digits: bool,
    /// Copy `{...}` spans without the braces and without converting them. Default `false`.
    pub verbatim: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            keep_urls: true,
            keep_emails: true,
            keep_digits: false,
            verbatim: false,
        }
    }
}

/// The kind of a [`Segment`](crate::Segment): why a span was converted or kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum SegmentKind {
    /// ASCII text converted with the Avro phonetic rules.
    Phonetic,
    /// ASCII digits with `.` `,` `:` between them: digits become ০–৯ (unless
    /// [`Config::keep_digits`]), separators are kept.
    Number,
    /// Text outside ASCII (Bengali, emoji, accented letters): copied as is.
    NonAscii,
    /// A URL or bare domain, kept ([`Config::keep_urls`]).
    Url,
    /// An e-mail address, kept ([`Config::keep_emails`]).
    Email,
    /// A `{...}` span, copied without the braces ([`Config::verbatim`]).
    Verbatim,
}

impl SegmentKind {
    /// Every kind, in declaration order.
    pub const ALL: [Self; 6] = [
        Self::Phonetic,
        Self::Number,
        Self::NonAscii,
        Self::Url,
        Self::Email,
        Self::Verbatim,
    ];

    /// Snake-case id (`"phonetic"`, `"non_ascii"`, …), as used by the Python API.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Phonetic => "phonetic",
            Self::Number => "number",
            Self::NonAscii => "non_ascii",
            Self::Url => "url",
            Self::Email => "email",
            Self::Verbatim => "verbatim",
        }
    }
}

impl fmt::Display for SegmentKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for SegmentKind {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Error> {
        Self::ALL
            .into_iter()
            .find(|k| k.as_str() == s)
            .ok_or_else(|| Error::UnknownOption {
                name: "segment kind".to_owned(),
                value: s.to_owned(),
            })
    }
}
