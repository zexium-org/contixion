//! Combobox ウィジェット (SDD `combo-box` 準拠)。
//!
//! 値は `input` が保持する。`options.value` は使わない。`options.is_populated` は入力の空・非空と
//! 常に同期し、空のときは `placeholder` を薄い色で描く (SDD に `placeholder` option はないため状態が持つ)。
//!
//! 開閉は SDD の behavior に従う。入力 (`menu_trigger` が `manual` でないとき) と焦点
//! (`menu_trigger` が `focus` のとき) と上下移動で開き、`Dismiss` と選択で閉じる。
//! 候補 (`items`) は入力を含むものだけが上下移動の対象で、端では折り返さない。
//! メニュー自体の描画はホストが担い、ここは開閉と候補の強調 (`highlighted`) だけを持つ。

use std::ops::{Deref, DerefMut};

use crate::tokens::{Scale, Theme, TokenName};
use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_design_data::components::{ComboBoxMenuTrigger, ComboBoxOptions};
use contixion_input::{TextInput, TextInputAction, TextInputState};

use crate::common::{Size, resolve_length_or};

#[derive(Debug, Clone, PartialEq)]
pub struct ComboboxState {
    pub options: ComboBoxOptions,
    pub input: TextInputState,
    /// 候補。入力を含むものが上下移動と選択の対象になる。
    pub items: Vec<String>,
    /// 強調中の候補の添字 (`items` の添字)。仮想焦点 (SDD の `virtualFocus`) に対応する。
    pub highlighted: Option<usize>,
    /// 入力が空のときに薄い色で描く文。
    pub placeholder: String,
    pub open: bool,
    pub quiet: bool,
    pub hovered: bool,
    pub focused: bool,
}

impl Default for ComboboxState {
    fn default() -> Self {
        // SDD の既定は `true` だが、空の入力とは食い違うため空に合わせて落とす。
        let options = ComboBoxOptions {
            is_populated: false,
            ..ComboBoxOptions::default()
        };
        Self {
            options,
            input: TextInputState::default(),
            items: Vec::new(),
            highlighted: None,
            placeholder: String::new(),
            open: false,
            quiet: false,
            hovered: false,
            focused: false,
        }
    }
}

impl Deref for ComboboxState {
    type Target = ComboBoxOptions;
    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DerefMut for ComboboxState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.options
    }
}

impl ComboboxState {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn height(&self, scale: Scale) -> f32 {
        let size = Size::from(self.options.size);
        let tok = match size {
            Size::S => TokenName::ComponentHeight75,
            Size::M => TokenName::ComponentHeight100,
            Size::L => TokenName::ComponentHeight200,
            Size::XL => TokenName::ComponentHeight300,
        };
        resolve_length_or(
            Some(tok),
            Theme::Light,
            scale,
            match size {
                Size::S => 24.0,
                Size::M => 32.0,
                Size::L => 40.0,
                Size::XL => 48.0,
            },
        )
    }

    #[must_use]
    pub fn with_value(value: impl Into<String>) -> Self {
        let mut state = Self {
            input: TextInputState::with_text(value),
            ..Self::default()
        };
        state.sync_populated();
        state
    }

    #[must_use]
    pub fn with_placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    #[must_use]
    pub fn with_items<I, S>(mut self, items: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.items = items.into_iter().map(Into::into).collect();
        self
    }

    #[must_use]
    pub const fn with_menu_trigger(mut self, trigger: ComboBoxMenuTrigger) -> Self {
        self.options.menu_trigger = trigger;
        self
    }

    #[must_use]
    pub fn value(&self) -> &str {
        &self.input.text
    }

    /// 入力が空でないか。`options.is_populated` と常に一致する。
    #[must_use]
    pub const fn is_populated(&self) -> bool {
        self.options.is_populated
    }

    /// `is_populated` を入力の空・非空へ合わせる。
    fn sync_populated(&mut self) {
        self.options.is_populated = !self.input.text.is_empty();
    }

    /// 入力を含む候補の添字 (大文字・小文字は区別しない)。入力が空なら全部。
    #[must_use]
    pub fn matches(&self) -> Vec<usize> {
        let query = self.input.text.to_lowercase();
        self.items
            .iter()
            .enumerate()
            .filter(|(_, item)| query.is_empty() || item.to_lowercase().contains(&query))
            .map(|(index, _)| index)
            .collect()
    }

    fn close(&mut self) {
        self.open = false;
        self.highlighted = None;
    }

    /// 候補を選んで閉じる (SDD の `selectAndClose`)。範囲外は何もしない。
    fn select(&mut self, index: usize) {
        if let Some(item) = self.items.get(index).cloned() {
            self.input = TextInputState::with_text(item);
            self.sync_populated();
            self.open = false;
            self.highlighted = Some(index);
        }
    }

    /// 上下移動。閉じていれば開いて端の候補を強調し、開いていれば 1 つ動かす (折り返さない)。
    fn navigate(&mut self, forward: bool) {
        let matches = self.matches();
        if matches.is_empty() {
            self.open = true;
            self.highlighted = None;
            return;
        }
        if !self.open {
            self.open = true;
            self.highlighted = if forward {
                matches.first().copied()
            } else {
                matches.last().copied()
            };
            return;
        }
        let position = self
            .highlighted
            .and_then(|index| matches.iter().position(|&m| m == index));
        let next = match (position, forward) {
            (None, true) => matches.first().copied(),
            (None, false) => matches.last().copied(),
            (Some(at), true) => matches.get(at + 1).copied().or(self.highlighted),
            (Some(at), false) => at
                .checked_sub(1)
                .and_then(|at| matches.get(at).copied())
                .or(self.highlighted),
        };
        self.highlighted = next;
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::ComboBox
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ComboboxAction {
    Input(TextInputAction),
    SetValue(String),
    ToggleOpen,
    /// Escape など。開いていれば閉じる。
    Dismiss,
    /// 下キー。閉じていれば開く。
    NavigateNext,
    /// 上キー。閉じていれば開く。
    NavigatePrevious,
    /// Enter など。強調中の候補があれば選んで閉じ、なければ閉じるだけ。
    Activate,
    /// 候補を直接選んで閉じる。範囲外は無視する。
    Select(usize),
    SetHovered(bool),
    SetFocused(bool),
    SetDisabled(bool),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Combobox;

contixion_widgets_core::impl_interactive!(ComboboxState, Combobox, ComboboxAction {
    set_hovered => SetHovered,
    set_focused => SetFocused,
});

impl Reducer for Combobox {
    type State = ComboboxState;
    type Action = ComboboxAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        if state.is_disabled && !matches!(action, ComboboxAction::SetDisabled(_)) {
            return Effect::none();
        }
        match action {
            ComboboxAction::Input(input_act) => {
                let edits = matches!(
                    input_act,
                    TextInputAction::Insert(_)
                        | TextInputAction::DeleteBackward
                        | TextInputAction::DeleteForward
                        | TextInputAction::Ime(_)
                );
                let effect = TextInput
                    .reduce(&mut state.input, input_act)
                    .map(ComboboxAction::Input);
                state.sync_populated();
                if edits {
                    // 入力が変わったら強調は外し、`manual` でなければ開く (SDD の `input` 遷移)。
                    state.highlighted = None;
                    if state.options.menu_trigger != ComboBoxMenuTrigger::Manual {
                        state.open = true;
                    }
                }
                return effect;
            }
            ComboboxAction::SetValue(val) => {
                state.highlighted = state.items.iter().position(|item| item == &val);
                state.input = TextInputState::with_text(val);
                state.sync_populated();
            }
            ComboboxAction::ToggleOpen => {
                if state.open {
                    state.close();
                } else {
                    state.open = true;
                    state.highlighted = state.items.iter().position(|item| item == state.value());
                }
            }
            ComboboxAction::Dismiss => state.close(),
            ComboboxAction::NavigateNext => state.navigate(true),
            ComboboxAction::NavigatePrevious => state.navigate(false),
            ComboboxAction::Activate => {
                if state.open {
                    match state.highlighted {
                        Some(index) => state.select(index),
                        None => state.close(),
                    }
                }
            }
            ComboboxAction::Select(index) => state.select(index),
            ComboboxAction::SetHovered(h) => {
                state.hovered = h;
            }
            ComboboxAction::SetFocused(f) => {
                state.focused = f;
                // `menu_trigger` が `focus` のときだけ焦点で開く (SDD の `focus` 遷移)。
                if f && state.options.menu_trigger == ComboBoxMenuTrigger::Focus {
                    state.open = true;
                }
            }
            ComboboxAction::SetDisabled(d) => {
                state.options.is_disabled = d;
                if d {
                    state.close();
                }
            }
        }
        Effect::none()
    }
}

use crate::infield_button::InfieldButtonState;
use crate::view::{self, View};

impl ComboboxState {
    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let size = Size::from(self.options.size);
        let style = view::FieldStyle {
            size,
            height: self.height(scale),
            disabled: self.is_disabled,
            invalid: self.is_error,
            quiet: self.quiet,
            hovered: self.hovered,
            focused: self.focused || self.open,
            ..view::FieldStyle::default()
        };
        view::field(theme, scale, &style)
            .with(view::text_edit(
                &self.input,
                // 空 (`is_populated` が偽) のときだけ placeholder を薄い色で描く。
                if self.options.is_populated {
                    ""
                } else {
                    &self.placeholder
                },
                size,
                self.is_disabled,
                self.focused,
                theme,
                scale,
            ))
            .with(
                InfieldButtonState::picker()
                    .with_size(size)
                    .with_disabled(self.is_disabled)
                    .field_view(theme, scale),
            )
    }

    /// 欄の根から本文までの前順距離。
    #[must_use]
    pub const fn text_node() -> usize {
        1
    }

    /// 欄の根からキャレットまでの前順距離。
    #[must_use]
    pub fn caret_node(&self) -> Option<usize> {
        view::caret_offset(&self.input).map(|offset| Self::text_node() + offset)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> ComboboxState {
        ComboboxState::new().with_items(["Apple", "Apricot", "Banana"])
    }

    fn act(state: &mut ComboboxState, action: ComboboxAction) {
        Combobox.reduce(state, action);
    }

    fn texts(view: &View, out: &mut Vec<(String, [f32; 4])>) {
        if let Some(text) = &view.text {
            out.push((text.text.clone(), text.color));
        }
        for child in &view.children {
            texts(child, out);
        }
    }

    #[test]
    fn populated_syncs_with_input_emptiness() {
        let mut state = fixture();
        assert!(!state.is_populated() && !state.options.is_populated);
        assert!(ComboboxState::with_value("Apple").is_populated());
        assert!(!ComboboxState::with_value("").is_populated());
        act(&mut state, ComboboxAction::SetValue("Apple".to_owned()));
        assert!(state.is_populated());
        act(&mut state, ComboboxAction::SetValue(String::new()));
        assert!(!state.is_populated());
        act(
            &mut state,
            ComboboxAction::Input(TextInputAction::Insert("A".to_owned())),
        );
        assert!(state.is_populated());
        act(
            &mut state,
            ComboboxAction::Input(TextInputAction::DeleteBackward),
        );
        assert!(!state.is_populated());
    }

    #[test]
    fn placeholder_drawn_only_when_unpopulated() {
        let mut state = ComboboxState::new().with_placeholder("Choose");
        let mut drawn = Vec::new();
        texts(&state.view(Theme::Light, Scale::Desktop), &mut drawn);
        let placeholder = drawn.iter().find(|(text, _)| text == "Choose");
        assert!(placeholder.is_some());
        // placeholder は値より薄い色。
        let subdued = view::subdued_color(Theme::Light, Scale::Desktop);
        assert_eq!(placeholder.map(|(_, color)| *color), Some(subdued));
        act(&mut state, ComboboxAction::SetValue("Apple".to_owned()));
        let mut drawn = Vec::new();
        texts(&state.view(Theme::Light, Scale::Desktop), &mut drawn);
        assert!(drawn.iter().all(|(text, _)| text != "Choose"));
        assert!(drawn.iter().any(|(text, _)| text == "Apple"));
    }

    #[test]
    fn input_opens_unless_manual() {
        let mut state = fixture();
        act(
            &mut state,
            ComboboxAction::Input(TextInputAction::Insert("Ap".to_owned())),
        );
        assert!(state.open);
        assert_eq!(state.matches(), vec![0, 1]);

        let mut manual = fixture().with_menu_trigger(ComboBoxMenuTrigger::Manual);
        act(
            &mut manual,
            ComboboxAction::Input(TextInputAction::Insert("Ap".to_owned())),
        );
        assert!(!manual.open);
        // カーソル移動だけでは開かない。
        let mut moved = fixture();
        act(
            &mut moved,
            ComboboxAction::Input(TextInputAction::MoveHome { extend: false }),
        );
        assert!(!moved.open);
    }

    #[test]
    fn focus_opens_only_with_focus_trigger() {
        let mut state = fixture().with_menu_trigger(ComboBoxMenuTrigger::Focus);
        act(&mut state, ComboboxAction::SetFocused(true));
        assert!(state.open);
        let mut input_trigger = fixture();
        act(&mut input_trigger, ComboboxAction::SetFocused(true));
        assert!(!input_trigger.open);
    }

    #[test]
    fn navigate_opens_moves_and_clamps() {
        let mut state = fixture();
        act(&mut state, ComboboxAction::NavigateNext);
        assert!(state.open);
        assert_eq!(state.highlighted, Some(0));
        act(&mut state, ComboboxAction::NavigateNext);
        act(&mut state, ComboboxAction::NavigateNext);
        assert_eq!(state.highlighted, Some(2));
        // 端では折り返さない。
        act(&mut state, ComboboxAction::NavigateNext);
        assert_eq!(state.highlighted, Some(2));
        act(&mut state, ComboboxAction::NavigatePrevious);
        assert_eq!(state.highlighted, Some(1));

        let mut from_end = fixture();
        act(&mut from_end, ComboboxAction::NavigatePrevious);
        assert!(from_end.open);
        assert_eq!(from_end.highlighted, Some(2));
    }

    #[test]
    fn navigate_skips_non_matches() {
        let mut state = ComboboxState::with_value("ap").with_items(["Apple", "Banana", "Grape"]);
        act(&mut state, ComboboxAction::NavigateNext);
        assert_eq!(state.highlighted, Some(0));
        act(&mut state, ComboboxAction::NavigateNext);
        assert_eq!(state.highlighted, Some(2));
    }

    #[test]
    fn activate_and_select_close_with_value() {
        let mut state = fixture();
        act(&mut state, ComboboxAction::NavigateNext);
        act(&mut state, ComboboxAction::NavigateNext);
        act(&mut state, ComboboxAction::Activate);
        assert!(!state.open);
        assert_eq!(state.value(), "Apricot");
        assert!(state.is_populated());

        let mut direct = fixture();
        act(&mut direct, ComboboxAction::ToggleOpen);
        act(&mut direct, ComboboxAction::Select(2));
        assert!(!direct.open);
        assert_eq!(direct.value(), "Banana");
        // 範囲外は無視する。
        act(&mut direct, ComboboxAction::Select(9));
        assert_eq!(direct.value(), "Banana");
    }

    #[test]
    fn dismiss_closes_without_changing_value() {
        let mut state = ComboboxState::with_value("Apple").with_items(["Apple", "Banana"]);
        act(&mut state, ComboboxAction::ToggleOpen);
        assert!(state.open);
        assert_eq!(state.highlighted, Some(0));
        act(&mut state, ComboboxAction::Dismiss);
        assert!(!state.open);
        assert_eq!(state.highlighted, None);
        assert_eq!(state.value(), "Apple");
    }

    #[test]
    fn disabled_ignores_and_closes() {
        let mut state = fixture();
        act(&mut state, ComboboxAction::ToggleOpen);
        act(&mut state, ComboboxAction::SetDisabled(true));
        assert!(!state.open);
        act(&mut state, ComboboxAction::NavigateNext);
        act(
            &mut state,
            ComboboxAction::Input(TextInputAction::Insert("A".to_owned())),
        );
        assert!(!state.open && state.value().is_empty());
    }
}
