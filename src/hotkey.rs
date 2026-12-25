//! hotkey.rs — Global hotkey listener (F8 toggle, Esc cancel) via Win32 API.

use crossbeam_channel::Sender;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::sleep;
use std::time::Duration;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, RegisterHotKey, UnregisterHotKey, MOD_NOREPEAT, VK_ESCAPE, VK_F8,
};
use windows::Win32::UI::WindowsAndMessaging::{GetMessageW, MSG, WM_HOTKEY};

use crate::types::AppEvent;

const HOTKEY_F8_ID: i32 = 1001;
const ESC_POLL_ACTIVE_MS: u64 = 30;
const ESC_POLL_IDLE_MS: u64 = 120;
const ESC_DEBOUNCE_MS: u64 = 300;

pub struct HotkeyManager {
    is_listening_active: Arc<AtomicBool>,
    should_stop: Arc<AtomicBool>,
}

impl HotkeyManager {
    pub fn new() -> Self {
        Self {
            is_listening_active: Arc::new(AtomicBool::new(false)),
            should_stop: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn set_listening(&self, active: bool) {
        self.is_listening_active.store(active, Ordering::SeqCst);
    }

    /// Spawns background listeners for the global `F8` toggle and `Esc` cancel key.
    pub fn start(&self, sender: Sender<AppEvent>) {
        let is_listening = self.is_listening_active.clone();
        let should_stop = self.should_stop.clone();
        let sender_f8 = sender.clone();

        std::thread::spawn(move || unsafe {
            let success = RegisterHotKey(
                HWND(std::ptr::null_mut()),
                HOTKEY_F8_ID,
                MOD_NOREPEAT,
                VK_F8.0 as u32,
            );

            if success.is_err() {
                eprintln!("Warning: Failed to register global F8 hotkey.");
            }

            let mut msg = MSG::default();
            while GetMessageW(&mut msg, HWND(std::ptr::null_mut()), 0, 0).as_bool() {
                if msg.message == WM_HOTKEY
                    && msg.wParam.0 == HOTKEY_F8_ID as usize
                    && sender_f8.send(AppEvent::HotkeyToggle).is_err()
                {
                    break;
                }
            }

            let _ = UnregisterHotKey(HWND(std::ptr::null_mut()), HOTKEY_F8_ID);
        });

        std::thread::spawn(move || unsafe {
            while !should_stop.load(Ordering::Relaxed) {
                if is_listening.load(Ordering::Relaxed) {
                    let state = GetAsyncKeyState(VK_ESCAPE.0 as i32);
                    if (state as u16 & 0x8000) != 0 {
                        if sender.send(AppEvent::HotkeyCancel).is_err() {
                            break;
                        }
                        sleep(Duration::from_millis(ESC_DEBOUNCE_MS));
                    }
                    sleep(Duration::from_millis(ESC_POLL_ACTIVE_MS));
                } else {
                    sleep(Duration::from_millis(ESC_POLL_IDLE_MS));
                }
            }
        });
    }
}

impl Drop for HotkeyManager {
    fn drop(&mut self) {
        self.should_stop.store(true, Ordering::SeqCst);
    }
}
