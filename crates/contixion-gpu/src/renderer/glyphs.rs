//! Compact 32 B glyph commands and dirty-range uploads. `emit_glyph` expands them to 176 B draw
//! commands.

use std::collections::HashMap;
use std::mem::size_of;
use std::ops::Range;

use bytemuck::{Pod, Zeroable};
use contixion_text::GlyphInstance;

use super::RendererError;
use crate::num::{f32_u32, u32_u16, unit_u8, usize_u32};

/// Diff granularity in glyphs (32 x 32 B = 1024 B).
pub(super) const GLYPH_CHUNK: usize = 32;
pub(super) const CLIP_CHUNK: usize = 64;
pub(super) const SLOT_CHUNK: usize = 256;
/// Same ~1 KiB granularity for tree buffers (LayoutNode 124 B, Paint 104 B, index 4 B).
pub(super) const NODE_CHUNK: usize = 8;
pub(super) const PAINT_CHUNK: usize = 8;
pub(super) const INDEX_CHUNK: usize = 256;
/// Changed chunks at most this far apart are merged into one write.
const MERGE_GAP_CHUNKS: usize = 2;

/// Mirrors the shader's `GlyphRaw`. Fields pack two 16-bit values; atlas sides never exceed 16384,
/// so they cannot saturate. `color` is straight-alpha RGBA8 with R in the low byte.
#[derive(Debug, Clone, Copy, PartialEq, Pod, Zeroable)]
#[repr(C)]
pub struct GlyphRaw {
    pub origin: [f32; 2],
    pub size: u32,
    pub atlas: u32,
    pub color: u32,
    pub clip: u32,
    pub dest: u32,
    /// SPIR-V std430 rounds the ArrayStride of structs with float2 up to 8; at 28 B only Vulkan
    /// would
    /// read with stride 32 and misalign.
    pub pad: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GlyphPack {
    pub slots: Vec<u32>,
    pub glyphs: Vec<GlyphRaw>,
    pub clips: Vec<[f32; 4]>,
}

fn pack_pair(low: u32, high: u32) -> u32 {
    u32::from(u32_u16(low)) | (u32::from(u32_u16(high)) << 16)
}

#[derive(Default)]
struct ClipTable {
    list: Vec<[f32; 4]>,
    index: HashMap<[u32; 4], u32>,
    last: Option<([u32; 4], u32)>,
}

impl ClipTable {
    fn intern(&mut self, clip: [f32; 4]) -> u32 {
        let bits = clip.map(f32::to_bits);
        if let Some((key, id)) = self.last
            && key == bits
        {
            return id;
        }
        let Self { list, index, last } = self;
        let id = *index.entry(bits).or_insert_with(|| {
            list.push(clip);
            usize_u32(list.len()) - 1
        });
        *last = Some((bits, id));
        id
    }
}

/// Node `i`'s command is at `slots[i]`, followed by its glyphs in `glyphs` order.
/// Atlas pages stack vertically in one texture: page `p` starts at y `p * atlas_side`.
pub fn pack_glyphs(
    node_count: usize,
    atlas_side: u32,
    glyphs: &[GlyphInstance],
) -> Result<GlyphPack, RendererError> {
    let mut counts = vec![0u32; node_count];
    for g in glyphs {
        let owner = g.node as usize;
        let Some(count) = counts.get_mut(owner) else {
            return Err(RendererError::GlyphNode {
                node: g.node,
                node_count,
            });
        };
        *count += 1;
    }
    let mut slots = Vec::with_capacity(node_count);
    let mut before = 0u32;
    for (i, count) in counts.iter().enumerate() {
        slots.push(usize_u32(i) + before);
        before += count;
    }
    let mut next: Vec<u32> = slots.iter().map(|s| s + 1).collect();
    let mut table = ClipTable::default();
    let packed = glyphs
        .iter()
        .filter_map(|g| {
            let at = next.get_mut(g.node as usize)?;
            let dest = *at;
            *at += 1;
            Some(GlyphRaw {
                origin: [g.quad[0], g.quad[1]],
                size: pack_pair(
                    f32_u32(g.quad[2] - g.quad[0]),
                    f32_u32(g.quad[3] - g.quad[1]),
                ),
                atlas: pack_pair(g.atlas[0], g.page * atlas_side + g.atlas[1]),
                color: u32::from_le_bytes(g.color.map(unit_u8)),
                clip: table.intern(g.clip),
                dest,
                pad: 0,
            })
        })
        .collect();
    Ok(GlyphPack {
        slots,
        glyphs: packed,
        clips: table.list,
    })
}

/// Element ranges of `new` that differ from `old`, compared per `chunk`; nearby ranges are merged.
fn dirty_ranges<T: Pod>(old: &[T], new: &[T], chunk: usize) -> Vec<Range<usize>> {
    let chunk = chunk.max(1);
    let mut ranges: Vec<Range<usize>> = Vec::new();
    for start in (0..new.len()).step_by(chunk) {
        let end = (start + chunk).min(new.len());
        let same = match (old.get(start..end), new.get(start..end)) {
            (Some(a), Some(b)) => {
                bytemuck::cast_slice::<T, u8>(a) == bytemuck::cast_slice::<T, u8>(b)
            }
            _ => false,
        };
        if same {
            continue;
        }
        match ranges.last_mut() {
            Some(last) if start - last.end <= MERGE_GAP_CHUNKS * chunk => last.end = end,
            _ => ranges.push(start..end),
        }
    }
    ranges
}

/// Queues only the ranges of `fresh` that differ from `shadow` as pending uploads for
/// the next draw encoder. `shadow` is left unchanged on failure.
pub(super) fn upload_changed<'d, T: Pod>(
    pending: &mut Vec<super::PendingUpload<'d>>,
    buffer: &super::Buffer<'d>,
    shadow: &mut Vec<T>,
    fresh: Vec<T>,
    chunk: usize,
) -> Result<bool, RendererError> {
    let ranges = dirty_ranges(shadow, &fresh, chunk);
    for range in &ranges {
        if let Some(part) = fresh.get(range.clone()) {
            pending.push(super::PendingUpload::Buffer {
                buffer: buffer.clone(),
                offset: (range.start * size_of::<T>()) as u64,
                data: bytemuck::cast_slice(part).to_vec(),
            });
        }
    }
    *shadow = fresh;
    Ok(!ranges.is_empty())
}

/// `upload_changed` for types whose storage stride must be encoded.
pub(super) fn upload_changed_encoded<'d, T: Pod>(
    pending: &mut Vec<super::PendingUpload<'d>>,
    buffer: &super::Buffer<'d>,
    shadow: &mut Vec<T>,
    fresh: Vec<T>,
    chunk: usize,
    gpu_type: &ngpu::api::reflection::GpuType<'_>,
) -> Result<bool, RendererError> {
    let stride = gpu_type.storage_stride()?;
    // Encode every range before queueing any, so a failure queues nothing.
    let ranges = dirty_ranges(shadow, &fresh, chunk);
    let mut encoded = Vec::with_capacity(ranges.len());
    for range in &ranges {
        if let Some(part) = fresh.get(range.clone()) {
            encoded.push((
                (range.start * stride) as u64,
                gpu_type.encode_pod_slice(part)?,
            ));
        }
    }
    for (offset, data) in encoded {
        pending.push(super::PendingUpload::Buffer {
            buffer: buffer.clone(),
            offset,
            data,
        });
    }
    *shadow = fresh;
    Ok(!ranges.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    const WIDE: [f32; 4] = [0.0, 0.0, 100.0, 100.0];

    const fn span(start: usize, end: usize) -> Range<usize> {
        Range { start, end }
    }

    fn glyph(node: u32, clip: [f32; 4]) -> GlyphInstance {
        GlyphInstance {
            quad: [10.0, 20.0, 15.0, 27.0],
            clip,
            color: [1.0, 0.0, 0.0, 1.0],
            atlas: [3, 4],
            page: 1,
            node,
        }
    }

    #[test]
    fn glyph_raw_is_32_bytes() {
        assert_eq!(size_of::<GlyphRaw>(), 32);
    }

    #[test]
    fn fields_are_packed() {
        let pack = pack_glyphs(1, 2048, &[glyph(0, WIDE)]).expect("valid node");
        let expected = GlyphRaw {
            origin: [10.0, 20.0],
            size: 5 | (7 << 16),
            atlas: 3 | ((2048 + 4) << 16),
            color: u32::from_le_bytes([255, 0, 0, 255]),
            clip: 0,
            dest: 1,
            pad: 0,
        };
        assert_eq!(pack.glyphs, [expected]);
        assert_eq!(pack.slots, [0]);
        assert_eq!(pack.clips, [WIDE]);
    }

    #[test]
    fn glyphs_follow_their_node_in_push_order() {
        let pack = pack_glyphs(2, 2048, &[glyph(1, WIDE), glyph(0, WIDE), glyph(1, WIDE)])
            .expect("valid nodes");
        let dest: Vec<u32> = pack.glyphs.iter().map(|g| g.dest).collect();
        assert_eq!(pack.slots, [0, 2]);
        assert_eq!(dest, [3, 1, 4]);
    }

    #[test]
    fn equal_clips_are_merged() {
        let other = [1.0, 2.0, 3.0, 4.0];
        let pack = pack_glyphs(
            1,
            2048,
            &[
                glyph(0, WIDE),
                glyph(0, other),
                glyph(0, WIDE),
                glyph(0, WIDE),
            ],
        )
        .expect("valid node");
        let clip: Vec<u32> = pack.glyphs.iter().map(|g| g.clip).collect();
        assert_eq!(clip, [0, 1, 0, 0]);
        assert_eq!(pack.clips, [WIDE, other]);
    }

    #[test]
    fn node_out_of_range_is_an_error() {
        assert!(matches!(
            pack_glyphs(1, 2048, &[glyph(1, WIDE)]),
            Err(RendererError::GlyphNode {
                node: 1,
                node_count: 1
            })
        ));
        assert!(matches!(
            pack_glyphs(0, 2048, &[glyph(0, WIDE)]),
            Err(RendererError::GlyphNode {
                node: 0,
                node_count: 0
            })
        ));
    }

    #[test]
    fn identical_data_has_no_dirty_range() {
        let data: Vec<u32> = (0..100).collect();
        assert_eq!(dirty_ranges(&data, &data, 8), Vec::<Range<usize>>::new());
    }

    #[test]
    fn one_change_dirties_one_chunk() {
        let old: Vec<u32> = (0..100).collect();
        let mut new = old.clone();
        if let Some(v) = new.get_mut(50) {
            *v = 0;
        }
        assert_eq!(dirty_ranges(&old, &new, 8), [span(48, 56)]);
    }

    #[test]
    fn near_changes_merge_and_far_changes_split() {
        let old: Vec<u32> = vec![0; 320];
        let mut new = old.clone();
        for at in [3, 20, 300] {
            if let Some(v) = new.get_mut(at) {
                *v = 1;
            }
        }
        assert_eq!(dirty_ranges(&old, &new, 8), [span(0, 24), span(296, 304)]);
    }

    #[test]
    fn missing_old_data_is_dirty() {
        let new: Vec<u32> = vec![7; 20];
        assert_eq!(dirty_ranges(&[], &new, 8), [span(0, 20)]);
    }

    #[test]
    fn last_partial_chunk_is_compared() {
        let old: Vec<u32> = vec![0; 20];
        let mut new = old.clone();
        if let Some(v) = new.get_mut(19) {
            *v = 1;
        }
        assert_eq!(dirty_ranges(&old, &new, 8), [span(16, 20)]);
    }
}
