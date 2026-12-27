#![forbid(unsafe_code)]
pub mod ask;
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

/// Goes into every record. A version opens only its own ledgers, and `lunna carry` takes older
/// ones over. So raise the number in Cargo.toml whenever a verdict or message can change.
pub const VERSION: &str = concat!("lunna-", env!("CARGO_PKG_VERSION"));
