/// Errors produced by banglakit crates.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// The given locale string is not supported.
    #[error("unknown locale: {0:?} (expected \"bn-BD\" or \"bn-IN\")")]
    UnknownLocale(String),
    /// The given rule id is not known (e.g. in a list of rules to disable).
    #[error("unknown rule: {0:?}")]
    UnknownRule(String),
    /// An option got a value it does not accept, or the option name is unknown.
    #[error("invalid value for option {name}: {value:?}")]
    UnknownOption {
        /// Option name, as used by the Python API (e.g. `"digits"`).
        name: String,
        /// The rejected value, as given.
        value: String,
    },
    /// A string could not be read as a number (e.g. by `numwords::number_words`).
    #[error("invalid number: {0:?}")]
    InvalidNumber(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_locale_message() {
        let e = Error::UnknownLocale("xx".into());
        assert!(e.to_string().contains("xx"));
    }

    #[test]
    fn unknown_rule_message() {
        let e = Error::UnknownRule("nope".into());
        assert_eq!(e.to_string(), "unknown rule: \"nope\"");
    }

    #[test]
    fn invalid_number_message() {
        let e = Error::InvalidNumber("1.2.3".into());
        assert_eq!(e.to_string(), "invalid number: \"1.2.3\"");
    }

    #[test]
    fn unknown_option_message() {
        let e = Error::UnknownOption {
            name: "digits".into(),
            value: "roman".into(),
        };
        assert_eq!(e.to_string(), "invalid value for option digits: \"roman\"");
    }
}
