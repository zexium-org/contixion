//! 外観テスト。
//!
//! 仕様表の外観行ごとに、コンポーネントの標準内容を `View` へ展開し、CPU レイアウトの結果を検証する。
//!
//! 検証内容:
//! 1. 登録表 (`showcase`) にないコンポーネントは失敗とする。
//! 2. `min_nodes` が 1 以上である。
//! 3. Light / Dark の両方で、全ノードがウィジェットの矩形と交差し、全テキストが矩形内に収まる。
//! 4. Light / Dark の両方で、描画されるノード (塗り・枠・テキスト) が 1 個以上ある。
//! 5. Light / Dark の両方で、ウィジェットのノード数が `min_nodes` 以上である。
//! 6. Light / Dark の両方で、`texts` の各文字列が描画テキストに含まれる。同一文字列は個数で照合する。

use contixion_widgets::TextRun;

pub mod showcases;

mod analyze;
mod samples_a;
mod samples_b;

pub use analyze::run_appearance_tests;
#[allow(unused_imports)]
use samples_a::*;
#[allow(unused_imports)]
use samples_b::*;

const VIEWPORT: [f32; 2] = [800.0, 600.0];

/// 文字の寸法を決定的に求める。幅は全角を 1.0 em、その他を 0.55 em とし、高さは 1.3 em とする。
pub fn measure(run: &TextRun) -> [f32; 2] {
    let width: f32 = run
        .text
        .chars()
        .map(|c| if (c as u32) >= 0x2E80 { 1.0 } else { 0.55 })
        .sum();
    [width * run.size, run.size * 1.3]
}
