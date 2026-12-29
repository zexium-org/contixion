use contixion_core::Reducer;

use crate::tokens::Scale;
use crate::widgets::{
    ActionBar, ActionBarAction, ActionBarState, Card, CardAction, CardState, Checkbox,
    CheckboxAction, CheckboxState, CloseButton, CloseButtonAction, CloseButtonState, ColorArea,
    ColorAreaAction, ColorAreaState, ColorSlider, ColorSliderAction, ColorSliderState, ColorWheel,
    ColorWheelAction, ColorWheelState, DatePicker, DatePickerAction, DatePickerState, Dialog,
    DialogAction, DialogState, Disclosure, DisclosureAction, DisclosureState, InfieldButton,
    InfieldButtonAction, InfieldButtonState, Meter, MeterAction, MeterState, NumberField,
    NumberFieldAction, NumberFieldState, Overlay, OverlayAction, OverlayState, Popover,
    PopoverAction, PopoverState, ProgressBar, ProgressBarAction, ProgressBarState, ProgressCircle,
    ProgressCircleAction, ProgressCircleState, Radio, RadioAction, RadioState, RangeSlider,
    RangeSliderAction, RangeSliderState, Search, SearchAction, SearchState, SelectBox,
    SelectBoxAction, SelectBoxState, Slider, SliderAction, SliderState, SplitView, SplitViewAction,
    SplitViewState, Swatch, SwatchAction, SwatchState, Switch, SwitchAction, SwitchState, Toast,
    ToastAction, ToastState, Tooltip, TooltipAction, TooltipState, Tray, TrayAction, TrayState,
};
use contixion_layout::LayoutRect;

use super::ordinal::{fraction, turn_at};

/// 右端の操作ボタンを押せる文字入力欄。
pub trait SidePress {
    /// 端のボタンが押された。`upper` は上半分。押下を消費したら `true`。
    fn press_side(&mut self, upper: bool) -> bool;
}

impl SidePress for SearchState {
    fn press_side(&mut self, _upper: bool) -> bool {
        let clearable = !self.input.text.is_empty();
        if clearable {
            let _ = Search.reduce(self, SearchAction::Clear);
        }
        clearable
    }
}

impl SidePress for DatePickerState {
    fn press_side(&mut self, _upper: bool) -> bool {
        let _ = DatePicker.reduce(self, DatePickerAction::ToggleOpen);
        true
    }
}

impl SidePress for NumberFieldState {
    fn press_side(&mut self, upper: bool) -> bool {
        let action = if upper {
            NumberFieldAction::StepUp
        } else {
            NumberFieldAction::StepDown
        };
        let _ = NumberField.reduce(self, action);
        true
    }
}

/// 押下の解放で状態が切り替わるウィジェット。
pub trait Activatable {
    fn activate(&mut self);
}

/// 領域内のポインタ位置から値が決まるウィジェット。
pub trait Draggable {
    /// 値を決める領域の項目。`None` はウィジェット全体。
    fn area_item(&self) -> Option<usize> {
        None
    }

    /// `area` は `area_item` が指す矩形、`[x, y]` はポインタ位置 (同じ単位)。
    fn drag_to(&mut self, area: LayoutRect, point: [f32; 2], scale: Scale);
}

macro_rules! impl_activatable {
    ($state:ty, $reducer:ident, $action:expr) => {
        impl Activatable for $state {
            fn activate(&mut self) {
                let _ = $reducer.reduce(self, $action);
            }
        }
    };
    ($state:ty, $reducer:ident, $action:ident, $open:ident => $on:ident, $off:ident) => {
        impl Activatable for $state {
            fn activate(&mut self) {
                let action = if self.$open {
                    $action::$on
                } else {
                    $action::$off
                };
                let _ = $reducer.reduce(self, action);
            }
        }
    };
}

impl_activatable!(CheckboxState, Checkbox, CheckboxAction::Toggle);
impl_activatable!(RadioState, Radio, RadioAction::Select);
impl_activatable!(SwitchState, Switch, SwitchAction::Toggle);
impl_activatable!(OverlayState, Overlay, OverlayAction::Toggle);
impl_activatable!(PopoverState, Popover, PopoverAction::Toggle);
impl_activatable!(TooltipState, Tooltip, TooltipAction::Toggle);
impl_activatable!(ActionBarState, ActionBar, ActionBarAction::Open);
impl_activatable!(CardState, Card, CardAction::ToggleSelected);
impl_activatable!(SwatchState, Swatch, SwatchAction::ToggleSelected);
impl_activatable!(CloseButtonState, CloseButton, CloseButtonAction::Click);
impl_activatable!(SelectBoxState, SelectBox, SelectBoxAction::Activate);
impl_activatable!(
    InfieldButtonState,
    InfieldButton,
    InfieldButtonAction::Click
);
impl_activatable!(DisclosureState, Disclosure, DisclosureAction::Toggle);
impl_activatable!(DialogState, Dialog, DialogAction, open => Dismiss, Open);
impl_activatable!(ToastState, Toast, ToastAction, open => Close, Open);
impl_activatable!(TrayState, Tray, TrayAction, open => Close, Open);

impl Draggable for NumberFieldState {
    fn drag_to(&mut self, _area: LayoutRect, [x, _]: [f32; 2], _scale: Scale) {
        self.scrub_to(x);
    }
}

impl Draggable for ProgressBarState {
    fn drag_to(&mut self, area: LayoutRect, [x, _]: [f32; 2], _scale: Scale) {
        let (min, max) = (self.min_value, self.max_value);
        let value = f64::from(fraction(x, area.x, area.width)).mul_add(max - min, min);
        let _ = ProgressBar.reduce(self, ProgressBarAction::SetValue(Some(value)));
    }
}

impl Draggable for ProgressCircleState {
    fn drag_to(&mut self, area: LayoutRect, [x, y]: [f32; 2], _scale: Scale) {
        let value = f64::from(turn_at(&area, x, y));
        let _ = ProgressCircle.reduce(self, ProgressCircleAction::SetValue(Some(value)));
    }
}

impl Draggable for MeterState {
    fn drag_to(&mut self, area: LayoutRect, [x, _]: [f32; 2], _scale: Scale) {
        let _ = Meter.reduce(
            self,
            MeterAction::SetProgress(fraction(x, area.x, area.width) * 100.0),
        );
    }
}

impl Draggable for ColorAreaState {
    fn drag_to(&mut self, area: LayoutRect, [x, y]: [f32; 2], _scale: Scale) {
        let action = ColorAreaAction::SetCoordinates(
            fraction(x, area.x, area.width),
            1.0 - fraction(y, area.y, area.height),
        );
        let _ = ColorArea.reduce(self, action);
    }
}

impl Draggable for ColorSliderState {
    fn drag_to(&mut self, area: LayoutRect, [x, y]: [f32; 2], _scale: Scale) {
        let value = if self.is_vertical() {
            fraction(y, area.y, area.height)
        } else {
            fraction(x, area.x, area.width)
        };
        let _ = ColorSlider.reduce(self, ColorSliderAction::SetValue(value));
    }
}

impl Draggable for ColorWheelState {
    fn drag_to(&mut self, area: LayoutRect, [x, y]: [f32; 2], _scale: Scale) {
        let _ = ColorWheel.reduce(self, ColorWheelAction::SetHue(turn_at(&area, x, y) * 360.0));
    }
}

impl Draggable for SplitViewState {
    fn drag_to(&mut self, area: LayoutRect, [x, y]: [f32; 2], _scale: Scale) {
        let position = if self.horizontal {
            fraction(y, area.y, area.height)
        } else {
            fraction(x, area.x, area.width)
        };
        let _ = SplitView.reduce(self, SplitViewAction::SetPosition(position));
    }
}

impl Draggable for SliderState {
    /// 子の 2 番目 (序数 1) がトラック。見出しが無ければ全体がトラック。
    fn area_item(&self) -> Option<usize> {
        self.bare_width.is_none().then_some(1)
    }

    fn drag_to(&mut self, area: LayoutRect, [x, _]: [f32; 2], _scale: Scale) {
        let (min, max, step) = (self.min_value, self.max_value, self.step);
        let raw = f64::from(fraction(x, area.x, area.width)).mul_add(max - min, min);
        let value = if step > 0.0 {
            ((raw - min) / step).round().mul_add(step, min)
        } else {
            raw
        };
        let _ = Slider.reduce(self, SliderAction::SetValue(value));
    }
}

impl Draggable for RangeSliderState {
    /// 子の 2 番目 (序数 1) が軌道。押下位置に近いつまみを選び、解放まで固定する。
    fn area_item(&self) -> Option<usize> {
        Some(1)
    }

    fn drag_to(&mut self, area: LayoutRect, [x, _]: [f32; 2], scale: Scale) {
        let ratio = self.ratio_at(fraction(x, area.x, area.width), scale);
        let handle = self.active.unwrap_or_else(|| self.handle_near(ratio));
        let value = self.value_at(ratio);
        let _ = RangeSlider.reduce(self, RangeSliderAction::Press(handle));
        let _ = RangeSlider.reduce(self, RangeSliderAction::set(handle, value));
    }
}
