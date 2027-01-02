use std::cell::RefCell;
use std::mem::size_of;
use std::sync::atomic::{AtomicBool, Ordering};

use contixion_layout::Tree;
use contixion_text::Scene;
use std::num::{NonZeroU32, NonZeroU64};

use ngpu::api::device::{Device, Queue, SlotPolicy, SubmissionIndex};
use ngpu::api::encoder::{
    BoundSignature, BufferUse, CommandBuffer, CommandEncoder, CommandEncoderDesc, ComputePass,
    ComputePassDesc, PushWords, ResourceUse, TextureUse, WorkgroupCount,
};
use ngpu::api::pipeline::{AnySignature, ComputePipelineDesc};
use ngpu::api::resource::{
    AnyAccess, AnyBufferKind, AnyCategory, AnyTextureKind, BroadcastKind, BroadcastPlacement,
    BufferDesc, BufferSlice, BufferUsage, DirectInterpolatedKind, DirectKind, Extent2D,
    InterpolatedKind, MemoryPlacement, MipLevels, ResourceAccess, SampledFormat, ScatteredKind,
    StorageFormat, TextureDataLayout, TextureDesc, TextureFlags, TextureFormat, TextureKind,
    TextureRegion,
};
use ngpu::api::shader::{ComputeStage, ShaderDesc};

/// Erased-kind buffer on device brand `'d`: the kind is proven at creation and erased for
/// storage; the brand is never erased.
type Buffer<'d> = ngpu::api::resource::Buffer<'d, AnyBufferKind>;
/// Erased-kind texture on device brand `'d`.
type Texture<'d> = ngpu::api::resource::Texture<'d, AnyTextureKind>;
/// Erased bindless id on device brand `'d`.
type BindlessId<'d> = ngpu::api::resource::BindlessId<'d, AnyCategory, AnyAccess>;
/// Erased-signature compute pipeline on device brand `'d`.
type ComputePipeline<'d> = ngpu::api::pipeline::ComputePipeline<'d, AnySignature>;

use crate::num::{u32_f32, usize_u32};
use crate::trace::trace;

macro_rules! shader_source {
    ($entry:literal) => {
        concat!(
            include_str!("../shader/common.slang"),
            include_str!(concat!("../", $entry))
        )
    };
}

mod create;
mod draw;
mod error;
mod glyphs;
mod helpers;
mod state;
#[cfg(feature = "test-support")]
mod test_support;
mod types;

pub use error::RendererError;
use glyphs::{
    CLIP_CHUNK, GLYPH_CHUNK, INDEX_CHUNK, NODE_CHUNK, PAINT_CHUNK, SLOT_CHUNK, upload_changed,
    upload_changed_encoded,
};
pub use glyphs::{GlyphRaw, pack_glyphs};
use helpers::{
    blank_image, buffer_id, dispatch, groups_count, pipeline, split_groups, storage, texture,
    texture_id,
};
pub use state::Renderer;
use state::{Capacity, Ids, PendingUpload, Pipelines, State};
use types::gpu_types::Frame;
use types::{GPU_TYPES, gpu_types};

const TILE: u32 = 16;
const MIN_LIST_CAPACITY: u32 = 1 << 20;
const LIST_ENTRIES_PER_NODE: u32 = 128;
const WORKGROUP: u32 = 64;
const MAX_GROUPS: u32 = 65535;
pub const STAGES: [&str; 9] = [
    "measure",
    "place",
    "clip",
    "emit",
    "bin_count",
    "scan",
    "bin_fill",
    "bin_sort",
    "raster",
];

#[cfg(test)]
mod stride_tests {
    use super::gpu_types;

    /// Audits storage strides: types that differ from host size (Node/Paint/GlyphRaw) need explicit
    /// encoding.
    #[test]
    fn storage_strides_match_buffer_allocation() {
        let stride = |t: &ngpu::api::reflection::GpuType<'_>| t.storage_stride().expect("stride");
        assert_eq!(stride(&gpu_types::LayoutNode::GPU_TYPE), 144);
        assert_eq!(stride(&gpu_types::Paint::GPU_TYPE), 112);
        assert_eq!(stride(&gpu_types::LayoutRect::GPU_TYPE), 16);
        assert_eq!(stride(&gpu_types::ClipRect::GPU_TYPE), 20);
        assert_eq!(stride(&gpu_types::Cmd::GPU_TYPE), 176);
        assert_eq!(stride(&gpu_types::GlyphRaw::GPU_TYPE), 32);
        assert_eq!(stride(&gpu_types::Frame::GPU_TYPE), 32);
    }
}
