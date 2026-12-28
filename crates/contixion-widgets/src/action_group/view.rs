use contixion_design_data::components::ActionGroupPart;

use super::state::ActionGroupState;
use crate::tokens::{Scale, Theme};
use crate::view::{Measure, View};

impl ActionGroupState {
    /// 利用可能幅で判定してから描く。状態は変えない (`fit` の純粋版)。
    #[must_use]
    pub fn view_with(
        &self,
        theme: Theme,
        scale: Scale,
        measure: Measure<'_>,
        available_width: f32,
    ) -> View {
        let mut fitted = self.clone();
        fitted.fit(scale, measure, available_width);
        fitted.view(theme, scale)
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let shown = self.shown_count();
        let button_shown = self.shows_overflow_button();
        // `compact` の角丸は、実際に並ぶ列 (項目 + overflow ボタン) の両端だけに残す。
        let last = (shown + usize::from(button_shown)).saturating_sub(1);
        let items = (0..shown).map(|index| {
            let button = self.item_button(index);
            let radius = button.corner_radius(scale);
            let mut view = button.view(theme, scale);
            if self.is_justified {
                view = view.grow(1.0);
            }
            if self.is_compact() && !self.is_quiet {
                view = view.radii(self.joined_radii(radius, index, last));
            }
            view
        });
        let group = if self.is_vertical() {
            View::column()
        } else {
            View::row()
        }
        .target(ActionGroupPart::Container as u32);
        let mut group = group.gap(self.gap(scale)).with_all(items);
        if button_shown {
            let button = self.overflow_button();
            let radius = button.corner_radius(scale);
            let mut view = button.view(theme, scale).aria(self.overflow_aria());
            if self.is_compact() && !self.is_quiet {
                view = view.radii(self.joined_radii(radius, shown, last));
            }
            group = group.with(view);
        }
        let group = if self.is_justified {
            group.grow(1.0)
        } else {
            group
        };
        if button_shown && self.is_menu_open {
            // 開いているメニューを組の下に組む。浮かせる配置はホストの層が行う。
            View::column()
                .gap(4.0)
                .with(group)
                .with(self.overflow_menu().view(theme, scale))
        } else {
            group
        }
    }
}
