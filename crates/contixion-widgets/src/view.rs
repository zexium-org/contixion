//! ウィジェットの描画記述。
//!
//! ウィジェットは `View` を返す。ホストは `View::build` で `Tree` を構築し、
//! 返された `Placed` の矩形 (レイアウト結果) にテキストを描く。

use std::ops::Range;

use crate::num::usize_f32;
use contixion_icons::IconName;
use contixion_input::{Composition, TextInputState};
use contixion_layout::{
    AUTO, Align, Axis, Justify, LayoutKind, LayoutNode, NodeId, Paint, Tree, TreeBuilder, TreeError,
};
use contixion_tokens::{Scale, Theme, token_by_name};

use crate::common::{Size, resolve_color_or, resolve_length_or};
use crate::host::Target;

pub const CLEAR: [f32; 4] = [0.0; 4];

/// オーバーレイ系ウィジェットのプレビュー寸法 (論理 px)。
pub(crate) const PREVIEW: [f32; 2] = [240.0, 140.0];

#[derive(Debug, Clone, PartialEq)]
pub struct TextRun {
    pub text: String,
    pub size: f32,
    pub weight: f32,
    pub color: [f32; 4],
}

/// アイコン。`size` は一辺、`color` は塗り。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IconRun {
    pub name: IconName,
    pub size: f32,
    pub color: [f32; 4],
}

#[derive(Debug, Clone, PartialEq)]
pub struct View {
    pub layout: LayoutNode,
    pub paint: Paint,
    pub text: Option<TextRun>,
    pub icon: Option<IconRun>,
    /// ヒット判定の対象にする `tag`。`hit_test` が返す。
    pub target: Option<u32>,
    pub children: Vec<Self>,
}

/// テキストを持つノードと、そのテキスト。
#[derive(Debug, Clone, PartialEq)]
pub struct Placed {
    pub node: NodeId,
    pub run: TextRun,
}

/// アイコンを持つノードと、そのアイコン。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlacedIcon {
    pub node: NodeId,
    pub run: IconRun,
}

/// `View::build` の結果。
#[derive(Debug, Clone)]
pub struct Built {
    pub tree: Tree,
    pub placed: Vec<Placed>,
    pub icons: Vec<PlacedIcon>,
    /// `View::target` を持つノード。前順。
    pub targets: Vec<Target>,
    /// ビューの根のノード。
    pub root: NodeId,
}

/// テキストの [幅, 高さ] を返す。
pub type Measure<'a> = &'a dyn Fn(&TextRun) -> [f32; 2];

fn scaled(v: f32, k: f32) -> f32 {
    if v == AUTO || v >= f32::MAX / 2.0 {
        v
    } else {
        v * k
    }
}

impl View {
    fn stack(axis: Axis) -> Self {
        Self::with_kind(LayoutKind::Stack, axis)
    }

    fn with_kind(kind: LayoutKind, axis: Axis) -> Self {
        Self {
            layout: LayoutNode {
                kind: kind as u32,
                axis: axis as u32,
                ..LayoutNode::default()
            },
            paint: Paint::solid(CLEAR),
            text: None,
            icon: None,
            target: None,
            children: Vec::new(),
        }
    }

    #[must_use]
    pub fn row() -> Self {
        Self::stack(Axis::Row)
    }

    #[must_use]
    pub fn column() -> Self {
        Self::stack(Axis::Column)
    }

    /// 子を内側の原点 + `margin` へ重ねて置く。
    #[must_use]
    pub fn boxed() -> Self {
        Self::with_kind(LayoutKind::Box, Axis::Row)
    }

    /// `boxed` と同じ配置で、子孫を自身の矩形で切り取る。
    #[must_use]
    pub fn clip() -> Self {
        Self::with_kind(LayoutKind::Clip, Axis::Row)
    }

    #[must_use]
    pub fn empty() -> Self {
        Self::boxed().size(0.0, 0.0)
    }

    pub fn text(text: impl Into<String>, size: f32, weight: f32, color: [f32; 4]) -> Self {
        let mut v = Self::boxed();
        v.text = Some(TextRun {
            text: text.into(),
            size,
            weight,
            color,
        });
        v
    }

    /// 一辺 `size` の正方形にアイコンを描く。
    #[must_use]
    pub fn icon(name: IconName, size: f32, color: [f32; 4]) -> Self {
        let mut v = Self::boxed().size(size, size);
        v.icon = Some(IconRun { name, size, color });
        v
    }

    #[must_use]
    pub const fn size(mut self, w: f32, h: f32) -> Self {
        self.layout.size = [w, h];
        self
    }

    #[must_use]
    pub const fn width(mut self, w: f32) -> Self {
        self.layout.size[0] = w;
        self
    }

    #[must_use]
    pub const fn height(mut self, h: f32) -> Self {
        self.layout.size[1] = h;
        self
    }

    #[must_use]
    pub const fn min_width(mut self, w: f32) -> Self {
        self.layout.min[0] = w;
        self
    }

    #[must_use]
    pub const fn min_height(mut self, h: f32) -> Self {
        self.layout.min[1] = h;
        self
    }

    #[must_use]
    pub(crate) const fn min_size(self, w: f32, h: f32) -> Self {
        self.min_width(w).min_height(h)
    }

    #[must_use]
    pub const fn max_width(mut self, w: f32) -> Self {
        self.layout.max[0] = w;
        self
    }

    #[must_use]
    pub const fn pad(mut self, left: f32, top: f32, right: f32, bottom: f32) -> Self {
        self.layout.padding = [left, top, right, bottom];
        self
    }

    #[must_use]
    pub const fn pad_x(self, p: f32) -> Self {
        let [_, t, _, b] = self.layout.padding;
        self.pad(p, t, p, b)
    }

    #[must_use]
    pub const fn pad_y(self, p: f32) -> Self {
        let [l, _, r, _] = self.layout.padding;
        self.pad(l, p, r, p)
    }

    #[must_use]
    pub const fn pad_all(self, p: f32) -> Self {
        self.pad(p, p, p, p)
    }

    #[must_use]
    pub const fn margin(mut self, left: f32, top: f32, right: f32, bottom: f32) -> Self {
        self.layout.margin = [left, top, right, bottom];
        self
    }

    /// `boxed` の親の内側原点からの位置。
    #[must_use]
    pub const fn at(self, x: f32, y: f32) -> Self {
        self.margin(x, y, 0.0, 0.0)
    }

    /// `clip` の子の原点を `-[x, y]` だけ移動する。`clip` 以外では無視される。
    #[must_use]
    pub const fn scroll(mut self, x: f32, y: f32) -> Self {
        self.layout.scroll = [x, y];
        self
    }

    #[must_use]
    pub const fn gap(mut self, g: f32) -> Self {
        self.layout.gap = g;
        self
    }

    /// ヒット判定の対象にする。`tag` はホストが決め、同一ツリー内で一意にする。
    #[must_use]
    pub const fn target(mut self, tag: u32) -> Self {
        self.target = Some(tag);
        self
    }

    #[must_use]
    pub const fn grow(mut self, g: f32) -> Self {
        self.layout.grow = g;
        self
    }

    #[must_use]
    pub const fn border(mut self, width: f32, color: [f32; 4]) -> Self {
        self.layout.border = [width; 4];
        self.paint.border_color = color;
        self
    }

    /// 下辺だけの枠。幅は内側に含まれ、配置を変えない。
    #[must_use]
    pub const fn border_bottom(mut self, width: f32, color: [f32; 4]) -> Self {
        self.layout.border[3] = width;
        self.paint.border_color = color;
        self
    }

    #[must_use]
    pub const fn fill(mut self, color: [f32; 4]) -> Self {
        self.paint.fill = color;
        self.paint.fill_end = color;
        self
    }

    /// `angle` (rad): 0 は左から右、π/2 は上から下。
    #[must_use]
    pub const fn gradient(mut self, from: [f32; 4], to: [f32; 4], angle: f32) -> Self {
        self.paint.fill = from;
        self.paint.fill_end = to;
        self.paint.gradient_angle = angle;
        self
    }

    #[must_use]
    pub const fn radius(mut self, r: f32) -> Self {
        self.paint.corner_radius = [r; 4];
        self
    }

    /// [左上, 右上, 右下, 左下]。
    #[must_use]
    pub(crate) const fn radii(mut self, r: [f32; 4]) -> Self {
        self.paint.corner_radius = r;
        self
    }

    #[must_use]
    pub const fn shadow(
        mut self,
        color: [f32; 4],
        offset: [f32; 2],
        blur: f32,
        spread: f32,
    ) -> Self {
        self.paint.shadow_color = color;
        self.paint.shadow_offset = offset;
        self.paint.shadow_blur = blur;
        self.paint.shadow_spread = spread;
        self
    }

    #[must_use]
    pub const fn align_center(mut self) -> Self {
        self.layout.align = Align::Center as u32;
        self
    }

    #[must_use]
    pub const fn stretch(mut self) -> Self {
        self.layout.align = Align::Stretch as u32;
        self
    }

    #[must_use]
    pub const fn justify_center(mut self) -> Self {
        self.layout.justify = Justify::Center as u32;
        self
    }

    #[must_use]
    pub(crate) const fn justify_end(mut self) -> Self {
        self.layout.justify = Justify::End as u32;
        self
    }

    #[must_use]
    pub(crate) const fn between(mut self) -> Self {
        self.layout.justify = Justify::SpaceBetween as u32;
        self
    }

    #[must_use]
    pub fn with(mut self, child: Self) -> Self {
        self.children.push(child);
        self
    }

    #[must_use]
    pub fn with_all(mut self, children: impl IntoIterator<Item = Self>) -> Self {
        self.children.extend(children);
        self
    }

    /// 全ての長さ・角丸・影・文字サイズを `k` 倍する (表示倍率)。
    #[must_use]
    pub fn scaled(mut self, k: f32) -> Self {
        self.scale_in_place(k);
        self
    }

    fn scale_in_place(&mut self, k: f32) {
        let n = &mut self.layout;
        for field in [
            &mut n.size[..],
            &mut n.min[..],
            &mut n.max[..],
            &mut n.padding[..],
            &mut n.margin[..],
            &mut n.border[..],
        ] {
            for v in field {
                *v = scaled(*v, k);
            }
        }
        n.gap = scaled(n.gap, k);
        n.basis = scaled(n.basis, k);
        for v in &mut n.scroll {
            *v *= k;
        }
        let p = &mut self.paint;
        for v in p.corner_radius.iter_mut().chain(p.shadow_offset.iter_mut()) {
            *v *= k;
        }
        p.shadow_blur *= k;
        p.shadow_spread *= k;
        if let Some(t) = &mut self.text {
            t.size *= k;
        }
        if let Some(i) = &mut self.icon {
            i.size *= k;
        }
        for c in &mut self.children {
            c.scale_in_place(k);
        }
    }

    /// ノードを `parent` の子として追加する。ノード数が添字の範囲を超えた場合は `TreeError::TooManyNodes` を返す。テキストを持つノードは `measure` の値で
    /// 未指定 (`AUTO`) の寸法を決め、`placed` へ記録する。アイコンは `icons`、`target` は `targets` へ記録する。
    pub(crate) fn attach(
        &self,
        tree: &mut TreeBuilder,
        parent: NodeId,
        measure: Measure<'_>,
        placed: &mut Vec<Placed>,
        icons: &mut Vec<PlacedIcon>,
        targets: &mut Vec<Target>,
    ) -> Result<NodeId, TreeError> {
        let mut node = self.layout;
        if let Some(run) = &self.text {
            let [w, h] = measure(run);
            if node.size[0] == AUTO {
                node.size[0] = w;
            }
            if node.size[1] == AUTO {
                node.size[1] = h;
            }
        }
        let id = tree.add(parent, node, self.paint)?;
        if let Some(run) = &self.text {
            placed.push(Placed {
                node: id,
                run: run.clone(),
            });
        }
        if let Some(run) = self.icon {
            icons.push(PlacedIcon { node: id, run });
        }
        if let Some(tag) = self.target {
            targets.push(Target { node: id, tag });
        }
        for c in &self.children {
            c.attach(tree, id, measure, placed, icons, targets)?;
        }
        Ok(id)
    }

    /// 透明な根の下へ展開した単独ツリーを返す。根の寸法は `viewport`。
    ///
    /// # Errors
    ///
    /// 展開したノードが `Tree` の検証に失敗した場合 `TreeError` を返す。
    pub fn build(&self, measure: Measure<'_>) -> Result<Built, TreeError> {
        let mut tree = TreeBuilder::new(LayoutNode::default(), Paint::solid(CLEAR));
        let parent = tree.root();
        let mut placed = Vec::new();
        let mut icons = Vec::new();
        let mut targets = Vec::new();
        let root = self.attach(
            &mut tree,
            parent,
            measure,
            &mut placed,
            &mut icons,
            &mut targets,
        )?;
        Ok(Built {
            tree: tree.build()?,
            placed,
            icons,
            targets,
            root,
        })
    }
}

/// `Size` に対応するフォントサイズ。
#[must_use]
pub fn font(size: Size, scale: Scale) -> f32 {
    let (name, fallback) = match size {
        Size::S => ("font-size-75", 12.0),
        Size::M => ("font-size-100", 14.0),
        Size::L => ("font-size-200", 16.0),
        Size::XL => ("font-size-300", 18.0),
    };
    resolve_length_or(token_by_name(name), Theme::Light, scale, fallback)
}

#[must_use]
pub fn content_color(theme: Theme, scale: Scale, disabled: bool) -> [f32; 4] {
    if disabled {
        resolve_color_or(
            token_by_name("disabled-content-color"),
            theme,
            scale,
            [0.55, 0.55, 0.55, 1.0],
        )
    } else {
        resolve_color_or(
            token_by_name("neutral-content-color-default"),
            theme,
            scale,
            [0.15, 0.15, 0.15, 1.0],
        )
    }
}

#[must_use]
pub(crate) fn subdued_color(theme: Theme, scale: Scale) -> [f32; 4] {
    resolve_color_or(
        token_by_name("neutral-subdued-content-color-default"),
        theme,
        scale,
        [0.4, 0.4, 0.4, 1.0],
    )
}

#[must_use]
pub(crate) fn accent_color(theme: Theme, scale: Scale) -> [f32; 4] {
    resolve_color_or(
        token_by_name("accent-color-900"),
        theme,
        scale,
        [0.35, 0.3, 0.95, 1.0],
    )
}

/// 名前で指定したトークンの色。未解決なら中間灰。
#[must_use]
pub fn token_color(name: &str, theme: Theme, scale: Scale) -> [f32; 4] {
    resolve_color_or(token_by_name(name), theme, scale, [0.5, 0.5, 0.5, 1.0])
}

#[must_use]
pub fn gray(step: u32, theme: Theme, scale: Scale) -> [f32; 4] {
    token_color(&format!("gray-{step}"), theme, scale)
}

/// 中立色の選択面 (`neutral-background-color-selected-default`) に重ねる記号の色。
#[must_use]
pub(crate) fn inverse_color(theme: Theme, scale: Scale) -> [f32; 4] {
    token_color("icon-color-inverse", theme, scale)
}

#[must_use]
pub(crate) fn white(theme: Theme, scale: Scale) -> [f32; 4] {
    resolve_color_or(token_by_name("white"), theme, scale, [1.0; 4])
}

#[must_use]
pub fn disc(d: f32, color: [f32; 4]) -> View {
    View::boxed().size(d, d).radius(d / 2.0).fill(color)
}

#[must_use]
pub(crate) fn ring(d: f32, thickness: f32, color: [f32; 4]) -> View {
    View::boxed()
        .size(d, d)
        .radius(d / 2.0)
        .border(thickness, color)
}

/// 一辺 `box_d` の正方形内で、中心から `radius` の円周上、上から時計回りに `turn` 周の位置へ
/// 直径 `dot` の `v` を置く。
#[must_use]
pub(crate) fn on_circle(box_d: f32, radius: f32, turn: f32, dot: f32, v: View) -> View {
    let theta = turn * std::f32::consts::TAU;
    v.at(
        (radius.mul_add(theta.sin(), box_d / 2.0) - dot / 2.0).max(0.0),
        (radius.mul_add(-theta.cos(), box_d / 2.0) - dot / 2.0).max(0.0),
    )
}

/// 円周上の `from` 周から `from + sweep` 周まで、直径 `dot` の点を `count + 1` 個置く。
pub(crate) fn arc_dots(
    box_d: f32,
    radius: f32,
    dot: f32,
    from: f32,
    sweep: f32,
    count: usize,
    color: impl Fn(f32) -> [f32; 4],
) -> Vec<View> {
    (0..=count)
        .map(|i| {
            let turn = from + sweep * usize_f32(i) / usize_f32(count.max(1));
            on_circle(box_d, radius, turn, dot, disc(dot, color(turn)))
        })
        .collect()
}

/// 浮かせる面 (Popover, Menu, Dialog, Tray の土台)。
#[must_use]
pub fn surface(theme: Theme, scale: Scale) -> View {
    View::column()
        .fill(resolve_color_or(
            token_by_name("background-layer-2-color"),
            theme,
            scale,
            [1.0; 4],
        ))
        .border(
            resolve_length_or(token_by_name("border-width-100"), Theme::Light, scale, 1.0),
            gray(300, theme, scale),
        )
        .radius(resolve_length_or(
            token_by_name("corner-radius-100"),
            Theme::Light,
            scale,
            8.0,
        ))
        .shadow(
            token_color("drop-shadow-elevated-color", theme, scale),
            [0.0, 2.0],
            8.0,
            0.0,
        )
}

/// 入力欄の状態。
#[derive(Debug, Clone, Copy, Default)]
pub struct FieldStyle {
    pub size: Size,
    pub height: f32,
    pub disabled: bool,
    pub invalid: bool,
    pub quiet: bool,
    pub hovered: bool,
    pub focused: bool,
    pub pill: bool,
}

/// 入力欄の外枠 (Textfield, Search, `NumberField`, Picker, Combobox, `ColorField`)。
#[must_use]
pub fn field(theme: Theme, scale: Scale, s: &FieldStyle) -> View {
    let (border_name, border_width) = if s.disabled {
        ("disabled-border-color", 1.0)
    } else if s.invalid {
        ("negative-border-color-default", 1.0)
    } else if s.focused {
        ("focus-indicator-color", 2.0)
    } else if s.hovered {
        ("gray-600", 1.0)
    } else {
        ("gray-500", 1.0)
    };
    let border = resolve_color_or(
        token_by_name(border_name),
        theme,
        scale,
        [0.5, 0.5, 0.5, 1.0],
    );
    let fill = if s.quiet {
        CLEAR
    } else if s.disabled {
        resolve_color_or(
            token_by_name("disabled-background-color"),
            theme,
            scale,
            [0.9, 0.9, 0.9, 1.0],
        )
    } else {
        resolve_color_or(token_by_name("gray-50"), theme, scale, [1.0; 4])
    };
    let radius = if s.pill {
        s.height / 2.0
    } else {
        resolve_length_or(token_by_name("corner-radius-100"), Theme::Light, scale, 8.0)
    };
    View::row()
        .height(s.height)
        .min_width(192.0)
        .pad_x(12.0 - border_width)
        .gap(8.0)
        .align_center()
        .fill(fill)
        .border(border_width, border)
        .radius(radius)
}

/// 入力欄の文字。空なら `placeholder` を薄い色で返す。
#[must_use]
pub(crate) fn field_text(
    value: &str,
    placeholder: &str,
    size: Size,
    disabled: bool,
    theme: Theme,
    scale: Scale,
) -> View {
    let fs = font(size, scale);
    if value.is_empty() {
        View::text(placeholder, fs, 400.0, subdued_color(theme, scale))
    } else {
        View::text(value, fs, 400.0, content_color(theme, scale, disabled))
    }
}

/// 親の寸法 `w` × `h` に重ねる枠線。親の配置と子の位置を変えない。最後の子として追加する。
#[must_use]
pub(crate) fn focus_ring(w: f32, h: f32, radius: f32, color: [f32; 4]) -> View {
    View::boxed()
        .size(w, h)
        .at(0.0, 0.0)
        .radius(radius)
        .border(2.0, color)
}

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

/// 1 行入力の本文。変換中の文字列 (下線)、変換対象の節 (太い下線)、選択範囲、キャレットを描く。
///
/// 根を 0 とした前順の節点: 文字層 = 1、文字層の子 = 2 以降 (`span_count` 個)、
/// キャレット層 = 2 + `span_count`、その先頭の透明な文字 = 3 + `span_count`、
/// キャレット = 4 + `span_count`。キャレット層は `focused` かつ非 disabled のときだけ存在する。
#[must_use]
pub(crate) fn text_edit(
    input: &TextInputState,
    placeholder: &str,
    size: Size,
    disabled: bool,
    focused: bool,
    theme: Theme,
    scale: Scale,
) -> View {
    let fs = font(size, scale);
    let line = fs * 1.4;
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
                    let run = View::text(composition.text.get(range)?, fs, 400.0, content);
                    Some(match span {
                        Span::Plain => run,
                        Span::Selected => run.fill(selection),
                        Span::Preedit => run.border_bottom(1.0, content),
                        Span::Emphasis => run.border_bottom(2.0, content),
                    })
                }),
        )
    };
    let mut v = View::boxed().height(line).grow(1.0).with(text);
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
pub(crate) fn caret_offset(input: &TextInputState) -> Option<usize> {
    let composition = input.composition();
    composition.caret?;
    let span_count = if composition.text.is_empty() {
        1
    } else {
        spans(input, &composition).len()
    };
    Some(4 + span_count)
}
