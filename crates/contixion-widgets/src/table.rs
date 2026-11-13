//! Table ウィジェット。

use crate::common::resolve_color_or;
use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_layout::{AUTO, Axis, LayoutKind, LayoutNode, Paint};
use contixion_tokens::{Scale, Theme, TokenName, TokenValue, resolve};

use crate::Size;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TableDensity {
    Compact,
    #[default]
    Regular,
    Spacious,
}

#[derive(Debug, Clone, PartialEq)]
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
    pub fn new(row_count: usize) -> Self {
        Self {
            row_count,
            ..Self::default()
        }
    }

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

    pub fn divider_width(&self, scale: Scale) -> f32 {
        match resolve(TokenName::TableBorderDividerWidth, Theme::Light, scale) {
            Some(TokenValue::Length(v)) => v,
            _ => 1.0,
        }
    }

    pub fn row_hover_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        resolve_color_or(
            Some(TokenName::TableRowHoverColor),
            theme,
            scale,
            [0.07, 0.07, 0.07, 1.0],
        )
    }

    pub fn role(&self) -> Role {
        Role::Table
    }

    pub fn layout_node(&self) -> LayoutNode {
        LayoutNode {
            kind: LayoutKind::Box as u32,
            axis: Axis::Column as u32,
            size: [AUTO, AUTO],
            ..LayoutNode::default()
        }
    }

    pub fn paint(&self, theme: Theme, scale: Scale) -> Paint {
        Paint::solid(self.row_hover_color(theme, scale))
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
                Effect::none()
            }
            TableAction::DeselectRow(idx) => {
                state.selected_rows.retain(|&r| r != idx);
                Effect::none()
            }
            TableAction::ClearSelection => {
                state.selected_rows.clear();
                Effect::none()
            }
        }
    }
}
