//! 描画面 (`Capability::Canvas`)。部品の規則を通さず、ポインタの操作をそのままアプリへ渡す種類。

use std::time::{Duration, Instant};

use contixion_input::{Modifiers, PointerButton};

/// 連続した押下を 1 つの多重クリックに数える間隔。
const CLICK_INTERVAL: Duration = Duration::from_millis(400);
/// 同じ場所の押下とみなす距離 (論理 px)。
const CLICK_DISTANCE: f32 = 4.0;

/// 描画面 `slot` の項目 `item` への操作。`at` は画面の左上からの論理 px。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CanvasEvent<S> {
    pub slot: S,
    pub item: Option<usize>,
    pub at: [f32; 2],
    pub modifiers: Modifiers,
    pub input: CanvasInput,
}

/// 操作の種類。`Drag` と `Release` は、ポインタが面の外にあっても押した項目へ届く。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CanvasInput {
    /// 押下。`clicks` は同じ項目を続けて押した回数で、1 から数える。
    Press {
        button: PointerButton,
        clicks: u32,
    },
    Drag {
        button: PointerButton,
    },
    Release {
        button: PointerButton,
    },
    /// 何も押していないポインタの移動。
    Hover,
    /// ホイールの移動量 (論理 px)。
    Wheel {
        delta: [f32; 2],
    },
}

/// 押下中の項目。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Grab<S> {
    pub(crate) slot: S,
    pub(crate) item: Option<usize>,
    pub(crate) button: PointerButton,
}

#[derive(Debug, Clone, Copy)]
struct Click<S> {
    grab: Grab<S>,
    at: [f32; 2],
    time: Instant,
    count: u32,
}

/// 描画面の押下の捕捉と、多重クリックの計数。同時に捕捉するボタンは 1 つ。
#[derive(Debug, Clone, Copy)]
pub(crate) struct CanvasPointer<S> {
    grab: Option<Grab<S>>,
    last: Option<Click<S>>,
}

impl<S> Default for CanvasPointer<S> {
    fn default() -> Self {
        Self {
            grab: None,
            last: None,
        }
    }
}

impl<S: Copy + Eq> CanvasPointer<S> {
    pub(crate) const fn grab(&self) -> Option<Grab<S>> {
        self.grab
    }

    /// 押下を捕捉し、多重クリックの回数を返す。既に別のボタンを捕捉していれば `None`。
    pub(crate) fn press(&mut self, grab: Grab<S>, at: [f32; 2], time: Instant) -> Option<u32> {
        if self.grab.is_some() {
            return None;
        }
        let count = self
            .last
            .filter(|last| {
                last.grab == grab
                    && time.duration_since(last.time) <= CLICK_INTERVAL
                    && (at[0] - last.at[0]).hypot(at[1] - last.at[1]) <= CLICK_DISTANCE
            })
            .map_or(1, |last| last.count + 1);
        self.grab = Some(grab);
        self.last = Some(Click {
            grab,
            at,
            time,
            count,
        });
        Some(count)
    }

    /// `button` の捕捉を解く。捕捉していなければ `None`。
    pub(crate) fn release(&mut self, button: PointerButton) -> Option<Grab<S>> {
        self.grab.take_if(|grab| grab.button == button)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn grab(item: usize, button: PointerButton) -> Grab<u8> {
        Grab {
            slot: 0,
            item: Some(item),
            button,
        }
    }

    #[test]
    fn repeated_press_on_the_same_item_counts_clicks() {
        let mut pointer = CanvasPointer::default();
        let start = Instant::now();
        let mut press = |item, at, millis| {
            let count = pointer.press(
                grab(item, PointerButton::Primary),
                at,
                start + Duration::from_millis(millis),
            );
            pointer.release(PointerButton::Primary);
            count
        };
        assert_eq!(press(1, [0.0, 0.0], 0), Some(1));
        assert_eq!(press(1, [2.0, 0.0], 200), Some(2));
        assert_eq!(press(2, [2.0, 0.0], 300), Some(1), "別の項目");
        assert_eq!(press(2, [20.0, 0.0], 400), Some(1), "離れた位置");
        assert_eq!(press(2, [20.0, 0.0], 2_000), Some(1), "時間切れ");
    }

    #[test]
    fn second_button_does_not_steal_the_grab() {
        let mut pointer = CanvasPointer::default();
        let now = Instant::now();
        let primary = grab(1, PointerButton::Primary);
        assert!(pointer.press(primary, [0.0; 2], now).is_some());
        assert!(
            pointer
                .press(grab(2, PointerButton::Secondary), [0.0; 2], now)
                .is_none()
        );
        assert_eq!(pointer.release(PointerButton::Secondary), None);
        assert_eq!(pointer.release(PointerButton::Primary), Some(primary));
        assert_eq!(pointer.grab(), None);
    }
}
