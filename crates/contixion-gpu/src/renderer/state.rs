use super::*;

pub(super) struct Pipelines {
    pub(super) measure: ComputePipeline,
    pub(super) place: ComputePipeline,
    pub(super) clip: ComputePipeline,
    pub(super) emit: ComputePipeline,
    pub(super) emit_glyph: ComputePipeline,
    pub(super) bin_count: ComputePipeline,
    pub(super) scan: ComputePipeline,
    pub(super) bin_fill: ComputePipeline,
    pub(super) bin_sort: ComputePipeline,
    pub(super) raster: ComputePipeline,
}

/// Cached bindless ids, one per resource in the access its stages declare.
pub(super) struct Ids {
    pub(super) nodes: BindlessId,
    pub(super) paints: BindlessId,
    pub(super) order: BindlessId,
    pub(super) children: BindlessId,
    pub(super) natural: BindlessId,
    pub(super) rects: BindlessId,
    pub(super) clips: BindlessId,
    pub(super) cmds: BindlessId,
    pub(super) slots: BindlessId,
    pub(super) glyphs: BindlessId,
    pub(super) glyph_clips: BindlessId,
    pub(super) atlas: BindlessId,
    pub(super) tile_count: BindlessId,
    pub(super) tile_start: BindlessId,
    pub(super) tile_list: BindlessId,
    pub(super) stats: BindlessId,
    pub(super) target: BindlessId,
}

pub(super) struct State {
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
    pub(super) frames: Vec<Buffer>,
    pub(super) frame_ids: Vec<BindlessId>,
    pub(super) nodes: Buffer,
    pub(super) paints: Buffer,
    pub(super) order: Buffer,
    pub(super) children: Buffer,
    pub(super) natural: Buffer,
    pub(super) rects: Buffer,
    pub(super) clips: Buffer,
    pub(super) cmds: Buffer,
    pub(super) slots: Buffer,
    pub(super) glyphs: Buffer,
    pub(super) glyph_clips: Buffer,
    pub(super) atlas: Texture,
    pub(super) tile_count: Buffer,
    pub(super) tile_start: Buffer,
    pub(super) tile_list: Buffer,
    pub(super) stats: Buffer,
    pub(super) target: Texture,
    pub(super) ids: Ids,
    /// 前回書き込んだ内容。差分書き込みの比較元。
    pub(super) slot_shadow: Vec<u32>,
    pub(super) glyph_shadow: Vec<GlyphRaw>,
    pub(super) clip_shadow: Vec<[f32; 4]>,
    /// `emit_glyph` で命令を展開し直す必要がある。
    pub(super) glyphs_pending: AtomicBool,
}

pub struct Renderer {
    pub(super) device: Device,
    pub(super) queue: Queue,
    pub(super) pipelines: Pipelines,
    /// `FillSource::Image` のノードが描く画像。未設定の間は透明な 1 画素。
    pub(super) image: Texture,
    pub(super) state: Option<State>,
}
