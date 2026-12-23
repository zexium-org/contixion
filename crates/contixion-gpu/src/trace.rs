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

/// `CONTIXION_GPU_MEASURE_VARIANT`: measure 本体の代わりに発行する
/// 診断 entry point (`shader.wgsl` の `measure_diag_*`)。
/// raw 最小 compute は通過し、実 measure だけが WARP で AV するため、
/// 本体のどのアクセスが引き金かを切り分ける。未設定・不正値では `None`。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeasureVariant {
    /// sink のみ。実行されるアクセスなし。
    Empty,
    /// frame 読み + 定数添字書き込み。
    Frame,
    /// order 読みまで。
    Order,
    /// nodes[i] の先頭フィールド読みまで。
    Node,
    /// order 読み + natural[i] 書き込みのみ。
    WriteOnly,
    /// 子なし経路 (pad + measure_axis)。
    Leaf,
    /// 子 loop (children / natural[c] 読み)、barrier なし。
    Loop,
    /// 子 loop + reduce_max (barrier あり)。
    Reduce,
    /// 本体そのまま、最後の書き込みだけ実行されない。
    NoWrite,
    /// 本体から Stack 分岐だけ除去 (count==0 / Box + pad + measure_axis)。
    BoxFull,
    /// 本体から kind 分岐を除去し Stack 経路を無条件実行。
    StackFull,
    /// kind 分岐の両経路 (loop + reduce) のみ、pad / measure_axis なし。
    KindBoth,
    /// Stack loop 本体 (base_main / 動的添字) のみ、barrier なし。
    DynLoop,
    /// 子 loop + reduce_sum + reduce_max 連鎖のみ。
    SumReduce,
    /// measure 本体の完全コピー (対照)。
    RealClone,
    /// measure 本体の完全コピー、sink なし (realclone との差は sink のみ)。
    NoSink,
    /// 実 measure entry を diag pipeline 文脈 (生成順のみ variant) で発行。
    Real,
}

impl MeasureVariant {
    /// `shader.wgsl` の entry point 名。
    pub const fn entry(self) -> &'static str {
        match self {
            Self::Empty => "measure_diag_empty",
            Self::Frame => "measure_diag_frame",
            Self::Order => "measure_diag_order",
            Self::Node => "measure_diag_node",
            Self::WriteOnly => "measure_diag_writeonly",
            Self::Leaf => "measure_diag_leaf",
            Self::Loop => "measure_diag_loop",
            Self::Reduce => "measure_diag_reduce",
            Self::NoWrite => "measure_diag_nowrite",
            Self::BoxFull => "measure_diag_boxfull",
            Self::StackFull => "measure_diag_stackfull",
            Self::KindBoth => "measure_diag_kindboth",
            Self::DynLoop => "measure_diag_dynloop",
            Self::SumReduce => "measure_diag_sumreduce",
            Self::RealClone => "measure_diag_realclone",
            Self::NoSink => "measure_diag_nosink",
            Self::Real => "measure",
        }
    }
}

pub fn measure_variant() -> Option<MeasureVariant> {
    static VARIANT: OnceLock<Option<MeasureVariant>> = OnceLock::new();
    *VARIANT.get_or_init(
        || match std::env::var("CONTIXION_GPU_MEASURE_VARIANT").ok()?.trim() {
            "empty" => Some(MeasureVariant::Empty),
            "frame" => Some(MeasureVariant::Frame),
            "order" => Some(MeasureVariant::Order),
            "node" => Some(MeasureVariant::Node),
            "writeonly" => Some(MeasureVariant::WriteOnly),
            "leaf" => Some(MeasureVariant::Leaf),
            "loop" => Some(MeasureVariant::Loop),
            "reduce" => Some(MeasureVariant::Reduce),
            "nowrite" => Some(MeasureVariant::NoWrite),
            "boxfull" => Some(MeasureVariant::BoxFull),
            "stackfull" => Some(MeasureVariant::StackFull),
            "kindboth" => Some(MeasureVariant::KindBoth),
            "dynloop" => Some(MeasureVariant::DynLoop),
            "sumreduce" => Some(MeasureVariant::SumReduce),
            "realclone" => Some(MeasureVariant::RealClone),
            "nosink" => Some(MeasureVariant::NoSink),
            "real" => Some(MeasureVariant::Real),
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
