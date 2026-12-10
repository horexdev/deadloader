//! deadloader: one window, no tray; closing the window ends the process (decision 95).

// Release builds are GUI programs without a console window.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod activity;
mod app_update;
mod backend;
mod catalog;
mod commands;
mod crash;
mod downloads;
mod events;
mod game;
mod network;
mod paths;
#[cfg(test)]
mod policy;
mod progress;
mod protocol;
mod push;
mod setup;
mod startup;
mod updates;
mod webview;

use std::process::ExitCode;

fn main() -> ExitCode {
    // Before anything loads a library by name: system DLLs come from System32, never from the folder deadloader
    // happens to sit in.
    #[cfg(windows)]
    deadloader_platform_windows::dll::only_from_system32();
    match startup::run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            // The window never came up, and a release build has no console: say it in a message box.
            eprintln!("deadloader: {error}");
            startup::show_outside_the_window(&error.to_string());
            ExitCode::FAILURE
        }
    }
}
