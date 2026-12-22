//! scene 比較 (SD4) の対象部品: 要求 (部品, size, state) から `View` を構築し、recipe の part を `View::target` の tag へ写す。
//!
//! 対象は、tag の意味が recipe の part と一致する部品に限る。`options` は SDD の既定値とする。

use contixion_core::Reducer as _;
use contixion_design_data::components::{
    ActionBarPart, ActionButtonPart, ActionButtonSize, AvatarGroupPart, BadgePart, BodyPart,
    ButtonPart, CloseButtonPart, CodePart, ColorHandlePart, ColorLoupePart, DividerPart,
    HeadingPart, InFieldButtonPart, InFieldProgressCirclePart, InLineAlertPart, LinkPart,
    MeterPart, ProgressBarPart, ProgressCirclePart, StatusLightPart, SwatchPart, TitlePart,
};
use contixion_widgets::tokens::{Scale, Theme};
use contixion_widgets::{
    ActionBarState, ActionButtonState, ActionGroupState, AvatarGroupSize, AvatarGroupState,
    BadgeState, BodySize, BodyState, ButtonState, ButtonVariant, CloseButtonState, CodeSize,
    CodeState, ColorHandle, ColorHandleAction, ColorHandleState, ColorLoupeState, DividerState,
    HeadingSize, HeadingState, InFieldProgressCircleState, InfieldButtonState, InlineAlertState,
    LinkState, MeterState, ProgressBarState, ProgressCircleState, SelectionMode, Size,
    StatusLightState, SwatchState, TitleSize, TitleState, View,
};

const LABEL: &str = "Label";
const HREF: &str = "#";
const SWATCH_COLOR: [f32; 4] = [0.2, 0.4, 1.0, 1.0];

/// 比較対象の部品名 (SDD の宣言名)。
pub const COMPARED: [&str; 22] = [
    "action-bar",
    "action-button",
    "avatar-group",
    "badge",
    "body",
    "button",
    "close-button",
    "code",
    "color-handle",
    "color-loupe",
    "divider",
    "heading",
    "in-field-button",
    "in-field-progress-circle",
    "in-line-alert",
    "link",
    "meter",
    "progress-bar",
    "progress-circle",
    "status-light",
    "swatch",
    "title",
];

/// 要求の `states` が表す操作状態。
#[derive(Clone, Copy, Default)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "4つの独立したUI操作状態フラグをまとめて保持するため"
)]
struct Flags {
    hovered: bool,
    focused: bool,
    active: bool,
    disabled: bool,
}

impl Flags {
    fn parse(states: &[String]) -> Result<Self, String> {
        states.iter().try_fold(Self::default(), |mut flags, state| {
            match state.as_str() {
                "hover" => flags.hovered = true,
                "keyboard-focus" => flags.focused = true,
                "down" => flags.active = true,
                "disabled" => flags.disabled = true,
                other => return Err(format!("未対応の state: {other}")),
            }
            Ok(flags)
        })
    }
}

fn size_of(size: &str) -> Result<Size, String> {
    match size {
        "s" => Ok(Size::S),
        "m" => Ok(Size::M),
        "l" => Ok(Size::L),
        "xl" => Ok(Size::XL),
        other => Err(format!("size {other} は Size にない")),
    }
}

/// 要求から `View` を構築する。構築できない理由は `Err`。
pub fn component_view(
    component: &str,
    size: &str,
    states: &[String],
    theme: Theme,
    scale: Scale,
) -> Result<View, String> {
    let flags = Flags::parse(states)?;
    match component {
        "button" | "action-button" | "close-button" | "swatch" | "in-field-button" | "link"
        | "color-handle" => control_view(component, size, flags, theme, scale),
        "body" | "code" | "heading" | "title" => text_view(component, size, theme, scale),
        _ => static_view(component, size, flags, theme, scale),
    }
}

/// 操作状態を持つ部品。
fn control_view(
    component: &str,
    size: &str,
    flags: Flags,
    theme: Theme,
    scale: Scale,
) -> Result<View, String> {
    match component {
        "button" => {
            let mut state = ButtonState::new(LABEL);
            state.variant = ButtonVariant::Primary;
            state.size = size_of(size)?.into();
            state.hovered = flags.hovered;
            state.focused = flags.focused;
            state.active = flags.active;
            state.options.is_disabled = flags.disabled;
            Ok(state.view(theme, scale))
        }
        "action-button" => {
            let mut state = ActionButtonState::new().with_label(LABEL);
            state.options.size = if size == "xs" {
                ActionButtonSize::Xs
            } else {
                size_of(size)?.into()
            };
            state.hovered = flags.hovered;
            state.focused = flags.focused;
            state.active = flags.active;
            state.options.is_disabled = flags.disabled;
            Ok(state.view(theme, scale))
        }
        "close-button" => {
            let mut state = CloseButtonState::new();
            state.options.size = size_of(size)?.into();
            state.hovered = flags.hovered;
            state.focused = flags.focused;
            state.active = flags.active;
            state.options.is_disabled = flags.disabled;
            Ok(state.view(theme, scale))
        }
        "color-handle" => {
            let _ = size_of(size)?;
            let mut state = ColorHandleState::new(SWATCH_COLOR);
            let _ = ColorHandle.reduce(&mut state, ColorHandleAction::SetDisabled(flags.disabled));
            let _ = ColorHandle.reduce(&mut state, ColorHandleAction::SetFocused(flags.focused));
            Ok(state.view(theme, scale))
        }
        "swatch" => {
            let mut state = SwatchState::new(SWATCH_COLOR);
            state.options.size = size_of(size)?.into();
            state.options.is_disabled = flags.disabled;
            Ok(state.view(theme, scale))
        }
        "in-field-button" => {
            let mut state = InfieldButtonState::picker()
                .with_size(size_of(size)?)
                .with_disabled(flags.disabled);
            state.hovered = flags.hovered;
            state.focused = flags.focused;
            state.active = flags.active;
            Ok(state.field_view(theme, scale))
        }
        "link" => {
            let mut state = LinkState::new(LABEL, HREF).with_disabled(flags.disabled);
            state.hovered = flags.hovered;
            state.focused = flags.focused;
            state.active = flags.active;
            Ok(state.view(theme, scale))
        }
        other => Err(format!("比較対象外の部品: {other}")),
    }
}

/// 専用の size 列挙を持つ文字部品。
fn text_view(component: &str, size: &str, theme: Theme, scale: Scale) -> Result<View, String> {
    match component {
        "body" => {
            let body_size = match size {
                "xxs" => BodySize::Xxs,
                "xs" => BodySize::Xs,
                "s" => BodySize::S,
                "m" => BodySize::M,
                "l" => BodySize::L,
                "xl" => BodySize::Xl,
                "xxl" => BodySize::Xxl,
                "xxxl" => BodySize::Xxxl,
                other => return Err(format!("size {other} は BodySize にない")),
            };
            Ok(BodyState::new(LABEL)
                .with_size(body_size)
                .view(theme, scale))
        }
        "code" => {
            let code_size = match size {
                "xs" => CodeSize::Xs,
                "s" => CodeSize::S,
                "m" => CodeSize::M,
                "l" => CodeSize::L,
                "xl" => CodeSize::Xl,
                other => return Err(format!("size {other} は CodeSize にない")),
            };
            Ok(CodeState::new(LABEL)
                .with_size(code_size)
                .view(theme, scale))
        }
        "heading" => {
            let heading_size = match size {
                "xxs" => HeadingSize::Xxs,
                "xs" => HeadingSize::Xs,
                "s" => HeadingSize::S,
                "m" => HeadingSize::M,
                "l" => HeadingSize::L,
                "xl" => HeadingSize::Xl,
                "xxl" => HeadingSize::Xxl,
                "xxxl" => HeadingSize::Xxxl,
                "xxxxl" => HeadingSize::Xxxxl,
                other => return Err(format!("size {other} は HeadingSize にない")),
            };
            Ok(HeadingState::new(LABEL)
                .with_size(heading_size)
                .view(theme, scale))
        }
        "title" => {
            let title_size = match size {
                "xs" => TitleSize::Xs,
                "s" => TitleSize::S,
                "m" => TitleSize::M,
                "l" => TitleSize::L,
                "xl" => TitleSize::Xl,
                "xxl" => TitleSize::Xxl,
                "xxxl" => TitleSize::Xxxl,
                other => return Err(format!("size {other} は TitleSize にない")),
            };
            Ok(TitleState::new(LABEL)
                .with_size(title_size)
                .view(theme, scale))
        }
        other => Err(format!("比較対象外の部品: {other}")),
    }
}

/// 操作状態のうち `disabled` だけを反映する、または状態を持たない部品。
fn static_view(
    component: &str,
    size: &str,
    flags: Flags,
    theme: Theme,
    scale: Scale,
) -> Result<View, String> {
    match component {
        "badge" => Ok(BadgeState::new(LABEL)
            .with_size(size_of(size)?)
            .view(theme, scale)),
        "color-loupe" => {
            let _ = size_of(size)?;
            Ok(ColorLoupeState::new(SWATCH_COLOR)
                .with_open(true)
                .view(theme, scale))
        }
        "divider" => Ok(DividerState::new()
            .with_size(size_of(size)?)
            .view(theme, scale)),
        "in-field-progress-circle" => {
            Ok(InFieldProgressCircleState::new(size_of(size)?).view(theme, scale))
        }
        "in-line-alert" => {
            let _ = size_of(size)?;
            Ok(InlineAlertState::new(LABEL).view(theme, scale))
        }
        "meter" => Ok(MeterState::new()
            .with_label(LABEL)
            .with_size(size_of(size)?)
            .view(theme, scale)),
        "progress-bar" => Ok(ProgressBarState::new()
            .with_label(LABEL)
            .with_size(size_of(size)?)
            .view(theme, scale)),
        "progress-circle" => Ok(ProgressCircleState::new()
            .with_size(size_of(size)?)
            .view(theme, scale)),
        "action-bar" => {
            let _ = size_of(size)?;
            let mut actions = ActionGroupState::new(SelectionMode::None).with_quiet(true);
            actions.items = (0..3)
                .map(|_| ActionButtonState::new().with_label(LABEL))
                .collect();
            let mut state = ActionBarState::new();
            state.open = true;
            state.count = 2;
            Ok(state.view_with(theme, scale, actions.view(theme, scale)))
        }
        "avatar-group" => {
            let group_size = match size {
                "50" => AvatarGroupSize::N50,
                "75" => AvatarGroupSize::N75,
                "100" | "m" => AvatarGroupSize::N100,
                "200" => AvatarGroupSize::N200,
                "300" => AvatarGroupSize::N300,
                "400" => AvatarGroupSize::N400,
                "500" => AvatarGroupSize::N500,
                other => return Err(format!("size {other} は AvatarGroupSize にない")),
            };
            Ok(AvatarGroupState::new()
                .with_size(group_size)
                .with_label(LABEL)
                .with_avatar("A")
                .with_avatar("A")
                .with_avatar("A")
                .with_avatar("A")
                .view(theme, scale))
        }
        "status-light" => Ok(StatusLightState::new(LABEL)
            .with_size(size_of(size)?)
            .with_disabled(flags.disabled)
            .view(theme, scale)),
        other => Err(format!("比較対象外の部品: {other}")),
    }
}

/// recipe の part 名に対応する `View::target` の tag。tag を持たない part は `None`。
pub fn part_tag(component: &str, part: &str) -> Option<u32> {
    Some(match (component, part) {
        ("action-bar", "container") => ActionBarPart::Container as u32,
        ("action-bar", "content") => ActionBarPart::Content as u32,
        ("action-bar", "close-button") => ActionBarPart::CloseButton as u32,
        ("action-bar", "item-counter") => ActionBarPart::ItemCounter as u32,
        ("action-bar", "action-group") => ActionBarPart::ActionGroup as u32,
        ("avatar-group", "container") => AvatarGroupPart::Container as u32,
        ("avatar-group", "avatars") => AvatarGroupPart::Avatars as u32,
        ("avatar-group", "label") => AvatarGroupPart::Label as u32,
        ("button", "icon") => ButtonPart::Icon as u32,
        ("button", "label") => ButtonPart::Label as u32,
        ("action-button", "icon") => ActionButtonPart::Icon as u32,
        ("action-button", "label") => ActionButtonPart::Label as u32,
        ("badge", "container") => BadgePart::Container as u32,
        ("badge", "icon") => BadgePart::Icon as u32,
        ("badge", "label") => BadgePart::Label as u32,
        ("body", "text") => BodyPart::Text as u32,
        ("close-button", "container") => CloseButtonPart::Container as u32,
        ("close-button", "icon") => CloseButtonPart::Icon as u32,
        ("code", "text") => CodePart::Text as u32,
        ("color-handle", "container") => ColorHandlePart::Container as u32,
        ("color-loupe", "container") => ColorLoupePart::Container as u32,
        ("color-loupe", "fill") => ColorLoupePart::Fill as u32,
        ("divider", "line") => DividerPart::Line as u32,
        ("heading", "text") => HeadingPart::Text as u32,
        ("in-field-button", "container") => InFieldButtonPart::Container as u32,
        ("in-field-button", "icon") => InFieldButtonPart::Icon as u32,
        ("in-field-progress-circle", "track") => InFieldProgressCirclePart::Track as u32,
        ("in-line-alert", "container") => InLineAlertPart::Container as u32,
        ("in-line-alert", "description") => InLineAlertPart::Description as u32,
        ("in-line-alert", "title") => InLineAlertPart::Title as u32,
        ("link", "text") => LinkPart::Text as u32,
        ("meter", "container") => MeterPart::Container as u32,
        ("meter", "header") => MeterPart::Header as u32,
        ("meter", "label") => MeterPart::Label as u32,
        ("meter", "value") => MeterPart::Value as u32,
        ("meter", "track") => MeterPart::Track as u32,
        ("progress-bar", "label") => ProgressBarPart::Label as u32,
        ("progress-bar", "value") => ProgressBarPart::Value as u32,
        ("progress-bar", "track") => ProgressBarPart::Track as u32,
        ("progress-circle", "track") => ProgressCirclePart::Track as u32,
        ("status-light", "container") => StatusLightPart::Container as u32,
        ("status-light", "dot") => StatusLightPart::Dot as u32,
        ("status-light", "label") => StatusLightPart::Label as u32,
        ("swatch", "container") => SwatchPart::Container as u32,
        ("title", "text") => TitlePart::Text as u32,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_compared_component_builds_in_every_mode() {
        for component in COMPARED {
            for theme in [Theme::Light, Theme::Dark] {
                for scale in [Scale::Desktop, Scale::Mobile] {
                    assert!(component_view(component, "m", &[], theme, scale).is_ok());
                }
            }
        }
    }

    #[test]
    fn unknown_state_is_rejected() {
        let states = ["pressed".to_owned()];
        assert!(component_view("button", "m", &states, Theme::Light, Scale::Desktop).is_err());
    }

    #[test]
    fn tags_are_unique_within_a_component() {
        let parts = [
            "action-group",
            "avatars",
            "close-button",
            "container",
            "content",
            "item-counter",
            "description",
            "dot",
            "fill",
            "header",
            "icon",
            "label",
            "line",
            "text",
            "title",
            "track",
            "value",
        ];
        for component in COMPARED {
            let tags: Vec<u32> = parts
                .iter()
                .filter_map(|part| part_tag(component, part))
                .collect();
            let mut unique = tags.clone();
            unique.sort_unstable();
            unique.dedup();
            assert_eq!(tags.len(), unique.len(), "{component}");
        }
    }
}
