//! scene 比較 (SD4) の対象部品: 要求 (部品, size, state) から `View` を構築し、recipe の part を `View::target` の tag へ写す。
//!
//! 対象は、tag の意味が recipe の part と一致する部品に限る。`options` は SDD の既定値とする。

use contixion_design_data::components::{
    ActionButtonPart, ActionButtonSize, BadgePart, ButtonPart, CloseButtonPart, DividerPart,
    InFieldButtonPart, LinkPart, MeterPart, ProgressBarPart, ProgressCirclePart, StatusLightPart,
    SwatchPart,
};
use contixion_widgets::tokens::{Scale, Theme};
use contixion_widgets::{
    ActionButtonState, BadgeState, ButtonState, ButtonVariant, CloseButtonState, DividerState,
    InfieldButtonState, LinkState, MeterState, ProgressBarState, ProgressCircleState, Size,
    StatusLightState, SwatchState, View,
};

const LABEL: &str = "Label";
const HREF: &str = "#";
const SWATCH_COLOR: [f32; 4] = [0.2, 0.4, 1.0, 1.0];

/// 比較対象の部品名 (SDD の宣言名)。
pub const COMPARED: [&str; 12] = [
    "action-button",
    "badge",
    "button",
    "close-button",
    "divider",
    "in-field-button",
    "link",
    "meter",
    "progress-bar",
    "progress-circle",
    "status-light",
    "swatch",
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
        "badge" => Ok(BadgeState::new(LABEL)
            .with_size(size_of(size)?)
            .view(theme, scale)),
        "close-button" => {
            let mut state = CloseButtonState::new();
            state.options.size = size_of(size)?.into();
            state.hovered = flags.hovered;
            state.focused = flags.focused;
            state.active = flags.active;
            state.options.is_disabled = flags.disabled;
            Ok(state.view(theme, scale))
        }
        "divider" => Ok(DividerState::new()
            .with_size(size_of(size)?)
            .view(theme, scale)),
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
        ("button", "icon") => ButtonPart::Icon as u32,
        ("button", "label") => ButtonPart::Label as u32,
        ("action-button", "icon") => ActionButtonPart::Icon as u32,
        ("action-button", "label") => ActionButtonPart::Label as u32,
        ("badge", "container") => BadgePart::Container as u32,
        ("badge", "icon") => BadgePart::Icon as u32,
        ("badge", "label") => BadgePart::Label as u32,
        ("close-button", "container") => CloseButtonPart::Container as u32,
        ("close-button", "icon") => CloseButtonPart::Icon as u32,
        ("divider", "line") => DividerPart::Line as u32,
        ("in-field-button", "container") => InFieldButtonPart::Container as u32,
        ("in-field-button", "icon") => InFieldButtonPart::Icon as u32,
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
            "container",
            "dot",
            "header",
            "icon",
            "label",
            "line",
            "text",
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
