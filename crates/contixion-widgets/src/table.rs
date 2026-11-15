//! Table ウィジェット。

use crate::common::resolve_color_or;
use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_tokens::{Scale, Theme, TokenName, TokenValue, resolve};

use crate::Size;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TableDensity {
    Compact,
    #[default]
    Regular,
    Spacious,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableState {
    pub size: Size,
    pub density: TableDensity,
    pub selected_rows: Vec<usize>,
    pub row_count: usize,
}

impl Default for TableState {
    fn default() -> Self {
        Self {
            size: Size::M,
            density: TableDensity::Regular,
            selected_rows: Vec::new(),
            row_count: 0,
        }
    }
}

impl TableState {
    #[must_use]
    pub fn new(row_count: usize) -> Self {
        Self {
            row_count,
            ..Self::default()
        }
    }

    #[must_use]
    pub fn row_height(&self, scale: Scale) -> f32 {
        let tok = match self.size {
            Size::S => TokenName::TableRowHeightSmall,
            Size::M => TokenName::TableRowHeightMedium,
            Size::L => TokenName::TableRowHeightLarge,
            Size::XL => TokenName::TableRowHeightExtraLarge,
        };
        match resolve(tok, Theme::Light, scale) {
            Some(TokenValue::Length(v)) => v,
            _ => 40.0,
        }
    }

    #[must_use]
    pub fn divider_width(&self, scale: Scale) -> f32 {
        match resolve(TokenName::TableBorderDividerWidth, Theme::Light, scale) {
            Some(TokenValue::Length(v)) => v,
            _ => 1.0,
        }
    }

    #[must_use]
    pub fn row_hover_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        resolve_color_or(
            Some(TokenName::TableRowHoverColor),
            theme,
            scale,
            [0.07, 0.07, 0.07, 1.0],
        )
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Table
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TableAction {
    SelectRow(usize),
    DeselectRow(usize),
    ClearSelection,
}

pub struct Table;

impl Reducer for Table {
    type State = TableState;
    type Action = TableAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            TableAction::SelectRow(idx) => {
                if !state.selected_rows.contains(&idx) {
                    state.selected_rows.push(idx);
                    state.selected_rows.sort_unstable();
                }
            }
            TableAction::DeselectRow(idx) => {
                state.selected_rows.retain(|&r| r != idx);
            }
            TableAction::ClearSelection => {
                state.selected_rows.clear();
            }
        }
        Effect::none()
    }
}

use crate::view::{self, View};

impl TableState {
    /// `header` と `cells` (行 × 列) の文字を描く。`cells` が `row_count` に満たない行は空にする。
    #[must_use]
    pub fn view_with(
        &self,
        theme: Theme,
        scale: Scale,
        header: &[String],
        cells: &[Vec<String>],
    ) -> View {
        const COLUMN: f32 = 120.0;
        let fs = view::font(self.size, scale);
        let fg = view::content_color(theme, scale, false);
        let line = view::gray(200, theme, scale);
        let row_height = self.row_height(scale);
        let divider = self.divider_width(scale);
        let selected = view::gray(100, theme, scale);
        let line_row = |texts: &[String], weight: f32| {
            View::row()
                .min_height(row_height)
                .pad_x(12.0)
                .align_center()
                .with_all(texts.iter().map(|t| {
                    View::row()
                        .width(COLUMN)
                        .with(View::text(t.clone(), fs, weight, fg))
                }))
        };
        let mut v = View::column().min_width(320.0).stretch();
        if !header.is_empty() {
            v = v
                .with(line_row(header, 700.0))
                .with(View::boxed().height(divider).fill(line));
        }
        for r in 0..self.row_count {
            let texts = cells.get(r).map_or(&[][..], Vec::as_slice);
            let fill = if self.selected_rows.contains(&r) {
                selected
            } else {
                view::CLEAR
            };
            v = v
                .with(line_row(texts, 400.0).fill(fill))
                .with(View::boxed().height(divider).fill(line));
        }
        v
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        self.view_with(theme, scale, &[], &[])
    }
}
