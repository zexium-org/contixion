//! `CONTIXION_GPU_TRACE=1` のときだけ有効な診断出力。
//! Windows CI の AV (出力なしでプロセス死) の発生段階を特定するためのもの。
//! 無効時は環境変数の 1 回の読み取り以外コストなし。

use std::fmt::Arguments;
use std::future::Future;
use std::pin::pin;
use std::sync::OnceLock;
use std::task::{Context, Poll, Waker};
use std::time::Duration;

pub fn enabled() -> bool {
    static ENABLED: OnceLock<bool> = OnceLock::new();
    *ENABLED.get_or_init(|| std::env::var_os("CONTIXION_GPU_TRACE").is_some_and(|v| v != "0"))
}

/// `CONTIXION_GPU_STAGE_LIMIT` (0..=9): `draw` が発行する先頭パスの数。
/// Windows CI の AV がどの段の実行で起きるか二分探索するための診断用。
/// 未設定・不正値では `None` (全段発行)。9 超は 9 に丸める。
pub fn stage_limit() -> Option<usize> {
    static LIMIT: OnceLock<Option<usize>> = OnceLock::new();
    *LIMIT.get_or_init(|| {
        std::env::var("CONTIXION_GPU_STAGE_LIMIT")
            .ok()?
            .trim()
            .parse::<usize>()
            .ok()
            .map(|limit| limit.min(9))
    })
}

/// `CONTIXION_GPU_MEASURE`: measure 段の発行方法を変える診断用。
/// stage limit 二分探索で measure 単体 (limit 1) が Windows WARP で AV したため、
/// どの要素 (レベル・barrier・clear・pass 境界) が引き金かを切り分ける。
/// 未設定・不正値では `None` (通常発行)。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeasureMode {
    /// 最深レベルだけ dispatch (子なしノード、reduce barrier なし)。
    Deepest,
    /// 最浅レベルだけ dispatch (reduce barrier あり)。
    Root,
    /// pipeline と bind group を設定するだけで dispatch しない。
    NoDispatch,
    /// 先行する clear_buffer を発行しない。
    NoClear,
    /// レベルごとに compute pass を分ける。
    SplitPass,
}

pub fn measure_mode() -> Option<MeasureMode> {
    static MODE: OnceLock<Option<MeasureMode>> = OnceLock::new();
    *MODE.get_or_init(
        || match std::env::var("CONTIXION_GPU_MEASURE").ok()?.trim() {
            "deepest" => Some(MeasureMode::Deepest),
            "root" => Some(MeasureMode::Root),
            "nodispatch" => Some(MeasureMode::NoDispatch),
            "noclear" => Some(MeasureMode::NoClear),
            "split" => Some(MeasureMode::SplitPass),
            _ => None,
        },
    )
}

pub fn mark(args: Arguments<'_>) {
    if enabled() {
        eprintln!("[gpu-trace {:?}] {args}", std::thread::current().id());
    }
}

macro_rules! trace {
    ($($arg:tt)*) => {
        $crate::trace::mark(format_args!($($arg)*))
    };
}
pub(crate) use trace;

/// uncaptured error と device lost を stderr へ出す。trace 有効時のみ呼ぶ。
/// 既定ハンドラ (panic) を置き換えるので、エラーはここで表示して握り潰す形になる。
pub fn install_handlers(device: &wgpu::Device) {
    if !enabled() {
        return;
    }
    device.on_uncaptured_error(std::sync::Arc::new(|error: wgpu::Error| {
        eprintln!("[gpu-trace] uncaptured error: {error}");
    }));
    device.set_device_lost_callback(|reason, message| {
        eprintln!("[gpu-trace] device lost: {reason:?}: {message}");
    });
}

/// draw の encode〜submit を validation / out-of-memory / internal の
/// error scope で囲む。trace 無効時は空。
pub struct DrawScopes {
    guards: Vec<(&'static str, wgpu::ErrorScopeGuard)>,
}

impl DrawScopes {
    pub fn push(device: &wgpu::Device) -> Self {
        if !enabled() {
            return Self { guards: Vec::new() };
        }
        let guards = [
            ("validation", wgpu::ErrorFilter::Validation),
            ("out-of-memory", wgpu::ErrorFilter::OutOfMemory),
            ("internal", wgpu::ErrorFilter::Internal),
        ]
        .into_iter()
        .map(|(name, filter)| (name, device.push_error_scope(filter)))
        .collect();
        Self { guards }
    }

    /// scope を pop し、捕捉したエラーを表示する。future の解決には
    /// device の poll が要る場合があるため、上限付きで回す。
    pub fn finish(self, device: &wgpu::Device, label: &str) {
        for (name, guard) in self.guards.into_iter().rev() {
            let mut future = pin!(guard.pop());
            let waker = Waker::noop();
            let mut cx = Context::from_waker(waker);
            let mut error = None;
            for _ in 0..1000 {
                match future.as_mut().poll(&mut cx) {
                    Poll::Ready(captured) => {
                        error = captured;
                        break;
                    }
                    Poll::Pending => {
                        let _ = device.poll(wgpu::PollType::Poll);
                        std::thread::sleep(Duration::from_millis(1));
                    }
                }
            }
            match error {
                Some(error) => {
                    eprintln!("[gpu-trace] {label}: {name} error scope: {error}");
                }
                None => trace!("{label}: {name} error scope clean"),
            }
        }
    }
}
