use std::fmt;
use std::str::FromStr;

use crate::Error;

/// Supported Bengali locales. `bn-BD` is the default.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Locale {
    /// Bangladesh.
    #[default]
    BnBd,
    /// India (West Bengal, Tripura, Assam).
    BnIn,
}

impl Locale {
    /// Canonical BCP-47 tag.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::BnBd => "bn-BD",
            Self::BnIn => "bn-IN",
        }
    }
}

impl fmt::Display for Locale {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for Locale {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Error> {
        let norm = s.trim().replace('_', "-").to_ascii_lowercase();
        match norm.as_str() {
            "bn-bd" => Ok(Self::BnBd),
            "bn-in" => Ok(Self::BnIn),
            _ => Err(Error::UnknownLocale(s.to_owned())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_is_bn_bd() {
        assert_eq!(Locale::default(), Locale::BnBd);
    }

    #[test]
    fn display_canonical() {
        assert_eq!(Locale::BnBd.to_string(), "bn-BD");
        assert_eq!(Locale::BnIn.to_string(), "bn-IN");
    }

    #[test]
    fn parses_case_insensitive_and_underscore() {
        for s in ["bn-BD", "BN-bd", "bn_BD", "bn_bd"] {
            assert_eq!(s.parse::<Locale>().unwrap(), Locale::BnBd, "{s}");
        }
        for s in ["bn-IN", "BN-IN", "bn_in"] {
            assert_eq!(s.parse::<Locale>().unwrap(), Locale::BnIn, "{s}");
        }
    }

    #[test]
    fn rejects_unknown() {
        assert_eq!(
            "en-US".parse::<Locale>(),
            Err(Error::UnknownLocale("en-US".into()))
        );
        assert!("".parse::<Locale>().is_err());
    }

    #[test]
    fn roundtrip() {
        for l in [Locale::BnBd, Locale::BnIn] {
            assert_eq!(l.to_string().parse::<Locale>().unwrap(), l);
        }
    }
}
