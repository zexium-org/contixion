use std::collections::HashMap;
use std::mem;
use std::ops::Range;

use harfrust::{Buffer, Direction, Script, ShapeOptions, ShaperFont, Tag};
use unicode_bidi::BidiInfo;
use unicode_linebreak::{BreakOpportunity, linebreaks};

use crate::fonts::{FontError, FontId, FontSystem};
use crate::num::{i32_f32, usize_u32};

const CACHE_LINES: usize = 4096;

#[derive(Debug, thiserror::Error)]
pub enum TextError {
    #[error(transparent)]
    Font(#[from] FontError),
    #[error("shaping failed: {0}")]
    Shape(#[from] harfrust::ShapeError),
}

/// `size` は px、`weight` は `wght` 軸の値。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TextStyle {
    pub size: f32,
    pub weight: f32,
}

impl Default for TextStyle {
    fn default() -> Self {
        Self {
            size: 16.0,
            weight: 400.0,
        }
    }
}

/// 位置は行の基準点 (ベースライン左端、y 下向き) からの px。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShapedGlyph {
    pub font: FontId,
    pub glyph: u32,
    pub x: f32,
    pub y: f32,
    pub advance: f32,
    /// 元文字列内のバイト位置。
    pub cluster: u32,
    /// 右から左のランに属する。
    pub rtl: bool,
}

/// 視覚順 (左から右) のグリフ列。
#[derive(Debug, Clone, PartialEq)]
pub struct ShapedLine {
    pub glyphs: Vec<ShapedGlyph>,
    pub width: f32,
    pub ascent: f32,
    pub descent: f32,
    pub leading: f32,
    pub style: TextStyle,
    /// 元文字列内のバイト範囲。
    pub range: Range<usize>,
}

struct Item {
    range: Range<usize>,
    font: FontId,
    rtl: bool,
}

type StyleKey = [u32; 2];

#[derive(Default)]
struct Generation {
    lines: HashMap<StyleKey, HashMap<String, ShapedLine>>,
    len: usize,
}

impl Generation {
    fn get(&self, key: StyleKey, text: &str) -> Option<&ShapedLine> {
        self.lines.get(&key)?.get(text)
    }

    fn take(&mut self, key: StyleKey, text: &str) -> Option<ShapedLine> {
        let line = self.lines.get_mut(&key)?.remove(text)?;
        self.len -= 1;
        Some(line)
    }

    fn insert(&mut self, key: StyleKey, text: &str, line: ShapedLine) {
        let replaced = self
            .lines
            .entry(key)
            .or_default()
            .insert(text.to_owned(), line);
        if replaced.is_none() {
            self.len += 1;
        }
    }
}

/// 2 世代の行キャッシュ。`current` が `CACHE_LINES` 行に達したら `previous` を破棄して入れ替える。
/// 保持する行数は最大 `2 * CACHE_LINES`。`FontSystem::id` が変わったら全破棄する。
#[derive(Default)]
struct LineCache {
    fonts: u64,
    current: Generation,
    previous: Generation,
}

impl LineCache {
    fn get(&mut self, fonts: u64, key: StyleKey, text: &str) -> Option<ShapedLine> {
        if self.fonts != fonts {
            *self = Self {
                fonts,
                ..Self::default()
            };
        }
        if let Some(line) = self.current.get(key, text) {
            return Some(line.clone());
        }
        let line = self.previous.take(key, text)?;
        self.insert(key, text, line.clone());
        Some(line)
    }

    fn insert(&mut self, key: StyleKey, text: &str, line: ShapedLine) {
        if self.current.len >= CACHE_LINES {
            self.previous = mem::take(&mut self.current);
        }
        self.current.insert(key, text, line);
    }
}

/// 1 行のシェーピング結果を (`FontSystem`, 文字列, `size`, `weight`) をキーに保持する。
#[derive(Default)]
pub struct Shaper {
    buffer: Buffer,
    cache: LineCache,
}

fn script_group(script: Script) -> Script {
    let tag = script.tag();
    if tag == Tag::new(b"Hira") || tag == Tag::new(b"Kana") {
        Script::from_iso15924_tag(Tag::new(b"Hani")).unwrap_or(script)
    } else {
        script
    }
}

/// 同一スクリプト・同一フォントの範囲へ分割する。Common / Inherited は直前の範囲に含める。
fn split(fonts: &mut FontSystem, text: &str, run: Range<usize>) -> Vec<(Range<usize>, FontId)> {
    let mut out = Vec::new();
    let mut start = run.start;
    let mut current: Option<(Script, FontId)> = None;
    for (offset, ch) in text.get(run.clone()).unwrap_or_default().char_indices() {
        let script = harfrust::unicode::script(ch as u32);
        if script == Script::COMMON || script == Script::INHERITED {
            continue;
        }
        let key = (script_group(script), fonts.font_for(ch));
        match current {
            None => current = Some(key),
            Some(c) if c == key => {}
            Some((_, font)) => {
                let at = run.start + offset;
                out.push((start..at, font));
                start = at;
                current = Some(key);
            }
        }
    }
    let font = current.map_or_else(|| fonts.default_font(), |(_, font)| font);
    out.push((start..run.end, font));
    out
}

fn items(fonts: &mut FontSystem, text: &str) -> Vec<Item> {
    let bidi = BidiInfo::new(text, None);
    let mut out = Vec::new();
    for para in &bidi.paragraphs {
        let (levels, runs) = bidi.visual_runs(para, para.range.clone());
        for run in runs {
            let rtl = levels
                .get(run.start)
                .is_some_and(unicode_bidi::Level::is_rtl);
            let mut parts = split(fonts, text, run);
            if rtl {
                parts.reverse();
            }
            out.extend(
                parts
                    .into_iter()
                    .map(|(range, font)| Item { range, font, rtl }),
            );
        }
    }
    out
}

impl Shaper {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// 1 行をシェーピングする。`text` は改行を含まない。改行は `wrap` が処理する。
    ///
    /// # Errors
    ///
    /// フォントを読み込めない場合 `TextError::Font`、シェーピングに失敗した場合 `TextError::Shape` を返す。
    pub fn shape(
        &mut self,
        fonts: &mut FontSystem,
        text: &str,
        style: &TextStyle,
    ) -> Result<ShapedLine, TextError> {
        let key = [style.size.to_bits(), style.weight.to_bits()];
        if let Some(line) = self.cache.get(fonts.id(), key, text) {
            return Ok(line);
        }
        let line = self.shape_uncached(fonts, text, *style)?;
        self.cache.insert(key, text, line.clone());
        Ok(line)
    }

    fn shape_uncached(
        &mut self,
        fonts: &mut FontSystem,
        text: &str,
        style: TextStyle,
    ) -> Result<ShapedLine, TextError> {
        let mut glyphs = Vec::new();
        let mut pen = 0.0f32;
        for item in items(fonts, text) {
            let font = fonts.instance(item.font, style.weight)?;
            let scale = style.size / f32::from(font.units_per_em());
            let shaper_font = ShaperFont::new(font);
            self.buffer.clear();
            self.buffer.set_script(None);
            self.buffer.set_language(None);
            self.buffer
                .push_str(text.get(item.range.clone()).unwrap_or_default());
            self.buffer.set_direction(if item.rtl {
                Direction::RightToLeft
            } else {
                Direction::LeftToRight
            });
            self.buffer.guess_segment_properties();
            harfrust::shape(&shaper_font, &mut self.buffer, ShapeOptions::new())?;
            for (info, pos) in self
                .buffer
                .glyph_infos()
                .iter()
                .zip(self.buffer.glyph_positions())
            {
                let advance = i32_f32(pos.x_advance) * scale;
                glyphs.push(ShapedGlyph {
                    font: item.font,
                    glyph: info.glyph_id,
                    x: i32_f32(pos.x_offset).mul_add(scale, pen),
                    y: -i32_f32(pos.y_offset) * scale,
                    advance,
                    cluster: usize_u32(item.range.start + info.cluster as usize),
                    rtl: item.rtl,
                });
                pen += advance;
            }
        }
        let (data, index) = fonts.data(fonts.default_font())?;
        let metrics = swash::FontRef::from_index(data.as_ref(), index as usize)
            .ok_or_else(|| FontError::Unreadable(fonts.default_font()))?
            .metrics(&[])
            .scale(style.size);
        Ok(ShapedLine {
            glyphs,
            width: pen,
            ascent: metrics.ascent,
            descent: metrics.descent,
            leading: metrics.leading,
            style,
            range: 0..text.len(),
        })
    }

    /// UAX #14 の改行機会で `max_width` 以内に折り返す。
    /// 区間の幅は区間単独のシェーピングで求め、区間境界をまたぐカーニングは含めない。
    ///
    /// # Errors
    ///
    /// フォントを読み込めない場合 `TextError::Font`、シェーピングに失敗した場合 `TextError::Shape` を返す。
    pub fn wrap(
        &mut self,
        fonts: &mut FontSystem,
        text: &str,
        style: &TextStyle,
        max_width: f32,
    ) -> Result<Vec<ShapedLine>, TextError> {
        let mut lines = Vec::new();
        let mut line_start = 0usize;
        let mut seg_start = 0usize;
        let mut used = 0.0f32;
        for (end, opportunity) in linebreaks(text) {
            let segment = text.get(seg_start..end).unwrap_or_default();
            let fit = self.shape(fonts, segment.trim_end(), style)?.width;
            let full = self.shape(fonts, segment, style)?.width;
            if used + fit > max_width && seg_start > line_start {
                lines.push(self.line(fonts, text, line_start..seg_start, *style)?);
                line_start = seg_start;
                used = 0.0;
            }
            used += full;
            seg_start = end;
            if opportunity == BreakOpportunity::Mandatory && end < text.len() {
                lines.push(self.line(fonts, text, line_start..end, *style)?);
                line_start = end;
                used = 0.0;
            }
        }
        if line_start < text.len() {
            lines.push(self.line(fonts, text, line_start..text.len(), *style)?);
        }
        Ok(lines)
    }

    fn line(
        &mut self,
        fonts: &mut FontSystem,
        text: &str,
        range: Range<usize>,
        style: TextStyle,
    ) -> Result<ShapedLine, TextError> {
        let trimmed = text.get(range.clone()).unwrap_or_default().trim_end();
        let end = range.start + trimmed.len();
        let mut line = self.shape(fonts, trimmed, &style)?;
        for g in &mut line.glyphs {
            g.cluster += usize_u32(range.start);
        }
        line.range = range.start..end;
        Ok(line)
    }
}
