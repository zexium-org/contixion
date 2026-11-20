# NeoUtl 向けウィジェット実装計画

作成日: 2026-11-16
対象: contixion (SWC 1.12.6, tokens 15.6.0)

## 1. 確認した事実

| # | 事実 | 根拠 | 影響 |
|---|---|---|---|
| F1 | `Input` に Wheel がない。`Key` に ArrowUp, ArrowDown, PageUp, PageDown がない。`from_window_event` は MouseWheel を `None` にする | `contixion-input/src/input.rs`, `contixion-platform/src/input.rs` | M1 以降の全て |
| F2 | `LayoutNode` にスクロール量がない。`Clip` は切り取りだけを行う。`Grid`, `Layer` は `TreeBuilder::build` が `UnsupportedKind` を返す | `contixion-layout/src/node.rs`, `tree.rs` | M1, M4 |
| F3 | ヒット判定がウィジェットごとに別実装。`gallery.rs` は 1,817 行、`Slot::` が 153 箇所、`kid` / `kid_at` / `rect_of_kid` が親ノード + 子の序数で対象を探す | `examples/gallery.rs` | M0 |
| F4 | `TextInputState` は 1 行。`text_edit` は 1 つの row を返す。`TextField.multiline` は `Role` の切替のみ。`Shaper::wrap` (UAX #14, `max_width`) は存在し、widgets から未使用。`x_of` と `hit` は左から右のみ | `text_input.rs`, `view.rs`, `text_field.rs`, `shape.rs`, PLAN §18 | M2 |
| F5 | 貼り付けは改行を空白へ置換する | `clipboard.rs`, PLAN §18 | M2 |
| F6 | `Table::view_with` は `row_count` 全行のノードを生成する。選択は `Vec<usize>` で Table 固有 | `table.rs` | M3, M5 |
| F7 | `MenuItemData` は `label`, `disabled`, `selected` の 3 項目。アイコン、ショートカット、区切り、サブメニューがない | `menu.rs` | M4 |
| F8 | `PopoverPlacement` は状態として保持される。配置を計算する関数の呼び出し元がない (参照は `popover.rs`, `lib.rs` のみ) | `popover.rs` | M4 |
| F9 | `ActionButtonState` は `selected`, `quiet`, `emphasized` を持ち、`ToggleSelected` を処理する | `action_button.rs` | M3 |
| F10 | 寸法行の `token` が空なら準拠テストは検証しない (`should_resolve`) | `contixion-conformance/src/token.rs` | D7 |
| F11 | tokens 15.6.0 の名前件数: scroll 0, toggle-button 0, button-group 0, clear-button 0, picker-button 0, meter 8, tree-view 28, list-view 5, action-bar 10, menu-item 28, tag-field 27, coach 22, alert-banner 9, in-field-button 37 | `adobe-tokens.json` | 各 M の仕様表 |
| F12 | IconsUi 49 件は未取り込み。`tools/update-spectrum.sh icons` は `icons-workflow` のみ処理する | `docs/ICONS.md`, `tools/update-spectrum.sh` | T-I8 |
| F13 | 件数表記が不一致: README 本文 39、README バッジ 40、PLAN §19 42、依頼文 43 (W1〜W5 の 42 + IconsWorkflow) | `README.md`, `docs/PLAN.md` | M0 |
| F14 | README の Reducer 例は `reduce(&self, ..)` で戻り値なし。実装は `reduce(&mut self, ..) -> Effect<Action>` | `README.md`, `table.rs` | M0 |
| F15 | PHILOSOPHY の非目標に「SWC 固定バージョン外のコンポーネント」がある。分類 B, C は SWC 外であり、非目標と衝突する | `docs/PHILOSOPHY.md` | D1 |

## 2. 設計決定

| # | 決定 | 理由 |
|---|---|---|
| D1 | `CONFORMANCE.toml` の `stage` に `S2` (分類 B) と `NeoUtl` (分類 C) を追加する。PHILOSOPHY の非目標を「SWC 固定バージョン外のコンポーネントのうち、NeoUtl の画面仕様が参照しないもの」に改める。出典 URL を各 `spec/*.toml` の `meta` に記録する | F15。原則 9 (合格後に公開) を S2, NeoUtl にも適用する |
| D2 | `Layer` を実装しない。画面根の `Box` に子を `at(x, y)` で置き、後続の子が前面になる規則で絶対配置する | F2, F8。レイアウト 2 実装 (CPU, GPU) の追加を避ける |
| D3 | スクロールは `LayoutNode.scroll: [f32; 2]` を追加し、`kind == Clip` の子の原点を `-scroll` だけ移動して実現する | `Clip` は `Box` と同じ配置であり、変更箇所は CPU と GPU の `place` の Box 分岐 1 箇所ずつ |
| D4 | ヒット判定は `View.target: Option<u32>` を持たせ、`View::attach` が `Vec<Target { node, tag }>` を返す。`hit_test` は最大添字 (最前面) かつ `ClipRect.visible == 1` かつ点が `ClipRect ∩ LayoutRect` に含まれる対象を返す | F3。ウィジェット追加ごとの分岐追加を止める |
| D5 | 仮想化は固定行高のみ対象にする | NeoUtl のレイヤー一覧とアセット一覧は固定行高 |
| D6 | 選択モデルは `Selection<K: Ord + Copy>` 1 種にする。ActionGroup, ListView, TreeView, Table が使う | F6。選択規則の重複実装を止める |
| D7 | トークンがない寸法は `token = ""` + `value` で仕様表に記録し、ウィジェットの単体テストで同じ値を検証する | F10, F11 |
| D8 | M3 完了時に、1 ウィジェット追加で変更したウィジェット本体以外の行数を測定する。50 行を超える場合は追加手順を生成する `tools/new-widget.sh` を作る | 原則 8, 10 |

## 3. ウィジェット追加の定型手順

1 コンポーネントごとに次の 8 工程を実施する。

1. `spec/<name>.toml` を作成する (`meta.source_url`, 寸法, 色, 挙動, 外観, アクセシビリティ)
2. `CONFORMANCE.toml` に `[[components]]` を追加する (`stage`, `spec`)
3. `crates/contixion-widgets/src/<name>.rs` に State, Action, Reducer, `role`, `view` を実装する
4. `crates/contixion-widgets/src/lib.rs` に `mod` と `pub use` を追加する
5. `contixion-conformance/src/behavior.rs` に `behavior_<name>` を追加し、振り分けに登録する
6. `contixion-conformance/src/appearance.rs` に `sample_<name>` を追加し、`sample()` に登録する
7. `contixion-widgets/tests/widgets.rs` にウィジェット固有のテストを追加する
8. `examples/gallery.rs` に表示と操作を登録し、`CONFORMANCE.md` を再生成する

## 4. マイルストーン

### M0 入力・ヒット判定・文書の整合

| 項目 | 内容 |
|---|---|
| 目的 | M1 以降が共通に使う入力型、ヒット判定、ステージ定義を用意する |
| 入力型 | `Input::Wheel { dx: f32, dy: f32, modifiers }` (論理 px)。`Key` に `ArrowUp`, `ArrowDown`, `PageUp`, `PageDown` を追加 |
| platform | `from_window_event` が `MouseWheel` を変換する。`LineDelta` は 1 行 = 40 px (定数)、`PixelDelta` は値をそのまま使う。`named_key` に 4 キーを追加する |
| ヒット判定 | D4。`hit_test(tree, layout, targets, point) -> Option<Target>` と、押下中に対象を固定する `PointerCapture` を `contixion-widgets/src/host.rs` に置く (依存方向 `widgets → {core, input, layout}` の範囲) |
| gallery | `kid`, `kid_at`, `rect_of_kid` を削除し、`hit_test` に置換する |
| 文書 | D1 の PHILOSOPHY と PLAN §10 の改訂。F13 の件数を `CONFORMANCE.md` の生成値に合わせる。F14 の README 例を実装のシグネチャへ合わせる |
| テスト | platform の Wheel 変換表 (LineDelta, PixelDelta, 修飾キー)。`hit_test` の表駆動 (重なり 2 件、`Clip` 外、`visible == 0`、押下固定) |
| 完了条件 | `gallery.rs` から `kid` 系 3 関数が消える。`cargo test --workspace`、`cargo clippy --workspace --all-targets -- -D warnings`、`cargo fmt --all --check` が 0 件 |

### T-I8 IconsUi の取り込み (M0 と並行、M3 の前に完了)

| 項目 | 内容 |
|---|---|
| 目的 | `Checkbox` の `−`、`FieldLabel` の `*` をアイコンにする。M3 以降の `CloseButton` 等が UI アイコンを使う |
| 変更 | `tools/update-spectrum.sh` の `icons` を `icons-ui` の同一版数取得に拡張する (`dist.integrity` 検証を含む)。`crates/contixion-icons/data/ui/`、`build.rs`、`source.toml`、`CONFORMANCE.toml` の `IconsUi` |
| 置換 | `docs/ICONS.md` I8 に従い、`Checkbox`, `Picker`, `Combobox`, `Accordion`, `Breadcrumbs`, `Tabs` の内部記号を `IconName` へ置換する |
| 前提 | `docs/ICONS.md` の I6 完了。完了状態は未確認 |
| 完了条件 | 49 件が `IconName` として列挙される。`Checkbox` indeterminate と `FieldLabel` required がアイコンで描画される。`tests/icons.rs` が 49 件を検査する |

### M1 ScrollView と ScrollBar

| 項目 | 内容 |
|---|---|
| layout | `node.rs` に `scroll` を追加 (既定 `[0, 0]`)。`cpu.rs` と `shader.wgsl` の `place` で `Clip` の子の原点から `scroll` を引く。`view.rs` の `scale_in_place` が `scroll` を `k` 倍する |
| GPU バッファ | `LayoutNode` のサイズが 8 byte 増える。`shader.wgsl` の `Node` 定義との一致を `tests/gpu.rs` が検出するか確認し、検出しない場合は `size_of` 一致テストを追加する |
| ScrollViewState | `axes` (Vertical, Horizontal, Both), `offset: [f32; 2]`, `viewport: [f32; 2]`, `content: [f32; 2]`, `hovered`, `drag: Option<ThumbDrag>` |
| ScrollViewAction | `Wheel { dx, dy }`, `Measured { viewport, content }`, `ScrollTo([f32; 2])`, `ScrollIntoView { rect: [f32; 4] }`, `Step { axis, dir }`, `Page { axis, dir }`, `ThumbPress { axis, grab }`, `ThumbDrag { axis, pos }`, `ThumbRelease`, `Hover(bool)` |
| 不変条件 | `0 ≤ offset[a] ≤ max(content[a] − viewport[a], 0)` |
| 測定 | `content` は子の `LayoutRect` の寸法から求める (オフセットに依存しない)。ホストはレイアウト後に `Measured` を送り、`offset` が変わった場合に 1 回だけ再レイアウトする |
| ScrollBar | `ScrollBarState { orientation, offset, viewport, content }`。thumb 長 = `clamp(track × viewport / content, 24, track)`。太さ 8 px、hover 時 12 px (F11 によりトークンなし。D7 で記録) |
| 変更ファイル | `node.rs`, `cpu.rs`, `shader.wgsl`, `tests/gpu.rs`, `view.rs`, `scroll_view.rs` (新規), `scroll_bar.rs` (新規), `lib.rs`, `spec/scroll-view.toml`, `spec/scroll-bar.toml`, `CONFORMANCE.toml`, `behavior.rs`, `appearance.rs`, `gallery.rs` |
| アクセシビリティ | `Role::ScrollView` に `scroll_x`, `scroll_x_min`, `scroll_x_max`, `scroll_y`, `scroll_y_min`, `scroll_y_max`。`Role::ScrollBar` に `numeric_value`, `min_numeric_value`, `max_numeric_value` |
| テスト | Reducer 表 (下限, 上限, `content < viewport`, `Measured` の再クランプ, `ScrollIntoView` 4 方向, `Page`)。CPU レイアウト (子の矩形が `-scroll` だけ移動し、`Clip` 矩形は不動)。GPU との proptest 差 ≤ 0.01 px (`scroll` を含む入力) |
| 完了条件 | ホイールとサムのドラッグで 2 軸がスクロールする。`gallery.rs` の `row_offset` と `j` / `k` を削除する。`cargo bench -p contixion-gpu` の timeline と flat が 4 ms 以下 (現状 0.92 ms, 1.08 ms)。測定機を PLAN §15 に追記する |

### M2 複数行テキスト

| 項目 | 内容 |
|---|---|
| 前提 | M1 (`ScrollIntoView`) |
| contixion-text | `lines.rs` に `LineMap` を追加する。`Shaper::wrap` の結果から `lines: Vec<Range<usize>>`、`line_of(index)`、`x_of(line, index)`、`index_at(line, x)` を提供する。双方向テキストに対応し、PLAN §18 の「`x_of` と `hit` は左から右のみ」を解消する |
| contixion-input | `action_for(input, multiline: bool)`: `multiline` のとき Enter → `Insert("\n")`。`TextInputState.goal_x: Option<u32>` (1/64 px 単位) を追加する。`TextInputAction::MoveVertical { index, extend, goal_x }` を追加する。他のカーソル移動は `goal_x` を `None` にする |
| ホスト | ArrowUp / ArrowDown / Home / End を `LineMap` で `index` に変換し、`MoveVertical` または `SetCursor` を送る (Reducer が状態を所有する。原則 2) |
| clipboard | 貼り付けに `keep_newlines: bool` を追加する。CRLF は LF に正規化する |
| view | `view::text_area(input, lines, ..)`。行ごとの row、行ごとの選択塗り、キャレット。`caret_offset` の前順距離の式を複数行用に定義し、doc comment に記録する |
| TextField | `multiline` のとき `text_area` を使う。`grows` を処理する。SWC 1.12.6 の textfield の `multiline`, `grows` 行を `spec/textfield.toml` に追記する |
| 1 行入力 | 幅超過時の横スクロールを M1 の ScrollView (Horizontal) + `ScrollIntoView(caret)` で実装し、PLAN §18 の未対応 1 件を解消する |
| IME | `set_ime_cursor_area` にキャレット矩形を渡す (行ごとの `LayoutRect` を使用)。`docs/IME_TEST.md` に折り返し行の変換手順を追記する |
| テスト | `LineMap` 表 (日本語の禁則、英語の単語境界、アラビア語の `x_of` / `index_at`、空行、末尾改行)。`MoveVertical` と `goal_x` の Reducer 表。貼り付けの改行表 |
| 完了条件 | fcitx5 + Mozc で折り返し 3 行の変換が全項目合格。`load_and_draw` が 5,000 文字で 4 ms 以下 (測定機を記録)。未対応として残るのは「ダブルクリックの単語選択」の 1 件 |

### M3 Selection とグループ (ActionGroup, ButtonGroup, ToggleButtonGroup, ActionButtonGroup, ActionBar, CloseButton)

| 項目 | 内容 |
|---|---|
| 前提 | M0, T-I8 |
| Selection | `selection.rs`。`SelectionMode { None, Single, Multiple }`、`Selection<K> { mode, anchor, selected: BTreeSet<K> }`。Action: `Click { key, modifiers }`, `Toggle(key)`, `Range(key)`, `SelectAll`, `Clear`。`Modifiers::command()` が Ctrl / Command トグル、Shift が範囲 |
| ActionGroup | SWC の `selects` (none, single, multiple), `compact`, `justified`, `vertical`, `quiet`, `emphasized`, `size`。項目は `ActionButtonState` から導出する (F9)。roving focus: Arrow キーで `focused_index` を移動する |
| ButtonGroup | SWC。`Button` の並び (`vertical`, `size`)。選択なし |
| ToggleButtonGroup, ActionButtonGroup | S2。ActionGroup と同じ Reducer を使い、`selects` の既定値が異なる別行を `CONFORMANCE.toml` に置く |
| ActionBar | SWC。`open`, `count`, `emphasized`, `flexible`。カウンタ文字、`view_with(actions: View)`、CloseButton を持つ。tokens `action-bar-*` 10 件 (F11) |
| CloseButton | SWC。寸法トークンの存在を `token_by_name` で検査し、0 件の行は D7 で記録する |
| ツールバー | ActionGroup + Divider で構成する。別コンポーネントを作らない。幅超過の折りたたみは M4 の ActionMenu で行う |
| 先送り | ClearButton, InfieldButton, PickerButton (M9。`Search`, `NumberField`, `Picker`, `Combobox` の内部描画の置換が必要) |
| テスト | Selection 表 (Single, Multiple, Shift 範囲, Ctrl トグル, disabled 項目の除外)。roving focus 表 (端、vertical、disabled の飛ばし) |
| 完了条件 | 5 項目の表駆動テストが全行合格。D8 の測定値を PLAN に記録する |

### M4 メニュー (Menu 拡張, ContextMenu, ActionMenu, MenuBar)

実装済み (2026-11-19)。実装で確定した事項:
- `place` の `anchor` は [x, y, 幅, 高さ]。交差軸は始端揃え → 終端揃え → 画面内へ固定の順 (SWC の `*-start`)。返す配置は主軸の結果のみ。
- 重なりの規則は `overlay.rs` の `OverlayStack` (`Open`, `Close`, `Escape`, `OutsidePress { inside }`)。既存の `OverlayState` は変更しない。
- `MenuState::levels` が開いている全階層を `at` で画面座標へ置いた `Vec<View>` で返す。寸法は仮の親へ置いたレイアウトで測る。
- 長いメニューの `ScrollView` 包みは根の階層のみ。サブメニューは包まない。キー移動後はホストが `reveal_focused` を呼ぶ。
- `ActionMenu` は `Scope` で `ActionButton`, `Popover`, `Menu` を合成する。
- 未実施: `cargo test`, `cargo clippy`, `cargo fmt` (環境にツールチェインなし)。`CONFORMANCE.md` の件数は仕様表から手計算した。


| 項目 | 内容 |
|---|---|
| 前提 | M0, M1, M3 |
| 配置関数 | `placement.rs`: `place(anchor: [f32; 4], size: [f32; 2], viewport: [f32; 2], placement: PopoverPlacement, offset: f32) -> ([f32; 2], PopoverPlacement)`。はみ出す場合に反対側へ反転し、反転後もはみ出す場合は画面内へ固定する |
| オーバーレイ | D2。ホストが画面根 `Box` に子を `at()` で置く。外側クリックと Escape で最前面を閉じる規則を `overlay.rs` の状態に記録する (既存 `OverlayState` の項目は実装前に確認する) |
| Menu 拡張 | `MenuItemData` に `kind { Item, Divider, Section(String), Submenu }`, `icon: Option<IconName>`, `shortcut: Option<String>`, `checked: Option<bool>`, `children` を追加する。`MenuState` に `focused`, `open_submenu`, タイプアヘッド用バッファを追加する。バッファの消去は `Effect::debounce` (1,000 ms) で行う。tokens `menu-item-*` 28 件 (F11) |
| キー | ArrowUp, ArrowDown, Home, End, Enter, Escape, ArrowRight (サブメニューを開く), ArrowLeft (閉じる) |
| 長いメニュー | `max_height` を超える場合は M1 の ScrollView で包む |
| ContextMenu | stage `NeoUtl`。`Open { at }`, `Close`, `MenuAction` の転送。`PointerButton::Secondary` の押下でホストが `Open` を送る |
| ActionMenu | SWC。`ActionButton` + `Popover` + `Menu`。`Scope` による合成を使う (widgets 内の初回使用) |
| MenuBar | stage `NeoUtl`。`menus: Vec<(label, MenuState)>`, `open: Option<usize>`。メニュー展開中は hover で切り替える。ArrowLeft / ArrowRight で隣へ移る。ニーモニックは対象外 |
| アクセシビリティ | `Role::Menu`, `MenuItem`, `MenuItemCheckBox`, `MenuBar` |
| テスト | `place` 表 (4 配置 × はみ出し有無 × 反転後のはみ出し)。タイプアヘッドを `Manual` ランタイムの仮想時刻で検証。サブメニューのキー列 → Action 列の表 |
| 完了条件 | 右クリックで ContextMenu が開き、画面端で反転する。MenuBar → Menu → Submenu をキーのみで操作できる。5 項目の表駆動テストが全行合格 |

### M5 仮想化リスト、TreeView、ListView

実装済み (2026-11-19)。実装で確定した事項:
- `virtual_list.rs`: `visible_range(offset, viewport, row_height, count, overscan)`、`spacer_heights`、`FocusMove`。`row_height` が正の有限値でないとき範囲は空。`f32` の除算の丸め (最大 1 行) は `overscan >= 1` が吸収する。
- `Selection::retain` を追加した (行数・項目の減少時に範囲外のキーと `anchor` を除く)。
- Table: `selected_rows` を `selection: Selection<usize>` へ置換した。呼び出し元 (`behavior.rs`, `appearance.rs`, `gallery.rs`, `tests/widgets.rs`) を同一変更で修正した。`view_with` は `height`, `tag` を取り、`TablePart::Row` を行の `View::target` にする。ヘッダは `ScrollView` の外。行の送り幅は `row_height + divider_width`。
- ListView: `row_count` と `label(index)` を描画時に受け取る (全行の `String` を持たない)。`reveal_focused(scale)` はホストが `Focus` の後に呼ぶ。
- TreeView: `focused` は id。`expanded` と `selection` は行が不可視になっても保持する。`Collapse` は子孫にあるフォーカスを畳む行へ移す。範囲選択と全選択の対象は可視行のみ。`TreeViewPart::Disclosure(id)` の押下で `Toggle` を送る。
- アクセシビリティ: `item_node` が `level`, `expanded`, `selected`, `position_in_set`, `size_of_set` を出力する (accesskit 0.25 の `size_of_set` は可視行数)。
- 仕様表: `spec/list-view.toml`, `spec/tree-view.toml` (stage `S2`)、`spec/table.toml` に挙動 2 行を追加した。`source_url` は React Spectrum の URL で、取得して確認していない。
- 未実施: `cargo test`, `cargo clippy`, `cargo fmt`, 100,000 行の `load_and_draw` 4 ms 測定 (環境にツールチェインと GPU がない)。`gallery.rs` の段階 M5 (ショートカット `9`) に ListView (100,000 行)、TreeView (4 分木 100,000 節点)、Table (10,000 行) を登録した。操作は行の押下、開閉記号の押下、ホイール、キー (ArrowUp / ArrowDown / Home / End / ArrowLeft / ArrowRight / Enter / Space)。スクロールバーのつまみのドラッグは未対応。`tag` を スロット 8 bit + 項目 24 bit に変更した。`CONFORMANCE.md` の件数は仕様表から手計算した。

| 項目 | 内容 |
|---|---|
| 前提 | M1, M3, T-I8 |
| VirtualList | `virtual_list.rs`: `visible_range(offset, viewport, row_height, count, overscan) -> Range<usize>` と、上下のスペーサ高さ。D5 |
| Table | `view_with` が `visible_range` の行だけを生成する。ヘッダは ScrollView の外に固定する。`selected_rows` を `Selection<usize>` へ置換する (呼び出し元を grep で列挙し同一変更で修正する) |
| ListView | 固定行高 (tokens `list-view-*` 5 件)。`Selection<usize>`、`focused` |
| TreeView | 状態: `expanded: BTreeSet<u64>`, `selection: Selection<u64>`, `rows: Vec<TreeRowMeta { id, depth, expandable }>` (`SetRows` で更新)。ホストが平坦化した可視行を渡す。Action: `Toggle(id)`, `Expand(id)`, `Collapse(id)`, `Focus(Up / Down / Home / End)`, `Left` (折りたたみ、なければ親へ), `Right` (展開、展開済みなら先頭の子へ)。tokens `tree-view-*` 28 件 (F11) |
| アクセシビリティ | `Role::Tree`, `TreeItem` (`level`, `expanded`), `List`, `ListItem`。範囲外の行はツリーに含まれないため、`set_size` と `position_in_set` を出力する |
| テスト | `visible_range` の境界表と、全 `offset` で表示領域を覆う proptest。TreeView のキー表 (展開、折りたたみ、親移動)。ノード数の検査 (生成ノード数 ≤ 表示行 + 2 × overscan) |
| 完了条件 | 100,000 行で `load_and_draw` が 4 ms 以下 (測定機を記録)。Table の全行生成が消える。5 項目の表駆動テストが全行合格 |

### M6 範囲スライダー (RangeSlider)

実装済み (2026-11-19)。実装で確定した事項:
- `range_slider.rs`: `RangeSliderState` の `start`, `end`, `min`, `max`, `step`, `min_distance` は非公開。構築子 (`new`, `with_step`, `with_min_distance`, `with_values`) と全 Action が `bound` を通り、`min ≤ start`、`start + min_distance ≤ end`、`end ≤ max` を常に保つ。`active`, `disabled`, `hovered`, `focused` は公開。
- つまみの型名は `RangeHandle` (`Start`, `End`)。Action は `SetStart`, `SetEnd`, `StepUp(RangeHandle)`, `StepDown(RangeHandle)`, `Press(RangeHandle)`, `Release`, `Hover`, `Focus`, `SetDisabled`。`RangeSliderAction::set(handle, value)` が `SetStart` / `SetEnd` を選ぶ。無効時は `SetDisabled` 以外を無視し、無効化で `active` を解除する。
- ポインタ: `ratio_at` (軌道全幅の位置 → つまみ中心の移動範囲の比率)、`value_at` (`step` へ丸め)、`handle_near` (2 つのつまみの中点より下なら `Start`、上なら `End`。中点上では範囲の下半分なら `End`、上半分なら `Start`) が純関数。ホストは押下で `handle_near` → `Press`、ドラッグ中は `active` のつまみへ `set` を送り、解放で `Release` を送る (`PointerCapture` は gallery が従来どおり使う)。
- 描画: `view::slider_track(&SliderTrack, fill, handles)` を抽出し、Slider と共用した。`slider.rs` の `track`, `labeled`, `ratio` も共用。Slider の子の構成と寸法は変更なし。
- アクセシビリティ: `handle_node(RangeHandle)` が `Role::Slider` の node を返す。`numeric_value`, `min_numeric_value`, `max_numeric_value` は、そのつまみが取れる範囲 (`bounds`)。
- 仕様表: `spec/range-slider.toml` (stage `S2`)。寸法と色は `slider-*` トークン。挙動 8 行。`source_url` は React Spectrum の URL で、取得して確認していない。
- 未実施: `cargo test`, `cargo clippy`, `cargo fmt` (環境にツールチェインがない)。`CONFORMANCE.md` の行は仕様表から手計算した。`gallery.rs` の段階 W2 に配置した。キー操作 (`StepUp` / `StepDown`) は gallery 未接続。

| 項目 | 内容 |
|---|---|
| 前提 | M0 (`PointerCapture`) |
| 状態 | `start`, `end`, `min`, `max`, `step`, `min_distance`, `active: Option<Handle>`, `disabled`, `hovered`, `focused` |
| Action | `SetStart`, `SetEnd`, `StepUp(handle)`, `StepDown(handle)`, `Press(handle)`, `Release`。不変条件: `min ≤ start ≤ end − min_distance ≤ max` |
| 描画 | `slider.rs` の track, fill, handle 構築を `view::slider_track` へ抽出し、Slider と共用する。tokens は `slider-*` を使用する (`range-slider` 名のトークンは 0 件) |
| ポインタ | 押下位置に近いハンドルを選択し、ドラッグ中は `PointerCapture` で固定する |
| アクセシビリティ | ハンドルごとに `Role::Slider` |
| 完了条件 | 5 項目の表駆動テストが全行合格。Slider の既存テストが変更なしで合格する |

### M7 Meter (と LevelMeter の判断)

実装済み (2026-11-19)。実装で確定した事項:
- 判断: Q2 の既定に従い、`LevelMeter` は contixion が所有する (stage `NeoUtl`)。`Meter` は `CONFORMANCE.toml` の既存行 (stage `Extended`) を使う。
- `view::bar(length, thickness, rail, fill)` を抽出し、`ProgressBar` と `Meter` が共用する。`ProgressBar` の子の構成と寸法は変更なし。
- `meter.rs`: `MeterState` の `label: Option<String>`, `variant`, `size`, `side_label` は公開。`progress` (百分率) は非公開で、構築子と `SetProgress` が `0.0..=100.0` へ収める (`NaN` は 0)。`MeterVariant` は `Informative` (既定), `Positive`, `Notice`, `Negative`。Action は `SetProgress(f32)`, `SetVariant(MeterVariant)`。
- `Meter` の寸法は `meter-thickness-{small,medium,large,extra-large}` と `meter-{default,minimum,maximum}-width`。棒の色は変種ごとの `*-visual-color`、溝は `gray-300`。`role` は `Role::Meter`。
- `Meter` の描画: 通常は 見出し行 (`label` と `NN%`) の下に棒。`side_label` は 1 行に `label`, 棒, `NN%`。
- `level_meter.rs`: チャンネルは `level`, `peak`, 保持時間を 1 つの非公開型に持つ。`levels()` と `peaks()` は同じ長さの反復子を返す。dB 値は `-60..=0` へ収める (`NaN` は -60)。
- `LevelMeterAction::Update { levels, elapsed_ms }` のみ。チャンネル数は `levels` の長さへ合わせる。時刻は Action で与え、Reducer は時計を持たない。
- ピーク規則: 値がピーク以上ならピーク = 値、保持時間 = 0。それ以外は保持時間を `elapsed_ms` だけ進め、`1500 ms` を超えた分だけ `20 dB/s` で降下する。降下は値で止まる。
- `LevelMeter` の帯: `-60..=-18` positive、`-18..=-6` notice、`-6..=0` negative (境界は上の帯に含めない)。ピーク表示は幅 2 px で、ピークが属する帯の色。
- アクセシビリティ: `Meter` は `node()`、`LevelMeter` は `channel_node(index)` が `Role::Meter` の node を返す。
- 仕様表: `spec/meter.toml` (寸法 8, 色 6, 挙動 6, 外観 3, a11y 1)、`spec/level-meter.toml` (寸法 7, 色 4, 挙動 9, 外観 1, a11y 1)。`LevelMeter` は上流に対応物がなく `source_url` は空。`Meter` の `source_url` は SWC の package で、取得して確認していない。変種と色トークンの対応も SWC の CSS で確認していない。
- テスト: `tests/m7.rs` (進捗の範囲、変種、描画ノード数、`ProgressBar` との構造一致、ピークホールドと減衰の表駆動 9 行、ピーク ≥ 値の不変条件、決定性、a11y)。
- 未実施: `cargo test`, `cargo clippy`, `cargo fmt` (環境にツールチェインがない)。`CONFORMANCE.md` の 2 行は仕様表から手計算した。`gallery.rs` へ未配置。

| 項目 | 内容 |
|---|---|
| Meter | SWC。`variant`, `size`, `progress`, `label`, `side-label`。tokens `meter-*` 8 件 (F11)。`progress_bar.rs` と重複する描画部分を `view::bar` へ抽出する |
| LevelMeter | 音量メーター。Meter の定義にない要件: dB 値、複数チャンネル、ピークホールド、緑 → 黄 → 赤の勾配。所有先は Q2 の決定に従う |
| LevelMeter 仕様 (contixion が所有する場合) | stage `NeoUtl`。`levels: Vec<f32>` (dB, 範囲 −60 〜 0), `peaks: Vec<f32>`, `peak_hold_ms = 1500`, `decay_db_per_s = 20`。経過時間を `Update { levels, elapsed_ms }` で受け取り、時刻を Reducer の外から入力する (決定的にテストできる)。色は positive, notice, negative の visual-color トークンを使用し、存在を build で検査する |
| 完了条件 | Meter の 5 項目が全行合格。LevelMeter のピークホールドと減衰が表駆動テストに合格 |

### M8 Dropzone とドラッグ & ドロップ

実装済み (2026-11-20)。実装で確定した事項:
- `Input::FileHovered { paths }`, `FileDropped { paths }`, `FileHoverCancelled` を `contixion-input` に追加し、`contixion-platform` の `from_window_event` が `HoveredFile`, `DroppedFile`, `HoveredFileCancelled` から変換する。winit は 1 ファイルにつき 1 回届けるため、変換結果の `paths` は常に 1 件。複数ファイルの落下はホストが蓄積する。
- `host.rs`: `DragPayload { kind: u32, tag: u64 }`、`DragSession` (`new(payload, origin, threshold)`, `moved(point)`, `is_active`, `payload`)、`DRAG_THRESHOLD = 4.0`、`EDGE_SCROLL_PX = 24.0`、`edge_scroll(distance, speed_max)`、`move_item(items, from, gap)`。`DragSession` は押下位置からの距離が `threshold` を超えると開始し、解放まで継続する。非有限の点は開始しない。単位は呼び出し側が揃える (gallery は物理 px で `DRAG_THRESHOLD × dpi`)。
- `edge_scroll`: 端からの距離 24 px 以上で 0、端と端の外で `speed_max`、間は線形。非数は 0。向きは呼び出し側が端ごとに決める。
- `move_item`: `gap` は取り出す前の添字で数えた挿入位置 (`0..=len`)。移した先の添字を返す。範囲外は `None` で何も変えない。
- `dropzone.rs`: `DropzoneState { title, body, accepts, focused }` は公開、`drag_over` と `disabled` は非公開で、`drag_over()`, `is_disabled()`, `can_accept(kind)` を持つ。無効のとき `drag_over` と `focused` は偽。Action は `DragEnter(kind)`, `DragLeave`, `Drop(kind)`, `SetFocused`, `SetDisabled`。種類 `FILES = 0` は OS のファイル。内部ドラッグの種類はホストが決める。受理しない種類の `DragEnter` は `drag_over` を偽にする。`role` は `Role::Group`。
- tokens に `drop-zone-*` がある (D7 の記録対象は高さと破線の太さのみ)。使用: `drop-zone-width` (428 px)、`drop-zone-title-font-size` (20 / 24 px)、`drop-zone-body-font-size` (14 / 17 px)、`drop-zone-border-dash-length` (8 px)、`drop-zone-border-dash-gap` (6 px)、`drop-zone-background-color` と `drop-zone-background-color-opacity` (0.1、ドラッグ中の塗り)。未使用: `drop-zone-background-color-opacity-filled`, `drop-zone-content-maximum-width`, `drop-zone-cjk-title-font-size`。
- D7: 高さ 160 px と破線の太さ 2 px は tokens にない。`dropzone.rs` の定数で持ち、`tests/m8.rs` の節点数 (破線 86 本を含む) で固定する。
- 描画: 破線は `View::boxed` の小片を 4 辺に並べる (`Paint` に破線がないため)。枠の色は 無効 `gray-300`、ドラッグ中 `drop-zone-background-color`、フォーカス `focus-indicator-color`、通常 `gray-400`。
- 仕様表: `spec/dropzone.toml` (寸法 5, 色 1, 挙動 9, 外観 2, a11y 1)。`source_css` は空で、枠の色と高さは SWC の CSS で確認していない。
- gallery: 段階 M5 (タブ「M5: 仮想化・DnD」) に Dropzone を置く。OS のファイルは窓全体のイベントで `drag_over` になり、落とすと名前を記録する (winit は OS ドラッグ中のポインタ位置を全環境では送らない)。`ListView` の行は押下 → 4 px 超の移動でドラッグを開始し、ドラッグ像を画面根に `at()` で置く。`Dropzone` の上で解放すると行名を記録し、`ListView` の上で解放すると表示順 (`order`) を並び替える。ポインタが一覧の上端・下端から 24 px 以内なら、毎フレーム `edge_scroll` で一覧をスクロールする。
- 計画との差: 端スクロールの送信は `Effect` のタイマーではなく、gallery のフレーム処理 (`deadline` が 16 ms ごとに起こす) で行う。`TreeView` の並び替えは未配線 (`payload` と `move_item` は共用できる)。
- 未実施: `cargo test`, `cargo clippy`, `cargo fmt`、実機での OS ファイルのドロップ。`CONFORMANCE.md` の 1 行は仕様表から手計算した。

| 項目 | 内容 |
|---|---|
| 前提 | M0, M1 (端スクロール) |
| OS ファイル | `Input::FileHovered { paths }`, `FileDropped { paths }`, `FileHoverCancelled`。winit 0.30 の `HoveredFile`, `DroppedFile`, `HoveredFileCancelled` から変換し、platform の変換表に追加する |
| 内部ドラッグ | ホストが `DragSession { payload: (kind: u32, tag: u64), origin, threshold = 4 px }` を持つ。しきい値を超えた移動でセッションを開始し、ポインタ下の対象を `hit_test` で求める。ドラッグ像は D2 の画面根 `Box` に `at()` で置く |
| Dropzone | SWC。`drag_over: bool`, `accepts: Vec<u32>`, `disabled`, `focused`。tokens にドロップゾーン固有名がなければ D7 で記録する |
| 端スクロール | ScrollView の端から 24 px 以内でスクロール速度を返す純関数 `edge_scroll(distance, speed_max)`。送信は `Effect` のタイマーで行う |
| 並び替え | レイヤー一覧の並び替えは ListView / TreeView の `payload` で行う |
| 完了条件 | 外部ファイルのドロップと、一覧内の項目の並び替えが動作する。5 項目の表駆動テストが全行合格 |
| 対象外 | ファイルダイアログ、OS 通知 (M9)。 |

### M9 後続

着手条件: NeoUtl のタイムライン画面の仕様に参照が 1 件記録されたとき (原則 7)。依頼により 2026-11-20 に第 1 弾へ着手した。

第 1 弾 (実装済み、未検証)。確定した事項:
- 対象: `AlertBanner`, `AlertDialog`, `Underlay`, `Modal`, `ContextualHelp`, `FieldGroup`, `Tags`, `InfieldButton` / `ClearButton` / `PickerButton` (`InfieldButtonKind` で区別する)。仕様表 10 件を `spec/` に置き、`m9_components_conformance` と `tests/m9.rs` が検証する。
- `AlertBanner`, `Underlay`, `Modal`, `ContextualHelp` は SWC に従い既定で閉じる。`AlertDialog` は開く。`open` は非公開で `is_open()` が返す。
- `AlertDialog`: `Secondary` と `Cancel` はラベルがあるときだけ閉じる。確認ボタンは `Destructive` と `Error` で否定色。
- `Modal`: `content_rect` が配置の純関数。`Fullscreen` の余白 20 px は tokens にない (D7)。`FullscreenTakeover` は覆いを描かない。
- `FieldGroup`: 欄の間隔 (横 16 px、縦 4 px) は tokens になく、`field_group.rs` の定数で持つ (D7)。`source_css` は未確認。
- `Tags`: 焦点は端で止まる。削除できない項目と無効のときは `Remove` を無視する。
- `InfieldButton`: `Search` (消去)、`NumberField` (増減。`StepUp`, `StepDown`)、`Picker`, `Combobox` (展開) の内部描画を `field_view` へ置換した。塗りの一辺は `side - 2 * inset`、増減は半分の高さ。
- 未実施: `cargo test`, `cargo clippy`, `cargo fmt`、gallery への配置、`CONFORMANCE.md` の再生成 (`generate_conformance_file` が書く)。

第 2 弾以降 (未着手):
- Coachmark (M4 の配置関数)
- Calendar, DatePicker, DateRangePicker, TimeField (暦計算の依存を検査してから)
- NotificationBadge, InlineAlert, SelectBoxGroup, Disclosure, TagGroup (S2)
- CardView, TableView (M5)
- ColorHandle, ColorLoupe (既存の色ウィジェットから描画を抽出)
- Thumbnail, Asset, IllustratedMessage (Q4 の画像描画が前提)
- Icons, Iconset (T-I8 の登録 API)
- ファイルダイアログ、OS 通知 (`rfd` の `cargo deny` 検査後)

| 項目 | 出典 | 前提 | 備考 |
|---|---|---|---|
| ClearButton, InfieldButton, PickerButton | SWC | M3 | `Search`, `NumberField`, `Picker`, `Combobox` の内部描画を置換する。tokens `in-field-button-*` 37 件 |
| AlertBanner, AlertDialog | SWC | M4 | tokens `alert-banner-*` 9 件。AlertDialog は Dialog の拡張 |
| Modal, Underlay | SWC | M4 | Underlay は画面根の半透明 `Box` |
| Coachmark | SWC | M4 (配置関数) | tokens `coach-*` 22 件 |
| ContextualHelp | SWC | M4 | ActionButton + Popover |
| FieldGroup, Tags, TagGroup | SWC, S2 | M3 | tokens `tag-field-*` 27 件 |
| Calendar, DatePicker, DateRangePicker, TimeField | S2 | 暦計算の依存 | 依存追加前に `cargo deny` と排除対象 9 項目を検査する |
| NotificationBadge, InlineAlert, SelectBoxGroup | S2 | なし | |
| Disclosure | S2 | なし | Accordion の 1 項目の `view` を再利用する |
| CardView, TableView | S2 | M5 | Card の仮想化と Table の別名 |
| ColorHandle, ColorLoupe | SWC | なし | 色ウィジェット内の描画を共通部品へ抽出する |
| Thumbnail, Asset, IllustratedMessage | SWC | Q4 | 画像描画が前提 |
| Icons, Iconset | SWC | T-I8 | アイコン登録 API |
| ファイルダイアログ、OS 通知 | NeoUtl | 依存の検査 | 候補は `rfd`。採用前に `cargo deny` と WebView 排除を検査する |

## 5. 依存関係

```
M0 ──┬─> M1 ──┬─> M2
     │        ├─> M4
     │        └─> M5
     ├─> M3 ──┬─> M4
     │        └─> M5
     ├─> M6
     ├─> M7
     └─> M8 (M1 に依存)
T-I8 ─> M3, M5
```

M0 と T-I8 は並行できる。M6, M7 は M0 完了後に M1 と並行できる。

## 6. NeoUtl タイムライン 1 画面と必要マイルストーン

| 画面要素 | 必要マイルストーン | 未計画の項目 |
|---|---|---|
| レイヤー一覧 | M5, M8 | |
| タイムライン領域 | M1 (2 軸スクロール), M8 | 時間軸の拡大縮小、クリップの区間探索による仮想化、スナップ |
| アセット一覧 | M5, M8 | サムネイル (Q4) |
| プロパティ欄 | 実装済み NumberField, Slider, ColorField + M2, M6 | |
| ツールバー | M3, M4 | |
| メニューバー | M4 | |
| 音量メーター | M7 | |
| プレビュー面 | | 外部テクスチャの描画 (Q4) |

## 7. リスク

| リスク | 影響 | 対応 |
|---|---|---|
| `LayoutNode` のサイズ変更で CPU と GPU のバッファ形式が不一致になる | 描画の破損 | M1 で `size_of` 一致テストを追加する。proptest に `scroll` を含める |
| ホストの 2 パス再レイアウト (`Measured` 後) | フレーム時間の増加 | M1 で bench を測定する。4 ms を超える場合は `content` を View 構築時に解析的に求める方式へ変更する |
| 複数行 IME の検証範囲が fcitx5 + Mozc のみ | Windows, macOS, ibus での入力不具合 | M2 の完了条件を fcitx5 + Mozc とし、他 3 環境は `docs/IME_TEST.md` の未実施として記録する |
| トークンがない寸法 (scroll 等) は準拠テストで検証されない (F10) | 値の転記誤りが検出されない | D7 のウィジェット単体テストで同じ値を検証する |
| S2 の仕様書を各項目の着手時に取得する | 仕様表の転記誤り | 出典 URL を `meta.source_url` に記録し、トークン名は build で存在を検査する |
| 新規依存 (`rfd`, 暦計算) | 排除対象の混入 | 採用前に `cargo deny` と依存グラフ検査を実行する |

## 8. 決定

既定の決定を記載する。変更の指示がない場合は既定で M0 から着手する。

| # | 決定事項 | 既定 |
|---|---|---|
| Q1 | D1 (stage `S2`, `NeoUtl` の追加と非目標の改訂) | 承認 |
| Q2 | LevelMeter とタイムライン固有部品の所有先 (contixion か NeoUtl のリポジトリか) | LevelMeter は contixion、タイムライン本体は NeoUtl |
| Q3 | `LayoutNode` のバッファ形式変更 (+8 byte) | 承認 (外部利用者の有無は未確認) |
| Q4 | 画像・外部テクスチャの描画 (`Paint` に画像がない。Thumbnail, Asset, プレビュー面が前提) | 本計画の範囲外。P6 の前に別計画を作成する |
| Q5 | タイムライン領域の 2 次元仮想化 (D5 は固定行高の 1 次元のみ) | 本計画の範囲外。M5 完了後に別計画を作成する |
