use super::*;

fn fixture() -> BreadcrumbsState {
    let mut state = BreadcrumbsState::new().with_truncated(true);
    state.items = ["Home", "Projects", "Current"]
        .into_iter()
        .map(BreadcrumbItem::new)
        .collect();
    state
}

fn act(state: &mut BreadcrumbsState, action: BreadcrumbsAction) {
    let _ = Breadcrumbs.reduce(state, action);
}

#[test]
fn truncated_menu_toggles_and_dismisses() {
    let mut state = fixture();
    assert_eq!(state.aria_haspopup(), "menu");
    act(&mut state, BreadcrumbsAction::ToggleTruncatedMenu);
    assert!(state.is_open && state.aria_expanded());
    act(&mut state, BreadcrumbsAction::DismissTruncatedMenu);
    assert!(!state.is_open);
    act(&mut state, BreadcrumbsAction::ToggleTruncatedMenu);
    act(&mut state, BreadcrumbsAction::Select(0));
    assert!(!state.is_open);
    assert_eq!(state.selected_index, Some(0));
}

#[test]
fn not_truncated_ignores_toggle() {
    let mut state = fixture().with_truncated(false);
    act(&mut state, BreadcrumbsAction::ToggleTruncatedMenu);
    assert!(!state.is_open);
}

#[test]
fn truncated_menu_holds_hidden_items() {
    let menu = fixture().truncated_menu();
    let labels: Vec<&str> = menu.items.iter().map(|item| item.label.as_str()).collect();
    assert_eq!(labels, ["Home", "Projects"]);
}

fn measure(run: &crate::view::TextRun) -> [f32; 2] {
    [
        crate::num::usize_f32(run.text.chars().count()) * run.size * 0.5,
        run.size,
    ]
}

fn texts(view: &View, out: &mut Vec<String>) {
    if let Some(text) = &view.text {
        out.push(text.text.clone());
    }
    for child in &view.children {
        texts(child, out);
    }
}

#[test]
fn fit_wide_does_not_truncate() {
    let mut state = fixture();
    state.fit(Scale::Desktop, &measure, 10_000.0);
    assert!(!state.options.is_truncated);
    assert_eq!(state.hidden_count, 0);
    assert!(state.truncated_menu().items.is_empty());
    act(&mut state, BreadcrumbsAction::ToggleTruncatedMenu);
    assert!(!state.is_open);
}

#[test]
fn fit_narrow_truncates_to_last_and_menu_holds_rest() {
    let mut state = fixture().with_truncated(false);
    state.fit(Scale::Desktop, &measure, 120.0);
    assert!(state.options.is_truncated);
    assert_eq!(state.hidden_count, 2);
    let labels: Vec<String> = state
        .truncated_menu()
        .items
        .iter()
        .map(|item| item.label.clone())
        .collect();
    assert_eq!(labels, ["Home", "Projects"]);
    let mut drawn = Vec::new();
    texts(&state.view(Theme::Light, Scale::Desktop), &mut drawn);
    assert_eq!(drawn, ["Current"]);
    act(&mut state, BreadcrumbsAction::ToggleTruncatedMenu);
    assert!(state.is_open);
}

#[test]
fn fit_medium_keeps_trailing_items_that_fit() {
    let mut state = fixture().with_truncated(false);
    // 全部は収まらないが、末尾 2 件 + 省略記号は収まる幅。
    state.fit(Scale::Desktop, &measure, 180.0);
    assert_eq!(state.hidden_count, 1);
    let mut drawn = Vec::new();
    texts(
        &state.view_with(Theme::Light, Scale::Desktop, &measure, 180.0),
        &mut drawn,
    );
    assert_eq!(drawn, ["Projects", "Current"]);
}
