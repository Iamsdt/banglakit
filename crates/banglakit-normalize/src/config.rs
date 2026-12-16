//! Profiles, option enums and [`Config`].
//!
//! Every option enum implements `FromStr` and `Display` with the lowercase
//! strings the Python API accepts (e.g. `"nfkc"`, `"token:<URL>"`), so parsing
//! lives here and bindings only forward strings.

use std::fmt;
use std::str::FromStr;

use banglakit_core::Error;

use crate::rule::RuleId;

fn invalid(name: &str, value: &str) -> Error {
    Error::UnknownOption {
        name: name.to_owned(),
        value: value.to_owned(),
    }
}

/// Defines a fieldless option enum with its `as_str`, `Display` and `FromStr`.
/// Keywords match ASCII case-insensitively after trimming.
macro_rules! keyword_enum {
    (
        $(#[$meta:meta])*
        $name:ident, option = $opt:literal,
        { $( $(#[$vmeta:meta])* $variant:ident => $s:literal ),+ $(,)? }
    ) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
        #[non_exhaustive]
        pub enum $name {
            $(
                $(#[$vmeta])*
                #[doc = concat!("String form: `\"", $s, "\"`.")]
                $variant,
            )+
        }

        impl $name {
            /// The string form used by `Display`, `FromStr` and the Python API.
            pub const fn as_str(self) -> &'static str {
                match self {
                    $( Self::$variant => $s, )+
                }
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.pad(self.as_str())
            }
        }

        impl FromStr for $name {
            type Err = Error;

            #[doc = concat!(
                "Parses the string form (case-insensitive, surrounding spaces ignored).\n\n",
                "# Errors\n\n",
                "[`Error::UnknownOption`] with name `\"", $opt, "\"` for any other value."
            )]
            fn from_str(s: &str) -> Result<Self, Error> {
                let k = s.trim();
                $(
                    if k.eq_ignore_ascii_case($s) {
                        return Ok(Self::$variant);
                    }
                )+
                Err(invalid($opt, s))
            }
        }
    };
}

keyword_enum! {
    /// A preset of option values. See [`Config::from_profile`] for the exact table.
    Profile, option = "profile", {
        /// Unicode cleanup only; punctuation and whitespace left as they are.
        Minimal => "minimal",
        /// Unicode cleanup, Bengali punctuation fixes and whitespace collapsing (the default).
        #[default]
        Standard => "standard",
        /// For LLM / machine-translation data: NFKC and ASCII punctuation.
        Mt => "mt",
    }
}

keyword_enum! {
    /// Unicode normalization form applied by the `form` rule.
    Form, option = "form", {
        /// Canonical composition (UAX #15 NFC).
        #[default]
        Nfc => "nfc",
        /// Compatibility composition (UAX #15 NFKC): also folds full-width forms, ligatures, etc.
        Nfkc => "nfkc",
    }
}

keyword_enum! {
    /// How the `nukta` rule writes য় ড় ঢ়.
    NuktaStyle, option = "nukta", {
        /// One code point each: U+09DF, U+09DC, U+09DD (what keyboards produce).
        #[default]
        Composed => "composed",
        /// Base letter + nukta U+09BC (the strict NFC form).
        Decomposed => "decomposed",
    }
}

keyword_enum! {
    /// Digit conversion done by the `digits` rule.
    DigitStyle, option = "digits", {
        /// Leave digits alone (the rule is not built).
        #[default]
        Keep => "keep",
        /// Bengali digits ০-৯ become ASCII 0-9.
        Ascii => "ascii",
        /// ASCII digits 0-9 become Bengali ০-৯.
        Bengali => "bengali",
    }
}

keyword_enum! {
    /// Punctuation handling done by the `punctuation` rule.
    PunctStyle, option = "punctuation", {
        /// Leave punctuation alone (the rule is not built).
        #[default]
        Keep => "keep",
        /// Bengali fixes: dari spacing, `|` after Bengali text to dari, `।।` to `॥`.
        Standard => "standard",
        /// `Standard` plus ASCII quotes, dashes and ellipsis.
        Ascii => "ascii",
    }
}

/// What the `email`, `url` and `emoji` rules do with a match.
///
/// String forms: `"keep"`, `"remove"`, `"token:<TEXT>"` (e.g. `"token:<URL>"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum Replace {
    /// Leave matches in place (the rule is not built).
    #[default]
    Keep,
    /// Delete matches.
    Remove,
    /// Replace each match with this text.
    Token(String),
}

impl fmt::Display for Replace {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Keep => f.write_str("keep"),
            Self::Remove => f.write_str("remove"),
            Self::Token(t) => write!(f, "token:{t}"),
        }
    }
}

impl FromStr for Replace {
    type Err = Error;

    /// Parses `"keep"`, `"remove"` (case-insensitive, trimmed) or `"token:<TEXT>"`.
    /// The `token:` prefix is case-insensitive; `<TEXT>` is kept exactly, spaces included.
    ///
    /// # Errors
    ///
    /// [`Error::UnknownOption`] with name `"replace"` for any other value or an empty token.
    fn from_str(s: &str) -> Result<Self, Error> {
        const PREFIX: &str = "token:";
        let k = s.trim_start();
        if let Some((head, tail)) = k.split_at_checked(PREFIX.len()) {
            if head.eq_ignore_ascii_case(PREFIX) {
                return if tail.is_empty() {
                    Err(invalid("replace", s))
                } else {
                    Ok(Self::Token(tail.to_owned()))
                };
            }
        }
        let k = k.trim_end();
        if k.eq_ignore_ascii_case("keep") {
            Ok(Self::Keep)
        } else if k.eq_ignore_ascii_case("remove") {
            Ok(Self::Remove)
        } else {
            Err(invalid("replace", s))
        }
    }
}

/// All options of a [`Normalizer`](crate::Normalizer).
///
/// Start from [`Config::from_profile`] (or `Config::default()`, the `Standard`
/// profile), then change public fields directly or by name with
/// [`Config::set_option`]:
///
/// ```
/// use banglakit_normalize::{Config, DigitStyle, Profile};
///
/// let mut config = Config::from_profile(Profile::Standard);
/// config.digits = DigitStyle::Ascii;
/// config.set_option("urls", "token:<URL>")?;
/// config.disable("zero_width")?;
/// # Ok::<(), banglakit_normalize::Error>(())
/// ```
///
/// An option set to `Keep` (or `collapse_whitespace = false`) means its rule is
/// not built at all. Rules listed in `disabled` are skipped.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Config {
    /// Unicode normalization form (`form` rule).
    pub form: Form,
    /// Nukta letter style (`nukta` rule).
    pub nukta: NuktaStyle,
    /// Digit conversion (`digits` rule).
    pub digits: DigitStyle,
    /// E-mail address handling (`email` rule; Python option `emails`).
    pub emails: Replace,
    /// URL handling (`url` rule; Python option `urls`).
    pub urls: Replace,
    /// Emoji handling (`emoji` rule).
    pub emoji: Replace,
    /// Punctuation handling (`punctuation` rule).
    pub punctuation: PunctStyle,
    /// Collapse whitespace, unify line endings and trim (`whitespace` rule).
    pub collapse_whitespace: bool,
    /// Rules to skip even if their option would build them.
    pub disabled: Vec<RuleId>,
}

impl Config {
    /// The option values of a profile:
    ///
    /// | option | Minimal | Standard | Mt |
    /// |---|---|---|---|
    /// | form | Nfc | Nfc | Nfkc |
    /// | nukta | Composed | Composed | Composed |
    /// | digits | Keep | Keep | Keep |
    /// | emails / urls / emoji | Keep | Keep | Keep |
    /// | punctuation | Keep | Standard | Ascii |
    /// | `collapse_whitespace` | false | true | true |
    ///
    /// `khanda_ta`, `zero_width`, `sign_order` and `nukta` run in every profile.
    pub fn from_profile(profile: Profile) -> Self {
        let (form, punctuation, collapse_whitespace) = match profile {
            Profile::Minimal => (Form::Nfc, PunctStyle::Keep, false),
            Profile::Standard => (Form::Nfc, PunctStyle::Standard, true),
            Profile::Mt => (Form::Nfkc, PunctStyle::Ascii, true),
        };
        Self {
            form,
            nukta: NuktaStyle::Composed,
            digits: DigitStyle::Keep,
            emails: Replace::Keep,
            urls: Replace::Keep,
            emoji: Replace::Keep,
            punctuation,
            collapse_whitespace,
            disabled: Vec::new(),
        }
    }

    /// Sets one option from strings, using the Python API names: `form`, `nukta`,
    /// `digits`, `emails`, `urls`, `emoji`, `punctuation`, `collapse_whitespace`
    /// (`"true"` / `"false"`).
    ///
    /// # Errors
    ///
    /// [`Error::UnknownOption`] (carrying `name` and `value`) if the name is unknown
    /// or the value is invalid. The config is unchanged on error.
    pub fn set_option(&mut self, name: &str, value: &str) -> Result<(), Error> {
        let err = || invalid(name, value);
        match name {
            "form" => self.form = value.parse().map_err(|_| err())?,
            "nukta" => self.nukta = value.parse().map_err(|_| err())?,
            "digits" => self.digits = value.parse().map_err(|_| err())?,
            "emails" => self.emails = value.parse().map_err(|_| err())?,
            "urls" => self.urls = value.parse().map_err(|_| err())?,
            "emoji" => self.emoji = value.parse().map_err(|_| err())?,
            "punctuation" => self.punctuation = value.parse().map_err(|_| err())?,
            "collapse_whitespace" => {
                self.collapse_whitespace = match value.trim() {
                    v if v.eq_ignore_ascii_case("true") => true,
                    v if v.eq_ignore_ascii_case("false") => false,
                    _ => return Err(err()),
                };
            }
            _ => return Err(err()),
        }
        Ok(())
    }

    /// Adds a rule, by its `snake_case` id, to [`Config::disabled`] (no duplicates).
    ///
    /// # Errors
    ///
    /// [`Error::UnknownRule`] if `rule` is not a built-in rule id.
    pub fn disable(&mut self, rule: &str) -> Result<(), Error> {
        let id: RuleId = rule.parse()?;
        if !self.disabled.contains(&id) {
            self.disabled.push(id);
        }
        Ok(())
    }
}

impl Default for Config {
    /// The `Standard` profile.
    fn default() -> Self {
        Self::from_profile(Profile::Standard)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profile_defaults() {
        let m = Config::from_profile(Profile::Minimal);
        assert_eq!(m.form, Form::Nfc);
        assert_eq!(m.nukta, NuktaStyle::Composed);
        assert_eq!(m.digits, DigitStyle::Keep);
        assert_eq!(m.emails, Replace::Keep);
        assert_eq!(m.urls, Replace::Keep);
        assert_eq!(m.emoji, Replace::Keep);
        assert_eq!(m.punctuation, PunctStyle::Keep);
        assert!(!m.collapse_whitespace);
        assert_eq!(m.disabled, []);

        let s = Config::from_profile(Profile::Standard);
        assert_eq!(s.form, Form::Nfc);
        assert_eq!(s.nukta, NuktaStyle::Composed);
        assert_eq!(s.digits, DigitStyle::Keep);
        assert_eq!(s.emails, Replace::Keep);
        assert_eq!(s.urls, Replace::Keep);
        assert_eq!(s.emoji, Replace::Keep);
        assert_eq!(s.punctuation, PunctStyle::Standard);
        assert!(s.collapse_whitespace);
        assert_eq!(s.disabled, []);

        let t = Config::from_profile(Profile::Mt);
        assert_eq!(t.form, Form::Nfkc);
        assert_eq!(t.nukta, NuktaStyle::Composed);
        assert_eq!(t.digits, DigitStyle::Keep);
        assert_eq!(t.emails, Replace::Keep);
        assert_eq!(t.urls, Replace::Keep);
        assert_eq!(t.emoji, Replace::Keep);
        assert_eq!(t.punctuation, PunctStyle::Ascii);
        assert!(t.collapse_whitespace);
        assert_eq!(t.disabled, []);
    }

    #[test]
    fn default_config_is_standard_profile() {
        assert_eq!(Profile::default(), Profile::Standard);
        assert_eq!(Config::default(), Config::from_profile(Profile::Standard));
    }

    #[test]
    fn option_strings_roundtrip() {
        fn check<T>(pairs: &[(T, &str)])
        where
            T: std::str::FromStr<Err = Error> + fmt::Display + PartialEq + fmt::Debug,
        {
            for (v, s) in pairs {
                assert_eq!(v.to_string(), *s);
                assert_eq!(s.parse::<T>().as_ref(), Ok(v));
            }
        }
        check(&[
            (Profile::Minimal, "minimal"),
            (Profile::Standard, "standard"),
            (Profile::Mt, "mt"),
        ]);
        check(&[(Form::Nfc, "nfc"), (Form::Nfkc, "nfkc")]);
        check(&[
            (NuktaStyle::Composed, "composed"),
            (NuktaStyle::Decomposed, "decomposed"),
        ]);
        check(&[
            (DigitStyle::Keep, "keep"),
            (DigitStyle::Ascii, "ascii"),
            (DigitStyle::Bengali, "bengali"),
        ]);
        check(&[
            (PunctStyle::Keep, "keep"),
            (PunctStyle::Standard, "standard"),
            (PunctStyle::Ascii, "ascii"),
        ]);
        check(&[
            (Replace::Keep, "keep"),
            (Replace::Remove, "remove"),
            (Replace::Token("<URL>".into()), "token:<URL>"),
        ]);
    }

    #[test]
    fn option_keywords_ignore_case_and_spaces() {
        assert_eq!(" NFKC ".parse::<Form>(), Ok(Form::Nfkc));
        assert_eq!("Ascii".parse::<DigitStyle>(), Ok(DigitStyle::Ascii));
        // The token text itself is kept exactly as given.
        assert_eq!(
            "TOKEN: <Url> ".parse::<Replace>(),
            Ok(Replace::Token(" <Url> ".into()))
        );
    }

    #[test]
    fn option_parse_errors_name_the_option() {
        assert_eq!(
            "nfd".parse::<Form>(),
            Err(Error::UnknownOption {
                name: "form".into(),
                value: "nfd".into()
            })
        );
        assert_eq!(
            "roman".parse::<DigitStyle>(),
            Err(Error::UnknownOption {
                name: "digits".into(),
                value: "roman".into()
            })
        );
        assert!("x".parse::<Profile>().is_err());
        assert!("x".parse::<NuktaStyle>().is_err());
        assert!("x".parse::<PunctStyle>().is_err());
        assert!("x".parse::<Replace>().is_err());
        assert!("token:".parse::<Replace>().is_err(), "empty token");
    }

    #[test]
    fn set_option_parses_by_python_name() {
        let mut c = Config::from_profile(Profile::Minimal);
        c.set_option("form", "nfkc").unwrap();
        c.set_option("nukta", "decomposed").unwrap();
        c.set_option("digits", "ascii").unwrap();
        c.set_option("emails", "remove").unwrap();
        c.set_option("urls", "token:<URL>").unwrap();
        c.set_option("emoji", "token:<EMOJI>").unwrap();
        c.set_option("punctuation", "ascii").unwrap();
        c.set_option("collapse_whitespace", "true").unwrap();
        assert_eq!(c.form, Form::Nfkc);
        assert_eq!(c.nukta, NuktaStyle::Decomposed);
        assert_eq!(c.digits, DigitStyle::Ascii);
        assert_eq!(c.emails, Replace::Remove);
        assert_eq!(c.urls, Replace::Token("<URL>".into()));
        assert_eq!(c.emoji, Replace::Token("<EMOJI>".into()));
        assert_eq!(c.punctuation, PunctStyle::Ascii);
        assert!(c.collapse_whitespace);
        c.set_option("collapse_whitespace", "false").unwrap();
        assert!(!c.collapse_whitespace);
    }

    #[test]
    fn set_option_errors_use_the_given_name() {
        let mut c = Config::default();
        assert_eq!(
            c.set_option("urls", "drop"),
            Err(Error::UnknownOption {
                name: "urls".into(),
                value: "drop".into()
            })
        );
        assert_eq!(
            c.set_option("colour", "red"),
            Err(Error::UnknownOption {
                name: "colour".into(),
                value: "red".into()
            })
        );
        assert!(c.set_option("collapse_whitespace", "yes please").is_err());
        assert_eq!(c, Config::default(), "failed set leaves config unchanged");
    }

    #[test]
    fn disable_parses_rule_ids() {
        let mut c = Config::default();
        c.disable("zero_width").unwrap();
        c.disable("zero_width").unwrap();
        assert_eq!(c.disabled, vec![RuleId::ZeroWidth]);
        assert_eq!(c.disable("nope"), Err(Error::UnknownRule("nope".into())));
    }
}
