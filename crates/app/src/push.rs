//! What the core tells the UI by itself: the game starting and stopping (with decision 143's apply after it closes),
//! files dropped on the window, and the start notices. The Tauri glue (threads, window events) lives in `startup.rs`;
//! everything here runs synchronously so it can be tested.

use crate::backend::Backend;
use crate::events::{Outbox, UiEvent};
use std::path::PathBuf;
use std::time::Duration;

/// How often the watcher looks for the game. One process-list snapshot costs about a millisecond, so this stays far
/// inside the idle CPU budget (120).
pub const GAME_POLL: Duration = Duration::from_secs(2);

/// Every this many looks without the game running, `gameinfo.gi` is checked too (F5): Steam can update Deadlock
/// while deadloader is open. Half a minute; the check reads one small file per game folder that holds our files.
pub const GUARD_EVERY: u32 = 15;

/// Remembers whether the game ran at the last look.
#[derive(Debug, Default)]
pub struct GameWatch {
    running: Option<bool>,
    /// Looks since `gameinfo.gi` was last checked.
    since_guard: u32,
}

impl GameWatch {
    pub fn new() -> Self {
        Self::default()
    }

    /// One look at the game: tells the UI when it started or stopped (the first look always tells), and applies what
    /// waited for it once it is closed (143). The first look counts as a close too, so changes left waiting when
    /// deadloader was last closed with the game running are applied now. Returns the new state when it changed.
    pub fn tick(&mut self, backend: &Backend, outbox: &Outbox) -> Option<bool> {
        let running = backend.game_running();
        if self.running == Some(running) {
            self.since_guard += 1;
            if !running && self.since_guard >= GUARD_EVERY {
                self.guard(backend, outbox);
            }
            return None;
        }
        self.running = Some(running);
        outbox.send(UiEvent::Game { running });
        if running {
            return Some(true);
        }
        match backend.game_closed() {
            Ok(Some(after)) => outbox.send(UiEvent::AppliedAfterGame {
                changes: after.changes,
                items: after.items,
                library: after.library,
            }),
            Ok(None) => {}
            Err(message) => outbox.send(UiEvent::ApplyAfterGameFailed {
                message: backend.reported(message),
            }),
        }
        // After the apply above: it puts our lines back itself when it has something to place.
        self.guard(backend, outbox);
        Some(false)
    }

    /// F5: a game update resets `gameinfo.gi`; our lines go back in, or the UI is told that they are missing.
    fn guard(&mut self, backend: &Backend, outbox: &Outbox) {
        use crate::backend::GameinfoGuard;
        use crate::events::Notice;
        self.since_guard = 0;
        if let Some(found) = backend.guard_gameinfo() {
            outbox.send(UiEvent::Notice(Notice::GameUpdated {
                fixed: found == GameinfoGuard::Fixed,
            }));
        }
    }
}

/// Files dropped on the window: imported like "Add from disk", the outcome pushed to the UI.
pub fn import_dropped(backend: &Backend, outbox: &Outbox, paths: &[PathBuf]) {
    outbox.send(UiEvent::DragHover { over: false });
    if paths.is_empty() {
        return;
    }
    match backend.import_paths(paths) {
        Ok(outcomes) => outbox.send(UiEvent::Dropped { outcomes }),
        Err(message) => outbox.send(UiEvent::DropFailed {
            message: backend.reported(message),
        }),
    }
}

/// The start notices, once.
pub fn start_notices(backend: &Backend, outbox: &Outbox) {
    for notice in backend.take_notices() {
        outbox.send(UiEvent::Notice(notice));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backend::tests::{
        FakeGame, Fixture, Lines, VANILLA, applied_then_updated, with_game,
    };
    use crate::events::Notice;
    use crate::events::tests::Recorder;
    use deadloader_core::message::MessageId;
    use std::sync::atomic::Ordering;

    fn listening() -> (Outbox, Recorder) {
        let outbox = Outbox::new();
        let ui = Recorder::default();
        outbox.connect(Box::new(ui.clone()));
        (outbox, ui)
    }

    #[test]
    fn the_ui_hears_when_the_game_starts_and_stops_and_only_then() {
        let f = Fixture::new("watch");
        let game = FakeGame::default();
        let backend = f.backend(&game);
        let (outbox, ui) = listening();
        let mut watch = GameWatch::new();

        watch.tick(&backend, &outbox);
        assert_eq!(ui.take(), [UiEvent::Game { running: false }]);
        watch.tick(&backend, &outbox);
        assert!(ui.take().is_empty());

        game.running.store(true, Ordering::Relaxed);
        watch.tick(&backend, &outbox);
        watch.tick(&backend, &outbox);
        assert_eq!(ui.take(), [UiEvent::Game { running: true }]);

        game.running.store(false, Ordering::Relaxed);
        watch.tick(&backend, &outbox);
        assert_eq!(ui.take(), [UiEvent::Game { running: false }]);
    }

    fn game_updated(events: &[UiEvent]) -> Vec<bool> {
        events
            .iter()
            .filter_map(|e| match e {
                UiEvent::Notice(Notice::GameUpdated { fixed }) => Some(*fixed),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn after_a_game_update_the_first_look_puts_our_lines_back_and_says_so() {
        let f = Fixture::new("watchf5");
        let game = with_game(&f);
        let (backend, file) = applied_then_updated(&f, &game);
        let (outbox, ui) = listening();
        let mut watch = GameWatch::new();

        watch.tick(&backend, &outbox);
        assert_eq!(game_updated(&ui.take()), [true]);
        assert!(
            std::fs::read_to_string(&file)
                .expect("gameinfo")
                .contains("citadel/addons")
        );
        watch.tick(&backend, &outbox);
        assert!(game_updated(&ui.take()).is_empty());
    }

    #[test]
    fn an_update_while_deadloader_is_open_is_seen_at_the_next_regular_look() {
        let f = Fixture::new("watchf5open");
        let game = with_game(&f);
        let (backend, file) = applied_then_updated(&f, &game);
        let (outbox, ui) = listening();
        let mut watch = GameWatch::new();
        watch.tick(&backend, &outbox);
        ui.take();

        std::fs::write(&file, VANILLA).expect("the next update");
        for _ in 1..GUARD_EVERY {
            watch.tick(&backend, &outbox);
        }
        assert!(game_updated(&ui.take()).is_empty(), "not looked at yet");
        watch.tick(&backend, &outbox);
        assert_eq!(game_updated(&ui.take()), [true]);
    }

    #[test]
    fn with_automatic_fixing_off_the_ui_is_told_that_mods_need_a_fix() {
        let f = Fixture::new("watchf5off");
        let game = with_game(&f);
        let (backend, file) = applied_then_updated(&f, &game);
        let mut settings = backend.settings().expect("settings");
        settings.game.auto_fix_gameinfo = false;
        backend.update_settings(settings).expect("saved");
        let (outbox, ui) = listening();
        let mut watch = GameWatch::new();

        watch.tick(&backend, &outbox);
        assert_eq!(game_updated(&ui.take()), [false]);
        assert_eq!(std::fs::read_to_string(&file).expect("gameinfo"), VANILLA);
    }

    #[test]
    fn closing_the_game_applies_the_waiting_changes_and_says_so() {
        let f = Fixture::new("watchapply");
        let game = FakeGame {
            installs: vec![f.game()],
            ..FakeGame::default()
        };
        let backend = f.backend(&game);
        backend
            .import_paths(&[f.mod_file("haze.vpk", "models/haze/body.vmdl_c")])
            .expect("imported");
        let id = backend.apply().expect("applied").library.mods[0].id.clone();
        let (outbox, ui) = listening();
        let mut watch = GameWatch::new();
        game.running.store(true, Ordering::Relaxed);
        watch.tick(&backend, &outbox);
        backend.set_enabled(&id, false).expect("off");
        ui.take();

        game.running.store(false, Ordering::Relaxed);
        watch.tick(&backend, &outbox);
        let events = ui.take();
        assert_eq!(events[0], UiEvent::Game { running: false });
        let UiEvent::AppliedAfterGame {
            changes,
            items,
            library,
        } = &events[1]
        else {
            panic!("{events:?}");
        };
        assert_eq!(*changes, 1);
        // N12 names what went in, as data the UI words.
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].mod_id, id);
        assert_eq!(items[0].name, library.mods[0].name);
        assert_eq!(items[0].change, deadloader_core::pending::Change::Disable);
        assert!(!library.pending);
        assert!(!f.addons().join("pak01_dir.vpk").exists());
    }

    #[test]
    fn a_failed_apply_after_the_game_is_reported() {
        let f = Fixture::new("watchfail");
        let game = FakeGame {
            installs: vec![f.game()],
            ..FakeGame::default()
        };
        let backend = f.backend(&game);
        backend
            .import_paths(&[f.mod_file("haze.vpk", "models/haze/body.vmdl_c")])
            .expect("imported");
        let id = backend.library().expect("library").mods[0].id.clone();
        backend.set_enabled(&id, false).expect("off");
        backend.apply().expect("applied");
        let (outbox, ui) = listening();
        let mut watch = GameWatch::new();
        game.running.store(true, Ordering::Relaxed);
        watch.tick(&backend, &outbox);
        backend.set_enabled(&id, true).expect("on");
        let lines = std::sync::Arc::new(Lines::default());
        backend.log_errors_to(std::sync::Arc::clone(&lines) as _);
        // The game folder disappears while the game runs (e.g. Steam moved it).
        std::fs::remove_dir_all(f.dir.join("Deadlock")).expect("moved away");
        ui.take();

        game.running.store(false, Ordering::Relaxed);
        watch.tick(&backend, &outbox);
        let events = ui.take();
        assert!(
            matches!(&events[1], UiEvent::ApplyAfterGameFailed { message } if message.args.contains_key("log_id")),
            "{events:?}"
        );
        let written = lines.0.lock().expect("lines").clone();
        assert_eq!(written.len(), 1, "{written:?}");
    }

    #[test]
    fn dropped_files_are_imported_and_reported() {
        let f = Fixture::new("drop");
        let backend = f.backend(&FakeGame::default());
        let (outbox, ui) = listening();
        let text = f.dir.join("notes.txt");
        std::fs::write(&text, "not a mod").expect("txt");
        import_dropped(
            &backend,
            &outbox,
            &[f.mod_file("haze.vpk", "models/haze/body.vmdl_c"), text],
        );
        let events = ui.take();
        assert_eq!(events[0], UiEvent::DragHover { over: false });
        let UiEvent::Dropped { outcomes } = &events[1] else {
            panic!("{events:?}");
        };
        assert!(outcomes[0].is_ok());
        assert_eq!(outcomes[1].as_ref().expect_err("refused").id, MessageId::E8);
        assert_eq!(backend.library().expect("library").mods.len(), 1);
    }

    #[test]
    fn a_drop_on_a_library_that_failed_to_open_says_why() {
        let f = Fixture::new("dropfail");
        let data = f.dir.join("deadloader-data");
        std::fs::create_dir_all(&data).expect("data");
        std::fs::write(data.join("manifest.json"), "{ broken").expect("manifest");
        let backend = f.backend(&FakeGame::default());
        let lines = std::sync::Arc::new(Lines::default());
        backend.log_errors_to(std::sync::Arc::clone(&lines) as _);
        let (outbox, ui) = listening();
        import_dropped(
            &backend,
            &outbox,
            &[f.mod_file("haze.vpk", "models/haze/body.vmdl_c")],
        );
        // The cause is in the log, and the message leads there.
        assert!(matches!(
            &ui.take()[1],
            UiEvent::DropFailed { message }
                if message.id == MessageId::E23 && message.args.contains_key("log_id")
        ));
    }

    #[test]
    fn the_start_notices_are_sent_once() {
        let f = Fixture::new("startnotices");
        let data = f.dir.join("deadloader-data");
        std::fs::create_dir_all(&data).expect("data");
        std::fs::write(data.join("settings.json"), r#"{"schema": 1, "zzz": 1}"#).expect("settings");
        let backend = f.backend(&FakeGame::default());
        let (outbox, ui) = listening();
        start_notices(&backend, &outbox);
        start_notices(&backend, &outbox);
        assert_eq!(
            ui.take(),
            [UiEvent::Notice(Notice::SettingsCorrected {
                fields: vec!["zzz".to_owned()]
            })]
        );
    }
}
