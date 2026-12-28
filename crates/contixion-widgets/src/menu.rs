//! Menu ウィジェット (SDD 準拠) と、浮かせた Menu の階層描画。
//!
//! 項目: `Item`, `Divider`, `Section`, `Submenu` (`MenuItemKind`)。`Item` は `icon`, `shortcut`, `checked` を持てる。
//! `checked` が `Some` の項目は、実行のたびに値を反転する (`MenuItemCheckBox`)。
//!
//! 階層: `open_submenu` は開いているサブメニューの項目の経路 (外側から)。`focused` は最も内側の開いた階層の項目。
//! 項目の実行は `activated` に経路として記録する。ホストは `take_activated` で読み出す。
//!
//! キー (最も内側の階層に作用する):
//! - `ArrowDown`, `ArrowUp`: 有効な項目へ移る。端では止まる (SDD `traversal.wrap` は偽)。`Home`, `End`: 最初と最後の有効項目。
//! - `Enter`, `Space`: `focused` を実行する。`Submenu` は開く。選択は `selectionMode` に従う (下記)。
//! - `ArrowRight`: `focused` が `Submenu` なら開く。`ArrowLeft`: 最も内側のサブメニューを閉じる。根では何もしない。
//! - `Escape` と `Dismiss`: 最も内側のサブメニューを閉じる。根では `dismissed` を立て、保持する側へ閉じるよう伝える
//!   (SDD `dismiss` 遷移)。ホストは `take_dismissed` で読み出す。
//!
//! 選択 (SDD `choose`): `selectionMode` が `single` なら実行した項目だけを選択し、再実行でも解除しない
//! (`allowsEmpty` は偽)。`multiple` なら実行のたびに反転する (`allowsEmpty` は真)。`no selection` と未指定は
//! 選択を変えず、実行だけを記録する (`emitWhenNone` は `activate`)。`checked` の反転は方式によらず行う。
//! - 文字: タイプアヘッド。ラベルの先頭が一致する項目へ移る。バッファは最後の入力の 1,000 ms 後に消える。
//!
//! 長いメニュー: `max_height` を超える根の階層は `ScrollView` で包む (`levels` のみ)。ホストは `ScrollViewAction::measured`
//! の結果を `MenuAction::Scroll` で送る。キーで `focused` が動いたら `reveal_focused` を呼ぶ。サブメニューは包まない。

use std::ops::{Deref, DerefMut};
use std::time::Duration;

use crate::tokens::{Scale, Theme, TokenName, token_by_name};
use accesskit::{HasPopup, Node as AccessNode, NodeId as AccessNodeId, Role};
use contixion_core::{Effect, EffectId, Reducer};
use contixion_design_data::components::{MenuOptions, MenuSelectionMode};
use contixion_icons::IconName;
use contixion_input::Key;
use contixion_layout::compute;
use contixion_widgets_core::{MotionPreference, Presence};

use crate::common::{Size, resolve_color_or, resolve_length_or};
use crate::placement::place;
use crate::popover::PopoverPlacement;
use crate::scroll_view::{ScrollPart, ScrollView, ScrollViewAction, ScrollViewState};
use crate::selection::SelectionMode;
use crate::view::{self, Measure, View};

mod action;
mod item;
mod presence;
mod render;
mod state;

#[cfg(test)]
mod tests;

pub use action::{Menu, MenuAction};
use item::*;
pub use item::{MenuItemData, MenuItemKind};
pub use render::{MenuPart, MenuSite};
pub use state::MenuState;
