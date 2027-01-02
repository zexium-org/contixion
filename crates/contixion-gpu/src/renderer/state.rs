use super::*;

pub(super) struct Pipelines<'d> {
    pub(super) measure: ComputePipeline<'d>,
    pub(super) place: ComputePipeline<'d>,
    pub(super) clip: ComputePipeline<'d>,
    pub(super) emit: ComputePipeline<'d>,
    pub(super) emit_glyph: ComputePipeline<'d>,
    pub(super) bin_count: ComputePipeline<'d>,
    pub(super) scan: ComputePipeline<'d>,
    pub(super) bin_fill: ComputePipeline<'d>,
    pub(super) bin_sort: ComputePipeline<'d>,
    pub(super) raster: ComputePipeline<'d>,
}

/// Cached bindless ids, one per resource in the access its stages declare.
pub(super) struct Ids<'d> {
    pub(super) nodes: BindlessId<'d>,
    pub(super) paints: BindlessId<'d>,
    pub(super) order: BindlessId<'d>,
    pub(super) children: BindlessId<'d>,
    pub(super) natural: BindlessId<'d>,
    pub(super) rects: BindlessId<'d>,
    pub(super) clips: BindlessId<'d>,
    pub(super) cmds: BindlessId<'d>,
    pub(super) slots: BindlessId<'d>,
    pub(super) glyphs: BindlessId<'d>,
    pub(super) glyph_clips: BindlessId<'d>,
    pub(super) atlas: BindlessId<'d>,
    pub(super) tile_count: BindlessId<'d>,
    pub(super) tile_start: BindlessId<'d>,
    pub(super) tile_list: BindlessId<'d>,
    pub(super) stats: BindlessId<'d>,
    pub(super) target: BindlessId<'d>,
}

pub(super) struct State<'d> {
    pub(super) size: [u32; 2],
    pub(super) levels: Vec<[u32; 2]>,
    pub(super) node_count: u32,
    pub(super) glyph_count: u32,
    pub(super) atlas_side: u32,
    pub(super) atlas_revision: Option<u64>,
    pub(super) glyph_revision: Option<u64>,
    pub(super) tiles: [u32; 2],
    /// Broadcast Frame buffers: index 0 = whole frame, l+1 = level l.
    /// Frame is 40 B = 10 words, over the 8-word push-constant limit, so it
    /// rides a Broadcast slot instead of push words.
    // Kept alive for frame_ids; never read directly.
    #[allow(dead_code)]
    pub(super) frames: Vec<Buffer<'d>>,
    pub(super) frame_ids: Vec<BindlessId<'d>>,
    pub(super) nodes: Buffer<'d>,
    pub(super) paints: Buffer<'d>,
    pub(super) order: Buffer<'d>,
    pub(super) children: Buffer<'d>,
    pub(super) natural: Buffer<'d>,
    pub(super) rects: Buffer<'d>,
    pub(super) clips: Buffer<'d>,
    pub(super) cmds: Buffer<'d>,
    pub(super) slots: Buffer<'d>,
    pub(super) glyphs: Buffer<'d>,
    pub(super) glyph_clips: Buffer<'d>,
    pub(super) atlas: Texture<'d>,
    pub(super) tile_count: Buffer<'d>,
    pub(super) tile_start: Buffer<'d>,
    pub(super) tile_list: Buffer<'d>,
    pub(super) stats: Buffer<'d>,
    pub(super) target: Texture<'d>,
    pub(super) ids: Ids<'d>,
    pub(super) slot_shadow: Vec<u32>,
    pub(super) glyph_shadow: Vec<GlyphRaw>,
    pub(super) clip_shadow: Vec<[f32; 4]>,
    pub(super) glyphs_pending: AtomicBool,
}

pub struct Renderer<'d> {
    pub(super) device: Device<'d>,
    pub(super) queue: Queue<'d>,
    pub(super) pipelines: Pipelines<'d>,
    pub(super) image: Texture<'d>,
    pub(super) state: Option<State<'d>>,
}
