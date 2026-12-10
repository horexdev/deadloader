//! One running copy per data folder (decision 92), and a way for a second launch to ask the running copy to show
//! its window.
//!
//! Two named kernel objects, both named after the data folder: a mutex that exists while a copy runs, and an event
//! the second launch sets before it exits. Nothing else passes between the two processes: no window message, no
//! arguments, no text to parse. Any program of the same Windows session can set the event; all it achieves is that
//! the window comes to the front. Copies with different data folders don't see each other.
//!
//! This module needs `unsafe` (Win32 FFI); every call states why it is sound.

#![allow(unsafe_code)]

use std::io;
use std::path::Path;
use std::time::Duration;
use windows_sys::Win32::Foundation::{
    CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HANDLE, WAIT_OBJECT_0, WAIT_TIMEOUT,
};
use windows_sys::Win32::System::Threading::{
    CreateEventW, CreateMutexW, INFINITE, SetEvent, WaitForSingleObject,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{ASFW_ANY, AllowSetForegroundWindow};

/// What a launch found.
#[derive(Debug)]
pub enum Start {
    /// No other copy uses this data folder. Keep the value for as long as the app runs.
    First(Instance),
    /// A copy with this data folder is running and has been asked to show its window.
    Second,
}

/// The running copy's hold on its data folder. Dropping it lets another copy start.
#[derive(Debug)]
pub struct Instance {
    mutex: Owned,
    show: Owned,
}

/// Claims `data_folder` for this process, or asks the copy that has it to show its window.
pub fn start(data_folder: &Path) -> io::Result<Start> {
    // The event comes first: whoever finds the mutex taken must already hold the event to signal.
    let show = create(&object_name(data_folder, "show"), |name| {
        // SAFETY: `name` is a NUL-terminated UTF-16 string that outlives the call; no security attributes; an
        // auto-reset event that starts unsignalled.
        unsafe { CreateEventW(std::ptr::null(), 0, 0, name) }
    })?;
    let mutex = create(&object_name(data_folder, "run"), |name| {
        // SAFETY: as above; the mutex is not owned by any thread, only its existence matters.
        unsafe { CreateMutexW(std::ptr::null(), 0, name) }
    })?;
    if !mutex.existed {
        return Ok(Start::First(Instance {
            mutex: mutex.handle,
            show: show.handle,
        }));
    }
    // A freshly started process may bring a window forward; hand that right on, or Windows only flashes the
    // running copy's taskbar button. Best effort.
    // SAFETY: plain call with a constant argument.
    unsafe { AllowSetForegroundWindow(ASFW_ANY) };
    // SAFETY: `show.handle` is a valid event handle owned by this function.
    if unsafe { SetEvent(show.handle.0) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(Start::Second)
}

impl Instance {
    /// Waits until another launch asks for the window. `false`: `timeout` passed first. Without a timeout it waits
    /// for as long as it takes.
    pub fn wait_for_second_launch(&self, timeout: Option<Duration>) -> io::Result<bool> {
        let ms = timeout.map_or(INFINITE, |t| {
            u32::try_from(t.as_millis()).unwrap_or(INFINITE - 1)
        });
        // SAFETY: `self.show` holds a valid event handle until `self` drops.
        match unsafe { WaitForSingleObject(self.show.0, ms) } {
            WAIT_OBJECT_0 => Ok(true),
            WAIT_TIMEOUT => Ok(false),
            _ => Err(io::Error::last_os_error()),
        }
    }

    /// Whether this copy still holds its folder (always, while the value lives); keeps both handles in use.
    pub fn holds(&self) -> bool {
        !self.mutex.0.is_null() && !self.show.0.is_null()
    }
}

/// The name of a kernel object of the copy that owns `data_folder`: the same folder gives the same name however
/// its path is written (case, slashes, a trailing separator); `Local\` keeps it inside the user's session.
pub fn object_name(data_folder: &Path, kind: &str) -> String {
    let mut folder = data_folder
        .to_string_lossy()
        .to_lowercase()
        .replace('/', "\\");
    while folder.len() > 3 && folder.ends_with('\\') {
        folder.pop();
    }
    format!("Local\\deadloader-{:016x}-{kind}", fnv1a(folder.as_bytes()))
}

/// FNV-1a, 64 bit: a short, stable name for a path. Object names may not contain backslashes and are limited in
/// length, so the path itself can't be the name.
fn fnv1a(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, &b| {
        (hash ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

struct Created {
    handle: Owned,
    existed: bool,
}

fn create(name: &str, make: impl FnOnce(*const u16) -> HANDLE) -> io::Result<Created> {
    let wide: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
    let handle = make(wide.as_ptr());
    // SAFETY: plain call; read at once after the creating call, on the same thread.
    let error = unsafe { GetLastError() };
    if handle.is_null() {
        return Err(io::Error::from_raw_os_error(error as i32));
    }
    Ok(Created {
        handle: Owned(handle),
        existed: error == ERROR_ALREADY_EXISTS,
    })
}

/// A kernel handle closed on drop.
#[derive(Debug)]
struct Owned(HANDLE);

// SAFETY: a kernel handle is an opaque process-wide value; waiting on it, setting it and closing it are safe from
// any thread.
unsafe impl Send for Owned {}
// SAFETY: as above.
unsafe impl Sync for Owned {}

impl Drop for Owned {
    fn drop(&mut self) {
        // SAFETY: the handle came from a successful create call and is closed exactly once.
        unsafe { CloseHandle(self.0) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    /// A folder name no other test or run uses.
    fn folder(name: &str) -> PathBuf {
        PathBuf::from(format!(
            r"D:\deadloader-test\{name}-{}\deadloader-data",
            std::process::id()
        ))
    }

    fn first(folder: &Path) -> Instance {
        match start(folder).expect("start") {
            Start::First(instance) => instance,
            Start::Second => panic!("expected to be the first copy"),
        }
    }

    #[test]
    fn the_first_launch_holds_the_folder_and_a_second_one_asks_it_for_its_window() {
        let folder = folder("second");
        let running = first(&folder);
        assert!(running.holds());
        assert!(
            !running
                .wait_for_second_launch(Some(Duration::ZERO))
                .expect("wait"),
            "nobody asked yet"
        );

        assert!(matches!(start(&folder).expect("second"), Start::Second));
        assert!(
            running
                .wait_for_second_launch(Some(Duration::from_secs(5)))
                .expect("wait"),
            "the second launch asked for the window"
        );
        assert!(
            !running
                .wait_for_second_launch(Some(Duration::ZERO))
                .expect("wait"),
            "one launch, one request"
        );
    }

    #[test]
    fn copies_with_different_data_folders_run_side_by_side() {
        let a = first(&folder("side-a"));
        let b = first(&folder("side-b"));
        assert!(a.holds() && b.holds());
    }

    #[test]
    fn the_folder_is_free_again_when_the_copy_is_gone() {
        let folder = folder("again");
        drop(first(&folder));
        drop(first(&folder));
    }

    #[test]
    fn the_same_folder_is_the_same_copy_however_its_path_is_written() {
        let name = object_name(Path::new(r"D:\Games\deadloader-data"), "run");
        assert_eq!(
            object_name(Path::new("d:/games/DEADLOADER-DATA/"), "run"),
            name
        );
        assert_ne!(
            object_name(Path::new(r"D:\Games\other\deadloader-data"), "run"),
            name
        );
        assert_ne!(
            object_name(Path::new(r"D:\Games\deadloader-data"), "show"),
            name
        );
        assert!(name.starts_with(r"Local\deadloader-"));
        assert!(!name[r"Local\".len()..].contains('\\'), "{name}");

        let written_two_ways = first(Path::new(r"D:\deadloader-test\Same\deadloader-data"));
        assert!(matches!(
            start(Path::new("d:/deadloader-test/same/deadloader-data/")).expect("second"),
            Start::Second
        ));
        drop(written_two_ways);
    }
}
