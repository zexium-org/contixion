//! `BottomNavigationAndroidState` (SDD `bottom-navigation-android` 準拠)。
//!
//! 等幅の項目を横に並べる。項目はアイコンの指示子 (選択でアクセント色の薄い地) とラベルの縦並び。

use accesskit::Role;
use contixion_icons::IconName;

use crate::tokens::{Scale, Theme};
use crate::view::{self, View};

const BAR_HEIGHT: f32 = 80.0;
const INDICATOR_SIZE: [f32; 2] = [64.0, 32.0];
const ICON_SIZE: f32 = 24.0;
const LABEL_SIZE: f32 = 12.0;
const ITEM_GAP: f32 = 4.0;
const SELECTED_ALPHA: f32 = 0.2;

#[derive(Debug, Clone, PartialEq, Eq)]
struct Destination {
    icon: IconName,
    label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BottomNavigationAndroidState {
    destinations: Vec<Destination>,
    selected: usize,
}

impl BottomNavigationAndroidState {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn with_destination(mut self, icon: IconName, label: impl Into<String>) -> Self {
        self.destinations.push(Destination {
            icon,
            label: label.into(),
        });
        self
    }

    /// 範囲外の添字は無視する。
    pub const fn select(&mut self, index: usize) {
        if index < self.destinations.len() {
            self.selected = index;
        }
    }

    #[must_use]
    pub const fn selected(&self) -> usize {
        self.selected
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::TabList
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let ink = view::content_color(theme, scale, false);
        let accent = view::accent_color(theme, scale);
        let tint = [accent[0], accent[1], accent[2], SELECTED_ALPHA];
        View::row()
            .height(BAR_HEIGHT)
            .fill(view::gray(50, theme, scale))
            .with_all(self.destinations.iter().enumerate().map(|(index, item)| {
                let selected = index == self.selected;
                let indicator = View::row()
                    .size(INDICATOR_SIZE[0], INDICATOR_SIZE[1])
                    .radius(INDICATOR_SIZE[1] / 2.0)
                    .align_center()
                    .justify_center()
                    .with(View::icon(
                        item.icon,
                        ICON_SIZE,
                        if selected { accent } else { ink },
                    ));
                let indicator = if selected {
                    indicator.fill(tint)
                } else {
                    indicator
                };
                View::column()
                    .grow(1.0)
                    .gap(ITEM_GAP)
                    .align_center()
                    .justify_center()
                    .with(indicator)
                    .with(View::text(
                        item.label.as_str(),
                        LABEL_SIZE,
                        if selected { 700.0 } else { 400.0 },
                        ink,
                    ))
            }))
    }
}
