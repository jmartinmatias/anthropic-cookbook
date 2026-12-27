#![forbid(unsafe_code)]
pub mod engine;
pub mod export;
pub mod json;
pub mod kernel;
pub mod ledger;
pub mod library;
pub mod shelf;
pub mod sha256;
pub mod signature;
pub mod syntax;

/// Goes into every record. Raise it whenever a verdict or message can change.
pub const VERSION: &str = "lunna-0.19.0";
