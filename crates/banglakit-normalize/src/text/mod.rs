//! Text rules: digits, punctuation, whitespace.

mod digits;
mod punctuation;
mod whitespace;

pub use digits::DigitsRule;
pub use punctuation::PunctuationRule;
pub use whitespace::WhitespaceRule;
