//! カーソルの点滅。最後の入力からの経過時間で表示を決める。

use std::time::Duration;

/// 表示と非表示の長さ。
pub const HALF_PERIOD: Duration = Duration::from_millis(530);

/// 最後の入力から `elapsed` 後にカーソルを表示するか。入力直後は表示する。
#[must_use]
pub const fn caret_visible(elapsed: Duration) -> bool {
    (elapsed.as_millis() / HALF_PERIOD.as_millis()).is_multiple_of(2)
}

/// 次に表示が切り替わるまでの時間。
#[must_use]
pub fn until_toggle(elapsed: Duration) -> Duration {
    let half = HALF_PERIOD.as_millis();
    Duration::from_millis(u64::try_from(half - elapsed.as_millis() % half).unwrap_or(0))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    #[test]
    fn visibility_alternates_every_half_period() {
        let table = [
            (0, true),
            (529, true),
            (530, false),
            (1059, false),
            (1060, true),
            (2120, true),
            (2650, false),
        ];
        for (elapsed, expected) in table {
            assert_eq!(caret_visible(ms(elapsed)), expected, "{elapsed} ms");
        }
    }

    #[test]
    fn until_toggle_reaches_the_next_boundary() {
        let table = [(0, 530), (1, 529), (529, 1), (530, 530), (1000, 60)];
        for (elapsed, expected) in table {
            assert_eq!(until_toggle(ms(elapsed)), ms(expected), "{elapsed} ms");
        }
    }

    #[test]
    fn visibility_flips_at_the_reported_time() {
        for elapsed in [0, 17, 529, 700, 1059, 1500] {
            let before = ms(elapsed);
            let after = before + until_toggle(before);
            assert_ne!(caret_visible(before), caret_visible(after), "{elapsed} ms");
        }
    }
}
