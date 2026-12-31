use std::collections::HashMap;

use contixion_icons::IconData;
use swash::scale::{Render, ScaleContext, Source};
use swash::zeno::{Format, Vector};

use super::atlas::{
    Atlas, AtlasEntry, AtlasKey, BAKE_MAX_ENTRIES, BAKE_MAX_GLYPHS, BakeKey, Baked, GlyphInstance,
    Placement, SIZE_STEPS, SUBPIXEL_STEPS, SceneError, WEIGHT_STEPS, glyph_id, next_revision,
    quantize, union_coverage,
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
        // アトラスに収まらない寸法は、ラスタライズ (px^2 確保) の前に弾く。
        // 巨大 size で overflow / 巨大確保へ進まない。
        if px > self.atlas.side {
            return Err(SceneError::AtlasFull(self.atlas.side));
        }
        // `'static` のデータはアドレスが内容を一意に指す。
        let key = (std::ptr::from_ref(icon).addr(), px);
        let entry = if let Some(&cached) = self.icon_cache.get(&key) {
            cached
        } else {
            let rasterized = self.rasterize_icon(icon, px)?;
            self.icon_cache.insert(key, rasterized);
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
        icon: &IconData,
        px: u32,
    ) -> Result<Option<AtlasEntry>, SceneError> {
        let data = crate::icon::rasterize(icon, px);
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
