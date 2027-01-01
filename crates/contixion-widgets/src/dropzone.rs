//! `Dropzone` (SDD). `drag_over` is true only while accepted content is over it.
//!
//! The host checks `can_accept` and sends `DragEnter` / `DragLeave` / `Drop`; kind `FILES` is OS
//! files.
//! Height and dash thickness are not in the tokens (D7).

use std::ops::{Deref, DerefMut};

use crate::tokens::{Scale, Theme, token_by_name};
use accesskit::{Node, Role};
use contixion_core::{Effect, Reducer};
use contixion_design_data::components::{
    DropZoneOptions, DropZonePart, DropZoneState as SddDropZoneState,
};

use crate::common::resolve_length_or;
use crate::view::{self, View};

pub const FILES: u32 = 0;

const HEIGHT: f32 = 160.0;
const DASH_THICKNESS: f32 = 2.0;
const TEXT_GAP: f32 = 4.0;

fn length(name: &str, scale: Scale, fallback: f32) -> f32 {
    resolve_length_or(token_by_name(name), Theme::Light, scale, fallback)
}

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
    DragEnter(u32),
    DragLeave,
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
