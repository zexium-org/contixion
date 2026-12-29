//! 種類から状態を引く表 `Widgets`。共通操作の既定実装を持つ。

use super::*;
use crate::host::Ui;
use crate::item::{INERT_ITEM, Part, PartSite};
use crate::pointer::{Activatable, Draggable, ItemInteractive, MenuSurface, Ordinal};
use crate::popup::Popups;
use crate::text_edit::TextEdit;
use crate::tokens::{Scale, Theme};
use crate::virtual_list::Followup;
use crate::widgets::View;
use crate::widgets::view::Built;
use crate::widgets::{ActionGroupState, Interactive, Modifiers, ScrollPart, ScrollViewAction};
use contixion_input::{Input, TextInputAction, TextInputState};
use contixion_layout::Layout;
use std::path::PathBuf;

/// 種類から状態を引く表。`widget_table!` が作る。表の上の共通操作を既定で持つ。
pub trait Widgets {
    type Slot: SlotKey;

    fn widget(&self, slot: Self::Slot) -> Option<&dyn Widget>;

    fn widget_mut(&mut self, slot: Self::Slot) -> Option<&mut dyn Widget>;

    fn ui(&self) -> &Ui<Self::Slot>;

    fn ui_mut(&mut self) -> &mut Ui<Self::Slot>;

    /// 押下・ドラッグを受けるスクロール部品の持ち主。
    fn scroll_hosts(&self) -> &'static [ScrollHost<Self::Slot>] {
        &[]
    }

    /// 欄とは別の状態が持つ候補のメニュー。
    fn menu_mut(&mut self, _slot: Self::Slot) -> Option<&mut dyn MenuSurface> {
        None
    }

    fn interactive_mut(&mut self, slot: Self::Slot) -> Option<&mut dyn Interactive> {
        self.widget_mut(slot)?.interactive()
    }

    fn activatable_mut(&mut self, slot: Self::Slot) -> Option<&mut dyn Activatable> {
        self.widget_mut(slot)?.activatable()
    }

    fn draggable_mut(&mut self, slot: Self::Slot) -> Option<&mut dyn Draggable> {
        self.widget_mut(slot)?.draggable()
    }

    fn ordinal_mut(&mut self, slot: Self::Slot) -> Option<&mut dyn Ordinal> {
        self.widget_mut(slot)?.ordinal()
    }

    fn item_mut(&mut self, slot: Self::Slot) -> Option<&mut dyn ItemInteractive> {
        self.widget_mut(slot)?.item_interactive()
    }

    fn surface_mut(&mut self, slot: Self::Slot) -> Option<&mut dyn MenuSurface> {
        if self.menu_mut(slot).is_some() {
            return self.menu_mut(slot);
        }
        self.widget_mut(slot)?.menu_surface()
    }

    /// ウィジェット全体と、項目ごとの子 (`Widget::item_children`) をヒット対象にする。
    fn target_widget(&self, slot: Self::Slot, widget: View) -> View {
        super::ops_target::target_widget(self, slot, widget)
    }

    /// `slot` のカード `card` と、その中のウィジェット `widget` をヒット対象にする。
    /// `Capability::Card` の種類はカード全体が対象で、それ以外はウィジェットが対象 (`target_widget`)。
    fn target_card(&self, slot: Self::Slot, card: View, widget: View) -> (View, View) {
        super::ops_target::target_card(self, slot, card, widget)
    }

    /// 開いているメニューの面と候補の面の複製を、基準の矩形とともに集める。基準は直前のフレームの矩形。
    fn popups(&mut self) -> Popups<Self::Slot> {
        super::ops_target::popups(self)
    }

    fn text_edit(&self, slot: Self::Slot) -> Option<&dyn TextEdit> {
        self.widget(slot)?.text_edit()
    }

    fn text_edit_mut(&mut self, slot: Self::Slot) -> Option<&mut dyn TextEdit> {
        self.widget_mut(slot)?.text_edit_mut()
    }

    fn group(&self, slot: Self::Slot) -> Option<&ActionGroupState> {
        self.widget(slot)?.group()
    }

    fn group_mut(&mut self, slot: Self::Slot) -> Option<&mut ActionGroupState> {
        self.widget_mut(slot)?.group_mut()
    }

    fn text_input(&self, slot: Self::Slot) -> Option<&TextInputState> {
        self.text_edit(slot).map(TextEdit::input)
    }

    fn send_text(&mut self, slot: Self::Slot, action: TextInputAction) {
        if let Some(edit) = self.text_edit_mut(slot) {
            edit.dispatch(action);
        }
    }

    /// `slot` の押下の解放で切り替わる状態を切り替える。持たなければ `false`。
    fn activate_widget(&mut self, slot: Self::Slot) -> bool {
        self.activatable_mut(slot)
            .map(Activatable::activate)
            .is_some()
    }

    /// `slot` を、ポインタ位置 `point` の値へ動かす。値を決める領域は `Draggable::area_item` が指す。
    fn drag_widget(&mut self, slot: Self::Slot, point: [f32; 2], scale: crate::tokens::Scale) {
        super::ops_target::drag_widget(self, slot, point, scale)
    }

    /// 押下の配送。性質から、候補の欄・項目・メニュー・行・切替の順に振り分ける。
    /// 状態で完結しない分は、アプリへの出来事として返す。
    fn press_item(&mut self, hit: Hit<Self::Slot>) -> Option<PointerEvent<Self::Slot>> {
        super::ops_target::press_item(self, hit)
    }

    /// `slot` が、子の序数で押す項目を持つか。`ordinal` か選択グループを持つ状態。
    fn has_items(&mut self, slot: Self::Slot) -> bool {
        self.ordinal_mut(slot).is_some() || self.group_mut(slot).is_some()
    }

    /// `slot` の子の `ordinal` 番目を選ぶ。持たなければ `false`。
    fn select_ordinal(&mut self, slot: Self::Slot, ordinal: usize) -> bool {
        self.ordinal_mut(slot)
            .map(|widget| widget.select_ordinal(ordinal))
            .is_some()
    }

    /// 端のボタンの押下を消費したら `true`。
    fn press_side(&mut self, slot: Self::Slot, upper: bool) -> bool {
        self.widget_mut(slot)
            .and_then(Widget::side_press)
            .is_some_and(|widget| widget.press_side(upper))
    }

    /// 候補の面が開いているか。
    fn dropdown_open(&self, slot: Self::Slot) -> bool {
        self.widget(slot)
            .and_then(Widget::dropdown)
            .is_some_and(Dropdown::is_open)
    }

    fn toggle_dropdown(&mut self, slot: Self::Slot) {
        if let Some(dropdown) = self.widget_mut(slot).and_then(Widget::dropdown_mut) {
            dropdown.toggle();
        }
        let open = self.dropdown_open(slot);
        if let Some(surface) = self.surface_mut(slot) {
            surface.set_open(open);
        }
    }

    /// 全ての面へ経過時間を流す。まだ遷移中の面があれば真を返す。
    /// 殻がフレームごとに呼ぶため、アプリ側の結線は不要。
    fn tick_surfaces(&mut self, dt: std::time::Duration) -> bool {
        let mut running = false;
        for &slot in <Self::Slot as SlotKey>::ALL {
            if let Some(surface) = self.surface_mut(slot) {
                running |= surface.tick(dt);
            }
        }
        running
    }

    /// 遷移中の面があるか。再描画周期の判定に使う。
    fn surfaces_animating(&mut self) -> bool {
        <Self::Slot as SlotKey>::ALL
            .iter()
            .any(|&slot| self.surface_mut(slot).is_some_and(|s| s.animating()))
    }

    /// ホストが保持する全スクロール (単独の `ScrollView`・一覧・表・木) へ
    /// 経過時間を流す。まだ滑走中なら真を返す。
    /// 殻がフレームごとに呼ぶため、所有者側の結線は不要。
    /// メニュー内蔵スクロールは面の `tick` (`tick_surfaces`) が進める。
    fn tick_scrolls(&mut self, dt: std::time::Duration) -> bool {
        let preference = self.ui().motion;
        let mut running = false;
        for &slot in <Self::Slot as SlotKey>::ALL {
            if let Some(scroll) = self.widget_mut(slot).and_then(Widget::scrollable) {
                running |= scroll.tick_scroll(dt, preference);
            }
        }
        running
    }

    /// 滑走中のスクロールがあるか。再描画周期の判定に使う。
    /// メニュー内蔵分は `surfaces_animating` が含む。
    fn scrolls_animating(&mut self) -> bool {
        <Self::Slot as SlotKey>::ALL.iter().any(|&slot| {
            self.widget_mut(slot)
                .and_then(Widget::scrollable)
                .is_some_and(|s| s.scroll_animating())
        })
    }

    /// 候補の面の項目 `index` を選び、欄へ確定する。
    fn select_dropdown(&mut self, slot: Self::Slot, index: usize) {
        super::ops_target::select_dropdown(self, slot, index)
    }

    /// 開いている候補の面のうち、`inside` の外にあるものを閉じる。
    fn dismiss_dropdowns(&mut self, inside: Option<Self::Slot>) {
        super::ops_target::dismiss_dropdowns(self, inside)
    }

    /// ポインタが `hot` の種類の上にあるとして、全ウィジェットのホバーを揃える。
    fn hover_all(&mut self, hot: Option<Self::Slot>) {
        super::ops_focus::hover_all(self, hot)
    }

    /// `hot` の種類の `item` だけを項目単位のホバーにし、他の項目のホバーを外す。
    fn hover_items(&mut self, hot: Option<Self::Slot>, item: Option<usize>) {
        super::ops_focus::hover_items(self, hot, item)
    }

    fn hold_widget(&mut self, slot: Self::Slot, item: Option<usize>, on: bool) {
        if let Some(widget) = self.widget_mut(slot) {
            widget.hold(item, on);
        }
    }

    /// ポインタの下のヒット対象を反映する。種類と項目のホバーを揃える。
    fn track(&mut self, hit: Option<Hit<Self::Slot>>) {
        super::ops_focus::track(self, hit)
    }

    /// 押下を捕捉して、押下状態を各ウィジェットへ送る。
    fn begin_press(&mut self, hit: Hit<Self::Slot>) {
        self.ui_mut().pressed.begin(hit.target);
        self.hold_widget(hit.slot, hit.item, true);
    }

    /// 捕捉を解いて、押下状態を戻す。捕捉していた対象と、ポインタが同じ種類の上に残っているか。
    fn end_press(&mut self) -> Option<(Hit<Self::Slot>, bool)> {
        let hit = self.ui().captured();
        let _ = self.ui_mut().pressed.end();
        let hit = hit?;
        self.hold_widget(hit.slot, hit.item, false);
        let inside = self.ui().hot == Some(hit.slot);
        Some((hit, inside))
    }

    /// 押下の解放がポインタの上で起きた。ウィジェットが受理したら `true`。
    fn clicked(&mut self, slot: Self::Slot) -> bool {
        self.widget_mut(slot).is_some_and(Widget::clicked)
    }

    /// フォーカスを `next` へ移す。変わったら `true`。
    fn set_focus(&mut self, next: Option<Self::Slot>) -> bool {
        super::ops_focus::set_focus(self, next)
    }

    fn focus_widget(&mut self, slot: Self::Slot, on: bool) {
        super::ops_focus::focus_widget(self, slot, on)
    }

    /// 押下の対象に応じた、フォーカスの移し先。フォーカスを変えない対象は `None`。
    fn press_focus_target(&self, hit: Option<Hit<Self::Slot>>) -> Option<Option<Self::Slot>> {
        super::ops_focus::press_focus_target(self, hit)
    }

    /// 押下でフォーカスを得る種類か。
    fn takes_focus(&self, slot: Self::Slot) -> bool {
        slot.can(Capability::Text) || self.holds_focus(slot)
    }

    /// 押下でフォーカスを保ち、キーを受ける種類か。選択グループか、仮想化リスト。
    fn holds_focus(&self, slot: Self::Slot) -> bool {
        slot.can(Capability::List) || slot.can(Capability::Keys) || self.group(slot).is_some()
    }

    /// フォーカス中のウィジェットへキー・文字入力を送る。消費したら `true`。
    fn widget_key(&mut self, focus: Option<Self::Slot>, input: &Input) -> bool {
        focus
            .and_then(|slot| self.widget_mut(slot))
            .is_some_and(|widget| widget.key(input))
    }

    /// ページ全体をスクロールする部品の種類。
    fn page_slot(&self) -> Option<Self::Slot> {
        self.scroll_hosts()
            .iter()
            .find(|host| host.is_page())
            .map(|host| host.slot)
    }

    /// ページ全体のスクロール部品へ `action` を送る。
    fn scroll_page(&mut self, action: ScrollViewAction) {
        if let Some(page) = self
            .page_slot()
            .and_then(|slot| self.widget_mut(slot))
            .and_then(|widget| widget.scrollable())
        {
            page.scroll(action);
        }
    }

    /// ページ全体を先頭へ戻す。
    fn scroll_page_to_top(&mut self) {
        self.scroll_page(ScrollViewAction::ScrollTo([0.0, 0.0]));
    }

    /// `slot` の持ち主 (`scroll_hosts`) が `part` に付ける `tag`。持ち主でない種類は、選べない項目の `tag`。
    fn scroll_tag(&self, slot: Self::Slot, part: ScrollPart) -> u32 {
        self.scroll_hosts()
            .iter()
            .find(|host| host.slot == slot)
            .map_or_else(
                || WidgetId::new(slot, Some(INERT_ITEM)).tag(),
                |host| host.tag(part),
            )
    }

    /// `slot` のウィジェットの部位 `part` の `tag`。`view_with` の部位の引数へ渡す。
    fn part_tag<P: Part>(&self, slot: Self::Slot, part: P) -> u32 {
        match part.site() {
            PartSite::Item(item) => WidgetId::new(slot, item).tag(),
            PartSite::Scroll(part) => self.scroll_tag(slot, part),
        }
    }

    /// `slot` の `index` 番目の項目の `tag`。
    fn item_tag(slot: Self::Slot, index: usize) -> u32 {
        WidgetId::new(slot, Some(index)).tag()
    }

    /// ページ全体のスクロール部品の窓へ `content` を入れた画面。`window` は窓の寸法 (論理 px)。
    /// ページ全体のスクロール部品を持たないアプリでは、`content` を窓の寸法の面へそのまま置く。
    fn page_body(&mut self, theme: Theme, scale: Scale, window: [f32; 2], content: View) -> View {
        super::ops_scroll::page_body(self, theme, scale, window, content)
    }

    /// 全てのスクロール部品の窓と内容の寸法を、直前の配置から測って状態へ送る。状態が変わったら `true`。
    fn measure_scrolls(&mut self, built: &Built, layout: &Layout) -> bool {
        super::ops_scroll::measure_scrolls(self, built, layout)
    }

    /// 矢印・Page キーでページ全体を縦にスクロールする。消費したら `true`。
    fn scroll_page_key(&mut self, input: &Input) -> bool {
        super::ops_scroll::scroll_page_key(self, input)
    }

    fn send_scroll(&mut self, slot: Self::Slot, action: ScrollViewAction) {
        if let Some(scroll) = self.widget_mut(slot).and_then(Widget::scrollable) {
            scroll.scroll(action);
        }
    }

    /// `hit` がスクロール部品なら、押下を処理して `true`。つまみは押した位置を記録し、トラックは 1 ページ動かす。
    fn press_scroll(&mut self, hosts: &[ScrollHost<Self::Slot>], hit: Hit<Self::Slot>) -> bool {
        super::ops_scroll::press_scroll(self, hosts, hit)
    }

    /// 押下中の `hit` がスクロールのつまみなら、ポインタ位置へ動かして `true`。
    fn drag_scroll(
        &mut self,
        hosts: &[ScrollHost<Self::Slot>],
        hit: Hit<Self::Slot>,
        pointer: [f32; 2],
    ) -> bool {
        super::ops_scroll::drag_scroll(self, hosts, hit, pointer)
    }

    fn release_scrolls(&mut self, hosts: &[ScrollHost<Self::Slot>]) {
        super::ops_scroll::release_scrolls(self, hosts)
    }

    /// `Shift` の押下状態だけを持つ修飾キー。
    fn shift_modifiers(&self) -> Modifiers {
        Modifiers {
            shift: self.ui().shift,
            ..Modifiers::default()
        }
    }

    /// 行 (または開閉記号) の押下。行を持たない `hit` は何もしない。
    fn click_row(&mut self, hit: Hit<Self::Slot>) -> Followup {
        super::ops_rows::click_row(self, hit)
    }

    /// フォーカス中のリストへキーを送る。消費しなければ `None`。
    fn key_rows(&mut self, slot: Self::Slot, input: &Input) -> Option<Followup> {
        super::ops_rows::key_rows(self, slot, input)
    }

    fn reveal_rows(&mut self, slot: Self::Slot, scale: crate::tokens::Scale) {
        super::ops_rows::reveal_rows(self, slot, scale)
    }

    /// ドラッグ中のポインタが `slot` の上端・下端から 24 px 以内なら、一覧をスクロールする。
    fn edge_scroll_rows(&mut self, slot: Self::Slot, seconds: f32, max_speed: f32) {
        super::ops_rows::edge_scroll_rows(self, slot, seconds, max_speed)
    }

    /// 内部ドラッグ中、ポインタが一覧の上にあれば、端でその一覧をスクロールする。
    fn tick_row_drag(&mut self, seconds: f32, max_speed: f32) {
        super::ops_rows::tick_row_drag(self, seconds, max_speed)
    }

    /// OS のファイルがウィンドウの上に入った (`true`) か、出た (`false`)。ファイルを受ける全部品へ伝える。
    fn file_hover(&mut self, on: bool) {
        super::ops_rows::file_hover(self, on)
    }

    /// OS のファイルが落とされた。受ける部品が受理したら `paths`、なければ空を返す。
    fn file_drop<'a>(&mut self, paths: &'a [PathBuf]) -> &'a [PathBuf] {
        super::ops_rows::file_drop(self, paths)
    }

    /// 行 `hit` の押下で、種類 `kind` の内部ドラッグの候補を作る。行を持たない `hit` は何もしない。
    /// 開始は `advance_row_drag` が移動量で決める。
    fn begin_row_drag(&mut self, hit: Hit<Self::Slot>, kind: u32) {
        super::ops_rows::begin_row_drag(self, hit, kind)
    }

    /// ポインタの移動を内部ドラッグへ伝える。ドラッグ中は、ポインタの下で荷を受ける部品だけを `drag_over` にする。
    fn advance_row_drag(&mut self) {
        super::ops_rows::advance_row_drag(self)
    }

    /// 解放で内部ドラッグを終える。ドラッグとして離したときだけ落とし先を返し、荷を受ける部品の `drag_over` は全て解く。
    fn finish_row_drag(&mut self) -> Option<DragEnd<Self::Slot>> {
        super::ops_rows::finish_row_drag(self)
    }

    /// 開閉の状態を、層へ反映する。新しく開いた面は最前面へ置く。
    fn sync_layers(&mut self) {
        super::ops_layers::sync_layers(self)
    }

    /// `hit` が属する層。トリガー自身も含める (押下で開閉を切り替えるため)。
    fn layer_of(&mut self, hit: Hit<Self::Slot>) -> Option<u32> {
        super::ops_layers::layer_of(self, hit)
    }

    fn close_surface(&mut self, slot: Self::Slot) {
        super::ops_layers::close_surface(self, slot)
    }

    /// 外側の押下で、重なりの規則が閉じた層の面を閉じる。
    fn dismiss_outside(&mut self, hit: Option<Hit<Self::Slot>>) {
        super::ops_layers::dismiss_outside(self, hit)
    }

    /// メニューの操作の後始末。実行された項目を控え、層を同期する。
    fn after_menu(&mut self) {
        super::ops_layers::after_menu(self)
    }

    /// 開いているメニュー、またはキー操作中の面へキーを送る。消費したら `true`。
    fn menu_key(&mut self, input: &Input) -> bool {
        super::ops_layers::menu_key(self, input)
    }

    /// メニューの面の項目へのホバー。引き金の項目は面へ伝える。
    fn hover_menus(&mut self, hit: Option<Hit<Self::Slot>>) {
        super::ops_layers::hover_menus(self, hit)
    }

    fn activate_menu(&mut self, hit: Hit<Self::Slot>) {
        super::ops_layers::activate_menu(self, hit)
    }

    /// 副ボタンの押下。外側を閉じ、ポインタの位置で開く面があれば開く。
    fn press_secondary(&mut self, hit: Option<Hit<Self::Slot>>) {
        super::ops_layers::press_secondary(self, hit)
    }

    /// `slot` の面を、論理 px の位置 `at` で開いて最前面へ置く。
    fn open_surface(&mut self, slot: Self::Slot, at: [f32; 2]) {
        super::ops_layers::open_surface(self, slot, at)
    }

    /// 全ての層の面を閉じ、キー操作を解除する。
    fn close_layers(&mut self) {
        super::ops_layers::close_layers(self)
    }

    /// キー操作で受ける面へ、キーを送り始める。
    fn arm_keyboard(&mut self) {
        super::ops_layers::arm_keyboard(self)
    }

    /// フォーカス中の選択グループへ roving focus のキーを送る。消費したら `true`。
    fn group_key(&mut self, focus: Option<Self::Slot>, input: &Input) -> bool {
        super::ops_layers::group_key(self, focus, input)
    }
}
