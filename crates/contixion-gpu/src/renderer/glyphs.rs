//! グリフ命令の圧縮表現 (32 B) と、前回の書き込みとの差分範囲。
//!
//! CPU は 1 グリフあたり `GlyphRaw` だけを書き込む。`emit_glyph` パスが 176 B の描画命令へ展開する。
//! 書き込み済みの内容を保持し、変化した範囲だけを `write_buffer` する。

use std::collections::HashMap;
use std::mem::size_of;
use std::ops::Range;

use bytemuck::{Pod, Zeroable};
use contixion_text::GlyphInstance;

use super::RendererError;
use crate::num::{f32_u32, u32_u16, unit_u8, usize_u32};

/// 差分比較の粒度 (グリフ数)。1 チャンクは 32 x 32 B = 1024 B。
pub(super) const GLYPH_CHUNK: usize = 32;
/// 差分比較の粒度 (クリップ数)。
pub(super) const CLIP_CHUNK: usize = 64;
/// 差分比較の粒度 (`slots` の要素数)。
pub(super) const SLOT_CHUNK: usize = 256;
/// 変化したチャンクの間隔がこの数以下なら 1 回の書き込みへ併合する。
const MERGE_GAP_CHUNKS: usize = 2;

/// シェーダの `GlyphRaw`。`emit_glyph` パスの入力。
///
/// - `origin`: 描画矩形の左上 (デバイス px)。
/// - `size`: 描画矩形の幅 (下位 16 bit) と高さ (上位 16 bit)。
/// - `atlas`: アトラス内の左上 x (下位 16 bit) と y (上位 16 bit)。
/// - `color`: RGBA8 (straight alpha)。最下位バイトが R。
/// - `clip`: クリップ表の添字。
/// - `dest`: 展開先の命令添字。
///
/// 幅・高さ・アトラス座標は `Atlas` の辺以下で、辺はテクスチャ寸法の上限 (16384 以下) を超えない。
/// よって 16 bit に収まり、`u16::MAX` への飽和は起きない。
#[derive(Debug, Clone, Copy, PartialEq, Pod, Zeroable)]
#[repr(C)]
pub struct GlyphRaw {
    pub origin: [f32; 2],
    pub size: u32,
    pub atlas: u32,
    pub color: u32,
    pub clip: u32,
    pub dest: u32,
    /// SPIR-V (std430) は float2 を含む構造体の ArrayStride を 8 の倍数へ切り上げる。
    /// 28 B のままだと Vulkan だけ stride 32 で読み、2 個目以降がずれる。
    pub pad: u32,
}

/// 圧縮したグリフ命令と、その展開に必要な配置表。
#[derive(Debug, Clone, PartialEq)]
pub struct GlyphPack {
    /// ノード `i` の命令の添字。その直後に所属グリフが続く。
    pub slots: Vec<u32>,
    /// 入力 (`Scene::glyphs`) と同じ順序の圧縮グリフ。
    pub glyphs: Vec<GlyphRaw>,
    /// `GlyphRaw::clip` が指すクリップ矩形 [x0, y0, x1, y1]。重複は 1 件へ併合する。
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
    /// 同じ矩形 (ビット列が一致) は同じ添字を返す。連続するグリフは直前の添字を再利用する。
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

/// 命令配列の配置。ノード `i` の命令は `slots[i]`、その直後に所属グリフが続く。
/// 同一ノード内の順序は `glyphs` の順。
///
/// # Errors
///
/// グリフの所属ノードが `node_count` 以上のとき `RendererError::GlyphNode` を返す。
pub fn pack_glyphs(
    node_count: usize,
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
                atlas: pack_pair(g.atlas[0], g.atlas[1]),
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

/// `new` のうち `old` とバイト列が異なる範囲 (要素の添字)。`chunk` 要素ごとに比較し、近接する範囲は併合する。
/// `old` が短い場合、`old` に無い要素は変化したものとして扱う。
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

/// `fresh` のうち `shadow` (前回の書き込み内容) から変化した範囲だけを `buffer` へ書き込み、
/// `shadow` を `fresh` で置き換える。1 要素でも書き込んだとき `true`。
/// 書き込みに失敗したら `shadow` は更新しない。再試行で同じ範囲を書き直す。
pub(super) fn upload_changed<T: Pod>(
    queue: &ngpu::api::Queue,
    buffer: &ngpu::api::Buffer,
    shadow: &mut Vec<T>,
    fresh: Vec<T>,
    chunk: usize,
) -> Result<bool, RendererError> {
    let ranges = dirty_ranges(shadow, &fresh, chunk);
    for range in &ranges {
        if let Some(part) = fresh.get(range.clone()) {
            queue.write_buffer(
                buffer,
                (range.start * size_of::<T>()) as u64,
                bytemuck::cast_slice(part),
            )?;
        }
    }
    *shadow = fresh;
    Ok(!ranges.is_empty())
}

/// `upload_changed` の storage stride 版。host レイアウトと structured-buffer
/// ABI が異なる型 (`GlyphRaw`: host/storage とも 32 B) を encode して書く。
pub(super) fn upload_changed_encoded<T: Pod>(
    queue: &ngpu::api::Queue,
    buffer: &ngpu::api::Buffer,
    shadow: &mut Vec<T>,
    fresh: Vec<T>,
    chunk: usize,
    gpu_type: &ngpu::api::GpuType<'_>,
) -> Result<bool, RendererError> {
    let stride = gpu_type.storage_stride()?;
    let ranges = dirty_ranges(shadow, &fresh, chunk);
    for range in &ranges {
        if let Some(part) = fresh.get(range.clone()) {
            queue.write_buffer(
                buffer,
                (range.start * stride) as u64,
                &gpu_type.encode_pod_slice(part)?,
            )?;
        }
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
            node,
        }
    }

    #[test]
    fn glyph_raw_is_32_bytes() {
        assert_eq!(size_of::<GlyphRaw>(), 32);
    }

    #[test]
    fn fields_are_packed() {
        let pack = pack_glyphs(1, &[glyph(0, WIDE)]).expect("valid node");
        let expected = GlyphRaw {
            origin: [10.0, 20.0],
            size: 5 | (7 << 16),
            atlas: 3 | (4 << 16),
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
        let pack =
            pack_glyphs(2, &[glyph(1, WIDE), glyph(0, WIDE), glyph(1, WIDE)]).expect("valid nodes");
        let dest: Vec<u32> = pack.glyphs.iter().map(|g| g.dest).collect();
        assert_eq!(pack.slots, [0, 2]);
        assert_eq!(dest, [3, 1, 4]);
    }

    #[test]
    fn equal_clips_are_merged() {
        let other = [1.0, 2.0, 3.0, 4.0];
        let pack = pack_glyphs(
            1,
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
            pack_glyphs(1, &[glyph(1, WIDE)]),
            Err(RendererError::GlyphNode {
                node: 1,
                node_count: 1
            })
        ));
        assert!(matches!(
            pack_glyphs(0, &[glyph(0, WIDE)]),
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
