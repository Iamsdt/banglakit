//! [`Redaction`]: what [`Scanner::redact`](crate::Scanner::redact) puts in place of a detection.

use std::fmt;
use std::str::FromStr;

use banglakit_core::Error;

use crate::kind::PiiKind;

/// How a detection is replaced.
///
/// String forms (`FromStr` / `Display`, used by the Python `style=` option):
/// `"label"`, `"remove"`, `"mask"` (= `*`, keep 0), `"mask:N"` (keep the last N),
/// `"mask:C:N"` (mask char `C`, keep the last N).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum Redaction {
    /// `<KIND>` with the upper-case kind id, e.g. `<AADHAAR>`, `<BD_PHONE>`.
    #[default]
    Label,
    /// Each letter or digit becomes `ch`, except the last `keep_last` of them;
    /// separators (`+`, space, `-`, `@`, `.`) stay, so the shape stays visible.
    Mask {
        /// The mask character.
        ch: char,
        /// How many letters/digits at the end stay readable.
        keep_last: usize,
    },
    /// The detection is deleted.
    Remove,
}

impl Redaction {
    /// The replacement for `text`, a detection of `kind`.
    pub(crate) fn replacement(self, kind: PiiKind, text: &str, out: &mut String) {
        match self {
            Self::Label => {
                out.push('<');
                out.push_str(&kind.as_str().to_ascii_uppercase());
                out.push('>');
            }
            Self::Remove => {}
            Self::Mask { ch, keep_last } => {
                let total = text.chars().filter(|c| c.is_alphanumeric()).count();
                let masked = total.saturating_sub(keep_last);
                let mut seen = 0usize;
                for c in text.chars() {
                    if c.is_alphanumeric() {
                        seen += 1;
                        out.push(if seen <= masked { ch } else { c });
                    } else {
                        out.push(c);
                    }
                }
            }
        }
    }
}

impl fmt::Display for Redaction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Label => f.write_str("label"),
            Self::Remove => f.write_str("remove"),
            Self::Mask { ch, keep_last } => write!(f, "mask:{ch}:{keep_last}"),
        }
    }
}

impl FromStr for Redaction {
    type Err = Error;

    /// Parses `"label"`, `"remove"`, `"mask"`, `"mask:N"` or `"mask:C:N"`
    /// (keywords case-insensitive; `C` is exactly one char).
    ///
    /// # Errors
    ///
    /// [`Error::UnknownOption`] with name `"style"` for any other value.
    fn from_str(s: &str) -> Result<Self, Error> {
        let err = || Error::UnknownOption {
            name: "style".to_owned(),
            value: s.to_owned(),
        };
        let k = s.trim();
        if k.eq_ignore_ascii_case("label") {
            return Ok(Self::Label);
        }
        if k.eq_ignore_ascii_case("remove") {
            return Ok(Self::Remove);
        }
        let (head, rest) = k.split_at_checked(4).ok_or_else(err)?;
        if !head.eq_ignore_ascii_case("mask") {
            return Err(err());
        }
        let parse_n = |n: &str| n.trim().parse::<usize>().map_err(|_| err());
        match rest.strip_prefix(':') {
            None if rest.is_empty() => Ok(Self::Mask {
                ch: '*',
                keep_last: 0,
            }),
            None => Err(err()),
            Some(args) => {
                let mut chars = args.chars();
                match (chars.next(), chars.next()) {
                    // "mask:C:N" — C is one char, then ':'.
                    (Some(ch), Some(':')) if !ch.is_ascii_digit() => Ok(Self::Mask {
                        ch,
                        keep_last: parse_n(chars.as_str())?,
                    }),
                    _ => Ok(Self::Mask {
                        ch: '*',
                        keep_last: parse_n(args)?,
                    }),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn apply(r: Redaction, kind: PiiKind, text: &str) -> String {
        let mut out = String::new();
        r.replacement(kind, text, &mut out);
        out
    }

    #[test]
    fn label_uses_upper_case_kind() {
        assert_eq!(apply(Redaction::Label, PiiKind::BdPhone, "x"), "<BD_PHONE>");
        assert_eq!(apply(Redaction::Label, PiiKind::Aadhaar, "x"), "<AADHAAR>");
    }

    #[test]
    fn mask_keeps_separators_and_last_n() {
        let m = Redaction::Mask {
            ch: '*',
            keep_last: 4,
        };
        assert_eq!(
            apply(m, PiiKind::BdPhone, "+880 1712-345678"),
            "+*** ****-**5678"
        );
        assert_eq!(apply(m, PiiKind::BdPhone, "০১৭১২৩৪৫৬৭৮"), "*******৫৬৭৮");
        let all = Redaction::Mask {
            ch: '#',
            keep_last: 99,
        };
        assert_eq!(apply(all, PiiKind::Email, "a@b.co"), "a@b.co");
        assert_eq!(apply(Redaction::Remove, PiiKind::Email, "a@b.co"), "");
    }

    #[test]
    fn parse_styles() {
        let mask = |ch, keep_last| Redaction::Mask { ch, keep_last };
        assert_eq!("label".parse(), Ok(Redaction::Label));
        assert_eq!(" Remove ".parse(), Ok(Redaction::Remove));
        assert_eq!("mask".parse(), Ok(mask('*', 0)));
        assert_eq!("mask:4".parse(), Ok(mask('*', 4)));
        assert_eq!("MASK:#:2".parse(), Ok(mask('#', 2)));
        assert_eq!("mask:x:0".parse(), Ok(mask('x', 0)));
        for bad in [
            "",
            "hide",
            "mask:",
            "mask:-1",
            "mask:ab:1",
            "maskx",
            "mask:#",
        ] {
            assert_eq!(
                bad.parse::<Redaction>(),
                Err(Error::UnknownOption {
                    name: "style".into(),
                    value: bad.into()
                }),
                "{bad:?}"
            );
        }
        for r in [Redaction::Label, Redaction::Remove, mask('#', 3)] {
            assert_eq!(r.to_string().parse(), Ok(r));
        }
    }
}
