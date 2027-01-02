use super::*;

/// Allocated sizes of a `State`. A frame fits when every need is at most the capacity;
/// only a need past capacity reallocates, at the next power of two, and capacity never
/// shrinks. Scroll-driven count oscillation therefore reallocates O(log max) times total
/// instead of on every change. Extra capacity is inert: shaders loop over the exact
/// counts in `Frame`, and dispatches are sized by the exact counts, never by capacity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Capacity {
    pub(super) size: [u32; 2],
    pub(super) nodes: u32,
    pub(super) glyphs: u32,
    pub(super) atlas_side: u32,
    /// Atlas pages allocated; the texture is `atlas_side` by `atlas_side * atlas_pages`.
    pub(super) atlas_pages: u32,
    /// Tile-list entries allocated; reported to shaders as `Frame::list_capacity`.
    pub(super) list: u32,
}

/// Tile-list entries a frame with `cmd_count` commands needs.
const fn list_needed(cmd_count: u32) -> u32 {
    let scaled = cmd_count.saturating_mul(LIST_ENTRIES_PER_NODE);
    if scaled > MIN_LIST_CAPACITY {
        scaled
    } else {
        MIN_LIST_CAPACITY
    }
}

impl Capacity {
    pub(super) const fn exact(
        size: [u32; 2],
        nodes: u32,
        glyphs: u32,
        atlas_side: u32,
        atlas_pages: u32,
    ) -> Self {
        Self {
            size,
            nodes,
            glyphs,
            atlas_side,
            atlas_pages,
            list: list_needed(nodes.saturating_add(glyphs)),
        }
    }

    pub(super) fn fits(
        &self,
        size: [u32; 2],
        nodes: u32,
        glyphs: u32,
        atlas_side: u32,
        atlas_pages: u32,
    ) -> bool {
        size[0] <= self.size[0]
            && size[1] <= self.size[1]
            && nodes <= self.nodes
            && glyphs <= self.glyphs
            && atlas_side <= self.atlas_side
            && atlas_pages <= self.atlas_pages
            && list_needed(nodes.saturating_add(glyphs)) <= self.list
    }

    /// Smallest capacity that fits the need and is at least this one, growing each
    /// exceeded dimension to the next power of two.
    pub(super) fn grown(
        &self,
        size: [u32; 2],
        nodes: u32,
        glyphs: u32,
        atlas_side: u32,
        atlas_pages: u32,
    ) -> Self {
        fn grow(capacity: u32, needed: u32) -> u32 {
            if needed <= capacity {
                capacity
            } else {
                needed.checked_next_power_of_two().unwrap_or(needed)
            }
        }
        Self {
            size: [grow(self.size[0], size[0]), grow(self.size[1], size[1])],
            nodes: grow(self.nodes, nodes),
            glyphs: grow(self.glyphs, glyphs),
            atlas_side: grow(self.atlas_side, atlas_side),
            atlas_pages: grow(self.atlas_pages, atlas_pages),
            list: grow(self.list, list_needed(nodes.saturating_add(glyphs))),
        }
    }
}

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
    /// Exact values of the last successful `load`; buffers may be larger (`capacity`).
    pub(super) size: [u32; 2],
    pub(super) levels: Vec<[u32; 2]>,
    pub(super) node_count: u32,
    pub(super) glyph_count: u32,
    pub(super) capacity: Capacity,
    pub(super) atlas_revisions: Vec<Option<u64>>,
    pub(super) glyph_revision: Option<u64>,
    pub(super) tiles: [u32; 2],
    /// Broadcast Frame buffer for the whole frame. Per-level ranges ride push words in
    /// measure/place, so counts changing per frame rewrite this one 32 B buffer only.
    // Kept alive for frame_id; never read directly.
    #[allow(dead_code)]
    pub(super) frame: Buffer<'d>,
    pub(super) frame_id: BindlessId<'d>,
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
    /// CPU mirrors of the uploaded buffer prefixes, for dirty-range uploads. A shadow
    /// shorter than the buffer means the tail is stale and must be rewritten on use.
    pub(super) node_shadow: Vec<contixion_layout::LayoutNode>,
    pub(super) paint_shadow: Vec<contixion_layout::Paint>,
    pub(super) order_shadow: Vec<u32>,
    pub(super) children_shadow: Vec<u32>,
    pub(super) slot_shadow: Vec<u32>,
    pub(super) glyph_shadow: Vec<GlyphRaw>,
    pub(super) clip_shadow: Vec<[f32; 4]>,
    pub(super) glyphs_pending: AtomicBool,
}

/// A host upload queued by `load`/`set_image`, recorded into the next draw's encoder so
/// all uploads ride that one submission instead of a submit+wait each. Data is owned
/// because the source (tree, scene, atlas) may change before the draw records it.
pub(super) enum PendingUpload<'d> {
    Buffer {
        buffer: Buffer<'d>,
        offset: u64,
        data: Vec<u8>,
    },
    Texture {
        texture: Texture<'d>,
        layout: TextureDataLayout,
        data: Vec<u8>,
    },
}

impl<'d> PendingUpload<'d> {
    pub(super) fn record(&self, encoder: &mut CommandEncoder<'d>) -> Result<(), RendererError> {
        match self {
            Self::Buffer {
                buffer,
                offset,
                data,
            } => {
                let len = u64::try_from(data.len()).unwrap_or(u64::MAX);
                let slice = BufferSlice::new(buffer, *offset, len)?;
                encoder.write_buffer(&slice, data.as_slice());
            }
            Self::Texture {
                texture,
                layout,
                data,
            } => {
                let region = TextureRegion::new(texture, *layout)?;
                encoder.write_texture(&region, data.as_slice());
            }
        }
        Ok(())
    }
}

pub struct Renderer<'d> {
    pub(super) device: Device<'d>,
    pub(super) queue: Queue<'d>,
    pub(super) pipelines: Pipelines<'d>,
    pub(super) image: Texture<'d>,
    pub(super) state: Option<State<'d>>,
    /// Uploads waiting for the next draw encoder. `RefCell` because `draw` takes
    /// `&self`; restored if encoding or submission fails, so shadows (advanced at
    /// `load`) never claim an upload the GPU did not receive.
    pub(super) pending_uploads: RefCell<Vec<PendingUpload<'d>>>,
}

#[cfg(test)]
mod tests {
    use super::Capacity;

    #[test]
    fn exact_capacity_fits_itself_and_anything_smaller() {
        let cap = Capacity::exact([1920, 1080], 10_000, 9_000, 2048, 2);
        assert!(cap.fits([1920, 1080], 10_000, 9_000, 2048, 2));
        // Scrolling to fewer visible glyphs, or a smaller window, reuses the state.
        assert!(cap.fits([800, 600], 10_000, 3_000, 2048, 1));
        assert!(!cap.fits([1920, 1080], 10_001, 9_000, 2048, 2));
        assert!(!cap.fits([1921, 1080], 10_000, 9_000, 2048, 2));
        assert!(!cap.fits([1920, 1080], 10_000, 9_000, 4096, 2));
    }

    #[test]
    fn growth_is_power_of_two_and_never_shrinks() {
        let cap = Capacity::exact([1920, 1080], 10_000, 9_000, 2048, 2);
        let grown = cap.grown([1920, 1080], 10_000, 9_001, 2048, 3);
        assert_eq!(grown.glyphs, 16_384);
        // The tile list grows as its own dimension, past the exact need.
        assert!(grown.list >= 19_001 * 128);
        assert!(grown.list.is_power_of_two());
        assert_eq!(grown.atlas_pages, 4);
        assert_eq!(grown.nodes, 10_000);
        assert_eq!(grown.size, [1920, 1080]);
        // Oscillation under the grown capacity fits without reallocating.
        assert!(grown.fits([1920, 1080], 10_000, 9_000, 2048, 2));
        assert!(grown.fits([1920, 1080], 10_000, 16_384, 2048, 4));
        assert_eq!(grown.grown([100, 100], 1, 1, 1, 1), grown);
        // Each size axis grows independently.
        assert_eq!(cap.grown([1921, 1080], 0, 0, 0, 0).size, [2048, 1080]);
    }

    #[test]
    fn growth_past_largest_power_of_two_is_exact() {
        let cap = Capacity::exact([1, 1], 1, 1, 1, 1);
        let needed = (1 << 31) + 1;
        assert_eq!(cap.grown([1, 1], needed, 0, 0, 0).nodes, needed);
    }
}
