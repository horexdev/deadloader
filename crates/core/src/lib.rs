//! Domain logic of deadloader: library, profiles, VPK parsing, the gameinfo.gi guard, planning of enable/disable
//! operations, the intent journal, conflict detection and the manifest. No network code; the filesystem, processes and
//! the clock are reached through traits so everything here is testable without a game install.

pub mod activity;
pub mod addons;
pub mod apply;
pub mod backups;
pub mod cache;
pub mod camera;
pub mod engine;
pub mod favourites;
pub mod fs;
pub mod gamedir;
pub mod gameinfo;
mod hex;
pub mod import;
pub mod journal;
pub mod library;
pub mod log;
pub mod message;
pub mod overlap;
pub mod pending;
pub mod place;
pub mod profiles;
pub mod remove;
pub mod selection;
pub mod session;
pub mod settings;
pub mod setup;
pub mod steam;
#[cfg(test)]
pub(crate) mod testing;
pub mod updates;
pub mod vdf;
pub mod vpk;
pub mod wipe;
