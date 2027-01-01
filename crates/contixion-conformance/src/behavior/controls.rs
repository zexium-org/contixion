use crate::schema::{BehaviorFailure, BehaviorTest};
use contixion_core::Reducer;
use contixion_widgets::{
    ActionButton, ActionButtonAction, ActionButtonState, Button, ButtonAction, ButtonState,
    Checkbox, CheckboxAction, CheckboxState, Link, LinkAction, LinkState, NumberField,
    NumberFieldAction, NumberFieldState, Popover, PopoverAction, PopoverState, ProgressBar,
    ProgressBarAction, ProgressBarState, ProgressCircle, ProgressCircleAction, ProgressCircleState,
    Radio, RadioAction, RadioState, Search, SearchAction, SearchState, Slider, SliderAction,
    SliderState, Switch, SwitchAction, SwitchState, TextField, TextFieldAction, TextFieldState,
    Tooltip, TooltipAction, TooltipState,
};
use contixion_widgets_extras::{Overlay, OverlayAction, OverlayState};

pub(super) fn behavior_button(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut btn = Button;
    let mut state = ButtonState::new("Test");
    if let Some(d) = b.initial.get("disabled")
        && d == "true"
    {
        state.options.is_disabled = true;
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
                message: "expected: hovered=true, actual: false".to_string(),
            });
        }
        if exp == "hovered=false" && state.hovered {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: "expected: hovered=false, actual: true".to_string(),
            });
        }
        if exp == "active=false" && state.active {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: "expected: active=false, actual: true".to_string(),
            });
        }
    }
}

pub(super) fn behavior_action_button(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut ab = ActionButton;
    let mut state = ActionButtonState::new();
    for action_str in &b.sequence {
        if action_str == "ToggleSelected" {
            ab.reduce(&mut state, ActionButtonAction::ToggleSelected);
        }
    }
    for exp in &b.expected {
        if exp == "selected=true" && !state.is_selected {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: "expected: selected=true, actual: false".to_string(),
            });
        }
    }
}

pub(super) fn behavior_link(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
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
                message: "expected: hovered=true, actual: false".to_string(),
            });
        }
    }
}

pub(super) fn behavior_progress_bar(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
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
                message: format!("expected: value=0.75, actual: {:?}", state.value),
            });
        }
    }
}

pub(super) fn behavior_progress_circle(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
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
                message: format!("expected: value=0.5, actual: {:?}", state.value),
            });
        }
    }
}

pub(super) fn behavior_checkbox(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut cb = Checkbox;
    let mut state = CheckboxState::new("Test");
    for action_str in &b.sequence {
        if action_str == "Toggle" {
            cb.reduce(&mut state, CheckboxAction::Toggle);
        }
    }
    for exp in &b.expected {
        if exp == "checked=true" && !state.is_selected {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: "expected: checked=true, actual: false".to_string(),
            });
        }
    }
}

pub(super) fn behavior_radio(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut radio = Radio;
    let mut state = RadioState::new("Test");
    for action_str in &b.sequence {
        if action_str == "Select" {
            radio.reduce(&mut state, RadioAction::Select);
        }
    }
    for exp in &b.expected {
        if exp == "checked=true" && !state.is_selected {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: "expected: checked=true, actual: false".to_string(),
            });
        }
    }
}

pub(super) fn behavior_switch(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut sw = Switch;
    let mut state = SwitchState::new("Test");
    for action_str in &b.sequence {
        if action_str == "Toggle" {
            sw.reduce(&mut state, SwitchAction::Toggle);
        }
    }
    for exp in &b.expected {
        if exp == "checked=true" && !state.is_selected {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: "expected: checked=true, actual: false".to_string(),
            });
        }
    }
}

pub(super) fn behavior_slider(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut sl = Slider;
    let mut state = SliderState::new("Test");
    for action_str in &b.sequence {
        if action_str == "StepUp" {
            sl.reduce(&mut state, SliderAction::StepUp);
        }
    }
    for exp in &b.expected {
        if exp == "value=1.0" && (state.value() - 1.0).abs() > 0.001 {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: format!("expected: value=1.0, actual: {}", state.value()),
            });
        }
    }
}

pub(super) fn behavior_text_field(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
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
                message: format!("expected: text=hello, actual: {}", state.input.text),
            });
        }
    }
}

pub(super) fn behavior_search(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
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
                message: format!("expected: text=, actual: {}", state.input.text),
            });
        }
    }
}

pub(super) fn behavior_number_field(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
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
                message: format!("expected: value=1.0, actual: {:?}", state.value),
            });
        }
    }
}

pub(super) fn behavior_overlay(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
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
                message: "expected: open=true, actual: false".to_string(),
            });
        }
    }
}

pub(super) fn behavior_popover(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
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
                message: "expected: open=true, actual: false".to_string(),
            });
        }
    }
}

pub(super) fn behavior_tooltip(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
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
                message: "expected: open=true, actual: false".to_string(),
            });
        }
    }
}
