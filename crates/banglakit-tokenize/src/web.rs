//! URL and e-mail scanners (hand-written, no regex).

/// URL prefixes, matched case-insensitively.
const PREFIXES: [&str; 4] = ["https://", "http://", "ftp://", "www."];

/// True if a URL may start at `c` (cheap check before [`url_len`]).
pub(crate) const fn may_start_url(c: char) -> bool {
    matches!(c, 'h' | 'H' | 'f' | 'F' | 'w' | 'W')
}

/// True for chars a URL cannot contain: whitespace, Bengali letters and signs
/// (Bengali digits are allowed), dandas, `< > "`, curly double quotes,
/// guillemets and controls.
fn is_url_stop(c: char) -> bool {
    c.is_whitespace()
        || c.is_control()
        || matches!(
            c,
            '\u{0980}'..='\u{09E5}'
                | '\u{09F0}'..='\u{09FF}'
                | '\u{0964}'
                | '\u{0965}'
                | '<'
                | '>'
                | '"'
                | '\u{201A}'..='\u{201F}'
                | '\u{00AB}'
                | '\u{00BB}'
        )
}

/// Trailing chars that are punctuation after a URL, not part of it.
const fn is_url_trailing(c: char) -> bool {
    matches!(
        c,
        '.' | ',' | ';' | ':' | '!' | '?' | '\'' | '\u{2018}' | '\u{2019}' | '\u{2026}'
    )
}

/// Byte length of the URL at the start of `rest`, if one starts there. The
/// caller checks that the char before is not an ASCII letter or digit.
///
/// The URL runs to the first stop char; trailing `. , ; : ! ? '` and a `)` or
/// `]` without a matching opener inside the URL are left out.
pub(crate) fn url_len(rest: &str) -> Option<usize> {
    let bytes = rest.as_bytes();
    let prefix = PREFIXES.iter().find(|p| {
        bytes
            .get(..p.len())
            .is_some_and(|b| b.eq_ignore_ascii_case(p.as_bytes()))
    })?;
    let body = rest.get(prefix.len()..)?;
    // The host must start with a letter or digit.
    if !body.chars().next().is_some_and(char::is_alphanumeric) {
        return None;
    }
    let mut end = body.find(is_url_stop).unwrap_or(body.len());
    loop {
        let url = body.get(..end)?;
        let last = url.chars().next_back()?;
        let unbalanced = |open: char, close: char| {
            last == close && url.matches(open).count() < url.matches(close).count()
        };
        if is_url_trailing(last) || unbalanced('(', ')') || unbalanced('[', ']') {
            end -= last.len_utf8();
        } else {
            break;
        }
    }
    Some(prefix.len() + end)
}

const fn is_local_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'%' | b'+' | b'-')
}

/// True if an e-mail local part may start at `c` (the caller also checks that
/// the char before is not an address char).
pub(crate) const fn may_start_email(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// True for chars that make an address continue (used for the char before
/// and after an address).
pub(crate) const fn is_address_char(c: char) -> bool {
    c.is_ascii() && (is_local_byte(c as u8) || c == '@')
}

/// Longest local part we look at (RFC 5321 limit).
const MAX_LOCAL: usize = 64;

/// Byte length of the e-mail address at the start of `rest`, if one starts
/// there: ASCII `local@domain.tld` with a letters-only TLD of 2+ letters.
/// A trailing `.` or `-` is not part of the address.
pub(crate) fn email_len(rest: &str) -> Option<usize> {
    let bytes = rest.as_bytes();
    let local = bytes
        .iter()
        .take(MAX_LOCAL + 1)
        .position(|b| !is_local_byte(*b))?;
    if local == 0 || local > MAX_LOCAL || bytes.get(local) != Some(&b'@') {
        return None;
    }
    let domain_start = local + 1;
    let tail = bytes.get(domain_start..)?;
    let mut len = tail
        .iter()
        .position(|b| !(b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-')))
        .unwrap_or(tail.len());
    while len > 0 && matches!(tail.get(len - 1), Some(b'.' | b'-')) {
        len -= 1;
    }
    let domain = rest.get(domain_start..domain_start + len)?;
    let labels: Vec<&str> = domain.split('.').collect();
    let tld = labels.last()?;
    let valid = labels.len() >= 2
        && labels
            .iter()
            .all(|l| !l.is_empty() && !l.starts_with('-') && !l.ends_with('-'))
        && tld.len() >= 2
        && tld.bytes().all(|b| b.is_ascii_alphabetic());
    // An address glued to `@` or `_` continues past what we read: not an address.
    let after = rest.get(domain_start + len..)?.chars().next();
    if !valid || matches!(after, Some('@' | '_')) {
        return None;
    }
    Some(domain_start + len)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn url(s: &str) -> Option<&str> {
        url_len(s).and_then(|n| s.get(..n))
    }

    fn email(s: &str) -> Option<&str> {
        email_len(s).and_then(|n| s.get(..n))
    }

    #[test]
    fn urls() {
        assert_eq!(url("https://a.com/x?y=1 z"), Some("https://a.com/x?y=1"));
        assert_eq!(url("HTTP://A.COM."), Some("HTTP://A.COM"));
        assert_eq!(url("www.prothomalo.com।"), Some("www.prothomalo.com"));
        assert_eq!(url("https://a.com/x?.,!"), Some("https://a.com/x"));
        assert_eq!(url("https://a.com/x)"), Some("https://a.com/x"));
        assert_eq!(url("https://w.org/B_(r))"), Some("https://w.org/B_(r)"));
        assert_eq!(url("https://a.com/এখানে"), Some("https://a.com/"));
        assert_eq!(url("https://a.com/২০২৬ x"), Some("https://a.com/২০২৬"));
        assert_eq!(
            url("ftp://files.example.org/a.zip"),
            Some("ftp://files.example.org/a.zip")
        );
        assert_eq!(url("https://"), None);
        assert_eq!(url("www."), None);
        assert_eq!(url("www.."), None);
        assert_eq!(url("http"), None);
        assert_eq!(url("wwwx.com"), None);
        assert_eq!(url(""), None);
    }

    #[test]
    fn emails() {
        assert_eq!(email("rahim@example.com"), Some("rahim@example.com"));
        assert_eq!(email("a.b+c@x.co.bd."), Some("a.b+c@x.co.bd"));
        assert_eq!(email("a@b.com-"), Some("a@b.com"));
        assert_eq!(email("a@b"), None);
        assert_eq!(email("a@b.c"), None);
        assert_eq!(email("a@b.c1"), None);
        assert_eq!(email("@b.com"), None);
        assert_eq!(email("a@-b.com"), None);
        assert_eq!(email("a@b..com"), None);
        assert_eq!(email("a@b.com@c"), None);
        assert_eq!(email("a@b.com_x"), None);
        assert_eq!(email("abc"), None);
        assert_eq!(email(&"a".repeat(65)), None);
        assert_eq!(email(&format!("{}@b.com", "a".repeat(65))), None);
        assert_eq!(email("a@ডাক.com"), None);
    }
}
