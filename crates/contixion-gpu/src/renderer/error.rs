//! `Renderer` の失敗。

/// 未 `load` での描画、パス数の超過、未知のパス名、デバイスのポーリングとバッファ読み戻しの失敗。
#[derive(Debug, thiserror::Error)]
pub enum RendererError {
    #[error("`load` が呼ばれていない")]
    NotLoaded,
    #[error("パス数 {count} が `STAGES` の長さを超えた")]
    StageCount { count: usize },
    #[error("未知のパス名 {0:?}")]
    UnknownStage(String),
    #[error(transparent)]
    Poll(#[from] wgpu::PollError),
    #[error(transparent)]
    Map(#[from] wgpu::BufferAsyncError),
    #[error(transparent)]
    MappedRange(#[from] wgpu::MapRangeError),
    #[error("バッファのマップが完了しなかった")]
    MapIncomplete,
}
