use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};

use contixion_icons::IconName;
use swash::scale::{Render, ScaleContext, Source};
use swash::zeno::{Format, Vector};

use crate::fonts::{FontError, FontId, FontSystem};
use crate::num::{f32_i32, f32_u32, i32_f32, i32_u8, u32_f32};
use crate::shape::{ShapedGlyph, ShapedLine};

/// (描画矩形 [x0, y0, x1, y1], アトラス上の位置 [x, y])。
type Placement = ([f32; 4], [u32; 2]);

const SUBPIXEL_STEPS: u8 = 4;
const SIZE_STEPS: f32 = 64.0;
const WEIGHT_STEPS: f32 = 16.0;
const SHELF_ALIGN: u32 = 8;

static NEXT_REVISION: AtomicU64 = AtomicU64::new(0);

fn next_revision() -> u64 {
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
    y: u32,
    height: u32,
    x: u32,
}

/// R8 のカバレッジ画像。棚詰めで確保する。
pub struct Atlas {
    side: u32,
    pixels: Vec<u8>,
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
struct AtlasKey {
    font: FontId,
    glyph: u32,
    size: u32,
    weight: u32,
    sub: u8,
}

#[derive(Clone, Copy)]
struct AtlasEntry {
    x: u32,
    y: u32,
    w: u32,
    h: u32,
    left: i32,
    top: i32,
}

pub struct Scene {
    glyphs: Vec<GlyphInstance>,
    atlas: Atlas,
    atlas_cache: HashMap<AtlasKey, Option<AtlasEntry>>,
    icon_cache: HashMap<(IconName, u32), Option<AtlasEntry>>,
    scale: ScaleContext,
    glyph_revision: u64,
}

fn quantize(value: f32, steps: f32) -> u32 {
    f32_u32((value * steps).round())
}

fn glyph_id(glyph: u32) -> Result<u16, FontError> {
    u16::try_from(glyph).map_err(|_| FontError::GlyphIdRange(glyph))
}

impl Scene {
    #[must_use]
    pub fn new(atlas_side: u32) -> Self {
        Self {
            glyphs: Vec::new(),
            atlas: Atlas::new(atlas_side),
            atlas_cache: HashMap::new(),
            icon_cache: HashMap::new(),
            scale: ScaleContext::new(),
            glyph_revision: next_revision(),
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

    /// `push_line` と `clear` のたびにプロセス内で一意な新しい値になる。
    /// 同じ `Scene` で値が等しい間は `glyphs()` が同一。
    #[must_use]
    pub const fn glyph_revision(&self) -> u64 {
        self.glyph_revision
    }

    /// インスタンスを破棄する。ラスタライズ結果のキャッシュは保持する。
    pub fn clear(&mut self) {
        self.glyph_revision = next_revision();
        self.glyphs.clear();
    }

    /// `origin` はアイコン左上 (デバイス px)。`size` は一辺 (デバイス px、四捨五入して整数 px にする)。
    /// 同じ `(name, 整数 size)` のラスタライズ結果はキャッシュする。
    ///
    /// # Errors
    ///
    /// アトラスに空きがない場合 `SceneError::AtlasFull` を返す。
    pub fn push_icon(
        &mut self,
        name: IconName,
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
        self.glyph_revision = next_revision();
        let entry = if let Some(&cached) = self.icon_cache.get(&(name, px)) {
            cached
        } else {
            let rasterized = self.rasterize_icon(name, px)?;
            self.icon_cache.insert((name, px), rasterized);
            rasterized
        };
        if let Some(e) = entry {
            let [x0, y0] = [origin[0].round(), origin[1].round()];
            self.glyphs.push(GlyphInstance {
                quad: [x0, y0, x0 + u32_f32(px), y0 + u32_f32(px)],
                clip,
                color,
                atlas: [e.x, e.y],
                node,
            });
        }
        Ok(())
    }

    fn rasterize_icon(
        &mut self,
        name: IconName,
        px: u32,
    ) -> Result<Option<AtlasEntry>, SceneError> {
        let data = crate::icon::rasterize(name, px);
        if data.iter().all(|&c| c == 0) {
            return Ok(None);
        }
        let (x, y) = self
            .atlas
            .alloc(px, px)
            .ok_or(SceneError::AtlasFull(self.atlas.side))?;
        self.atlas.write(x, y, px, px, &data);
        Ok(Some(AtlasEntry {
            x,
            y,
            w: px,
            h: px,
            left: 0,
            top: 0,
        }))
    }

    /// `origin` は行のベースライン左端 (デバイス px)。`node` は所属ノードの添字。
    ///
    /// # Errors
    ///
    /// フォントを読み込めない場合 `SceneError::Font`、アトラスに空きがない場合 `SceneError::AtlasFull` を返す。
    pub fn push_line(
        &mut self,
        fonts: &FontSystem,
        line: &ShapedLine,
        origin: [f32; 2],
        color: [f32; 4],
        clip: [f32; 4],
        node: u32,
    ) -> Result<(), SceneError> {
        self.glyph_revision = next_revision();
        for g in &line.glyphs {
            let x = origin[0] + g.x;
            let y = origin[1] + g.y;
            if let Some((quad, atlas)) = self.instance(fonts, line, g, x, y)? {
                self.glyphs.push(GlyphInstance {
                    quad,
                    clip,
                    color,
                    atlas,
                    node,
                });
            }
        }
        Ok(())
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
        } else {
            let rasterized = self.rasterize(fonts, line, g, sub)?;
            self.atlas_cache.insert(key, rasterized);
            rasterized
        };
        Ok(entry.map(|e| {
            let x0 = i32_f32(ix + e.left);
            let y0 = i32_f32(iy - e.top);
            ([x0, y0, x0 + u32_f32(e.w), y0 + u32_f32(e.h)], [e.x, e.y])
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
        let (x, y) = self
            .atlas
            .alloc(p.width, p.height)
            .ok_or(SceneError::AtlasFull(self.atlas.side))?;
        self.atlas.write(x, y, p.width, p.height, &image.data);
        Ok(Some(AtlasEntry {
            x,
            y,
            w: p.width,
            h: p.height,
            left: p.left,
            top: p.top,
        }))
    }
}
