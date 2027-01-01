//! Wrapped lines and caret positions. Positions are UTF-8 byte offsets.
//!
//! - Each byte belongs to exactly one line; a trailing newline or wrap space belongs to the
//!   previous one.
//! - A wrap boundary belongs to the next line; `text.len()` to the last.
//! - Empty text, or text ending in a newline, has a final empty line.
//! - Hanging wrap spaces are not drawn or counted in width.
//! - At a bidi boundary, the index sits at the leading edge of the logically later cluster.

use std::ops::Range;

use unicode_segmentation::UnicodeSegmentation;

use crate::fonts::FontSystem;
use crate::num::{u32_f32, usize_u32};
use crate::shape::{ShapedLine, Shaper, TextError, TextStyle};

#[derive(Debug, Clone, Copy, PartialEq)]
struct Cluster {
    start: usize,
    end: usize,
    left: f32,
    right: f32,
    rtl: bool,
}

impl Cluster {
    const fn leading(&self) -> f32 {
        if self.rtl { self.right } else { self.left }
    }

    const fn trailing(&self) -> f32 {
        if self.rtl { self.left } else { self.right }
    }
}

fn clusters_of(line: &ShapedLine) -> Vec<Cluster> {
    let mut found: Vec<Cluster> = Vec::new();
    for g in &line.glyphs {
        let start = g.cluster as usize;
        let (left, right) = (g.x.min(g.x + g.advance), g.x.max(g.x + g.advance));
        match found.binary_search_by_key(&start, |c| c.start) {
            Ok(at) => {
                if let Some(c) = found.get_mut(at) {
                    c.left = c.left.min(left);
                    c.right = c.right.max(right);
                }
            }
            Err(at) => found.insert(
                at,
                Cluster {
                    start,
                    end: start,
                    left,
                    right,
                    rtl: g.rtl,
                },
            ),
        }
    }
    let ends: Vec<usize> = found
        .iter()
        .skip(1)
        .map(|c| c.start)
        .chain([line.range.end])
        .collect();
    for (c, end) in found.iter_mut().zip(ends) {
        c.end = end.max(c.start);
    }
    found
}

const fn is_break(c: char) -> bool {
    matches!(
        c,
        '\n' | '\r' | '\u{b}' | '\u{c}' | '\u{85}' | '\u{2028}' | '\u{2029}'
    )
}

fn trailing_break(text: &str) -> usize {
    if text.ends_with("\r\n") {
        2
    } else {
        text.chars()
            .next_back()
            .filter(|c| is_break(*c))
            .map_or(0, char::len_utf8)
    }
}

#[derive(Debug, Clone)]
struct Row {
    shaped: ShapedLine,
    clusters: Vec<Cluster>,
    shown_end: usize,
}

impl Row {
    fn x_of(&self, text: &str, index: usize) -> f32 {
        let Some(at) = self
            .clusters
            .partition_point(|c| c.start <= index)
            .checked_sub(1)
        else {
            return self.clusters.first().map_or(0.0, Cluster::leading);
        };
        let Some(c) = self.clusters.get(at) else {
            return 0.0;
        };
        if index >= c.end {
            return c.trailing();
        }
        if index == c.start {
            return c.leading();
        }
        let chars = |range: Range<usize>| text.get(range).map_or(0, |s| s.chars().count());
        let before = u32_f32(usize_u32(chars(c.start..index)));
        let total = u32_f32(usize_u32(chars(c.start..c.end).max(1)));
        (c.trailing() - c.leading()).mul_add(before / total, c.leading())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Vertical {
    Up,
    Down,
}

#[derive(Debug, Clone)]
pub struct LineMap {
    text: String,
    lines: Vec<Range<usize>>,
    rows: Vec<Row>,
}

impl LineMap {
    pub fn wrap(
        shaper: &mut Shaper,
        fonts: &mut FontSystem,
        text: &str,
        style: &TextStyle,
        max_width: f32,
    ) -> Result<Self, TextError> {
        let mut lines = shaper.wrap(fonts, text, style, max_width)?;
        let starts: Vec<usize> = lines.iter().map(|l| l.range.start).collect();
        let count = lines.len();
        for (k, line) in lines.iter_mut().enumerate() {
            let full_end = starts.get(k + 1).copied().unwrap_or(text.len());
            let full = text.get(line.range.start..full_end).unwrap_or_default();
            let hard = trailing_break(full);
            let hanging = hard == 0 && k + 1 < count;
            let content_end = full_end - hard;
            if hanging || content_end <= line.range.end {
                continue;
            }
            let range = line.range.start..content_end;
            let mut kept =
                shaper.shape(fonts, text.get(range.clone()).unwrap_or_default(), style)?;
            for g in &mut kept.glyphs {
                g.cluster += usize_u32(range.start);
            }
            kept.range = range;
            *line = kept;
        }
        let empty = shaper.shape(fonts, "", style)?;
        Ok(Self::new(text, lines, &empty))
    }

    #[must_use]
    pub fn new(text: &str, mut lines: Vec<ShapedLine>, empty: &ShapedLine) -> Self {
        if lines.is_empty() || trailing_break(text) > 0 {
            let mut tail = empty.clone();
            tail.range = text.len()..text.len();
            lines.push(tail);
        }
        let starts: Vec<usize> = lines.iter().map(|l| l.range.start).collect();
        let ends = starts.iter().copied().skip(1).chain([text.len()]);
        let ranges: Vec<Range<usize>> = starts
            .iter()
            .copied()
            .zip(ends)
            .map(|(start, end)| start..end.max(start))
            .collect();
        let rows = lines
            .into_iter()
            .zip(&ranges)
            .map(|(shaped, range)| Row {
                clusters: clusters_of(&shaped),
                shown_end: shaped.range.end.clamp(range.start, range.end),
                shaped,
            })
            .collect();
        Self {
            text: text.to_owned(),
            lines: ranges,
            rows,
        }
    }

    #[must_use]
    pub const fn count(&self) -> usize {
        self.lines.len()
    }

    #[must_use]
    pub fn lines(&self) -> &[Range<usize>] {
        &self.lines
    }

    #[must_use]
    pub fn shaped(&self, line: usize) -> Option<&ShapedLine> {
        self.rows.get(line).map(|row| &row.shaped)
    }

    #[must_use]
    pub fn line_start(&self, line: usize) -> usize {
        self.lines.get(line).map_or(self.text.len(), |r| r.start)
    }

    #[must_use]
    pub fn line_end(&self, line: usize) -> usize {
        self.rows
            .get(line)
            .map_or(self.text.len(), |row| row.shown_end)
    }

    #[must_use]
    pub fn line_of(&self, index: usize) -> usize {
        self.lines
            .partition_point(|r| r.start <= index)
            .saturating_sub(1)
    }

    #[must_use]
    pub fn x_of(&self, line: usize, index: usize) -> f32 {
        self.rows
            .get(line)
            .map_or(0.0, |row| row.x_of(&self.text, index))
    }

    /// Nearest grapheme boundary to `x`; ties pick the smaller index.
    #[must_use]
    pub fn index_at(&self, line: usize, x: f32) -> usize {
        let Some(row) = self.rows.get(line) else {
            return self.text.len();
        };
        let start = self.line_start(line);
        let inside = self.text.get(start..row.shown_end).unwrap_or_default();
        let distance = |index: usize| (row.x_of(&self.text, index) - x).abs();
        inside
            .grapheme_indices(true)
            .map(|(offset, _)| start + offset)
            .chain([row.shown_end])
            .min_by(|a, b| distance(*a).total_cmp(&distance(*b)))
            .unwrap_or(start)
    }

    /// Returns the new index and the goal x used. Moving past the first or last line goes to the
    /// text start or end.
    #[must_use]
    pub fn vertical(&self, index: usize, goal_x: Option<f32>, direction: Vertical) -> (usize, f32) {
        let line = self.line_of(index);
        let x = goal_x.unwrap_or_else(|| self.x_of(line, index));
        let target = match direction {
            Vertical::Up => line.checked_sub(1),
            Vertical::Down => Some(line + 1).filter(|next| *next < self.count()),
        };
        let moved = match (target, direction) {
            (Some(target), _) => self.index_at(target, x),
            (None, Vertical::Up) => 0,
            (None, Vertical::Down) => self.text.len(),
        };
        (moved, x)
    }
}

#[cfg(test)]
mod tests;
