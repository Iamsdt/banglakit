//! Word scanner: one pass over the chars, tokens borrow the input.

use unicode_normalization::char::is_combining_mark;

use crate::abbrev::is_abbreviation;
use crate::chars::{ZWJ, ZWNJ, is_digit, is_other, is_punct, is_word_char, script};
use crate::config::{Config, RuleId};
use crate::tokenizer::{Token, TokenKind};
use crate::web;
use banglakit_core::emoji;

/// Splits `text` into word tokens (see [`crate::words`]).
pub(crate) fn split<'a>(text: &'a str, cfg: &Config) -> Vec<Token<'a>> {
    let mut out = Vec::with_capacity(text.len() / 8);
    let (mut i, mut ci) = (0usize, 0usize);
    let mut prev: Option<char> = None;
    while let Some(rest) = text.get(i..) {
        let Some(c) = rest.chars().next() else {
            break;
        };
        if c.is_whitespace() {
            i += c.len_utf8();
            ci += 1;
            prev = Some(c);
            continue;
        }
        let (n, kind) = next_token(rest, c, prev, cfg);
        let tok = rest.get(..n).filter(|t| !t.is_empty()).unwrap_or_else(|| {
            // Never reached (every branch consumes at least `c`); stay total anyway.
            rest.get(..c.len_utf8()).unwrap_or(rest)
        });
        let chars = tok.chars().count();
        if kind != TokenKind::Punct || cfg.punct {
            out.push(Token {
                text: tok,
                kind,
                start: i,
                end: i + tok.len(),
                char_start: ci,
                char_end: ci + chars,
            });
        }
        i += tok.len();
        ci += chars;
        prev = tok.chars().next_back();
    }
    out
}

/// Length and kind of the token that starts with `c` at the start of `rest`.
/// `prev` is the char before it.
fn next_token(rest: &str, c: char, prev: Option<char>, cfg: &Config) -> (usize, TokenKind) {
    let len = c.len_utf8();
    let next = rest.get(len..).and_then(|r| r.chars().next());
    if cfg.is_enabled(RuleId::Urls)
        && web::may_start_url(c)
        && !prev.is_some_and(|p| p.is_ascii_alphanumeric())
    {
        if let Some(n) = web::url_len(rest) {
            return (n, TokenKind::Url);
        }
    }
    if cfg.is_enabled(RuleId::Emails)
        && web::may_start_email(c)
        && !prev.is_some_and(web::is_address_char)
    {
        if let Some(n) = web::email_len(rest) {
            return (n, TokenKind::Email);
        }
    }
    if cfg.is_enabled(RuleId::Emoji) && emoji::may_start(c, next) {
        if let Some(n) = emoji::cluster_len(rest) {
            return (n, TokenKind::Emoji);
        }
    }
    if is_word_char(c) {
        return word_len(rest, cfg);
    }
    if is_punct(c) {
        if c == '.' {
            return (
                rest.bytes().take_while(|b| *b == b'.').count(),
                TokenKind::Punct,
            );
        }
        return (len, TokenKind::Punct);
    }
    if is_other(c) {
        return (len, TokenKind::Other);
    }
    // A symbol keeps the combining marks that follow it (`©\u{FE0F}` with emoji off).
    let marks: usize = rest.get(len..).map_or(0, |r| {
        r.chars()
            .take_while(|m| is_combining_mark(*m))
            .map(char::len_utf8)
            .sum()
    });
    (len + marks, TokenKind::Symbol)
}

/// Length and kind (Word or Number) of the word starting at `rest`, whose
/// first char is a word char.
fn word_len(rest: &str, cfg: &Config) -> (usize, TokenKind) {
    let split_scripts = cfg.is_enabled(RuleId::SplitScripts);
    let numbers = cfg.is_enabled(RuleId::Numbers);
    let apostrophes = cfg.is_enabled(RuleId::Apostrophes);
    let hyphenated = cfg.is_enabled(RuleId::Hyphenated);
    let letter_like = |ch: Option<char>| ch.is_some_and(|x| is_word_char(x) && !is_digit(x));

    let mut end = 0;
    let mut prev: Option<char> = None;
    let mut current = None;
    let mut letters = false;
    let mut it = rest.char_indices().peekable();
    while let Some((k, c)) = it.next() {
        let len = c.len_utf8();
        if is_word_char(c) {
            if split_scripts {
                if let Some(s) = script(c) {
                    if current.is_some_and(|p| p != s) {
                        break;
                    }
                    current = Some(s);
                }
            }
            letters |= !is_digit(c);
            end = k + len;
            prev = Some(c);
            continue;
        }
        let next = it.peek().map(|(_, n)| *n);
        let joins = match c {
            ZWJ | ZWNJ => letter_like(prev),
            ',' | '.' => numbers && prev.is_some_and(is_digit) && next.is_some_and(is_digit),
            '\'' | '\u{2019}' => apostrophes && letter_like(prev) && letter_like(next),
            '-' | '\u{2010}' => hyphenated && letter_like(prev) && letter_like(next),
            _ => false,
        };
        if !joins {
            break;
        }
        end = k + len;
        prev = Some(c);
    }
    let word = rest.get(..end).unwrap_or("");
    if cfg.is_enabled(RuleId::Abbreviations)
        && rest.get(end..).is_some_and(|r| r.starts_with('.'))
        && is_abbreviation(word, &cfg.abbreviations)
    {
        return (end + 1, TokenKind::Word);
    }
    let kind = if letters {
        TokenKind::Word
    } else {
        TokenKind::Number
    };
    (end, kind)
}
