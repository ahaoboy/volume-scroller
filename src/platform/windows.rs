use std::mem::MaybeUninit;
use windows::{
    core::BOOL,
    Win32::{
        Foundation::{HWND, LPARAM, POINT, RECT},
        UI::{
            Shell::{SHAppBarMessage, ABM_GETSTATE, ABS_AUTOHIDE, APPBARDATA},
            WindowsAndMessaging::{EnumWindows, GetClassNameW, GetCursorPos, GetWindowRect},
        },
    },
};

/// Check if the taskbar is set to auto-hide.
pub fn taskbar_is_autohide() -> bool {
    unsafe {
        let mut abd = APPBARDATA {
            cbSize: std::mem::size_of::<APPBARDATA>() as u32,
            ..Default::default()
        };
        let state = SHAppBarMessage(ABM_GETSTATE, &mut abd);
        (state & ABS_AUTOHIDE as usize) != 0
    }
}

/// Get current mouse cursor position.
pub fn get_mouse_pos() -> POINT {
    unsafe {
        let mut pt = MaybeUninit::<POINT>::uninit();
        let _ = GetCursorPos(pt.as_mut_ptr());
        pt.assume_init()
    }
}

/// Callback for EnumWindows to find taskbar windows.
unsafe extern "system" fn enum_taskbars(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let mut class_name = [0u16; 256];
    let len = GetClassNameW(hwnd, &mut class_name);
    if len > 0 {
        let name = String::from_utf16_lossy(&class_name[..len as usize]);
        // Shell_TrayWnd: main taskbar, Shell_SecondaryTrayWnd: secondary monitors
        if name == "Shell_TrayWnd" || name == "Shell_SecondaryTrayWnd" {
            let rects = &mut *(lparam.0 as *mut Vec<RECT>);
            let mut rc = MaybeUninit::<RECT>::uninit();
            if GetWindowRect(hwnd, rc.as_mut_ptr()).is_ok() {
                rects.push(rc.assume_init());
            }
        }
    }
    BOOL(1)
}

/// Get rectangles of all taskbars (main + secondary monitors).
pub fn get_all_taskbar_rects() -> Vec<RECT> {
    let mut rects = Vec::new();
    unsafe {
        let _ = EnumWindows(Some(enum_taskbars), LPARAM(&mut rects as *mut _ as isize));
    }
    rects
}

/// Check if a point is inside a rectangle.
pub fn point_in_rect(pt: &POINT, rc: &RECT) -> bool {
    pt.x >= rc.left && pt.x <= rc.right && pt.y >= rc.top && pt.y <= rc.bottom
}

/// Check if mouse is currently over any taskbar.
pub fn is_mouse_in_taskbar() -> bool {
    if taskbar_is_autohide() {
        return false;
    }
    let pos = get_mouse_pos();
    let taskbars = get_all_taskbar_rects();
    taskbars.iter().any(|r| point_in_rect(&pos, r))
}
