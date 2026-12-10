//! Where Windows looks for DLLs that are loaded by name while deadloader runs.
//!
//! The exe's own imports are covered by a linker flag (`crates/app/build.rs`). This covers what is loaded later, by
//! Windows itself or by a library: without it the folder of the exe is searched first, and deadloader is meant to
//! be run from anywhere, the Downloads folder included.
//!
//! This module needs `unsafe` (Win32 FFI); every call states why it is sound.

#![allow(unsafe_code)]

use windows_sys::Win32::System::LibraryLoader::{
    LOAD_LIBRARY_SEARCH_SYSTEM32, SetDefaultDllDirectories,
};

/// From now on a DLL asked for by name comes from System32 only. A library asked for by its full path (WebView2's)
/// is not affected. Returns whether Windows accepted the setting.
pub fn only_from_system32() -> bool {
    // SAFETY: plain call with a constant flag; it changes the process's search order and has no other effect.
    unsafe { SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32) != 0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_accepts_the_setting() {
        assert!(only_from_system32());
    }
}
