//! Table. Only rows in `virtual_list::visible_range` are built (D5); the header stays outside the
//! `ScrollView`.

use contixion_design_data::components::{TableSize, TableSortDirection};
use std::ops::{Deref, DerefMut};

use crate::tokens::{Scale, Theme, TokenName, TokenValue, resolve};
use accesskit::Role;
use contixion_core::{Effect, Reducer};
pub use contixion_design_data::components::TableDensity;
use contixion_design_data::components::TableOptions;
use contixion_input::Modifiers;

use crate::Size;
use crate::num::usize_f32;
use crate::scroll_view::{ScrollAxes, ScrollPart, ScrollView, ScrollViewAction, ScrollViewState};
use crate::selection::{Selection, SelectionAction, SelectionMode};
use crate::view::{self, View};
use crate::virtual_list::{OVERSCAN, spacer_heights, visible_range};

const COLUMN: f32 = 120.0;
const PAD_X: f32 = 12.0;
const MIN_WIDTH: f32 = 320.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TablePart {
    Row(usize),
    Scroll(ScrollPart),
}

#[derive(Debug, Clone, PartialEq)]
pub struct TableState {
    pub options: TableOptions,
    pub selection: Selection<usize>,
    pub row_count: usize,
    pub scroll: ScrollViewState,
}

impl Default for TableState {
    fn default() -> Self {
        Self {
            options: TableOptions::default(),
            selection: Selection::new(SelectionMode::Multiple),
            row_count: 0,
            scroll: ScrollViewState::new(ScrollAxes::Vertical),
        }
    }
}

impl Deref for TableState {
    type Target = TableOptions;
    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DerefMut for TableState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.options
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
    pub fn with_options(mut self, options: TableOptions) -> Self {
        self.options = options;
        self
    }

    #[must_use]
    pub const fn with_row_count(mut self, row_count: usize) -> Self {
        self.row_count = row_count;
        self
    }

    #[must_use]
    pub fn with_selection(mut self, selection: Selection<usize>) -> Self {
        self.selection = selection;
        self
    }

    #[must_use]
    pub fn with_selection_mode(mut self, mode: SelectionMode) -> Self {
        self.selection.set_mode(mode);
        self
    }

    #[must_use]
    pub const fn with_density(mut self, density: TableDensity) -> Self {
        self.options.density = density;
        self
    }

    #[must_use]
    pub const fn with_hidden_header(mut self, hidden: bool) -> Self {
        self.options.hide_header = hidden;
        self
    }

    #[must_use]
    pub const fn with_quiet(mut self, quiet: bool) -> Self {
        self.options.is_quiet = quiet;
        self
    }

    #[must_use]
    pub const fn with_sortable(mut self, sortable: bool) -> Self {
        self.options.is_sortable = sortable;
        self
    }

    #[must_use]
    pub const fn with_sort_direction(mut self, direction: TableSortDirection) -> Self {
        self.options.sort_direction = direction;
        self
    }

    #[must_use]
    pub fn with_size(mut self, size: impl Into<TableSize>) -> Self {
        self.options.size = size.into();
        self
    }

    #[must_use]
    pub fn row_height(&self, scale: Scale) -> f32 {
        let tok = match Size::from(self.options.size) {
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
    pub fn row_pitch(&self, scale: Scale) -> f32 {
        self.row_height(scale) + self.divider_width(scale)
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Table
    }

    fn apply(&mut self, action: SelectionAction<usize>) {
        self.selection.apply_contiguous(action, self.row_count);
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum TableAction {
    SelectRow(usize),
    DeselectRow(usize),
    Click { row: usize, modifiers: Modifiers },
    SelectAll,
    ClearSelection,
    Scroll(ScrollViewAction),
}

pub struct Table;

impl Reducer for Table {
    type State = TableState;
    type Action = TableAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            TableAction::SelectRow(row) => {
                if !state.selection.contains(&row) {
                    state.apply(SelectionAction::Toggle(row));
                }
            }
            TableAction::DeselectRow(row) => {
                if state.selection.contains(&row) {
                    state.apply(SelectionAction::Toggle(row));
                }
            }
            TableAction::Click { row, modifiers } => {
                state.apply(SelectionAction::Click {
                    key: row,
                    modifiers,
                });
            }
            TableAction::SelectAll => state.apply(SelectionAction::SelectAll),
            TableAction::ClearSelection => state.apply(SelectionAction::Clear),
            TableAction::Scroll(action) => {
                let _ = ScrollView.reduce(&mut state.scroll, action);
            }
        }
        Effect::none()
    }
}

impl TableState {
    #[must_use]
    pub fn view_with(
        &self,
        theme: Theme,
        scale: Scale,
        height: f32,
        header: &[String],
        cells: &[Vec<String>],
        tag: impl Fn(TablePart) -> u32,
    ) -> View {
        let fs = view::font(Size::from(self.options.size), scale);
        let fg = view::content_color(theme, scale, false);
        let line = view::gray(200, theme, scale);
        let selected = view::gray(100, theme, scale);
        let row_height = self.row_height(scale);
        let divider = self.divider_width(scale);
        let pitch = row_height + divider;
        let columns = header.len().max(cells.first().map_or(0, Vec::len));
        let width = COLUMN
            .mul_add(usize_f32(columns), 2.0 * PAD_X)
            .max(MIN_WIDTH);
        let line_row = |texts: &[String], weight: f32| {
            View::row()
                .size(width, row_height)
                .pad_x(PAD_X)
                .align_center()
                .with_all(texts.iter().map(|text| {
                    View::row()
                        .width(COLUMN)
                        .with(View::text(text.clone(), fs, weight, fg))
                }))
        };
        let divider_line = || View::boxed().size(width, divider).fill(line);

        let has_header = !header.is_empty() && !self.options.hide_header;
        let header_height = if has_header { pitch } else { 0.0 };
        let table = View::column().width(width);
        let table = if has_header {
            table.with(line_row(header, 700.0)).with(divider_line())
        } else {
            table
        };
        let window = (height - header_height).max(0.0);
        let range = visible_range(
            self.scroll.offset[1],
            window,
            pitch,
            self.row_count,
            OVERSCAN,
        );
        let (top, bottom) = spacer_heights(&range, pitch, self.row_count);
        let rows = range.map(|row| {
            let texts = cells.get(row).map_or(&[][..], Vec::as_slice);
            let fill = if self.selection.contains(&row) {
                selected
            } else {
                view::CLEAR
            };
            View::column()
                .target(tag(TablePart::Row(row)))
                .with(line_row(texts, 400.0).fill(fill))
                .with(divider_line())
        });
        let content = View::column()
            .with(View::boxed().size(width, top))
            .with_all(rows)
            .with(View::boxed().size(width, bottom));
        table.with(
            self.scroll
                .view_with(theme, scale, [width, window], content, |part| {
                    tag(TablePart::Scroll(part))
                }),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(actions: &[TableAction]) -> Vec<usize> {
        let mut state = TableState::new(10);
        for action in actions {
            let _ = Table.reduce(&mut state, action.clone());
        }
        state.selection.selected().iter().copied().collect()
    }

    fn click(row: usize, shift: bool) -> TableAction {
        TableAction::Click {
            row,
            modifiers: Modifiers {
                shift,
                ..Modifiers::default()
            },
        }
    }

    type Case = (&'static str, Vec<TableAction>, Vec<usize>);

    #[test]
    fn selection_table() {
        use TableAction::{ClearSelection, DeselectRow, SelectAll, SelectRow};
        let cases: [Case; 8] = [
            (
                "selection is ascending",
                vec![SelectRow(2), SelectRow(0)],
                vec![0, 2],
            ),
            (
                "duplicate selection is ignored",
                vec![SelectRow(2), SelectRow(2)],
                vec![2],
            ),
            (
                "deselect",
                vec![SelectRow(2), SelectRow(0), DeselectRow(2)],
                vec![0],
            ),
            (
                "deselecting an unselected row is ignored",
                vec![DeselectRow(3)],
                vec![],
            ),
            (
                "out-of-range selection is ignored",
                vec![SelectRow(10)],
                vec![],
            ),
            ("clear all", vec![SelectRow(1), ClearSelection], vec![]),
            (
                "Shift selects a range",
                vec![click(2, false), click(5, true)],
                vec![2, 3, 4, 5],
            ),
            ("select all", vec![SelectAll], (0..10).collect()),
        ];
        for (name, actions, expected) in cases {
            assert_eq!(run(&actions), expected, "{name}");
        }
    }

    #[test]
    fn row_pitch_is_row_height_plus_divider() {
        let state = TableState::new(1);
        assert!((state.row_pitch(Scale::Desktop) - 41.0).abs() < 1e-4);
    }
}
