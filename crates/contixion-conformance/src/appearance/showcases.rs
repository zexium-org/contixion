//! 部品ごとの外観の標準内容。`appearance` の `sample_*` を `Showcase` へ結び付ける。

use super::{
    parse_size, sample_accordion, sample_action_bar, sample_action_button,
    sample_action_button_group, sample_action_group, sample_action_menu, sample_avatar,
    sample_badge, sample_breadcrumbs, sample_button, sample_button_group, sample_card,
    sample_checkbox, sample_close_button, sample_color_area, sample_color_field,
    sample_color_slider, sample_color_wheel, sample_combobox, sample_context_menu, sample_dialog,
    sample_divider, sample_dropzone, sample_field_label, sample_help_text, sample_icon,
    sample_icons_workflow, sample_level_meter, sample_link, sample_menu, sample_menu_bar,
    sample_meter, sample_number_field, sample_overlay, sample_picker, sample_popover,
    sample_toggle_button_group,
};
use crate::schema::AppearanceTest;
use crate::showcase::Showcase;
use contixion_widgets::View;
use contixion_widgets::tokens::{Scale, Theme};

mod part_b;

pub use part_b::*;

#[derive(Debug, Clone, Copy)]
pub struct AccordionShowcase;

impl Showcase for AccordionShowcase {
    const COMPONENT: &'static str = "Accordion";

    fn view(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        let size = parse_size(&app.size);
        sample_accordion(size, theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ActionButtonShowcase;

impl Showcase for ActionButtonShowcase {
    const COMPONENT: &'static str = "ActionButton";

    fn view(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        let size = parse_size(&app.size);
        sample_action_button(size, theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ActionGroupShowcase;

impl Showcase for ActionGroupShowcase {
    const COMPONENT: &'static str = "ActionGroup";

    fn view(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        let size = parse_size(&app.size);
        sample_action_group(app, size, theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ToggleButtonGroupShowcase;

impl Showcase for ToggleButtonGroupShowcase {
    const COMPONENT: &'static str = "ToggleButtonGroup";

    fn view(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        let size = parse_size(&app.size);
        sample_toggle_button_group(size, theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ActionButtonGroupShowcase;

impl Showcase for ActionButtonGroupShowcase {
    const COMPONENT: &'static str = "ActionButtonGroup";

    fn view(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        let size = parse_size(&app.size);
        sample_action_button_group(size, theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ButtonGroupShowcase;

impl Showcase for ButtonGroupShowcase {
    const COMPONENT: &'static str = "ButtonGroup";

    fn view(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        let size = parse_size(&app.size);
        sample_button_group(app, size, theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct CloseButtonShowcase;

impl Showcase for CloseButtonShowcase {
    const COMPONENT: &'static str = "CloseButton";

    fn view(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        let size = parse_size(&app.size);
        sample_close_button(size, theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ActionBarShowcase;

impl Showcase for ActionBarShowcase {
    const COMPONENT: &'static str = "ActionBar";

    fn view(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        sample_action_bar(app, theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct AvatarShowcase;

impl Showcase for AvatarShowcase {
    const COMPONENT: &'static str = "Avatar";

    fn view(_app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        sample_avatar(theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct BadgeShowcase;

impl Showcase for BadgeShowcase {
    const COMPONENT: &'static str = "Badge";

    fn view(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        let size = parse_size(&app.size);
        sample_badge(app, size, theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct BreadcrumbsShowcase;

impl Showcase for BreadcrumbsShowcase {
    const COMPONENT: &'static str = "Breadcrumbs";

    fn view(_app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        sample_breadcrumbs(theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ButtonShowcase;

impl Showcase for ButtonShowcase {
    const COMPONENT: &'static str = "Button";

    fn view(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        let size = parse_size(&app.size);
        sample_button(app, size, theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct CardShowcase;

impl Showcase for CardShowcase {
    const COMPONENT: &'static str = "Card";

    fn view(_app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        sample_card(theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct CheckboxShowcase;

impl Showcase for CheckboxShowcase {
    const COMPONENT: &'static str = "Checkbox";

    fn view(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        let size = parse_size(&app.size);
        sample_checkbox(size, theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ColorAreaShowcase;

impl Showcase for ColorAreaShowcase {
    const COMPONENT: &'static str = "ColorArea";

    fn view(_app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        sample_color_area(theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ColorFieldShowcase;

impl Showcase for ColorFieldShowcase {
    const COMPONENT: &'static str = "ColorField";

    fn view(_app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        sample_color_field(theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ColorSliderShowcase;

impl Showcase for ColorSliderShowcase {
    const COMPONENT: &'static str = "ColorSlider";

    fn view(_app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        sample_color_slider(theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ColorWheelShowcase;

impl Showcase for ColorWheelShowcase {
    const COMPONENT: &'static str = "ColorWheel";

    fn view(_app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        sample_color_wheel(theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ComboboxShowcase;

impl Showcase for ComboboxShowcase {
    const COMPONENT: &'static str = "Combobox";

    fn view(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        let size = parse_size(&app.size);
        sample_combobox(size, theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct DialogShowcase;

impl Showcase for DialogShowcase {
    const COMPONENT: &'static str = "Dialog";

    fn view(_app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        sample_dialog(theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct DividerShowcase;

impl Showcase for DividerShowcase {
    const COMPONENT: &'static str = "Divider";

    fn view(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        let size = parse_size(&app.size);
        sample_divider(size, theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct FieldLabelShowcase;

impl Showcase for FieldLabelShowcase {
    const COMPONENT: &'static str = "FieldLabel";

    fn view(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        let size = parse_size(&app.size);
        sample_field_label(size, theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct HelpTextShowcase;

impl Showcase for HelpTextShowcase {
    const COMPONENT: &'static str = "HelpText";

    fn view(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        let size = parse_size(&app.size);
        sample_help_text(size, theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct IconShowcase;

impl Showcase for IconShowcase {
    const COMPONENT: &'static str = "Icon";

    fn view(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        let size = parse_size(&app.size);
        sample_icon(size, theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct IconsWorkflowShowcase;

impl Showcase for IconsWorkflowShowcase {
    const COMPONENT: &'static str = "IconsWorkflow";

    fn view(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        let size = parse_size(&app.size);
        sample_icons_workflow(size, theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct LinkShowcase;

impl Showcase for LinkShowcase {
    const COMPONENT: &'static str = "Link";

    fn view(_app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        sample_link(theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct LevelMeterShowcase;

impl Showcase for LevelMeterShowcase {
    const COMPONENT: &'static str = "LevelMeter";

    fn view(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        let size = parse_size(&app.size);
        sample_level_meter(size, theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct MenuShowcase;

impl Showcase for MenuShowcase {
    const COMPONENT: &'static str = "Menu";

    fn view(_app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        sample_menu(theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ContextMenuShowcase;

impl Showcase for ContextMenuShowcase {
    const COMPONENT: &'static str = "ContextMenu";

    fn view(_app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        sample_context_menu(theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ActionMenuShowcase;

impl Showcase for ActionMenuShowcase {
    const COMPONENT: &'static str = "ActionMenu";

    fn view(_app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        sample_action_menu(theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct MenuBarShowcase;

impl Showcase for MenuBarShowcase {
    const COMPONENT: &'static str = "MenuBar";

    fn view(_app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        sample_menu_bar(theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct MeterShowcase;

impl Showcase for MeterShowcase {
    const COMPONENT: &'static str = "Meter";

    fn view(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        let size = parse_size(&app.size);
        sample_meter(app, size, theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct DropzoneShowcase;

impl Showcase for DropzoneShowcase {
    const COMPONENT: &'static str = "Dropzone";

    fn view(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        sample_dropzone(app, theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct NumberFieldShowcase;

impl Showcase for NumberFieldShowcase {
    const COMPONENT: &'static str = "NumberField";

    fn view(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        let size = parse_size(&app.size);
        sample_number_field(size, theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct OverlayShowcase;

impl Showcase for OverlayShowcase {
    const COMPONENT: &'static str = "Overlay";

    fn view(_app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        sample_overlay(theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct PickerShowcase;

impl Showcase for PickerShowcase {
    const COMPONENT: &'static str = "Picker";

    fn view(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        let size = parse_size(&app.size);
        sample_picker(size, theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct PopoverShowcase;

impl Showcase for PopoverShowcase {
    const COMPONENT: &'static str = "Popover";

    fn view(_app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        sample_popover(theme, scale)
    }
}
