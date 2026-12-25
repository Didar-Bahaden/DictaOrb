//! injector.rs — Windows Win32 SendInput Unicode keyboard emulator with 2ms pacing.

use std::thread::sleep;
use std::time::Duration;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, KEYEVENTF_UNICODE,
};

use crate::types::KEYSTROKE_DELAY_MS;

/// Injects a Unicode text string directly into the currently focused window input field.
/// Paces keystrokes by 2ms to ensure target applications (Chrome, Discord, IDEs)
/// process the input buffer without dropping characters.
pub fn type_text(text: &str) {
    if text.is_empty() {
        return;
    }

    let delay = Duration::from_millis(KEYSTROKE_DELAY_MS);

    for ch in text.chars() {
        let mut buf = [0u16; 2];
        let utf16_slice = ch.encode_utf16(&mut buf);

        for code_unit in utf16_slice {
            send_unicode_key(*code_unit);
            if KEYSTROKE_DELAY_MS > 0 {
                sleep(delay);
            }
        }
    }
}

/// Sends a single UTF-16 code unit as a KeyDown + KeyUp pair.
fn send_unicode_key(code_unit: u16) {
    let inputs = [
        // Key Down
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: windows::Win32::UI::Input::KeyboardAndMouse::VIRTUAL_KEY(0),
                    wScan: code_unit,
                    dwFlags: KEYEVENTF_UNICODE,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        },
        // Key Up
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: windows::Win32::UI::Input::KeyboardAndMouse::VIRTUAL_KEY(0),
                    wScan: code_unit,
                    dwFlags: KEYEVENTF_UNICODE | KEYEVENTF_KEYUP,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        },
    ];

    unsafe {
        SendInput(&inputs, std::mem::size_of::<INPUT>() as i32);
    }
}
