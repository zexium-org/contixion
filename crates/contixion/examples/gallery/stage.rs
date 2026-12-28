//! ギャラリーの寸法定数。

/// 上部ツールバーの高さ (論理 px)。固定表示で本文の上に重なる。
pub(super) const TOOLBAR_H: f32 = 56.0;
/// 左サイドナビの幅 (論理 px)。固定表示で本文の上に重なる。
pub(super) const NAV_W: f32 = 208.0;
/// サイドナビ 1 行の高さ (論理 px)。
pub(super) const NAV_ROW_H: f32 = 36.0;
/// 検索欄の左端と幅 (論理 px)。
pub(super) const SEARCH_X: f32 = 232.0;
pub(super) const SEARCH_W: f32 = 260.0;
/// 切替チップ 1 個の幅と間隔 (論理 px)。
pub(super) const CHIP_W: f32 = 128.0;
pub(super) const CHIP_GAP: f32 = 8.0;
pub(super) const FOOTER_H: f32 = 40.0;

/// 見本の `Table` の全高 (論理 px)。
pub(super) const TABLE_HEIGHT: f32 = 200.0;
pub(super) const PICKER_OPTIONS: [&str; 3] = ["Option 1", "Option 2", "Option 3"];
/// 内部ドラッグで `ListView` の行を運ぶ種類。
pub(super) const ROW_KIND: u32 = 1;
/// 端スクロールの最大速度 (論理 px / 秒)。
pub(super) const EDGE_SPEED_MAX: f32 = 900.0;
pub(super) const VIRTUAL_ROWS: usize = 100_000;
pub(super) const TABLE_ROWS: usize = 10_000;
pub(super) const VIRTUAL_SIZE: [f32; 2] = [320.0, 240.0];
/// 見本の木の節点数。id `i` の子は `4i + 1..=4i + 4` (節点数未満)。
pub(super) const TREE_NODES: u64 = 100_000;
