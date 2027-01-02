use std::collections::HashMap;

use contixion_icons::IconData;
use swash::scale::{Render, ScaleContext, Source};
use swash::zeno::{Format, Vector};

use super::atlas::{
    Atlas, AtlasEntry, AtlasKey, BAKE_MAX_ENTRIES, BAKE_MAX_GLYPHS, BakeKey, Baked, GlyphInstance,
    Placement, SIZE_STEPS, SUBPIXEL_STEPS, SceneError, WEIGHT_STEPS, glyph_id, max_pages_for,
    next_revision, quantize, union_coverage,
};
use crate::fonts::{FontError, FontSystem};
use crate::num::{f32_i32, f32_u32, i32_f32, i32_u8, u32_f32};
use crate::shape::{ShapedGlyph, ShapedLine};

pub struct Scene {
    glyphs: Vec<GlyphInstance>,
    atlas: Atlas,
    atlas_cache: HashMap<AtlasKey, Option<AtlasEntry>>,
    baked: HashMap<u64, Vec<Baked>>,
    baked_len: usize,
    icon_cache: HashMap<(usize, u32), Option<AtlasEntry>>,
    scale: ScaleContext,
    glyph_revision: u64,
    /// An allocation failed for lack of atlas space. The atlas generation resets at the next
    /// `clear` (or push into an empty scene), when no live glyph references it; until then,
    /// cache misses fail at once instead of re-rasterizing every frame.
    reset_pending: bool,
    /// Incremented by `clear`; pages referenced since the last clear are eviction-proof.
    frame: u64,
}

impl Scene {
    #[must_use]
    pub fn new(atlas_side: u32) -> Self {
        Self {
            glyphs: Vec::new(),
            atlas: Atlas::new(atlas_side),
            atlas_cache: HashMap::new(),
            baked: HashMap::new(),
            baked_len: 0,
            icon_cache: HashMap::new(),
            scale: ScaleContext::new(),
            glyph_revision: next_revision(),
            reset_pending: false,
            frame: 0,
        }
    }

    #[must_use]
    pub fn glyphs(&self) -> &[GlyphInstance] {
        &self.glyphs
    }

    #[must_use]
    pub const fn atlas(&self) -> &Atlas {
        &self.atlas
    }

    /// New process-wide unique value on `push_line` and `clear`.
    #[must_use]
    pub const fn glyph_revision(&self) -> u64 {
        self.glyph_revision
    }

    /// Sets the page budget from the viewport size in device px (see `max_pages_for`).
    /// Call before pushing a frame; shrinking takes effect at the next `clear`, when no
    /// live glyph references the removed pages.
    pub fn set_viewport(&mut self, viewport: [u32; 2]) {
        self.atlas
            .set_max_pages(max_pages_for(viewport, self.atlas.side));
    }

    pub fn clear(&mut self) {
        self.glyph_revision = next_revision();
        self.glyphs.clear();
        self.frame += 1;
        if self.reset_pending {
            self.reset_atlas();
        }
        while self.atlas.page_count() > self.atlas.max_pages() {
            let Some(page) = self.atlas.evictable(self.frame) else {
                break;
            };
            self.purge_page(page);
            self.atlas.remove_page(page);
            self.remap_pages(page);
        }
    }

    /// Drops every cache entry pointing into `page` (eviction or removal).
    fn purge_page(&mut self, page: u32) {
        self.atlas_cache
            .retain(|_, entry| entry.is_none_or(|entry| entry.page != page));
        self.icon_cache
            .retain(|_, entry| entry.is_none_or(|entry| entry.page != page));
        for list in self.baked.values_mut() {
            list.retain(|baked| baked.page != page);
        }
        self.baked.retain(|_, list| !list.is_empty());
        self.baked_len = self.baked.values().map(Vec::len).sum();
    }

    /// Shifts cache page indices down after removing `removed`.
    fn remap_pages(&mut self, removed: u32) {
        let shift = |page: &mut u32| {
            if *page > removed {
                *page -= 1;
            }
        };
        for entry in self.atlas_cache.values_mut().flatten() {
            shift(&mut entry.page);
        }
        for entry in self.icon_cache.values_mut().flatten() {
            shift(&mut entry.page);
        }
        for baked in self.baked.values_mut().flatten() {
            shift(&mut baked.page);
        }
    }

    /// Allocates atlas space, growing to the page cap and then evicting the least
    /// recently used page the current frame has not referenced. `None` only when every
    /// page is referenced by the current frame (or the rect exceeds one page).
    fn alloc_atlas(&mut self, w: u32, h: u32) -> Option<(u32, u32, u32)> {
        if let Some(at) = self.atlas.alloc(w, h, self.frame) {
            return Some(at);
        }
        let page = self.atlas.evictable(self.frame)?;
        self.purge_page(page);
        self.atlas.reset_page(page);
        self.atlas.alloc(w, h, self.frame)
    }

    /// Drops every cache entry pointing into the atlas and makes its space allocatable
    /// again. Only called with no live glyphs, so no instance can reference a reused rect.
    fn reset_atlas(&mut self) {
        self.atlas.reset();
        self.atlas_cache.clear();
        self.baked.clear();
        self.baked_len = 0;
        self.icon_cache.clear();
        self.reset_pending = false;
    }

    /// Runs a pending generation reset before a push, if no glyph references the atlas yet.
    fn begin_push(&mut self) {
        if self.reset_pending && self.glyphs.is_empty() {
            self.reset_atlas();
        }
    }

    fn atlas_full(&mut self) -> SceneError {
        self.reset_pending = true;
        SceneError::AtlasFull(self.atlas.side)
    }

    /// `origin` is the top-left and `size` the side, in device px. `node` must be in range; it is
    /// validated by `Renderer::load_with_text`. On error nothing changes.
    pub fn push_icon(
        &mut self,
        icon: &'static IconData,
        size: f32,
        origin: [f32; 2],
        color: [f32; 4],
        clip: [f32; 4],
        node: u32,
    ) -> Result<(), SceneError> {
        let px = f32_u32(size.round());
        if px == 0 {
            return Ok(());
        }
        // Reject oversized icons before allocating px^2 bytes.
        if px > self.atlas.side {
            return Err(SceneError::AtlasFull(self.atlas.side));
        }
        self.begin_push();
        // `'static` data: the address identifies the content.
        let key = (std::ptr::from_ref(icon).addr(), px);
        let entry = if let Some(&cached) = self.icon_cache.get(&key) {
            cached
        } else if self.reset_pending {
            return Err(SceneError::AtlasFull(self.atlas.side));
        } else {
            let rasterized = self.rasterize_icon(icon, px)?;
            self.icon_cache.insert(key, rasterized);
            rasterized
        };
        self.glyph_revision = next_revision();
        if let Some(e) = entry {
            self.atlas.touch(e.page, self.frame);
            let [x0, y0] = [origin[0].round(), origin[1].round()];
            self.glyphs.push(GlyphInstance {
                quad: [x0, y0, x0 + u32_f32(px), y0 + u32_f32(px)],
                clip,
                color,
                atlas: [e.x, e.y],
                page: e.page,
                node,
            });
        }
        Ok(())
    }

    fn rasterize_icon(
        &mut self,
        icon: &IconData,
        px: u32,
    ) -> Result<Option<AtlasEntry>, SceneError> {
        let data = crate::icon::rasterize(icon, px);
        if data.iter().all(|&c| c == 0) {
            return Ok(None);
        }
        let Some((page, x, y)) = self.alloc_atlas(px, px) else {
            return Err(self.atlas_full());
        };
        self.atlas.write(page, x, y, px, px, &data);
        Ok(Some(AtlasEntry {
            page,
            x,
            y,
            w: px,
            h: px,
            left: 0,
            top: 0,
        }))
    }

    /// `origin` is the left end of the baseline in device px. `node` must be in range.
    /// On error the pushed glyphs are rolled back. On `AtlasFull` the atlas generation
    /// resets at the next `clear`; pushing the same line after that re-rasterizes only the
    /// glyphs it needs.
    pub fn push_line(
        &mut self,
        fonts: &FontSystem,
        line: &ShapedLine,
        origin: [f32; 2],
        color: [f32; 4],
        clip: [f32; 4],
        node: u32,
    ) -> Result<(), SceneError> {
        self.begin_push();
        let before = self.glyphs.len();
        for g in &line.glyphs {
            let x = origin[0] + g.x;
            let y = origin[1] + g.y;
            match self.instance(fonts, line, g, x, y) {
                Ok(Some((quad, atlas, page))) => self.glyphs.push(GlyphInstance {
                    quad,
                    clip,
                    color,
                    atlas,
                    page,
                    node,
                }),
                Ok(None) => {}
                Err(error) => {
                    self.glyphs.truncate(before);
                    return Err(error);
                }
            }
        }
        self.glyph_revision = next_revision();
        Ok(())
    }

    /// Like `push_line`, but draws the whole line as one cached atlas image, for short, frequent
    /// strings.
    /// `origin` is rounded to 1/4 px in x and 1 px in y. Lines over 64 glyphs, or new lines after
    /// 512
    /// entries, fall back to `push_line`.
    pub fn push_baked(
        &mut self,
        fonts: &FontSystem,
        line: &ShapedLine,
        origin: [f32; 2],
        color: [f32; 4],
        clip: [f32; 4],
        node: u32,
    ) -> Result<(), SceneError> {
        if line.glyphs.is_empty() || line.glyphs.len() > BAKE_MAX_GLYPHS {
            return self.push_line(fonts, line, origin, color, clip, node);
        }
        self.begin_push();
        let quarters = f32_i32((origin[0] * f32::from(SUBPIXEL_STEPS)).round());
        let steps = i32::from(SUBPIXEL_STEPS);
        let ix = quarters.div_euclid(steps);
        let phase = i32_u8(quarters.rem_euclid(steps));
        let iy = f32_i32(origin[1].round());
        let key = BakeKey::of(line, phase);
        let hash = key.hash64();
        let found = self
            .baked
            .get(&hash)
            .and_then(|list| list.iter().find(|b| b.key == key))
            .map(|b| (b.page, b.x, b.y, b.w, b.h, b.left, b.top));
        let (page, x, y, w, h, left, top) = match found {
            Some(hit) => hit,
            // While a generation reset is pending, per-glyph cache hits still draw.
            None if self.baked_len >= BAKE_MAX_ENTRIES || self.reset_pending => {
                return self.push_line(fonts, line, origin, color, clip, node);
            }
            None => {
                let baked = self.bake(fonts, line, key, ix, phase, iy)?;
                let hit = (
                    baked.page, baked.x, baked.y, baked.w, baked.h, baked.left, baked.top,
                );
                self.baked.entry(hash).or_default().push(baked);
                self.baked_len += 1;
                hit
            }
        };
        self.atlas.touch(page, self.frame);
        self.glyph_revision = next_revision();
        if w > 0 && h > 0 {
            let x0 = i32_f32(ix + left);
            let y0 = i32_f32(iy + top);
            self.glyphs.push(GlyphInstance {
                quad: [x0, y0, x0 + u32_f32(w), y0 + u32_f32(h)],
                clip,
                color,
                atlas: [x, y],
                page,
                node,
            });
        }
        Ok(())
    }

    fn bake(
        &mut self,
        fonts: &FontSystem,
        line: &ShapedLine,
        key: BakeKey,
        ix: i32,
        phase: u8,
        iy: i32,
    ) -> Result<Baked, SceneError> {
        let base_x = i32_f32(ix) + f32::from(phase) / f32::from(SUBPIXEL_STEPS);
        let base_y = i32_f32(iy);
        let mut parts: Vec<Placement> = Vec::with_capacity(line.glyphs.len());
        for g in &line.glyphs {
            if let Some(placed) = self.instance(fonts, line, g, base_x + g.x, base_y + g.y)? {
                parts.push(placed);
            }
        }
        let bounds = parts
            .iter()
            .fold(None, |acc: Option<[f32; 4]>, (quad, _, _)| {
                Some(acc.map_or(*quad, |b| {
                    [
                        b[0].min(quad[0]),
                        b[1].min(quad[1]),
                        b[2].max(quad[2]),
                        b[3].max(quad[3]),
                    ]
                }))
            });
        let Some([x0, y0, x1, y1]) = bounds else {
            return Ok(Baked {
                key,
                page: 0,
                x: 0,
                y: 0,
                w: 0,
                h: 0,
                left: 0,
                top: 0,
            });
        };
        let (w, h) = (f32_u32(x1 - x0), f32_u32(y1 - y0));
        let mut canvas = vec![0u8; w as usize * h as usize];
        let side = self.atlas.side as usize;
        for (quad, atlas, page) in &parts {
            let (gw, gh) = (
                f32_u32(quad[2] - quad[0]) as usize,
                f32_u32(quad[3] - quad[1]) as usize,
            );
            let dx = f32_u32(quad[0] - x0) as usize;
            let dy = f32_u32(quad[1] - y0) as usize;
            for row in 0..gh {
                let src = (atlas[1] as usize + row) * side + atlas[0] as usize;
                let dst = (dy + row) * w as usize + dx;
                let pixels = self.atlas.page(*page).map_or(&[][..], |p| p.pixels());
                if let (Some(from), Some(to)) =
                    (pixels.get(src..src + gw), canvas.get_mut(dst..dst + gw))
                {
                    for (d, &s) in to.iter_mut().zip(from) {
                        *d = union_coverage(*d, s);
                    }
                }
            }
        }
        // A canvas larger than the atlas never fits, reset or not; do not pend one.
        if w > self.atlas.side || h > self.atlas.side {
            return Err(SceneError::AtlasFull(self.atlas.side));
        }
        let Some((page, x, y)) = self.alloc_atlas(w, h) else {
            return Err(self.atlas_full());
        };
        self.atlas.write(page, x, y, w, h, &canvas);
        Ok(Baked {
            key,
            page,
            x,
            y,
            w,
            h,
            left: f32_i32(x0) - ix,
            top: f32_i32(y0) - iy,
        })
    }

    fn instance(
        &mut self,
        fonts: &FontSystem,
        line: &ShapedLine,
        g: &ShapedGlyph,
        x: f32,
        y: f32,
    ) -> Result<Option<Placement>, SceneError> {
        let subpixel_steps = i32::from(SUBPIXEL_STEPS);
        let steps = f32_i32((x.fract() * f32::from(SUBPIXEL_STEPS)).round());
        let ix = f32_i32(x.floor()) + steps.div_euclid(subpixel_steps);
        let sub = i32_u8(steps.rem_euclid(subpixel_steps));
        let iy = f32_i32(y.round());
        let key = AtlasKey {
            font: g.font,
            glyph: g.glyph,
            size: quantize(line.style.size, SIZE_STEPS),
            weight: quantize(line.style.weight, WEIGHT_STEPS),
            sub,
        };
        let entry = if let Some(&cached) = self.atlas_cache.get(&key) {
            cached
        } else if self.reset_pending {
            return Err(SceneError::AtlasFull(self.atlas.side));
        } else {
            let rasterized = self.rasterize(fonts, line, g, sub)?;
            self.atlas_cache.insert(key, rasterized);
            rasterized
        };
        if let Some(e) = entry {
            self.atlas.touch(e.page, self.frame);
        }
        Ok(entry.map(|e| {
            let x0 = i32_f32(ix + e.left);
            let y0 = i32_f32(iy - e.top);
            (
                [x0, y0, x0 + u32_f32(e.w), y0 + u32_f32(e.h)],
                [e.x, e.y],
                e.page,
            )
        }))
    }

    fn rasterize(
        &mut self,
        fonts: &FontSystem,
        line: &ShapedLine,
        g: &ShapedGlyph,
        sub: u8,
    ) -> Result<Option<AtlasEntry>, SceneError> {
        let (data, index) = fonts.data(g.font)?;
        let font = swash::FontRef::from_index(data.as_ref(), index as usize)
            .ok_or(FontError::Unreadable(g.font))?;
        let mut scaler = self
            .scale
            .builder(font)
            .size(line.style.size)
            .hint(false)
            .variations([("wght", line.style.weight)])
            .build();
        let image = Render::new(&[Source::Outline])
            .format(Format::Alpha)
            .offset(Vector::new(f32::from(sub) / f32::from(SUBPIXEL_STEPS), 0.0))
            .render(&mut scaler, glyph_id(g.glyph)?);
        let Some(image) = image else {
            return Ok(None);
        };
        let p = image.placement;
        if p.width == 0 || p.height == 0 {
            return Ok(None);
        }
        // A glyph larger than the atlas never fits, reset or not; do not pend one.
        if p.width > self.atlas.side || p.height > self.atlas.side {
            return Err(SceneError::AtlasFull(self.atlas.side));
        }
        let Some((page, x, y)) = self.alloc_atlas(p.width, p.height) else {
            return Err(self.atlas_full());
        };
        self.atlas.write(page, x, y, p.width, p.height, &image.data);
        Ok(Some(AtlasEntry {
            page,
            x,
            y,
            w: p.width,
            h: p.height,
            left: p.left,
            top: p.top,
        }))
    }
}
