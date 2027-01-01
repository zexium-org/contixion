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
const SYMBOL_TABLES: usize = 64;
const PARALLEL_MIN_LINES: usize = 32;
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

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShapedGlyph {
    pub font: FontId,
    pub glyph: u32,
    pub x: f32,
    pub y: f32,
    pub advance: f32,
    pub cluster: u32,
    /// Belongs to a right-to-left run.
    pub rtl: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ShapedLine {
    pub glyphs: Vec<ShapedGlyph>,
    pub width: f32,
    pub ascent: f32,
    pub descent: f32,
    pub leading: f32,
    pub style: TextStyle,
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

/// Two-generation cache holding at most `2 * CACHE_LINES` lines; cleared when `FontSystem::id`
/// changes.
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

struct Run<'f> {
    range: Range<usize>,
    id: FontId,
    font: &'f Font,
    rtl: bool,
}

struct Task<'a> {
    text: &'a str,
    runs: Vec<Run<'a>>,
}

fn plan(fonts: &mut FontSystem, text: &str, weight: f32) -> Result<Vec<Item>, FontError> {
    let parts = items(fonts, text);
    for item in &parts {
        fonts.instance(item.font, weight)?;
    }
    Ok(parts)
}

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

/// Shapes in parallel when there are enough lines. Order is preserved; the first failure wins.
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

/// Printable ASCII needs no bidi processing and uses a single font.
fn is_printable_ascii(text: &str) -> bool {
    text.bytes().all(|b| matches!(b, 0x20..=0x7e))
}

fn is_token_line(text: &str) -> bool {
    is_printable_ascii(text) && text.split_inclusive(' ').nth(1).is_some()
}

#[derive(Clone, Copy)]
struct Template {
    glyph: u32,
    y: f32,
    advance: f32,
}

/// Direct placement table for digits and symbols, used only if single and pairwise shaping show no
/// kerning, ligatures or contextual substitution. Longer contexts are assumed to have none.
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

/// Line cache keyed by (`FontSystem`, text, size, weight). Digit/symbol lines skip shaping, and
/// printable ASCII lines are cached per word (without kerning across words).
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

/// Common / Inherited characters join the preceding run.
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

mod engine;

#[cfg(test)]
mod tests;
