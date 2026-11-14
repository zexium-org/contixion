//! 外観テスト。
//!
//! 仕様表の外観行ごとに、コンポーネントの標準内容を `View` へ展開し、CPU レイアウトの結果を検証する。
//!
//! 検証内容:
//! 1. 未登録のコンポーネントは失敗とする。
//! 2. `min_nodes` が 1 以上である。
//! 3. Light / Dark の両方で、全ノードがウィジェットの矩形と交差し、全テキストが矩形内に収まる。
//! 4. Light / Dark の両方で、描画されるノード (塗り・枠・テキスト) が 1 個以上ある。
//! 5. Light / Dark の両方で、ウィジェットのノード数が `min_nodes` 以上である。
//! 6. Light / Dark の両方で、`texts` の各文字列が描画テキストに含まれる。同一文字列は個数で照合する。

use contixion_layout::compute;
use contixion_tokens::{Scale, Theme};
use contixion_widgets::accordion::{AccordionItem, AccordionState};
use contixion_widgets::breadcrumbs::{BreadcrumbItem, BreadcrumbsState};
use contixion_widgets::menu::{MenuItemData, MenuState};
use contixion_widgets::sidenav::{SidenavItem, SidenavState};
use contixion_widgets::swatch_group::{SwatchGroupItem, SwatchGroupState};
use contixion_widgets::tabs::{TabItem, TabsState};
use contixion_widgets::top_nav::{TopNavItem, TopNavState};
use contixion_widgets::{
    ActionButtonState, AvatarState, BadgeState, BadgeVariant, ButtonState, ButtonTreatment,
    ButtonVariant, CardState, CheckboxState, ColorAreaState, ColorFieldState, ColorSliderState,
    ColorWheelState, ComboboxState, DialogState, DividerState, FieldLabelState, HelpTextState,
    IconState, LinkState, NumberFieldState, OverlayState, PickerState, PopoverState,
    ProgressBarState, ProgressCircleState, RadioState, SearchState, Size, SliderState,
    SplitViewState, StatusLightState, StatusLightVariant, SwatchState, SwitchState, TableState,
    TextFieldState, TextRun, ToastState, TooltipState, TrayState, View,
};

use crate::{AppearanceFailure, AppearanceTest, Spec};

const VIEWPORT: [f32; 2] = [800.0, 600.0];

/// 文字の寸法を決定的に求める。幅は全角を 1.0 em、その他を 0.55 em とし、高さは 1.3 em とする。
fn measure(run: &TextRun) -> [f32; 2] {
    let width: f32 = run
        .text
        .chars()
        .map(|c| if (c as u32) >= 0x2E80 { 1.0 } else { 0.55 })
        .sum();
    [width * run.size, run.size * 1.3]
}

fn parse_size(s: &str) -> Size {
    match s {
        "s" => Size::S,
        "l" => Size::L,
        "xl" => Size::XL,
        _ => Size::M,
    }
}

fn label(text: &str) -> View {
    View::text(text, 14.0, 400.0, [0.2, 0.2, 0.2, 1.0])
}

/// 仕様表の外観行に対応する標準内容。未登録のコンポーネントは `None`。
pub fn sample(component: &str, app: &AppearanceTest, theme: Theme) -> Option<View> {
    let s = Scale::Desktop;
    let size = parse_size(&app.size);
    let view = match component {
        "Accordion" => {
            let mut v = AccordionState::new();
            for (title, content) in [("Section A", "Content A"), ("Section B", "Content B")] {
                v.items.push(AccordionItem {
                    title: title.into(),
                    content: content.into(),
                });
            }
            v.open_indexes = vec![0];
            v.size = size;
            v.view(theme, s)
        }
        "ActionButton" => {
            let mut v = ActionButtonState::new().with_label("Action");
            v.size = size;
            v.view(theme, s)
        }
        "Avatar" => {
            let mut v = AvatarState::new();
            v.alt_text = "Avatar".into();
            v.view(theme, s)
        }
        "Badge" => {
            let variant = if app.variant == "positive" {
                BadgeVariant::Positive
            } else {
                BadgeVariant::Neutral
            };
            BadgeState::new("Badge")
                .with_variant(variant)
                .with_size(size)
                .view(theme, s)
        }
        "Breadcrumbs" => {
            let mut v = BreadcrumbsState::new();
            for name in ["Home", "Projects", "Current"] {
                v.items.push(BreadcrumbItem {
                    label: name.into(),
                    href: None,
                });
            }
            v.view(theme, s)
        }
        "Button" => {
            let mut v = ButtonState::new("Button");
            v.size = size;
            if app.variant == "secondary" {
                v.variant = ButtonVariant::Secondary;
            }
            if app.treatment == "outline" {
                v.treatment = ButtonTreatment::Outline;
            }
            v.view(theme, s)
        }
        "Card" => {
            let mut v = CardState::new("Card title");
            v.subtitle = Some("Subtitle".into());
            v.view(theme, s)
        }
        "Checkbox" => {
            let mut v = CheckboxState::new("Checkbox");
            v.size = size;
            v.view(theme, s)
        }
        "ColorArea" => {
            let mut v = ColorAreaState::new();
            v.x = 0.6;
            v.y = 0.4;
            v.view(theme, s)
        }
        "ColorField" => {
            let mut v = ColorFieldState::new();
            v.value = "#3366ff".into();
            v.view(theme, s)
        }
        "ColorSlider" => {
            let mut v = ColorSliderState::new();
            v.value = 0.3;
            v.view(theme, s)
        }
        "ColorWheel" => {
            let mut v = ColorWheelState::new();
            v.hue = 120.0;
            v.view(theme, s)
        }
        "Combobox" => {
            let mut v = ComboboxState::new();
            v.size = size;
            v.value = "Combobox".into();
            v.view(theme, s)
        }
        "Dialog" => {
            let mut v = DialogState::new("Dialog title");
            v.open = true;
            v.dismissable = true;
            v.view_with(theme, s, vec![label("Dialog body")])
        }
        "Divider" => DividerState::new().with_size(size).view(theme, s),
        "FieldLabel" => {
            let mut v = FieldLabelState::new("Label");
            v.size = size;
            v.required = true;
            v.view(theme, s)
        }
        "HelpText" => {
            let mut v = HelpTextState::new("Help text");
            v.size = size;
            v.view(theme, s)
        }
        "Icon" => IconState::new("test").with_size(size).view(theme, s),
        "Link" => LinkState::new("Link", "https://example.invalid").view(theme, s),
        "Menu" => {
            let mut v = MenuState::new();
            for (i, name) in ["Cut", "Copy", "Paste"].into_iter().enumerate() {
                v.items.push(MenuItemData {
                    label: name.into(),
                    disabled: false,
                    selected: i == 1,
                });
            }
            v.view(theme, s)
        }
        "NumberField" => {
            let mut v = NumberFieldState::new(Some(12.0));
            v.size = size;
            v.view(theme, s)
        }
        "Overlay" => {
            let mut v = OverlayState::new();
            v.open = true;
            v.view(theme, s)
        }
        "Picker" => {
            let mut v = PickerState::new();
            v.size = size;
            v.selected_value = Some("Option".into());
            v.view(theme, s)
        }
        "Popover" => {
            let mut v = PopoverState::new();
            v.open = true;
            v.view_with(theme, s, vec![label("Popover content")])
        }
        "ProgressBar" => {
            let mut v = ProgressBarState::new().with_value(0.6);
            v.size = size;
            v.label = Some("Loading".into());
            v.show_value_label = true;
            v.view(theme, s)
        }
        "ProgressCircle" => {
            let mut v = ProgressCircleState::new().with_value(0.6);
            v.size = size;
            v.view(theme, s)
        }
        "Radio" => {
            let mut v = RadioState::new("Radio");
            v.size = size;
            v.view(theme, s)
        }
        "Search" => {
            let mut v = SearchState::new("");
            v.size = size;
            v.placeholder = "Search".into();
            v.view(theme, s)
        }
        "Sidenav" => {
            let mut v = SidenavState::new();
            for (name, value) in [("Item 1", "1"), ("Item 2", "2"), ("Item 3", "3")] {
                v.items.push(SidenavItem {
                    label: name.into(),
                    value: value.into(),
                });
            }
            v.selected_index = Some(0);
            v.view(theme, s)
        }
        "Slider" => {
            let mut v = SliderState::new("Slider");
            v.size = size;
            v.value = 40.0;
            v.view(theme, s)
        }
        "SplitView" => {
            SplitViewState::new().view_with(theme, s, vec![label("Pane 1"), label("Pane 2")])
        }
        "StatusLight" => {
            let variant = if app.variant == "positive" {
                StatusLightVariant::Positive
            } else {
                StatusLightVariant::Neutral
            };
            StatusLightState::new("Status")
                .with_variant(variant)
                .with_size(size)
                .view(theme, s)
        }
        "Swatch" => {
            let mut v = SwatchState::new([0.2, 0.4, 1.0, 1.0]);
            v.size = size;
            v.view(theme, s)
        }
        "SwatchGroup" => {
            let mut v = SwatchGroupState::new();
            for (value, color) in [
                ("a", [1.0, 0.2, 0.2, 1.0]),
                ("b", [0.2, 0.8, 0.3, 1.0]),
                ("c", [0.2, 0.4, 1.0, 1.0]),
            ] {
                v.items.push(SwatchGroupItem {
                    value: value.into(),
                    color,
                });
            }
            v.selected = Some("a".into());
            v.size = size;
            v.view(theme, s)
        }
        "Switch" => {
            let mut v = SwitchState::new("Switch");
            v.size = size;
            v.view(theme, s)
        }
        "Table" => {
            let mut v = TableState::new(3);
            v.selected_rows = vec![1];
            let header = ["Name".to_string(), "Type".to_string()];
            let cells: Vec<Vec<String>> = (1..=3)
                .map(|r| vec![format!("Item {r}"), "Value".to_string()])
                .collect();
            v.view_with(theme, s, &header, &cells)
        }
        "Tabs" => {
            let mut v = TabsState::new();
            for name in ["Tab 1", "Tab 2", "Tab 3"] {
                v.items.push(TabItem {
                    label: name.into(),
                    disabled: false,
                });
            }
            v.selected_index = 0;
            v.view(theme, s)
        }
        "TextField" => {
            let mut v = TextFieldState::new("");
            v.size = size;
            v.placeholder = "Placeholder".into();
            v.view(theme, s)
        }
        "Toast" => {
            let mut v = ToastState::new("Toast message");
            v.open = true;
            v.view(theme, s)
        }
        "Tooltip" => {
            let mut v = TooltipState::new("Tooltip");
            v.open = true;
            v.view(theme, s)
        }
        "TopNav" => {
            let mut v = TopNavState::new();
            for name in ["Home", "Docs", "Blog"] {
                v.items.push(TopNavItem {
                    label: name.into(),
                    href: None,
                });
            }
            v.selected_index = Some(0);
            v.view(theme, s)
        }
        "Tray" => {
            let mut v = TrayState::new();
            v.open = true;
            v.view_with(theme, s, vec![label("Tray content")])
        }
        _ => return None,
    };
    Some(view)
}

struct Analysis {
    nodes: usize,
    texts: Vec<String>,
    problems: Vec<String>,
}

fn analyze(view: &View) -> Analysis {
    let mut problems = Vec::new();
    let (tree, placed, widget) = match view.build(&measure) {
        Ok(built) => built,
        Err(e) => {
            return Analysis {
                nodes: 0,
                texts: Vec::new(),
                problems: vec![format!("ツリー構築に失敗: {e}")],
            };
        }
    };
    let layout = compute(&tree, VIEWPORT);
    let root = layout.rects[tree.index(widget)];
    if root.width <= 0.0 || root.height <= 0.0 {
        problems.push(format!(
            "ウィジェットの寸法が 0: {}x{}",
            root.width, root.height
        ));
    }
    let tol = 0.5;
    for (i, r) in layout.rects.iter().enumerate().skip(1) {
        let inside = r.x + r.width > root.x - tol
            && r.x < root.x + root.width + tol
            && r.y + r.height > root.y - tol
            && r.y < root.y + root.height + tol;
        if !inside {
            problems.push(format!("ノード {i} がウィジェットの外にある"));
        }
    }
    for p in &placed {
        let r = layout.rects[tree.index(p.node)];
        let contained = r.x >= root.x - tol
            && r.y >= root.y - tol
            && r.x + r.width <= root.x + root.width + tol
            && r.y + r.height <= root.y + root.height + tol;
        if !contained {
            problems.push(format!(
                "テキスト {:?} がウィジェットの矩形からはみ出す",
                p.run.text
            ));
        }
    }
    let painted = placed.len()
        + (1..tree.nodes.len())
            .filter(|&i| {
                let p = &tree.paints[i];
                p.fill[3] > 0.0 || (p.border_color[3] > 0.0 && tree.nodes[i].border[0] > 0.0)
            })
            .count();
    if painted == 0 {
        problems.push("描画されるノードがない".to_string());
    }
    Analysis {
        nodes: tree.nodes.len() - 1,
        texts: placed.iter().map(|p| p.run.text.to_string()).collect(),
        problems,
    }
}

fn structure_problems(app: &AppearanceTest, analysis: &Analysis) -> Vec<String> {
    let mut problems = Vec::new();
    if analysis.nodes < app.min_nodes {
        problems.push(format!(
            "ノード数が不足: min_nodes={} 実際={}",
            app.min_nodes, analysis.nodes
        ));
    }
    let mut remaining = analysis.texts.clone();
    for expected in &app.texts {
        match remaining.iter().position(|t| t == expected) {
            Some(i) => {
                remaining.swap_remove(i);
            }
            None => problems.push(format!("テキスト {expected:?} が描画されない")),
        }
    }
    problems
}

/// 外観テストを実行する。
pub fn run_appearance_tests(spec: &Spec) -> Vec<AppearanceFailure> {
    let mut failures = Vec::new();
    for app in &spec.appearance {
        let fail = |failures: &mut Vec<AppearanceFailure>, message: String| {
            failures.push(AppearanceFailure {
                name: app.name.clone(),
                message,
            });
        };
        let max_diff = app.max_diff.unwrap_or(0.001);
        if max_diff > 0.001 {
            fail(
                &mut failures,
                format!("差分許容上限は 0.1% 以下でなければなりません: {max_diff}"),
            );
            continue;
        }
        if app.min_nodes == 0 {
            fail(&mut failures, "min_nodes は 1 以上を指定する".to_string());
            continue;
        }
        let component = spec.meta.component.as_str();
        for (name, theme) in [("light", Theme::Light), ("dark", Theme::Dark)] {
            let Some(view) = sample(component, app, theme) else {
                fail(
                    &mut failures,
                    format!("外観の標準内容が未登録です: {component}"),
                );
                break;
            };
            let analysis = analyze(&view);
            let structure = structure_problems(app, &analysis);
            for problem in analysis.problems.into_iter().chain(structure) {
                fail(&mut failures, format!("[{name}] {problem}"));
            }
        }
    }
    failures
}
