//! Diagnostic output, enabled by `CONTIXION_GPU_TRACE=1`.

use std::fmt::Arguments;
use std::sync::OnceLock;

pub fn enabled() -> bool {
    static ENABLED: OnceLock<bool> = OnceLock::new();
    *ENABLED.get_or_init(|| std::env::var_os("CONTIXION_GPU_TRACE").is_some_and(|v| v != "0"))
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
