use accesskit::Role;

use super::state::TagFieldState;
use crate::common::token_length;
use crate::labelled::{Caption, labelled};
use crate::tokens::{Scale, Theme};
use crate::view::{self, FieldStyle, View};

impl TagFieldState {
    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let size = self.step();
        let disabled = self.options.is_disabled;
        let style = FieldStyle {
            size,
            height: self.min_height(scale),
            disabled,
            invalid: false,
            quiet: false,
            hovered: self.hovered,
            focused: self.focused,
            pill: false,
        };
        let body = view::field(theme, scale, &style)
            .aria(self.aria())
            .min_width(token_length("tag-field-minimum-width", scale, 128.0))
            .width(self.default_width(scale))
            .with(self.tags.view(theme, scale))
            .with(view::text_edit(
                &self.input,
                &self.placeholder,
                size,
                disabled,
                self.focused,
                theme,
                scale,
            ));
        let labelled = labelled(
            &Caption {
                label: self.label.as_deref(),
                hide_label: self.options.hide_label,
                side: false,
                required: false,
                disabled,
                invalid: false,
                size,
                description: self.description.as_deref(),
                error_message: None,
            },
            body,
            theme,
            scale,
        );
        let matches = self.matches();
        if !self.open || matches.is_empty() {
            return labelled;
        }
        // 開いている候補を欄の下に組む。浮かせる配置はホストの層が行う。
        let rows = matches.iter().enumerate().map(|(index, &suggestion)| {
            let label = &self.suggestions[suggestion];
            let row = View::row()
                .pad_x(12.0)
                .min_height(self.min_height(scale))
                .align_center()
                .with(View::text(
                    label.clone(),
                    view::font(size, scale),
                    400.0,
                    view::content_color(theme, scale, disabled),
                ));
            if self.focused_suggestion == Some(index) {
                row.fill(view::token_color(
                    "menu-item-background-color-hover",
                    theme,
                    scale,
                ))
            } else {
                row
            }
        });
        View::column().gap(4.0).with(labelled).with(
            view::surface(theme, scale)
                .aria(view::Aria::new(Role::ListBox))
                .pad_y(4.0)
                .with_all(rows),
        )
    }
}
