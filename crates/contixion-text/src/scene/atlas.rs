use std::cell::Cell;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::atomic::{AtomicU64, Ordering};

use crate::fonts::{FontError, FontId};
use crate::num::f32_u32;
use crate::shape::ShapedLine;

/// Quad, page-local atlas origin, and page index.
pub(super) type Placement = ([f32; 4], [u32; 2], u32);

pub(super) const SUBPIXEL_STEPS: u8 = 4;
pub(super) const SIZE_STEPS: f32 = 64.0;
pub(super) const WEIGHT_STEPS: f32 = 16.0;
const SHELF_ALIGN: u32 = 8;
pub(super) const BAKE_MAX_GLYPHS: usize = 64;
/// Once full, `push_baked` behaves like `push_line` until the next atlas generation reset.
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
    /// Page-local origin inside page `page` of the atlas.
    pub atlas: [u32; 2],
    pub page: u32,
    pub node: u32,
}

struct Shelf {
    pub(super) y: u32,
    height: u32,
    pub(super) x: u32,
}

/// One square page of the atlas. Pages stack vertically in the GPU texture, so a glyph
/// at page-local `(x, y)` on page `p` samples texture texel `(x, p * side + y)`.
pub struct AtlasPage {
    side: u32,
    pub(super) pixels: Vec<u8>,
    shelves: Vec<Shelf>,
    next_y: u32,
    revision: u64,
    /// Union of rects written since the last `mark_uploaded`, as [x, y, w, h].
    /// `Cell` because the uploader only holds `&AtlasPage` (via `&Scene`).
    dirty: Cell<Option<[u32; 4]>>,
    /// Frame sequence that last referenced this page; eviction picks the oldest page
    /// not referenced by the current frame.
    pub(super) used: u64,
}

impl AtlasPage {
    fn new(side: u32) -> Self {
        Self {
            side,
            pixels: vec![0; (side as usize) * (side as usize)],
            shelves: Vec::new(),
            next_y: 0,
            revision: next_revision(),
            dirty: Cell::new(None),
            used: 0,
        }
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

    /// Rect [x, y, w, h] covering every write since the last `mark_uploaded`, or `None` if
    /// nothing was written since. Uploading only this rect (see `rect_bytes`) is enough to
    /// bring a texture that holds the marked revision up to `revision()`.
    #[must_use]
    pub fn dirty_rect(&self) -> Option<[u32; 4]> {
        self.dirty.get()
    }

    /// Acknowledges that `revision` was uploaded; clears the dirty rect if no write happened
    /// since. A stale revision (a write raced the upload) leaves the dirty rect in place.
    pub fn mark_uploaded(&self, revision: u64) {
        if revision == self.revision {
            self.dirty.set(None);
        }
    }

    /// Tightly packed rows of `rect` ([x, y, w, h], must lie inside the page), for a
    /// partial texture upload of `dirty_rect`.
    #[must_use]
    pub fn rect_bytes(&self, rect: [u32; 4]) -> Vec<u8> {
        let [x, y, w, h] = rect.map(|v| v as usize);
        let side = self.side as usize;
        let mut out = Vec::with_capacity(w * h);
        for row in 0..h {
            let start = (y + row) * side + x;
            if let Some(part) = self.pixels.get(start..start + w) {
                out.extend_from_slice(part);
            }
        }
        out
    }

    /// Makes all shelf space allocatable again. Pixels and the dirty rect are kept; stale
    /// pixels are unreferenced once the caller drops every cache entry pointing into the
    /// page, and each reused rect is rewritten (and marked dirty) before reference.
    fn reset(&mut self) {
        self.shelves.clear();
        self.next_y = 0;
    }

    fn alloc(&mut self, w: u32, h: u32) -> Option<(u32, u32)> {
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

    fn write(&mut self, x: u32, y: u32, w: u32, h: u32, data: &[u8]) {
        self.revision = next_revision();
        let dirty = match self.dirty.get() {
            Some([dx, dy, dw, dh]) => {
                let x0 = dx.min(x);
                let y0 = dy.min(y);
                [x0, y0, (dx + dw).max(x + w) - x0, (dy + dh).max(y + h) - y0]
            }
            None => [x, y, w, h],
        };
        self.dirty.set(Some(dirty));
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

/// Page budget for a viewport: the glyph coverage visible in one frame is bounded by
/// the viewport area, so `ceil(viewport / page)` pages hold a frame's working set in
/// the absence of heavy overlap; one further page retains the previous working set
/// across scrolls and absorbs shelf fragmentation. Overlap beyond the budget degrades
/// to LRU page eviction, not incorrectness. Also bounded so the stacked texture height
/// `pages * side` stays within the 16-bit atlas y packing.
#[must_use]
pub fn max_pages_for(viewport: [u32; 2], side: u32) -> u32 {
    if side == 0 {
        return 1;
    }
    let area = u64::from(viewport[0]) * u64::from(viewport[1]);
    let page = u64::from(side) * u64::from(side);
    let pages = area.div_ceil(page) + 1;
    let packing = u64::from(u16::MAX) / u64::from(side);
    u32::try_from(pages.min(packing.max(1))).unwrap_or(1).max(1)
}

/// Multi-page glyph atlas. Starts with one page and grows to `max_pages` (see
/// `max_pages_for`); at the cap the least recently used page not referenced by the
/// current frame is evicted and reused.
pub struct Atlas {
    pub(super) side: u32,
    pages: Vec<AtlasPage>,
    max_pages: u32,
    revision: u64,
}

impl Atlas {
    #[must_use]
    pub fn new(side: u32) -> Self {
        Self {
            side,
            pages: vec![AtlasPage::new(side)],
            max_pages: 1,
            revision: next_revision(),
        }
    }

    #[must_use]
    pub const fn side(&self) -> u32 {
        self.side
    }

    #[must_use]
    pub fn pages(&self) -> &[AtlasPage] {
        &self.pages
    }

    #[must_use]
    pub fn page(&self, index: u32) -> Option<&AtlasPage> {
        self.pages.get(index as usize)
    }

    #[must_use]
    pub fn page_count(&self) -> u32 {
        u32::try_from(self.pages.len()).unwrap_or(u32::MAX)
    }

    #[must_use]
    pub const fn max_pages(&self) -> u32 {
        self.max_pages
    }

    /// New process-wide unique value on every pixel write on any page.
    #[must_use]
    pub const fn revision(&self) -> u64 {
        self.revision
    }

    pub(super) fn set_max_pages(&mut self, max_pages: u32) {
        self.max_pages = max_pages.max(1);
    }

    pub(super) fn touch(&mut self, page: u32, frame: u64) {
        if let Some(page) = self.pages.get_mut(page as usize) {
            page.used = frame;
        }
    }

    /// Allocates on an existing page, or a fresh page while under the cap. Returns
    /// `(page, x, y)`. `None` means every page is full at the cap; the caller may evict
    /// `evictable(frame)` and retry on that page.
    pub(super) fn alloc(&mut self, w: u32, h: u32, frame: u64) -> Option<(u32, u32, u32)> {
        for (index, page) in self.pages.iter_mut().enumerate() {
            if let Some((x, y)) = page.alloc(w, h) {
                page.used = frame;
                return Some((u32::try_from(index).ok()?, x, y));
            }
        }
        if self.page_count() < self.max_pages {
            let mut page = AtlasPage::new(self.side);
            let (x, y) = page.alloc(w, h)?;
            page.used = frame;
            self.pages.push(page);
            return Some((self.page_count() - 1, x, y));
        }
        None
    }

    /// Least recently used page not referenced by `frame`, if any.
    pub(super) fn evictable(&self, frame: u64) -> Option<u32> {
        self.pages
            .iter()
            .enumerate()
            .filter(|(_, page)| page.used < frame)
            .min_by_key(|(_, page)| page.used)
            .and_then(|(index, _)| u32::try_from(index).ok())
    }

    /// Resets one page for reuse after eviction; the caller drops its cache entries.
    pub(super) fn reset_page(&mut self, index: u32) {
        if let Some(page) = self.pages.get_mut(index as usize) {
            page.reset();
        }
    }

    /// Removes a page entirely (cap shrank). Cache entries above it shift down one;
    /// the caller purges and remaps them.
    pub(super) fn remove_page(&mut self, index: u32) {
        if (index as usize) < self.pages.len() && self.pages.len() > 1 {
            self.pages.remove(index as usize);
        }
    }

    pub(super) fn reset(&mut self) {
        for page in &mut self.pages {
            page.reset();
        }
    }

    pub(super) fn write(&mut self, page: u32, x: u32, y: u32, w: u32, h: u32, data: &[u8]) {
        self.revision = next_revision();
        if let Some(page) = self.pages.get_mut(page as usize) {
            page.write(x, y, w, h, data);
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
    pub(super) page: u32,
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
    pub(super) page: u32,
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dirty_rect_unions_writes_until_marked() {
        let mut atlas = Atlas::new(64);
        let atlas = &mut atlas.pages[0];
        assert_eq!(atlas.dirty_rect(), None);
        atlas.write(4, 8, 2, 2, &[1; 4]);
        assert_eq!(atlas.dirty_rect(), Some([4, 8, 2, 2]));
        atlas.write(10, 2, 3, 1, &[2; 3]);
        assert_eq!(atlas.dirty_rect(), Some([4, 2, 9, 8]));
        // A stale revision does not clear writes it did not upload.
        atlas.mark_uploaded(atlas.revision() - 1);
        assert_eq!(atlas.dirty_rect(), Some([4, 2, 9, 8]));
        atlas.mark_uploaded(atlas.revision());
        assert_eq!(atlas.dirty_rect(), None);
    }

    #[test]
    fn rect_bytes_packs_rows_tightly() {
        let mut atlas = Atlas::new(4);
        let atlas = &mut atlas.pages[0];
        atlas.write(1, 1, 2, 2, &[1, 2, 3, 4]);
        assert_eq!(atlas.rect_bytes([1, 1, 2, 2]), [1, 2, 3, 4]);
        assert_eq!(atlas.rect_bytes([0, 0, 4, 1]), [0, 0, 0, 0]);
    }

    #[test]
    fn reset_makes_shelf_space_allocatable_again() {
        let mut atlas = Atlas::new(16);
        assert_eq!(atlas.alloc(16, 16, 0), Some((0, 0, 0)));
        assert_eq!(atlas.alloc(1, 1, 0), None);
        atlas.reset();
        assert_eq!(atlas.alloc(16, 16, 0), Some((0, 0, 0)));
    }
    #[test]
    fn page_budget_derives_from_viewport_area() {
        // Live set <= viewport area, plus one retained page.
        assert_eq!(max_pages_for([1920, 1080], 2048), 2);
        assert_eq!(max_pages_for([3840, 2160], 2048), 3);
        assert_eq!(max_pages_for([7680, 4320], 2048), 9);
        assert_eq!(max_pages_for([800, 600], 2048), 2);
        // Stacked height stays within the 16-bit y packing.
        assert!(max_pages_for([u32::MAX, u32::MAX], 2048) * 2048 <= u32::from(u16::MAX));
    }

    #[test]
    fn alloc_grows_pages_to_cap_then_reports_full() {
        let mut atlas = Atlas::new(16);
        atlas.set_max_pages(2);
        assert_eq!(atlas.alloc(16, 16, 0), Some((0, 0, 0)));
        assert_eq!(atlas.alloc(16, 16, 0), Some((1, 0, 0)));
        assert_eq!(atlas.alloc(1, 1, 0), None);
        assert_eq!(atlas.page_count(), 2);
        // Both pages were referenced by frame 0; frame 1 may evict the older one.
        assert_eq!(atlas.evictable(0), None);
        atlas.touch(1, 1);
        assert_eq!(atlas.evictable(1), Some(0));
    }
}
