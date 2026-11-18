//! 折り返した本文の行と、行内のキャレット位置。
//!
//! 位置はすべて元文字列内の UTF-8 バイト位置。`ShapedLine` は視覚順 (左から右) のグリフ列で、
//! 各グリフの `cluster` が論理位置を表す。双方向テキストでは視覚順と論理順が異なるため、
//! クラスタ単位で論理位置と視覚上の端を対応付ける。
//!
//! - 行の範囲は、次の行の先頭までを含む。末尾の改行・折り返しの空白は直前の行に属し、
//!   全てのバイト位置がちょうど 1 行に属する。
//! - 折り返し位置の添字は次の行に属する。`text.len()` は最終行に属する。
//! - 末尾が改行の本文と空の本文は、末尾に空の行を 1 つ持つ。
//! - 折り返しでぶら下がる空白は描かない (行の幅に含めない)。改行直前の空白と最終行の末尾の空白は描く。
//! - 双方向テキストの境界の添字は、論理順で後ろのクラスタの先頭側の端に置く。行末は最後のクラスタの末尾側の端に置く。

use std::ops::Range;

use unicode_segmentation::UnicodeSegmentation;

use crate::fonts::FontSystem;
use crate::num::{u32_f32, usize_u32};
use crate::shape::{ShapedLine, Shaper, TextError, TextStyle};

/// 論理上の 1 クラスタが占める視覚上の区間。
#[derive(Debug, Clone, Copy, PartialEq)]
struct Cluster {
    start: usize,
    end: usize,
    left: f32,
    right: f32,
    rtl: bool,
}

impl Cluster {
    /// 論理順で先頭側の端。
    const fn leading(&self) -> f32 {
        if self.rtl { self.right } else { self.left }
    }

    /// 論理順で末尾側の端。
    const fn trailing(&self) -> f32 {
        if self.rtl { self.left } else { self.right }
    }
}

/// 同じ `cluster` を持つグリフを 1 つの区間へまとめ、論理順 (`cluster` の昇順) に並べる。
/// 最後のクラスタの `end` は `line.range.end`。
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

/// UAX #14 の必須改行 (BK, CR, LF, NL) の文字。
const fn is_break(c: char) -> bool {
    matches!(
        c,
        '\n' | '\r' | '\u{b}' | '\u{c}' | '\u{85}' | '\u{2028}' | '\u{2029}'
    )
}

/// 末尾の改行のバイト長。改行がなければ 0。`\r\n` は 2。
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
    /// 描く文字列の終端。`range.start` 以上、`range.end` 以下。
    shown_end: usize,
}

impl Row {
    /// 行内の添字 `index` の視覚上の x。範囲外の添字は両端へ収める。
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

/// 上下方向の移動。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Vertical {
    Up,
    Down,
}

/// 折り返した本文の行の表。行は 1 つ以上ある。
#[derive(Debug, Clone)]
pub struct LineMap {
    text: String,
    lines: Vec<Range<usize>>,
    rows: Vec<Row>,
}

impl LineMap {
    /// `text` を `max_width` で折り返し、行の表を作る。
    ///
    /// # Errors
    ///
    /// フォントを読み込めない場合 `TextError::Font`、シェーピングに失敗した場合 `TextError::Shape` を返す。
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

    /// `Shaper::wrap` の結果から作る。`lines` は連続し、先頭は 0 から始まる。
    /// `empty` は空文字列のシェーピング結果で、末尾の空の行に使う。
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

    /// 各行のバイト範囲。次の行の先頭までを含む。
    #[must_use]
    pub fn lines(&self) -> &[Range<usize>] {
        &self.lines
    }

    #[must_use]
    pub fn shaped(&self, line: usize) -> Option<&ShapedLine> {
        self.rows.get(line).map(|row| &row.shaped)
    }

    /// 行の先頭の添字。
    #[must_use]
    pub fn line_start(&self, line: usize) -> usize {
        self.lines.get(line).map_or(self.text.len(), |r| r.start)
    }

    /// 描く文字列の終端の添字。行末の改行と、折り返しでぶら下がる空白の前。
    #[must_use]
    pub fn line_end(&self, line: usize) -> usize {
        self.rows
            .get(line)
            .map_or(self.text.len(), |row| row.shown_end)
    }

    /// 添字が属する行。
    #[must_use]
    pub fn line_of(&self, index: usize) -> usize {
        self.lines
            .partition_point(|r| r.start <= index)
            .saturating_sub(1)
    }

    /// 行の左端から、添字の位置までの距離。
    #[must_use]
    pub fn x_of(&self, line: usize, index: usize) -> f32 {
        self.rows
            .get(line)
            .map_or(0.0, |row| row.x_of(&self.text, index))
    }

    /// 行の左端から `x` に最も近い書記素境界の添字。距離が等しければ小さい添字。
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

    /// 上下へ 1 行動かした添字と、使った目標の x。`goal_x` が `None` なら現在の x を目標にする。
    /// 先頭行の上は本文の先頭、最終行の下は本文の末尾。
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
mod tests {
    use super::*;
    use crate::fonts::FontId;
    use crate::shape::ShapedGlyph;

    const GLYPH: f32 = 10.0;

    fn glyph(cluster: usize, x: f32, advance: f32, rtl: bool) -> ShapedGlyph {
        ShapedGlyph {
            font: FontId::synthetic(),
            glyph: 1,
            x,
            y: 0.0,
            advance,
            cluster: usize_u32(cluster),
            rtl,
        }
    }

    fn shaped(range: Range<usize>, glyphs: Vec<ShapedGlyph>) -> ShapedLine {
        let width = glyphs.iter().map(|g| g.advance).sum();
        ShapedLine {
            glyphs,
            width,
            ascent: 12.0,
            descent: 4.0,
            leading: 0.0,
            style: TextStyle::default(),
            range,
        }
    }

    /// 左から右の文字列 `text[range]` を、1 文字 `GLYPH` 幅で並べる。
    fn ltr(text: &str, range: Range<usize>) -> ShapedLine {
        let glyphs = text
            .get(range.clone())
            .unwrap_or_default()
            .char_indices()
            .map(|(offset, _)| {
                glyph(
                    range.start + offset,
                    u32_f32(usize_u32(offset)) * GLYPH,
                    GLYPH,
                    false,
                )
            })
            .collect();
        shaped(range, glyphs)
    }

    fn empty() -> ShapedLine {
        shaped(0..0, Vec::new())
    }

    fn build(text: &str, ranges: &[Range<usize>]) -> LineMap {
        let lines = ranges.iter().map(|r| ltr(text, r.clone())).collect();
        LineMap::new(text, lines, &empty())
    }

    #[test]
    fn empty_text_has_one_empty_line() {
        let map = build("", &[]);
        assert_eq!(map.lines(), std::slice::from_ref(&(0..0)));
        assert_eq!(map.line_of(0), 0);
        assert!((map.x_of(0, 0)).abs() < f32::EPSILON);
        assert_eq!(map.index_at(0, 100.0), 0);
    }

    #[test]
    fn trailing_newline_adds_an_empty_last_line() {
        let map = build("ab\n", std::slice::from_ref(&(0..2)));
        assert_eq!(map.lines(), [0..3, 3..3]);
        assert_eq!(map.line_of(2), 0);
        assert_eq!(map.line_of(3), 1);
        assert_eq!(map.line_end(0), 2);
        assert_eq!(map.line_start(1), 3);
    }

    #[test]
    fn blank_line_in_the_middle_keeps_its_own_range() {
        let map = build("a\n\nb", &[0..1, 2..2, 3..4]);
        assert_eq!(map.lines(), [0..2, 2..3, 3..4]);
        assert_eq!(map.line_of(2), 1);
        assert_eq!(map.index_at(1, 50.0), 2);
        assert_eq!(map.index_at(2, 50.0), 4);
    }

    #[test]
    fn soft_wrap_boundary_belongs_to_the_next_line() {
        let map = build("ab cd", &[0..2, 3..5]);
        assert_eq!(map.lines(), [0..3, 3..5]);
        assert_eq!(map.line_of(2), 0);
        assert_eq!(map.line_of(3), 1);
        assert_eq!(map.line_of(5), 1);
        assert_eq!(map.line_end(0), 2);
    }

    #[test]
    fn x_of_ltr_is_the_leading_edge_and_the_line_end_is_the_trailing_edge() {
        let map = build("abc", std::slice::from_ref(&(0..3)));
        for (index, x) in [(0, 0.0), (1, 10.0), (2, 20.0), (3, 30.0), (9, 30.0)] {
            assert!((map.x_of(0, index) - x).abs() < 1e-3, "{index}");
        }
    }

    #[test]
    fn index_at_picks_the_nearest_boundary_and_the_smaller_on_a_tie() {
        let map = build("abc", std::slice::from_ref(&(0..3)));
        for (x, index) in [
            (-5.0, 0),
            (4.0, 0),
            (5.0, 0),
            (6.0, 1),
            (26.0, 3),
            (99.0, 3),
        ] {
            assert_eq!(map.index_at(0, x), index, "{x}");
        }
    }

    #[test]
    fn index_at_never_returns_a_position_after_the_line_break() {
        let map = build("ab\ncd", &[0..2, 3..5]);
        assert_eq!(map.index_at(0, 99.0), 2);
        assert_eq!(map.index_at(1, 99.0), 5);
    }

    #[test]
    fn rtl_cluster_boundaries_run_from_right_to_left() {
        let text = "אבג";
        let glyphs = vec![
            glyph(4, 0.0, GLYPH, true),
            glyph(2, GLYPH, GLYPH, true),
            glyph(0, 2.0 * GLYPH, GLYPH, true),
        ];
        let line = shaped(0..6, glyphs);
        let map = LineMap::new(text, vec![line], &empty());
        for (index, x) in [(0, 30.0), (2, 20.0), (4, 10.0), (6, 0.0)] {
            assert!((map.x_of(0, index) - x).abs() < 1e-3, "{index}");
        }
        for (x, index) in [(31.0, 0), (19.0, 2), (9.0, 4), (-3.0, 6)] {
            assert_eq!(map.index_at(0, x), index, "{x}");
        }
    }

    #[test]
    fn mixed_direction_boundary_uses_the_following_cluster() {
        let text = "aא";
        let glyphs = vec![glyph(0, 0.0, GLYPH, false), glyph(1, GLYPH, GLYPH, true)];
        let map = LineMap::new(text, vec![shaped(0..3, glyphs)], &empty());
        assert!(2.0_f32.mul_add(-GLYPH, map.x_of(0, 1)).abs() < 1e-3);
        assert!((map.x_of(0, 3) - GLYPH).abs() < 1e-3);
    }

    #[test]
    fn index_inside_a_ligature_is_interpolated_by_characters() {
        let glyphs = vec![glyph(0, 0.0, 12.0, false), glyph(2, 12.0, GLYPH, false)];
        let map = LineMap::new("fix", vec![shaped(0..3, glyphs)], &empty());
        assert!((map.x_of(0, 1) - 6.0).abs() < 1e-3);
        assert!((map.x_of(0, 2) - 12.0).abs() < 1e-3);
    }

    #[test]
    fn vertical_keeps_the_goal_x_across_short_lines() {
        let map = build("abcd\nx\nabcd", &[0..4, 5..6, 7..11]);
        let (index, goal) = map.vertical(3, None, Vertical::Down);
        assert_eq!(index, 6);
        assert!((goal - 30.0).abs() < 1e-3);
        let (index, _) = map.vertical(index, Some(goal), Vertical::Down);
        assert_eq!(index, 10);
        let (index, _) = map.vertical(index, Some(goal), Vertical::Up);
        assert_eq!(index, 6);
    }

    #[test]
    fn vertical_at_the_first_and_last_line_goes_to_the_text_edges() {
        let map = build("ab\ncd", &[0..2, 3..5]);
        assert_eq!(map.vertical(1, None, Vertical::Up).0, 0);
        assert_eq!(map.vertical(4, None, Vertical::Down).0, 5);
    }

    #[test]
    fn trailing_break_table() {
        for (text, length) in [
            ("a", 0),
            ("a\n", 1),
            ("a\r\n", 2),
            ("a\r", 1),
            ("a\u{2028}", 3),
            ("a ", 0),
            ("", 0),
        ] {
            assert_eq!(trailing_break(text), length, "{text:?}");
        }
    }
}
