#![allow(unsafe_code)]

use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::WindowsAndMessaging::{AllowSetForegroundWindow, IsIconic, SW_RESTORE, SetForegroundWindow, ShowWindow};

pub(crate) fn allow_foreground(pid: u32) {
    // SAFETY: the call takes a process id and only returns a flag.
    unsafe {
        AllowSetForegroundWindow(pid);
    }
}

pub(crate) fn bring_to_front(hwnd: isize) {
    let hwnd = hwnd as HWND;
    // SAFETY: these calls check the handle themselves and do nothing for one that is not a window.
    unsafe {
        if IsIconic(hwnd) != 0 {
            ShowWindow(hwnd, SW_RESTORE);
        }
        SetForegroundWindow(hwnd);
    }
}
