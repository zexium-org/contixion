//! ウィジェットが参照するトークン。
//!
//! 値の出典は Spectrum Design Data (`contixion-design-data`)。名前は旧名 (`legacyKey`、または構造化名から導く
//! 同形式のキー。`contixion_design_data::token_by_name`) で束縛する。宣言は `declare_tokens!` の 1 箇所に集約する。

use std::collections::HashMap;
use std::sync::OnceLock;

use contixion_design_data::{
    ColorScheme, Contrast, ModeContext, TokenId, token_by_name as sdd_token_by_name,
};
pub use contixion_design_data::{Scale, TokenValue};

/// 配色。SDD の `colorScheme` のうちウィジェットが選ぶ 2 種。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Theme {
    Light,
    Dark,
}

impl Theme {
    const fn color_scheme(self) -> ColorScheme {
        match self {
            Self::Light => ColorScheme::Light,
            Self::Dark => ColorScheme::Dark,
        }
    }
}

/// `TokenName` の変種と SDD 上の名前の対応を宣言する。
macro_rules! declare_tokens {
    ($($variant:ident => $name:literal),+ $(,)?) => {
        /// ウィジェットが参照するトークン。
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum TokenName {
            $($variant),+
        }

        impl TokenName {
            const ALL: &[Self] = &[$(Self::$variant),+];

            const fn name(self) -> &'static str {
                match self {
                    $(Self::$variant => $name),+
                }
            }
        }
    };
}

declare_tokens! {
    AccentBackgroundColorDefault => "accent-background-color-default",
    AccentBackgroundColorDown => "accent-background-color-down",
    AccentBackgroundColorHover => "accent-background-color-hover",
    AccentBackgroundColorKeyFocus => "accent-background-color-key-focus",
    AccentColor900 => "accent-color-900",
    AccentContentColorDefault => "accent-content-color-default",
    AccentContentColorDown => "accent-content-color-down",
    AccentContentColorHover => "accent-content-color-hover",
    AccentContentColorKeyFocus => "accent-content-color-key-focus",
    AccentVisualColor => "accent-visual-color",
    ActionBarBorderColor => "action-bar-border-color",
    ActionBarCounterFontSize => "action-bar-counter-font-size",
    ActionBarHeight => "action-bar-height",
    ActionBarMinimumWidth => "action-bar-minimum-width",
    ActionBarTopToItemCounter => "action-bar-top-to-item-counter",
    AlertBannerBottomToText => "alert-banner-bottom-to-text",
    AlertBannerMinimumHeight => "alert-banner-minimum-height",
    AlertBannerTopToText => "alert-banner-top-to-text",
    AlertBannerWidth => "alert-banner-width",
    AlertDialogDescriptionFontSize => "alert-dialog-description-font-size",
    AlertDialogMaximumWidth => "alert-dialog-maximum-width",
    AlertDialogMinimumWidth => "alert-dialog-minimum-width",
    AlertDialogTitleFontSize => "alert-dialog-title-font-size",
    BarThickness2xSmall => "bar-thickness-2x-small",
    BarThicknessExtraSmall => "bar-thickness-extra-small",
    BarThicknessSmall => "bar-thickness-small",
    BaseHeightExtraSmall => "base-height-extra-small",
    CoachIndicatorExpandedGap => "coach-indicator-expanded-gap",
    CoachIndicatorExpandedRingRoundingIncrement => "coach-indicator-expanded-ring-rounding-increment",
    CoachIndicatorExpandedRingThickness => "coach-indicator-expanded-ring-thickness",
    CornerRadiusMediumSizeExtraLarge => "corner-radius-medium-size-extra-large",
    CornerRadiusMediumSizeExtraSmall => "corner-radius-medium-size-extra-small",
    CornerRadiusMediumSizeLarge => "corner-radius-medium-size-large",
    CornerRadiusMediumSizeMedium => "corner-radius-medium-size-medium",
    CornerRadiusMediumSizeSmall => "corner-radius-medium-size-small",
    CornerRadiusSmallSizeExtraLarge => "corner-radius-small-size-extra-large",
    CornerRadiusSmallSizeLarge => "corner-radius-small-size-large",
    CornerRadiusSmallSizeMedium => "corner-radius-small-size-medium",
    CornerRadiusSmallSizeSmall => "corner-radius-small-size-small",
    CrossIconSize400 => "cross-icon-size-400",
    CrossIconSize500 => "cross-icon-size-500",
    FloatingActionButtonDropShadowBlur => "floating-action-button-drop-shadow-blur",
    FloatingActionButtonDropShadowColor => "floating-action-button-drop-shadow-color",
    FloatingActionButtonDropShadowY => "floating-action-button-drop-shadow-y",
    FontSize50 => "font-size-50",
    FormItemGapExtraLarge => "form-item-gap-extra-large",
    FormItemGapLarge => "form-item-gap-large",
    FormItemGapMedium => "form-item-gap-medium",
    FormItemGapSmall => "form-item-gap-small",
    InFieldProgressCircleSize100 => "in-field-progress-circle-size-100",
    InFieldProgressCircleSize200 => "in-field-progress-circle-size-200",
    InFieldProgressCircleSize300 => "in-field-progress-circle-size-300",
    InFieldProgressCircleSize75 => "in-field-progress-circle-size-75",
    CjkLineHeight100 => "cjk-line-height-100",
    CjkLineHeight200 => "cjk-line-height-200",
    LineHeight100 => "line-height-100",
    LineHeight200 => "line-height-200",
    LineHeightFontSize100 => "line-height-font-size-100",
    LineHeightFontSize200 => "line-height-font-size-200",
    LineHeightFontSize300 => "line-height-font-size-300",
    LineHeightFontSize75 => "line-height-font-size-75",
    OpacityCheckerboardSquareDark => "opacity-checkerboard-square-dark",
    OpacityCheckerboardSquareLight => "opacity-checkerboard-square-light",
    OpacityCheckerboardSquareSizeMedium => "opacity-checkerboard-square-size-medium",
    OpacityCheckerboardSquareSizeSmall => "opacity-checkerboard-square-size-small",
    Size1000 => "size-1000",
    Size600 => "size-600",
    UiIcon2xLarge => "ui-icon-2x-large",
    UiIconExtraLarge => "ui-icon-extra-large",
    UiIconExtraSmall => "ui-icon-extra-small",
    UiIconLarge => "ui-icon-large",
    UiIconMedium => "ui-icon-medium",
    UiIconSmall => "ui-icon-small",
    WorkflowIconSize50 => "workflow-icon-size-50",
    AsteriskIconSize100 => "asterisk-icon-size-100",
    AsteriskIconSize200 => "asterisk-icon-size-200",
    AsteriskIconSize300 => "asterisk-icon-size-300",
    AsteriskIconSize75 => "asterisk-icon-size-75",
    AvatarSize100 => "avatar-size-100",
    AvatarSize200 => "avatar-size-200",
    AvatarSize300 => "avatar-size-300",
    AvatarSize400 => "avatar-size-400",
    AvatarSize50 => "avatar-size-50",
    AvatarSize500 => "avatar-size-500",
    AvatarSize600 => "avatar-size-600",
    AvatarSize700 => "avatar-size-700",
    AvatarSize75 => "avatar-size-75",
    AvatarSize800 => "avatar-size-800",
    AvatarSize900 => "avatar-size-900",
    AvatarSize1000 => "avatar-size-1000",
    AvatarSize1100 => "avatar-size-1100",
    AvatarSize1200 => "avatar-size-1200",
    AvatarSize1300 => "avatar-size-1300",
    AvatarSize1400 => "avatar-size-1400",
    AvatarSize1500 => "avatar-size-1500",
    VisualSize50 => "visual-size-50",
    VisualSize75 => "visual-size-75",
    VisualSize100 => "visual-size-100",
    VisualSize200 => "visual-size-200",
    VisualSize300 => "visual-size-300",
    VisualSize400 => "visual-size-400",
    VisualSize500 => "visual-size-500",
    VisualSize600 => "visual-size-600",
    VisualSize700 => "visual-size-700",
    VisualSize800 => "visual-size-800",
    VisualSize900 => "visual-size-900",
    VisualSize1000 => "visual-size-1000",
    BackgroundBaseColor => "background-base-color",
    BackgroundLayer1Color => "background-layer-1-color",
    BackgroundLayer2Color => "background-layer-2-color",
    Black => "black",
    BorderWidth100 => "border-width-100",
    BorderWidth200 => "border-width-200",
    BorderWidth400 => "border-width-400",
    BreadcrumbsHeight => "breadcrumbs-height",
    BreadcrumbsHeightCompact => "breadcrumbs-height-compact",
    BreadcrumbsStartEdgeToText => "breadcrumbs-start-edge-to-text",
    ButtonMinimumWidthMultiplier => "button-minimum-width-multiplier",
    CardMinimumWidth => "card-minimum-width",
    CeleryVisualColor => "celery-visual-color",
    ChartreuseVisualColor => "chartreuse-visual-color",
    CheckboxControlSizeExtraLarge => "checkbox-control-size-extra-large",
    CheckboxControlSizeLarge => "checkbox-control-size-large",
    CheckboxControlSizeMedium => "checkbox-control-size-medium",
    CheckboxControlSizeSmall => "checkbox-control-size-small",
    CoachIndicatorCollapsedGap => "coach-indicator-collapsed-gap",
    CoachIndicatorCollapsedRingRoundingIncrement => "coach-indicator-collapsed-ring-rounding-increment",
    CoachIndicatorCollapsedRingThickness => "coach-indicator-collapsed-ring-thickness",
    CoachIndicatorColor => "coach-indicator-color",
    CoachIndicatorOpacity => "coach-indicator-opacity",
    CoachMarkBodyFontSize => "coach-mark-body-font-size",
    CoachMarkEdgeToContent => "coach-mark-edge-to-content",
    CoachMarkMaximumWidth => "coach-mark-maximum-width",
    CoachMarkMinimumWidth => "coach-mark-minimum-width",
    CoachMarkPaginationBodyFontSize => "coach-mark-pagination-body-font-size",
    CoachMarkPaginationColor => "coach-mark-pagination-color",
    CoachMarkTitleFontSize => "coach-mark-title-font-size",
    ColorAreaBorderWidth => "color-area-border-width",
    ColorAreaHeight => "color-area-height",
    ColorAreaWidth => "color-area-width",
    ColorControlTrackWidth => "color-control-track-width",
    ColorHandleBorderWidth => "color-handle-border-width",
    ColorHandleInnerBorderColor => "color-handle-inner-border-color",
    ColorHandleInnerBorderOpacity => "color-handle-inner-border-opacity",
    ColorHandleInnerBorderWidth => "color-handle-inner-border-width",
    ColorHandleOuterBorderColor => "color-handle-outer-border-color",
    ColorHandleOuterBorderOpacity => "color-handle-outer-border-opacity",
    ColorHandleOuterBorderWidth => "color-handle-outer-border-width",
    ColorHandleSize => "color-handle-size",
    ColorHandleSizeKeyFocus => "color-handle-size-key-focus",
    ColorLoupeBottomToColorHandle => "color-loupe-bottom-to-color-handle",
    ColorLoupeDropShadowBlur => "color-loupe-drop-shadow-blur",
    ColorLoupeDropShadowColor => "color-loupe-drop-shadow-color",
    ColorLoupeDropShadowY => "color-loupe-drop-shadow-y",
    ColorLoupeHeight => "color-loupe-height",
    ColorLoupeInnerBorder => "color-loupe-inner-border",
    ColorLoupeInnerBorderWidth => "color-loupe-inner-border-width",
    ColorLoupeOuterBorder => "color-loupe-outer-border",
    ColorLoupeOuterBorderWidth => "color-loupe-outer-border-width",
    ColorLoupeWidth => "color-loupe-width",
    ColorSliderBorderWidth => "color-slider-border-width",
    ColorWheelColorAreaMargin => "color-wheel-color-area-margin",
    ColorWheelWidth => "color-wheel-width",
    ComponentEdgeToText100 => "component-edge-to-text-100",
    ComponentEdgeToText200 => "component-edge-to-text-200",
    ComponentEdgeToText300 => "component-edge-to-text-300",
    ComponentEdgeToText75 => "component-edge-to-text-75",
    ComponentHeight100 => "component-height-100",
    ComponentHeight200 => "component-height-200",
    ComponentHeight300 => "component-height-300",
    ComponentHeight75 => "component-height-75",
    ComponentPillEdgeToText100 => "component-pill-edge-to-text-100",
    ComponentPillEdgeToText200 => "component-pill-edge-to-text-200",
    ComponentPillEdgeToText300 => "component-pill-edge-to-text-300",
    ComponentPillEdgeToText75 => "component-pill-edge-to-text-75",
    ContextualHelpBodyFontSize => "contextual-help-body-font-size",
    ContextualHelpMinimumWidth => "contextual-help-minimum-width",
    ContextualHelpTitleFontSize => "contextual-help-title-font-size",
    CornerRadius100 => "corner-radius-100",
    CornerRadius200 => "corner-radius-200",
    CornerRadius300 => "corner-radius-300",
    CornerRadius75 => "corner-radius-75",
    CrossIconSize100 => "cross-icon-size-100",
    CrossIconSize200 => "cross-icon-size-200",
    CrossIconSize300 => "cross-icon-size-300",
    CrossIconSize75 => "cross-icon-size-75",
    DashIconSize100 => "dash-icon-size-100",
    DashIconSize200 => "dash-icon-size-200",
    DashIconSize300 => "dash-icon-size-300",
    DashIconSize75 => "dash-icon-size-75",
    DetailColor => "detail-color",
    DisabledBackgroundColor => "disabled-background-color",
    DisabledBorderColor => "disabled-border-color",
    DisabledContentColor => "disabled-content-color",
    DisabledStaticBlackContentColor => "disabled-static-black-content-color",
    DisabledStaticWhiteContentColor => "disabled-static-white-content-color",
    DropShadowBlur => "drop-shadow-blur",
    DropShadowColor => "drop-shadow-color",
    DropShadowElevatedColor => "drop-shadow-elevated-color",
    DropShadowX => "drop-shadow-x",
    DropShadowY => "drop-shadow-y",
    DropZoneBackgroundColor => "drop-zone-background-color",
    DropZoneBackgroundColorOpacity => "drop-zone-background-color-opacity",
    DropZoneBodyFontSize => "drop-zone-body-font-size",
    DropZoneBorderDashGap => "drop-zone-border-dash-gap",
    DropZoneBorderDashLength => "drop-zone-border-dash-length",
    DropZoneTitleFontSize => "drop-zone-title-font-size",
    DropZoneWidth => "drop-zone-width",
    FocusIndicatorColor => "focus-indicator-color",
    FontSize25 => "font-size-25",
    FontSize100 => "font-size-100",
    FontSize200 => "font-size-200",
    FontSize300 => "font-size-300",
    FontSize400 => "font-size-400",
    FontSize500 => "font-size-500",
    FontSize600 => "font-size-600",
    FontSize700 => "font-size-700",
    FontSize800 => "font-size-800",
    FontSize900 => "font-size-900",
    FontSize1000 => "font-size-1000",
    FontSize1100 => "font-size-1100",
    FontSize1200 => "font-size-1200",
    FontSize1300 => "font-size-1300",
    FontSize1400 => "font-size-1400",
    FontSize1500 => "font-size-1500",
    Spacing85 => "spacing-85",
    Spacing350 => "spacing-350",
    Spacing400 => "spacing-400",
    CornerRadius700 => "corner-radius-700",
    CornerRadius800 => "corner-radius-800",
    Size350 => "size-350",
    Size400 => "size-400",
    Size75 => "size-75",
    ContainerPadding3xLarge => "container-padding-3x-large",
    StandardPanelGripperColor => "standard-panel-gripper-color",
    StandardPanelGripperColorDrag => "standard-panel-gripper-color-drag",
    ListItemPaddingHorizontal => "list-item-padding-horizontal",
    BaseGapMedium => "base-gap-medium",
    StackItemMinimumPaddingVertical => "stack-item-minimum-padding-vertical",
    StackItemHeaderMinimumWidth => "stack-item-header-minimum-width",
    StackItemBackgroundColorHover => "stack-item-background-color-hover",
    StackItemBackgroundColorDown => "stack-item-background-color-down",
    StackItemBackgroundColorKeyFocus => "stack-item-background-color-key-focus",
    StackItemSelectedBackgroundColorDefault => "stack-item-selected-background-color-default",
    StackItemSelectedBackgroundColorHover => "stack-item-selected-background-color-hover",
    StackItemSelectedBackgroundColorDown => "stack-item-selected-background-color-down",
    StackItemSelectedBackgroundColorKeyFocus => "stack-item-selected-background-color-key-focus",
    FontSize75 => "font-size-75",
    FuchsiaVisualColor => "fuchsia-visual-color",
    Gray100 => "gray-100",
    Gray1000 => "gray-1000",
    Gray200 => "gray-200",
    Gray25 => "gray-25",
    Gray300 => "gray-300",
    Gray400 => "gray-400",
    Gray50 => "gray-50",
    Gray500 => "gray-500",
    Gray600 => "gray-600",
    Gray700 => "gray-700",
    Gray75 => "gray-75",
    Gray800 => "gray-800",
    Gray900 => "gray-900",
    IconColorInverse => "icon-color-inverse",
    IllustratedMessageLargeBodyFontSize => "illustrated-message-large-body-font-size",
    IllustratedMessageLargeCjkTitleFontSize => "illustrated-message-large-cjk-title-font-size",
    IllustratedMessageLargeTitleFontSize => "illustrated-message-large-title-font-size",
    IllustratedMessageMaximumWidth => "illustrated-message-maximum-width",
    IllustratedMessageMediumBodyFontSize => "illustrated-message-medium-body-font-size",
    IllustratedMessageMediumCjkTitleFontSize => "illustrated-message-medium-cjk-title-font-size",
    IllustratedMessageMediumTitleFontSize => "illustrated-message-medium-title-font-size",
    IllustratedMessageSmallBodyFontSize => "illustrated-message-small-body-font-size",
    IllustratedMessageSmallCjkTitleFontSize => "illustrated-message-small-cjk-title-font-size",
    IllustratedMessageSmallTitleFontSize => "illustrated-message-small-title-font-size",
    InFieldButtonEdgeToFillExtraLarge => "in-field-button-edge-to-fill-extra-large",
    InFieldButtonEdgeToFillLarge => "in-field-button-edge-to-fill-large",
    InFieldButtonEdgeToFillMedium => "in-field-button-edge-to-fill-medium",
    InFieldButtonEdgeToFillSmall => "in-field-button-edge-to-fill-small",
    IndigoVisualColor => "indigo-visual-color",
    InformativeBackgroundColorDefault => "informative-background-color-default",
    InformativeSubtleBackgroundColorDefault => "informative-subtle-background-color-default",
    InformativeVisualColor => "informative-visual-color",
    ListViewEndEdgeToContent => "list-view-end-edge-to-content",
    ListViewItemTopCornerRadius => "list-view-item-top-corner-radius",
    ListViewMinimumHeight => "list-view-minimum-height",
    ListViewMinimumWidth => "list-view-minimum-width",
    MagentaVisualColor => "magenta-visual-color",
    MenuItemBackgroundColorHover => "menu-item-background-color-hover",
    MenuItemSectionDividerHeight => "menu-item-section-divider-height",
    MeterDefaultWidth => "meter-default-width",
    MeterMaximumWidth => "meter-maximum-width",
    MeterMinimumWidth => "meter-minimum-width",
    MeterThicknessExtraLarge => "meter-thickness-extra-large",
    MeterThicknessLarge => "meter-thickness-large",
    MeterThicknessMedium => "meter-thickness-medium",
    MeterThicknessSmall => "meter-thickness-small",
    NegativeBackgroundColorDefault => "negative-background-color-default",
    NegativeBackgroundColorDown => "negative-background-color-down",
    NegativeBackgroundColorHover => "negative-background-color-hover",
    NegativeBackgroundColorKeyFocus => "negative-background-color-key-focus",
    NegativeBorderColorDefault => "negative-border-color-default",
    NegativeColor900 => "negative-color-900",
    NegativeVisualColor => "negative-visual-color",
    NeutralBackgroundColorDefault => "neutral-background-color-default",
    NeutralBackgroundColorDown => "neutral-background-color-down",
    NeutralBackgroundColorHover => "neutral-background-color-hover",
    NeutralBackgroundColorKeyFocus => "neutral-background-color-key-focus",
    NeutralBackgroundColorSelectedDefault => "neutral-background-color-selected-default",
    NeutralContentColorDefault => "neutral-content-color-default",
    NeutralContentColorDown => "neutral-content-color-down",
    NeutralContentColorHover => "neutral-content-color-hover",
    NeutralContentColorKeyFocus => "neutral-content-color-key-focus",
    NeutralSubduedBackgroundColorDefault => "neutral-subdued-background-color-default",
    NeutralSubduedContentColorDefault => "neutral-subdued-content-color-default",
    NeutralVisualColor => "neutral-visual-color",
    NoticeBackgroundColorDefault => "notice-background-color-default",
    NoticeVisualColor => "notice-visual-color",
    OverlayColor => "overlay-color",
    OverlayOpacity => "overlay-opacity",
    PopoverTipHeight => "popover-tip-height",
    PopoverTipWidth => "popover-tip-width",
    PositiveBackgroundColorDefault => "positive-background-color-default",
    PositiveVisualColor => "positive-visual-color",
    ProgressBarMaximumWidth => "progress-bar-maximum-width",
    ProgressBarMinimumWidth => "progress-bar-minimum-width",
    ProgressBarThicknessExtraLarge => "progress-bar-thickness-extra-large",
    ProgressBarThicknessLarge => "progress-bar-thickness-large",
    ProgressBarThicknessMedium => "progress-bar-thickness-medium",
    ProgressBarThicknessSmall => "progress-bar-thickness-small",
    ProgressCircleSizeLarge => "progress-circle-size-large",
    ProgressCircleSizeMedium => "progress-circle-size-medium",
    ProgressCircleSizeSmall => "progress-circle-size-small",
    ProgressCircleThicknessLarge => "progress-circle-thickness-large",
    ProgressCircleThicknessMedium => "progress-circle-thickness-medium",
    ProgressCircleThicknessSmall => "progress-circle-thickness-small",
    PurpleVisualColor => "purple-visual-color",
    RadioButtonControlSizeExtraLarge => "radio-button-control-size-extra-large",
    RadioButtonControlSizeLarge => "radio-button-control-size-large",
    RadioButtonControlSizeMedium => "radio-button-control-size-medium",
    RadioButtonControlSizeSmall => "radio-button-control-size-small",
    SeafoamVisualColor => "seafoam-visual-color",
    SelectBoxHorizontalEndToContent => "select-box-horizontal-end-to-content",
    SelectBoxHorizontalLabelToDescription => "select-box-horizontal-label-to-description",
    SelectBoxHorizontalMinimumHeight => "select-box-horizontal-minimum-height",
    SelectBoxHorizontalMinimumWidth => "select-box-horizontal-minimum-width",
    SelectBoxHorizontalStartToContent => "select-box-horizontal-start-to-content",
    SelectBoxHorizontalTopToContent => "select-box-horizontal-top-to-content",
    SelectBoxSelectedBorderColor => "select-box-selected-border-color",
    SliderControlHeightExtraLarge => "slider-control-height-extra-large",
    SliderControlHeightLarge => "slider-control-height-large",
    SliderControlHeightMedium => "slider-control-height-medium",
    SliderControlHeightSmall => "slider-control-height-small",
    SliderHandleBorderWidthDownExtraLarge => "slider-handle-border-width-down-extra-large",
    SliderHandleBorderWidthDownLarge => "slider-handle-border-width-down-large",
    SliderHandleBorderWidthDownMedium => "slider-handle-border-width-down-medium",
    SliderHandleBorderWidthDownSmall => "slider-handle-border-width-down-small",
    SliderHandleGap => "slider-handle-gap",
    SliderHandleSizeExtraLarge => "slider-handle-size-extra-large",
    SliderHandleSizeLarge => "slider-handle-size-large",
    SliderHandleSizeMedium => "slider-handle-size-medium",
    SliderHandleSizeSmall => "slider-handle-size-small",
    SliderTrackThickness => "slider-track-thickness",
    Spacing100 => "spacing-100",
    Spacing200 => "spacing-200",
    Spacing300 => "spacing-300",
    Spacing75 => "spacing-75",
    StaticWhiteTextColor => "static-white-text-color",
    StatusLightDotSizeExtraLarge => "status-light-dot-size-extra-large",
    StatusLightDotSizeLarge => "status-light-dot-size-large",
    StatusLightDotSizeMedium => "status-light-dot-size-medium",
    StatusLightDotSizeSmall => "status-light-dot-size-small",
    SwatchBorderColor => "swatch-border-color",
    SwatchSizeLarge => "swatch-size-large",
    SwatchSizeMedium => "swatch-size-medium",
    SwatchSizeSmall => "swatch-size-small",
    SwitchControlHeightExtraLarge => "switch-control-height-extra-large",
    SwitchControlHeightLarge => "switch-control-height-large",
    SwitchControlHeightMedium => "switch-control-height-medium",
    SwitchControlHeightSmall => "switch-control-height-small",
    SwitchControlWidthExtraLarge => "switch-control-width-extra-large",
    SwitchControlWidthLarge => "switch-control-width-large",
    SwitchControlWidthMedium => "switch-control-width-medium",
    SwitchControlWidthSmall => "switch-control-width-small",
    TabItemCompactHeightMedium => "tab-item-compact-height-medium",
    TabItemHeightMedium => "tab-item-height-medium",
    TabSelectionIndicatorThickness => "tab-selection-indicator-thickness",
    TableBorderDividerWidth => "table-border-divider-width",
    TableRowHeightExtraLarge => "table-row-height-extra-large",
    TableRowHeightLarge => "table-row-height-large",
    TableRowHeightMedium => "table-row-height-medium",
    TableRowHeightSmall => "table-row-height-small",
    TextToVisual100 => "text-to-visual-100",
    TextToVisual200 => "text-to-visual-200",
    TextToVisual300 => "text-to-visual-300",
    TextToVisual75 => "text-to-visual-75",
    ThumbnailBorderColor => "thumbnail-border-color",
    ThumbnailBorderOpacity => "thumbnail-border-opacity",
    ThumbnailCornerRadius => "thumbnail-corner-radius",
    ThumbnailOpacityDisabled => "thumbnail-opacity-disabled",
    ThumbnailSize100 => "thumbnail-size-100",
    ThumbnailSize300 => "thumbnail-size-300",
    ThumbnailSize500 => "thumbnail-size-500",
    ThumbnailSize700 => "thumbnail-size-700",
    TitleColor => "title-color",
    ToastHeight => "toast-height",
    ToastMaximumWidth => "toast-maximum-width",
    TooltipMaximumWidth => "tooltip-maximum-width",
    TooltipTipHeight => "tooltip-tip-height",
    TooltipTipWidth => "tooltip-tip-width",
    TransparentWhite300 => "transparent-white-300",
    TransparentWhite900 => "transparent-white-900",
    TrayTopToContentArea => "tray-top-to-content-area",
    TreeViewDisclosureIndicatorWidth => "tree-view-disclosure-indicator-width",
    TreeViewLevelIncrement => "tree-view-level-increment",
    TreeViewMinimumHeight => "tree-view-minimum-height",
    TreeViewMinimumWidth => "tree-view-minimum-width",
    TreeViewRowBackgroundHover => "tree-view-row-background-hover",
    TreeViewSelectedRowBackgroundDefault => "tree-view-selected-row-background-default",
    TreeViewSelectedRowBackgroundHover => "tree-view-selected-row-background-hover",
    White => "white",
    WorkflowIconSize100 => "workflow-icon-size-100",
    WorkflowIconSize200 => "workflow-icon-size-200",
    WorkflowIconSize300 => "workflow-icon-size-300",
    WorkflowIconSize75 => "workflow-icon-size-75",
    YellowVisualColor => "yellow-visual-color",
}

/// 宣言したトークンの SDD 上の識別子と、名前からの逆引き。初回の参照で構築する。
struct Binding {
    ids: Vec<Option<TokenId>>,
    by_name: HashMap<&'static str, TokenName>,
}

fn binding() -> &'static Binding {
    static BINDING: OnceLock<Binding> = OnceLock::new();
    BINDING.get_or_init(|| Binding {
        ids: TokenName::ALL
            .iter()
            .map(|token| sdd_token_by_name(token.name()))
            .collect(),
        by_name: TokenName::ALL
            .iter()
            .map(|&token| (token.name(), token))
            .collect(),
    })
}

/// SDD 上の名前から宣言済みのトークンを引く。未宣言の名前は `None`。
#[must_use]
pub fn token_by_name(name: &str) -> Option<TokenName> {
    binding().by_name.get(name).copied()
}

/// 配色とスケールでの値。複合値と未解決は `None`。コントラストは常に `regular`。
#[must_use]
pub fn resolve(token: TokenName, theme: Theme, scale: Scale) -> Option<TokenValue> {
    let id = binding().ids.get(token as usize).copied().flatten()?;
    contixion_design_data::resolve(
        id,
        ModeContext {
            color_scheme: theme.color_scheme(),
            scale,
            contrast: Contrast::Regular,
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn declared_names_are_unique() {
        assert_eq!(binding().by_name.len(), TokenName::ALL.len());
    }

    #[test]
    fn every_declared_name_binds_to_an_sdd_token() {
        let unbound: Vec<&str> = TokenName::ALL
            .iter()
            .zip(&binding().ids)
            .filter(|(_, id)| id.is_none())
            .map(|(token, _)| token.name())
            .collect();
        assert!(unbound.is_empty(), "{unbound:?}");
    }

    #[test]
    fn lookup_round_trips() {
        for &token in TokenName::ALL {
            assert_eq!(token_by_name(token.name()), Some(token));
        }
        assert_eq!(token_by_name("no-such-token"), None);
    }

    #[test]
    fn cjk_typography_tokens_follow_scale() {
        // SDD の desktop / mobile 値。`cjk` の段で使う添字と行の高さ。
        let lengths = [
            (TokenName::FontSize25, 10.0, 12.0),
            (TokenName::FontSize800, 32.0, 39.0),
            (TokenName::FontSize1000, 40.0, 49.0),
            (TokenName::FontSize1200, 51.0, 62.0),
            (TokenName::FontSize1400, 65.0, 79.0),
            (
                TokenName::IllustratedMessageSmallCjkTitleFontSize,
                14.0,
                15.0,
            ),
            (
                TokenName::IllustratedMessageMediumCjkTitleFontSize,
                18.0,
                19.0,
            ),
            (
                TokenName::IllustratedMessageLargeCjkTitleFontSize,
                20.0,
                22.0,
            ),
        ];
        for (token, desktop, mobile) in lengths {
            assert_eq!(
                resolve(token, Theme::Light, Scale::Desktop),
                Some(TokenValue::Length(desktop)),
                "{token:?}"
            );
            assert_eq!(
                resolve(token, Theme::Light, Scale::Mobile),
                Some(TokenValue::Length(mobile)),
                "{token:?}"
            );
        }
        for (token, value) in [
            (TokenName::CjkLineHeight100, 1.5),
            (TokenName::CjkLineHeight200, 1.7),
        ] {
            for scale in [Scale::Desktop, Scale::Mobile] {
                assert_eq!(
                    resolve(token, Theme::Light, scale),
                    Some(TokenValue::Number(value)),
                    "{token:?}"
                );
            }
        }
        for token in [TokenName::DetailColor, TokenName::TitleColor] {
            let light = resolve(token, Theme::Light, Scale::Desktop);
            let dark = resolve(token, Theme::Dark, Scale::Desktop);
            assert!(matches!(light, Some(TokenValue::Color(..))), "{token:?}");
            assert_ne!(light, dark, "{token:?}");
        }
    }

    #[test]
    fn values_follow_scale_and_theme() {
        assert_eq!(
            resolve(TokenName::ComponentHeight100, Theme::Light, Scale::Desktop),
            Some(TokenValue::Length(32.0))
        );
        assert_eq!(
            resolve(TokenName::ComponentHeight100, Theme::Light, Scale::Mobile),
            Some(TokenValue::Length(40.0))
        );
        let light = resolve(TokenName::Gray100, Theme::Light, Scale::Desktop);
        let dark = resolve(TokenName::Gray100, Theme::Dark, Scale::Desktop);
        assert!(matches!(light, Some(TokenValue::Color(..))));
        assert_ne!(light, dark);
    }
}
