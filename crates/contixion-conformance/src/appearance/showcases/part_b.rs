use super::super::{
    parse_size, sample_alert_banner, sample_alert_dialog, sample_coachmark, sample_color_handle,
    sample_color_loupe, sample_contextual_help, sample_field_group, sample_illustrated_message,
    sample_infield_button, sample_list_view, sample_modal, sample_progress_bar,
    sample_progress_circle, sample_radio, sample_range_slider, sample_scroll_bar,
    sample_scroll_view, sample_search, sample_sidenav, sample_slider, sample_split_view,
    sample_status_light, sample_swatch, sample_swatch_group, sample_switch, sample_table,
    sample_tabs, sample_tags, sample_text_field, sample_thumbnail, sample_toast, sample_tooltip,
    sample_top_nav, sample_tray, sample_tree_view, sample_underlay,
};
use crate::schema::AppearanceTest;
use crate::showcase::Showcase;
use contixion_widgets::tokens::{Scale, Theme};
use contixion_widgets::{IconName, InfieldButtonKind, View};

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
