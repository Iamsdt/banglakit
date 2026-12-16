//! `nukta` rule: writes the nukta letters য় ড় ঢ় in one consistent form.

use std::borrow::Cow;

use crate::chars::{DDA, DDHA, NUKTA, RHA, RRA, YA, YYA};
use crate::config::NuktaStyle;
use crate::rule::{Context, Rule, RuleId};

/// Composes ya/dda/ddha + nukta into U+09DF/U+09DC/U+09DD, or decomposes them when configured.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NuktaRule {
    style: NuktaStyle,
}

impl NuktaRule {
    /// A rule that applies `style`.
    pub const fn new(style: NuktaStyle) -> Self {
        Self { style }
    }

    /// The nukta style this rule produces.
    pub const fn style(&self) -> NuktaStyle {
        self.style
    }
}

impl Rule for NuktaRule {
    fn id(&self) -> RuleId {
        RuleId::Nukta
    }

    fn description(&self) -> &'static str {
        "Composes ya/dda/ddha + nukta into U+09DF/U+09DC/U+09DD, or decomposes them when configured."
    }

    fn apply<'a>(&self, text: &'a str, _ctx: &Context) -> Cow<'a, str> {
        let needs_work = match self.style {
            NuktaStyle::Composed => text.contains(NUKTA),
            NuktaStyle::Decomposed => text.contains([YYA, RRA, RHA]),
        };
        if !needs_work {
            return Cow::Borrowed(text);
        }
        let mut out = String::with_capacity(text.len());
        let mut changed = false;
        let mut chars = text.chars().peekable();
        while let Some(c) = chars.next() {
            match self.style {
                NuktaStyle::Composed => {
                    let composed = match c {
                        YA => Some(YYA),
                        DDA => Some(RRA),
                        DDHA => Some(RHA),
                        _ => None,
                    };
                    if let Some(p) = composed {
                        if chars.peek() == Some(&NUKTA) {
                            chars.next();
                            out.push(p);
                            changed = true;
                            continue;
                        }
                    }
                    out.push(c);
                }
                NuktaStyle::Decomposed => {
                    let base = match c {
                        YYA => Some(YA),
                        RRA => Some(DDA),
                        RHA => Some(DDHA),
                        _ => None,
                    };
                    if let Some(b) = base {
                        out.push(b);
                        out.push(NUKTA);
                        changed = true;
                    } else {
                        out.push(c);
                    }
                }
            }
        }
        if changed {
            Cow::Owned(out)
        } else {
            Cow::Borrowed(text)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use banglakit_core::Locale;

    fn run(style: NuktaStyle, s: &str) -> Cow<'_, str> {
        NuktaRule::new(style).apply(s, &Context::new(Locale::BnBd))
    }

    #[test]
    fn id_and_description() {
        let rule = NuktaRule::new(NuktaStyle::Composed);
        assert_eq!(rule.id(), RuleId::Nukta);
        assert!(rule.description().ends_with('.'));
        assert_eq!(rule.style(), NuktaStyle::Composed);
    }

    const PAIRS: [(&str, &str); 3] = [
        ("\u{09AF}\u{09BC}", "\u{09DF}"),
        ("\u{09A1}\u{09BC}", "\u{09DC}"),
        ("\u{09A2}\u{09BC}", "\u{09DD}"),
    ];

    #[test]
    fn composes() {
        for (dec, comp) in PAIRS {
            assert_eq!(run(NuktaStyle::Composed, dec), comp);
        }
        assert_eq!(
            run(
                NuktaStyle::Composed,
                "\u{09AA}\u{09BE}\u{09AF}\u{09BC}\u{09C7}"
            ),
            "\u{09AA}\u{09BE}\u{09DF}\u{09C7}"
        );
    }

    #[test]
    fn decomposes() {
        for (dec, comp) in PAIRS {
            assert_eq!(run(NuktaStyle::Decomposed, comp), dec);
        }
    }

    #[test]
    fn devanagari_nukta_untouched() {
        for style in [NuktaStyle::Composed, NuktaStyle::Decomposed] {
            assert!(matches!(run(style, "\u{0921}\u{093C}"), Cow::Borrowed(_)));
        }
    }

    #[test]
    fn other_consonants_with_nukta_untouched() {
        let s = "\u{0995}\u{09BC}\u{09F0}\u{09F1}";
        assert!(matches!(run(NuktaStyle::Composed, s), Cow::Borrowed(_)));
        assert!(matches!(run(NuktaStyle::Decomposed, s), Cow::Borrowed(_)));
    }

    #[test]
    fn unchanged_is_borrowed() {
        assert!(matches!(
            run(NuktaStyle::Composed, "\u{09DF}বাংলা"),
            Cow::Borrowed(_)
        ));
        assert!(matches!(
            run(NuktaStyle::Decomposed, "\u{09AF}\u{09BC}বাংলা"),
            Cow::Borrowed(_)
        ));
        assert!(matches!(run(NuktaStyle::Composed, ""), Cow::Borrowed(_)));
    }

    #[test]
    fn idempotent() {
        let inputs = [
            "\u{09AF}\u{09BC}\u{09A1}\u{09BC}\u{09A2}\u{09BC}",
            "\u{09DF}\u{09DC}\u{09DD}",
            "\u{09AF}\u{09BC}\u{09BC}",
            "\u{09AF}\u{09BC}\u{09BE}",
            "\u{09DF}\u{09BC}",
        ];
        for style in [NuktaStyle::Composed, NuktaStyle::Decomposed] {
            for s in inputs {
                let once = run(style, s).into_owned();
                assert_eq!(run(style, &once), once.as_str(), "{style:?} {s:?}");
            }
        }
    }
}
