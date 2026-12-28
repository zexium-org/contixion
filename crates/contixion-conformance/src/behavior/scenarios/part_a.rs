use crate::schema::{BehaviorFailure, BehaviorTest};
use crate::showcase::Scenario;

use super::super::{
    behavior_accordion, behavior_action_button, behavior_action_menu, behavior_avatar,
    behavior_breadcrumbs, behavior_button, behavior_card, behavior_checkbox, behavior_combobox,
    behavior_context_menu, behavior_dialog, behavior_link, behavior_menu, behavior_menu_bar,
    behavior_number_field, behavior_overlay, behavior_picker, behavior_popover,
    behavior_progress_bar, behavior_progress_circle, behavior_radio, behavior_scroll_view,
    behavior_search, behavior_sidenav, behavior_slider, behavior_split_view, behavior_switch,
    behavior_table, behavior_tag_field, behavior_text_field, behavior_toast, behavior_tooltip,
    behavior_tray,
};

#[derive(Debug, Clone, Copy)]
pub struct ButtonScenario;

impl Scenario for ButtonScenario {
    const COMPONENT: &'static str = "Button";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_button(b, failures);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ActionButtonScenario;

impl Scenario for ActionButtonScenario {
    const COMPONENT: &'static str = "ActionButton";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_action_button(b, failures);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct LinkScenario;

impl Scenario for LinkScenario {
    const COMPONENT: &'static str = "Link";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_link(b, failures);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ProgressBarScenario;

impl Scenario for ProgressBarScenario {
    const COMPONENT: &'static str = "ProgressBar";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_progress_bar(b, failures);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ProgressCircleScenario;

impl Scenario for ProgressCircleScenario {
    const COMPONENT: &'static str = "ProgressCircle";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_progress_circle(b, failures);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct CheckboxScenario;

impl Scenario for CheckboxScenario {
    const COMPONENT: &'static str = "Checkbox";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_checkbox(b, failures);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct RadioScenario;

impl Scenario for RadioScenario {
    const COMPONENT: &'static str = "Radio";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_radio(b, failures);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct SwitchScenario;

impl Scenario for SwitchScenario {
    const COMPONENT: &'static str = "Switch";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_switch(b, failures);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct SliderScenario;

impl Scenario for SliderScenario {
    const COMPONENT: &'static str = "Slider";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_slider(b, failures);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct TextFieldScenario;

impl Scenario for TextFieldScenario {
    const COMPONENT: &'static str = "TextField";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_text_field(b, failures);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ScrollViewScenario;

impl Scenario for ScrollViewScenario {
    const COMPONENT: &'static str = "ScrollView";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_scroll_view(b, failures);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct SearchScenario;

impl Scenario for SearchScenario {
    const COMPONENT: &'static str = "Search";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_search(b, failures);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct NumberFieldScenario;

impl Scenario for NumberFieldScenario {
    const COMPONENT: &'static str = "NumberField";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_number_field(b, failures);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct OverlayScenario;

impl Scenario for OverlayScenario {
    const COMPONENT: &'static str = "Overlay";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_overlay(b, failures);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct PopoverScenario;

impl Scenario for PopoverScenario {
    const COMPONENT: &'static str = "Popover";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_popover(b, failures);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct TooltipScenario;

impl Scenario for TooltipScenario {
    const COMPONENT: &'static str = "Tooltip";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_tooltip(b, failures);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct MenuScenario;

impl Scenario for MenuScenario {
    const COMPONENT: &'static str = "Menu";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_menu(b, failures);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ContextMenuScenario;

impl Scenario for ContextMenuScenario {
    const COMPONENT: &'static str = "ContextMenu";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_context_menu(b, failures);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ActionMenuScenario;

impl Scenario for ActionMenuScenario {
    const COMPONENT: &'static str = "ActionMenu";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_action_menu(b, failures);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct MenuBarScenario;

impl Scenario for MenuBarScenario {
    const COMPONENT: &'static str = "MenuBar";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_menu_bar(b, failures);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct PickerScenario;

impl Scenario for PickerScenario {
    const COMPONENT: &'static str = "Picker";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_picker(b, failures);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ComboboxScenario;

impl Scenario for ComboboxScenario {
    const COMPONENT: &'static str = "Combobox";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_combobox(b, failures);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct TagFieldScenario;

impl Scenario for TagFieldScenario {
    const COMPONENT: &'static str = "TagField";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_tag_field(b, failures);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct DialogScenario;

impl Scenario for DialogScenario {
    const COMPONENT: &'static str = "Dialog";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_dialog(b, failures);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ToastScenario;

impl Scenario for ToastScenario {
    const COMPONENT: &'static str = "Toast";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_toast(b, failures);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct TrayScenario;

impl Scenario for TrayScenario {
    const COMPONENT: &'static str = "Tray";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_tray(b, failures);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct AccordionScenario;

impl Scenario for AccordionScenario {
    const COMPONENT: &'static str = "Accordion";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_accordion(b, failures);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct AvatarScenario;

impl Scenario for AvatarScenario {
    const COMPONENT: &'static str = "Avatar";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_avatar(b, failures);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct BreadcrumbsScenario;

impl Scenario for BreadcrumbsScenario {
    const COMPONENT: &'static str = "Breadcrumbs";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_breadcrumbs(b, failures);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct CardScenario;

impl Scenario for CardScenario {
    const COMPONENT: &'static str = "Card";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_card(b, failures);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct SidenavScenario;

impl Scenario for SidenavScenario {
    const COMPONENT: &'static str = "Sidenav";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_sidenav(b, failures);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct SplitViewScenario;

impl Scenario for SplitViewScenario {
    const COMPONENT: &'static str = "SplitView";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_split_view(b, failures);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct TableScenario;

impl Scenario for TableScenario {
    const COMPONENT: &'static str = "Table";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_table(b, failures);
    }
}
