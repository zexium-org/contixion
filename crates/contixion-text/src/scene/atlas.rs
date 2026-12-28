use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::atomic::{AtomicU64, Ordering};

use crate::fonts::{FontError, FontId};
use crate::num::f32_u32;
use crate::shape::ShapedLine;

/// (描画矩形 [x0, y0, x1, y1], アトラス上の位置 [x, y])。
pub(super) type Placement = ([f32; 4], [u32; 2]);

pub(super) const SUBPIXEL_STEPS: u8 = 4;
pub(super) const SIZE_STEPS: f32 = 64.0;
pub(super) const WEIGHT_STEPS: f32 = 16.0;
const SHELF_ALIGN: u32 = 8;
/// `push_baked` が 1 枚にまとめる行のグリフ数の上限。
pub(super) const BAKE_MAX_GLYPHS: usize = 64;
/// 保持するベイク済み行の上限。到達後の `push_baked` は `push_line` と同じ動作になる (追い出しはしない)。
pub(super) const BAKE_MAX_ENTRIES: usize = 512;

static NEXT_REVISION: AtomicU64 = AtomicU64::new(0);

pub(super) fn next_revision() -> u64 {
    NEXT_REVISION.fetch_add(1, Ordering::Relaxed)
}

#[derive(Debug, thiserror::Error)]
pub enum SceneError {
    #[error(transparent)]
    Font(#[from] FontError),
    #[error("glyph atlas full ({0}x{0})")]
    AtlasFull(u32),
}

/// `quad` と `clip` は [x0, y0, x1, y1] (デバイス px)。`color` は RGBA (straight alpha)。
/// `atlas` は `Atlas` 内の左上座標で、幅と高さは `quad` と一致する。
/// `node` は所属ノードの添字。グリフはそのノードの直後、次のノードの直前に描かれる。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GlyphInstance {
    pub quad: [f32; 4],
    pub clip: [f32; 4],
    pub color: [f32; 4],
    pub atlas: [u32; 2],
    pub node: u32,
}

struct Shelf {
    pub(super) y: u32,
    height: u32,
    pub(super) x: u32,
}

/// R8 のカバレッジ画像。棚詰めで確保する。
pub struct Atlas {
    pub(super) side: u32,
    pub(super) pixels: Vec<u8>,
    shelves: Vec<Shelf>,
    next_y: u32,
    revision: u64,
}

impl Atlas {
    #[must_use]
    pub fn new(side: u32) -> Self {
        Self {
            side,
            pixels: vec![0; (side as usize) * (side as usize)],
            shelves: Vec::new(),
            next_y: 0,
            revision: next_revision(),
        }
    }

    #[must_use]
    pub const fn side(&self) -> u32 {
        self.side
    }

    #[must_use]
    pub fn pixels(&self) -> &[u8] {
        &self.pixels
    }

    /// 画素を書き換えるたびにプロセス内で一意な新しい値になる。
    /// 同じ `Atlas` で値が等しい間は画素が同一。別の `Atlas` と値が重なることはない。
    #[must_use]
    pub const fn revision(&self) -> u64 {
        self.revision
    }

    pub(super) fn alloc(&mut self, w: u32, h: u32) -> Option<(u32, u32)> {
        let side = self.side;
        let best = self
            .shelves
            .iter_mut()
            .filter(|s| s.height >= h && s.x + w <= side)
            .min_by_key(|s| s.height);
        if let Some(shelf) = best {
            let at = (shelf.x, shelf.y);
            shelf.x += w;
            return Some(at);
        }
        let height = h.next_multiple_of(SHELF_ALIGN);
        if w > side || self.next_y + height > side {
            return None;
        }
        let y = self.next_y;
        self.next_y += height;
        self.shelves.push(Shelf { y, height, x: w });
        Some((0, y))
    }

    pub(super) fn write(&mut self, x: u32, y: u32, w: u32, h: u32, data: &[u8]) {
        self.revision = next_revision();
        for row in 0..h as usize {
            let dst = (y as usize + row) * self.side as usize + x as usize;
            let src = row * w as usize;
            let len = w as usize;
            if let (Some(to), Some(from)) = (
                self.pixels.get_mut(dst..dst + len),
                data.get(src..src + len),
            ) {
                to.copy_from_slice(from);
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(super) struct AtlasKey {
    pub(super) font: FontId,
    pub(super) glyph: u32,
    pub(super) size: u32,
    pub(super) weight: u32,
    pub(super) sub: u8,
}

#[derive(Clone, Copy)]
pub(super) struct AtlasEntry {
    pub(super) x: u32,
    pub(super) y: u32,
    pub(super) w: u32,
    pub(super) h: u32,
    pub(super) left: i32,
    pub(super) top: i32,
}

/// ベイク済み行の識別。グリフ列とスタイルとサブピクセル位相が一致すれば同じ画像になる。
#[derive(Clone, PartialEq, Eq, Hash)]
pub(super) struct BakeGlyph {
    pub(super) font: FontId,
    pub(super) glyph: u32,
    pub(super) x: u32,
    pub(super) y: u32,
}

#[derive(Clone, PartialEq, Eq)]
pub(super) struct BakeKey {
    style: [u32; 2],
    phase: u8,
    glyphs: Vec<BakeGlyph>,
}

impl BakeKey {
    pub(super) fn of(line: &ShapedLine, phase: u8) -> Self {
        Self {
            style: [line.style.size.to_bits(), line.style.weight.to_bits()],
            phase,
            glyphs: line
                .glyphs
                .iter()
                .map(|g| BakeGlyph {
                    font: g.font,
                    glyph: g.glyph,
                    x: g.x.to_bits(),
                    y: g.y.to_bits(),
                })
                .collect(),
        }
    }

    pub(super) fn hash64(&self) -> u64 {
        let mut hasher = DefaultHasher::new();
        self.style.hash(&mut hasher);
        self.phase.hash(&mut hasher);
        self.glyphs.hash(&mut hasher);
        hasher.finish()
    }
}

/// 1 枚にまとめた行。`left`・`top` は行の基準点 (x は整数部、y は四捨五入) から画像の左上までの距離。
/// 画像が空 (`w` = 0) の行は何も描かない。
pub(super) struct Baked {
    pub(super) key: BakeKey,
    pub(super) x: u32,
    pub(super) y: u32,
    pub(super) w: u32,
    pub(super) h: u32,
    pub(super) left: i32,
    pub(super) top: i32,
}

pub(super) fn quantize(value: f32, steps: f32) -> u32 {
    f32_u32((value * steps).round())
}

/// 2 つのカバレッジの合成 `a + b - a * b` (四捨五入)。
pub(super) fn union_coverage(a: u8, b: u8) -> u8 {
    let (a, b) = (u16::from(a), u16::from(b));
    u8::try_from(a + b - (a * b + 127) / 255).unwrap_or(u8::MAX)
}

pub(super) fn glyph_id(glyph: u32) -> Result<u16, FontError> {
    u16::try_from(glyph).map_err(|_| FontError::GlyphIdRange(glyph))
}
