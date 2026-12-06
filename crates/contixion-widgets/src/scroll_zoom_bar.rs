//! `ScrollZoomBarState` (SDD `scroll-zoom-bar` 準拠)。表示範囲 (`extent`) と位置 (`position`) を示す棒。
//!
//! 軌道の長さに対する割合で、つまみの長さと位置を決める。いずれも `0.0..=1.0`。
//! つまみの両端のハンドルが範囲の端を動かし (拡大縮小)、つまみ本体が位置を動かす (スクロール)。
//!
//! SDD の宣言は option と state のみで、寸法・色・anatomy を持たない (archive-only)。
//! 太さの表 `THICKNESS` と、`scaleDown`・`isDetached` の描画は SDD に根拠がなく、次の解釈による。
//! - `scaleDown`: 1 段小さい `size` で描く。
//! - `isDetached`: 太さ 1 本分の余白で端から離す。

use accesskit::{Node, Orientation, Role};
use contixion_core::{Effect, Reducer};

use crate::ScrollAxis;
use crate::tokens::{Scale, Theme};
use crate::view::{self, Interaction, View};

/// 太さ (論理 px)。`ScrollZoomBarSize` の順 (s, m, l)。
const THICKNESS: [f32; 3] = [6.0, 8.0, 12.0];
/// キー 1 回で動かす位置の割合。
const KEY_STEP: f32 = 0.1;
/// 表示範囲の下限。0 ではつまみとハンドルを掴めない。
const MIN_EXTENT: f32 = 0.05;

/// SDD の option `size`。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ScrollZoomBarSize {
    S,
    #[default]
    M,
    L,
}

impl ScrollZoomBarSize {
    const fn smaller(self) -> Self {
        match self {
            Self::S | Self::M => Self::S,
            Self::L => Self::M,
        }
    }
}

/// SDD の option 一式。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScrollZoomBarOptions {
    pub size: ScrollZoomBarSize,
    pub orientation: ScrollAxis,
    pub hide_track: bool,
    pub hide_handles: bool,
    pub scale_down: bool,
    pub is_detached: bool,
}

impl Default for ScrollZoomBarOptions {
    fn default() -> Self {
        Self {
            size: ScrollZoomBarSize::default(),
            orientation: ScrollAxis::Horizontal,
            hide_track: false,
            hide_handles: false,
            scale_down: false,
            is_detached: false,
        }
    }
}

/// `View::target` に付ける、ヒット判定の対象。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScrollZoomBarPart {
    Track,
    Thumb,
    StartHandle,
    EndHandle,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScrollZoomBarState {
    pub options: ScrollZoomBarOptions,
    extent: f32,
    position: f32,
    hovered: bool,
    focused: bool,
    active: bool,
}

impl Default for ScrollZoomBarState {
    fn default() -> Self {
        Self {
            options: ScrollZoomBarOptions::default(),
            extent: 1.0,
            position: 0.0,
            hovered: false,
            focused: false,
            active: false,
        }
    }
}

/// 軸方向の長さ `along` と、交差方向の長さ `across` から `[幅, 高さ]`。
const fn oriented(axis: ScrollAxis, along: f32, across: f32) -> [f32; 2] {
    match axis {
        ScrollAxis::Horizontal => [along, across],
        ScrollAxis::Vertical => [across, along],
    }
}

impl ScrollZoomBarState {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub const fn with_options(mut self, options: ScrollZoomBarOptions) -> Self {
        self.options = options;
        self
    }

    /// 表示範囲を変える。位置は、つまみが軌道に収まるよう丸める。
    pub const fn set_extent(&mut self, extent: f32) {
        self.extent = extent.clamp(MIN_EXTENT, 1.0);
        self.position = self.position.min(1.0 - self.extent);
    }

    pub const fn set_position(&mut self, position: f32) {
        self.position = position.clamp(0.0, 1.0 - self.extent);
    }

    /// 開始端を `edge` へ動かす。終端は動かず、範囲は `MIN_EXTENT` を下回らない。
    const fn set_start(&mut self, edge: f32) {
        let end = self.position + self.extent;
        let start = edge.max(0.0).min(end - MIN_EXTENT);
        self.position = start;
        self.extent = end - start;
    }

    /// 終端を `edge` へ動かす。開始端は動かず、範囲は `MIN_EXTENT` を下回らない。
    const fn set_end(&mut self, edge: f32) {
        let end = edge.max(self.position + MIN_EXTENT).min(1.0);
        self.extent = end - self.position;
    }

    #[must_use]
    pub const fn extent(&self) -> f32 {
        self.extent
    }

    #[must_use]
    pub const fn position(&self) -> f32 {
        self.position
    }

    /// state `hover`。
    #[must_use]
    pub const fn is_hovered(&self) -> bool {
        self.hovered
    }

    /// state `keyboard-focus`。
    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::ScrollBar
    }

    #[must_use]
    pub fn accesskit_node(&self) -> Node {
        let mut node = Node::new(Role::ScrollBar);
        node.set_orientation(match self.options.orientation {
            ScrollAxis::Horizontal => Orientation::Horizontal,
            ScrollAxis::Vertical => Orientation::Vertical,
        });
        node.set_numeric_value(f64::from(self.position));
        node.set_min_numeric_value(0.0);
        node.set_max_numeric_value(f64::from(1.0 - self.extent));
        node
    }

    /// `scaleDown` を反映した太さ。
    fn thickness(&self) -> f32 {
        let size = if self.options.scale_down {
            self.options.size.smaller()
        } else {
            self.options.size
        };
        THICKNESS[size as usize]
    }

    /// 軸方向の長さ `length` の棒を描く。
    #[must_use]
    pub fn view(&self, length: f32, theme: Theme, scale: Scale) -> View {
        let options = &self.options;
        let axis = options.orientation;
        let thickness = self.thickness();
        let [bar_width, bar_height] = oriented(axis, length, thickness);
        let [thumb_width, thumb_height] = oriented(axis, length * self.extent, thickness);
        let [thumb_x, thumb_y] = oriented(axis, length * self.position, 0.0);

        let track = if options.hide_track {
            view::CLEAR
        } else {
            view::gray(300, theme, scale)
        };
        let thumb_step = if self.active {
            900
        } else if self.hovered {
            800
        } else {
            700
        };
        let mut thumb = View::boxed()
            .size(thumb_width, thumb_height)
            .radius(thickness / 2.0)
            .at(thumb_x, thumb_y)
            .fill(view::gray(thumb_step, theme, scale))
            .target(ScrollZoomBarPart::Thumb as u32);
        if !options.hide_handles {
            let handle = |part: ScrollZoomBarPart, offset: f32| {
                let [x, y] = oriented(axis, offset, 0.0);
                view::disc(thickness, view::gray(900, theme, scale))
                    .at(x, y)
                    .target(part as u32)
            };
            let end_offset = (length * self.extent - thickness).max(0.0);
            thumb = thumb
                .with(handle(ScrollZoomBarPart::StartHandle, 0.0))
                .with(handle(ScrollZoomBarPart::EndHandle, end_offset));
        }

        let mut bar = View::boxed()
            .size(bar_width, bar_height)
            .radius(thickness / 2.0)
            .fill(track)
            .target(ScrollZoomBarPart::Track as u32)
            .with(thumb);
        if self.focused {
            let state = Interaction {
                hovered: self.hovered,
                focused: true,
                active: self.active,
            };
            bar = bar.with(view::focus_ring(
                bar_width,
                bar_height,
                thickness / 2.0,
                state.ring_color(theme, scale),
            ));
        }
        if options.is_detached {
            bar = bar.margin(thickness, thickness, thickness, thickness);
        }
        bar
    }
}

/// 位置・範囲は軌道に対する `0.0..=1.0` の割合。ポインタ操作は、呼び出し側がヒット対象 (`ScrollZoomBarPart`) と
/// 軌道上の割合へ変換して渡す。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ScrollZoomBarAction {
    SetExtent(f32),
    SetPosition(f32),
    /// 開始端のハンドルを軌道上の割合 `edge` へ動かす。
    DragStartHandle(f32),
    /// 終端のハンドルを軌道上の割合 `edge` へ動かす。
    DragEndHandle(f32),
    /// キーの `increment`。
    StepUp,
    /// キーの `decrement`。
    StepDown,
    SetHovered(bool),
    SetFocused(bool),
    SetActive(bool),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct ScrollZoomBar;

contixion_widgets_core::impl_interactive!(ScrollZoomBarState, ScrollZoomBar, ScrollZoomBarAction {
    set_hovered => SetHovered,
    set_active => SetActive,
    set_focused => SetFocused,
});

impl Reducer for ScrollZoomBar {
    type State = ScrollZoomBarState;
    type Action = ScrollZoomBarAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            ScrollZoomBarAction::SetExtent(extent) => state.set_extent(extent),
            ScrollZoomBarAction::SetPosition(position) => state.set_position(position),
            ScrollZoomBarAction::DragStartHandle(edge) => state.set_start(edge),
            ScrollZoomBarAction::DragEndHandle(edge) => state.set_end(edge),
            ScrollZoomBarAction::StepUp => state.set_position(state.position + KEY_STEP),
            ScrollZoomBarAction::StepDown => state.set_position(state.position - KEY_STEP),
            ScrollZoomBarAction::SetHovered(on) => state.hovered = on,
            ScrollZoomBarAction::SetFocused(on) => state.focused = on,
            ScrollZoomBarAction::SetActive(on) => state.active = on,
        }
        Effect::none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Interactive;

    fn close(left: f32, right: f32) -> bool {
        (left - right).abs() < 1e-5
    }

    fn reduced(state: &mut ScrollZoomBarState, action: ScrollZoomBarAction) {
        let _ = ScrollZoomBar.reduce(state, action);
    }

    fn zoomed() -> ScrollZoomBarState {
        let mut state = ScrollZoomBarState::new();
        state.set_extent(0.4);
        state.set_position(0.3);
        state
    }

    #[test]
    fn position_stays_inside_the_track() {
        let mut state = zoomed();
        state.set_position(5.0);
        assert!(close(state.position(), 0.6));
        state.set_extent(0.8);
        assert!(close(state.position(), 0.2));
    }

    #[test]
    fn extent_has_a_lower_bound() {
        let mut state = ScrollZoomBarState::new();
        state.set_extent(0.0);
        assert!(close(state.extent(), MIN_EXTENT));
    }

    #[test]
    fn start_handle_keeps_the_end_fixed() {
        let mut state = zoomed();
        reduced(&mut state, ScrollZoomBarAction::DragStartHandle(0.1));
        assert!(close(state.position(), 0.1));
        assert!(close(state.position() + state.extent(), 0.7));
        reduced(&mut state, ScrollZoomBarAction::DragStartHandle(2.0));
        assert!(close(state.extent(), MIN_EXTENT));
        assert!(close(state.position() + state.extent(), 0.7));
    }

    #[test]
    fn end_handle_keeps_the_start_fixed() {
        let mut state = zoomed();
        reduced(&mut state, ScrollZoomBarAction::DragEndHandle(0.9));
        assert!(close(state.position(), 0.3));
        assert!(close(state.extent(), 0.6));
        reduced(&mut state, ScrollZoomBarAction::DragEndHandle(-1.0));
        assert!(close(state.extent(), MIN_EXTENT));
        reduced(&mut state, ScrollZoomBarAction::DragEndHandle(9.0));
        assert!(close(state.position() + state.extent(), 1.0));
    }

    #[test]
    fn keys_move_the_position_within_bounds() {
        let mut state = zoomed();
        reduced(&mut state, ScrollZoomBarAction::StepUp);
        assert!(close(state.position(), 0.3 + KEY_STEP));
        for _ in 0..10 {
            reduced(&mut state, ScrollZoomBarAction::StepDown);
        }
        assert!(close(state.position(), 0.0));
    }

    #[test]
    fn interaction_states_are_recorded() {
        let mut state = ScrollZoomBarState::new();
        state.set_hovered(true);
        state.set_focused(true);
        assert!(state.is_hovered() && state.is_focused());
        state.set_hovered(false);
        assert!(!state.is_hovered() && state.is_focused());
    }

    #[test]
    fn default_bar_is_a_horizontal_track_with_one_thumb() {
        let bar = ScrollZoomBarState::new().view(200.0, Theme::Light, Scale::Desktop);
        assert_eq!(bar.layout.size, [200.0, THICKNESS[1]]);
        assert_eq!(bar.children.len(), 1);
        assert_eq!(bar.children[0].layout.size, [200.0, THICKNESS[1]]);
    }

    #[test]
    fn vertical_bar_swaps_the_axes() {
        let options = ScrollZoomBarOptions {
            orientation: ScrollAxis::Vertical,
            ..ScrollZoomBarOptions::default()
        };
        let mut state = ScrollZoomBarState::new().with_options(options);
        state.set_extent(0.5);
        state.set_position(0.25);
        let bar = state.view(200.0, Theme::Light, Scale::Desktop);
        assert_eq!(bar.layout.size, [THICKNESS[1], 200.0]);
        let thumb = &bar.children[0].layout;
        assert_eq!(thumb.size, [THICKNESS[1], 100.0]);
        assert_eq!(thumb.margin, [0.0, 50.0, 0.0, 0.0]);
    }

    #[test]
    fn size_and_scale_down_choose_the_thickness() {
        let thickness = |size, scale_down| {
            let options = ScrollZoomBarOptions {
                size,
                scale_down,
                ..ScrollZoomBarOptions::default()
            };
            ScrollZoomBarState::new()
                .with_options(options)
                .view(100.0, Theme::Light, Scale::Desktop)
                .layout
                .size[1]
        };
        assert_eq!(thickness(ScrollZoomBarSize::S, false), THICKNESS[0]);
        assert_eq!(thickness(ScrollZoomBarSize::L, false), THICKNESS[2]);
        assert_eq!(thickness(ScrollZoomBarSize::L, true), THICKNESS[1]);
        assert_eq!(thickness(ScrollZoomBarSize::S, true), THICKNESS[0]);
    }

    #[test]
    fn hide_flags_remove_their_parts() {
        let options = ScrollZoomBarOptions {
            hide_track: true,
            hide_handles: true,
            ..ScrollZoomBarOptions::default()
        };
        let plain = ScrollZoomBarState::new().view(100.0, Theme::Light, Scale::Desktop);
        let bare = ScrollZoomBarState::new().with_options(options).view(
            100.0,
            Theme::Light,
            Scale::Desktop,
        );
        assert_eq!(plain.node_count(), bare.node_count() + 2);
        assert_eq!(bare.paint.fill, view::CLEAR);
    }

    #[test]
    fn keyboard_focus_adds_a_ring() {
        let mut state = ScrollZoomBarState::new();
        let before = state.view(100.0, Theme::Light, Scale::Desktop).node_count();
        state.set_focused(true);
        let after = state.view(100.0, Theme::Light, Scale::Desktop).node_count();
        assert_eq!(after, before + 1);
    }

    #[test]
    fn detached_bar_is_inset() {
        let options = ScrollZoomBarOptions {
            is_detached: true,
            ..ScrollZoomBarOptions::default()
        };
        let bar = ScrollZoomBarState::new().with_options(options).view(
            100.0,
            Theme::Light,
            Scale::Desktop,
        );
        let inset = THICKNESS[1];
        assert_eq!(bar.layout.margin, [inset; 4]);
    }
}
