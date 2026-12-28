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
