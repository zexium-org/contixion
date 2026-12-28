use super::*;

fn targets(view: &View, out: &mut Vec<u32>) {
    if let Some(target) = view.target {
        out.push(target);
    }
    for child in &view.children {
        targets(child, out);
    }
}

fn found(state: &CardState) -> Vec<u32> {
    let mut out = Vec::new();
    targets(&state.view(Theme::Light, Scale::Desktop), &mut out);
    out
}

#[test]
fn content_header_footer_are_targeted() {
    let mut state = CardState::new("title").with_footer_action("Open");
    state.description = Some("description".into());
    let found = found(&state);
    for part in [
        CardPart::Container,
        CardPart::Content,
        CardPart::Header,
        CardPart::Title,
        CardPart::Description,
        CardPart::Footer,
        CardPart::ActionButton,
    ] {
        assert!(found.contains(&(part as u32)), "{part:?}");
    }
}

#[test]
fn footer_is_absent_without_action() {
    let found = found(&CardState::new("title"));
    assert!(!found.contains(&(CardPart::Footer as u32)));
    assert!(!found.contains(&(CardPart::ActionButton as u32)));
}

#[test]
fn footer_action_reaches_the_button() {
    let mut state = CardState::new("title").with_footer_action("Open");
    Card.reduce(
        &mut state,
        CardAction::FooterAction(ActionButtonAction::ToggleSelected),
    );
    assert!(
        state
            .footer_action
            .as_ref()
            .is_some_and(|b| b.options.is_selected)
    );
    // ボタンがなければ何も起きない。
    let mut bare = CardState::new("title");
    Card.reduce(
        &mut bare,
        CardAction::FooterAction(ActionButtonAction::ToggleSelected),
    );
    assert!(bare.footer_action.is_none());
}

#[test]
fn preview_wraps_content_and_loading_placeholder() {
    let state = CardState::new("title");
    let view = state.view_with(
        Theme::Light,
        Scale::Desktop,
        vec![View::boxed().size(80.0, 60.0)],
    );
    let mut preview_targets = Vec::new();
    targets(&view, &mut preview_targets);
    assert!(preview_targets.contains(&(CardPart::Preview as u32)));
    // 中身がなく読み込み中でもなければ preview はない。
    assert!(!found(&state).contains(&(CardPart::Preview as u32)));
    let mut loading = CardState::new("title");
    loading.loading = true;
    assert!(found(&loading).contains(&(CardPart::Preview as u32)));
}

#[test]
fn selection_plate_shows_for_selected_or_selectable_hover() {
    let mut state = CardState::new("title").with_selectable(true);
    assert!(!found(&state).contains(&(CardPart::Selection as u32)));
    state.hovered = true;
    assert!(found(&state).contains(&(CardPart::Selection as u32)));
    // 選択中は selectable でなくても板で示す。
    let mut selected = CardState::new("title");
    selected.selected = true;
    assert!(found(&selected).contains(&(CardPart::Selection as u32)));
    // 選択できないカードのホバーでは出さない。
    let mut plain = CardState::new("title");
    plain.hovered = true;
    assert!(!found(&plain).contains(&(CardPart::Selection as u32)));
}

#[test]
fn focus_indicator_is_the_container_border() {
    let mut state = CardState::new("title");
    state.focused = true;
    let view = state.view(Theme::Light, Scale::Desktop);
    assert!((view.layout.border[0] - 2.0).abs() < 0.01);
    assert_eq!(
        view.paint.border_color,
        view::token_color("focus-indicator-color", Theme::Light, Scale::Desktop)
    );
    // 独立した focus-indicator ノードは持たない。
    assert!(!found(&state).contains(&(CardPart::FocusIndicator as u32)));
}

#[test]
#[allow(deprecated)]
fn subtitle_alias_reads_and_writes_description() {
    let mut state = CardState::new("title").with_subtitle("old");
    assert_eq!(state.description.as_deref(), Some("old"));
    assert_eq!(state.subtitle(), Some("old"));
    state.set_subtitle(None);
    assert!(state.description.is_none());
}
