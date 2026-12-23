//! contixion-conformance: 仕様表の読み込みと検証。
//!
//! `cases/<component>.toml` および SDD 導出テストを実行し、`CONFORMANCE.md` を生成する。
#![allow(
    clippy::multiple_crate_versions,
    reason = "上流依存 (winit・ngpu・fontique 等) の重複版数で、本 crate では解消できない"
)]

mod accessibility;
mod appearance;
mod behavior;
pub mod derived;
mod error;
mod load;
mod measure;
mod registry;
mod report;
mod scene;
mod scene_views;
mod schema;
mod showcase;
mod showcase_display;
mod showcase_m9;
mod showcase_other;
mod showcase_panel;
mod token;

pub use derived::{
    check_no_derived_in_cases, verify_derived_a11y, verify_derived_keyboard_intents,
};
pub use error::ConformanceError;
pub use report::{
    BindingSummary, ComponentResult, binding_summary, check_dimensions, generate_conformance_md,
    run_cases_conformance, run_spec_conformance, version_mismatches,
};
pub use scene::{SceneReport, run_scene_comparison};
