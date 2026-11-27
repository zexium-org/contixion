use std::collections::HashMap;
use std::mem;
use std::num::NonZeroUsize;
use std::ops::Range;
use std::thread;

use harfrust::font::Font;
use harfrust::{Buffer, Direction, Script, ShapeOptions, ShaperFont, Tag};
use unicode_bidi::BidiInfo;
use unicode_linebreak::{BreakOpportunity, linebreaks};

use crate::fonts::{FontError, FontId, FontSystem};
use crate::num::{i32_f32, usize_u32};

const CACHE_LINES: usize = 4096;
/// 数字・記号の直接配置表を保持する (`FontSystem`, `size`, `weight`) の最大数。
const SYMBOL_TABLES: usize = 64;
/// 並列シェーピングで 1 スレッドが受け持つ行数の下限。これ未満の行数では呼び出しスレッドだけで処理する。
const PARALLEL_MIN_LINES: usize = 32;
/// 直接配置する文字。`Shaper::shape` はこれだけで構成された行をシェーピングせず並べる。
const SYMBOLS: [char; 15] = [
    '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', ':', '.', ',', '-', '+',
];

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

#[derive(Clone, Copy)]
struct Metrics {
    ascent: f32,
    descent: f32,
    leading: f32,
}

/// 既定フォントの縦方向メトリクス。
fn line_metrics(fonts: &FontSystem, style: TextStyle) -> Result<Metrics, FontError> {
    let default = fonts.default_font();
    let (data, index) = fonts.data(default)?;
    let metrics = swash::FontRef::from_index(data.as_ref(), index as usize)
        .ok_or(FontError::Unreadable(default))?
        .metrics(&[])
        .scale(style.size);
    Ok(Metrics {
        ascent: metrics.ascent,
        descent: metrics.descent,
        leading: metrics.leading,
    })
}

/// 同一フォント・同一方向の範囲。`font` は `FontSystem::instance` で準備済みのもの。
struct Run<'f> {
    range: Range<usize>,
    id: FontId,
    font: &'f Font,
    rtl: bool,
}

/// 1 行分のシェーピング入力。
struct Task<'a> {
    text: &'a str,
    runs: Vec<Run<'a>>,
}

/// `text` を範囲へ分割し、各範囲のフォントを `weight` で準備する。
fn plan(fonts: &mut FontSystem, text: &str, weight: f32) -> Result<Vec<Item>, FontError> {
    let parts = items(fonts, text);
    for item in &parts {
        fonts.instance(item.font, weight)?;
    }
    Ok(parts)
}

/// `plan` で準備したフォントを共有参照で結び付ける。
fn runs_of(fonts: &FontSystem, parts: Vec<Item>, weight: f32) -> Result<Vec<Run<'_>>, FontError> {
    parts
        .into_iter()
        .map(|item| {
            let font = fonts
                .prepared_instance(item.font, weight)
                .ok_or(FontError::Unreadable(item.font))?;
            Ok(Run {
                range: item.range,
                id: item.font,
                font,
                rtl: item.rtl,
            })
        })
        .collect()
}

/// `runs` を順にシェーピングして 1 行にまとめる。
fn shape_runs(
    buffer: &mut Buffer,
    text: &str,
    runs: &[Run<'_>],
    style: TextStyle,
    metrics: Metrics,
) -> Result<ShapedLine, TextError> {
    let mut glyphs = Vec::new();
    let mut pen = 0.0f32;
    for run in runs {
        let scale = style.size / f32::from(run.font.units_per_em());
        let shaper_font = ShaperFont::new(run.font);
        buffer.clear();
        buffer.set_script(None);
        buffer.set_language(None);
        buffer.push_str(text.get(run.range.clone()).unwrap_or_default());
        buffer.set_direction(if run.rtl {
            Direction::RightToLeft
        } else {
            Direction::LeftToRight
        });
        buffer.guess_segment_properties();
        harfrust::shape(&shaper_font, buffer, ShapeOptions::new())?;
        for (info, pos) in buffer.glyph_infos().iter().zip(buffer.glyph_positions()) {
            let advance = i32_f32(pos.x_advance) * scale;
            glyphs.push(ShapedGlyph {
                font: run.id,
                glyph: info.glyph_id,
                x: i32_f32(pos.x_offset).mul_add(scale, pen),
                y: -i32_f32(pos.y_offset) * scale,
                advance,
                cluster: usize_u32(run.range.start + info.cluster as usize),
                rtl: run.rtl,
            });
            pen += advance;
        }
    }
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

/// `tasks` をシェーピングする。行数が十分多ければ `std::thread::scope` で分割して並列に処理する。
/// 結果は `tasks` と同じ順序。複数の行が失敗した場合は先頭側の失敗を返す。
fn shape_tasks(
    buffer: &mut Buffer,
    tasks: &[Task<'_>],
    style: TextStyle,
    metrics: Metrics,
) -> Result<Vec<ShapedLine>, TextError> {
    let cores = thread::available_parallelism().map_or(1, NonZeroUsize::get);
    let workers = cores.min(tasks.len() / PARALLEL_MIN_LINES).max(1);
    if workers == 1 {
        return tasks
            .iter()
            .map(|t| shape_runs(buffer, t.text, &t.runs, style, metrics))
            .collect();
    }
    let chunk = tasks.len().div_ceil(workers);
    thread::scope(|scope| {
        let handles: Vec<_> = tasks
            .chunks(chunk)
            .map(|part| {
                scope.spawn(move || {
                    let mut local = Buffer::default();
                    part.iter()
                        .map(|t| shape_runs(&mut local, t.text, &t.runs, style, metrics))
                        .collect::<Result<Vec<_>, _>>()
                })
            })
            .collect();
        let mut out = Vec::with_capacity(tasks.len());
        for handle in handles {
            match handle.join() {
                Ok(lines) => out.extend(lines?),
                Err(payload) => std::panic::resume_unwind(payload),
            }
        }
        Ok(out)
    })
}

const fn style_key(style: TextStyle) -> StyleKey {
    [style.size.to_bits(), style.weight.to_bits()]
}

const fn is_symbol(ch: char) -> bool {
    matches!(ch, '0'..='9' | ':' | '.' | ',' | '-' | '+')
}

fn symbol_index(ch: char) -> Option<usize> {
    SYMBOLS.iter().position(|&c| c == ch)
}

/// 空白区切りの単語キャッシュと直接配置の対象: 印字可能 ASCII (U+0020..=U+007E) だけの行。
/// 双方向処理が不要で、フォントは 1 つに決まる。
fn is_printable_ascii(text: &str) -> bool {
    text.bytes().all(|b| matches!(b, 0x20..=0x7e))
}

/// 単語単位に分割できる行: 印字可能 ASCII で、空白区切りの単位が 2 つ以上ある。
fn is_token_line(text: &str) -> bool {
    is_printable_ascii(text) && text.split_inclusive(' ').nth(1).is_some()
}

/// 数字・記号 1 文字分の配置。`x` の位置オフセットは 0 であることを表作成時に確認済み。
#[derive(Clone, Copy)]
struct Template {
    glyph: u32,
    y: f32,
    advance: f32,
}

/// 数字・記号の直接配置表。
///
/// 作成時に次を確認し、全て成立したときだけ使う。
/// 1. 各文字を単独でシェーピングした結果が 1 グリフで、位置オフセット x が 0。
/// 2. 全ての 2 文字の組で、グリフ ID・y・advance が単独の結果と一致し、2 文字目の x が
///    1 文字目の advance に等しい (カーニング・合字・文脈置換がない)。
///
/// 3 文字以上にまたがる文脈置換は無いものとする。この前提のもとで直接配置の結果は、
/// フル シェーピングの結果とビット単位で一致する (x は `0 * scale + pen = pen`)。
struct SymbolTable {
    font: FontId,
    entries: Vec<Template>,
    metrics: Metrics,
}

impl SymbolTable {
    fn line(&self, text: &str, style: TextStyle) -> ShapedLine {
        let mut glyphs = Vec::with_capacity(text.len());
        let mut pen = 0.0f32;
        for (offset, ch) in text.char_indices() {
            let Some(t) = symbol_index(ch).and_then(|i| self.entries.get(i)) else {
                continue;
            };
            glyphs.push(ShapedGlyph {
                font: self.font,
                glyph: t.glyph,
                x: pen,
                y: t.y,
                advance: t.advance,
                cluster: usize_u32(offset),
                rtl: false,
            });
            pen += t.advance;
        }
        ShapedLine {
            glyphs,
            width: pen,
            ascent: self.metrics.ascent,
            descent: self.metrics.descent,
            leading: self.metrics.leading,
            style,
            range: 0..text.len(),
        }
    }
}

const fn same(a: f32, b: f32) -> bool {
    a.to_bits() == b.to_bits()
}

/// 1 行のシェーピング結果を (`FontSystem`, 文字列, `size`, `weight`) をキーに保持する。
///
/// 行キャッシュの手前に次の経路を持つ。
/// - 数字・記号だけの行 (`SYMBOLS`): シェーピングせず、グリフを直接並べる。
/// - 印字可能 ASCII で空白区切りの単位が 2 つ以上ある行: 単位ごとにシェーピングしてキャッシュする。
///   単位は直後の空白を含み、単位の境界をまたぐカーニングは含めない。
/// - `shape_many`: 多数の行を複数スレッドで同時にシェーピングする。
#[derive(Default)]
pub struct Shaper {
    buffer: Buffer,
    cache: LineCache,
    tokens: LineCache,
    symbols: HashMap<(u64, StyleKey), Option<SymbolTable>>,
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
        if let Some(line) = self.shape_symbols(fonts, text, *style)? {
            return Ok(line);
        }
        let key = style_key(*style);
        if let Some(line) = self.cache.get(fonts.id(), key, text) {
            return Ok(line);
        }
        let line = self.shape_miss(fonts, text, *style)?;
        self.cache.insert(key, text, line.clone());
        Ok(line)
    }

    /// 複数の行を同じ `style` でシェーピングする。結果は `texts` と同じ順序で、各行の結果は
    /// `shape` と一致する。キャッシュ済みの行・重複する行は再計算せず、残りの行を複数スレッドで処理する。
    /// 空白区切りで単語単位に分割できる行は単語キャッシュを使うため、呼び出しスレッドで処理する。
    ///
    /// # Errors
    ///
    /// フォントを読み込めない場合 `TextError::Font`、シェーピングに失敗した場合 `TextError::Shape` を返す。
    pub fn shape_many(
        &mut self,
        fonts: &mut FontSystem,
        texts: &[&str],
        style: &TextStyle,
    ) -> Result<Vec<ShapedLine>, TextError> {
        enum Slot {
            Ready(ShapedLine),
            Pending(usize),
        }
        let key = style_key(*style);
        let fonts_id = fonts.id();
        let mut slots = Vec::with_capacity(texts.len());
        let mut unique: Vec<&str> = Vec::new();
        let mut unique_of: HashMap<&str, usize> = HashMap::new();
        for &text in texts {
            let ready = if is_token_line(text) {
                Some(self.shape(fonts, text, style)?)
            } else if let Some(line) = self.shape_symbols(fonts, text, *style)? {
                Some(line)
            } else {
                self.cache.get(fonts_id, key, text)
            };
            slots.push(ready.map_or_else(
                || {
                    Slot::Pending(*unique_of.entry(text).or_insert_with(|| {
                        unique.push(text);
                        unique.len() - 1
                    }))
                },
                Slot::Ready,
            ));
        }
        let shaped = if unique.is_empty() {
            Vec::new()
        } else {
            let metrics = line_metrics(fonts, *style)?;
            let plans = unique
                .iter()
                .map(|text| plan(fonts, text, style.weight))
                .collect::<Result<Vec<_>, _>>()?;
            let shared: &FontSystem = fonts;
            let tasks = unique
                .iter()
                .zip(plans)
                .map(|(text, parts)| {
                    Ok(Task {
                        text,
                        runs: runs_of(shared, parts, style.weight)?,
                    })
                })
                .collect::<Result<Vec<_>, FontError>>()?;
            shape_tasks(&mut self.buffer, &tasks, *style, metrics)?
        };
        for (text, line) in unique.iter().zip(&shaped) {
            self.cache.insert(key, text, line.clone());
        }
        Ok(slots
            .into_iter()
            .filter_map(|slot| match slot {
                Slot::Ready(line) => Some(line),
                Slot::Pending(at) => shaped.get(at).cloned(),
            })
            .collect())
    }

    /// 数字・記号だけの行を、シェーピングせずに並べる。対象外の行、または直接配置の前提を満たさない
    /// フォントでは `None`。
    fn shape_symbols(
        &mut self,
        fonts: &mut FontSystem,
        text: &str,
        style: TextStyle,
    ) -> Result<Option<ShapedLine>, TextError> {
        if text.is_empty() || !text.chars().all(is_symbol) {
            return Ok(None);
        }
        let key = (fonts.id(), style_key(style));
        if !self.symbols.contains_key(&key) {
            if self.symbols.len() >= SYMBOL_TABLES {
                self.symbols.clear();
            }
            let table = self.build_symbol_table(fonts, style)?;
            self.symbols.insert(key, table);
        }
        Ok(self
            .symbols
            .get(&key)
            .and_then(Option::as_ref)
            .map(|table| table.line(text, style)))
    }

    fn build_symbol_table(
        &mut self,
        fonts: &mut FontSystem,
        style: TextStyle,
    ) -> Result<Option<SymbolTable>, TextError> {
        let font = fonts.default_font();
        let mut entries = Vec::with_capacity(SYMBOLS.len());
        let mut metrics = None;
        for ch in SYMBOLS {
            let line = self.shape_uncached(fonts, &ch.to_string(), style)?;
            let [g] = line.glyphs.as_slice() else {
                return Ok(None);
            };
            if g.font != font || g.rtl || g.cluster != 0 || !same(g.x, 0.0) {
                return Ok(None);
            }
            entries.push(Template {
                glyph: g.glyph,
                y: g.y,
                advance: g.advance,
            });
            metrics = metrics.or(Some(Metrics {
                ascent: line.ascent,
                descent: line.descent,
                leading: line.leading,
            }));
        }
        for (a, first) in SYMBOLS.iter().enumerate() {
            for (b, second) in SYMBOLS.iter().enumerate() {
                let pair: String = [*first, *second].iter().collect();
                let line = self.shape_uncached(fonts, &pair, style)?;
                let ([ga, gb], Some(ta), Some(tb)) =
                    (line.glyphs.as_slice(), entries.get(a), entries.get(b))
                else {
                    return Ok(None);
                };
                let independent = ga.glyph == ta.glyph
                    && gb.glyph == tb.glyph
                    && ga.cluster == 0
                    && gb.cluster == 1
                    && same(ga.x, 0.0)
                    && same(ga.y, ta.y)
                    && same(ga.advance, ta.advance)
                    && same(gb.x, ta.advance)
                    && same(gb.y, tb.y)
                    && same(gb.advance, tb.advance);
                if !independent {
                    return Ok(None);
                }
            }
        }
        Ok(metrics.map(|metrics| SymbolTable {
            font,
            entries,
            metrics,
        }))
    }

    /// 行キャッシュに無い行。単語単位に分割できてフォントが既定の 1 つだけなら単語キャッシュを使う。
    fn shape_miss(
        &mut self,
        fonts: &mut FontSystem,
        text: &str,
        style: TextStyle,
    ) -> Result<ShapedLine, TextError> {
        if is_token_line(text) {
            let parts = split(fonts, text, 0..text.len());
            if matches!(parts.as_slice(), [(_, font)] if *font == fonts.default_font()) {
                return self.shape_tokens(fonts, text, style);
            }
        }
        self.shape_uncached(fonts, text, style)
    }

    fn shape_tokens(
        &mut self,
        fonts: &mut FontSystem,
        text: &str,
        style: TextStyle,
    ) -> Result<ShapedLine, TextError> {
        let key = style_key(style);
        let mut glyphs = Vec::new();
        let mut pen = 0.0f32;
        let mut offset = 0usize;
        let mut metrics = None;
        for token in text.split_inclusive(' ') {
            let shaped = self.token_line(fonts, key, token, style)?;
            glyphs.extend(shaped.glyphs.iter().map(|g| ShapedGlyph {
                x: g.x + pen,
                cluster: g.cluster + usize_u32(offset),
                ..*g
            }));
            pen += shaped.width;
            offset += token.len();
            metrics = metrics.or(Some(Metrics {
                ascent: shaped.ascent,
                descent: shaped.descent,
                leading: shaped.leading,
            }));
        }
        let metrics = match metrics {
            Some(metrics) => metrics,
            None => line_metrics(fonts, style)?,
        };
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

    fn token_line(
        &mut self,
        fonts: &mut FontSystem,
        key: StyleKey,
        token: &str,
        style: TextStyle,
    ) -> Result<ShapedLine, TextError> {
        if let Some(line) = self.tokens.get(fonts.id(), key, token) {
            return Ok(line);
        }
        let line = self.shape_uncached(fonts, token, style)?;
        self.tokens.insert(key, token, line.clone());
        Ok(line)
    }

    fn shape_uncached(
        &mut self,
        fonts: &mut FontSystem,
        text: &str,
        style: TextStyle,
    ) -> Result<ShapedLine, TextError> {
        let metrics = line_metrics(fonts, style)?;
        let parts = plan(fonts, text, style.weight)?;
        let runs = runs_of(fonts, parts, style.weight)?;
        shape_runs(&mut self.buffer, text, &runs, style, metrics)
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

#[cfg(test)]
mod tests {
    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    fn style() -> TextStyle {
        TextStyle {
            size: 20.0,
            ..TextStyle::default()
        }
    }

    #[test]
    fn symbol_path_matches_full_shaping() -> TestResult {
        let mut fonts = FontSystem::system()?;
        let mut shaper = Shaper::new();
        let st = style();
        for text in ["00:01:23:14", "-12.5,+7", "9"] {
            if let Some(fast) = shaper.shape_symbols(&mut fonts, text, st)? {
                let full = shaper.shape_uncached(&mut fonts, text, st)?;
                assert_eq!(fast, full, "{text}");
            }
        }
        Ok(())
    }

    #[test]
    fn symbol_path_ignores_other_text() -> TestResult {
        let mut fonts = FontSystem::system()?;
        let mut shaper = Shaper::new();
        for text in ["", "12 34", "abc", "1:2a"] {
            assert!(shaper.shape_symbols(&mut fonts, text, style())?.is_none());
        }
        Ok(())
    }

    #[test]
    fn token_path_keeps_glyphs_and_clusters() -> TestResult {
        let mut fonts = FontSystem::system()?;
        let mut shaper = Shaper::new();
        let st = style();
        let text = "alpha beta gamma, delta";
        let tokens = shaper.shape_tokens(&mut fonts, text, st)?;
        let full = shaper.shape_uncached(&mut fonts, text, st)?;
        let ids = |line: &ShapedLine| -> Vec<(u32, u32)> {
            line.glyphs.iter().map(|g| (g.glyph, g.cluster)).collect()
        };
        assert_eq!(ids(&tokens), ids(&full));
        assert!((tokens.width - full.width).abs() < 0.1 * st.size);
        assert_eq!(tokens.range, full.range);
        Ok(())
    }

    #[test]
    fn edited_word_reuses_other_words() -> TestResult {
        let mut fonts = FontSystem::system()?;
        let mut shaper = Shaper::new();
        let st = style();
        shaper.shape(&mut fonts, "one two three", &st)?;
        let before = shaper.tokens.current.len;
        shaper.shape(&mut fonts, "one 2 three", &st)?;
        assert_eq!(shaper.tokens.current.len, before + 1);
        Ok(())
    }

    #[test]
    fn shape_many_matches_sequential_shape() -> TestResult {
        let mut fonts = FontSystem::system()?;
        let st = style();
        let owned: Vec<String> = (0..200)
            .map(|i| format!("行{i} abc {i} \u{645}\u{631}\u{62d}\u{628}\u{627}"))
            .chain(["00:01:23:14".to_owned(), "hello world".to_owned()])
            .chain(std::iter::repeat_n("行0 abc 0 \u{645}".to_owned(), 2))
            .collect();
        let texts: Vec<&str> = owned.iter().map(String::as_str).collect();
        let many = Shaper::new().shape_many(&mut fonts, &texts, &st)?;
        let mut sequential = Shaper::new();
        let expected = texts
            .iter()
            .map(|t| sequential.shape(&mut fonts, t, &st))
            .collect::<Result<Vec<_>, _>>()?;
        assert_eq!(many, expected);
        Ok(())
    }
}
