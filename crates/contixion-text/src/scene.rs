use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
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
/// `push_baked` が 1 枚にまとめる行のグリフ数の上限。
const BAKE_MAX_GLYPHS: usize = 64;
/// 保持するベイク済み行の上限。到達後の `push_baked` は `push_line` と同じ動作になる (追い出しはしない)。
const BAKE_MAX_ENTRIES: usize = 512;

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

/// ベイク済み行の識別。グリフ列とスタイルとサブピクセル位相が一致すれば同じ画像になる。
#[derive(Clone, PartialEq, Eq, Hash)]
struct BakeGlyph {
    font: FontId,
    glyph: u32,
    x: u32,
    y: u32,
}

#[derive(Clone, PartialEq, Eq)]
struct BakeKey {
    style: [u32; 2],
    phase: u8,
    glyphs: Vec<BakeGlyph>,
}

impl BakeKey {
    fn of(line: &ShapedLine, phase: u8) -> Self {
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

    fn hash64(&self) -> u64 {
        let mut hasher = DefaultHasher::new();
        self.style.hash(&mut hasher);
        self.phase.hash(&mut hasher);
        self.glyphs.hash(&mut hasher);
        hasher.finish()
    }
}

/// 1 枚にまとめた行。`left`・`top` は行の基準点 (x は整数部、y は四捨五入) から画像の左上までの距離。
/// 画像が空 (`w` = 0) の行は何も描かない。
struct Baked {
    key: BakeKey,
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
    baked: HashMap<u64, Vec<Baked>>,
    baked_len: usize,
    icon_cache: HashMap<(IconName, u32), Option<AtlasEntry>>,
    scale: ScaleContext,
    glyph_revision: u64,
}

fn quantize(value: f32, steps: f32) -> u32 {
    f32_u32((value * steps).round())
}

/// 2 つのカバレッジの合成 `a + b - a * b` (四捨五入)。
fn union_coverage(a: u8, b: u8) -> u8 {
    let (a, b) = (u16::from(a), u16::from(b));
    u8::try_from(a + b - (a * b + 127) / 255).unwrap_or(u8::MAX)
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
            baked: HashMap::new(),
            baked_len: 0,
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
    /// `node` は所属ノードの添字で、描画先ツリーのノード数未満でなければならない。
    /// `Scene` はノード数を知らないため、範囲の検証は `Renderer::load_with_text`
    /// (contixion-gpu) が書き込み前に行い、範囲外はエラーになる。
    ///
    /// # Errors
    ///
    /// アトラスに空きがない場合 `SceneError::AtlasFull` を返す。
    /// エラー時はグリフ列と `glyph_revision` は変わらない。再試行で重複しない。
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
        // アトラスに収まらない寸法は、ラスタライズ (px^2 確保) の前に弾く。
        // 巨大 size で overflow / 巨大確保へ進まない。
        if px > self.atlas.side {
            return Err(SceneError::AtlasFull(self.atlas.side));
        }
        let entry = if let Some(&cached) = self.icon_cache.get(&(name, px)) {
            cached
        } else {
            let rasterized = self.rasterize_icon(name, px)?;
            self.icon_cache.insert((name, px), rasterized);
            rasterized
        };
        self.glyph_revision = next_revision();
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

    /// `origin` は行のベースライン左端 (デバイス px)。`node` は所属ノードの添字で、
    /// 描画先ツリーのノード数未満でなければならない。範囲の検証は
    /// `Renderer::load_with_text` (contixion-gpu) が書き込み前に行う。
    ///
    /// # Errors
    ///
    /// フォントを読み込めない場合 `SceneError::Font`、アトラスに空きがない場合 `SceneError::AtlasFull` を返す。
    /// エラー時は途中まで積んだグリフを取り消し、グリフ列と `glyph_revision` は
    /// 呼び出し前と同じになる。再試行で重複しない (ラスタライズ済みグリフの
    /// アトラスキャッシュは残るが、再利用されるだけで描画には現れない)。
    pub fn push_line(
        &mut self,
        fonts: &FontSystem,
        line: &ShapedLine,
        origin: [f32; 2],
        color: [f32; 4],
        clip: [f32; 4],
        node: u32,
    ) -> Result<(), SceneError> {
        let before = self.glyphs.len();
        for g in &line.glyphs {
            let x = origin[0] + g.x;
            let y = origin[1] + g.y;
            match self.instance(fonts, line, g, x, y) {
                Ok(Some((quad, atlas))) => self.glyphs.push(GlyphInstance {
                    quad,
                    clip,
                    color,
                    atlas,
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

    /// `push_line` と同じ描画を、行全体で 1 枚のアトラス画像として出す。固定で頻出する短い文字列
    /// (目盛り、ラベル) 向け。グリフごとの命令が 1 命令になり、GPU のビン振り分けと描画の命令数が減る。
    ///
    /// - `origin` は x を 1/4 px、y を 1 px に丸めて使う。同じグリフ列・スタイルで x の小数位相が同じなら、
    ///   整数 px だけ離れた位置でも同じ画像を再利用する。
    /// - 画像は各グリフのカバレッジを `a + b - a * b` で合成したもの。同色の `under` 合成と等価。
    /// - グリフ数が 64 を超える行、または保持数が 512 に達した後の新しい行は `push_line` で出す。
    ///   画像は追い出さない。
    ///
    /// `node` の制約は `push_line` と同じ。
    ///
    /// # Errors
    ///
    /// フォントを読み込めない場合 `SceneError::Font`、アトラスに空きがない場合 `SceneError::AtlasFull` を返す。
    /// エラー時はグリフ列と `glyph_revision` は変わらない。再試行で重複しない。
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
            .map(|b| (b.x, b.y, b.w, b.h, b.left, b.top));
        let (x, y, w, h, left, top) = match found {
            Some(hit) => hit,
            None if self.baked_len >= BAKE_MAX_ENTRIES => {
                return self.push_line(fonts, line, origin, color, clip, node);
            }
            None => {
                let baked = self.bake(fonts, line, key, ix, phase, iy)?;
                let hit = (baked.x, baked.y, baked.w, baked.h, baked.left, baked.top);
                self.baked.entry(hash).or_default().push(baked);
                self.baked_len += 1;
                hit
            }
        };
        self.glyph_revision = next_revision();
        if w > 0 && h > 0 {
            let x0 = i32_f32(ix + left);
            let y0 = i32_f32(iy + top);
            self.glyphs.push(GlyphInstance {
                quad: [x0, y0, x0 + u32_f32(w), y0 + u32_f32(h)],
                clip,
                color,
                atlas: [x, y],
                node,
            });
        }
        Ok(())
    }

    /// 基準点 (`ix` + `phase` / 4, `iy`) に置いた行の各グリフを合成し、アトラスへ 1 枚書く。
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
        let bounds = parts.iter().fold(None, |acc: Option<[f32; 4]>, (quad, _)| {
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
        for (quad, atlas) in &parts {
            let (gw, gh) = (
                f32_u32(quad[2] - quad[0]) as usize,
                f32_u32(quad[3] - quad[1]) as usize,
            );
            let dx = f32_u32(quad[0] - x0) as usize;
            let dy = f32_u32(quad[1] - y0) as usize;
            for row in 0..gh {
                let src = (atlas[1] as usize + row) * side + atlas[0] as usize;
                let dst = (dy + row) * w as usize + dx;
                if let (Some(from), Some(to)) = (
                    self.atlas.pixels.get(src..src + gw),
                    canvas.get_mut(dst..dst + gw),
                ) {
                    for (d, &s) in to.iter_mut().zip(from) {
                        *d = union_coverage(*d, s);
                    }
                }
            }
        }
        let (x, y) = self
            .atlas
            .alloc(w, h)
            .ok_or(SceneError::AtlasFull(self.atlas.side))?;
        self.atlas.write(x, y, w, h, &canvas);
        Ok(Baked {
            key,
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
