//! Verhoeff check digit (J. Verhoeff, "Error Detecting Decimal Codes", 1969),
//! used by Aadhaar for its 12th digit.
//!
//! Written from the published description: multiplication table `D` of the
//! dihedral group D5, permutation table `P` (row `i` = the base permutation
//! applied `i` times) and inverse table `INV`. The check passes when folding all
//! digits, rightmost first, ends in 0.

/// Multiplication in D5.
const D: [[u8; 10]; 10] = [
    [0, 1, 2, 3, 4, 5, 6, 7, 8, 9],
    [1, 2, 3, 4, 0, 6, 7, 8, 9, 5],
    [2, 3, 4, 0, 1, 7, 8, 9, 5, 6],
    [3, 4, 0, 1, 2, 8, 9, 5, 6, 7],
    [4, 0, 1, 2, 3, 9, 5, 6, 7, 8],
    [5, 9, 8, 7, 6, 0, 4, 3, 2, 1],
    [6, 5, 9, 8, 7, 1, 0, 4, 3, 2],
    [7, 6, 5, 9, 8, 2, 1, 0, 4, 3],
    [8, 7, 6, 5, 9, 3, 2, 1, 0, 4],
    [9, 8, 7, 6, 5, 4, 3, 2, 1, 0],
];

/// Position-dependent permutations (period 8).
const P: [[u8; 10]; 8] = [
    [0, 1, 2, 3, 4, 5, 6, 7, 8, 9],
    [1, 5, 7, 6, 2, 8, 3, 0, 9, 4],
    [5, 8, 0, 3, 7, 9, 6, 1, 4, 2],
    [8, 9, 1, 6, 0, 4, 3, 5, 2, 7],
    [9, 4, 5, 3, 1, 2, 6, 8, 7, 0],
    [4, 2, 8, 6, 5, 7, 3, 9, 0, 1],
    [2, 7, 9, 3, 8, 0, 6, 4, 1, 5],
    [7, 0, 4, 6, 9, 1, 3, 2, 5, 8],
];

/// Inverse in D5.
#[cfg(test)]
const INV: [u8; 10] = [0, 4, 3, 2, 1, 5, 6, 7, 8, 9];

/// Folds ASCII digits (rightmost first) with `offset` added to each position.
/// Returns `None` if `digits` has a non-digit byte.
fn fold(digits: &[u8], offset: usize) -> Option<u8> {
    let mut c = 0u8;
    for (i, b) in digits.iter().rev().enumerate() {
        let n = usize::from(b.checked_sub(b'0').filter(|n| *n <= 9)?);
        let p = P.get((i + offset) % 8)?.get(n)?;
        c = *D.get(usize::from(c))?.get(usize::from(*p))?;
    }
    Some(c)
}

/// True if the ASCII digit string `digits` (check digit last) passes.
/// Empty or non-digit input fails.
pub(crate) fn is_valid(digits: &[u8]) -> bool {
    !digits.is_empty() && fold(digits, 0) == Some(0)
}

/// The check digit to append to the ASCII digit string `digits`.
#[cfg(test)]
pub(crate) fn check_digit(digits: &[u8]) -> Option<u8> {
    let c = fold(digits, 1)?;
    INV.get(usize::from(c)).map(|d| b'0' + d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn published_examples() {
        // Worked examples from the published algorithm descriptions.
        assert_eq!(check_digit(b"236"), Some(b'3'));
        assert!(is_valid(b"2363"));
        assert_eq!(check_digit(b"12345"), Some(b'1'));
        assert!(is_valid(b"123451"));
        assert_eq!(check_digit(b"123456789012"), Some(b'0'));
        assert!(!is_valid(b"2364"));
    }

    #[test]
    fn rejects_non_digits_and_empty() {
        assert!(!is_valid(b""));
        assert!(!is_valid(b"23a3"));
        assert_eq!(check_digit(b"2x"), None);
    }

    #[test]
    fn detects_every_single_digit_error_and_adjacent_swap() {
        // A constructed 11-digit body, not a real Aadhaar number.
        let mut n = b"98765432101".to_vec();
        n.push(check_digit(&n).unwrap());
        assert!(is_valid(&n));
        for i in 0..n.len() {
            for d in b'0'..=b'9' {
                if d != n[i] {
                    let mut m = n.clone();
                    m[i] = d;
                    assert!(!is_valid(&m), "single error at {i} not detected");
                }
            }
            if i + 1 < n.len() && n[i] != n[i + 1] {
                let mut m = n.clone();
                m.swap(i, i + 1);
                assert!(!is_valid(&m), "swap at {i} not detected");
            }
        }
    }
}
