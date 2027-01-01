#[derive(Debug, thiserror::Error)]
pub enum RendererError {
    #[error("`load` has not been called")]
    NotLoaded,
    #[error("pass count {count} exceeds the length of `STAGES`")]
    StageCount { count: usize },
    #[error("unknown pass name {0:?}")]
    UnknownStage(String),
    #[error("glyph node {node} is out of range for {node_count} nodes")]
    GlyphNode { node: u32, node_count: usize },
    #[error("cannot get the bindless id of {0}")]
    MissingBindlessId(&'static str),
    #[error(transparent)]
    Ngpu(#[from] ngpu::api::NgpuError),
}
