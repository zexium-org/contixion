//! `Dropzone` ウィジェット (SDD 準拠)。ドロップを受ける領域を、破線の枠とタイトルで示す。
//!
//! 不変条件: `drag_over` は、受理する種類の中身が上にある間だけ真。無効のとき `drag_over` と
//! `focused` は偽。
//! 中身の処理はホストが行う。ホストは `can_accept` で受理を確かめ、`DragEnter`, `DragLeave`,
//! `Drop` を送る。種類 `FILES` は OS のファイル。内部ドラッグの種類はホストが決める。
//! 高さと破線の太さは tokens にない (D7)。値は定数で持ち、`tests/m8.rs` の節点数で固定する。

use std::ops::{Deref, DerefMut};

use crate::tokens::{Scale, Theme, token_by_name};
use accesskit::{Node, Role};
use contixion_core::{Effect, Reducer};
use contixion_design_data::components::{
    DropZoneOptions, DropZonePart, DropZoneState as SddDropZoneState,
};

use crate::common::resolve_length_or;
use crate::view::{self, View};

/// OS のファイルの種類。
pub const FILES: u32 = 0;

/// 高さ (論理 px)。
const HEIGHT: f32 = 160.0;
/// 破線の太さ (論理 px)。
const DASH_THICKNESS: f32 = 2.0;
/// タイトルと本文の間隔 (論理 px)。
const TEXT_GAP: f32 = 4.0;

fn length(name: &str, scale: Scale, fallback: f32) -> f32 {
    resolve_length_or(token_by_name(name), Theme::Light, scale, fallback)
}

/// 長さ `length` の辺を、長さ `dash` の線と幅 `gap` の隙間で埋めた `(始点, 線の長さ)`。
/// 末尾の線は辺に収める。
fn dashes(length: f32, dash: f32, gap: f32) -> impl Iterator<Item = (f32, f32)> {
    let pitch = (dash + gap).max(1.0);
    std::iter::successors(Some(0.0_f32), move |start| Some(start + pitch))
        .take_while(move |start| *start < length)
        .map(move |start| (start, dash.min(length - start)))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DropzoneState {
    pub options: DropZoneOptions,
    pub title: String,
    pub body: Option<String>,
    /// 受理する中身の種類。
    pub accepts: Vec<u32>,
    pub focused: bool,
    disabled: bool,
    drag_over: bool,
}

impl Deref for DropzoneState {
    type Target = DropZoneOptions;
    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DerefMut for DropzoneState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.options
    }
}

impl Default for DropzoneState {
    fn default() -> Self {
        Self {
            options: DropZoneOptions::default(),
            title: String::new(),
            body: None,
            accepts: vec![FILES],
            focused: false,
            disabled: false,
            drag_over: false,
        }
    }
}

impl DropzoneState {
    /// `FILES` を受理するゾーン。
    #[must_use]
    pub fn new(title: impl Into<String>) -> Self {
        let t = title.into();
        Self {
            options: DropZoneOptions::default(),
            title: t,
            body: None,
            accepts: vec![FILES],
            focused: false,
            disabled: false,
            drag_over: false,
        }
    }

    #[must_use]
    pub fn active_states(&self) -> Vec<SddDropZoneState> {
        let mut states = Vec::new();
        if self.drag_over {
            states.push(SddDropZoneState::DragAndDrop);
        }
        states
    }

    #[must_use]
    pub fn with_body(mut self, body: impl Into<String>) -> Self {
        self.body = Some(body.into());
        self
    }

    #[must_use]
    pub fn with_accepts(mut self, kinds: impl IntoIterator<Item = u32>) -> Self {
        self.accepts = kinds.into_iter().collect();
        self
    }

    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.set_disabled(disabled);
        self
    }

    const fn set_disabled(&mut self, disabled: bool) {
        self.disabled = disabled;
        if disabled {
            self.drag_over = false;
            self.focused = false;
        }
    }

    #[must_use]
    pub const fn drag_over(&self) -> bool {
        self.drag_over
    }

    #[must_use]
    pub const fn is_disabled(&self) -> bool {
        self.disabled
    }

    /// 無効でなく、種類 `kind` を受理するなら真。
    #[must_use]
    pub fn can_accept(&self, kind: u32) -> bool {
        !self.disabled && self.accepts.contains(&kind)
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Group
    }

    #[must_use]
    pub const fn accesskit_role(&self) -> Role {
        Role::Group
    }

    #[must_use]
    pub fn node(&self) -> Node {
        let mut node = Node::new(Role::Group);
        node.set_label(self.title.as_str());
        if self.disabled {
            node.set_disabled();
        }
        node
    }

    /// 枠の色。無効、ドラッグ中、フォーカス、通常の順に決まる。
    fn edge_color(&self, accent: [f32; 4], theme: Theme, scale: Scale) -> [f32; 4] {
        if self.disabled {
            view::gray(300, theme, scale)
        } else if self.drag_over {
            accent
        } else if self.focused {
            view::token_color("focus-indicator-color", theme, scale)
        } else {
            view::gray(400, theme, scale)
        }
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let width = length("drop-zone-width", scale, 428.0);
        let dash = length("drop-zone-border-dash-length", scale, 8.0);
        let gap = length("drop-zone-border-dash-gap", scale, 6.0);
        let accent = view::token_color("drop-zone-background-color", theme, scale);
        let edge = self.edge_color(accent, theme, scale);
        let fill = if self.drag_over {
            let alpha = length("drop-zone-background-color-opacity", scale, 0.1);
            [accent[0], accent[1], accent[2], alpha]
        } else {
            view::CLEAR
        };
        let text_color = view::content_color(theme, scale, self.disabled);
        let title = View::text(
            self.title.as_str(),
            length("drop-zone-title-font-size", scale, 20.0),
            700.0,
            text_color,
        )
        .target(DropZonePart::Title as u32);
        let body_size = length("drop-zone-body-font-size", scale, 14.0);
        let body = self.body.as_deref().map(|text| {
            View::text(text, body_size, 400.0, text_color).target(DropZonePart::Description as u32)
        });
        let content = View::column()
            .size(width, HEIGHT)
            .at(0.0, 0.0)
            .gap(TEXT_GAP)
            .align_center()
            .justify_center()
            .with(title)
            .with_all(body);
        let horizontal = |y: f32| {
            dashes(width, dash, gap)
                .map(move |(x, run)| View::boxed().size(run, DASH_THICKNESS).at(x, y).fill(edge))
        };
        let vertical = |x: f32| {
            dashes(HEIGHT, dash, gap)
                .map(move |(y, run)| View::boxed().size(DASH_THICKNESS, run).at(x, y).fill(edge))
        };
        View::boxed()
            .target(DropZonePart::Container as u32)
            .size(width, HEIGHT)
            .fill(fill)
            .with(content)
            .with_all(horizontal(0.0))
            .with_all(horizontal(HEIGHT - DASH_THICKNESS))
            .with_all(vertical(0.0))
            .with_all(vertical(width - DASH_THICKNESS))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DropzoneAction {
    /// 種類 `kind` の中身がゾーンの上へ入った。受理しない種類なら `drag_over` は偽になる。
    DragEnter(u32),
    DragLeave,
    /// 種類 `kind` の中身が落とされた。中身の処理はホストが行う。
    Drop(u32),
    SetFocused(bool),
    SetDisabled(bool),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Dropzone;

contixion_widgets_core::impl_interactive!(DropzoneState, Dropzone, DropzoneAction {
    set_focused => SetFocused,
});

impl Reducer for Dropzone {
    type State = DropzoneState;
    type Action = DropzoneAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            DropzoneAction::DragEnter(kind) => state.drag_over = state.can_accept(kind),
            DropzoneAction::DragLeave | DropzoneAction::Drop(_) => state.drag_over = false,
            DropzoneAction::SetFocused(focused) => state.focused = focused && !state.disabled,
            DropzoneAction::SetDisabled(disabled) => state.set_disabled(disabled),
        }
        Effect::none()
    }
}
