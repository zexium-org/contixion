//! 挙動テスト。仕様表の操作列をウィジェットの Reducer へ適用し、状態を照合する。

mod collections;
mod containers;
mod controls;
mod groups;
mod helpers;
mod menus;
mod misc;
pub mod scenarios;
mod scroll;

use collections::{
    behavior_color_area, behavior_color_field, behavior_color_slider, behavior_color_wheel,
    behavior_list_view, behavior_swatch, behavior_swatch_group, behavior_tabs, behavior_top_nav,
    behavior_tree_view,
};
use containers::{
    behavior_accordion, behavior_avatar, behavior_breadcrumbs, behavior_card, behavior_dialog,
    behavior_sidenav, behavior_split_view, behavior_table, behavior_toast, behavior_tray,
};
use controls::{
    behavior_action_button, behavior_button, behavior_checkbox, behavior_link,
    behavior_number_field, behavior_overlay, behavior_popover, behavior_progress_bar,
    behavior_progress_circle, behavior_radio, behavior_search, behavior_slider, behavior_switch,
    behavior_text_field, behavior_tooltip,
};
use groups::{
    behavior_action_bar, behavior_action_group, behavior_button_group, behavior_close_button,
    behavior_dropzone, behavior_level_meter, behavior_meter, behavior_range_slider,
};
pub use helpers::call;
use menus::{
    behavior_action_menu, behavior_combobox, behavior_context_menu, behavior_menu,
    behavior_menu_bar, behavior_picker, behavior_tag_field,
};
use misc::{
    behavior_alert_banner, behavior_alert_dialog, behavior_coachmark, behavior_color_handle,
    behavior_color_loupe, behavior_contextual_help, behavior_field_group, behavior_infield_button,
    behavior_modal, behavior_tags, behavior_thumbnail, behavior_underlay,
};
use scroll::behavior_scroll_view;

use crate::schema::{BehaviorFailure, Spec};
use crate::showcase;

/// 挙動テストを実行する。
#[must_use]
pub fn run_behavior_tests(spec: &Spec) -> Vec<BehaviorFailure> {
    let mut failures = Vec::new();

    for b in &spec.behaviors {
        if !showcase::run(spec.meta.component.as_str(), b, &mut failures) {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: format!("挙動の標準内容が未登録です: {}", spec.meta.component),
            });
        }
    }

    failures
}
