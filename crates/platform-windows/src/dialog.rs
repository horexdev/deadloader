//! A plain Windows message box, for the moments when deadloader's own window isn't there to say something: it could
//! not start, or it has to stop.
//!
//! This module needs `unsafe` (Win32 FFI); every call states why it is sound.

#![allow(unsafe_code)]

use windows_sys::Win32::UI::WindowsAndMessaging::{
    MB_ICONERROR, MB_OK, MB_SETFOREGROUND, MessageBoxW,
};

/// Shows `text` under `title` with an error icon and waits until the user closes it.
pub fn error(title: &str, text: &str) {
    let title = wide(title);
    let text = wide(text);
    // SAFETY: both strings are NUL-terminated UTF-16 that outlive the call; no owner window.
    unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            text.as_ptr(),
            title.as_ptr(),
            MB_OK | MB_ICONERROR | MB_SETFOREGROUND,
        );
    }
}

/// `text` as NUL-terminated UTF-16; a NUL inside it would end the message early, so it becomes a space.
fn wide(text: &str) -> Vec<u16> {
    text.replace('\0', " ")
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_is_passed_as_utf16_with_one_terminator() {
        assert_eq!(wide("ab"), [97, 98, 0]);
        assert_eq!(wide("a\0b"), [97, 32, 98, 0]);
        assert_eq!(wide("я").len(), 2);
    }
}
