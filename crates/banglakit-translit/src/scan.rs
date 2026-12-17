//! Segment scanner: splits text into the spans okkhor converts and the spans
//! that are kept (see `docs/translit.md`, "What our layer adds").
//!
//! Every decision is made on ASCII bytes, and every offset produced is either
//! next to an ASCII byte or the end of a run of non-ASCII bytes, so all offsets
//! are char boundaries. `phonetic` pieces contain only ASCII.

use crate::config::{Config, SegmentKind};

/// One span of the input, `start..end` in bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Piece {
    pub kind: SegmentKind,
    pub start: usize,
    pub end: usize,
}

/// TLDs that make `name.tld` a bare domain (lower case).
const TLDS: [&[u8]; 17] = [
    b"com", b"net", b"org", b"edu", b"gov", b"info", b"io", b"co", b"me", b"app", b"dev", b"ai",
    b"xyz", b"bd", b"in", b"uk", b"us",
];

/// URL schemes recognised before `://` (lower case).
const SCHEMES: [&[u8]; 3] = [b"http", b"https", b"ftp"];

/// Byte at `i`, or 0 past the end.
fn at(b: &[u8], i: usize) -> u8 {
    b.get(i).copied().unwrap_or(0)
}

const fn is_domain_byte(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'.' || c == b'-'
}

const fn is_local_byte(c: u8) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, b'.' | b'_' | b'%' | b'+' | b'-')
}

/// Splits `text` into pieces that cover it, in order.
pub(crate) fn scan(text: &str, config: Config) -> Vec<Piece> {
    let b = text.as_bytes();
    let mut protected = Vec::new();
    let mut gaps = Vec::new();
    if config.verbatim {
        let mut pos = 0;
        let mut i = 0;
        while let Some(open) = find_byte(b, b'{', i) {
            let Some(close) = find_byte(b, b'}', open + 1) else {
                break;
            };
            gaps.push((pos, open));
            protected.push(Piece {
                kind: SegmentKind::Verbatim,
                start: open,
                end: close + 1,
            });
            pos = close + 1;
            i = close + 1;
        }
        gaps.push((pos, b.len()));
    } else {
        gaps.push((0, b.len()));
    }
    if config.keep_urls || config.keep_emails {
        for (a, z) in gaps {
            for (ws, we) in words(text, a, z) {
                protect_word(b, ws, we, config, &mut protected);
            }
        }
    }
    protected.sort_by_key(|p| p.start);

    let mut pieces = Vec::new();
    let mut pos = 0;
    for p in protected {
        plain(b, pos, p.start, &mut pieces);
        pieces.push(p);
        pos = p.end;
    }
    plain(b, pos, b.len(), &mut pieces);
    pieces
}

fn find_byte(b: &[u8], needle: u8, from: usize) -> Option<usize> {
    b.get(from..)?
        .iter()
        .position(|c| *c == needle)
        .map(|i| i + from)
}

/// Whitespace-separated words of `text[a..z]`, as byte ranges.
fn words(text: &str, a: usize, z: usize) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let Some(gap) = text.get(a..z) else {
        return out;
    };
    let mut start = None;
    for (i, c) in gap.char_indices() {
        match (c.is_whitespace(), start) {
            (true, Some(s)) => {
                out.push((a + s, a + i));
                start = None;
            }
            (false, None) => start = Some(i),
            _ => {}
        }
    }
    if let Some(s) = start {
        out.push((a + s, z));
    }
    out
}

/// Finds URLs, bare domains and e-mail addresses in the word `b[ws..we]`.
fn protect_word(b: &[u8], ws: usize, we: usize, config: Config, out: &mut Vec<Piece>) {
    let Some(w) = b.get(ws..we) else {
        return;
    };
    // Every URL, domain and address has one of these; most words have none.
    if !w.iter().any(|c| matches!(c, b'.' | b'@' | b'/')) {
        return;
    }
    let mut found: Vec<Piece> = Vec::new();
    let overlaps =
        |found: &[Piece], s: usize, e: usize| found.iter().any(|p| s < p.end && p.start < e);
    if config.keep_urls {
        if let Some((s, e)) = scheme_url(w).or_else(|| www_url(w)) {
            found.push(piece(SegmentKind::Url, s, e));
        }
    }
    if config.keep_emails {
        for (k, _) in w.iter().enumerate().filter(|(_, c)| **c == b'@') {
            if overlaps(&found, k, k + 1) {
                continue;
            }
            if let Some((s, e)) = email_at(w, k) {
                if !overlaps(&found, s, e) {
                    found.push(piece(SegmentKind::Email, s, e));
                }
            }
        }
    }
    if config.keep_urls {
        let mut i = 0;
        while i < w.len() {
            if !is_domain_byte(at(w, i)) {
                i += 1;
                continue;
            }
            let r0 = i;
            while i < w.len() && is_domain_byte(at(w, i)) {
                i += 1;
            }
            if let Some((s, e)) = bare_domain(w, r0, i) {
                if !overlaps(&found, s, e) {
                    found.push(piece(SegmentKind::Url, s, e));
                }
            }
        }
    }
    out.extend(found.into_iter().map(|p| Piece {
        kind: p.kind,
        start: ws + p.start,
        end: ws + p.end,
    }));
}

const fn piece(kind: SegmentKind, start: usize, end: usize) -> Piece {
    Piece { kind, start, end }
}

/// `scheme://…` up to the end of the word, trailing punctuation removed.
fn scheme_url(w: &[u8]) -> Option<(usize, usize)> {
    let p = w.windows(3).position(|x| x == b"://")?;
    let mut s = p;
    while s > 0 && at(w, s - 1).is_ascii_alphabetic() {
        s -= 1;
    }
    let scheme = w.get(s..p)?;
    if !SCHEMES.iter().any(|k| k.eq_ignore_ascii_case(scheme)) {
        return None;
    }
    let e = trim_url_end(w, s, w.len());
    (e > p + 3).then_some((s, e))
}

/// `www.…` at a word position not preceded by a domain character.
fn www_url(w: &[u8]) -> Option<(usize, usize)> {
    let mut i = 0;
    while i + 4 <= w.len() {
        let starts = w
            .get(i..i + 4)
            .is_some_and(|x| x.eq_ignore_ascii_case(b"www."));
        if starts && (i == 0 || !is_domain_byte(at(w, i - 1))) {
            let e = trim_url_end(w, i, w.len());
            if e > i + 4 && at(w, i + 4).is_ascii_alphanumeric() {
                return Some((i, e));
            }
        }
        i += 1;
    }
    None
}

/// Drops trailing punctuation that usually ends a sentence, and closing
/// brackets without a matching opening one inside the URL.
fn trim_url_end(w: &[u8], s: usize, mut e: usize) -> usize {
    let count = |e: usize, c: u8| {
        w.get(s..e).map_or(0, |x| {
            x.iter().fold(0usize, |n, b| n + usize::from(*b == c))
        })
    };
    while e > s {
        let last = at(w, e - 1);
        let drop = match last {
            b'.' | b',' | b';' | b':' | b'!' | b'?' | b'\'' | b'"' | b'*' | b'>' | b'<' => true,
            b')' => count(e, b'(') < count(e, b')'),
            b']' => count(e, b'[') < count(e, b']'),
            _ => false,
        };
        if !drop {
            break;
        }
        e -= 1;
    }
    e
}

/// The e-mail address around the `@` at `k`, if it is one.
fn email_at(w: &[u8], k: usize) -> Option<(usize, usize)> {
    let mut l = k;
    while l > 0 && is_local_byte(at(w, l - 1)) {
        l -= 1;
    }
    while l < k && at(w, l) == b'.' {
        l += 1;
    }
    if l == k {
        return None;
    }
    let mut d = k + 1;
    while d < w.len() && is_domain_byte(at(w, d)) {
        d += 1;
    }
    while d > k + 1 && matches!(at(w, d - 1), b'.' | b'-') {
        d -= 1;
    }
    valid_domain(w.get(k + 1..d)?, false).then_some((l, d))
}

/// A bare domain in the run `w[r0..r1]` of domain bytes, plus a `/path` after it.
fn bare_domain(w: &[u8], r0: usize, r1: usize) -> Option<(usize, usize)> {
    if (r0 > 0 && at(w, r0 - 1) == b'@') || at(w, r1) == b'@' {
        return None;
    }
    let mut e = r1;
    while e > r0 && matches!(at(w, e - 1), b'.' | b'-') {
        e -= 1;
    }
    if !valid_domain(w.get(r0..e)?, true) {
        return None;
    }
    if e == r1 && at(w, r1) == b'/' {
        e = trim_url_end(w, r0, w.len()).max(e);
    }
    Some((r0, e))
}

/// `label(.label)+`, labels of letters, digits and inner `-`, a final label of
/// two or more letters; with `known_tld`, the final label must be in [`TLDS`].
fn valid_domain(d: &[u8], known_tld: bool) -> bool {
    let labels: Vec<&[u8]> = d.split(|c| *c == b'.').collect();
    let Some(tld) = labels.last() else {
        return false;
    };
    labels.len() >= 2
        && labels.iter().all(|l| {
            !l.is_empty()
                && l.first() != Some(&b'-')
                && l.last() != Some(&b'-')
                && l.iter().all(|c| c.is_ascii_alphanumeric() || *c == b'-')
        })
        && tld.len() >= 2
        && tld.iter().all(u8::is_ascii_alphabetic)
        && (!known_tld || TLDS.iter().any(|t| t.eq_ignore_ascii_case(tld)))
}

/// Length in bytes of the digit at `i` (ASCII `0-9` or Bengali `০-৯`), or 0.
fn digit_len(b: &[u8], i: usize) -> usize {
    if at(b, i).is_ascii_digit() {
        1
    } else if at(b, i) == 0xE0 && at(b, i + 1) == 0xA7 && (0xA6..=0xAF).contains(&at(b, i + 2)) {
        3
    } else {
        0
    }
}

/// Whether a number segment starts at `i` (the range is `from..to`).
fn number_starts(b: &[u8], from: usize, to: usize, i: usize) -> bool {
    let c = at(b, i);
    if c.is_ascii_digit() {
        return true;
    }
    // `.5` / `:5`: the separator belongs to the number, as Avro keeps it before
    // a digit. Not after another `.`: `..` and `...` are their own Avro patterns.
    // Bengali digits count too (deviation: the reference grammar would write
    // `১০ঃ৩০`, `১।৫`).
    matches!(c, b'.' | b':')
        && i + 1 < to
        && digit_len(b, i + 1) > 0
        && !(i > from && at(b, i - 1) == b'.')
}

fn number_end(b: &[u8], to: usize, mut i: usize) -> usize {
    if matches!(at(b, i), b'.' | b':') {
        i += 1;
    }
    loop {
        while i < to && digit_len(b, i) > 0 {
            i += digit_len(b, i);
        }
        if i + 1 < to && matches!(at(b, i), b'.' | b',' | b':') && digit_len(b, i + 1) > 0 {
            i += 1;
        } else {
            return i.min(to);
        }
    }
}

/// Splits `b[from..to]` (no protected spans inside) into non-ASCII, number and
/// phonetic pieces.
fn plain(b: &[u8], from: usize, to: usize, out: &mut Vec<Piece>) {
    let mut i = from;
    while i < to {
        let (kind, j) = if number_starts(b, from, to, i) {
            (SegmentKind::Number, number_end(b, to, i))
        } else if !at(b, i).is_ascii() {
            let mut j = i + 1;
            while j < to && !at(b, j).is_ascii() {
                j += 1;
            }
            (SegmentKind::NonAscii, j)
        } else {
            let mut j = i + 1;
            while j < to && at(b, j).is_ascii() && !number_starts(b, from, to, j) {
                j += 1;
            }
            (SegmentKind::Phonetic, j)
        };
        out.push(piece(kind, i, j));
        i = j;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(text: &str) -> Vec<(SegmentKind, &str)> {
        scan(text, Config::default())
            .into_iter()
            .map(|p| (p.kind, text.get(p.start..p.end).unwrap_or("?")))
            .collect()
    }

    #[test]
    fn pieces_cover_text() {
        let text = "আমি ami 1.5 x.com a@b.com";
        let pieces = scan(text, Config::default());
        let mut pos = 0;
        for p in &pieces {
            assert_eq!(p.start, pos);
            assert!(p.end > p.start);
            pos = p.end;
        }
        assert_eq!(pos, text.len());
    }

    #[test]
    fn number_shapes() {
        assert_eq!(kinds("1.2.3"), [(SegmentKind::Number, "1.2.3")]);
        assert_eq!(
            kinds("1,,2"),
            [
                (SegmentKind::Number, "1"),
                (SegmentKind::Phonetic, ",,"),
                (SegmentKind::Number, "2")
            ]
        );
        assert_eq!(
            kinds("..5"),
            [(SegmentKind::Phonetic, ".."), (SegmentKind::Number, "5")]
        );
    }

    #[test]
    fn domains() {
        assert!(valid_domain(b"x.com", true));
        assert!(valid_domain(b"a-b.co.uk", true));
        assert!(!valid_domain(b"ami.tumi", true));
        assert!(valid_domain(b"ami.tumi", false));
        assert!(!valid_domain(b"-a.com", true));
        assert!(!valid_domain(b"a..com", true));
        assert!(!valid_domain(b"com", true));
        assert!(!valid_domain(b"1.5", false));
    }
}
