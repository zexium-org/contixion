//! Spectrum 2 アイコン。
//!
//! `build.rs` が `data/workflow/*.svg` を `IconName` と `IconData` へ変換する。

/// 塗りつぶす 1 つのパス。座標は `IconData::view_box` の空間。
/// `matrix` は SVG の `[a, b, c, d, e, f]` (x' = a·x + c·y + e, y' = b·x + d·y + f)。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Layer {
    pub d: &'static str,
    pub opacity: f32,
    pub matrix: [f32; 6],
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IconData {
    pub view_box: [f32; 2],
    pub layers: &'static [Layer],
}

include!(concat!(env!("OUT_DIR"), "/icons.rs"));
