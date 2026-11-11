//! Spectrum トークン。
//!
//! `build.rs` が `@adobe/spectrum-tokens` の JSON から生成した定数列挙と
//! 解決関数を含む。

pub mod generated {
    include!(concat!(env!("OUT_DIR"), "/tokens.rs"));
}

pub use generated::*;
