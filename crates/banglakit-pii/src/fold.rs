//! Folds Bengali digits ০-৯ (U+09E6–U+09EF) to ASCII 0-9 and maps offsets back.
//!
//! Folding is 1:1 per char: every char of the original becomes exactly one char
//! of the folded text, so char offsets are the same in both. Byte offsets differ
//! (a Bengali digit is 3 bytes in UTF-8, an ASCII digit 1), so the folded text
//! keeps a table from each folded byte offset to the original byte offset.

use std::borrow::Cow;

/// Text with Bengali digits as ASCII, plus the offset map back to the original.
#[derive(Debug)]
pub(crate) struct Folded<'a> {
    text: Cow<'a, str>,
    /// `map[i]` = original byte offset of folded byte offset `i`; length is
    /// `text.len() + 1`. `None` when nothing was folded (offsets are equal).
    map: Option<Vec<usize>>,
}

fn bengali_digit_value(c: char) -> Option<u8> {
    match c {
        '\u{09E6}'..='\u{09EF}' => u8::try_from(c as u32 - 0x09E6).ok(),
        _ => None,
    }
}

impl<'a> Folded<'a> {
    /// Folds `original`. Borrows it when it has no Bengali digit.
    pub(crate) fn new(original: &'a str) -> Self {
        if !original.chars().any(|c| bengali_digit_value(c).is_some()) {
            return Self {
                text: Cow::Borrowed(original),
                map: None,
            };
        }
        let mut text = String::with_capacity(original.len());
        let mut map = Vec::with_capacity(original.len() + 1);
        for (i, c) in original.char_indices() {
            let folded = bengali_digit_value(c).map_or(c, |v| char::from(b'0' + v));
            for _ in 0..folded.len_utf8() {
                map.push(i);
            }
            text.push(folded);
        }
        map.push(original.len());
        Self {
            text: Cow::Owned(text),
            map: Some(map),
        }
    }

    /// The folded text.
    pub(crate) fn as_str(&self) -> &str {
        &self.text
    }

    /// The original byte offset of folded byte offset `i` (a char boundary of
    /// the folded text, or its length). Out-of-range input maps to the end.
    pub(crate) fn original_offset(&self, i: usize) -> usize {
        match &self.map {
            None => i,
            Some(map) => map
                .get(i)
                .or_else(|| map.last())
                .copied()
                .unwrap_or_default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_bengali_digit_is_borrowed() {
        let f = Folded::new("আমার নম্বর 01712345678");
        assert!(matches!(f.text, Cow::Borrowed(_)));
        assert_eq!(f.original_offset(5), 5);
    }

    #[test]
    fn folds_bengali_digits_only() {
        let f = Folded::new("০১২৩৪৫৬৭৮৯ \u{0967}");
        assert_eq!(f.as_str(), "0123456789 \u{0967}", "Devanagari ১ stays");
    }

    #[test]
    fn bengali_digit_offsets() {
        // "ফোন: ০১৭" — ফ ো ন are 3 bytes each, ':' and ' ' 1 byte, digits 3 bytes.
        let original = "ফোন: ০১৭ x";
        let f = Folded::new(original);
        assert_eq!(f.as_str(), "ফোন: 017 x");
        let start = f.as_str().find('0').unwrap();
        let end = start + 3;
        let (os, oe) = (f.original_offset(start), f.original_offset(end));
        assert_eq!(&original[os..oe], "০১৭");
        assert_eq!(f.original_offset(f.as_str().len()), original.len());
        // Char counts agree between folded and original.
        assert_eq!(
            f.as_str()[..start].chars().count(),
            original[..os].chars().count()
        );
    }

    #[test]
    fn out_of_range_maps_to_end() {
        let f = Folded::new("১");
        assert_eq!(f.original_offset(99), 3);
    }
}
