//! What is left behind when deadloader has to stop by itself (decision 86): a crash report next to the logs, and a
//! message on screen. Release builds have no console and end at once on a panic, so without this a crash would
//! leave nothing to report.
//!
//! The report stays on the PC like every other log; nothing is sent anywhere.

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// The window title of the messages shown outside the app's own window.
pub const TITLE: &str = "deadloader";

/// The report's text: what failed, where in the code, which version.
pub fn report(
    version: &str,
    message: &str,
    location: Option<(&str, u32)>,
    backtrace: &str,
) -> String {
    let place = location.map_or_else(
        || "unknown place".to_owned(),
        |(file, line)| format!("{file}:{line}"),
    );
    format!(
        "deadloader {version} stopped because of a mistake in its code.\n\n\
         What: {message}\n\
         Where: {place}\n\n\
         Backtrace:\n{backtrace}\n"
    )
}

/// Writes a report into `logs` as `crash-<unix ms>.txt` and returns its path.
pub fn write(logs: &Path, unix_ms: u128, text: &str) -> std::io::Result<PathBuf> {
    std::fs::create_dir_all(logs)?;
    let path = logs.join(format!("crash-{unix_ms}.txt"));
    std::fs::write(&path, text)?;
    Ok(path)
}

/// What the user reads when the app stops: where the report is, or that it could not be written.
pub fn farewell(written: Option<&Path>) -> String {
    match written {
        Some(path) => format!(
            "deadloader ran into a mistake in its own code and has to close.\n\n\
             A report was saved here:\n{}\n\n\
             Nothing is sent anywhere. If this keeps happening, attach the report to an issue on GitHub.",
            path.display()
        ),
        None => "deadloader ran into a mistake in its own code and has to close.\n\n\
                 A report could not be saved."
            .to_owned(),
    }
}

/// The text of a panic: what was passed to `panic!`.
fn payload(info: &std::panic::PanicHookInfo<'_>) -> String {
    let any = info.payload();
    any.downcast_ref::<&str>()
        .map(|s| (*s).to_owned())
        .or_else(|| any.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "no message".to_owned())
}

/// From now on a panic writes its report into `logs` and tells `notify` what to show, before the process ends.
pub fn install(logs: PathBuf, version: &'static str, notify: fn(&str)) {
    std::panic::set_hook(Box::new(move |info| {
        let location = info.location().map(|l| (l.file(), l.line()));
        let backtrace = std::backtrace::Backtrace::force_capture().to_string();
        let text = report(version, &payload(info), location, &backtrace);
        let unix_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_millis());
        let written = write(&logs, unix_ms, &text).ok();
        notify(&farewell(written.as_deref()));
    }));
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    fn temp(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("deadloader-crash-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn the_report_says_what_failed_where_and_in_which_version() {
        let text = report(
            "0.2.0",
            "index out of range",
            Some(("crates/core/src/vpk.rs", 141)),
            "frames",
        );
        assert!(text.contains("deadloader 0.2.0"), "{text}");
        assert!(text.contains("What: index out of range"), "{text}");
        assert!(text.contains("Where: crates/core/src/vpk.rs:141"), "{text}");
        assert!(text.contains("frames"), "{text}");
        assert!(report("0.2.0", "x", None, "").contains("Where: unknown place"));
    }

    #[test]
    fn the_report_is_written_next_to_the_logs_even_when_the_folder_is_not_there_yet() {
        let logs = temp("write").join("logs");
        let path = write(&logs, 1_796_900_000_000, "text").expect("written");
        assert_eq!(path, logs.join("crash-1796900000000.txt"));
        assert_eq!(std::fs::read_to_string(&path).expect("read"), "text");
        let _ = std::fs::remove_dir_all(temp("write"));
    }

    #[test]
    fn the_user_is_told_where_the_report_is_and_that_nothing_is_sent() {
        let text = farewell(Some(Path::new(
            r"D:\deadloader\deadloader-data\logs\crash-1.txt",
        )));
        assert!(
            text.contains(r"D:\deadloader\deadloader-data\logs\crash-1.txt"),
            "{text}"
        );
        assert!(text.contains("Nothing is sent anywhere"), "{text}");
        assert!(farewell(None).contains("could not be saved"));
    }

    static SHOWN: Mutex<Vec<String>> = Mutex::new(Vec::new());

    fn remember(text: &str) {
        SHOWN
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push(text.to_owned());
    }

    #[test]
    fn a_panic_leaves_a_report_and_a_message() {
        let logs = temp("hook").join("logs");
        let before = std::panic::take_hook();
        install(logs.clone(), "0.2.0", remember);
        let caught = std::panic::catch_unwind(|| panic!("the test's own panic"));
        std::panic::set_hook(before);
        assert!(caught.is_err());

        let reports: Vec<PathBuf> = std::fs::read_dir(&logs)
            .expect("logs")
            .map(|e| e.expect("entry").path())
            .collect();
        assert_eq!(reports.len(), 1, "{reports:?}");
        let text = std::fs::read_to_string(&reports[0]).expect("report");
        assert!(text.contains("What: the test's own panic"), "{text}");
        assert!(text.contains("crash.rs"), "{text}");
        let shown = SHOWN
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone();
        assert!(shown.iter().any(|s| s.contains("crash-")), "{shown:?}");
        let _ = std::fs::remove_dir_all(temp("hook"));
    }
}
