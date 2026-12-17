//! [`RuleId`], [`NewlineMode`] and [`Config`].

use std::fmt;
use std::str::FromStr;

use banglakit_core::Error;

/// Identifies a tokenizer rule. Every rule can be switched on or off in a
/// [`Config`]; [`RuleId::ALL`] lists them in documentation order.
///
/// `Display` and `FromStr` use the `snake_case` names shown in each variant's
/// docs; these are the names the Python API uses (`disable=["ellipsis"]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
pub enum RuleId {
    /// `"dari"`: `।` and `॥` end a sentence.
    Dari,
    /// `"question"`: `?` and `!` (and `‼ ⁇ ⁈ ⁉ ？ ！`) end a sentence.
    Question,
    /// `"period"`: `.` ends a sentence when whitespace, a closer or the end follows.
    Period,
    /// `"ellipsis"`: `…` and `...` end a sentence like `.`.
    Ellipsis,
    /// `"pipe"`: ASCII `|` after Bengali text is a dari.
    Pipe,
    /// `"closing_quotes"`: closing quotes and brackets after a terminator stay in its sentence.
    ClosingQuotes,
    /// `"abbreviations"`: no sentence end after `ডা.`, `মো.`, `Dr.`; words keep the dot.
    Abbreviations,
    /// `"initials"`: no sentence end after a single letter (`এ. কে. এম.`, `J. K.`).
    Initials,
    /// `"list_numbers"`: `১.` / `২।` / `ক।` at the start of a sentence is an enumerator.
    ListNumbers,
    /// `"lowercase_next"`: no sentence end at `.` + space + ASCII lowercase.
    LowercaseNext,
    /// `"urls"`: a URL is one token and is never split.
    Urls,
    /// `"emails"`: an e-mail address is one token.
    Emails,
    /// `"numbers"`: digits with internal `,` `.` are one Number token.
    Numbers,
    /// `"emoji"`: an emoji sequence is one Emoji token.
    Emoji,
    /// `"apostrophes"`: `don't`, `it’s`, `দু’জন` stay one token.
    Apostrophes,
    /// `"hyphenated"` (off by default): `খেলা-ধুলা` stays one token.
    Hyphenated,
    /// `"split_scripts"`: a word breaks between Bengali and Latin letters.
    SplitScripts,
}

impl RuleId {
    /// All rules, sentence rules first.
    pub const ALL: [Self; 17] = [
        Self::Dari,
        Self::Question,
        Self::Period,
        Self::Ellipsis,
        Self::Pipe,
        Self::ClosingQuotes,
        Self::Abbreviations,
        Self::Initials,
        Self::ListNumbers,
        Self::LowercaseNext,
        Self::Urls,
        Self::Emails,
        Self::Numbers,
        Self::Emoji,
        Self::Apostrophes,
        Self::Hyphenated,
        Self::SplitScripts,
    ];

    /// The `snake_case` name (e.g. `"dari"`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Dari => "dari",
            Self::Question => "question",
            Self::Period => "period",
            Self::Ellipsis => "ellipsis",
            Self::Pipe => "pipe",
            Self::ClosingQuotes => "closing_quotes",
            Self::Abbreviations => "abbreviations",
            Self::Initials => "initials",
            Self::ListNumbers => "list_numbers",
            Self::LowercaseNext => "lowercase_next",
            Self::Urls => "urls",
            Self::Emails => "emails",
            Self::Numbers => "numbers",
            Self::Emoji => "emoji",
            Self::Apostrophes => "apostrophes",
            Self::Hyphenated => "hyphenated",
            Self::SplitScripts => "split_scripts",
        }
    }

    /// One sentence saying what the rule does.
    pub const fn description(self) -> &'static str {
        match self {
            Self::Dari => {
                "Ends a sentence at the dari । and the double dari ॥ (a verse number like ॥১॥ stays with it)."
            }
            Self::Question => "Ends a sentence at ? and ! (also ‼ ⁇ ⁈ ⁉ and the full-width forms).",
            Self::Period => {
                "Ends a sentence at . when whitespace, a closing quote or bracket, or the end of the text follows."
            }
            Self::Ellipsis => {
                "Ends a sentence at … or ... when whitespace or the end of the text follows."
            }
            Self::Pipe => "Treats an ASCII | after Bengali text as a dari (|| as a double dari).",
            Self::ClosingQuotes => {
                "Keeps closing quotes and brackets that follow a terminator in the same sentence."
            }
            Self::Abbreviations => {
                "Does not end a sentence after a known abbreviation (ডা. মো. Dr.); word tokens keep its dot."
            }
            Self::Initials => {
                "Does not end a sentence after a single letter (এ. কে. এম., J. K.), except sentence-final particles like না."
            }
            Self::ListNumbers => {
                "Does not end a sentence at a list enumerator: up to 3 digits + . or । (১. ২।), or a letter + । (ক।); a colon before it starts a new sentence."
            }
            Self::LowercaseNext => {
                "Does not end a sentence at . when the next word starts with an ASCII lowercase letter."
            }
            Self::Urls => {
                "Keeps a URL (http://, https://, ftp://, www.) as one token; never splits inside it."
            }
            Self::Emails => "Keeps an e-mail address as one token.",
            Self::Numbers => {
                "Keeps digits joined by , or . as one number token (১,২৫,০০০.৫০, 3.14)."
            }
            Self::Emoji => {
                "Keeps an emoji sequence (skin tone, ZWJ join, flag, keycap) as one emoji token."
            }
            Self::Apostrophes => {
                "Keeps an apostrophe (' or ’) between two letters inside the word (don't, দু’জন)."
            }
            Self::Hyphenated => {
                "Keeps a hyphen between two letters inside the word (খেলা-ধুলা); off by default."
            }
            Self::SplitScripts => {
                "Breaks a word where Bengali letters meet Latin letters (দেখুনhttps://...)."
            }
        }
    }

    /// True for the rules a default [`Config`] enables (all but [`RuleId::Hyphenated`]).
    pub const fn default_enabled(self) -> bool {
        !matches!(self, Self::Hyphenated)
    }

    const fn bit(self) -> u32 {
        1 << (self as u32)
    }
}

impl fmt::Display for RuleId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(self.as_str())
    }
}

impl FromStr for RuleId {
    type Err = Error;

    /// Parses a rule name (exact `snake_case` match).
    ///
    /// # Errors
    ///
    /// [`Error::UnknownRule`] if `s` is not a rule name.
    fn from_str(s: &str) -> Result<Self, Error> {
        Self::ALL
            .into_iter()
            .find(|id| id.as_str() == s)
            .ok_or_else(|| Error::UnknownRule(s.to_owned()))
    }
}

/// How line breaks split sentences. A blank line (two line breaks with only
/// spaces between them) always ends a sentence.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum NewlineMode {
    /// `"paragraph"`: only a blank line ends a sentence; a single line break
    /// is like a space (the default; fits wrapped prose).
    #[default]
    Paragraph,
    /// `"line"`: every line break ends a sentence (fits one-sentence-per-line
    /// data, headlines, lists).
    Line,
}

impl NewlineMode {
    /// The string form used by `Display`, `FromStr` and the Python API.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Paragraph => "paragraph",
            Self::Line => "line",
        }
    }
}

impl fmt::Display for NewlineMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(self.as_str())
    }
}

impl FromStr for NewlineMode {
    type Err = Error;

    /// Parses `"paragraph"` or `"line"` (case-insensitive, trimmed).
    ///
    /// # Errors
    ///
    /// [`Error::UnknownOption`] with name `"newlines"` for any other value.
    fn from_str(s: &str) -> Result<Self, Error> {
        let k = s.trim();
        if k.eq_ignore_ascii_case("paragraph") {
            Ok(Self::Paragraph)
        } else if k.eq_ignore_ascii_case("line") {
            Ok(Self::Line)
        } else {
            Err(Error::UnknownOption {
                name: "newlines".to_owned(),
                value: s.to_owned(),
            })
        }
    }
}

/// All options of a [`Tokenizer`](crate::Tokenizer) and of the free functions.
///
/// ```
/// use banglakit_tokenize::{Config, NewlineMode};
///
/// let mut config = Config::default();
/// config.newlines = NewlineMode::Line;
/// config.punct = false;
/// config.abbreviations.push("সহ".to_owned());
/// config.disable("ellipsis")?;
/// config.enable("hyphenated")?;
/// # Ok::<(), banglakit_tokenize::Error>(())
/// ```
#[derive(Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Config {
    /// How line breaks split sentences.
    pub newlines: NewlineMode,
    /// Emit punctuation tokens from `words` (default `true`).
    pub punct: bool,
    /// Extra abbreviations (`"সহ"` or `"সহ."` for `সহ.`; one trailing dot is ignored), used
    /// together with the built-in list ([`abbreviations`](crate::abbreviations)).
    pub abbreviations: Vec<String>,
    rules: u32,
}

impl Default for Config {
    fn default() -> Self {
        let rules = RuleId::ALL
            .into_iter()
            .filter(|r| r.default_enabled())
            .fold(0, |acc, r| acc | r.bit());
        Self {
            newlines: NewlineMode::default(),
            punct: true,
            abbreviations: Vec::new(),
            rules,
        }
    }
}

impl fmt::Debug for Config {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let enabled: Vec<&str> = RuleId::ALL
            .into_iter()
            .filter(|r| self.is_enabled(*r))
            .map(RuleId::as_str)
            .collect();
        f.debug_struct("Config")
            .field("newlines", &self.newlines)
            .field("punct", &self.punct)
            .field("abbreviations", &self.abbreviations)
            .field("enabled", &enabled)
            .finish_non_exhaustive()
    }
}

impl Config {
    /// True if `rule` is switched on.
    pub const fn is_enabled(&self, rule: RuleId) -> bool {
        self.rules & rule.bit() != 0
    }

    /// Switches `rule` on or off.
    pub const fn set_rule(&mut self, rule: RuleId, on: bool) {
        if on {
            self.rules |= rule.bit();
        } else {
            self.rules &= !rule.bit();
        }
    }

    /// Switches a rule on, by name.
    ///
    /// # Errors
    ///
    /// [`Error::UnknownRule`] if `id` is not a rule name.
    pub fn enable(&mut self, id: &str) -> Result<(), Error> {
        self.set_rule(id.parse()?, true);
        Ok(())
    }

    /// Switches a rule off, by name.
    ///
    /// # Errors
    ///
    /// [`Error::UnknownRule`] if `id` is not a rule name.
    pub fn disable(&mut self, id: &str) -> Result<(), Error> {
        self.set_rule(id.parse()?, false);
        Ok(())
    }

    /// Sets one string option, using the Python API names: `newlines`
    /// (`"paragraph"` / `"line"`) and `punct` (`"true"` / `"false"`).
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
            "newlines" => self.newlines = value.parse()?,
            "punct" => {
                self.punct = match value.trim().to_ascii_lowercase().as_str() {
                    "true" => true,
                    "false" => false,
                    _ => return Err(err()),
                }
            }
            _ => return Err(err()),
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rule_ids_roundtrip_in_order() {
        let names = [
            "dari",
            "question",
            "period",
            "ellipsis",
            "pipe",
            "closing_quotes",
            "abbreviations",
            "initials",
            "list_numbers",
            "lowercase_next",
            "urls",
            "emails",
            "numbers",
            "emoji",
            "apostrophes",
            "hyphenated",
            "split_scripts",
        ];
        assert_eq!(RuleId::ALL.len(), names.len());
        for (id, name) in RuleId::ALL.into_iter().zip(names) {
            assert_eq!(id.to_string(), name);
            assert_eq!(name.parse::<RuleId>(), Ok(id));
            let d = id.description();
            assert!(d.ends_with('.') && d.len() > 30, "{id}: {d}");
        }
        let mut sorted = RuleId::ALL;
        sorted.sort();
        assert_eq!(sorted, RuleId::ALL);
        assert_eq!(
            "Dari".parse::<RuleId>(),
            Err(Error::UnknownRule("Dari".into()))
        );
    }

    #[test]
    fn defaults() {
        let c = Config::default();
        for r in RuleId::ALL {
            assert_eq!(c.is_enabled(r), r != RuleId::Hyphenated, "{r}");
        }
        assert_eq!(c.newlines, NewlineMode::Paragraph);
        assert!(c.punct);
        assert_eq!(c.abbreviations, Vec::<String>::new());
    }

    #[test]
    fn enable_disable() {
        let mut c = Config::default();
        c.enable("hyphenated").unwrap();
        c.disable("ellipsis").unwrap();
        c.disable("ellipsis").unwrap();
        assert!(c.is_enabled(RuleId::Hyphenated));
        assert!(!c.is_enabled(RuleId::Ellipsis));
        let before = c.clone();
        assert_eq!(c.disable("nope"), Err(Error::UnknownRule("nope".into())));
        assert_eq!(c, before);
        c.set_rule(RuleId::Ellipsis, true);
        assert!(c.is_enabled(RuleId::Ellipsis));
    }

    #[test]
    fn newline_mode_strings() {
        assert_eq!(" Line ".parse(), Ok(NewlineMode::Line));
        assert_eq!("paragraph".parse(), Ok(NewlineMode::Paragraph));
        assert_eq!(NewlineMode::Line.to_string(), "line");
        assert_eq!(
            "lines".parse::<NewlineMode>(),
            Err(Error::UnknownOption {
                name: "newlines".into(),
                value: "lines".into()
            })
        );
    }

    #[test]
    fn set_option() {
        let mut c = Config::default();
        c.set_option("newlines", "line").unwrap();
        c.set_option("punct", "False").unwrap();
        assert_eq!(c.newlines, NewlineMode::Line);
        assert!(!c.punct);
        let before = c.clone();
        assert!(c.set_option("newlines", "x").is_err());
        assert!(c.set_option("punct", "no").is_err());
        assert_eq!(
            c.set_option("colour", "red"),
            Err(Error::UnknownOption {
                name: "colour".into(),
                value: "red".into()
            })
        );
        assert_eq!(c, before);
    }

    #[test]
    fn debug_lists_enabled_rules() {
        let s = format!("{:?}", Config::default());
        assert!(s.contains("\"dari\"") && !s.contains("hyphenated"), "{s}");
    }
}
