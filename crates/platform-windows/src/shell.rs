//! Handing an address to Windows: Deadlock through Steam (Play, F4), Steam's check of the game files (D10, decision
//! 132), web pages in the user's browser (D1, decision 31) and folders in File Explorer. Only `https://`, those two
//! Steam links and existing folders are passed on; anything else is refused before Windows sees it. Also: showing a
//! file in File Explorer and opening a text file in Notepad, for paths the core chose (never one from the UI).

#![allow(unsafe_code)]

use std::ffi::OsStr;
use std::io;
use std::os::windows::ffi::OsStrExt;
use std::path::{Component, Path, PathBuf};
use windows_sys::Win32::System::SystemInformation::{
    GetSystemDirectoryW, GetSystemWindowsDirectoryW,
};
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

/// Steam's link that starts Deadlock (app 1422450).
pub const DEADLOCK_RUN_URL: &str = "steam://rungameid/1422450";

/// Steam's link that checks Deadlock's files and restores the originals (D10).
pub const DEADLOCK_VALIDATE_URL: &str = "steam://validate/1422450";

/// Whether an address may be opened: a web page over https, or Steam's links that start Deadlock or check its files.
pub fn may_open(url: &str) -> bool {
    let url = url.trim();
    is_plain_https(url) || url == DEADLOCK_RUN_URL || url == DEADLOCK_VALIDATE_URL
}

/// An `https://` address a browser reads the way it looks: no spaces, no backslash (browsers take it for a slash,
/// which moves where the host ends), and a host of plain ASCII without a name or password in front of it.
fn is_plain_https(url: &str) -> bool {
    let Some(rest) = url
        .get(..8)
        .filter(|scheme| scheme.eq_ignore_ascii_case("https://"))
        .and_then(|_| url.get(8..))
    else {
        return false;
    };
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    !host.is_empty()
        && !url.contains(char::is_whitespace)
        && !url.contains('\\')
        && host
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b':' | b'[' | b']'))
}

/// Opens `url` with the program Windows uses for it.
pub fn open_url(url: &str) -> io::Result<()> {
    if !may_open(url) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("only https pages and Steam's Deadlock links are opened, not {url}"),
        ));
    }
    execute(url.trim(), None)
}

/// File Explorer, which [`reveal`] starts. Programs are started by their full path in the Windows folders: a bare
/// name is looked up in the current folder first, where a planted copy could sit (e.g. Downloads, next to the exe).
pub fn explorer() -> io::Result<PathBuf> {
    folder(GetSystemWindowsDirectoryW).map(|d| d.join("explorer.exe"))
}

/// Notepad, which [`open_in_notepad`] starts (see [`explorer`]).
pub fn notepad() -> io::Result<PathBuf> {
    folder(GetSystemDirectoryW).map(|d| d.join("notepad.exe"))
}

/// A Windows folder from one of the `Get…DirectoryW` functions.
fn folder(get: unsafe extern "system" fn(*mut u16, u32) -> u32) -> io::Result<PathBuf> {
    let mut buffer = vec![0u16; 260];
    loop {
        let capacity = u32::try_from(buffer.len()).unwrap_or(u32::MAX);
        // SAFETY: `buffer` is writable for `capacity` UTF-16 units and outlives the call.
        let len = unsafe { get(buffer.as_mut_ptr(), capacity) } as usize;
        if len == 0 {
            return Err(io::Error::last_os_error());
        }
        if len < buffer.len() {
            return Ok(PathBuf::from(String::from_utf16_lossy(&buffer[..len])));
        }
        // Too small: `len` is the size needed, including the NUL.
        buffer.resize(len, 0);
    }
}

/// File Explorer's command line that opens the folder of `path` with `path` selected.
pub fn explorer_arguments(path: &Path) -> io::Result<String> {
    plain(path).map(|p| format!("/select,\"{p}\""))
}

/// Notepad's command line for `path`.
pub fn notepad_arguments(path: &Path) -> io::Result<String> {
    plain(path).map(|p| format!("\"{p}\""))
}

/// Shows `path` selected in its folder in File Explorer ("Open folder").
pub fn reveal(path: &Path) -> io::Result<()> {
    let arguments = explorer_arguments(path)?;
    execute(&explorer()?.to_string_lossy(), Some(&arguments))
}

/// Opens a text file in Notepad ("Open file" for `gameinfo.gi`, which has no program of its own).
pub fn open_in_notepad(path: &Path) -> io::Result<()> {
    let arguments = notepad_arguments(path)?;
    execute(&notepad()?.to_string_lossy(), Some(&arguments))
}

/// An absolute path without `..` or quotes, as text.
fn plain(path: &Path) -> io::Result<String> {
    let text = path.to_string_lossy();
    let ok = path.is_absolute()
        && !text.contains('"')
        && path
            .components()
            .all(|c| !matches!(c, Component::ParentDir));
    if !ok {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("not an absolute, plain path: {text}"),
        ));
    }
    Ok(text.into_owned())
}

fn execute(target: &str, parameters: Option<&str>) -> io::Result<()> {
    let wide = |s: &str| s.encode_utf16().chain(Some(0)).collect::<Vec<u16>>();
    let (verb, target) = (wide("open"), wide(target));
    let parameters = parameters.map(wide);
    // SAFETY: every string is NUL-terminated UTF-16 that outlives the call; the window and directory are optional and
    // passed as null, and so are the parameters when there are none.
    let result = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            verb.as_ptr(),
            target.as_ptr(),
            parameters.as_ref().map_or(std::ptr::null(), |p| p.as_ptr()),
            std::ptr::null(),
            SW_SHOWNORMAL,
        )
    };
    // ShellExecute reports success with a value above 32.
    if result as isize <= 32 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

/// Opens an existing folder, given by its full path, in File Explorer. Anything else (a file, a relative path, a
/// folder that isn't there) is refused before Windows sees it, so only a folder can ever be opened this way.
pub fn open_folder(path: &Path) -> io::Result<()> {
    if !path.is_absolute() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("only a full folder path is opened, not {}", path.display()),
        ));
    }
    if !std::fs::metadata(path)?.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("{} is not a folder", path.display()),
        ));
    }
    let wide = |s: &OsStr| s.encode_wide().chain(Some(0)).collect::<Vec<u16>>();
    let (verb, target) = (wide(OsStr::new("explore")), wide(path.as_os_str()));
    // SAFETY: both strings are NUL-terminated UTF-16 that outlive the call; the window, parameters and directory are
    // optional and passed as null.
    let result = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            verb.as_ptr(),
            target.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            SW_SHOWNORMAL,
        )
    };
    if result as isize <= 32 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_an_existing_folder_given_in_full_is_opened() {
        let dir =
            std::env::temp_dir().join(format!("deadloader-open-folder-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("dir");
        let file = dir.join("a.txt");
        std::fs::write(&file, b"x").expect("file");
        for refused in [Path::new("logs"), &file, &dir.join("missing")] {
            let err = open_folder(refused).expect_err("refused");
            assert!(
                matches!(
                    err.kind(),
                    io::ErrorKind::InvalidInput | io::ErrorKind::NotFound
                ),
                "{}: {err}",
                refused.display()
            );
        }
        std::fs::remove_dir_all(&dir).expect("cleanup");
    }

    #[test]
    fn only_web_pages_and_the_deadlock_link_are_opened() {
        assert!(may_open("https://gamebanana.com/mods/655209"));
        assert!(may_open("HTTPS://example.org/a?b=c"));
        assert!(may_open(DEADLOCK_RUN_URL));
        // What a browser would read differently from how it looks is refused: a backslash (read as a slash), a
        // name or password before the host, a host that is not plain ASCII.
        for refused in [
            r"https://evil.example\@gamebanana.com/mods/1",
            "https://gamebanana.com@evil.example/",
            "https://user:pw@gamebanana.com/",
            "https://gаmebanana.com/",
            "https:///gamebanana.com",
        ] {
            assert!(!may_open(refused), "{refused}");
        }
        assert!(
            may_open("https://gamebanana.com/mods/1?x=a@b#c@d"),
            "an @ after the host is fine"
        );
        for refused in [
            "",
            "https://",
            "http://example.org",
            "file:///C:/Windows/System32/calc.exe",
            "C:\\Windows\\notepad.exe",
            "steam://run/570",
            "steam://rungameid/1422450 -console",
            "https://example.org/a b",
            "javascript:alert(1)",
            "ms-settings:privacy",
        ] {
            assert!(!may_open(refused), "{refused}");
        }
    }

    #[test]
    fn steams_verify_link_for_deadlock_is_opened_too() {
        assert!(may_open(DEADLOCK_VALIDATE_URL));
        assert_eq!(DEADLOCK_VALIDATE_URL, "steam://validate/1422450");
        for refused in [
            "steam://validate/570",
            "steam://validate/1422450/",
            "steam://validate/1422450 -x",
        ] {
            assert!(!may_open(refused), "{refused}");
        }
    }

    #[test]
    fn explorer_and_notepad_are_started_from_the_windows_folders_by_full_path() {
        let explorer = explorer().expect("the Windows folder");
        let notepad = notepad().expect("the system folder");
        for (program, name) in [(&explorer, "explorer.exe"), (&notepad, "notepad.exe")] {
            assert!(program.is_absolute(), "{}", program.display());
            assert!(program.is_file(), "{}", program.display());
            assert_eq!(program.file_name().and_then(|n| n.to_str()), Some(name));
        }
        assert_eq!(notepad.parent().and_then(Path::parent), explorer.parent());
    }

    #[test]
    fn explorer_selects_the_item_it_is_given() {
        assert_eq!(
            explorer_arguments(Path::new(
                r"D:\Games\Deadlock\game\citadel\addons\pak01_dir.vpk"
            ))
            .expect("absolute"),
            r#"/select,"D:\Games\Deadlock\game\citadel\addons\pak01_dir.vpk""#
        );
    }

    #[test]
    fn only_absolute_plain_paths_are_shown() {
        for refused in [r"addons\pak01_dir.vpk", r#"D:\a"b"#, "", r"D:\a\..\b"] {
            assert!(explorer_arguments(Path::new(refused)).is_err(), "{refused}");
            assert!(notepad_arguments(Path::new(refused)).is_err(), "{refused}");
        }
    }

    #[test]
    fn notepad_gets_the_file_quoted() {
        assert_eq!(
            notepad_arguments(Path::new(r"D:\Games\Deadlock\game\citadel\gameinfo.gi"))
                .expect("absolute"),
            r#""D:\Games\Deadlock\game\citadel\gameinfo.gi""#
        );
    }

    #[test]
    fn a_refused_address_never_reaches_windows() {
        let err = open_url("file:///C:/Windows/System32/calc.exe").expect_err("refused");
        assert_eq!(err.kind(), io::ErrorKind::InvalidInput);
    }
}
