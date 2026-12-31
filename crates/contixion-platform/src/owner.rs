//! 子ウィンドウと親ウィンドウの結び付け。子は親の前面に保たれる。
//!
//! winit の `with_parent_window` は Windows と X11 では親の内側に埋め込むため使わず、
//! OS ごとの「所有されたトップレベルウィンドウ」の指定を使う。

use winit::window::{Window, WindowAttributes};

/// 作成前の属性で親を指定する。
#[cfg(windows)]
pub(crate) fn attributes(attributes: WindowAttributes, parent: &Window) -> WindowAttributes {
    use winit::platform::windows::WindowAttributesExtWindows;
    use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};

    match parent.window_handle().map(|handle| handle.as_raw()) {
        Ok(RawWindowHandle::Win32(handle)) => attributes.with_owner_window(handle.hwnd.get()),
        _ => attributes,
    }
}

/// 作成前の属性で親を指定する。
#[cfg(target_os = "macos")]
pub(crate) fn attributes(attributes: WindowAttributes, parent: &Window) -> WindowAttributes {
    use winit::raw_window_handle::HasWindowHandle;

    let Ok(handle) = parent.window_handle() else {
        return attributes;
    };
    // SAFETY: `parent` は生存中のウィンドウで、呼び出し元は子を閉じてから親を破棄する。
    // AppKit は子ウィンドウとして登録し、ハンドルは作成の呼び出し中だけ読まれる。
    unsafe { attributes.with_parent_window(Some(handle.as_raw())) }
}

/// 作成前の属性で親を指定する。この OS では作成後の `adopt` で指定する。
#[cfg(not(any(windows, target_os = "macos")))]
pub(crate) fn attributes(attributes: WindowAttributes, _parent: &Window) -> WindowAttributes {
    attributes
}

/// 作成後、表示前に親を指定する。
#[cfg(any(windows, target_os = "macos"))]
pub(crate) fn adopt(_child: &Window, _parent: &Window) {}

/// 作成後、表示前に親を指定する。
#[cfg(not(any(windows, target_os = "macos")))]
pub(crate) fn adopt(child: &Window, parent: &Window) {
    use winit::platform::wayland::WindowExtWayland;
    use winit::raw_window_handle::{
        HasDisplayHandle, HasWindowHandle, RawDisplayHandle, RawWindowHandle,
    };

    if let (Some(child), Some(parent)) = (child.xdg_toplevel(), parent.xdg_toplevel()) {
        /// `xdg_toplevel.set_parent` の要求番号。
        const SET_PARENT: u32 = 1;
        // SAFETY: 二つのポインタは winit が同じ libwayland 接続に作った `xdg_toplevel` の
        // `wl_proxy` で、`child` と `parent` の借用中は破棄されない。`set_parent` の引数は
        // オブジェクト 1 個で、要求番号と型が一致する。送信はポインタを保持しない。
        unsafe {
            wayland_sys::ffi_dispatch!(
                wayland_sys::client::wayland_client_handle(),
                wl_proxy_marshal,
                child.as_ptr().cast(),
                SET_PARENT,
                parent.as_ptr()
            );
        }
        return;
    }
    let (Ok(display), Ok(child), Ok(parent)) = (
        child.display_handle(),
        child.window_handle(),
        parent.window_handle(),
    ) else {
        return;
    };
    let (
        RawDisplayHandle::Xlib(display),
        RawWindowHandle::Xlib(child),
        RawWindowHandle::Xlib(parent),
    ) = (display.as_raw(), child.as_raw(), parent.as_raw())
    else {
        return;
    };
    let (Some(display), Ok(xlib)) = (display.display, x11_dl::xlib::Xlib::open()) else {
        return;
    };
    // SAFETY: `display` は winit が開いたままの接続、二つの id はその接続上の生存中の
    // ウィンドウ。Xlib は引数を要求へ複写し、ポインタを保持しない。
    unsafe {
        (xlib.XSetTransientForHint)(display.as_ptr().cast(), child.window, parent.window);
    }
}
