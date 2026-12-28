//! 日付・時刻の区間入力の共通部。`DateField`・`TimeField`・`DatePicker` が使う。
//!
//! 区間 (`Segment`) ごとに値を持ち、矢印・数字・消去の操作で更新する。月・日・年・時・分・秒の値は、
//! 範囲内の値だけを保持する (範囲外の数字は新しい入力として扱う)。日は月と年の変更で月の日数へ丸める。
//! 時は 24 時間制で保持し、12 時間制の表示は `DayPeriod` と合わせて導く。

mod state;
#[cfg(test)]
mod tests;
mod view;

pub use state::{Precision, Segment, SegmentAction, SegmentedField};
