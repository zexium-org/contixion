//! Owned child windows that stay in front of their parent.
//!
//! winit's `with_parent_window` embeds the child on Windows and X11, so OS-specific ownership is
//! used.

use winit::window::{Window, WindowAttributes};

#[cfg(windows)]
pub(crate) fn attributes(attributes: WindowAttributes, parent: &Window) -> WindowAttributes {
    use winit::platform::windows::WindowAttributesExtWindows;
    use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};

    match parent.window_handle().map(|handle| handle.as_raw()) {
        Ok(RawWindowHandle::Win32(handle)) => attributes.with_owner_window(handle.hwnd.get()),
        _ => attributes,
    }
}

#[cfg(target_os = "macos")]
pub(crate) fn attributes(attributes: WindowAttributes, parent: &Window) -> WindowAttributes {
    use winit::raw_window_handle::HasWindowHandle;

    let Ok(handle) = parent.window_handle() else {
        return attributes;
    };
    // SAFETY: `parent` is alive and callers close children before destroying it; the handle is only
    // read during window creation.
    unsafe { attributes.with_parent_window(Some(handle.as_raw())) }
}

#[cfg(not(any(windows, target_os = "macos")))]
pub(crate) fn attributes(attributes: WindowAttributes, _parent: &Window) -> WindowAttributes {
    attributes
}

#[cfg(any(windows, target_os = "macos"))]
pub(crate) fn adopt(_child: &Window, _parent: &Window) {}

#[cfg(not(any(windows, target_os = "macos")))]
pub(crate) fn adopt(child: &Window, parent: &Window) {
    use winit::platform::wayland::WindowExtWayland;
    use winit::raw_window_handle::{
        HasDisplayHandle, HasWindowHandle, RawDisplayHandle, RawWindowHandle,
    };

    if let (Some(child), Some(parent)) = (child.xdg_toplevel(), parent.xdg_toplevel()) {
        const SET_PARENT: u32 = 1;
        // SAFETY: both pointers are `xdg_toplevel` proxies on the same libwayland connection, alive
        // for the
        // borrow. The request number and argument type match, and no pointer is retained.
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
    // SAFETY: `display` is winit's open connection and both ids are live windows on it. Xlib copies
    // the
    // arguments and retains no pointer.
    unsafe {
        (xlib.XSetTransientForHint)(display.as_ptr().cast(), child.window, parent.window);
    }
}
