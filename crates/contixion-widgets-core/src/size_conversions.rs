//! `Size` と、生成された段階別 size 列挙体の相互変換。
//!
//! 孤児規則により、`From` の実装は `Size` を定義する本 crate に置く。

use contixion_design_data::components::{
    AccordionSize, ActionButtonSize, ActionGroupSize, BadgeSize, ButtonGroupSize, ButtonSize,
    CheckboxSize, CloseButtonSize, ComboBoxSize, DatePickerSize, DividerSize, FieldLabelSize,
    HelpTextSize, MenuSize, MeterSize, NumberFieldSize, PickerSize, ProgressBarSize,
    ProgressCircleSize, RadioButtonSize, RadioGroupSize, RatingSize, SearchFieldSize,
    SegmentedControlSize, SliderSize, StatusLightSize, SteplistSize, SwatchGroupSize, SwatchSize,
    SwitchSize, TableSize, TagFieldSize, TagGroupSize, TagSize, TextAreaSize, TextFieldSize,
};

use crate::common::Size;

/// `Size` と、生成された 4 段階 (`S`, `M`, `L`, `Xl`) の size 列挙体の相互変換を実装する。
macro_rules! impl_size_conversions {
    ($generated:ident) => {
        impl From<$crate::common::Size> for $generated {
            fn from(size: $crate::common::Size) -> Self {
                match size {
                    $crate::common::Size::S => Self::S,
                    $crate::common::Size::M => Self::M,
                    $crate::common::Size::L => Self::L,
                    $crate::common::Size::XL => Self::Xl,
                }
            }
        }

        impl From<$generated> for $crate::common::Size {
            fn from(size: $generated) -> Self {
                match size {
                    $generated::S => Self::S,
                    $generated::M => Self::M,
                    $generated::L => Self::L,
                    $generated::Xl => Self::XL,
                }
            }
        }
    };
}

impl_size_conversions!(AccordionSize);
impl_size_conversions!(ActionGroupSize);
impl_size_conversions!(BadgeSize);
impl_size_conversions!(ButtonGroupSize);
impl_size_conversions!(ButtonSize);
impl_size_conversions!(CheckboxSize);
impl_size_conversions!(DatePickerSize);
impl_size_conversions!(RadioGroupSize);
impl_size_conversions!(SegmentedControlSize);
impl_size_conversions!(TextAreaSize);
impl_size_conversions!(CloseButtonSize);
impl_size_conversions!(ComboBoxSize);
impl_size_conversions!(FieldLabelSize);
impl_size_conversions!(HelpTextSize);
impl_size_conversions!(MenuSize);
impl_size_conversions!(MeterSize);
impl_size_conversions!(NumberFieldSize);
impl_size_conversions!(PickerSize);
impl_size_conversions!(ProgressBarSize);
impl_size_conversions!(RadioButtonSize);
impl_size_conversions!(SearchFieldSize);
impl_size_conversions!(StatusLightSize);
impl_size_conversions!(SwitchSize);
impl_size_conversions!(TableSize);
impl_size_conversions!(TextFieldSize);
impl_size_conversions!(SteplistSize);

impl From<Size> for ActionButtonSize {
    fn from(size: Size) -> Self {
        match size {
            Size::S => Self::S,
            Size::M => Self::M,
            Size::L => Self::L,
            Size::XL => Self::Xl,
        }
    }
}

impl From<ActionButtonSize> for Size {
    fn from(size: ActionButtonSize) -> Self {
        match size {
            ActionButtonSize::Xs | ActionButtonSize::S => Self::S,
            ActionButtonSize::M => Self::M,
            ActionButtonSize::L => Self::L,
            ActionButtonSize::Xl => Self::XL,
        }
    }
}

impl From<Size> for DividerSize {
    fn from(size: Size) -> Self {
        match size {
            Size::S => Self::S,
            Size::M => Self::M,
            Size::L | Size::XL => Self::L,
        }
    }
}

impl From<Size> for ProgressCircleSize {
    fn from(size: Size) -> Self {
        match size {
            Size::S => Self::S,
            Size::M => Self::M,
            Size::L | Size::XL => Self::L,
        }
    }
}

impl From<ProgressCircleSize> for Size {
    fn from(size: ProgressCircleSize) -> Self {
        match size {
            ProgressCircleSize::S => Self::S,
            ProgressCircleSize::M => Self::M,
            ProgressCircleSize::L => Self::L,
        }
    }
}

impl From<Size> for SliderSize {
    fn from(size: Size) -> Self {
        match size {
            Size::S => Self::S,
            Size::M => Self::M,
            Size::L => Self::L,
            Size::XL => Self::Xl,
        }
    }
}

/// SDD の deprecated 値 (`Small` など) は、置換先の値 (`S` など) と同じ段階へ写す。
impl From<SliderSize> for Size {
    fn from(size: SliderSize) -> Self {
        match size {
            SliderSize::S | SliderSize::Small => Self::S,
            SliderSize::M | SliderSize::Medium => Self::M,
            SliderSize::L | SliderSize::Large => Self::L,
            SliderSize::Xl | SliderSize::ExtraLarge => Self::XL,
        }
    }
}

impl From<Size> for SwatchGroupSize {
    fn from(s: Size) -> Self {
        match s {
            Size::S => Self::S,
            Size::M => Self::M,
            Size::L | Size::XL => Self::L,
        }
    }
}

impl From<Size> for SwatchSize {
    fn from(s: Size) -> Self {
        match s {
            Size::S => Self::S,
            Size::M => Self::M,
            Size::L | Size::XL => Self::L,
        }
    }
}

impl From<Size> for TagSize {
    fn from(size: Size) -> Self {
        match size {
            Size::S => Self::S,
            Size::M => Self::M,
            Size::L | Size::XL => Self::L,
        }
    }
}

impl From<TagSize> for Size {
    fn from(size: TagSize) -> Self {
        match size {
            TagSize::S => Self::S,
            TagSize::M => Self::M,
            TagSize::L => Self::L,
        }
    }
}

impl From<Size> for TagFieldSize {
    fn from(size: Size) -> Self {
        match size {
            Size::S => Self::S,
            Size::M => Self::M,
            Size::L | Size::XL => Self::L,
        }
    }
}

impl From<TagFieldSize> for Size {
    fn from(size: TagFieldSize) -> Self {
        match size {
            TagFieldSize::S => Self::S,
            TagFieldSize::M => Self::M,
            TagFieldSize::L => Self::L,
        }
    }
}

impl From<Size> for RatingSize {
    fn from(size: Size) -> Self {
        match size {
            Size::S => Self::S,
            Size::M | Size::L | Size::XL => Self::M,
        }
    }
}

impl From<RatingSize> for Size {
    fn from(size: RatingSize) -> Self {
        match size {
            RatingSize::S => Self::S,
            RatingSize::M => Self::M,
        }
    }
}

impl From<Size> for TagGroupSize {
    fn from(size: Size) -> Self {
        match size {
            Size::S => Self::S,
            Size::M => Self::M,
            Size::L | Size::XL => Self::L,
        }
    }
}

impl From<TagGroupSize> for Size {
    fn from(size: TagGroupSize) -> Self {
        match size {
            TagGroupSize::S => Self::S,
            TagGroupSize::M => Self::M,
            TagGroupSize::L => Self::L,
        }
    }
}
