//! [`VerbalizerId`], the text options ([`TimeStyle`], [`RupeeWord`]) and [`Config`].

use std::fmt;
use std::str::FromStr;

use banglakit_core::{Error, Locale};

use crate::words::{Options, option_enum};

/// Identifies a verbalizer. [`VerbalizerId::ALL`] lists them in the order they
/// are tried on each number (the first that matches wins).
///
/// `Display` and `FromStr` use the `snake_case` names shown in each variant's
/// docs; these are the names the Python API uses (e.g. `disable=["range"]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
pub enum VerbalizerId {
    /// `"ids"`: phone numbers and ID numbers (found by `banglakit-pii`) read digit by digit.
    Ids,
    /// `"date"`: `17/12/2026`, `2026-12-17`, `১৭ ডিসেম্বর ২০২৬`, `১লা বৈশাখ`.
    Date,
    /// `"time"`: `10:30`, `2:30 pm`.
    Time,
    /// `"currency"`: `৳১২.৫০`, `Tk 500`, `₹1,200`, `$5`, `১২.৫০ টাকা`.
    Currency,
    /// `"percent"`: `৫০%`.
    Percent,
    /// `"ordinal"`: `১ম`, `২য়`, `৪র্থ`, `৬ষ্ঠ`, `১১তম`, `21st`.
    Ordinal,
    /// `"year"`: a 4-digit year before সাল / খ্রিস্টাব্দ / বঙ্গাব্দ.
    Year,
    /// `"counter"`: a number with a classifier glued to it: `৫টা`, `১০টি`, `৩জন`.
    Counter,
    /// `"range"`: `১০-১২` → দশ থেকে বারো.
    Range,
    /// `"number"`: every other number: integers, decimals, negatives, digit groups.
    Number,
}

impl VerbalizerId {
    /// All verbalizers, in the order they are tried.
    pub const ALL: [Self; 10] = [
        Self::Ids,
        Self::Date,
        Self::Time,
        Self::Currency,
        Self::Percent,
        Self::Ordinal,
        Self::Year,
        Self::Counter,
        Self::Range,
        Self::Number,
    ];

    /// The `snake_case` name (e.g. `"currency"`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Ids => "ids",
            Self::Date => "date",
            Self::Time => "time",
            Self::Currency => "currency",
            Self::Percent => "percent",
            Self::Ordinal => "ordinal",
            Self::Year => "year",
            Self::Counter => "counter",
            Self::Range => "range",
            Self::Number => "number",
        }
    }

    /// One sentence saying what the verbalizer reads and how.
    pub const fn description(self) -> &'static str {
        match self {
            Self::Ids => {
                "Reads phone numbers and ID numbers (NID, Aadhaar, PAN, passport ...) digit by digit."
            }
            Self::Date => {
                "Reads dates (DD/MM/YYYY, YYYY-MM-DD, day + month name, 1লা/২রা/৫ই/২১শে) as spoken dates."
            }
            Self::Time => "Reads clock times (10:30, 2:30 pm) with টা and মিনিট.",
            Self::Currency => {
                "Reads amounts with ৳, Tk, ₹, Rs, $, €, £ or a currency word, including পয়সা/সেন্ট."
            }
            Self::Percent => "Reads a number followed by % as শতাংশ.",
            Self::Ordinal => "Reads 1ম, ২য়, ৪র্থ, ৬ষ্ঠ, ১১তম, 21st as ordinal words.",
            Self::Year => "Reads a 4-digit number before সাল, খ্রিস্টাব্দ or বঙ্গাব্দ as a year.",
            Self::Counter => "Reads a number with a glued classifier (টা, টি, জন ...) as one word.",
            Self::Range => "Reads a-b with a < b (১০-১২) as 'a থেকে b'.",
            Self::Number => {
                "Reads every other number: integers, decimals, negatives, digit groups."
            }
        }
    }
}

impl fmt::Display for VerbalizerId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(self.as_str())
    }
}

impl FromStr for VerbalizerId {
    type Err = Error;

    /// Parses a verbalizer name (exact `snake_case` match).
    ///
    /// # Errors
    ///
    /// [`Error::UnknownRule`] if `s` is not a verbalizer name.
    fn from_str(s: &str) -> Result<Self, Error> {
        Self::ALL
            .into_iter()
            .find(|id| id.as_str() == s)
            .ok_or_else(|| Error::UnknownRule(s.to_owned()))
    }
}

/// How clock times are read.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum TimeStyle {
    /// `"minutes"`: `10:30` → দশটা ত্রিশ মিনিট (the default; never ambiguous).
    #[default]
    Minutes,
    /// `"colloquial"`: `:15` সোয়া, `:30` সাড়ে (1:30 দেড়টা, 2:30 আড়াইটা),
    /// `:45` পৌনে + next hour; other minutes as `Minutes`.
    Colloquial,
}

impl TimeStyle {
    /// The string form used by `Display`, `FromStr` and the Python API.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Minutes => "minutes",
            Self::Colloquial => "colloquial",
        }
    }
}

impl fmt::Display for TimeStyle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(self.as_str())
    }
}

impl FromStr for TimeStyle {
    type Err = Error;

    /// Parses `"minutes"` or `"colloquial"` (case-insensitive, trimmed).
    ///
    /// # Errors
    ///
    /// [`Error::UnknownOption`] with name `"time"` for any other value.
    fn from_str(s: &str) -> Result<Self, Error> {
        let k = s.trim();
        if k.eq_ignore_ascii_case("minutes") {
            Ok(Self::Minutes)
        } else if k.eq_ignore_ascii_case("colloquial") {
            Ok(Self::Colloquial)
        } else {
            Err(Error::UnknownOption {
                name: "time".to_owned(),
                value: s.to_owned(),
            })
        }
    }
}

option_enum! {
    /// The word for the Indian rupee (₹, Rs, INR).
    RupeeWord, option = "rupee", {
        /// টাকা: what West Bengal calls the rupee; default for `bn-IN`.
        Taka => "taka", "টাকা",
        /// রুপি: default for `bn-BD` (a foreign currency there).
        Rupi => "rupi", "রুপি",
    }
}

impl RupeeWord {
    /// The locale default: `bn-IN` টাকা, `bn-BD` রুপি.
    pub const fn default_for(locale: Locale) -> Self {
        match locale {
            Locale::BnIn => Self::Taka,
            _ => Self::Rupi,
        }
    }
}

/// All options of a [`Verbalizer`](crate::Verbalizer).
///
/// ```
/// use banglakit_numwords::{Config, TimeStyle};
///
/// let mut config = Config::default();
/// config.time = TimeStyle::Colloquial;
/// config.set_option("lakh", "lakkho")?;
/// config.disable("range")?;
/// # Ok::<(), banglakit_numwords::Error>(())
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Config {
    /// Number word options (lakh, twenty, negative).
    pub numbers: Options,
    /// How clock times are read.
    pub time: TimeStyle,
    /// The rupee word; `None` = locale default ([`RupeeWord::default_for`]).
    pub rupee: Option<RupeeWord>,
    /// Verbalizers to skip.
    pub disabled: Vec<VerbalizerId>,
}

impl Config {
    /// Sets one option from strings, using the Python API names: `lakh`,
    /// `twenty`, `negative`, `time`, `rupee`.
    ///
    /// # Errors
    ///
    /// [`Error::UnknownOption`] if the name is unknown or the value invalid.
    /// The config is unchanged on error.
    pub fn set_option(&mut self, name: &str, value: &str) -> Result<(), Error> {
        let err = || Error::UnknownOption {
            name: name.to_owned(),
            value: value.to_owned(),
        };
        match name {
            "time" => self.time = value.parse().map_err(|_| err())?,
            "rupee" => self.rupee = Some(value.parse().map_err(|_| err())?),
            _ => self.numbers.set_option(name, value)?,
        }
        Ok(())
    }

    /// Adds a verbalizer, by name, to [`Config::disabled`] (no duplicates).
    ///
    /// # Errors
    ///
    /// [`Error::UnknownRule`] if `id` is not a verbalizer name.
    pub fn disable(&mut self, id: &str) -> Result<(), Error> {
        let id: VerbalizerId = id.parse()?;
        if !self.disabled.contains(&id) {
            self.disabled.push(id);
        }
        Ok(())
    }

    /// True unless `id` is in [`Config::disabled`].
    pub fn enabled(&self, id: VerbalizerId) -> bool {
        !self.disabled.contains(&id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::words::LakhWord;

    #[test]
    fn verbalizer_ids_roundtrip_in_order() {
        let names = [
            "ids", "date", "time", "currency", "percent", "ordinal", "year", "counter", "range",
            "number",
        ];
        assert_eq!(VerbalizerId::ALL.len(), names.len());
        for (id, name) in VerbalizerId::ALL.into_iter().zip(names) {
            assert_eq!(id.to_string(), name);
            assert_eq!(name.parse::<VerbalizerId>(), Ok(id));
            let d = id.description();
            assert!(d.ends_with('.') && d.len() > 20, "{id}: {d}");
        }
        let mut sorted = VerbalizerId::ALL;
        sorted.sort();
        assert_eq!(sorted, VerbalizerId::ALL);
        assert_eq!(
            "Range".parse::<VerbalizerId>(),
            Err(Error::UnknownRule("Range".into()))
        );
    }

    #[test]
    fn option_strings() {
        assert_eq!(" Colloquial ".parse(), Ok(TimeStyle::Colloquial));
        assert_eq!(TimeStyle::Minutes.to_string(), "minutes");
        assert!("sare".parse::<TimeStyle>().is_err());
        assert_eq!("রুপি".parse(), Ok(RupeeWord::Rupi));
        assert_eq!(RupeeWord::default_for(Locale::BnIn), RupeeWord::Taka);
        assert_eq!(RupeeWord::default_for(Locale::BnBd), RupeeWord::Rupi);
    }

    #[test]
    fn set_option_and_disable() {
        let mut c = Config::default();
        c.set_option("time", "colloquial").unwrap();
        c.set_option("rupee", "taka").unwrap();
        c.set_option("lakh", "lakkho").unwrap();
        assert_eq!(c.time, TimeStyle::Colloquial);
        assert_eq!(c.rupee, Some(RupeeWord::Taka));
        assert_eq!(c.numbers.lakh, Some(LakhWord::Lakkho));
        let before = c.clone();
        assert_eq!(
            c.set_option("time", "noon"),
            Err(Error::UnknownOption {
                name: "time".into(),
                value: "noon".into()
            })
        );
        assert!(c.set_option("colour", "red").is_err());
        assert_eq!(c, before);
        c.disable("range").unwrap();
        c.disable("range").unwrap();
        assert_eq!(c.disabled, vec![VerbalizerId::Range]);
        assert!(!c.enabled(VerbalizerId::Range) && c.enabled(VerbalizerId::Number));
        assert_eq!(c.disable("nope"), Err(Error::UnknownRule("nope".into())));
    }
}
