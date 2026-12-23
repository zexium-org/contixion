//! `Renderer` の失敗。

/// 未 `load` での描画、パス数の超過、未知のパス名、グリフの所属ノード範囲外、
/// bindless id の取得失敗、ngpu の失敗。
#[derive(Debug, thiserror::Error)]
pub enum RendererError {
    #[error("`load` が呼ばれていない")]
    NotLoaded,
    #[error("パス数 {count} が `STAGES` の長さを超えた")]
    StageCount { count: usize },
    #[error("未知のパス名 {0:?}")]
    UnknownStage(String),
    #[error("グリフの所属ノード {node} がノード数 {node_count} の範囲外")]
    GlyphNode { node: u32, node_count: usize },
    #[error("{0} の bindless id を取得できない")]
    MissingBindlessId(&'static str),
    #[error(transparent)]
    Ngpu(#[from] ngpu::api::NgpuError),
}
