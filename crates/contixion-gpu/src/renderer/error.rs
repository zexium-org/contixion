use ngpu::api::resource::TextureFormat;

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
    #[error("texture format {0:?} is not usable for this texture kind")]
    UnsupportedFormat(TextureFormat),
    #[error("workgroup count {count} exceeds the per-dimension limit")]
    WorkgroupCount { count: u32 },
    #[error("cannot clear {0}: size is not a multiple of 4")]
    ClearAlignment(&'static str),
    #[error(transparent)]
    Ngpu(#[from] ngpu::api::error::NgpuError),
}
