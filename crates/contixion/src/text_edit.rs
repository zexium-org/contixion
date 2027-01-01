//! Text field editing host: generic operations, caret scrolling, multiline wrapping and movement.

use std::ops::Range;

use contixion_core::Reducer;
use contixion_input::{Input, Key, TextInputAction, TextInputState, goal_from_px, px_from_goal};
use contixion_layout::{Layout, LayoutRect};
use contixion_text::{FontSystem, LineMap, Shaper, TextStyle, Vertical};
use contixion_widgets::{
    Combobox, ComboboxAction, ComboboxState, NumberField, NumberFieldAction, NumberFieldState,
    ScrollAxes, ScrollAxis, ScrollView, ScrollViewAction, ScrollViewState, Search, SearchAction,
    SearchState, Size, TagField, TagFieldAction, TagFieldState, TextArea, TextAreaAction,
    TextAreaState, TextField, TextFieldAction, TextFieldState,
};
use contixion_widgets_extras::{ColorField, ColorFieldAction, ColorFieldState};
use unicode_segmentation::UnicodeSegmentation;

pub trait TextEdit {
    fn input(&self) -> &TextInputState;
    fn dispatch(&mut self, action: TextInputAction);
    fn size(&self) -> Size;
    fn nodes(&self) -> (usize, Option<usize>);
    fn nodes_in(&self, _lines: &[Range<usize>]) -> (usize, Option<usize>) {
        self.nodes()
    }
    fn line_node(&self, _lines: &[Range<usize>], _line: usize) -> Option<usize> {
        None
    }
    fn multiline(&self) -> bool {
        false
    }
}

macro_rules! impl_text_edit {
    ($state:ty, $reducer:ident, $action:ident) => {
        impl TextEdit for $state {
            fn input(&self) -> &TextInputState {
                &self.input
            }

            fn dispatch(&mut self, action: TextInputAction) {
                let _ = $reducer.reduce(self, $action::Input(action));
            }

            fn size(&self) -> Size {
                Size::from(self.size)
            }

            fn nodes(&self) -> (usize, Option<usize>) {
                (Self::text_node(), self.caret_node())
            }
        }
    };
}

impl TextEdit for TextFieldState {
    fn input(&self) -> &TextInputState {
        &self.input
    }

    fn dispatch(&mut self, action: TextInputAction) {
        let _ = TextField.reduce(self, TextFieldAction::Input(action));
    }

    fn size(&self) -> Size {
        Size::from(self.size)
    }

    fn nodes(&self) -> (usize, Option<usize>) {
        (Self::text_node(), self.caret_node())
    }

    fn nodes_in(&self, lines: &[Range<usize>]) -> (usize, Option<usize>) {
        (Self::text_node(), self.caret_node_in(lines))
    }

    fn line_node(&self, lines: &[Range<usize>], line: usize) -> Option<usize> {
        Self::line_node(self, lines, line)
    }

    fn multiline(&self) -> bool {
        self.multiline
    }
}
impl TextEdit for TextAreaState {
    fn input(&self) -> &TextInputState {
        &self.input
    }

    fn dispatch(&mut self, action: TextInputAction) {
        let _ = TextArea.reduce(self, TextAreaAction::Input(action));
    }

    fn size(&self) -> Size {
        Size::from(self.size)
    }

    fn nodes(&self) -> (usize, Option<usize>) {
        (Self::text_node(), self.caret_node_in(&[]))
    }

    fn nodes_in(&self, lines: &[Range<usize>]) -> (usize, Option<usize>) {
        (Self::text_node(), self.caret_node_in(lines))
    }

    fn line_node(&self, lines: &[Range<usize>], line: usize) -> Option<usize> {
        Self::line_node(self, lines, line)
    }

    fn multiline(&self) -> bool {
        true
    }
}

impl TextEdit for TagFieldState {
    fn input(&self) -> &TextInputState {
        &self.input
    }

    fn dispatch(&mut self, action: TextInputAction) {
        let _ = TagField.reduce(self, TagFieldAction::Input(action));
    }

    fn size(&self) -> Size {
        Size::from(self.size)
    }

    fn nodes(&self) -> (usize, Option<usize>) {
        // Order: root, outer column when a dropdown exists, label, stack, body, tags.
        let outer = usize::from(self.open && !self.matches().is_empty());
        let label = if self.label.is_some() && !self.hide_label {
            2
        } else {
            0
        };
        let tags = 1 + self
            .tags
            .items
            .iter()
            .map(|item| 2 + usize::from(item.icon.is_some()) + usize::from(item.deletable))
            .sum::<usize>();
        let text = outer + 1 + label + 1 + 1 + tags;
        let caret = self
            .focused
            .then(|| crate::widgets::view::caret_offset(&self.input))
            .flatten()
            .map(|offset| text + offset);
        (text, caret)
    }
}

impl_text_edit!(SearchState, Search, SearchAction);
impl_text_edit!(ComboboxState, Combobox, ComboboxAction);
impl_text_edit!(NumberFieldState, NumberField, NumberFieldAction);

impl TextEdit for ColorFieldState {
    fn input(&self) -> &TextInputState {
        &self.input
    }

    fn dispatch(&mut self, action: TextInputAction) {
        let _ = ColorField.reduce(self, ColorFieldAction::Input(action));
    }

    fn size(&self) -> Size {
        Size::M
    }

    fn nodes(&self) -> (usize, Option<usize>) {
        (self.text_node(), self.caret_node())
    }
}

#[must_use]
pub fn caret_boundary(
    text: &str,
    origin: f32,
    x: f32,
    mut width: impl FnMut(&str) -> f32,
) -> usize {
    text.grapheme_indices(true)
        .map(|(index, _)| index)
        .chain([text.len()])
        .filter_map(|index| {
            let prefix = text.get(..index)?;
            Some((index, (origin + width(prefix) - x).abs()))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map_or(0, |(index, _)| index)
}

#[derive(Debug, Default)]
pub struct EditScroll {
    pub scroll: ScrollViewState,
    caret: Option<[f32; 4]>,
}

impl EditScroll {
    pub fn reset(&mut self, axes: ScrollAxes) {
        self.scroll = ScrollViewState::new(axes);
        self.caret = None;
    }

    pub fn fit(
        &mut self,
        layout: &Layout,
        widget: usize,
        (text_node, caret_node): (usize, Option<usize>),
        dpi: f32,
    ) -> bool {
        let rect = |node: usize| layout.rects.get(widget + node).copied();
        let (Some(view), Some(content)) = (rect(text_node), rect(text_node + 1)) else {
            return false;
        };
        let before = self.scroll.clone();
        let reveal = caret_node.and_then(rect).map(|c| {
            let (x, y) = ((c.x - content.x) / dpi, (c.y - content.y) / dpi);
            [x, y, x + c.width / dpi, y + c.height / dpi]
        });
        let content_size = [
            reveal.map_or(0.0, |r| r[2]).max(content.width / dpi),
            content.height / dpi,
        ];
        let _ = ScrollView.reduce(
            &mut self.scroll,
            ScrollViewAction::Measured {
                viewport: [view.width / dpi, view.height / dpi],
                content: content_size,
            },
        );
        if let Some(rect) = reveal.filter(|r| self.caret != Some(*r)) {
            self.caret = Some(rect);
            let _ = ScrollView.reduce(&mut self.scroll, ScrollViewAction::ScrollIntoView { rect });
        }
        self.scroll != before
    }

    pub fn tick(
        &mut self,
        dt: std::time::Duration,
        preference: contixion_widgets_core::MotionPreference,
    ) -> bool {
        self.scroll.set_motion_preference(preference);
        self.scroll.tick(dt)
    }

    #[must_use]
    pub fn animating(&self) -> bool {
        self.scroll.animating()
    }

    #[must_use]
    pub fn scrolls_vertically(&self) -> bool {
        self.scroll.max_offset(ScrollAxis::Vertical) > 0.0
    }
}

#[must_use]
pub fn ime_area(
    layout: &Layout,
    widget: usize,
    (text_node, caret_node): (usize, Option<usize>),
) -> Option<[f32; 4]> {
    let r = layout.rects.get(widget + caret_node.unwrap_or(text_node))?;
    Some([r.x, r.y, r.x + 1.0, r.y + r.height])
}

#[derive(Default)]
pub struct AreaLines {
    map: Option<LineMap>,
    lines: Vec<Range<usize>>,
}

impl AreaLines {
    pub fn wrap(
        &mut self,
        shaper: &mut Shaper,
        fonts: &mut FontSystem,
        text: &str,
        style: &TextStyle,
        width: f32,
    ) {
        self.map = LineMap::wrap(shaper, fonts, text, style, width).ok();
        self.lines = self.map.as_ref().map_or_else(Vec::new, |map| {
            (0..map.count())
                .map(|line| map.line_start(line)..map.line_end(line))
                .collect()
        });
    }

    #[must_use]
    pub fn lines(&self) -> &[Range<usize>] {
        &self.lines
    }

    #[must_use]
    pub fn key(&self, state: &TextInputState, input: &Input, dpi: f32) -> Option<TextInputAction> {
        let Input::Key { key, modifiers } = input else {
            return None;
        };
        let (Some(map), None) = (&self.map, &state.preedit) else {
            return None;
        };
        let extend = modifiers.shift;
        let line = map.line_of(state.cursor);
        Some(match key {
            Key::ArrowUp | Key::ArrowDown => {
                let direction = if *key == Key::ArrowUp {
                    Vertical::Up
                } else {
                    Vertical::Down
                };
                let goal = state.goal_x.map(|g| px_from_goal(g) * dpi);
                let (index, x) = map.vertical(state.cursor, goal, direction);
                TextInputAction::MoveVertical {
                    index,
                    extend,
                    goal_x: goal_from_px(x / dpi),
                }
            }
            Key::Home if !modifiers.command() => TextInputAction::SetCursor {
                index: map.line_start(line),
                extend,
            },
            Key::End if !modifiers.command() => TextInputAction::SetCursor {
                index: map.line_end(line),
                extend,
            },
            _ => return None,
        })
    }

    #[must_use]
    pub fn caret_at(
        &self,
        state: &TextInputState,
        row: impl Fn(usize) -> Option<LayoutRect>,
        [x, y]: [f32; 2],
        extend: bool,
    ) -> Option<TextInputAction> {
        if state.preedit.is_some() {
            return None;
        }
        let map = self.map.as_ref()?;
        let rows: Vec<LayoutRect> = (0..map.count()).filter_map(row).collect();
        let line = rows
            .iter()
            .position(|r| y < r.y + r.height)
            .or_else(|| rows.len().checked_sub(1))?;
        let index = map.index_at(line, x - rows.get(line)?.x);
        Some(TextInputAction::SetCursor { index, extend })
    }
}
