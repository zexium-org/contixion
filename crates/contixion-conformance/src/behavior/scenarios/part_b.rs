use contixion_widgets::{IconName, InfieldButtonKind, InfieldButtonState};

use crate::schema::{BehaviorFailure, BehaviorTest};
use crate::showcase::Scenario;

use super::super::{
    behavior_action_bar, behavior_action_group, behavior_alert_banner, behavior_alert_dialog,
    behavior_button_group, behavior_close_button, behavior_coachmark, behavior_color_area,
    behavior_color_field, behavior_color_handle, behavior_color_loupe, behavior_color_slider,
    behavior_color_wheel, behavior_contextual_help, behavior_dropzone, behavior_field_group,
    behavior_infield_button, behavior_level_meter, behavior_list_view, behavior_meter,
    behavior_modal, behavior_range_slider, behavior_swatch, behavior_swatch_group, behavior_tabs,
    behavior_tags, behavior_thumbnail, behavior_top_nav, behavior_tree_view, behavior_underlay,
};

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
