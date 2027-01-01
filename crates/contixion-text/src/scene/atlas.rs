use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::atomic::{AtomicU64, Ordering};

use crate::fonts::{FontError, FontId};
use crate::num::f32_u32;
use crate::shape::ShapedLine;

pub(super) type Placement = ([f32; 4], [u32; 2]);

pub(super) const SUBPIXEL_STEPS: u8 = 4;
pub(super) const SIZE_STEPS: f32 = 64.0;
pub(super) const WEIGHT_STEPS: f32 = 16.0;
const SHELF_ALIGN: u32 = 8;
pub(super) const BAKE_MAX_GLYPHS: usize = 64;
/// No eviction; once full, `push_baked` behaves like `push_line`.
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

/// `quad` and `clip` are [x0, y0, x1, y1] in device px; `color` is straight-alpha RGBA.
/// The glyph draws after `node` and before the next node.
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

    /// New process-wide unique value on every pixel write; equal values mean identical pixels.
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

pub(super) fn union_coverage(a: u8, b: u8) -> u8 {
    let (a, b) = (u16::from(a), u16::from(b));
    u8::try_from(a + b - (a * b + 127) / 255).unwrap_or(u8::MAX)
}

pub(super) fn glyph_id(glyph: u32) -> Result<u16, FontError> {
    u16::try_from(glyph).map_err(|_| FontError::GlyphIdRange(glyph))
}
