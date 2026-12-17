//! E-mail addresses (ASCII; internationalized addresses are not matched).

use std::sync::LazyLock;

use super::{Pattern, regex};
use crate::boundary::find_with;
use crate::detector::{Candidate, Context, Detector};
use crate::kind::{Confidence, PiiKind};

/// Local part, `@`, dot-separated domain labels, alphabetic TLD.
static EMAIL: Pattern = LazyLock::new(|| {
    regex(
        r"[A-Za-z0-9._%+-]+@[A-Za-z0-9](?:[A-Za-z0-9-]*[A-Za-z0-9])?(?:\.[A-Za-z0-9](?:[A-Za-z0-9-]*[A-Za-z0-9])?)*\.[A-Za-z]{2,63}",
    )
});

/// E-mail address (`local@domain.tld`, ASCII). `Medium` on its own.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct EmailDetector;

impl Detector for EmailDetector {
    fn id(&self) -> PiiKind {
        PiiKind::Email
    }

    fn description(&self) -> &'static str {
        "E-mail address: local part, @, domain with an alphabetic top-level domain."
    }

    fn keywords(&self) -> &'static [&'static str] {
        &["email", "e-mail", "mail", "ইমেইল", "ই-মেইল"]
    }

    fn find(&self, folded: &str, _ctx: &Context) -> Vec<Candidate> {
        find_with(&EMAIL, folded, is_email_isolated, |_| {
            Some(Confidence::Medium)
        })
        .into_iter()
        .map(|(s, e, c)| Candidate::new(s, e, c))
        .collect()
    }
}

/// Chars that may appear in an address (local part or domain) or glue to it.
const fn is_address_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '%' | '+' | '-' | '@')
}

/// An address must not touch another address char on either side; a `.`
/// after it is fine only as sentence punctuation (not followed by another
/// address char). Symmetric, so two glued addresses reject each other.
fn is_email_isolated(text: &str, start: usize, end: usize) -> bool {
    let (Some(before), Some(after)) = (text.get(..start), text.get(end..)) else {
        return false;
    };
    if before.chars().next_back().is_some_and(is_address_char) {
        return false;
    }
    let mut fwd = after.chars();
    match fwd.next() {
        Some('.') => !fwd.next().is_some_and(is_address_char),
        Some(c) => !is_address_char(c),
        None => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::detectors::test_util::texts;

    #[test]
    fn emails() {
        let d = EmailDetector;
        assert_eq!(
            texts(&d, "ইমেইল: rahim.k+bd@mail.example.com.bd।"),
            ["rahim.k+bd@mail.example.com.bd"]
        );
        assert_eq!(texts(&d, "a@b.co, c_d@e-f.org"), ["a@b.co", "c_d@e-f.org"]);
        assert_eq!(texts(&d, "a@b").len(), 0);
        assert_eq!(texts(&d, "a@b.c").len(), 0);
        assert_eq!(texts(&d, "@b.com").len(), 0);
        assert_eq!(texts(&d, "a@-b.com").len(), 0);
        assert!(texts(&d, "+@a.aa+@a.aa").is_empty(), "glued addresses");
        assert_eq!(texts(&d, "mail a@b.co. Next"), ["a@b.co"]);
    }
}
