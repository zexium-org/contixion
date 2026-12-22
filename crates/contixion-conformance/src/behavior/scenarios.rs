//! 部品ごとの挙動の標準内容。`behavior` の `behavior_*` を `Scenario` へ結び付ける。

use contixion_widgets::{IconName, InfieldButtonKind, InfieldButtonState};

use crate::schema::{BehaviorFailure, BehaviorTest};
use crate::showcase::Scenario;

use super::{
    behavior_accordion, behavior_action_bar, behavior_action_button, behavior_action_group,
    behavior_action_menu, behavior_alert_banner, behavior_alert_dialog, behavior_avatar,
    behavior_breadcrumbs, behavior_button, behavior_button_group, behavior_card, behavior_checkbox,
    behavior_close_button, behavior_coachmark, behavior_color_area, behavior_color_field,
    behavior_color_handle, behavior_color_loupe, behavior_color_slider, behavior_color_wheel,
    behavior_combobox, behavior_context_menu, behavior_contextual_help, behavior_dialog,
    behavior_dropzone, behavior_field_group, behavior_infield_button, behavior_level_meter,
    behavior_link, behavior_list_view, behavior_menu, behavior_menu_bar, behavior_meter,
    behavior_modal, behavior_number_field, behavior_overlay, behavior_picker, behavior_popover,
    behavior_progress_bar, behavior_progress_circle, behavior_radio, behavior_range_slider,
    behavior_scroll_view, behavior_search, behavior_sidenav, behavior_slider, behavior_split_view,
    behavior_swatch, behavior_swatch_group, behavior_switch, behavior_table, behavior_tabs,
    behavior_tag_field, behavior_tags, behavior_text_field, behavior_thumbnail, behavior_toast,
    behavior_tooltip, behavior_top_nav, behavior_tray, behavior_tree_view, behavior_underlay,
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

#[derive(Debug, Clone, Copy)]
pub struct ListViewScenario;

impl Scenario for ListViewScenario {
    const COMPONENT: &'static str = "ListView";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_list_view(b, failures);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct TreeViewScenario;

impl Scenario for TreeViewScenario {
    const COMPONENT: &'static str = "TreeView";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_tree_view(b, failures);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct TabsScenario;

impl Scenario for TabsScenario {
    const COMPONENT: &'static str = "Tabs";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_tabs(b, failures);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct TopNavScenario;

impl Scenario for TopNavScenario {
    const COMPONENT: &'static str = "TopNav";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_top_nav(b, failures);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ColorAreaScenario;

impl Scenario for ColorAreaScenario {
    const COMPONENT: &'static str = "ColorArea";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_color_area(b, failures);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ColorSliderScenario;

impl Scenario for ColorSliderScenario {
    const COMPONENT: &'static str = "ColorSlider";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_color_slider(b, failures);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ColorWheelScenario;

impl Scenario for ColorWheelScenario {
    const COMPONENT: &'static str = "ColorWheel";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_color_wheel(b, failures);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ColorFieldScenario;

impl Scenario for ColorFieldScenario {
    const COMPONENT: &'static str = "ColorField";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_color_field(b, failures);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct SwatchScenario;

impl Scenario for SwatchScenario {
    const COMPONENT: &'static str = "Swatch";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_swatch(b, failures);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct SwatchGroupScenario;

impl Scenario for SwatchGroupScenario {
    const COMPONENT: &'static str = "SwatchGroup";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_swatch_group(b, failures);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ButtonGroupScenario;

impl Scenario for ButtonGroupScenario {
    const COMPONENT: &'static str = "ButtonGroup";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_button_group(b, failures);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct CloseButtonScenario;

impl Scenario for CloseButtonScenario {
    const COMPONENT: &'static str = "CloseButton";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_close_button(b, failures);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ActionBarScenario;

impl Scenario for ActionBarScenario {
    const COMPONENT: &'static str = "ActionBar";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_action_bar(b, failures);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct RangeSliderScenario;

impl Scenario for RangeSliderScenario {
    const COMPONENT: &'static str = "RangeSlider";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_range_slider(b, failures);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct MeterScenario;

impl Scenario for MeterScenario {
    const COMPONENT: &'static str = "Meter";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_meter(b, failures);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct DropzoneScenario;

impl Scenario for DropzoneScenario {
    const COMPONENT: &'static str = "Dropzone";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_dropzone(b, failures);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct LevelMeterScenario;

impl Scenario for LevelMeterScenario {
    const COMPONENT: &'static str = "LevelMeter";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_level_meter(b, failures);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct AlertBannerScenario;

impl Scenario for AlertBannerScenario {
    const COMPONENT: &'static str = "AlertBanner";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_alert_banner(b, failures);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct AlertDialogScenario;

impl Scenario for AlertDialogScenario {
    const COMPONENT: &'static str = "AlertDialog";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_alert_dialog(b, failures);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct UnderlayScenario;

impl Scenario for UnderlayScenario {
    const COMPONENT: &'static str = "Underlay";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_underlay(b, failures);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ModalScenario;

impl Scenario for ModalScenario {
    const COMPONENT: &'static str = "Modal";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_modal(b, failures);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ContextualHelpScenario;

impl Scenario for ContextualHelpScenario {
    const COMPONENT: &'static str = "ContextualHelp";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_contextual_help(b, failures);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct FieldGroupScenario;

impl Scenario for FieldGroupScenario {
    const COMPONENT: &'static str = "FieldGroup";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_field_group(b, failures);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct TagsScenario;

impl Scenario for TagsScenario {
    const COMPONENT: &'static str = "Tags";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_tags(b, failures);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct CoachmarkScenario;

impl Scenario for CoachmarkScenario {
    const COMPONENT: &'static str = "Coachmark";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_coachmark(b, failures);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ColorHandleScenario;

impl Scenario for ColorHandleScenario {
    const COMPONENT: &'static str = "ColorHandle";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_color_handle(b, failures);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ColorLoupeScenario;

impl Scenario for ColorLoupeScenario {
    const COMPONENT: &'static str = "ColorLoupe";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_color_loupe(b, failures);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ThumbnailScenario;

impl Scenario for ThumbnailScenario {
    const COMPONENT: &'static str = "Thumbnail";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_thumbnail(b, failures);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ClearButtonScenario;

impl Scenario for ClearButtonScenario {
    const COMPONENT: &'static str = "ClearButton";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_infield_button(b, failures, InfieldButtonState::clear());
    }
}

#[derive(Debug, Clone, Copy)]
pub struct PickerButtonScenario;

impl Scenario for PickerButtonScenario {
    const COMPONENT: &'static str = "PickerButton";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_infield_button(b, failures, InfieldButtonState::picker());
    }
}

#[derive(Debug, Clone, Copy)]
pub struct InfieldButtonScenario;

impl Scenario for InfieldButtonScenario {
    const COMPONENT: &'static str = "InfieldButton";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_infield_button(
            b,
            failures,
            InfieldButtonState::new(InfieldButtonKind::Icon(IconName::Add)),
        );
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ActionGroupScenario;

impl Scenario for ActionGroupScenario {
    const COMPONENT: &'static str = "ActionGroup";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_action_group("ActionGroup", b, failures);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ToggleButtonGroupScenario;

impl Scenario for ToggleButtonGroupScenario {
    const COMPONENT: &'static str = "ToggleButtonGroup";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_action_group("ToggleButtonGroup", b, failures);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ActionButtonGroupScenario;

impl Scenario for ActionButtonGroupScenario {
    const COMPONENT: &'static str = "ActionButtonGroup";

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
        behavior_action_group("ActionButtonGroup", b, failures);
    }
}
