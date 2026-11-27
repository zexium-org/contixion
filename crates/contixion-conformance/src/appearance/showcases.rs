//! 部品ごとの外観の標準内容。`appearance` の `sample_*` を `Showcase` へ結び付ける。

use contixion_widgets::tokens::{Scale, Theme};
use contixion_widgets::{IconName, InfieldButtonKind, View};

use crate::schema::AppearanceTest;
use crate::showcase::Showcase;

use super::{
    parse_size, sample_accordion, sample_action_bar, sample_action_button,
    sample_action_button_group, sample_action_group, sample_action_menu, sample_alert_banner,
    sample_alert_dialog, sample_avatar, sample_badge, sample_breadcrumbs, sample_button,
    sample_button_group, sample_card, sample_checkbox, sample_close_button, sample_coachmark,
    sample_color_area, sample_color_field, sample_color_handle, sample_color_loupe,
    sample_color_slider, sample_color_wheel, sample_combobox, sample_context_menu,
    sample_contextual_help, sample_dialog, sample_divider, sample_dropzone, sample_field_group,
    sample_field_label, sample_help_text, sample_icon, sample_icons_workflow,
    sample_illustrated_message, sample_infield_button, sample_level_meter, sample_link,
    sample_list_view, sample_menu, sample_menu_bar, sample_meter, sample_modal,
    sample_number_field, sample_overlay, sample_picker, sample_popover, sample_progress_bar,
    sample_progress_circle, sample_radio, sample_range_slider, sample_scroll_bar,
    sample_scroll_view, sample_search, sample_sidenav, sample_slider, sample_split_view,
    sample_status_light, sample_swatch, sample_swatch_group, sample_switch, sample_table,
    sample_tabs, sample_tags, sample_text_field, sample_thumbnail, sample_toast,
    sample_toggle_button_group, sample_tooltip, sample_top_nav, sample_tray, sample_tree_view,
    sample_underlay,
};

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

#[derive(Debug, Clone, Copy)]
pub struct ProgressBarShowcase;

impl Showcase for ProgressBarShowcase {
    const COMPONENT: &'static str = "ProgressBar";

    fn view(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        let size = parse_size(&app.size);
        sample_progress_bar(size, theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ProgressCircleShowcase;

impl Showcase for ProgressCircleShowcase {
    const COMPONENT: &'static str = "ProgressCircle";

    fn view(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        let size = parse_size(&app.size);
        sample_progress_circle(size, theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct RadioShowcase;

impl Showcase for RadioShowcase {
    const COMPONENT: &'static str = "Radio";

    fn view(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        let size = parse_size(&app.size);
        sample_radio(size, theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct RangeSliderShowcase;

impl Showcase for RangeSliderShowcase {
    const COMPONENT: &'static str = "RangeSlider";

    fn view(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        let size = parse_size(&app.size);
        sample_range_slider(size, theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct SearchShowcase;

impl Showcase for SearchShowcase {
    const COMPONENT: &'static str = "Search";

    fn view(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        let size = parse_size(&app.size);
        sample_search(size, theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct SidenavShowcase;

impl Showcase for SidenavShowcase {
    const COMPONENT: &'static str = "Sidenav";

    fn view(_app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        sample_sidenav(theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ScrollBarShowcase;

impl Showcase for ScrollBarShowcase {
    const COMPONENT: &'static str = "ScrollBar";

    fn view(_app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        sample_scroll_bar(theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ScrollViewShowcase;

impl Showcase for ScrollViewShowcase {
    const COMPONENT: &'static str = "ScrollView";

    fn view(_app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        sample_scroll_view(theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct SliderShowcase;

impl Showcase for SliderShowcase {
    const COMPONENT: &'static str = "Slider";

    fn view(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        let size = parse_size(&app.size);
        sample_slider(size, theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct SplitViewShowcase;

impl Showcase for SplitViewShowcase {
    const COMPONENT: &'static str = "SplitView";

    fn view(_app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        sample_split_view(theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct StatusLightShowcase;

impl Showcase for StatusLightShowcase {
    const COMPONENT: &'static str = "StatusLight";

    fn view(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        let size = parse_size(&app.size);
        sample_status_light(app, size, theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct SwatchShowcase;

impl Showcase for SwatchShowcase {
    const COMPONENT: &'static str = "Swatch";

    fn view(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        let size = parse_size(&app.size);
        sample_swatch(size, theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct SwatchGroupShowcase;

impl Showcase for SwatchGroupShowcase {
    const COMPONENT: &'static str = "SwatchGroup";

    fn view(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        let size = parse_size(&app.size);
        sample_swatch_group(size, theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct SwitchShowcase;

impl Showcase for SwitchShowcase {
    const COMPONENT: &'static str = "Switch";

    fn view(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        let size = parse_size(&app.size);
        sample_switch(size, theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct TableShowcase;

impl Showcase for TableShowcase {
    const COMPONENT: &'static str = "Table";

    fn view(_app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        sample_table(theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ListViewShowcase;

impl Showcase for ListViewShowcase {
    const COMPONENT: &'static str = "ListView";

    fn view(_app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        sample_list_view(theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct TreeViewShowcase;

impl Showcase for TreeViewShowcase {
    const COMPONENT: &'static str = "TreeView";

    fn view(_app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        sample_tree_view(theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct TabsShowcase;

impl Showcase for TabsShowcase {
    const COMPONENT: &'static str = "Tabs";

    fn view(_app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        sample_tabs(theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct TextFieldShowcase;

impl Showcase for TextFieldShowcase {
    const COMPONENT: &'static str = "TextField";

    fn view(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        let size = parse_size(&app.size);
        sample_text_field(size, theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ToastShowcase;

impl Showcase for ToastShowcase {
    const COMPONENT: &'static str = "Toast";

    fn view(_app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        sample_toast(theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct TooltipShowcase;

impl Showcase for TooltipShowcase {
    const COMPONENT: &'static str = "Tooltip";

    fn view(_app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        sample_tooltip(theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct TopNavShowcase;

impl Showcase for TopNavShowcase {
    const COMPONENT: &'static str = "TopNav";

    fn view(_app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        sample_top_nav(theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct TrayShowcase;

impl Showcase for TrayShowcase {
    const COMPONENT: &'static str = "Tray";

    fn view(_app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        sample_tray(theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct AlertBannerShowcase;

impl Showcase for AlertBannerShowcase {
    const COMPONENT: &'static str = "AlertBanner";

    fn view(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        sample_alert_banner(app, theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct AlertDialogShowcase;

impl Showcase for AlertDialogShowcase {
    const COMPONENT: &'static str = "AlertDialog";

    fn view(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        sample_alert_dialog(app, theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct UnderlayShowcase;

impl Showcase for UnderlayShowcase {
    const COMPONENT: &'static str = "Underlay";

    fn view(_app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        sample_underlay(theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ModalShowcase;

impl Showcase for ModalShowcase {
    const COMPONENT: &'static str = "Modal";

    fn view(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        sample_modal(app, theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ContextualHelpShowcase;

impl Showcase for ContextualHelpShowcase {
    const COMPONENT: &'static str = "ContextualHelp";

    fn view(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        sample_contextual_help(app, theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct FieldGroupShowcase;

impl Showcase for FieldGroupShowcase {
    const COMPONENT: &'static str = "FieldGroup";

    fn view(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        sample_field_group(app, theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct TagsShowcase;

impl Showcase for TagsShowcase {
    const COMPONENT: &'static str = "Tags";

    fn view(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        let size = parse_size(&app.size);
        sample_tags(size, theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct CoachmarkShowcase;

impl Showcase for CoachmarkShowcase {
    const COMPONENT: &'static str = "Coachmark";

    fn view(_app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        sample_coachmark(theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ColorHandleShowcase;

impl Showcase for ColorHandleShowcase {
    const COMPONENT: &'static str = "ColorHandle";

    fn view(_app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        sample_color_handle(theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ColorLoupeShowcase;

impl Showcase for ColorLoupeShowcase {
    const COMPONENT: &'static str = "ColorLoupe";

    fn view(_app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        sample_color_loupe(theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct IllustratedMessageShowcase;

impl Showcase for IllustratedMessageShowcase {
    const COMPONENT: &'static str = "IllustratedMessage";

    fn view(_app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        sample_illustrated_message(theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ThumbnailShowcase;

impl Showcase for ThumbnailShowcase {
    const COMPONENT: &'static str = "Thumbnail";

    fn view(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        let size = parse_size(&app.size);
        sample_thumbnail(size, theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ClearButtonShowcase;

impl Showcase for ClearButtonShowcase {
    const COMPONENT: &'static str = "ClearButton";

    fn view(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        let size = parse_size(&app.size);
        sample_infield_button(InfieldButtonKind::Clear, size, theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct PickerButtonShowcase;

impl Showcase for PickerButtonShowcase {
    const COMPONENT: &'static str = "PickerButton";

    fn view(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        let size = parse_size(&app.size);
        sample_infield_button(InfieldButtonKind::Picker, size, theme, scale)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct InfieldButtonShowcase;

impl Showcase for InfieldButtonShowcase {
    const COMPONENT: &'static str = "InfieldButton";

    fn view(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        let size = parse_size(&app.size);
        sample_infield_button(InfieldButtonKind::Icon(IconName::Add), size, theme, scale)
    }
}
