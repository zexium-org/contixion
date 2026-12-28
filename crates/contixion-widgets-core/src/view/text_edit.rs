use std::ops::Range;

use contixion_input::{Composition, TextInputState};

use crate::common::Size;
use crate::num::usize_f32;
use crate::tokens::{Scale, Theme};

use super::color::{accent_color, content_color, font, line_height, subdued_color};
use super::shapes::FieldStyle;
use super::types::{CLEAR, View};

const CARET_WIDTH: f32 = 1.5;
const SELECTION_ALPHA: f32 = 0.3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Span {
    Plain,
    Selected,
    Preedit,
    Emphasis,
}

/// 描画文字列を、装飾が等しい連続範囲へ分ける。空文字列は空の結果。
fn spans(input: &TextInputState, composition: &Composition) -> Vec<(Range<usize>, Span)> {
    let len = composition.text.len();
    let selection = if composition.preedit.is_none() {
        input.selection()
    } else {
        0..0
    };
    let mut cuts = vec![0, len];
    for range in [
        composition.preedit.as_ref(),
        composition.emphasis.as_ref(),
        Some(&selection),
    ]
    .into_iter()
    .flatten()
    {
        cuts.extend([range.start, range.end]);
    }
    cuts.retain(|cut| *cut <= len);
    cuts.sort_unstable();
    cuts.dedup();
    cuts.iter()
        .zip(cuts.iter().skip(1))
        .map(|(&start, &end)| {
            let range = start..end;
            let at =
                |r: &Option<Range<usize>>| r.as_ref().is_some_and(|r| r.contains(&range.start));
            let span = if at(&composition.emphasis) {
                Span::Emphasis
            } else if at(&composition.preedit) {
                Span::Preedit
            } else if selection.contains(&range.start) {
                Span::Selected
            } else {
                Span::Plain
            };
            (range, span)
        })
        .collect()
}

/// 装飾が等しい 1 範囲の文字。
fn span_view(text: &str, span: Span, fs: f32, content: [f32; 4], selection: [f32; 4]) -> View {
    let run = View::text(text, fs, 400.0, content);
    match span {
        Span::Plain => run,
        Span::Selected => run.fill(selection),
        Span::Preedit => run.border_bottom(1.0, content),
        Span::Emphasis => run.border_bottom(2.0, content),
    }
}

/// 1 行入力の本文。変換中の文字列 (下線)、変換対象の節 (太い下線)、選択範囲、キャレットを描く。
///
/// 根は `Clip`。ホストは `View::node_mut` で根の `scroll` を設定し、キャレットが見えるように横へ動かせる。
///
/// 根を 0 とした前順の節点: 文字層 = 1、文字層の子 = 2 以降 (`span_count` 個)、
/// キャレット層 = 2 + `span_count`、その先頭の透明な文字 = 3 + `span_count`、
/// キャレット = 4 + `span_count`。キャレット層は `focused` かつ非 disabled のときだけ存在する。
#[must_use]
pub fn text_edit(
    input: &TextInputState,
    placeholder: &str,
    size: Size,
    disabled: bool,
    focused: bool,
    theme: Theme,
    scale: Scale,
) -> View {
    let fs = font(size, scale);
    let line = line_height(size, scale);
    let content = content_color(theme, scale, disabled);
    let composition = input.composition();
    let mut selection = accent_color(theme, scale);
    selection[3] = SELECTION_ALPHA;
    let layer = || View::row().height(line).align_center();

    let text = if composition.text.is_empty() {
        layer().with(View::text(
            placeholder,
            fs,
            400.0,
            subdued_color(theme, scale),
        ))
    } else {
        layer().with_all(
            spans(input, &composition)
                .into_iter()
                .filter_map(|(range, span)| {
                    Some(span_view(
                        composition.text.get(range)?,
                        span,
                        fs,
                        content,
                        selection,
                    ))
                }),
        )
    };
    let mut v = View::clip().height(line).grow(1.0).with(text);
    if let (true, false, Some(caret)) = (focused, disabled, composition.caret) {
        let prefix = composition.text.get(..caret).unwrap_or_default();
        let color = if input.caret_hidden { CLEAR } else { content };
        v = v.with(
            layer()
                .with(View::text(prefix, fs, 400.0, CLEAR))
                .with(View::boxed().size(CARET_WIDTH, fs * 1.2).fill(color)),
        );
    }
    v
}

/// `text_edit` の根からキャレットまでの前順距離。カーソルが無ければ `None`。
#[must_use]
pub fn caret_offset(input: &TextInputState) -> Option<usize> {
    let composition = input.composition();
    composition.caret?;
    let span_count = if composition.text.is_empty() {
        1
    } else {
        spans(input, &composition).len()
    };
    Some(4 + span_count)
}

/// `\n` で区切った行の範囲。末尾の `\r` は含めない。空文字列は空の 1 行。
/// 折り返さない描画 (`LineMap` を持たない場合) に使う。
#[must_use]
pub fn hard_lines(text: &str) -> Vec<Range<usize>> {
    let mut start = 0;
    text.split('\n')
        .map(|part| {
            let range = start..start + part.trim_end_matches('\r').len();
            start += part.len() + 1;
            range
        })
        .collect()
}

/// 本文が空なら 1 行で子は 1 つ (placeholder)。そうでなければ、各行の描画範囲と交わる装飾範囲。
fn area_rows(
    input: &TextInputState,
    composition: &Composition,
    lines: &[Range<usize>],
) -> Vec<Vec<(Range<usize>, Span)>> {
    if composition.text.is_empty() {
        return vec![vec![(0..0, Span::Plain)]];
    }
    let all = spans(input, composition);
    let whole = 0..composition.text.len();
    let lines = if lines.is_empty() {
        std::slice::from_ref(&whole)
    } else {
        lines
    };
    lines
        .iter()
        .map(|line| {
            all.iter()
                .filter_map(|(range, span)| {
                    let (start, end) = (range.start.max(line.start), range.end.min(line.end));
                    (start < end).then_some((start..end, *span))
                })
                .collect()
        })
        .collect()
}

/// キャレットのある行。`lines` の先頭が `caret` 以下で最後の行。
fn caret_line(lines: &[Range<usize>], caret: usize) -> usize {
    lines
        .partition_point(|r| r.start <= caret)
        .saturating_sub(1)
}

/// 複数行入力の本文。行ごとに 1 つの row を縦に積み、行ごとに選択の塗り・変換中の下線を描く。
///
/// `lines` は描画文字列 (`TextInputState::composition().text`) 上の各行の描画範囲 (バイト)。
/// 改行と、折り返しでぶら下がる空白を含めない。先頭は昇順で、`LineMap` の `line_start`..`line_end` に等しい。
/// 空なら全体を 1 行として描く。キャレットは行頭からの前順の文字幅で置く (論理順の連結、左から右)。
///
/// 根は `Clip`。ホストは `View::node_mut` で根の `scroll` を設定し、キャレットの行が見えるように縦へ動かせる。
///
/// 根を 0 とした前順の節点: 内容の列 = 1。行 `i` の row = `2 + Σ_{j<i} (1 + c_j)`、その子 (span) が続く
/// (`c_j` は行 `j` の子の数。本文が空なら行は 1 つで子は placeholder の 1 つ)。
/// `K = 2 + Σ_all (1 + c_j)` として、キャレット層 = `K`、その先頭の透明な文字 = `K + 1`、キャレット = `K + 2`。
/// キャレット層は `focused` かつ非 disabled かつカーソルがあるときだけ存在する。
#[must_use]
pub fn text_area(
    input: &TextInputState,
    lines: &[Range<usize>],
    placeholder: &str,
    style: &FieldStyle,
    theme: Theme,
    scale: Scale,
) -> View {
    let fs = font(style.size, scale);
    let line = line_height(style.size, scale);
    let content = content_color(theme, scale, style.disabled);
    let composition = input.composition();
    let mut selection = accent_color(theme, scale);
    selection[3] = SELECTION_ALPHA;
    let row = || View::row().height(line).align_center();

    let rows = area_rows(input, &composition, lines);
    let column = if composition.text.is_empty() {
        View::column().with(row().with(View::text(
            placeholder,
            fs,
            400.0,
            subdued_color(theme, scale),
        )))
    } else {
        View::column().with_all(rows.iter().map(|spans| {
            row().with_all(spans.iter().filter_map(|(range, span)| {
                Some(span_view(
                    composition.text.get(range.clone())?,
                    *span,
                    fs,
                    content,
                    selection,
                ))
            }))
        }))
    };
    let mut v = View::clip().grow(1.0).with(column);
    if let (true, false, Some(caret)) = (style.focused, style.disabled, composition.caret) {
        let at = caret_line(lines, caret);
        let (start, end) = lines.get(at).map_or((0, 0), |r| (r.start, r.end));
        let prefix = composition
            .text
            .get(start..caret.max(start).min(end.max(start)))
            .unwrap_or_default();
        let color = if input.caret_hidden { CLEAR } else { content };
        v = v.with(
            row()
                .at(0.0, usize_f32(at) * line)
                .with(View::text(prefix, fs, 400.0, CLEAR))
                .with(View::boxed().size(CARET_WIDTH, fs * 1.2).fill(color)),
        );
    }
    v
}

/// `text_area` の根から各行の row までの前順距離。
#[must_use]
pub fn area_row_offsets(input: &TextInputState, lines: &[Range<usize>]) -> Vec<usize> {
    let mut next = 2;
    area_rows(input, &input.composition(), lines)
        .iter()
        .map(|spans| {
            let at = next;
            next += 1 + spans.len();
            at
        })
        .collect()
}

/// `text_area` の根からキャレットまでの前順距離。カーソルが無ければ `None`。
#[must_use]
pub fn area_caret_offset(input: &TextInputState, lines: &[Range<usize>]) -> Option<usize> {
    let composition = input.composition();
    composition.caret?;
    let nodes: usize = area_rows(input, &composition, lines)
        .iter()
        .map(|spans| 1 + spans.len())
        .sum();
    Some(2 + nodes + 2)
}
