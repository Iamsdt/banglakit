//! [`PiiKind`] and [`Confidence`].

use std::fmt;
use std::str::FromStr;

use banglakit_core::Error;

/// The type of a personal identifier.
///
/// `Display` and `FromStr` use the `snake_case` ids shown in each variant's
/// docs; these are the names the Python API uses (e.g. `kinds=["aadhaar"]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
pub enum PiiKind {
    /// `"bd_nid"`: Bangladesh national ID number (10, 13 or 17 digits).
    BdNid,
    /// `"bd_birth_reg"`: Bangladesh birth registration number (17 digits).
    BdBirthReg,
    /// `"bd_phone"`: Bangladesh mobile number.
    BdPhone,
    /// `"in_phone"`: Indian mobile number.
    InPhone,
    /// `"bd_landline"`: Bangladesh landline (fixed-line or IP-telephony) number.
    BdLandline,
    /// `"in_landline"`: Indian landline (fixed-line) number.
    InLandline,
    /// `"aadhaar"`: Indian Aadhaar number (12 digits, Verhoeff check digit).
    Aadhaar,
    /// `"pan"`: Indian Permanent Account Number (`AAAPA1234A`).
    Pan,
    /// `"bd_passport"`: Bangladesh passport number.
    BdPassport,
    /// `"in_passport"`: Indian passport number.
    InPassport,
    /// `"epic"`: Indian voter ID (Electors Photo Identity Card) number.
    Epic,
    /// `"email"`: e-mail address.
    Email,
    /// A user-defined detector passed to [`Scanner::with_detectors`](crate::Scanner::with_detectors);
    /// the string is its id. Never produced by `FromStr`.
    Custom(&'static str),
}

impl PiiKind {
    /// All built-in kinds.
    pub const ALL: [Self; 12] = [
        Self::BdNid,
        Self::BdBirthReg,
        Self::BdPhone,
        Self::InPhone,
        Self::BdLandline,
        Self::InLandline,
        Self::Aadhaar,
        Self::Pan,
        Self::BdPassport,
        Self::InPassport,
        Self::Epic,
        Self::Email,
    ];

    /// The `snake_case` id of this kind (e.g. `"bd_nid"`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::BdNid => "bd_nid",
            Self::BdBirthReg => "bd_birth_reg",
            Self::BdPhone => "bd_phone",
            Self::InPhone => "in_phone",
            Self::BdLandline => "bd_landline",
            Self::InLandline => "in_landline",
            Self::Aadhaar => "aadhaar",
            Self::Pan => "pan",
            Self::BdPassport => "bd_passport",
            Self::InPassport => "in_passport",
            Self::Epic => "epic",
            Self::Email => "email",
            Self::Custom(id) => id,
        }
    }

    /// How specific the shape is, used to break ties between overlapping
    /// detections of equal confidence (higher wins).
    pub(crate) const fn priority(self) -> u8 {
        match self {
            Self::Email => 12,
            Self::Aadhaar => 11,
            Self::Pan => 10,
            Self::Epic => 9,
            Self::BdPassport => 8,
            Self::InPassport => 7,
            // A mobile shape wins a tie with a landline shape (`080 2345 6789`
            // is also an Indian mobile number with trunk 0).
            Self::BdPhone => 6,
            Self::InPhone => 5,
            Self::BdLandline => 4,
            Self::InLandline => 3,
            // A bare 17-digit run is more often an NID than a birth registration number.
            Self::BdNid => 2,
            Self::BdBirthReg => 1,
            Self::Custom(_) => 0,
        }
    }
}

impl fmt::Display for PiiKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(self.as_str())
    }
}

impl FromStr for PiiKind {
    type Err = Error;

    /// Parses a built-in kind id (case-insensitive, surrounding spaces ignored).
    ///
    /// # Errors
    ///
    /// [`Error::UnknownOption`] with name `"kinds"` for any other value.
    fn from_str(s: &str) -> Result<Self, Error> {
        let k = s.trim();
        Self::ALL
            .into_iter()
            .find(|id| id.as_str().eq_ignore_ascii_case(k))
            .ok_or_else(|| Error::UnknownOption {
                name: "kinds".to_owned(),
                value: s.to_owned(),
            })
    }
}

/// How sure a detection is. Ordered: `Low < Medium < Verified`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
#[non_exhaustive]
pub enum Confidence {
    /// `"low"`: the shape matches, but the same shape is common for other
    /// numbers (e.g. a bare 10-digit run).
    #[default]
    Low,
    /// `"medium"`: the shape matches and a context keyword is near, or the
    /// shape identifies the kind by itself (e-mail, PAN, phone with `+880` / `+91`).
    Medium,
    /// `"verified"`: the shape matches and a checksum passes (Aadhaar).
    Verified,
}

impl Confidence {
    /// The string form (`"low"`, `"medium"`, `"verified"`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::Verified => "verified",
        }
    }
}

impl fmt::Display for Confidence {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(self.as_str())
    }
}

impl FromStr for Confidence {
    type Err = Error;

    /// Parses `"low"`, `"medium"` or `"verified"` (case-insensitive, trimmed).
    ///
    /// # Errors
    ///
    /// [`Error::UnknownOption`] with name `"min_confidence"` for any other value.
    fn from_str(s: &str) -> Result<Self, Error> {
        let k = s.trim();
        [Self::Low, Self::Medium, Self::Verified]
            .into_iter()
            .find(|c| c.as_str().eq_ignore_ascii_case(k))
            .ok_or_else(|| Error::UnknownOption {
                name: "min_confidence".to_owned(),
                value: s.to_owned(),
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kind_ids_roundtrip() {
        let expected = [
            (PiiKind::BdNid, "bd_nid"),
            (PiiKind::BdBirthReg, "bd_birth_reg"),
            (PiiKind::BdPhone, "bd_phone"),
            (PiiKind::InPhone, "in_phone"),
            (PiiKind::BdLandline, "bd_landline"),
            (PiiKind::InLandline, "in_landline"),
            (PiiKind::Aadhaar, "aadhaar"),
            (PiiKind::Pan, "pan"),
            (PiiKind::BdPassport, "bd_passport"),
            (PiiKind::InPassport, "in_passport"),
            (PiiKind::Epic, "epic"),
            (PiiKind::Email, "email"),
        ];
        assert_eq!(PiiKind::ALL.len(), expected.len());
        for (k, s) in expected {
            assert_eq!(k.to_string(), s);
            assert_eq!(s.parse::<PiiKind>(), Ok(k));
        }
        assert_eq!(" AADHAAR ".parse::<PiiKind>(), Ok(PiiKind::Aadhaar));
        assert_eq!(PiiKind::Custom("iban").to_string(), "iban");
    }

    #[test]
    fn kind_parse_error_names_option() {
        assert_eq!(
            "ssn".parse::<PiiKind>(),
            Err(Error::UnknownOption {
                name: "kinds".into(),
                value: "ssn".into()
            })
        );
    }

    #[test]
    fn confidence_order_and_strings() {
        assert!(Confidence::Low < Confidence::Medium);
        assert!(Confidence::Medium < Confidence::Verified);
        for c in [Confidence::Low, Confidence::Medium, Confidence::Verified] {
            assert_eq!(c.to_string().parse::<Confidence>(), Ok(c));
        }
        assert_eq!("Medium".parse::<Confidence>(), Ok(Confidence::Medium));
        assert_eq!(
            "high".parse::<Confidence>(),
            Err(Error::UnknownOption {
                name: "min_confidence".into(),
                value: "high".into()
            })
        );
    }

    #[test]
    fn nid_outranks_birth_reg() {
        assert!(PiiKind::BdNid.priority() > PiiKind::BdBirthReg.priority());
        assert!(PiiKind::Email.priority() > PiiKind::Aadhaar.priority());
        assert!(PiiKind::InPhone.priority() > PiiKind::BdLandline.priority());
        assert!(PiiKind::InLandline.priority() > PiiKind::BdNid.priority());
    }
}
