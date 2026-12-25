//! focus.rs — Win32 foreground window tracking, non-activating overlay mode, and focus restoration.

use std::ffi::c_void;
use std::thread::sleep;
use std::time::Duration;
use windows::Win32::Foundation::{BOOL, HWND, LPARAM};
use windows::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetForegroundWindow, GetWindowLongPtrW, GetWindowThreadProcessId, IsWindow,
    IsWindowVisible, SetForegroundWindow, SetWindowLongPtrW, SetWindowPos, GWL_EXSTYLE,
    SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, WS_EX_NOACTIVATE,
};

/// Returns the current foreground window handle as `isize` if it belongs to an external process.
pub fn current_external_foreground() -> Option<isize> {
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.0.is_null() {
            return None;
        }
        let mut pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if pid == 0 || pid == std::process::id() {
            return None;
        }
        Some(hwnd.0 as isize)
    }
}

/// Applies or removes `WS_EX_NOACTIVATE` on DictaOrb's visible window so clicking the
/// floating circular orb never steals keyboard focus from the user's active input field.
pub fn set_no_activate_style(no_activate: bool) {
    let Some(hwnd) = find_own_visible_window() else {
        return;
    };

    unsafe {
        let ex_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let flag = WS_EX_NOACTIVATE.0 as isize;
        let new_style = if no_activate {
            ex_style | flag
        } else {
            ex_style & !flag
        };

        if new_style != ex_style {
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, new_style);
            let _ = SetWindowPos(
                hwnd,
                None,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
            );
        }
    }
}

/// Ensures an external target window holds Windows foreground focus before `SendInput` types.
/// If DictaOrb accidentally gained focus (e.g., via drag or menu), focus is restored to `target_hwnd`.
pub fn restore_foreground_if_needed(target_hwnd: Option<isize>) {
    let Some(raw_hwnd) = target_hwnd else {
        return;
    };

    unsafe {
        let current_fg = GetForegroundWindow();
        let mut fg_pid: u32 = 0;
        if !current_fg.0.is_null() {
            GetWindowThreadProcessId(current_fg, Some(&mut fg_pid));
        }

        // Only switch focus if VoxPet currently owns foreground focus (or nothing does)
        let own_pid = std::process::id();
        if fg_pid != 0 && fg_pid != own_pid {
            return;
        }

        let target = HWND(raw_hwnd as *mut c_void);
        if !IsWindow(target).as_bool() {
            return;
        }

        let target_thread = GetWindowThreadProcessId(target, None);
        let current_thread = GetCurrentThreadId();
        let attached = target_thread != 0
            && target_thread != current_thread
            && AttachThreadInput(current_thread, target_thread, true).as_bool();

        let _ = SetForegroundWindow(target);

        if attached {
            let _ = AttachThreadInput(current_thread, target_thread, false);
        }
    }

    // Brief yield so the restored app processes WM_SETFOCUS before SendInput fires
    sleep(Duration::from_millis(50));
}

fn find_own_visible_window() -> Option<HWND> {
    struct SearchState {
        own_pid: u32,
        found: Option<HWND>,
    }

    unsafe extern "system" fn enum_cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let state = &mut *(lparam.0 as *mut SearchState);
        if !IsWindowVisible(hwnd).as_bool() {
            return BOOL(1);
        }
        let mut pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if pid == state.own_pid {
            state.found = Some(hwnd);
            return BOOL(0);
        }
        BOOL(1)
    }

    let mut state = SearchState {
        own_pid: std::process::id(),
        found: None,
    };

    unsafe {
        let _ = EnumWindows(Some(enum_cb), LPARAM(&mut state as *mut _ as isize));
    }

    state.found
}
