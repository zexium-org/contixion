//! contixion-conformance: 仕様表の読み込みと検証。
//!
//! `spec/<component>.toml` を読み込み、§3 の 5 項目（寸法・色・挙動・外観・アクセシビリティ）の
//! 表駆動テストを実行し、`CONFORMANCE.md` を生成する。
#![allow(
    clippy::multiple_crate_versions,
    reason = "上流依存 (winit・wgpu・fontique 等) の重複版数で、本 crate では解消できない"
)]

mod accessibility;
mod appearance;
mod behavior;
mod error;
mod load;
mod report;
mod schema;
mod token;

pub use error::ConformanceError;
pub use report::{
    ComponentResult, check_dimensions, generate_conformance_md, run_spec_conformance,
    version_mismatches,
};
