use crate::common::Size;
use crate::infield_button::InfieldButtonState;
use crate::tokens::{Scale, Theme};
use crate::view::{self, View};
use accesskit::Role;

use super::state::ComboboxState;

impl ComboboxState {
    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let size = Size::from(self.options.size);
        let style = view::FieldStyle {
            size,
            height: self.height(scale),
            disabled: self.is_disabled,
            invalid: self.is_error,
            quiet: self.quiet,
            hovered: self.hovered,
            focused: self.focused || self.open,
            ..view::FieldStyle::default()
        };
        let field = view::field(theme, scale, &style)
            .aria(self.aria())
            .with(view::text_edit(
                &self.input,
                // 空 (`is_populated` が偽) のときだけ placeholder を薄い色で描く。
                if self.options.is_populated {
                    ""
                } else {
                    &self.placeholder
                },
                size,
                self.is_disabled,
                self.focused,
                theme,
                scale,
            ))
            .with(
                InfieldButtonState::picker()
                    .with_size(size)
                    .with_disabled(self.is_disabled || self.is_read_only())
                    .field_view(theme, scale),
            );
        let matches = self.matches();
        if !self.open || matches.is_empty() {
            return field;
        }
        // 開いている候補を欄の下に組む。浮かせる配置はホストの層が行う。
        let fs = view::font(size, scale);
        let rows = matches.iter().map(|&index| {
            let item = &self.items[index];
            let color = view::content_color(theme, scale, item.is_disabled);
            let mut label = View::column().with(View::text(item.label.clone(), fs, 400.0, color));
            if let Some(description) = &item.description {
                label = label.with(View::text(
                    description.clone(),
                    fs * 0.85,
                    400.0,
                    view::subdued_color(theme, scale),
                ));
            }
            let mut row = View::row()
                .pad_x(12.0)
                .pad_y(4.0)
                .min_height(self.height(scale))
                .gap(8.0)
                .align_center();
            if let Some(icon) = item.icon {
                row = row.with(View::icon(icon, fs * 1.2, color));
            }
            row = row.with(label);
            if self.highlighted == Some(index) && !item.is_disabled {
                row.fill(view::token_color(
                    "menu-item-background-color-hover",
                    theme,
                    scale,
                ))
            } else {
                row
            }
        });
        View::column().gap(4.0).with(field).with(
            view::surface(theme, scale)
                .aria(view::Aria::new(Role::ListBox))
                .pad_y(4.0)
                .with_all(rows),
        )
    }

    /// 欄の根から本文までの前順距離。
    #[must_use]
    pub const fn text_node() -> usize {
        1
    }

    /// 欄の根からキャレットまでの前順距離。
    #[must_use]
    pub fn caret_node(&self) -> Option<usize> {
        view::caret_offset(&self.input).map(|offset| Self::text_node() + offset)
    }
}
