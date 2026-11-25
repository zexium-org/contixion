//! 欄の外装。`field-label`、本体、`help-text` を並べる (SDD の `label-position` と補助文の規則)。
//!
//! 補助文は `is_error` で `error_message` (なければ `description`) を否定色で、そうでなければ `description` を中立色で描く。

use crate::common::Size;
use crate::field_label::FieldLabelState;
use crate::help_text::{HelpTextState, HelpTextVariant};
use crate::tokens::{Scale, Theme};
use crate::view::View;

/// 外装の入力。
#[derive(Debug, Clone, Copy)]
pub struct Caption<'a> {
    pub label: Option<&'a str>,
    pub hide_label: bool,
    /// `label-position` が `side` のとき、ラベルを本体の左に置く。
    pub side: bool,
    pub required: bool,
    pub disabled: bool,
    pub invalid: bool,
    pub size: Size,
    pub description: Option<&'a str>,
    pub error_message: Option<&'a str>,
}

impl Caption<'_> {
    fn help_text(&self) -> Option<HelpTextState> {
        let (text, variant) = if self.invalid {
            (
                self.error_message.or(self.description)?,
                HelpTextVariant::Negative,
            )
        } else {
            (self.description?, HelpTextVariant::Neutral)
        };
        let mut help = HelpTextState::new(text).with_variant(variant);
        help.options.size = self.size.into();
        help.options.is_disabled = self.disabled;
        Some(help)
    }

    fn label(&self) -> Option<FieldLabelState> {
        let text = self.label.filter(|_| !self.hide_label)?;
        let mut label = FieldLabelState::new(text);
        label.options.size = self.size.into();
        label.options.is_required = self.required;
        label.options.is_disabled = self.disabled;
        Some(label)
    }
}

/// `body` にラベルと補助文を添える。
#[must_use]
pub fn labelled(caption: &Caption<'_>, body: View, theme: Theme, scale: Scale) -> View {
    let label = caption.label().map(|label| label.view(theme, scale));
    let help = caption.help_text().map(|help| help.view(theme, scale));
    let stacked = View::column().gap(4.0).with(body).with_all(help);
    if caption.side {
        View::row().gap(12.0).with_all(label).with(stacked)
    } else {
        View::column().gap(4.0).with_all(label).with(stacked)
    }
}
