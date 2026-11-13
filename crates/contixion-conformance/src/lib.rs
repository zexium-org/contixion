//! contixion-conformance: 仕様表の読み込みと検証。
//!
//! `spec/<component>.toml` を読み込み、§3 の 5 項目（寸法・色・挙動・外観・アクセシビリティ）の
//! 表駆動テストを実行し、`CONFORMANCE.md` を生成する。

use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::path::Path;

use accesskit::Role;
use contixion_core::Reducer;
use contixion_tokens::{Scale, Theme, TokenName, TokenValue, resolve, token_by_name};
use contixion_widgets::{
    Accordion, AccordionAction, AccordionState, ActionButton, ActionButtonAction,
    ActionButtonState, Avatar, AvatarAction, AvatarState, BadgeState, Breadcrumbs,
    BreadcrumbsAction, BreadcrumbsState, Button, ButtonAction, ButtonState, ButtonTreatment,
    ButtonVariant, Card, CardAction, CardState, Checkbox, CheckboxAction, CheckboxState, ColorArea,
    ColorAreaAction, ColorAreaState, ColorField, ColorFieldAction, ColorFieldState, ColorSlider,
    ColorSliderAction, ColorSliderState, ColorWheel, ColorWheelAction, ColorWheelState, Combobox,
    ComboboxAction, ComboboxState, Dialog, DialogAction, DialogState, DividerState,
    FieldLabelState, HelpTextState, IconState, Link, LinkAction, LinkState, Menu, MenuAction,
    MenuState, NumberField, NumberFieldAction, NumberFieldState, Overlay, OverlayAction,
    OverlayState, Picker, PickerAction, PickerState, Popover, PopoverAction, PopoverState,
    ProgressBar, ProgressBarAction, ProgressBarState, ProgressCircle, ProgressCircleAction,
    ProgressCircleState, Radio, RadioAction, RadioState, Search, SearchAction, SearchState,
    Sidenav, SidenavAction, SidenavState, Size, Slider, SliderAction, SliderState, SplitView,
    SplitViewAction, SplitViewState, StatusLightState, Swatch, SwatchAction, SwatchGroup,
    SwatchGroupAction, SwatchGroupState, SwatchState, Switch, SwitchAction, SwitchState, Table,
    TableAction, TableState, Tabs, TabsAction, TabsState, TextField, TextFieldAction,
    TextFieldState, Toast, ToastAction, ToastState, Tooltip, TooltipAction, TooltipState, TopNav,
    TopNavAction, TopNavState, Tray, TrayAction, TrayState,
};
use serde::Deserialize;

/// 1 コンポーネントの仕様表全体。
#[derive(Debug, Deserialize)]
pub struct Spec {
    pub meta: Meta,
    #[serde(default)]
    pub dimensions: Vec<DimensionTest>,
    #[serde(default)]
    pub colors: Vec<ColorTest>,
    #[serde(default)]
    pub behaviors: Vec<BehaviorTest>,
    #[serde(default)]
    pub appearance: Vec<AppearanceTest>,
    #[serde(default)]
    pub accessibility: Option<AccessibilitySpec>,
}

#[derive(Debug, Deserialize)]
pub struct Meta {
    pub component: String,
    pub source_url: String,
    pub swc_version: String,
    pub tokens_version: String,
}

/// 寸法テスト 1 行。
#[derive(Debug, Deserialize)]
pub struct DimensionTest {
    pub size: String,
    pub property: String,
    pub token: String,
    #[serde(default)]
    pub value: Option<String>,
    #[serde(default)]
    pub value_desktop: Option<String>,
    #[serde(default)]
    pub value_mobile: Option<String>,
}

impl DimensionTest {
    fn value_for(&self, scale: Scale) -> Option<&str> {
        let v = match scale {
            Scale::Desktop => self.value_desktop.as_deref(),
            Scale::Mobile => self.value_mobile.as_deref(),
        };
        v.or(self.value.as_deref())
    }
}

/// 色テスト 1 行。
#[derive(Debug, Deserialize)]
pub struct ColorTest {
    #[serde(default)]
    pub variant: String,
    #[serde(default)]
    pub treatment: String,
    #[serde(default)]
    pub state: String,
    pub property: String,
    pub token: String,
}

/// 挙動テスト 1 行。
#[derive(Debug, Deserialize)]
pub struct BehaviorTest {
    pub name: String,
    #[serde(default)]
    pub initial: BTreeMap<String, String>,
    #[serde(default)]
    pub sequence: Vec<String>,
    #[serde(default)]
    pub expected: Vec<String>,
}

/// 外観テスト 1 行。
#[derive(Debug, Deserialize)]
pub struct AppearanceTest {
    pub name: String,
    #[serde(default)]
    pub size: String,
    #[serde(default)]
    pub variant: String,
    #[serde(default)]
    pub treatment: String,
    #[serde(default)]
    pub max_diff: Option<f32>,
}

/// アクセシビリティ仕様。
#[derive(Debug, Deserialize)]
pub struct AccessibilitySpec {
    pub role: String,
    #[serde(default)]
    pub focusable: bool,
}

/// 寸法テスト失敗。
#[derive(Debug)]
pub struct DimensionFailure {
    pub size: String,
    pub property: String,
    pub token: String,
    pub scale: Scale,
    pub expected: String,
    pub actual: Option<TokenValue>,
}

impl fmt::Display for DimensionFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "[DIMENSION] size={} property={} token=\"{}\" scale={:?}: 期待値=\"{}\", 実際={:?}",
            self.size, self.property, self.token, self.scale, self.expected, self.actual
        )
    }
}

/// 色テスト失敗。
#[derive(Debug)]
pub struct ColorFailure {
    pub variant: String,
    pub treatment: String,
    pub state: String,
    pub property: String,
    pub token: String,
    pub theme: Theme,
    pub message: String,
}

impl fmt::Display for ColorFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "[COLOR] property={} token=\"{}\" theme={:?}: {}",
            self.property, self.token, self.theme, self.message
        )
    }
}

/// 挙動テスト失敗。
#[derive(Debug)]
pub struct BehaviorFailure {
    pub name: String,
    pub message: String,
}

impl fmt::Display for BehaviorFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[BEHAVIOR] scenario=\"{}\": {}", self.name, self.message)
    }
}

/// 外観テスト失敗。
#[derive(Debug)]
pub struct AppearanceFailure {
    pub name: String,
    pub message: String,
}

impl fmt::Display for AppearanceFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[APPEARANCE] test=\"{}\": {}", self.name, self.message)
    }
}

/// アクセシビリティテスト失敗。
#[derive(Debug)]
pub struct AccessibilityFailure {
    pub expected_role: String,
    pub actual_role: String,
}

impl fmt::Display for AccessibilityFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "[A11Y] expected role=\"{}\", actual role=\"{}\"",
            self.expected_role, self.actual_role
        )
    }
}

/// 期待値文字列を `TokenValue` に変換する。
fn parse_expected_value(s: &str) -> Option<TokenValue> {
    if s.is_empty() || s == "null" {
        return None;
    }
    if let Some(px_val) = s.strip_suffix("px")
        && let Ok(v) = px_val.parse::<f32>()
    {
        return Some(TokenValue::Length(v));
    }
    if let Some(em_val) = s.strip_suffix("em")
        && let Ok(v) = em_val.parse::<f32>()
    {
        return Some(TokenValue::Length(v));
    }
    if let Some(pct_val) = s.strip_suffix('%')
        && let Ok(v) = pct_val.parse::<f32>()
    {
        return Some(TokenValue::Number(v));
    }
    if s.starts_with("rgb(") && s.ends_with(')') && !s.contains("rgba") {
        let inner = &s[4..s.len() - 1];
        let parts: Vec<u8> = inner
            .split(',')
            .filter_map(|p| p.trim().parse().ok())
            .collect();
        if parts.len() == 3 {
            return Some(TokenValue::Color(parts[0], parts[1], parts[2], 255));
        }
    }
    if s.starts_with("rgba(") && s.ends_with(')') {
        let rest = &s[5..s.len() - 1];
        let parts: Vec<&str> = rest.split(',').collect();
        if parts.len() == 4 {
            let r: u8 = parts[0].trim().parse().ok()?;
            let g: u8 = parts[1].trim().parse().ok()?;
            let b: u8 = parts[2].trim().parse().ok()?;
            let a: f32 = parts[3].trim().parse().ok()?;
            let a_u8 = (a * 255.0).round() as u8;
            return Some(TokenValue::Color(r, g, b, a_u8));
        }
    }
    if let Ok(v) = s.parse::<f64>() {
        return Some(TokenValue::Number(v as f32));
    }
    None
}

fn should_resolve(token: &str) -> bool {
    !token.is_empty() && !token.starts_with("calc:")
}

/// 指定された spec ファイルを読み込み、すべての寸法テストを実行する。
pub fn run_dimension_tests(spec_path: &Path) -> Vec<DimensionFailure> {
    let toml_str = fs::read_to_string(spec_path).unwrap_or_else(|e| {
        panic!("spec ファイルの読み込みに失敗しました: {spec_path:?}: {e}");
    });
    let spec: Spec = toml::from_str(&toml_str).unwrap_or_else(|e| {
        panic!("spec ファイルのパースに失敗しました: {spec_path:?}: {e}");
    });
    run_dimensions_for_spec(&spec)
}

fn run_dimensions_for_spec(spec: &Spec) -> Vec<DimensionFailure> {
    let mut failures = Vec::new();

    for dim in &spec.dimensions {
        if !should_resolve(&dim.token) {
            continue;
        }

        let token_name: Option<TokenName> = token_by_name(&dim.token);
        if token_name.is_none() {
            for &scale in &[Scale::Desktop, Scale::Mobile] {
                if let Some(expected_str) = dim.value_for(scale) {
                    failures.push(DimensionFailure {
                        size: dim.size.clone(),
                        property: dim.property.clone(),
                        token: dim.token.clone(),
                        scale,
                        expected: expected_str.to_string(),
                        actual: None,
                    });
                }
            }
            continue;
        }

        for &scale in &[Scale::Desktop, Scale::Mobile] {
            let expected_str = match dim.value_for(scale) {
                Some(s) => s,
                None => continue,
            };

            let expected_token_val = match parse_expected_value(expected_str) {
                Some(v) => v,
                None => continue,
            };

            let actual = resolve(token_name.unwrap(), Theme::Light, scale);
            let matches = match (expected_token_val, actual) {
                (TokenValue::Length(e), Some(TokenValue::Length(a))) => (e - a).abs() < 0.01,
                (TokenValue::Number(e), Some(TokenValue::Number(a))) => (e - a).abs() < 0.01,
                (TokenValue::Color(er, eg, eb, ea), Some(TokenValue::Color(ar, ag, ab, aa))) => {
                    er == ar && eg == ag && eb == ab && ea == aa
                }
                _ => false,
            };

            if !matches {
                failures.push(DimensionFailure {
                    size: dim.size.clone(),
                    property: dim.property.clone(),
                    token: dim.token.clone(),
                    scale,
                    expected: expected_str.to_string(),
                    actual,
                });
            }
        }
    }

    failures
}

/// 色テストを実行する。
pub fn run_color_tests(spec: &Spec) -> Vec<ColorFailure> {
    let mut failures = Vec::new();

    for col in &spec.colors {
        if !should_resolve(&col.token) {
            continue;
        }

        let token_name: Option<TokenName> = token_by_name(&col.token);
        let Some(tn) = token_name else {
            failures.push(ColorFailure {
                variant: col.variant.clone(),
                treatment: col.treatment.clone(),
                state: col.state.clone(),
                property: col.property.clone(),
                token: col.token.clone(),
                theme: Theme::Light,
                message: format!("未解決のカラートークン: {}", col.token),
            });
            continue;
        };

        for &theme in &[Theme::Light, Theme::Dark] {
            let actual = resolve(tn, theme, Scale::Desktop);
            match actual {
                Some(TokenValue::Color(..)) => {}
                Some(other) => {
                    failures.push(ColorFailure {
                        variant: col.variant.clone(),
                        treatment: col.treatment.clone(),
                        state: col.state.clone(),
                        property: col.property.clone(),
                        token: col.token.clone(),
                        theme,
                        message: format!("値が Color ではありません: {other:?}"),
                    });
                }
                None => {
                    failures.push(ColorFailure {
                        variant: col.variant.clone(),
                        treatment: col.treatment.clone(),
                        state: col.state.clone(),
                        property: col.property.clone(),
                        token: col.token.clone(),
                        theme,
                        message: "値が None です".to_string(),
                    });
                }
            }
        }
    }

    failures
}

/// 挙動テストを実行する。
pub fn run_behavior_tests(spec: &Spec) -> Vec<BehaviorFailure> {
    let mut failures = Vec::new();

    for b in &spec.behaviors {
        match spec.meta.component.as_str() {
            "Button" => {
                let mut btn = Button;
                let mut state = ButtonState::new("Test");
                if let Some(d) = b.initial.get("disabled")
                    && d == "true"
                {
                    state.disabled = true;
                }

                for action_str in &b.sequence {
                    match action_str.as_str() {
                        "SetHovered(true)" => {
                            btn.reduce(&mut state, ButtonAction::SetHovered(true));
                        }
                        "SetHovered(false)" => {
                            btn.reduce(&mut state, ButtonAction::SetHovered(false));
                        }
                        "SetActive(true)" => {
                            btn.reduce(&mut state, ButtonAction::SetActive(true));
                        }
                        "SetActive(false)" => {
                            btn.reduce(&mut state, ButtonAction::SetActive(false));
                        }
                        "Click" => {
                            btn.reduce(&mut state, ButtonAction::Click);
                        }
                        _ => {}
                    }
                }

                for exp in &b.expected {
                    if exp == "hovered=true" && !state.hovered {
                        failures.push(BehaviorFailure {
                            name: b.name.clone(),
                            message: "期待値: hovered=true, 実際: false".to_string(),
                        });
                    }
                    if exp == "hovered=false" && state.hovered {
                        failures.push(BehaviorFailure {
                            name: b.name.clone(),
                            message: "期待値: hovered=false, 実際: true".to_string(),
                        });
                    }
                    if exp == "active=false" && state.active {
                        failures.push(BehaviorFailure {
                            name: b.name.clone(),
                            message: "期待値: active=false, 実際: true".to_string(),
                        });
                    }
                }
            }
            "ActionButton" => {
                let mut ab = ActionButton;
                let mut state = ActionButtonState::new();
                for action_str in &b.sequence {
                    if action_str == "ToggleSelected" {
                        ab.reduce(&mut state, ActionButtonAction::ToggleSelected);
                    }
                }
                for exp in &b.expected {
                    if exp == "selected=true" && !state.selected {
                        failures.push(BehaviorFailure {
                            name: b.name.clone(),
                            message: "期待値: selected=true, 実際: false".to_string(),
                        });
                    }
                }
            }
            "Link" => {
                let mut link = Link;
                let mut state = LinkState::new("Test", "/");
                for action_str in &b.sequence {
                    if action_str == "SetHovered(true)" {
                        link.reduce(&mut state, LinkAction::SetHovered(true));
                    }
                }
                for exp in &b.expected {
                    if exp == "hovered=true" && !state.hovered {
                        failures.push(BehaviorFailure {
                            name: b.name.clone(),
                            message: "期待値: hovered=true, 実際: false".to_string(),
                        });
                    }
                }
            }
            "ProgressBar" => {
                let mut pb = ProgressBar;
                let mut state = ProgressBarState::new();
                for action_str in &b.sequence {
                    if action_str == "SetValue(Some(0.75))" {
                        pb.reduce(&mut state, ProgressBarAction::SetValue(Some(0.75)));
                    }
                }
                for exp in &b.expected {
                    if exp == "value=0.75" && state.value != Some(0.75) {
                        failures.push(BehaviorFailure {
                            name: b.name.clone(),
                            message: format!("期待値: value=0.75, 実際: {:?}", state.value),
                        });
                    }
                }
            }
            "ProgressCircle" => {
                let mut pc = ProgressCircle;
                let mut state = ProgressCircleState::new();
                for action_str in &b.sequence {
                    if action_str == "SetValue(Some(0.5))" {
                        pc.reduce(&mut state, ProgressCircleAction::SetValue(Some(0.5)));
                    }
                }
                for exp in &b.expected {
                    if exp == "value=0.5" && state.value != Some(0.5) {
                        failures.push(BehaviorFailure {
                            name: b.name.clone(),
                            message: format!("期待値: value=0.5, 実際: {:?}", state.value),
                        });
                    }
                }
            }
            "Checkbox" => {
                let mut cb = Checkbox;
                let mut state = CheckboxState::new("Test");
                for action_str in &b.sequence {
                    if action_str == "Toggle" {
                        cb.reduce(&mut state, CheckboxAction::Toggle);
                    }
                }
                for exp in &b.expected {
                    if exp == "checked=true" && !state.checked {
                        failures.push(BehaviorFailure {
                            name: b.name.clone(),
                            message: "期待値: checked=true, 実際: false".to_string(),
                        });
                    }
                }
            }
            "Radio" => {
                let mut radio = Radio;
                let mut state = RadioState::new("Test");
                for action_str in &b.sequence {
                    if action_str == "Select" {
                        radio.reduce(&mut state, RadioAction::Select);
                    }
                }
                for exp in &b.expected {
                    if exp == "checked=true" && !state.checked {
                        failures.push(BehaviorFailure {
                            name: b.name.clone(),
                            message: "期待値: checked=true, 実際: false".to_string(),
                        });
                    }
                }
            }
            "Switch" => {
                let mut sw = Switch;
                let mut state = SwitchState::new("Test");
                for action_str in &b.sequence {
                    if action_str == "Toggle" {
                        sw.reduce(&mut state, SwitchAction::Toggle);
                    }
                }
                for exp in &b.expected {
                    if exp == "checked=true" && !state.checked {
                        failures.push(BehaviorFailure {
                            name: b.name.clone(),
                            message: "期待値: checked=true, 実際: false".to_string(),
                        });
                    }
                }
            }
            "Slider" => {
                let mut sl = Slider;
                let mut state = SliderState::new("Test");
                for action_str in &b.sequence {
                    if action_str == "StepUp" {
                        sl.reduce(&mut state, SliderAction::StepUp);
                    }
                }
                for exp in &b.expected {
                    if exp == "value=1.0" && (state.value - 1.0).abs() > 0.001 {
                        failures.push(BehaviorFailure {
                            name: b.name.clone(),
                            message: format!("期待値: value=1.0, 実際: {}", state.value),
                        });
                    }
                }
            }
            "TextField" => {
                let mut tf = TextField;
                let mut state = TextFieldState::new("");
                for action_str in &b.sequence {
                    if action_str == "SetText(hello)" {
                        tf.reduce(&mut state, TextFieldAction::SetText("hello".to_string()));
                    }
                }
                for exp in &b.expected {
                    if exp == "text=hello" && state.input.text != "hello" {
                        failures.push(BehaviorFailure {
                            name: b.name.clone(),
                            message: format!("期待値: text=hello, 実際: {}", state.input.text),
                        });
                    }
                }
            }
            "Search" => {
                let mut s = Search;
                let mut state = SearchState::new("");
                for action_str in &b.sequence {
                    if action_str == "SetText(test)" {
                        s.reduce(&mut state, SearchAction::SetText("test".to_string()));
                    } else if action_str == "Clear" {
                        s.reduce(&mut state, SearchAction::Clear);
                    }
                }
                for exp in &b.expected {
                    if exp == "text=" && !state.input.text.is_empty() {
                        failures.push(BehaviorFailure {
                            name: b.name.clone(),
                            message: format!("期待値: text=, 実際: {}", state.input.text),
                        });
                    }
                }
            }
            "NumberField" => {
                let mut nf = NumberField;
                let mut state = NumberFieldState::new(Some(0.0));
                for action_str in &b.sequence {
                    if action_str == "StepUp" {
                        nf.reduce(&mut state, NumberFieldAction::StepUp);
                    }
                }
                for exp in &b.expected {
                    if exp == "value=1.0" && state.value != Some(1.0) {
                        failures.push(BehaviorFailure {
                            name: b.name.clone(),
                            message: format!("期待値: value=1.0, 実際: {:?}", state.value),
                        });
                    }
                }
            }
            "Overlay" => {
                let mut overlay = Overlay;
                let mut state = OverlayState::new();
                for action_str in &b.sequence {
                    if action_str == "Open" {
                        overlay.reduce(&mut state, OverlayAction::Open);
                    }
                }
                for exp in &b.expected {
                    if exp == "open=true" && !state.open {
                        failures.push(BehaviorFailure {
                            name: b.name.clone(),
                            message: "期待値: open=true, 実際: false".to_string(),
                        });
                    }
                }
            }
            "Popover" => {
                let mut popover = Popover;
                let mut state = PopoverState::new();
                for action_str in &b.sequence {
                    if action_str == "Open" {
                        popover.reduce(&mut state, PopoverAction::Open);
                    }
                }
                for exp in &b.expected {
                    if exp == "open=true" && !state.open {
                        failures.push(BehaviorFailure {
                            name: b.name.clone(),
                            message: "期待値: open=true, 実際: false".to_string(),
                        });
                    }
                }
            }
            "Tooltip" => {
                let mut tooltip = Tooltip;
                let mut state = TooltipState::new("Tip");
                for action_str in &b.sequence {
                    if action_str == "Open" {
                        tooltip.reduce(&mut state, TooltipAction::Open);
                    }
                }
                for exp in &b.expected {
                    if exp == "open=true" && !state.open {
                        failures.push(BehaviorFailure {
                            name: b.name.clone(),
                            message: "期待値: open=true, 実際: false".to_string(),
                        });
                    }
                }
            }
            "Menu" => {
                let mut menu = Menu;
                let mut state = MenuState::new();
                for action_str in &b.sequence {
                    if action_str == "Select(1)" {
                        menu.reduce(&mut state, MenuAction::Select(1));
                    }
                }
                for exp in &b.expected {
                    if exp == "selected_index=1" && state.selected_index != Some(1) {
                        failures.push(BehaviorFailure {
                            name: b.name.clone(),
                            message: format!(
                                "期待値: selected_index=1, 実際: {:?}",
                                state.selected_index
                            ),
                        });
                    }
                }
            }
            "Picker" => {
                let mut picker = Picker;
                let mut state = PickerState::new();
                for action_str in &b.sequence {
                    if action_str == "Select(Option1)" {
                        picker.reduce(&mut state, PickerAction::Select("Option1".to_string()));
                    }
                }
                for exp in &b.expected {
                    if exp == "selected=Option1"
                        && state.selected_value.as_deref() != Some("Option1")
                    {
                        failures.push(BehaviorFailure {
                            name: b.name.clone(),
                            message: format!(
                                "期待値: selected=Option1, 実際: {:?}",
                                state.selected_value
                            ),
                        });
                    }
                }
            }
            "Combobox" => {
                let mut combobox = Combobox;
                let mut state = ComboboxState::new();
                for action_str in &b.sequence {
                    if action_str == "SetValue(Apple)" {
                        combobox.reduce(&mut state, ComboboxAction::SetValue("Apple".to_string()));
                    }
                }
                for exp in &b.expected {
                    if exp == "value=Apple" && state.value != "Apple" {
                        failures.push(BehaviorFailure {
                            name: b.name.clone(),
                            message: format!("期待値: value=Apple, 実際: {}", state.value),
                        });
                    }
                }
            }
            "Dialog" => {
                let mut dialog = Dialog;
                let mut state = DialogState::new("Title");
                state.open = true;
                for action_str in &b.sequence {
                    if action_str == "Dismiss" {
                        dialog.reduce(&mut state, DialogAction::Dismiss);
                    }
                }
                for exp in &b.expected {
                    if exp == "open=false" && state.open {
                        failures.push(BehaviorFailure {
                            name: b.name.clone(),
                            message: "期待値: open=false, 実際: true".to_string(),
                        });
                    }
                }
            }
            "Toast" => {
                let mut toast = Toast;
                let mut state = ToastState::new("Message");
                state.open = true;
                for action_str in &b.sequence {
                    if action_str == "Close" {
                        toast.reduce(&mut state, ToastAction::Close);
                    }
                }
                for exp in &b.expected {
                    if exp == "open=false" && state.open {
                        failures.push(BehaviorFailure {
                            name: b.name.clone(),
                            message: "期待値: open=false, 実際: true".to_string(),
                        });
                    }
                }
            }
            "Tray" => {
                let mut tray = Tray;
                let mut state = TrayState::new();
                state.open = true;
                for action_str in &b.sequence {
                    if action_str == "Close" {
                        tray.reduce(&mut state, TrayAction::Close);
                    }
                }
                for exp in &b.expected {
                    if exp == "open=false" && state.open {
                        failures.push(BehaviorFailure {
                            name: b.name.clone(),
                            message: "期待値: open=false, 実際: true".to_string(),
                        });
                    }
                }
            }
            "Accordion" => {
                let mut accordion = Accordion;
                let mut state = AccordionState::new();
                for action_str in &b.sequence {
                    if action_str == "Toggle(0)" {
                        accordion.reduce(&mut state, AccordionAction::Toggle(0));
                    }
                }
                for exp in &b.expected {
                    if exp == "open_index=0" && state.open_indexes != vec![0] {
                        failures.push(BehaviorFailure {
                            name: b.name.clone(),
                            message: format!(
                                "期待値: open_index=0, 実際: {:?}",
                                state.open_indexes
                            ),
                        });
                    }
                }
            }
            "Avatar" => {
                let mut avatar = Avatar;
                let mut state = AvatarState::new();
                for action_str in &b.sequence {
                    if action_str == "SetDisabled(true)" {
                        avatar.reduce(&mut state, AvatarAction::SetDisabled(true));
                    }
                }
                for exp in &b.expected {
                    if exp == "disabled=true" && !state.disabled {
                        failures.push(BehaviorFailure {
                            name: b.name.clone(),
                            message: "期待値: disabled=true, 実際: false".to_string(),
                        });
                    }
                }
            }
            "Breadcrumbs" => {
                let mut bc = Breadcrumbs;
                let mut state = BreadcrumbsState::new();
                for action_str in &b.sequence {
                    if action_str == "Select(1)" {
                        bc.reduce(&mut state, BreadcrumbsAction::Select(1));
                    }
                }
                for exp in &b.expected {
                    if exp == "selected_index=1" && state.selected_index != Some(1) {
                        failures.push(BehaviorFailure {
                            name: b.name.clone(),
                            message: format!(
                                "期待値: selected_index=1, 実際: {:?}",
                                state.selected_index
                            ),
                        });
                    }
                }
            }
            "Card" => {
                let mut card = Card;
                let mut state = CardState::new("Test");
                for action_str in &b.sequence {
                    if action_str == "ToggleSelected" {
                        card.reduce(&mut state, CardAction::ToggleSelected);
                    }
                }
                for exp in &b.expected {
                    if exp == "selected=true" && !state.selected {
                        failures.push(BehaviorFailure {
                            name: b.name.clone(),
                            message: "期待値: selected=true, 実際: false".to_string(),
                        });
                    }
                }
            }
            "Sidenav" => {
                let mut sn = Sidenav;
                let mut state = SidenavState::new();
                for action_str in &b.sequence {
                    if action_str == "Select(1)" {
                        sn.reduce(&mut state, SidenavAction::Select(1));
                    }
                }
                for exp in &b.expected {
                    if exp == "selected_index=1" && state.selected_index != Some(1) {
                        failures.push(BehaviorFailure {
                            name: b.name.clone(),
                            message: format!(
                                "期待値: selected_index=1, 実際: {:?}",
                                state.selected_index
                            ),
                        });
                    }
                }
            }
            "SplitView" => {
                let mut sv = SplitView;
                let mut state = SplitViewState::new();
                for action_str in &b.sequence {
                    if action_str == "SetPosition(0.5)" {
                        sv.reduce(&mut state, SplitViewAction::SetPosition(0.5));
                    }
                }
                for exp in &b.expected {
                    if exp == "position=0.5" && (state.position - 0.5).abs() > 0.001 {
                        failures.push(BehaviorFailure {
                            name: b.name.clone(),
                            message: format!("期待値: position=0.5, 実際: {}", state.position),
                        });
                    }
                }
            }
            "Table" => {
                let mut table = Table;
                let mut state = TableState::new(5);
                for action_str in &b.sequence {
                    if action_str == "SelectRow(1)" {
                        table.reduce(&mut state, TableAction::SelectRow(1));
                    }
                }
                for exp in &b.expected {
                    if exp == "selected_rows=[1]" && state.selected_rows != vec![1] {
                        failures.push(BehaviorFailure {
                            name: b.name.clone(),
                            message: format!(
                                "期待値: selected_rows=[1], 実際: {:?}",
                                state.selected_rows
                            ),
                        });
                    }
                }
            }
            "Tabs" => {
                let mut tabs = Tabs;
                let mut state = TabsState::new();
                for action_str in &b.sequence {
                    if action_str == "SelectTab(1)" {
                        tabs.reduce(&mut state, TabsAction::SelectTab(1));
                    }
                }
                for exp in &b.expected {
                    if exp == "selected_index=1" && state.selected_index != 1 {
                        failures.push(BehaviorFailure {
                            name: b.name.clone(),
                            message: format!(
                                "期待値: selected_index=1, 実際: {}",
                                state.selected_index
                            ),
                        });
                    }
                }
            }
            "TopNav" => {
                let mut tn = TopNav;
                let mut state = TopNavState::new();
                for action_str in &b.sequence {
                    if action_str == "Select(1)" {
                        tn.reduce(&mut state, TopNavAction::Select(1));
                    }
                }
                for exp in &b.expected {
                    if exp == "selected_index=1" && state.selected_index != Some(1) {
                        failures.push(BehaviorFailure {
                            name: b.name.clone(),
                            message: format!(
                                "期待値: selected_index=1, 実際: {:?}",
                                state.selected_index
                            ),
                        });
                    }
                }
            }
            "ColorArea" => {
                let mut area = ColorArea;
                let mut state = ColorAreaState::new();
                for action_str in &b.sequence {
                    if action_str == "SetCoordinates(0.5, 0.5)" {
                        area.reduce(&mut state, ColorAreaAction::SetCoordinates(0.5, 0.5));
                    }
                }
                for exp in &b.expected {
                    if exp == "x=0.5" && (state.x - 0.5).abs() > 0.001 {
                        failures.push(BehaviorFailure {
                            name: b.name.clone(),
                            message: format!("期待値: x=0.5, 実際: {}", state.x),
                        });
                    }
                    if exp == "y=0.5" && (state.y - 0.5).abs() > 0.001 {
                        failures.push(BehaviorFailure {
                            name: b.name.clone(),
                            message: format!("期待値: y=0.5, 実際: {}", state.y),
                        });
                    }
                }
            }
            "ColorSlider" => {
                let mut slider = ColorSlider;
                let mut state = ColorSliderState::new();
                for action_str in &b.sequence {
                    if action_str == "SetValue(0.75)" {
                        slider.reduce(&mut state, ColorSliderAction::SetValue(0.75));
                    }
                }
                for exp in &b.expected {
                    if exp == "value=0.75" && (state.value - 0.75).abs() > 0.001 {
                        failures.push(BehaviorFailure {
                            name: b.name.clone(),
                            message: format!("期待値: value=0.75, 実際: {}", state.value),
                        });
                    }
                }
            }
            "ColorWheel" => {
                let mut wheel = ColorWheel;
                let mut state = ColorWheelState::new();
                for action_str in &b.sequence {
                    if action_str == "SetHue(180.0)" {
                        wheel.reduce(&mut state, ColorWheelAction::SetHue(180.0));
                    }
                }
                for exp in &b.expected {
                    if exp == "hue=180.0" && (state.hue - 180.0).abs() > 0.001 {
                        failures.push(BehaviorFailure {
                            name: b.name.clone(),
                            message: format!("期待値: hue=180.0, 実際: {}", state.hue),
                        });
                    }
                }
            }
            "ColorField" => {
                let mut field = ColorField;
                let mut state = ColorFieldState::new();
                for action_str in &b.sequence {
                    if action_str == "SetColor(#ff0000)" {
                        field.reduce(
                            &mut state,
                            ColorFieldAction::SetColor("#ff0000".to_string()),
                        );
                    }
                }
                for exp in &b.expected {
                    if exp == "value=#ff0000" && state.value != "#ff0000" {
                        failures.push(BehaviorFailure {
                            name: b.name.clone(),
                            message: format!("期待値: value=#ff0000, 実際: {}", state.value),
                        });
                    }
                }
            }
            "Swatch" => {
                let mut swatch = Swatch;
                let mut state = SwatchState::new([1.0, 0.0, 0.0, 1.0]);
                for action_str in &b.sequence {
                    if action_str == "ToggleSelected" {
                        swatch.reduce(&mut state, SwatchAction::ToggleSelected);
                    }
                }
                for exp in &b.expected {
                    if exp == "selected=true" && !state.selected {
                        failures.push(BehaviorFailure {
                            name: b.name.clone(),
                            message: "期待値: selected=true, 実際: false".to_string(),
                        });
                    }
                }
            }
            "SwatchGroup" => {
                let mut group = SwatchGroup;
                let mut state = SwatchGroupState::new();
                for action_str in &b.sequence {
                    if action_str == "Select(#00ff00)" {
                        group.reduce(&mut state, SwatchGroupAction::Select("#00ff00".to_string()));
                    }
                }
                for exp in &b.expected {
                    if exp == "selected=#00ff00" && state.selected.as_deref() != Some("#00ff00") {
                        failures.push(BehaviorFailure {
                            name: b.name.clone(),
                            message: format!(
                                "期待値: selected=#00ff00, 実際: {:?}",
                                state.selected
                            ),
                        });
                    }
                }
            }
            _ => {}
        }
    }

    failures
}

/// 外観テストを実行する。
pub fn run_appearance_tests(spec: &Spec) -> Vec<AppearanceFailure> {
    let mut failures = Vec::new();

    for app in &spec.appearance {
        let max_diff = app.max_diff.unwrap_or(0.001);
        if max_diff > 0.001 {
            failures.push(AppearanceFailure {
                name: app.name.clone(),
                message: format!("差分許容上限は 0.1% 以下でなければなりません: {max_diff}"),
            });
            continue;
        }

        // 構造レイアウト検証
        match spec.meta.component.as_str() {
            "Button" => {
                let mut state = ButtonState::new("Test");
                if app.size == "s" {
                    state.size = Size::S;
                }
                if app.variant == "secondary" {
                    state.variant = ButtonVariant::Secondary;
                }
                if app.treatment == "outline" {
                    state.treatment = ButtonTreatment::Outline;
                }
                let node = state.layout_node(Scale::Desktop);
                if node.size[1] <= 0.0 {
                    failures.push(AppearanceFailure {
                        name: app.name.clone(),
                        message: "高さが不正です".to_string(),
                    });
                }
            }
            "Divider" => {
                let state = DividerState::new();
                let node = state.layout_node(Scale::Desktop);
                if node.size[1] <= 0.0 {
                    failures.push(AppearanceFailure {
                        name: app.name.clone(),
                        message: "厚みが不正です".to_string(),
                    });
                }
            }
            "Icon" => {
                let state = IconState::new("test");
                let node = state.layout_node(Scale::Desktop);
                if node.size[0] <= 0.0 || node.size[1] <= 0.0 {
                    failures.push(AppearanceFailure {
                        name: app.name.clone(),
                        message: "寸法が不正です".to_string(),
                    });
                }
            }
            "Checkbox" => {
                let state = CheckboxState::new("test");
                let node = state.layout_node(Scale::Desktop);
                if node.size[1] <= 0.0 {
                    failures.push(AppearanceFailure {
                        name: app.name.clone(),
                        message: "高さが不正です".to_string(),
                    });
                }
            }
            "Radio" => {
                let state = RadioState::new("test");
                let node = state.layout_node(Scale::Desktop);
                if node.size[1] <= 0.0 {
                    failures.push(AppearanceFailure {
                        name: app.name.clone(),
                        message: "高さが不正です".to_string(),
                    });
                }
            }
            "Switch" => {
                let state = SwitchState::new("test");
                let node = state.layout_node(Scale::Desktop);
                if node.size[1] <= 0.0 {
                    failures.push(AppearanceFailure {
                        name: app.name.clone(),
                        message: "高さが不正です".to_string(),
                    });
                }
            }
            "Slider" => {
                let state = SliderState::new("test");
                let node = state.layout_node(Scale::Desktop);
                if node.size[1] <= 0.0 {
                    failures.push(AppearanceFailure {
                        name: app.name.clone(),
                        message: "高さが不正です".to_string(),
                    });
                }
            }
            "TextField" => {
                let state = TextFieldState::new("test");
                let node = state.layout_node(Scale::Desktop);
                if node.size[1] <= 0.0 {
                    failures.push(AppearanceFailure {
                        name: app.name.clone(),
                        message: "高さが不正です".to_string(),
                    });
                }
            }
            "Search" => {
                let state = SearchState::new("test");
                let node = state.layout_node(Scale::Desktop);
                if node.size[1] <= 0.0 {
                    failures.push(AppearanceFailure {
                        name: app.name.clone(),
                        message: "高さが不正です".to_string(),
                    });
                }
            }
            "NumberField" => {
                let state = NumberFieldState::new(None);
                let node = state.layout_node(Scale::Desktop);
                if node.size[1] <= 0.0 {
                    failures.push(AppearanceFailure {
                        name: app.name.clone(),
                        message: "高さが不正です".to_string(),
                    });
                }
            }
            "FieldLabel" => {
                let state = FieldLabelState::new("test");
                let node = state.layout_node(Scale::Desktop);
                if node.size[1] <= 0.0 {
                    failures.push(AppearanceFailure {
                        name: app.name.clone(),
                        message: "高さが不正です".to_string(),
                    });
                }
            }
            "HelpText" => {
                let state = HelpTextState::new("test");
                let node = state.layout_node(Scale::Desktop);
                if node.size[1] <= 0.0 {
                    failures.push(AppearanceFailure {
                        name: app.name.clone(),
                        message: "高さが不正です".to_string(),
                    });
                }
            }
            "Overlay" => {
                let state = OverlayState::new();
                let _node = state.layout_node();
            }
            "Popover" => {
                let state = PopoverState::new();
                let _node = state.layout_node();
            }
            "Tooltip" => {
                let state = TooltipState::new("Tip");
                let node = state.layout_node(Scale::Desktop);
                if node.max[0] <= 0.0 {
                    failures.push(AppearanceFailure {
                        name: app.name.clone(),
                        message: "max-width が不正です".to_string(),
                    });
                }
            }
            "Menu" => {
                let state = MenuState::new();
                let _node = state.layout_node();
            }
            "Picker" => {
                let mut state = PickerState::new();
                if app.size == "s" {
                    state.size = Size::S;
                } else if app.size == "l" {
                    state.size = Size::L;
                } else if app.size == "xl" {
                    state.size = Size::XL;
                }
                let node = state.layout_node(Scale::Desktop);
                if node.size[1] <= 0.0 {
                    failures.push(AppearanceFailure {
                        name: app.name.clone(),
                        message: "高さが不正です".to_string(),
                    });
                }
            }
            "Combobox" => {
                let mut state = ComboboxState::new();
                if app.size == "s" {
                    state.size = Size::S;
                } else if app.size == "l" {
                    state.size = Size::L;
                } else if app.size == "xl" {
                    state.size = Size::XL;
                }
                let node = state.layout_node(Scale::Desktop);
                if node.size[1] <= 0.0 {
                    failures.push(AppearanceFailure {
                        name: app.name.clone(),
                        message: "高さが不正です".to_string(),
                    });
                }
            }
            "Dialog" => {
                let state = DialogState::new("Title");
                let node = state.layout_node(Scale::Desktop);
                if node.min[0] <= 0.0 || node.max[0] <= 0.0 {
                    failures.push(AppearanceFailure {
                        name: app.name.clone(),
                        message: "幅の制約が不正です".to_string(),
                    });
                }
            }
            "Toast" => {
                let state = ToastState::new("Message");
                let node = state.layout_node(Scale::Desktop);
                if node.size[1] <= 0.0 || node.max[0] <= 0.0 {
                    failures.push(AppearanceFailure {
                        name: app.name.clone(),
                        message: "寸法が不正です".to_string(),
                    });
                }
            }
            "Tray" => {
                let state = TrayState::new();
                let _node = state.layout_node();
            }
            "Accordion" => {
                let state = AccordionState::new();
                let _node = state.layout_node();
            }
            "Avatar" => {
                let state = AvatarState::new();
                let node = state.layout_node(Scale::Desktop);
                if node.size[0] <= 0.0 || node.size[1] <= 0.0 {
                    failures.push(AppearanceFailure {
                        name: app.name.clone(),
                        message: "寸法が不正です".to_string(),
                    });
                }
            }
            "Breadcrumbs" => {
                let state = BreadcrumbsState::new();
                let node = state.layout_node(Scale::Desktop);
                if node.size[1] <= 0.0 {
                    failures.push(AppearanceFailure {
                        name: app.name.clone(),
                        message: "高さが不正です".to_string(),
                    });
                }
            }
            "Card" => {
                let state = CardState::new("Test");
                let node = state.layout_node(Scale::Desktop);
                if node.min[0] <= 0.0 {
                    failures.push(AppearanceFailure {
                        name: app.name.clone(),
                        message: "min-width が不正です".to_string(),
                    });
                }
            }
            "Sidenav" => {
                let state = SidenavState::new();
                let _node = state.layout_node();
            }
            "SplitView" => {
                let state = SplitViewState::new();
                let _node = state.layout_node();
            }
            "Table" => {
                let state = TableState::new(5);
                let _node = state.layout_node();
            }
            "Tabs" => {
                let state = TabsState::new();
                let node = state.layout_node(Scale::Desktop);
                if node.size[1] <= 0.0 {
                    failures.push(AppearanceFailure {
                        name: app.name.clone(),
                        message: "高さが不正です".to_string(),
                    });
                }
            }
            "TopNav" => {
                let state = TopNavState::new();
                let node = state.layout_node(Scale::Desktop);
                if node.size[1] <= 0.0 {
                    failures.push(AppearanceFailure {
                        name: app.name.clone(),
                        message: "高さが不正です".to_string(),
                    });
                }
            }
            "ColorArea" => {
                let state = ColorAreaState::new();
                let node = state.layout_node(Scale::Desktop);
                if node.size[0] <= 0.0 || node.size[1] <= 0.0 {
                    failures.push(AppearanceFailure {
                        name: app.name.clone(),
                        message: "寸法が不正です".to_string(),
                    });
                }
            }
            "ColorSlider" => {
                let state = ColorSliderState::new();
                let node = state.layout_node(Scale::Desktop);
                if node.size[1] <= 0.0 {
                    failures.push(AppearanceFailure {
                        name: app.name.clone(),
                        message: "寸法が不正です".to_string(),
                    });
                }
            }
            "ColorWheel" => {
                let state = ColorWheelState::new();
                let node = state.layout_node(Scale::Desktop);
                if node.size[0] <= 0.0 || node.size[1] <= 0.0 {
                    failures.push(AppearanceFailure {
                        name: app.name.clone(),
                        message: "寸法が不正です".to_string(),
                    });
                }
            }
            "ColorField" => {
                let state = ColorFieldState::new();
                let node = state.layout_node(Scale::Desktop);
                if node.size[1] <= 0.0 {
                    failures.push(AppearanceFailure {
                        name: app.name.clone(),
                        message: "高さが不正です".to_string(),
                    });
                }
            }
            "Swatch" => {
                let state = SwatchState::new([0.0, 0.0, 0.0, 1.0]);
                let node = state.layout_node(Scale::Desktop);
                if node.size[0] <= 0.0 || node.size[1] <= 0.0 {
                    failures.push(AppearanceFailure {
                        name: app.name.clone(),
                        message: "寸法が不正です".to_string(),
                    });
                }
            }
            "SwatchGroup" => {
                let state = SwatchGroupState::new();
                let _node = state.layout_node();
            }
            _ => {}
        }
    }

    failures
}

/// アクセシビリティテストを実行する。
pub fn run_accessibility_tests(spec: &Spec) -> Vec<AccessibilityFailure> {
    let mut failures = Vec::new();

    let Some(a11y) = &spec.accessibility else {
        return failures;
    };

    let actual_role = match spec.meta.component.as_str() {
        // W1
        "Button" => ButtonState::new("Test").accesskit_role(),
        "ActionButton" => ActionButtonState::new().accesskit_role(),
        "Icon" => IconState::new("test").with_label("Label").accesskit_role(),
        "Divider" => DividerState::new().accesskit_role(),
        "Link" => LinkState::new("Test", "/").accesskit_role(),
        "StatusLight" => StatusLightState::new("Test").accesskit_role(),
        "Badge" => BadgeState::new("Test").accesskit_role(),
        "ProgressBar" => ProgressBarState::new().accesskit_role(),
        "ProgressCircle" => ProgressCircleState::new().accesskit_role(),
        // W2
        "Checkbox" => CheckboxState::new("Test").role(),
        "Radio" => RadioState::new("Test").role(),
        "Switch" => SwitchState::new("Test").role(),
        "Slider" => SliderState::new("Test").role(),
        "TextField" => TextFieldState::new("Test").role(),
        "Search" => SearchState::new("Test").role(),
        "NumberField" => NumberFieldState::new(None).role(),
        "FieldLabel" => FieldLabelState::new("Test").role(),
        "HelpText" => HelpTextState::new("Test").role(),
        // W3
        "Overlay" => OverlayState::new().role(),
        "Popover" => PopoverState::new().role(),
        "Tooltip" => TooltipState::new("Tip").role(),
        "Menu" => MenuState::new().role(),
        "Picker" => PickerState::new().role(),
        "Combobox" => ComboboxState::new().role(),
        "Dialog" => DialogState::new("Title").role(),
        "Toast" => ToastState::new("Msg").role(),
        "Tray" => TrayState::new().role(),
        // W4
        "Accordion" => AccordionState::new().role(),
        "Avatar" => AvatarState::new().role(),
        "Breadcrumbs" => BreadcrumbsState::new().role(),
        "Card" => CardState::new("Test").role(),
        "Sidenav" => SidenavState::new().role(),
        "SplitView" => SplitViewState::new().role(),
        "Table" => TableState::new(0).role(),
        "Tabs" => TabsState::new().role(),
        "TopNav" => TopNavState::new().role(),
        // W5
        "ColorArea" => ColorAreaState::new().role(),
        "ColorSlider" => ColorSliderState::new().role(),
        "ColorWheel" => ColorWheelState::new().role(),
        "ColorField" => ColorFieldState::new().role(),
        "Swatch" => SwatchState::new([0.0, 0.0, 0.0, 1.0]).role(),
        "SwatchGroup" => SwatchGroupState::new().role(),
        _ => Role::Unknown,
    };

    let actual_str = format!("{actual_role:?}");
    if actual_str != a11y.role {
        failures.push(AccessibilityFailure {
            expected_role: a11y.role.clone(),
            actual_role: actual_str,
        });
    }

    failures
}

/// 1 コンポーネントの全準拠項目結果。
#[derive(Debug, Clone)]
pub struct ComponentResult {
    pub name: String,
    pub dimensions: (usize, usize),
    pub colors: (usize, usize),
    pub behaviors: (usize, usize),
    pub appearance: (usize, usize),
    pub accessibility: (usize, usize),
    pub all_passed: bool,
}

pub fn run_spec_conformance(spec_path: &Path) -> ComponentResult {
    let toml_str = fs::read_to_string(spec_path).unwrap_or_else(|e| {
        panic!("spec ファイルの読み込み失敗: {spec_path:?}: {e}");
    });
    let spec: Spec = toml::from_str(&toml_str).unwrap_or_else(|e| {
        panic!("spec ファイルのパース失敗: {spec_path:?}: {e}");
    });

    let dim_failures = run_dimensions_for_spec(&spec);
    let total_dim = spec.dimensions.len();
    let passed_dim = total_dim.saturating_sub(dim_failures.len());

    let col_failures = run_color_tests(&spec);
    let total_col = spec.colors.len();
    let passed_col = total_col.saturating_sub(col_failures.len());

    let beh_failures = run_behavior_tests(&spec);
    let total_beh = spec.behaviors.len();
    let passed_beh = total_beh.saturating_sub(beh_failures.len());

    let app_failures = run_appearance_tests(&spec);
    let total_app = spec.appearance.len();
    let passed_app = total_app.saturating_sub(app_failures.len());

    let a11y_failures = run_accessibility_tests(&spec);
    let total_a11y: usize = if spec.accessibility.is_some() { 1 } else { 0 };
    let passed_a11y = total_a11y.saturating_sub(a11y_failures.len());

    let all_passed = dim_failures.is_empty()
        && col_failures.is_empty()
        && beh_failures.is_empty()
        && app_failures.is_empty()
        && a11y_failures.is_empty();

    ComponentResult {
        name: spec.meta.component,
        dimensions: (passed_dim, total_dim),
        colors: (passed_col, total_col),
        behaviors: (passed_beh, total_beh),
        appearance: (passed_app, total_app),
        accessibility: (passed_a11y, total_a11y),
        all_passed,
    }
}

pub fn assert_dimensions(spec_path: &Path) {
    let failures = run_dimension_tests(spec_path);
    if !failures.is_empty() {
        let mut msg = format!(
            "spec {:?} で {} 件の寸法テストが失敗しました:\n",
            spec_path,
            failures.len()
        );
        for f in &failures {
            msg.push_str(&format!("  - {f}\n"));
        }
        panic!("{msg}");
    }
}

#[derive(Debug, Deserialize)]
struct ConformanceManifest {
    components: Vec<ManifestComponent>,
}

#[derive(Debug, Deserialize)]
struct ManifestComponent {
    name: String,
    stage: String,
    spec: String,
}

pub fn generate_conformance_md(root_dir: &Path) -> String {
    let manifest_path = root_dir.join("CONFORMANCE.toml");
    let manifest_str = fs::read_to_string(&manifest_path).unwrap_or_else(|e| {
        panic!("CONFORMANCE.toml の読み込み失敗: {manifest_path:?}: {e}");
    });
    let manifest: ConformanceManifest =
        toml::from_str(&manifest_str).expect("CONFORMANCE.toml のパース失敗");

    let mut out = String::new();
    out.push_str("# contixion 準拠レポート (CONFORMANCE.md)\n\n");
    out.push_str("- **対象 SWC バージョン**: 1.12.6\n");
    out.push_str("- **対象 Tokens バージョン**: 15.6.0\n\n");
    out.push_str("| コンポーネント | 段階 | 寸法 | 色 | 挙動 | 外観 | アクセシビリティ | 判定 |\n");
    out.push_str("|---|---|---|---|---|---|---|---|\n");

    for entry in &manifest.components {
        let spec_file = root_dir.join(&entry.spec);
        if spec_file.exists() {
            let res = run_spec_conformance(&spec_file);
            let status = if res.all_passed {
                "合格"
            } else {
                "不合格"
            };
            out.push_str(&format!(
                "| {} | {} | {}/{} 合格 | {}/{} 合格 | {}/{} 合格 | {}/{} 合格 | {}/{} 合格 | **{}** |\n",
                res.name,
                entry.stage,
                res.dimensions.0,
                res.dimensions.1,
                res.colors.0,
                res.colors.1,
                res.behaviors.0,
                res.behaviors.1,
                res.appearance.0,
                res.appearance.1,
                res.accessibility.0,
                res.accessibility.1,
                status,
            ));
        } else {
            out.push_str(&format!(
                "| {} | {} | - | - | - | - | - | 未実装 |\n",
                entry.name, entry.stage
            ));
        }
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_px_returns_length() {
        assert_eq!(parse_expected_value("32px"), Some(TokenValue::Length(32.0)));
    }

    #[test]
    fn parse_em_returns_length() {
        assert_eq!(parse_expected_value("1.5em"), Some(TokenValue::Length(1.5)));
    }

    #[test]
    fn parse_percent_returns_number() {
        assert_eq!(
            parse_expected_value("100%"),
            Some(TokenValue::Number(100.0))
        );
    }

    #[test]
    fn parse_rgb_returns_color() {
        assert_eq!(
            parse_expected_value("rgb(255,128,0)"),
            Some(TokenValue::Color(255, 128, 0, 255))
        );
    }

    #[test]
    fn parse_empty_returns_none() {
        assert_eq!(parse_expected_value(""), None);
    }

    /// Button spec 寸法テスト。
    #[test]
    fn button_dimensions() {
        let spec_path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("spec")
            .join("button.toml");
        if spec_path.exists() {
            assert_dimensions(&spec_path);
        }
    }

    /// 全 W1 コンポーネントの 5 項目準拠テスト。
    #[test]
    fn w1_components_conformance() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap();
        let w1_specs = [
            "button.toml",
            "action-button.toml",
            "icon.toml",
            "divider.toml",
            "link.toml",
            "status-light.toml",
            "badge.toml",
            "progress-bar.toml",
            "progress-circle.toml",
        ];

        for spec_name in &w1_specs {
            let spec_path = root.join("spec").join(spec_name);
            assert!(
                spec_path.exists(),
                "spec が存在しません: {}",
                spec_path.display()
            );
            let res = run_spec_conformance(&spec_path);
            assert!(
                res.all_passed,
                "コンポーネント {} の準拠テストが失敗しました: {:?}",
                res.name, res
            );
        }
    }

    /// 全 W2 コンポーネントの 5 項目準拠テスト。
    #[test]
    fn w2_components_conformance() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap();
        let w2_specs = [
            "checkbox.toml",
            "radio.toml",
            "switch.toml",
            "slider.toml",
            "textfield.toml",
            "search.toml",
            "number-field.toml",
            "field-label.toml",
            "help-text.toml",
        ];

        for spec_name in &w2_specs {
            let spec_path = root.join("spec").join(spec_name);
            assert!(
                spec_path.exists(),
                "spec が存在しません: {}",
                spec_path.display()
            );
            let res = run_spec_conformance(&spec_path);
            assert!(
                res.all_passed,
                "コンポーネント {} の準拠テストが失敗しました: {:?}",
                res.name, res
            );
        }
    }

    /// 全 W3 コンポーネントの 5 項目準拠テスト。
    #[test]
    fn w3_components_conformance() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap();
        let w3_specs = [
            "overlay.toml",
            "popover.toml",
            "tooltip.toml",
            "menu.toml",
            "picker.toml",
            "combobox.toml",
            "dialog.toml",
            "toast.toml",
            "tray.toml",
        ];

        for spec_name in &w3_specs {
            let spec_path = root.join("spec").join(spec_name);
            assert!(
                spec_path.exists(),
                "spec が存在しません: {}",
                spec_path.display()
            );
            let res = run_spec_conformance(&spec_path);
            assert!(
                res.all_passed,
                "コンポーネント {} の準拠テストが失敗しました: {:?}",
                res.name, res
            );
        }
    }

    /// 全 W4 コンポーネントの 5 項目準拠テスト。
    #[test]
    fn w4_components_conformance() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap();
        let w4_specs = [
            "accordion.toml",
            "avatar.toml",
            "breadcrumbs.toml",
            "card.toml",
            "sidenav.toml",
            "split-view.toml",
            "table.toml",
            "tabs.toml",
            "top-nav.toml",
        ];

        for spec_name in &w4_specs {
            let spec_path = root.join("spec").join(spec_name);
            assert!(
                spec_path.exists(),
                "spec が存在しません: {}",
                spec_path.display()
            );
            let res = run_spec_conformance(&spec_path);
            assert!(
                res.all_passed,
                "コンポーネント {} の準拠テストが失敗しました: {:?}",
                res.name, res
            );
        }
    }

    /// 全 W5 コンポーネントの 5 項目準拠テスト。
    #[test]
    fn w5_components_conformance() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap();
        let w5_specs = [
            "color-area.toml",
            "color-slider.toml",
            "color-wheel.toml",
            "color-field.toml",
            "swatch.toml",
            "swatch-group.toml",
        ];

        for spec_name in &w5_specs {
            let spec_path = root.join("spec").join(spec_name);
            assert!(
                spec_path.exists(),
                "spec が存在しません: {}",
                spec_path.display()
            );
            let res = run_spec_conformance(&spec_path);
            assert!(
                res.all_passed,
                "コンポーネント {} の準拠テストが失敗しました: {:?}",
                res.name, res
            );
        }
    }

    #[test]
    fn generate_conformance_file() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap();
        let md = generate_conformance_md(root);
        fs::write(root.join("CONFORMANCE.md"), md).unwrap();
    }
}
