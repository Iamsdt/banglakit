//! Web rules: e-mail addresses, URLs, emoji.

mod email;
mod emoji;
mod url;

pub use email::EmailRule;
pub use emoji::EmojiRule;
pub use url::UrlRule;
