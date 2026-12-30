//! What the UI's commands call: the open session and the game on this PC, with no domain logic of its own beyond
//! decision 138 (edits to the applied profile take effect at once while the game is closed).

use crate::events::Notice;
use deadloader_core::library::{CameraState, Source};
use deadloader_core::log::{Clock, FileEvent, FileOp, Outcome};
use deadloader_core::message::{Area, MessageId, ToUserMessage, UserMessage, from_io};
use deadloader_core::profiles::ProfileError;
use deadloader_core::remove::{Delete, Permanently, RemovalPlan, RemoveError, Removed, Target};
use deadloader_core::session::{
    Detected, EditRefused, EditSaved, InstallationView, RollbackPreview, RolledBack,
};
use deadloader_core::session::{
    ImportOutcome, LibraryView, ProfileImported, Session, SessionError, SharedLog,
};
use deadloader_core::settings::{CatalogChoice, Deletion, Lang, Settings};
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

/// The game as seen from this PC: whether it runs, and where Steam has it installed.
/// Windows could not open one of Steam's links (Play, "Verify in Steam"): Steam is not installed, or nothing is
/// registered for `steam://`. Not a mistake in deadloader, and not a missing game folder either.
fn steam_did_not_open(error: &std::io::Error) -> UserMessage {
    UserMessage::new(MessageId::E2).arg("reason", "steam").arg(
        "detail",
        format!("Windows could not open Steam's link: {error}"),
    )
}

/// What [`Backend::guard_gameinfo`] did or found after a game update (F5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameinfoGuard {
    /// Our lines were put back (N1).
    Fixed,
    /// The file is the original and automatic fixing is off: mods won't load until the user fixes it.
    NeedsFix,
}

pub trait Game: Send + Sync {
    fn running(&self) -> bool;
    fn installations(&self) -> Vec<PathBuf>;
    /// Starts Deadlock the way Steam does.
    fn launch(&self) -> std::io::Result<()>;
    fn move_to_recycle_bin(&self, path: &Path) -> std::io::Result<()>;
    /// The installations Steam knows, with their library and build (Settings → Game).
    fn detected(&self) -> Vec<Detected> {
        self.installations()
            .into_iter()
            .map(|game_root| Detected {
                game_root,
                library: None,
                build_id: None,
            })
            .collect()
    }

    /// Hands a request to Windows: Steam's check of the game files, or a file shown in Explorer or Notepad.
    fn shell(&self, request: &ShellRequest) -> std::io::Result<()>;
}

/// What deadloader asks Windows to show. Paths are always ones the core chose.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShellRequest {
    /// `steam://validate/1422450` (D10, decision 132).
    VerifyGameFiles,
    /// File Explorer with this item selected.
    Reveal(PathBuf),
    /// Notepad with this file (`gameinfo.gi` has no program of its own).
    Notepad(PathBuf),
}

impl ShellRequest {
    /// The program and its command line, for the log (ADR 0009: external programs are logged).
    pub fn describe(&self) -> (String, String) {
        match self {
            Self::VerifyGameFiles => ("steam".to_owned(), "steam://validate/1422450".to_owned()),
            Self::Reveal(p) => (
                "explorer.exe".to_owned(),
                format!("/select,\"{}\"", p.display()),
            ),
            Self::Notepad(p) => ("notepad.exe".to_owned(), format!("\"{}\"", p.display())),
        }
    }
}

/// Where "Open file" / "Open folder" point: places the core knows, never a path from the UI.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Place {
    /// The game's `gameinfo.gi` (D10).
    Gameinfo,
    /// A foreign item of the game's `addons` folder, by name (F9).
    Foreign { name: String },
    /// A library mod's files (mod details).
    ModFiles { mod_id: String },
    /// The file the last profile export wrote ("Show in folder" on its toast).
    ExportedProfile,
}

/// S9's content: the pending changes plus what the last automatic apply did, while it can be undone (143, 147).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Pending {
    #[serde(flatten)]
    pub view: deadloader_core::session::PendingView,
    /// What went into the game folder when the game was last closed; Undo is offered until the next change.
    pub applied_after_game: Option<AfterGameChanges>,
    /// The pending changes are the Undo of the apply at this time, waiting for the game to close.
    pub undoing: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AfterGameChanges {
    pub changes: Vec<deadloader_core::pending::PendingChange>,
    pub at_unix_ms: i64,
}

/// The game's `addons` folder, foreign items only (F9).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ForeignReport {
    /// The game folder looked at; `None`: Deadlock wasn't found.
    pub root: Option<String>,
    pub items: Vec<deadloader_core::session::ForeignView>,
}

/// D11's result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Taken {
    pub mod_id: String,
    pub changed: Changed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum GameinfoState {
    /// Our line is in: mods load.
    Ours,
    /// The original: our line goes in at the next apply.
    Vanilla,
    /// Changed by another program (D10, E3).
    Foreign,
    /// No game folder or no file.
    Missing,
}

/// D10's content.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GameinfoStatus {
    pub state: GameinfoState,
    pub path: Option<String>,
    /// Only for [`GameinfoState::Foreign`].
    pub diff: Option<deadloader_core::gameinfo::Diff>,
}

/// What Undo after an automatic apply goes back to.
struct AutoApplied {
    restore: deadloader_core::library::Profile,
    changes: Vec<deadloader_core::pending::PendingChange>,
    at_unix_ms: i64,
}

/// What "Discard all" threw away: the selected profile and its mods as they were, for "Bring back" (decision 221).
struct Discarded {
    selected: String,
    profile: Option<deadloader_core::library::Profile>,
}

fn now_unix_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()
        .and_then(|d| i64::try_from(d.as_millis()).ok())
        .unwrap_or(0)
}

/// The recycle bin as a way to delete library files (decision 42).
struct RecycleBin<'a>(&'a dyn Game);

impl Delete for RecycleBin<'_> {
    fn delete(&self, path: &Path) -> std::io::Result<()> {
        self.0.move_to_recycle_bin(path)
    }
}

/// One library file the camera check looked at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CameraChecked {
    pub file: String,
    pub state: CameraState,
    /// The hero models that decided it, as `path: result`.
    pub models: Vec<String>,
    /// Why the file itself could not be read, when it could not.
    pub error: Option<String>,
    pub millis: u64,
}

pub struct Backend {
    session: Mutex<Option<Session>>,
    /// Why the session could not be opened (the UI shows it instead of the library).
    start_error: Option<UserMessage>,
    game: Box<dyn Game>,
    log: SharedLog,
    /// What the start found, until the UI takes it.
    notices: Mutex<Vec<Notice>>,
    /// Edits made while the game ran since the last apply, for N12.
    edits_waiting: AtomicUsize,
    /// Told about every saved settings change (the network client, the catalog).
    settings_listeners: Mutex<Vec<SettingsListener>>,
    /// The last automatic apply after the game closed, until the next change (147).
    auto: Mutex<Option<AutoApplied>>,
    /// Where a failed command is written (the app log), so its message can name the entry; known after the start.
    error_log: std::sync::OnceLock<std::sync::Arc<dyn deadloader_catalog::AppLog>>,
    /// The pending changes undo the automatic apply of this time.
    undoing: Mutex<Option<i64>>,
    /// The last "Discard all", until the next change of any kind.
    discarded: Mutex<Option<Discarded>>,
    /// N6 was looked for (once per start).
    foreign_told: std::sync::atomic::AtomicBool,
    /// F5 with automatic fixing off: the user was told that `gameinfo.gi` is the original again.
    gameinfo_told: std::sync::atomic::AtomicBool,
    /// The camera check could not store its answers: it stops until the next start instead of reading the same
    /// files again every two seconds.
    camera_stopped: std::sync::atomic::AtomicBool,
    /// Unused camera repairs were looked for (once per start).
    camera_swept: std::sync::atomic::AtomicBool,
    /// Told how far a running apply is (the applying banner), thinned out by [`crate::progress::Throttle`].
    apply_listener: Mutex<Option<ApplyListener>>,
    /// The throttle's quiet start and spacing.
    progress_timing: Mutex<(std::time::Duration, std::time::Duration)>,
    /// Where the last profile export of this session went.
    last_export: Mutex<Option<PathBuf>>,
    /// The last mod update check: GameBanana's answers, and the report the UI has. Locked before the session.
    update_check: Mutex<Option<(crate::updates::Answers, crate::updates::UpdateReport)>>,
    /// Told when a change of the library changes that report.
    updates_listener: Mutex<Option<UpdatesListener>>,
}

pub type SettingsListener = Box<dyn Fn(&Settings) + Send + Sync>;
pub type UpdatesListener = Box<dyn Fn(&crate::updates::UpdateReport) + Send + Sync>;
pub type ApplyListener = Box<dyn Fn(&crate::progress::Applying) + Send + Sync>;

/// The result of a change in the library.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Changed {
    pub library: LibraryView,
    /// The change was put into the game folder right away (138).
    pub applied: bool,
    /// The game is running; the change waits until it is closed (N4).
    pub waiting_for_game: bool,
}

/// The game as the sidebar shows it: running or not, and the folder the selected profile goes into (153).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GameStatus {
    pub running: bool,
    /// The profile's game folder, else the first one Steam knows; `None`: Deadlock wasn't found.
    pub root: Option<String>,
    /// How many installations Steam knows: the sidebar names the drive only when there is more than one.
    pub installations: usize,
}

/// A download put into the library (F2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Installed {
    pub outcome: ImportOutcome,
    /// `None` while the user has to pick variants first (D4, then `choose`).
    pub changed: Option<Changed>,
}

/// One replaced GameBanana file after its update arrived (D5).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum UpdateStep {
    /// Every old file had one clear partner: the update is in the library and, when it can be, in the game.
    Applied { mod_id: String, changed: Changed },
    /// Some old file has no clear partner: the user maps them (`confirm_update`); the new files wait, not enabled.
    NeedsMapping {
        mod_id: String,
        replaced: u64,
        new_files: Vec<String>,
        proposals: Vec<deadloader_core::session::UpdateProposal>,
        version: Option<String>,
    },
    /// The update was installed before: "Update" was pressed again. What of it still waited is in the game now, when
    /// it can be.
    AlreadyInstalled { mod_id: String, changed: Changed },
}

/// The game was closed and what changed while it ran went into its folder (N12).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AfterGame {
    pub changes: usize,
    /// What went in, by mod and aspect (N12 names them).
    pub items: Vec<deadloader_core::pending::PendingChange>,
    pub library: LibraryView,
}

/// The Profiles screen (S5): every profile, which one is selected, and the game folders a profile can go into.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ProfilesView {
    pub selected: String,
    /// Steam's installations, then the ones added by hand in Settings.
    pub installations: Vec<String>,
    pub profiles: Vec<deadloader_core::session::ProfileOverview>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ApplyResult {
    pub library: LibraryView,
    pub changed: bool,
    /// `gameinfo.gi` was changed by another program, so mods won't load until it is fixed (E3, D10).
    pub gameinfo_foreign: bool,
}

impl Backend {
    pub fn start(data_dir: &Path, game: Box<dyn Game>, log: SharedLog) -> Self {
        match Session::open(data_dir, log.clone()) {
            Ok(opened) => Self {
                session: Mutex::new(Some(opened.session)),
                start_error: None,
                game,
                log,
                notices: Mutex::new(opened.notices.iter().map(Notice::from).collect()),
                edits_waiting: AtomicUsize::new(0),
                settings_listeners: Mutex::new(Vec::new()),
                auto: Mutex::new(None),
                error_log: std::sync::OnceLock::new(),
                undoing: Mutex::new(None),
                discarded: Mutex::new(None),
                foreign_told: std::sync::atomic::AtomicBool::new(false),
                gameinfo_told: std::sync::atomic::AtomicBool::new(false),
                camera_stopped: std::sync::atomic::AtomicBool::new(false),
                camera_swept: std::sync::atomic::AtomicBool::new(false),
                apply_listener: Mutex::new(None),
                progress_timing: Mutex::new((crate::progress::QUIET, crate::progress::EVERY)),
                last_export: Mutex::new(None),
                update_check: Mutex::new(None),
                updates_listener: Mutex::new(None),
            },
            Err(e) => Self {
                session: Mutex::new(None),
                start_error: Some(e.user_message()),
                game,
                log,
                notices: Mutex::new(Vec::new()),
                edits_waiting: AtomicUsize::new(0),
                settings_listeners: Mutex::new(Vec::new()),
                auto: Mutex::new(None),
                error_log: std::sync::OnceLock::new(),
                undoing: Mutex::new(None),
                discarded: Mutex::new(None),
                foreign_told: std::sync::atomic::AtomicBool::new(false),
                gameinfo_told: std::sync::atomic::AtomicBool::new(false),
                camera_stopped: std::sync::atomic::AtomicBool::new(false),
                camera_swept: std::sync::atomic::AtomicBool::new(false),
                apply_listener: Mutex::new(None),
                progress_timing: Mutex::new((crate::progress::QUIET, crate::progress::EVERY)),
                last_export: Mutex::new(None),
                update_check: Mutex::new(None),
                updates_listener: Mutex::new(None),
            },
        }
    }

    /// Failed commands are written to `log` from now on.
    pub fn log_errors_to(&self, log: std::sync::Arc<dyn deadloader_catalog::AppLog>) {
        let _ = self.error_log.set(log);
    }

    /// A command failed: the app log gets the message (an internal error as an error, a refusal as a warning) and the
    /// message gets the entry's id as `log_id`, so D12 can link to it in Activity. A message naming its own entry
    /// already (E4) is left as it is.
    pub fn reported(&self, message: UserMessage) -> UserMessage {
        let Some(log) = self.error_log.get() else {
            return message;
        };
        if message.args.contains_key("log_id") {
            return message;
        }
        let level = if message.id == MessageId::Internal {
            deadloader_core::log::Level::Error
        } else {
            deadloader_core::log::Level::Warn
        };
        let fields = serde_json::Map::from_iter([
            (
                "message".to_owned(),
                serde_json::to_value(message.id).unwrap_or_default(),
            ),
            (
                "args".to_owned(),
                serde_json::to_value(&message.args).unwrap_or_default(),
            ),
        ]);
        match log.write(level, "command failed", fields) {
            Some(id) => message.arg("log_id", id),
            None => message,
        }
    }

    /// A mistake of the UI itself (an exception, not a core message): the app log gets it as an error with its stack,
    /// masked like every line, and the entry's id comes back for D12's Details; `None` before the log is known or when
    /// the line could not be written. The UI's texts are cut to a sane size.
    pub fn ui_error(&self, error: &str, stack: Option<&str>) -> Option<String> {
        let log = self.error_log.get()?;
        let mut fields = serde_json::Map::from_iter([(
            "error".to_owned(),
            serde_json::Value::String(cut(error, UI_ERROR_TEXT)),
        )]);
        if let Some(stack) = stack {
            fields.insert(
                "stack".to_owned(),
                serde_json::Value::String(cut(stack, UI_ERROR_STACK)),
            );
        }
        log.write(deadloader_core::log::Level::Error, "ui error", fields)
    }

    /// Like [`Backend::reported`], for a start notice that tells of something unreadable.
    fn notice_reported(&self, notice: Notice) -> Notice {
        match notice {
            Notice::SettingsUnreadable { message } => Notice::SettingsUnreadable {
                message: self.reported(message),
            },
            Notice::DamagedFiles { files, .. } => {
                let ids: Vec<&str> = files.iter().map(|f| f.id.as_str()).collect();
                let log_id = self.warn(
                    "library files are missing or damaged",
                    [("files", serde_json::json!(ids))],
                );
                Notice::DamagedFiles { files, log_id }
            }
            other => other,
        }
    }

    /// A warning in the app log; the id of its entry.
    fn warn<const N: usize>(
        &self,
        msg: &str,
        fields: [(&str, serde_json::Value); N],
    ) -> Option<String> {
        let fields = fields.into_iter().map(|(k, v)| (k.to_owned(), v)).collect();
        self.error_log
            .get()?
            .write(deadloader_core::log::Level::Warn, msg, fields)
    }

    /// The Advanced editor refused `file`: a cause the editor can't point at in the text goes to the log.
    fn refusal_reported(&self, file: &str, refused: EditRefused) -> EditRefused {
        match refused {
            EditRefused::Invalid { detail, .. } => {
                let log_id = self.warn(
                    "an edited file was refused",
                    [("file", file.into()), ("error", detail.as_str().into())],
                );
                EditRefused::Invalid { detail, log_id }
            }
            EditRefused::Failed { message } => EditRefused::Failed {
                message: self.reported(message),
            },
            shown_in_the_editor => shown_in_the_editor,
        }
    }

    /// What the start found, with N6 for foreign items in the game's mod folder; empty after the first call.
    /// N6 is not sent at the first run: the wizard is on screen then, and its setup step lists these files itself.
    pub fn take_notices(&self) -> Vec<Notice> {
        let first_run = self
            .settings()
            .is_ok_and(|s| s.acknowledgements.notice.is_none());
        let foreign = if self.foreign_told.swap(true, Ordering::Relaxed) || first_run {
            0
        } else {
            self.foreign_to_report()
        };
        // The log isn't known yet when the library is opened, so what the start could not read is written now.
        let mut notices: Vec<Notice> = std::mem::take(&mut *lock(&self.notices))
            .into_iter()
            .map(|notice| self.notice_reported(notice))
            .collect();
        if foreign > 0 {
            notices.push(Notice::Foreign { files: foreign });
        }
        notices
    }

    pub fn game_running(&self) -> bool {
        self.game.running()
    }

    /// Decision 143: the game was closed, so what was changed in the applied profile while it ran goes into its folder
    /// now. `None` when there was nothing to apply, or the game runs again. A profile switch still waits for Apply.
    pub fn game_closed(&self) -> Result<Option<AfterGame>, UserMessage> {
        // Read before applying: any apply starts the count again.
        let changes = self.edits_waiting.load(Ordering::Relaxed);
        let fallback = self.game.installations().into_iter().next();
        let (restore, items) = self.with(|s| {
            Ok((
                s.profile_matching_game(fallback.as_deref()),
                s.pending_view(fallback.as_deref()).changes,
            ))
        })?;
        let changed = self.follow_up()?;
        if changed.applied {
            *lock(&self.undoing) = None;
            *lock(&self.auto) = restore
                .filter(|_| !items.is_empty())
                .map(|restore| AutoApplied {
                    restore,
                    changes: items.clone(),
                    at_unix_ms: now_unix_ms(),
                });
        }
        Ok(changed.applied.then_some(AfterGame {
            changes,
            items,
            library: changed.library,
        }))
    }

    /// S9: the pending changes, and the last automatic apply while it can be undone.
    pub fn pending(&self) -> Result<Pending, UserMessage> {
        let fallback = self.game.installations().into_iter().next();
        let view = self.with(|s| Ok(s.pending_view(fallback.as_deref())))?;
        Ok(Pending {
            view,
            applied_after_game: lock(&self.auto).as_ref().map(|a| AfterGameChanges {
                changes: a.changes.clone(),
                at_unix_ms: a.at_unix_ms,
            }),
            undoing: *lock(&self.undoing),
        })
    }

    /// S9 "Undo this change".
    pub fn revert_pending(
        &self,
        mod_id: &str,
        aspect: deadloader_core::pending::Aspect,
    ) -> Result<Changed, UserMessage> {
        let fallback = self.game.installations().into_iter().next();
        self.change(|s| s.revert_pending(mod_id, aspect, fallback.as_deref()))
    }

    /// S9 "Discard all" (or "Keep <applied profile>" for a switch).
    pub fn discard_pending(&self) -> Result<Changed, UserMessage> {
        let fallback = self.game.installations().into_iter().next();
        let before = self.with(|s| {
            Ok(Discarded {
                selected: s.selected_profile().to_owned(),
                profile: s.profile().cloned(),
            })
        })?;
        let changed = self.change(|s| s.discard_pending(fallback.as_deref()))?;
        // After `change`, which forgets an older one.
        *lock(&self.discarded) = Some(before);
        Ok(changed)
    }

    /// "Bring back" after "Discard all" (decision 221): the selected profile and its mods as they were before it.
    /// An ordinary edit, so it waits again while the game runs. Gone after any other change.
    pub fn restore_discarded(&self) -> Result<Changed, UserMessage> {
        let discarded = lock(&self.discarded).take().ok_or_else(|| {
            UserMessage::new(MessageId::Internal).arg("detail", "nothing to bring back")
        })?;
        self.change(|s| {
            if s.selected_profile() != discarded.selected {
                s.select_profile(&discarded.selected)?;
            }
            match &discarded.profile {
                Some(profile) => s.restore_profile(profile),
                None => Ok(()),
            }
        })
    }

    /// Undo of the last automatic apply (N12, 147): an ordinary edit, so it waits while the game runs.
    pub fn undo_applied(&self) -> Result<Changed, UserMessage> {
        let auto = lock(&self.auto).take().ok_or_else(|| {
            UserMessage::new(MessageId::Internal).arg("detail", "nothing to undo")
        })?;
        let changed = self.change(|s| s.restore_profile(&auto.restore))?;
        if changed.waiting_for_game {
            *lock(&self.undoing) = Some(auto.at_unix_ms);
        }
        Ok(changed)
    }

    /// The game folder the selected profile goes to, else the first one Steam knows.
    fn root(&self) -> Result<Option<PathBuf>, UserMessage> {
        let first = self.game.installations().into_iter().next();
        Ok(self.with(|s| Ok(s.game_root()))?.or(first))
    }

    /// F9: the foreign items of the game's `addons` folder.
    pub fn foreign_files(&self) -> Result<ForeignReport, UserMessage> {
        let root = self.root()?;
        let items = match &root {
            Some(r) => self.with(|s| Ok(s.foreign(r)))?,
            None => Vec::new(),
        };
        Ok(ForeignReport {
            root: root.map(|r| r.display().to_string()),
            items,
        })
    }

    /// N6 at start: foreign items the user hasn't chosen to leave as they are.
    pub fn foreign_to_report(&self) -> usize {
        self.foreign_files()
            .map(|r| r.items.iter().filter(|i| !i.left).count())
            .unwrap_or(0)
    }

    /// F9 "Leave as is".
    pub fn leave_foreign(&self, name: &str) -> Result<ForeignReport, UserMessage> {
        let root = self
            .root()?
            .ok_or_else(|| UserMessage::new(MessageId::E2))?;
        self.with(|s| Ok(s.leave_foreign(&root, name)?))?;
        self.foreign_files()
    }

    /// D11 "Take under management"; then, like any edit, into the game at once when it can (138).
    pub fn take_foreign(&self, name: &str, mod_name: &str) -> Result<Taken, UserMessage> {
        let root = self
            .root()?
            .ok_or_else(|| UserMessage::new(MessageId::E2))?;
        let running = self.game.running();
        if running {
            return Err(UserMessage::new(MessageId::E13));
        }
        let mod_id = self.with(|s| Ok(s.take_foreign(&root, name, mod_name, running)?))?;
        let changed = self.follow_up_edit()?;
        Ok(Taken { mod_id, changed })
    }

    /// F5: a game update puts Valve's `gameinfo.gi` back, and Deadlock then starts without mods. Looks at every game
    /// folder that holds our files (196: never one the user hasn't applied anything to). An original file gets our
    /// lines back when "fix automatically" is on; when it is off the caller is told once per update. Nothing
    /// happens while the game runs, and a file another program changed is left to D10.
    pub fn guard_gameinfo(&self) -> Option<GameinfoGuard> {
        use deadloader_core::gamedir::GuardOutcome;
        use deadloader_core::gameinfo::{State, inspect};
        if self.game.running() {
            return None;
        }
        let (roots, auto_fix) = self
            .with(|s| {
                Ok((
                    s.roots_with_our_files(),
                    s.settings().game.auto_fix_gameinfo,
                ))
            })
            .ok()?;
        let mut outcome = None;
        let mut any_original = false;
        for root in roots {
            let path = deadloader_core::gamedir::gameinfo_path(&root);
            let original =
                std::fs::read_to_string(&path).is_ok_and(|text| inspect(&text) == State::Vanilla);
            if !original {
                continue;
            }
            any_original = true;
            if auto_fix {
                let fixed = self.with(|s| Ok(s.fix_gameinfo(&root, false)?));
                if matches!(fixed, Ok(GuardOutcome::Added { .. })) {
                    outcome = Some(GameinfoGuard::Fixed);
                }
            } else if !self.gameinfo_told.swap(true, Ordering::Relaxed) {
                outcome = outcome.or(Some(GameinfoGuard::NeedsFix));
            }
        }
        if !any_original {
            self.gameinfo_told.store(false, Ordering::Relaxed);
        }
        outcome
    }

    /// Repairs the camera of a library file with an old hero body (ADR 0010): a repaired copy becomes the file's
    /// newer version and goes where the original was, like an update. The game's own models are the reference when
    /// the game is installed.
    pub fn repair_camera(&self, file_id: &str) -> Result<Changed, UserMessage> {
        let known_game = self.game.installations().into_iter().next();
        self.change(|s| s.repair_camera(file_id, known_game.as_deref()).map(|_| ()))
    }

    /// Takes a camera repair back: the original is in use again and the repaired copy is deleted.
    pub fn undo_camera_repair(&self, repaired_id: &str) -> Result<Changed, UserMessage> {
        let mut changed = self.change(|s| s.undo_camera_repair(repaired_id).map(|_| ()))?;
        // The original is in the game folder now, unless the game runs; then the copy stays until the next start.
        if self
            .with(|s| Ok(s.drop_unused_camera_repairs()?))
            .is_ok_and(|n| n > 0)
        {
            changed.library = self.library()?;
        }
        Ok(changed)
    }

    /// Looks at the library files the camera check has not seen yet (new ones, and all of them once after the
    /// check itself changed) and stores the answers. Returns what it looked at, for the log; nothing when there
    /// was nothing to do. The files are read without holding the session, so the UI is not kept waiting.
    pub fn check_cameras(&self) -> Vec<CameraChecked> {
        use deadloader_core::camera::{ModelResult, check_file};
        if self.camera_stopped.load(Ordering::Relaxed) {
            return Vec::new();
        }
        // Once per start: repaired copies that were taken back while the game ran and could not be deleted then.
        if !self.camera_swept.swap(true, Ordering::Relaxed) {
            let _ = self.with(|s| Ok(s.drop_unused_camera_repairs()?));
        }
        let due = self.with(|s| Ok(s.camera_unchecked())).unwrap_or_default();
        if due.is_empty() {
            return Vec::new();
        }
        let mut notes = Vec::with_capacity(due.len());
        let mut checked = Vec::with_capacity(due.len());
        for (file, path) in due {
            let started = std::time::Instant::now();
            let found = check_file(&path);
            let millis = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
            let models = found
                .models
                .iter()
                .map(|m| match &m.result {
                    ModelResult::Old => format!("{}: old", m.path),
                    ModelResult::Current => format!("{}: current", m.path),
                    ModelResult::Unclear => format!("{}: unclear", m.path),
                    ModelResult::Unreadable(why) => format!("{}: unreadable ({why})", m.path),
                })
                .collect();
            notes.push((file.clone(), found.note));
            checked.push(CameraChecked {
                file,
                state: found.note.state,
                models,
                error: found.error,
                millis,
            });
        }
        if self.with(|s| Ok(s.record_camera(&notes)?)).is_err() {
            self.camera_stopped.store(true, Ordering::Relaxed);
        }
        checked
    }

    /// D10: the state of `gameinfo.gi`; with `fix` ("Check again") our line goes into an original file.
    pub fn gameinfo_status(&self, fix: bool) -> Result<GameinfoStatus, UserMessage> {
        use deadloader_core::gameinfo::{State, diff, inspect};
        let Some(root) = self.root()? else {
            return Ok(GameinfoStatus {
                state: GameinfoState::Missing,
                path: None,
                diff: None,
            });
        };
        let path = deadloader_core::gamedir::gameinfo_path(&root);
        let read = || std::fs::read_to_string(&path).ok();
        let mut text = read();
        if fix
            && !self.game.running()
            && text
                .as_deref()
                .is_some_and(|t| inspect(t) == State::Vanilla)
        {
            self.with(|s| Ok(s.fix_gameinfo(&root, false)?))?;
            text = read();
        }
        let (state, diff) = match text.as_deref() {
            None => (GameinfoState::Missing, None),
            Some(t) => match inspect(t) {
                State::Ours => (GameinfoState::Ours, None),
                State::Vanilla => (GameinfoState::Vanilla, None),
                State::Foreign(_) => (GameinfoState::Foreign, Some(diff(t))),
            },
        };
        Ok(GameinfoStatus {
            state,
            path: Some(path.display().to_string()),
            diff,
        })
    }

    /// D10's primary action: Steam checks Deadlock's files and restores the originals.
    pub fn verify_game_files(&self) -> Result<ShellRequest, UserMessage> {
        self.shell(ShellRequest::VerifyGameFiles)
    }

    /// "Open file" (`as_file`, Notepad) or "Open folder" (Explorer with the item selected) for a place the core knows.
    pub fn show(&self, place: &Place, as_file: bool) -> Result<ShellRequest, UserMessage> {
        let unknown = |what: &str| UserMessage::new(MessageId::Internal).arg("detail", what);
        let path = match place {
            Place::Gameinfo => {
                let root = self
                    .root()?
                    .ok_or_else(|| UserMessage::new(MessageId::E2))?;
                deadloader_core::gamedir::gameinfo_path(&root)
            }
            Place::Foreign { name } => {
                let report = self.foreign_files()?;
                let root = report.root.ok_or_else(|| UserMessage::new(MessageId::E2))?;
                let item = report
                    .items
                    .iter()
                    .find(|i| &i.name == name)
                    .ok_or_else(|| unknown("not a foreign item of the game's mod folder"))?;
                deadloader_core::gamedir::addons_path(Path::new(&root)).join(&item.name)
            }
            Place::ModFiles { mod_id } => self
                .with(|s| Ok(s.mod_file_path(mod_id)))?
                .ok_or_else(|| unknown("the mod has no files in the library"))?,
            Place::ExportedProfile => lock(&self.last_export)
                .clone()
                .ok_or_else(|| unknown("no profile was exported"))?,
        };
        let request = match (place, as_file) {
            (Place::Gameinfo, true) => ShellRequest::Notepad(path),
            _ => ShellRequest::Reveal(path),
        };
        self.shell(request)
    }

    /// File Explorer with a file selected that the core found itself (a download's kept archive), never one the UI
    /// named.
    pub fn show_file(&self, path: PathBuf) -> Result<ShellRequest, UserMessage> {
        self.shell(ShellRequest::Reveal(path))
    }

    fn shell(&self, request: ShellRequest) -> Result<ShellRequest, UserMessage> {
        self.game.shell(&request).map_err(|e| match request {
            ShellRequest::VerifyGameFiles => steam_did_not_open(&e),
            _ => {
                UserMessage::new(MessageId::Internal).arg("detail", format!("Windows refused: {e}"))
            }
        })?;
        Ok(request)
    }

    /// F10 + 171: link a mod imported from disk to its GameBanana page, matching its archives to the listed files.
    pub fn link_mod(
        &self,
        mod_id: &str,
        section: deadloader_core::library::Section,
        gamebanana_id: u64,
        listed: &[deadloader_core::updates::RemoteFile],
    ) -> Result<deadloader_core::session::LinkReport, UserMessage> {
        self.with(|s| Ok(s.link_mod(mod_id, section, gamebanana_id, listed)?))
    }

    /// The GameBanana mod behind each of these library mods; mods added from the PC have none and are left out.
    pub fn gamebanana_mods(
        &self,
        mod_ids: &[String],
    ) -> Result<Vec<(String, deadloader_core::library::Section, u64)>, UserMessage> {
        self.with(|s| {
            Ok(s.manifest()
                .mods
                .iter()
                .filter(|m| mod_ids.contains(&m.id))
                .filter_map(|m| match m.source {
                    Source::GameBanana { section, mod_id } => Some((m.id.clone(), section, mod_id)),
                    Source::Local { .. } => None,
                })
                .collect())
        })
    }

    /// "Link" by hand: these files of a linked mod came from GameBanana file `remote_file_id`.
    pub fn link_files(
        &self,
        mod_id: &str,
        files: &[String],
        remote_file_id: Option<u64>,
    ) -> Result<(), UserMessage> {
        self.with(|s| Ok(s.link_files(mod_id, files, remote_file_id)?))
    }

    /// F10: the name a mod is shown under.
    pub fn rename_mod(&self, mod_id: &str, name: &str) -> Result<LibraryView, UserMessage> {
        self.with(|s| {
            s.rename_mod(mod_id, name)?;
            Ok(s.library())
        })
    }

    /// "Hide" on "new files available" (168).
    pub fn dismiss_new_files(&self, mod_id: &str, file_ids: &[u64]) -> Result<(), UserMessage> {
        self.with(|s| Ok(s.dismiss_new_files(mod_id, file_ids)?))?;
        self.updates_changed();
        Ok(())
    }

    /// A copy of the library's manifest, for the update check.
    pub fn manifest(&self) -> Result<deadloader_core::library::Manifest, UserMessage> {
        self.with(|s| Ok(s.manifest().clone()))
    }

    pub fn library(&self) -> Result<LibraryView, UserMessage> {
        self.with(|s| Ok(s.library()))
    }

    pub fn set_enabled(&self, mod_id: &str, enabled: bool) -> Result<Changed, UserMessage> {
        self.change(|s| s.set_enabled(mod_id, enabled))
    }

    pub fn move_mod(&self, mod_id: &str, index: usize) -> Result<Changed, UserMessage> {
        self.change(|s| s.move_mod(mod_id, index))
    }

    pub fn switch_variant(&self, mod_id: &str, file: &str) -> Result<Changed, UserMessage> {
        self.change(|s| s.switch_variant(mod_id, file))
    }

    /// "Turn on several at once": these files of a variant group, the winning one first.
    pub fn switch_variants(&self, mod_id: &str, files: &[String]) -> Result<Changed, UserMessage> {
        self.change(|s| s.switch_variants(mod_id, files))
    }

    pub fn switch_part(&self, mod_id: &str, file: &str, on: bool) -> Result<Changed, UserMessage> {
        self.change(|s| s.switch_part(mod_id, file, on))
    }

    pub fn choose(&self, mod_id: &str, files: &[String]) -> Result<Changed, UserMessage> {
        self.change(|s| s.choose(mod_id, files))
    }

    pub fn select_profile(&self, name: &str) -> Result<LibraryView, UserMessage> {
        *lock(&self.auto) = None;
        *lock(&self.undoing) = None;
        *lock(&self.discarded) = None;
        self.with(|s| {
            s.select_profile(name)?;
            Ok(s.library())
        })
    }

    pub fn create_profile(&self, name: &str) -> Result<Vec<String>, UserMessage> {
        self.with(|s| {
            s.create_profile(name)?;
            Ok(s.profile_names())
        })
    }

    pub fn profile_names(&self) -> Result<Vec<String>, UserMessage> {
        self.with(|s| Ok(s.profile_names()))
    }

    /// Imports each dropped or chosen file as its own mod, named after the file. One failure doesn't stop the rest;
    /// each is written to the log with the file it is about.
    pub fn import_paths(
        &self,
        paths: &[PathBuf],
    ) -> Result<Vec<Result<ImportOutcome, UserMessage>>, UserMessage> {
        let outcomes = self.with(|s| {
            Ok(paths
                .iter()
                .map(|path| {
                    let name = path
                        .file_stem()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_default();
                    s.import_file(path, &name).map_err(|e| e.user_message())
                })
                .collect::<Vec<_>>())
        })?;
        if outcomes
            .iter()
            .any(|o| o.as_ref().is_ok_and(|i| i.choices.is_empty()))
        {
            self.follow_up_edit()?;
        }
        Ok(outcomes
            .into_iter()
            .zip(paths)
            .map(|(outcome, path)| {
                outcome.map_err(|m| self.reported(m.arg("source", path.display())))
            })
            .collect())
    }

    /// A verified download from the catalog joins the library and, like any edit, the game at once when it can (F2,
    /// 136, 138).
    /// It stops when `hooks` says the user cancelled, as long as nothing of it is in the library yet; past that point
    /// it finishes.
    pub fn install_download(
        &self,
        archive: &Path,
        download: &deadloader_core::session::Download,
        hooks: &dyn deadloader_core::import::Hooks,
    ) -> Result<Installed, UserMessage> {
        let outcome = self.with(|s| Ok(s.import_download_with(archive, download, hooks)?))?;
        self.updates_changed();
        let changed = if outcome.choices.is_empty() {
            Some(self.follow_up_edit()?)
        } else {
            None
        };
        Ok(Installed { outcome, changed })
    }

    /// A downloaded update of the GameBanana file `replaced` (D5, 169): imported without enabling it, then applied
    /// at once when every old file has a clear partner, otherwise handed to the user.
    /// Cancelled like [`Backend::install_download`].
    pub fn install_update_file(
        &self,
        archive: &Path,
        download: &deadloader_core::session::Download,
        replaced: u64,
        hooks: &dyn deadloader_core::import::Hooks,
    ) -> Result<UpdateStep, UserMessage> {
        // The library mod may be a local one linked to this GameBanana mod (F10), not `gb-<id>`.
        let imported = self.with(|s| Ok(s.import_update_file_with(archive, download, hooks)?))?;
        self.updates_changed();
        self.update_with(
            &imported.mod_id,
            replaced,
            imported.new_files,
            download.version.clone(),
        )
    }

    /// The update's files are in the library already (downloaded before): the same as after a download.
    pub fn update_with(
        &self,
        mod_id: &str,
        replaced: u64,
        new_files: Vec<String>,
        version: Option<String>,
    ) -> Result<UpdateStep, UserMessage> {
        let proposals = self.with(|s| Ok(s.propose_update(mod_id, replaced, &new_files)?))?;
        if !proposals
            .iter()
            .all(deadloader_core::session::UpdateProposal::is_settled)
        {
            return Ok(UpdateStep::NeedsMapping {
                mod_id: mod_id.to_owned(),
                replaced,
                new_files,
                proposals,
                version,
            });
        }
        let mappings = proposals
            .iter()
            .map(|p| deadloader_core::updates::Mapping {
                old: p.old.clone(),
                new: p.new_file().map(str::to_owned),
            })
            .collect();
        let changed = self.confirm_update(mod_id, mappings, version)?;
        Ok(UpdateStep::Applied {
            mod_id: mod_id.to_owned(),
            changed,
        })
    }

    /// The user's mapping in D5, or "keep the old file" (`new: None`): applied like any edit (138).
    pub fn confirm_update(
        &self,
        mod_id: &str,
        mappings: Vec<deadloader_core::updates::Mapping>,
        version: Option<String>,
    ) -> Result<Changed, UserMessage> {
        let update = deadloader_core::updates::ConfirmedUpdate {
            mod_id: mod_id.to_owned(),
            added: Vec::new(),
            mappings,
            version,
        };
        self.with(|s| Ok(s.apply_update(&update)?))?;
        // Before the game folder: the update is in the library even when that fails.
        self.updates_changed();
        self.follow_up_edit()
    }

    /// "Update" pressed for an update that is installed already: nothing changes in the library, and what still waits
    /// goes into the game as after any edit (138).
    pub fn finish_update(&self, mod_id: &str) -> Result<UpdateStep, UserMessage> {
        Ok(UpdateStep::AlreadyInstalled {
            mod_id: mod_id.to_owned(),
            changed: self.follow_up()?,
        })
    }

    /// `listener` hears the report of the last mod update check whenever a change of the library changes it.
    pub fn on_updates(&self, listener: UpdatesListener) {
        *lock(&self.updates_listener) = Some(listener);
    }

    /// A mod update check is done: its report about the library as it is now, which may have changed since the check
    /// started.
    pub fn updates_checked(
        &self,
        answers: crate::updates::Answers,
    ) -> Result<crate::updates::UpdateReport, UserMessage> {
        let mut check = lock(&self.update_check);
        let report = answers.report(&self.manifest()?);
        *check = Some((answers, report.clone()));
        Ok(report)
    }

    /// The files of a mod changed: the last check's answers are looked at again, and the listener hears a new report.
    fn updates_changed(&self) {
        let mut check = lock(&self.update_check);
        let Some((answers, last)) = check.as_mut() else {
            return;
        };
        let Ok(manifest) = self.manifest() else {
            return;
        };
        let report = answers.report(&manifest);
        if report == *last {
            return;
        }
        *last = report;
        if let Some(listener) = lock(&self.updates_listener).as_ref() {
            listener(last);
        }
    }

    /// What deleting a mod (no `files`) or some of its files means, for D6.
    pub fn removal_plan(
        &self,
        mod_id: &str,
        files: Option<Vec<String>>,
    ) -> Result<RemovalPlan, UserMessage> {
        let target = target(mod_id, files);
        self.with(|s| Ok(s.removal_plan(&target)?))
    }

    /// Deletes a mod or some of its files the way the settings say (permanently or to the recycle bin), or the way
    /// `deletion` says for this deletion only (D6, "switchable here"). A whole mod that the selected, applied profile
    /// has in the game is taken out of the game first; that waits while the game runs.
    pub fn remove(
        &self,
        mod_id: &str,
        files: Option<Vec<String>>,
        deletion: Option<Deletion>,
    ) -> Result<Removed, UserMessage> {
        let target = target(mod_id, files);
        let running = self.game.running();
        let game = self.game.as_ref();
        let removed = self.with(|s| {
            let recycle = RecycleBin(game);
            let deleter: &dyn Delete = match deletion.unwrap_or(s.settings().library.deletion) {
                Deletion::Permanent => &Permanently,
                Deletion::RecycleBin => &recycle,
            };
            match s.remove(&target, deleter) {
                Err(SessionError::Remove(RemoveError::StillInGame(roots))) => {
                    if running {
                        return Err(UserMessage::new(MessageId::E13).into());
                    }
                    let view = s.library();
                    let live =
                        view.applied_profile.as_deref() == Some(view.selected_profile.as_str());
                    let root = s.game_root();
                    let only_here = root
                        .as_ref()
                        .is_some_and(|r| roots.iter().all(|x| Path::new(x) == r));
                    match (&target, live, only_here, root) {
                        (Target::Mod(id), true, true, Some(root)) => {
                            s.set_enabled(id, false)?;
                            self.apply_session(s, &root, false)?;
                            Ok(s.remove(&target, deleter)?)
                        }
                        _ => Err(SessionError::Remove(RemoveError::StillInGame(roots)).into()),
                    }
                }
                other => Ok(other?),
            }
        })?;
        self.updates_changed();
        Ok(removed)
    }

    pub fn rename_profile(&self, old: &str, new: &str) -> Result<Vec<String>, UserMessage> {
        self.with(|s| {
            s.rename_profile(old, new)?;
            Ok(s.profile_names())
        })
    }

    pub fn duplicate_profile(
        &self,
        name: &str,
        new_name: &str,
    ) -> Result<Vec<String>, UserMessage> {
        self.with(|s| {
            s.duplicate_profile(name, new_name)?;
            Ok(s.profile_names())
        })
    }

    /// Deletes a profile. An applied one takes its mods out of the game first, as its confirmation says (S5); that
    /// waits while the game runs (E13).
    pub fn delete_profile(&self, name: &str) -> Result<Vec<String>, UserMessage> {
        let running = self.game.running();
        self.with(|s| {
            s.take_out_of_game(name, running)?;
            s.delete_profile(name)?;
            Ok(s.profile_names())
        })
    }

    /// The game folders a profile can use: Steam's, then the ones added by hand (decision 153).
    fn known_installations(&self) -> Result<Vec<String>, UserMessage> {
        let manual = self.with(|s| Ok(s.settings().game.manual_installations.clone()))?;
        let mut known: Vec<String> = Vec::new();
        for root in self
            .game
            .installations()
            .iter()
            .map(|r| r.display().to_string())
            .chain(manual)
        {
            if !known.iter().any(|k| k.eq_ignore_ascii_case(&root)) {
                known.push(root);
            }
        }
        Ok(known)
    }

    /// The Profiles screen (S5).
    pub fn profiles_view(&self) -> Result<ProfilesView, UserMessage> {
        let installations = self.known_installations()?;
        self.with(|s| {
            Ok(ProfilesView {
                selected: s.selected_profile().to_owned(),
                installations: installations.clone(),
                profiles: s.profiles_overview(),
            })
        })
    }

    /// "Change game installation" (153): one of the known game folders; nothing is applied.
    pub fn set_profile_installation(
        &self,
        name: &str,
        root: &str,
    ) -> Result<ProfilesView, UserMessage> {
        let known = self.known_installations()?;
        let root = known
            .iter()
            .find(|k| k.eq_ignore_ascii_case(root))
            .ok_or_else(|| UserMessage::new(MessageId::E2).arg("path", root))?
            .clone();
        self.with(|s| Ok(s.set_profile_game_root(name, Path::new(&root))?))?;
        self.profiles_view()
    }

    pub fn export_profile(&self, name: &str) -> Result<String, UserMessage> {
        self.with(|s| Ok(s.export_profile(name)?))
    }

    pub fn import_profile(&self, text: &str) -> Result<ProfileImported, UserMessage> {
        self.with(|s| Ok(s.import_profile(text)?))
    }

    /// Profiles → Export: the shareable JSON written where the user chose (F14). Returns that path for the toast, whose
    /// "Show in folder" is [`Place::ExportedProfile`].
    pub fn export_profile_to(&self, name: &str, path: &Path) -> Result<String, UserMessage> {
        let text = self.export_profile(name)?;
        let result = std::fs::write(path, text.as_bytes());
        let mut event = FileEvent {
            dst: Some(path.display().to_string()),
            bytes: Some(text.len() as u64),
            ..FileEvent::new(FileOp::Write)
        };
        if let Err(e) = &result {
            event.result = Outcome::Failed;
            event.error = Some(e.to_string());
        }
        self.log.record("profile exported", &event);
        result.map_err(|e| from_io(&e, Area::Data))?;
        *lock(&self.last_export) = Some(path.to_path_buf());
        Ok(path.display().to_string())
    }

    /// Profiles → Import from a file the user chose.
    /// The result and its errors name the file (its name only), as D9 and the import error show it.
    pub fn import_profile_from(&self, path: &Path) -> Result<ProfileImported, UserMessage> {
        let file = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let text = std::fs::read_to_string(path).map_err(|e| {
            UserMessage::new(MessageId::E17)
                .arg("reason", "unreadable")
                .arg("file", &file)
                .arg("detail", e)
        })?;
        match self.import_profile(&text) {
            Ok(imported) => Ok(ProfileImported {
                file: Some(file),
                ..imported
            }),
            Err(e) if e.id == MessageId::E17 => Err(e.arg("file", &file)),
            Err(e) => Err(e),
        }
    }

    pub fn settings(&self) -> Result<Settings, UserMessage> {
        self.with(|s| Ok(s.settings().clone()))
    }

    pub fn update_settings(&self, settings: Settings) -> Result<Settings, UserMessage> {
        let saved = self.with(|s| {
            s.update_settings(settings)?;
            Ok(s.settings().clone())
        })?;
        for listener in self.lock_listeners().iter() {
            listener(&saved);
        }
        Ok(saved)
    }

    /// D3 (109): the user confirmed legal age; saved with the settings and heard by every settings listener.
    pub fn confirm_age(&self) -> Result<Settings, UserMessage> {
        let saved = self.with(|s| {
            s.confirm_age()?;
            Ok(s.settings().clone())
        })?;
        for listener in self.lock_listeners().iter() {
            listener(&saved);
        }
        Ok(saved)
    }

    /// The catalog's favourites (34), newest first.
    pub fn favourites(&self) -> Result<Vec<deadloader_core::favourites::Favourite>, UserMessage> {
        self.with(|s| Ok(s.favourites()?))
    }

    /// The heart on a card or the mod page: marks or unmarks a mod; the whole list comes back.
    pub fn set_favourite(
        &self,
        favourite: deadloader_core::favourites::Favourite,
        on: bool,
    ) -> Result<Vec<deadloader_core::favourites::Favourite>, UserMessage> {
        self.with(|s| Ok(s.set_favourite(favourite, on)?))
    }

    /// `listener` hears how far every apply from now on is (Apply, Play, an edit, the apply after the game closed).
    pub fn on_apply_progress(&self, listener: ApplyListener) {
        *lock(&self.apply_listener) = Some(listener);
    }

    /// How long an apply stays quiet and how far apart its reports are.
    #[cfg(test)]
    pub fn set_progress_timing(&self, quiet: std::time::Duration, every: std::time::Duration) {
        *lock(&self.progress_timing) = (quiet, every);
    }

    /// [`Session::apply`] with its progress told to the listener.
    fn apply_session(
        &self,
        s: &mut Session,
        root: &Path,
        running: bool,
    ) -> Result<deadloader_core::session::Applied, SessionError> {
        let listener = lock(&self.apply_listener);
        let Some(listener) = listener.as_ref() else {
            return s.apply(root, running);
        };
        let (quiet, every) = *lock(&self.progress_timing);
        let mut throttle = crate::progress::Throttle::new(quiet, every);
        let started = std::time::Instant::now();
        let result = s.apply_reporting(root, running, &mut |p| {
            if let Some(a) = throttle.report(p, started.elapsed()) {
                listener(&a);
            }
        });
        if let Some(a) = throttle.finish() {
            listener(&a);
        }
        result
    }

    /// `listener` hears every saved settings change from now on.
    pub fn on_settings(&self, listener: SettingsListener) {
        self.lock_listeners().push(listener);
    }

    fn lock_listeners(&self) -> std::sync::MutexGuard<'_, Vec<SettingsListener>> {
        self.settings_listeners
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Play (F4): the selected profile goes into the game folder, then Steam starts Deadlock. The UI asks first when
    /// [`Backend::apply_preview`] turns mods off for a profile switch (D13, 146).
    pub fn play(&self) -> Result<ApplyResult, UserMessage> {
        if self.game.running() {
            return Err(UserMessage::new(MessageId::E13));
        }
        let applied = self.apply()?;
        // The profile is in the game by now; only the start through Steam failed.
        self.game.launch().map_err(|e| steam_did_not_open(&e))?;
        Ok(applied)
    }

    /// The game status for the sidebar (`game` pushes keep `running` current).
    pub fn game_status(&self) -> Result<GameStatus, UserMessage> {
        let installations = self.game.installations();
        let root = self
            .with(|s| Ok(s.game_root()))?
            .or_else(|| installations.first().cloned())
            .map(|r| r.display().to_string());
        Ok(GameStatus {
            running: self.game.running(),
            root,
            installations: installations.len(),
        })
    }

    /// D13: the mods Apply or Play would take out of the game and bring into it.
    pub fn apply_preview(&self) -> Result<deadloader_core::session::ApplyPreview, UserMessage> {
        let fallback = self.game.installations().into_iter().next();
        self.with(|s| Ok(s.apply_preview(fallback.as_deref())))
    }

    /// Apply / Play: the selected profile goes into its game folder, or the first one Steam knows.
    pub fn apply(&self) -> Result<ApplyResult, UserMessage> {
        let running = self.game.running();
        let installations = self.game.installations();
        self.with(|s| {
            let root = s
                .game_root()
                .or_else(|| installations.first().cloned())
                .ok_or_else(|| UserMessage::new(MessageId::E2))?;
            let applied = self.apply_session(s, &root, running)?;
            self.edits_waiting.store(0, Ordering::Relaxed);
            *lock(&self.undoing) = None;
            Ok(ApplyResult {
                library: s.library(),
                changed: applied.changed,
                gameinfo_foreign: matches!(
                    applied.gameinfo,
                    deadloader_core::gamedir::GuardOutcome::Foreign(_)
                ),
            })
        })
    }

    fn change(
        &self,
        edit: impl FnOnce(&mut Session) -> Result<(), deadloader_core::session::SessionError>,
    ) -> Result<Changed, UserMessage> {
        self.with(|s| Ok(edit(s)?))?;
        self.follow_up_edit()
    }

    /// [`Self::follow_up`] after an edit: one that waits for the game counts for N12. Any edit ends the Undo of the
    /// last automatic apply (147).
    fn follow_up_edit(&self) -> Result<Changed, UserMessage> {
        *lock(&self.auto) = None;
        *lock(&self.undoing) = None;
        *lock(&self.discarded) = None;
        let changed = self.follow_up()?;
        if changed.waiting_for_game {
            self.edits_waiting.fetch_add(1, Ordering::Relaxed);
        } else if !changed.library.pending {
            // Back to what the game folder has: nothing waits any more.
            self.edits_waiting.store(0, Ordering::Relaxed);
        }
        Ok(changed)
    }

    /// Decision 138: the selected profile is the one in its game folder, so the change goes there now, unless the
    /// game runs.
    fn follow_up(&self) -> Result<Changed, UserMessage> {
        let running = self.game.running();
        self.with(|s| {
            let view = s.library();
            let live = view.pending
                && view.applied_profile.as_deref() == Some(view.selected_profile.as_str());
            match (live, s.game_root()) {
                (true, Some(_)) if running => Ok(Changed {
                    library: view,
                    applied: false,
                    waiting_for_game: true,
                }),
                (true, Some(root)) => {
                    self.apply_session(s, &root, false)?;
                    self.edits_waiting.store(0, Ordering::Relaxed);
                    Ok(Changed {
                        library: s.library(),
                        applied: true,
                        waiting_for_game: false,
                    })
                }
                _ => Ok(Changed {
                    library: view,
                    applied: false,
                    waiting_for_game: false,
                }),
            }
        })
    }

    fn with<T>(
        &self,
        f: impl FnOnce(&mut Session) -> Result<T, Failure>,
    ) -> Result<T, UserMessage> {
        if let Some(e) = &self.start_error {
            return Err(e.clone());
        }
        let mut guard = self.session.lock().map_err(|_| {
            UserMessage::new(MessageId::Internal).arg("detail", "session lock poisoned")
        })?;
        let session = guard
            .as_mut()
            .ok_or_else(|| UserMessage::new(MessageId::Internal).arg("detail", "no session"))?;
        f(session).map_err(|failure| failure.0)
    }
}

/// Settings → Game, Advanced and Reset, and the first-run notice (S8, S1, D7, D8; decisions 20, 100, 107–111, 156).
impl Backend {
    /// The folder Rollback works on: the selected profile's, else the first one Steam knows. E2 without either.
    fn rollback_root(&self) -> Result<PathBuf, UserMessage> {
        let first = self.game.installations().into_iter().next();
        self.with(|s| Ok(s.game_root()))?
            .or(first)
            .ok_or_else(|| UserMessage::new(MessageId::E2))
    }

    /// D7: what Rollback would take out of the selected profile's game folder, and what stays.
    pub fn rollback_preview(&self) -> Result<RollbackPreview, UserMessage> {
        let root = self.rollback_root()?;
        self.with(|s| Ok(s.rollback_preview(&root)?))
    }

    /// D7 / F11: our files and our `gameinfo.gi` line leave the selected profile's game folder (foreign files too when
    /// asked). E13 while the game runs.
    pub fn rollback(&self, remove_foreign: bool) -> Result<RolledBack, UserMessage> {
        let root = self.rollback_root()?;
        let running = self.game.running();
        let done = self.with(|s| Ok(s.rollback(&root, remove_foreign, running)?))?;
        self.edits_waiting.store(0, Ordering::Relaxed);
        Ok(done)
    }

    /// The "roll back first" of D8: every game folder deadloader has files or its line in; foreign files stay.
    pub fn rollback_all(&self) -> Result<Vec<RolledBack>, UserMessage> {
        if self.game.running() {
            return Err(UserMessage::new(MessageId::E13));
        }
        let mut known = self.game.installations();
        let manual = self.settings()?.game.manual_installations;
        known.extend(manual.into_iter().map(PathBuf::from));
        self.with(|s| Ok(s.rollback_all(&known, false)?))
    }

    /// Settings → Game → Game installations.
    pub fn installations(&self) -> Result<Vec<InstallationView>, UserMessage> {
        let detected = self.game.detected();
        self.with(|s| Ok(s.installations(&detected)))
    }

    /// "Add manually…" and the setup step's "Browse…": the Deadlock installation the chosen folder belongs to joins
    /// the list (unless Steam lists it already). E2 when the folder holds no Deadlock installation.
    pub fn add_installation(&self, chosen: &Path) -> Result<PathBuf, UserMessage> {
        let root = deadloader_core::setup::game_root_of(&deadloader_core::fs::Disk, chosen)
            .ok_or_else(|| UserMessage::new(MessageId::E2).arg("path", chosen.display()))?;
        let text = root.display().to_string();
        let same = |a: &str| a.eq_ignore_ascii_case(&text);
        let detected = self
            .game
            .installations()
            .iter()
            .any(|d| same(&d.display().to_string()));
        let mut settings = self.settings()?;
        if !detected && !settings.game.manual_installations.iter().any(|m| same(m)) {
            settings.game.manual_installations.push(text);
            self.update_settings(settings)?;
        }
        Ok(root)
    }

    /// Takes a folder added by hand off the list; nothing in it changes.
    pub fn remove_installation(&self, game_root: &str) -> Result<Settings, UserMessage> {
        let mut settings = self.settings()?;
        settings
            .game
            .manual_installations
            .retain(|m| !m.eq_ignore_ascii_case(game_root));
        self.update_settings(settings)
    }

    /// The game folder the selected profile uses, chosen in the setup step.
    pub fn set_game_root(&self, game_root: Option<&Path>) -> Result<(), UserMessage> {
        self.with(|s| Ok(s.set_game_root(game_root)?))
    }

    pub fn settings_text(&self) -> Result<String, UserMessage> {
        self.with(|s| Ok(s.settings_text()))
    }

    pub fn manifest_text(&self) -> Result<String, UserMessage> {
        self.with(|s| Ok(s.manifest_text()))
    }

    /// The Advanced save of `settings.json` (156): the inner error says why nothing was saved.
    pub fn save_settings_text(
        &self,
        text: &str,
    ) -> Result<Result<EditSaved, EditRefused>, UserMessage> {
        let at = deadloader_core::log::SystemClock.now();
        let result = self.with(|s| Ok(s.save_settings_text(text, at)))?;
        if result.is_ok() {
            self.tell_listeners()?;
        }
        Ok(result.map_err(|e| self.refusal_reported("settings.json", e)))
    }

    /// The Advanced save of `manifest.json` (156).
    pub fn save_manifest_text(
        &self,
        text: &str,
    ) -> Result<Result<EditSaved, EditRefused>, UserMessage> {
        let at = deadloader_core::log::SystemClock.now();
        let result = self.with(|s| Ok(s.save_manifest_text(text, at)))?;
        Ok(result.map_err(|e| self.refusal_reported("manifest.json", e)))
    }

    /// "Reset all settings" (100, 156): the dated backup, and the settings now.
    pub fn reset_settings(&self) -> Result<(EditSaved, Settings), UserMessage> {
        let at = deadloader_core::log::SystemClock.now();
        let saved = self.with(|s| Ok(s.reset_settings(at)?))?;
        let settings = self.tell_listeners()?;
        Ok((saved, settings))
    }

    /// The first-run notice was acknowledged (107–111): its version, the language it was read in, the catalog choice
    /// and the update-check answer (always off in local mode, 157).
    pub fn acknowledge_notice(
        &self,
        version: u32,
        language: Lang,
        catalog: CatalogChoice,
        check_app_updates: bool,
    ) -> Result<Settings, UserMessage> {
        let mut settings = self.settings()?;
        settings.acknowledge_notice(
            version,
            deadloader_core::log::SystemClock.now(),
            language,
            catalog,
        );
        settings
            .set_app_update_check(check_app_updates && catalog == CatalogChoice::Catalog)
            .map_err(|e| UserMessage::new(MessageId::Internal).arg("detail", format!("{e:?}")))?;
        self.update_settings(settings)
    }

    /// F13: the catalog on (after its network step was shown again) or off (local mode).
    pub fn choose_catalog(&self, enabled: bool) -> Result<Settings, UserMessage> {
        let mut settings = self.settings()?;
        settings.choose_catalog(if enabled {
            CatalogChoice::Catalog
        } else {
            CatalogChoice::LocalMode
        });
        self.update_settings(settings)
    }

    /// D8: what deleting all data removes.
    pub fn wipe_summary(
        &self,
        data_dir: &Path,
    ) -> Result<deadloader_core::wipe::Summary, UserMessage> {
        self.with(|s| {
            Ok(deadloader_core::wipe::summary(
                data_dir,
                s.manifest(),
                &s.profile_names(),
            ))
        })
    }

    /// Tells the listeners about settings the session saved itself.
    fn tell_listeners(&self) -> Result<Settings, UserMessage> {
        let saved = self.settings()?;
        for listener in self.lock_listeners().iter() {
            listener(&saved);
        }
        Ok(saved)
    }
}

/// A lock that outlives a panic elsewhere (the data is plain state).
fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn target(mod_id: &str, files: Option<Vec<String>>) -> Target {
    match files {
        Some(files) => Target::Files(files),
        None => Target::Mod(mod_id.to_owned()),
    }
}

/// The most characters of a UI error's text and of its stack the app log keeps.
const UI_ERROR_TEXT: usize = 2_000;
const UI_ERROR_STACK: usize = 8_000;

/// `text`, or its first `max` characters and an ellipsis.
fn cut(text: &str, max: usize) -> String {
    match text.char_indices().nth(max) {
        Some((end, _)) => format!("{}…", &text[..end]),
        None => text.to_owned(),
    }
}

impl From<ProfileError> for Failure {
    fn from(e: ProfileError) -> Self {
        Self(e.user_message())
    }
}

/// Any error on its way to the UI.
pub struct Failure(UserMessage);

impl From<UserMessage> for Failure {
    fn from(m: UserMessage) -> Self {
        Self(m)
    }
}

impl From<deadloader_core::session::SessionError> for Failure {
    fn from(e: deadloader_core::session::SessionError) -> Self {
        Self(e.user_message())
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};

    pub(crate) const VANILLA: &str = "\"GameInfo\"\r\n{\r\n\tFileSystem\r\n\t{\r\n\t\tSearchPaths\r\n\t\t{\r\n\t\t\tGame\t\t\t\tcitadel\r\n\t\t\tGame\t\t\t\tcore\r\n\t\t}\r\n\t}\r\n}\r\n";

    #[derive(Clone, Default)]
    pub(crate) struct FakeGame {
        pub running: Arc<AtomicBool>,
        pub launched: Arc<std::sync::atomic::AtomicUsize>,
        pub installs: Vec<PathBuf>,
        pub recycled: Arc<std::sync::Mutex<Vec<PathBuf>>>,
        pub shown: Arc<std::sync::Mutex<Vec<ShellRequest>>>,
        /// Windows has nothing to open `steam://` links with.
        pub steam_missing: Arc<AtomicBool>,
    }

    impl Game for FakeGame {
        fn running(&self) -> bool {
            self.running.load(Ordering::Relaxed)
        }
        fn installations(&self) -> Vec<PathBuf> {
            self.installs.clone()
        }
        fn launch(&self) -> std::io::Result<()> {
            if self.steam_missing.load(Ordering::Relaxed) {
                return Err(std::io::Error::from_raw_os_error(1155));
            }
            self.launched.fetch_add(1, Ordering::Relaxed);
            Ok(())
        }
        fn move_to_recycle_bin(&self, path: &Path) -> std::io::Result<()> {
            self.recycled.lock().expect("lock").push(path.to_path_buf());
            deadloader_core::remove::Delete::delete(&deadloader_core::remove::Permanently, path)
        }
        fn shell(&self, request: &ShellRequest) -> std::io::Result<()> {
            if *request == ShellRequest::VerifyGameFiles
                && self.steam_missing.load(Ordering::Relaxed)
            {
                return Err(std::io::Error::from_raw_os_error(1155));
            }
            self.shown.lock().expect("lock").push(request.clone());
            Ok(())
        }
    }

    pub(crate) struct Fixture {
        pub dir: PathBuf,
    }

    impl Fixture {
        pub(crate) fn new(name: &str) -> Self {
            let dir = std::env::temp_dir()
                .join(format!("deadloader-backend-{name}-{}", std::process::id()));
            clear(&dir);
            std::fs::create_dir_all(&dir).expect("dir");
            Self { dir }
        }
        pub(crate) fn game(&self) -> PathBuf {
            let root = self.dir.join("Deadlock");
            let citadel = root.join("game").join("citadel");
            std::fs::create_dir_all(&citadel).expect("game");
            std::fs::write(citadel.join("gameinfo.gi"), VANILLA).expect("gameinfo");
            root
        }
        pub(crate) fn addons(&self) -> PathBuf {
            self.dir
                .join("Deadlock")
                .join("game")
                .join("citadel")
                .join("addons")
        }
        pub(crate) fn mod_file(&self, name: &str, path: &str) -> PathBuf {
            let file = self.dir.join(name);
            std::fs::write(&file, vpk(path)).expect("vpk");
            file
        }
        pub(crate) fn backend(&self, game: &FakeGame) -> Backend {
            Backend::start(
                &self.dir.join("deadloader-data"),
                Box::new(game.clone()),
                Arc::new(deadloader_core::log::MemFileLog::default()),
            )
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            clear(&self.dir);
        }
    }

    fn clear(dir: &Path) {
        fn walk(p: &Path) {
            if let Ok(entries) = std::fs::read_dir(p) {
                for e in entries.flatten() {
                    let path = e.path();
                    if path.is_dir() {
                        walk(&path);
                    } else if let Ok(meta) = std::fs::metadata(&path) {
                        let mut perm = meta.permissions();
                        #[allow(clippy::permissions_set_readonly_false)]
                        perm.set_readonly(false);
                        let _ = std::fs::set_permissions(&path, perm);
                    }
                }
            }
        }
        walk(dir);
        let _ = std::fs::remove_dir_all(dir);
    }

    /// A VPK v2 directory holding one file.
    fn vpk(path: &str) -> Vec<u8> {
        let (dir, rest) = path.rsplit_once('/').expect("dir");
        let (name, ext) = rest.rsplit_once('.').expect("ext");
        let mut tree = Vec::new();
        for part in [ext, dir, name] {
            tree.extend_from_slice(part.as_bytes());
            tree.push(0);
        }
        tree.extend_from_slice(&1u32.to_le_bytes());
        tree.extend_from_slice(&0u16.to_le_bytes());
        tree.extend_from_slice(&0x7FFFu16.to_le_bytes());
        tree.extend_from_slice(&0u32.to_le_bytes());
        tree.extend_from_slice(&0u32.to_le_bytes());
        tree.extend_from_slice(&0xFFFFu16.to_le_bytes());
        tree.extend_from_slice(&[0, 0, 0]);
        let mut out = Vec::new();
        out.extend_from_slice(&0x55AA_1234u32.to_le_bytes());
        out.extend_from_slice(&2u32.to_le_bytes());
        out.extend_from_slice(&(tree.len() as u32).to_le_bytes());
        out.extend_from_slice(&[0u8; 16]);
        out.extend_from_slice(&tree);
        out
    }

    /// A single-file VPK that really holds `data` at `path`.
    fn vpk_holding(path: &str, data: &[u8]) -> Vec<u8> {
        let (dir, rest) = path.rsplit_once('/').expect("dir");
        let (name, ext) = rest.rsplit_once('.').expect("ext");
        let mut tree = Vec::new();
        for part in [ext, dir, name] {
            tree.extend_from_slice(part.as_bytes());
            tree.push(0);
        }
        tree.extend_from_slice(&deadloader_core::vpk::crc32(data).to_le_bytes());
        tree.extend_from_slice(&0u16.to_le_bytes());
        tree.extend_from_slice(&0x7FFFu16.to_le_bytes());
        tree.extend_from_slice(&0u32.to_le_bytes());
        tree.extend_from_slice(&(data.len() as u32).to_le_bytes());
        tree.extend_from_slice(&0xFFFFu16.to_le_bytes());
        tree.extend_from_slice(&[0, 0, 0]);
        let mut out = Vec::new();
        out.extend_from_slice(&deadloader_core::vpk::SIGNATURE.to_le_bytes());
        out.extend_from_slice(&2u32.to_le_bytes());
        out.extend_from_slice(&(tree.len() as u32).to_le_bytes());
        out.extend_from_slice(&[0u8; 16]);
        out.extend_from_slice(&tree);
        out.extend_from_slice(data);
        out
    }

    /// A hero skin whose camera pivots have this rotation.
    fn skin(f: &Fixture, name: &str, rotation: [f32; 4]) -> PathBuf {
        use deadloader_source2::testing::{model, point};
        let pivots = [
            point("standing_pivot", "root_motion", rotation),
            point("crouching_pivot", "root_motion", rotation),
        ];
        let file = f.dir.join(name);
        let body = model(&[&pivots]);
        let packed = vpk_holding("models/heroes_wip/unicorn/unicorn.vmdl_c", &body);
        std::fs::write(&file, packed).expect("skin");
        file
    }

    /// What the camera check says about the mod file that is in the game folder.
    fn camera_in_game(f: &Fixture) -> CameraState {
        let placed = std::fs::read_dir(f.addons())
            .expect("addons")
            .flatten()
            .map(|e| e.path())
            .find(|p| p.to_string_lossy().ends_with("_dir.vpk"))
            .expect("a mod file in the game");
        deadloader_core::camera::check_file(&placed).note.state
    }

    #[test]
    fn repairing_a_skin_puts_the_repaired_file_into_the_game_and_taking_it_back_restores_the_original()
     {
        use deadloader_source2::testing::OLD_ROTATION;
        let f = Fixture::new("camera-repair");
        let game = with_game(&f);
        let backend = f.backend(&game);
        backend
            .import_paths(&[skin(&f, "old.vpk", OLD_ROTATION)])
            .expect("imported");
        backend.apply().expect("applied");
        backend.check_cameras();
        assert_eq!(camera_in_game(&f), CameraState::Old);

        let changed = backend.repair_camera("local-1-1-0").expect("repaired");
        assert!(
            changed.applied,
            "the profile is in the game: the repaired file goes there at once"
        );
        let files = &changed.library.mods[0].files;
        assert_eq!(files.len(), 2);
        assert_eq!(files[0].camera, Some(CameraState::Old));
        assert_eq!(files[0].newer_in_library.as_deref(), Some("local-1-2-0"));
        assert_eq!(files[1].camera, Some(CameraState::Current));
        assert_eq!(files[1].repaired_from.as_deref(), Some("local-1-1-0"));
        assert_eq!(camera_in_game(&f), CameraState::Current);
        assert_eq!(
            backend.check_cameras(),
            [],
            "the repaired file came with its answer"
        );

        let changed = backend
            .undo_camera_repair("local-1-2-0")
            .expect("taken back");
        assert!(changed.applied);
        assert_eq!(changed.library.mods[0].files.len(), 1);
        assert_eq!(camera_in_game(&f), CameraState::Old);
    }

    #[test]
    fn a_repair_made_while_the_game_runs_waits_for_the_game_to_close() {
        use deadloader_source2::testing::OLD_ROTATION;
        let f = Fixture::new("camera-repair-running");
        let game = with_game(&f);
        let backend = f.backend(&game);
        backend
            .import_paths(&[skin(&f, "old.vpk", OLD_ROTATION)])
            .expect("imported");
        backend.apply().expect("applied");
        backend.check_cameras();
        game.running.store(true, Ordering::Relaxed);

        let changed = backend.repair_camera("local-1-1-0").expect("repaired");
        assert!(changed.waiting_for_game && !changed.applied);
        assert_eq!(changed.library.pending_count, 1);
        assert_eq!(
            camera_in_game(&f),
            CameraState::Old,
            "nothing changes under a running game"
        );
    }

    #[test]
    fn a_skin_that_cannot_be_repaired_says_why() {
        use deadloader_source2::testing::{
            CURRENT_ROTATION, OLD_ROTATION, Packing, Version, kv3, mesh, point, resource,
        };
        let f = Fixture::new("camera-repair-refused");
        let backend = f.backend(&FakeGame::default());
        // An old body whose mesh data is in the layout that is read but not rewritten.
        let block = kv3(
            &mesh(&[point("standing_pivot", "root_motion", OLD_ROTATION)]),
            Version::V4,
            Packing::Raw,
        );
        let body = resource(&[(*b"MDAT", &block)]);
        let odd = f.dir.join("odd.vpk");
        std::fs::write(
            &odd,
            vpk_holding("models/heroes_wip/unicorn/unicorn.vmdl_c", &body),
        )
        .expect("skin");
        backend
            .import_paths(&[odd, skin(&f, "new.vpk", CURRENT_ROTATION)])
            .expect("imported");
        backend.check_cameras();

        let refused = backend.repair_camera("local-1-1-0").expect_err("refused");
        assert_eq!(refused.id, MessageId::E26);
        assert_eq!(
            refused.args.get("reason").map(String::as_str),
            Some("unsupported")
        );
        assert_eq!(
            refused.args.get("model").map(String::as_str),
            Some("models/heroes_wip/unicorn/unicorn.vmdl_c")
        );
        // Asking for a repair of a file that has nothing to repair is a mistake of the UI, not of the user.
        assert_eq!(
            backend
                .repair_camera("local-2-1-0")
                .expect_err("refused")
                .id,
            MessageId::Internal
        );
        assert_eq!(
            backend
                .undo_camera_repair("local-2-1-0")
                .expect_err("refused")
                .id,
            MessageId::Internal
        );
        assert_eq!(
            backend.library().expect("library").mods.len(),
            2,
            "nothing changed"
        );
    }

    #[test]
    fn the_camera_check_looks_at_each_library_file_once_and_keeps_the_answer() {
        use deadloader_source2::testing::{CURRENT_ROTATION, OLD_ROTATION};
        let f = Fixture::new("camera");
        let backend = f.backend(&FakeGame::default());
        assert_eq!(backend.check_cameras(), [], "an empty library");
        let paths = [
            skin(&f, "old.vpk", OLD_ROTATION),
            skin(&f, "new.vpk", CURRENT_ROTATION),
            f.mod_file("sound.vpk", "sounds/hit.vsnd_c"),
        ];
        for outcome in backend.import_paths(&paths).expect("imported") {
            outcome.expect("each file");
        }

        let checked = backend.check_cameras();
        let seen: Vec<(&str, CameraState, &[String])> = checked
            .iter()
            .map(|c| (c.file.as_str(), c.state, c.models.as_slice()))
            .collect();
        let model = |result: &str| {
            vec![format!(
                "models/heroes_wip/unicorn/unicorn.vmdl_c: {result}"
            )]
        };
        assert_eq!(
            seen,
            [
                ("local-1-1-0", CameraState::Old, model("old").as_slice()),
                (
                    "local-2-1-0",
                    CameraState::Current,
                    model("current").as_slice()
                ),
                ("local-3-1-0", CameraState::NoHeroBody, &[][..]),
            ]
        );
        assert!(checked.iter().all(|c| c.error.is_none()));

        assert_eq!(backend.check_cameras(), [], "nothing new to look at");
        drop(backend);
        let restarted = f.backend(&FakeGame::default());
        assert_eq!(restarted.check_cameras(), [], "the answers were stored");

        // A file added later is the only one looked at.
        let later = [skin(&f, "later.vpk", OLD_ROTATION)];
        for outcome in restarted.import_paths(&later).expect("imported") {
            outcome.expect("the file");
        }
        let files: Vec<String> = restarted
            .check_cameras()
            .into_iter()
            .map(|c| c.file)
            .collect();
        assert_eq!(files, ["local-4-1-0"]);
    }

    #[test]
    fn a_library_file_that_cannot_be_read_gets_its_answer_too_and_is_not_tried_again() {
        let f = Fixture::new("camera-gone");
        let backend = f.backend(&FakeGame::default());
        let paths = [f.mod_file("sound.vpk", "sounds/hit.vsnd_c")];
        for outcome in backend.import_paths(&paths).expect("imported") {
            outcome.expect("the file");
        }
        let stored = f.dir.join("deadloader-data/library/local-1/1/0.vpk");
        clear(stored.parent().expect("folder"));

        let checked = backend.check_cameras();
        assert_eq!(checked.len(), 1);
        assert_eq!(checked[0].state, CameraState::Unknown);
        assert!(
            checked[0]
                .error
                .as_deref()
                .is_some_and(|e| e.contains("opening"))
        );
        assert_eq!(backend.check_cameras(), []);
    }

    #[test]
    fn the_camera_check_does_nothing_when_the_start_failed() {
        let f = Fixture::new("camera-failed");
        let data = f.dir.join("deadloader-data");
        std::fs::create_dir_all(&data).expect("data");
        std::fs::write(data.join("manifest.json"), "{ broken").expect("manifest");
        assert_eq!(f.backend(&FakeGame::default()).check_cameras(), []);
    }

    #[test]
    fn a_fresh_start_shows_an_empty_library() {
        let f = Fixture::new("fresh");
        let view = f.backend(&FakeGame::default()).library().expect("library");
        assert!(view.mods.is_empty());
        assert_eq!(view.selected_profile, "Default");
    }

    #[test]
    fn a_failed_start_answers_every_call_with_the_reason() {
        let f = Fixture::new("failed");
        let data = f.dir.join("deadloader-data");
        std::fs::create_dir_all(&data).expect("data");
        std::fs::write(data.join("manifest.json"), "{ broken").expect("manifest");
        let backend = f.backend(&FakeGame::default());
        assert_eq!(backend.library().expect_err("refused").id, MessageId::E23);
        assert_eq!(backend.apply().expect_err("refused").id, MessageId::E23);
    }

    #[test]
    fn applying_without_a_game_folder_says_deadlock_was_not_found() {
        let f = Fixture::new("nogame");
        let backend = f.backend(&FakeGame::default());
        assert_eq!(backend.apply().expect_err("no game").id, MessageId::E2);
    }

    #[test]
    fn the_first_apply_uses_the_game_steam_knows_and_later_edits_follow_at_once() {
        let f = Fixture::new("live");
        let game = FakeGame {
            installs: vec![f.game()],
            ..FakeGame::default()
        };
        let backend = f.backend(&game);
        let outcomes = backend
            .import_paths(&[f.mod_file("haze.vpk", "models/haze/body.vmdl_c")])
            .expect("imported");
        assert!(outcomes[0].is_ok());
        let first = backend.apply().expect("applied");
        assert!(first.changed);
        assert!(f.addons().join("pak01_dir.vpk").exists());

        // 138: the applied profile is selected and the game is closed, so switching off takes effect now.
        let id = first.library.mods[0].id.clone();
        let changed = backend.set_enabled(&id, false).expect("off");
        assert!(changed.applied);
        assert!(!changed.library.pending);
        assert!(!f.addons().join("pak01_dir.vpk").exists());
    }

    /// The field names `ui/src/lib/api.ts` relies on.
    #[test]
    fn replies_have_the_shape_the_ui_expects() {
        let f = Fixture::new("shape");
        let backend = f.backend(&FakeGame::default());
        let outcomes = backend
            .import_paths(&[f.mod_file("haze.vpk", "models/haze/body.vmdl_c")])
            .expect("imported");
        let changed = backend
            .set_enabled(&outcomes[0].as_ref().expect("ok").mod_id, true)
            .expect("on");
        let json = serde_json::to_value(&changed).expect("json");
        let keys = |v: &serde_json::Value| -> Vec<String> {
            let mut k: Vec<String> = v.as_object().expect("object").keys().cloned().collect();
            k.sort();
            k
        };
        assert_eq!(keys(&json), ["applied", "library", "waiting_for_game"]);
        assert_eq!(
            keys(&json["library"]),
            [
                "applied_profile",
                "conflicts",
                "mods",
                "pending",
                "pending_count",
                "selected_profile"
            ]
        );
        assert_eq!(
            keys(&json["library"]["mods"][0]),
            [
                "add_ons",
                "author",
                "bytes",
                "enabled",
                "files",
                "id",
                "in_game",
                "name",
                "pending",
                "source",
                "variant_groups"
            ]
        );
        assert_eq!(
            keys(&json["library"]["mods"][0]["files"][0]),
            [
                "archive_name",
                "camera",
                "damaged",
                "id",
                "inner_path",
                "len",
                "newer_in_library",
                "remote_file_id",
                "repaired_from",
                "version"
            ]
        );
        assert_eq!(json["library"]["mods"][0]["source"]["kind"], "local");
        let import = serde_json::to_value(&outcomes).expect("json");
        assert!(import[0]["Ok"]["mod_id"].is_string());
        let failure = serde_json::to_value(UserMessage::new(MessageId::E2)).expect("json");
        assert_eq!(failure, serde_json::json!({"id": "E2", "args": {}}));
    }

    #[test]
    fn while_the_game_runs_edits_wait_for_it() {
        let f = Fixture::new("waiting");
        let game = FakeGame {
            installs: vec![f.game()],
            ..FakeGame::default()
        };
        let backend = f.backend(&game);
        backend
            .import_paths(&[f.mod_file("haze.vpk", "models/haze/body.vmdl_c")])
            .expect("imported");
        let id = backend.apply().expect("applied").library.mods[0].id.clone();

        game.running.store(true, Ordering::Relaxed);
        let changed = backend.set_enabled(&id, false).expect("off");
        assert!(!changed.applied);
        assert!(changed.waiting_for_game);
        assert!(changed.library.pending);
        assert!(
            f.addons().join("pak01_dir.vpk").exists(),
            "the game folder is untouched"
        );
    }

    #[test]
    fn closing_the_game_applies_what_was_changed_while_it_ran() {
        let f = Fixture::new("closed");
        let game = FakeGame {
            installs: vec![f.game()],
            ..FakeGame::default()
        };
        let backend = f.backend(&game);
        backend
            .import_paths(&[f.mod_file("haze.vpk", "models/haze/body.vmdl_c")])
            .expect("imported");
        let id = backend.apply().expect("applied").library.mods[0].id.clone();

        game.running.store(true, Ordering::Relaxed);
        backend.set_enabled(&id, false).expect("off");
        backend.set_enabled(&id, true).expect("on");
        backend.set_enabled(&id, false).expect("off again");
        assert!(backend.game_closed().expect("still running").is_none());
        assert!(f.addons().join("pak01_dir.vpk").exists());

        // 143: right after the game exits.
        game.running.store(false, Ordering::Relaxed);
        let after = backend.game_closed().expect("applied").expect("changes");
        // Off, on, off: one change differs from what the game has.
        assert_eq!(after.changes, 1);
        assert!(!after.library.pending);
        assert!(!f.addons().join("pak01_dir.vpk").exists());
        // Nothing left to apply.
        assert!(backend.game_closed().expect("nothing").is_none());
    }

    #[test]
    fn a_profile_switch_still_waits_for_apply_after_the_game_closes() {
        let f = Fixture::new("closedswitch");
        let game = FakeGame {
            installs: vec![f.game()],
            ..FakeGame::default()
        };
        let backend = f.backend(&game);
        backend
            .import_paths(&[f.mod_file("haze.vpk", "models/haze/body.vmdl_c")])
            .expect("imported");
        backend.apply().expect("applied");
        game.running.store(true, Ordering::Relaxed);
        backend.create_profile("Evening").expect("created");
        backend.select_profile("Evening").expect("selected");
        game.running.store(false, Ordering::Relaxed);
        assert!(backend.game_closed().expect("no apply").is_none());
        assert!(f.addons().join("pak01_dir.vpk").exists());
    }

    #[test]
    fn an_explicit_apply_starts_the_count_of_waiting_edits_again() {
        let f = Fixture::new("closedcount");
        let game = FakeGame {
            installs: vec![f.game()],
            ..FakeGame::default()
        };
        let backend = f.backend(&game);
        backend
            .import_paths(&[
                f.mod_file("haze.vpk", "models/haze/body.vmdl_c"),
                f.mod_file("wraith.vpk", "models/wraith/body.vmdl_c"),
            ])
            .expect("imported");
        let ids: Vec<String> = backend
            .apply()
            .expect("applied")
            .library
            .mods
            .iter()
            .map(|m| m.id.clone())
            .collect();
        game.running.store(true, Ordering::Relaxed);
        backend.set_enabled(&ids[0], false).expect("off");
        game.running.store(false, Ordering::Relaxed);
        backend.apply().expect("applied by hand");
        game.running.store(true, Ordering::Relaxed);
        backend.set_enabled(&ids[1], false).expect("off");
        game.running.store(false, Ordering::Relaxed);
        assert_eq!(backend.game_closed().expect("ok").expect("one").changes, 1);
    }

    #[test]
    fn an_installed_download_goes_into_the_game_at_once() {
        let f = Fixture::new("install");
        let game = FakeGame {
            installs: vec![f.game()],
            ..FakeGame::default()
        };
        let backend = f.backend(&game);
        // A profile that was applied once, so edits follow at once (138).
        backend.apply().expect("applied");
        let download = deadloader_core::session::Download {
            section: deadloader_core::library::Section::Mod,
            mod_id: 655_209,
            file_id: 1_480_331,
            file_name: "haze.vpk".to_owned(),
            mod_name: "Haze V2".to_owned(),
            author: None,
            version: None,
        };
        let installed = backend
            .install_download(
                &f.mod_file("17.bin", "models/haze/body.vmdl_c"),
                &download,
                &deadloader_core::import::NoHooks,
            )
            .expect("installed");
        assert_eq!(installed.outcome.mod_id, "gb-655209");
        let changed = installed.changed.expect("enabled");
        assert!(changed.applied);
        assert!(f.addons().join("pak01_dir.vpk").exists());
    }

    fn haze(file_id: u64) -> deadloader_core::session::Download {
        deadloader_core::session::Download {
            section: deadloader_core::library::Section::Mod,
            mod_id: 655_209,
            file_id,
            file_name: "haze.vpk".to_owned(),
            mod_name: "Haze V2".to_owned(),
            author: None,
            version: Some(format!("{file_id}.0")),
        }
    }

    #[test]
    fn only_mods_from_gamebanana_have_a_page_to_take_a_picture_from() {
        let f = Fixture::new("pictures");
        let backend = f.backend(&FakeGame::default());
        backend
            .import_paths(&[f.mod_file("wraith.vpk", "models/wraith/body.vmdl_c")])
            .expect("imported");
        backend
            .install_download(
                &f.mod_file("1.bin", "models/haze/body.vmdl_c"),
                &haze(1),
                &deadloader_core::import::NoHooks,
            )
            .expect("installed");
        let library = backend.library().expect("library");
        let ids: Vec<String> = library.mods.iter().map(|m| m.id.clone()).collect();
        assert_eq!(ids.len(), 2);
        let downloaded = library
            .mods
            .iter()
            .find(|m| m.name == "Haze V2")
            .expect("in the library")
            .id
            .clone();
        assert_eq!(
            backend.gamebanana_mods(&ids).expect("found"),
            [(
                downloaded,
                deadloader_core::library::Section::Mod,
                haze(1).mod_id
            )]
        );
        assert_eq!(backend.gamebanana_mods(&[]).expect("none asked"), []);
    }

    #[test]
    fn a_clear_update_is_applied_and_goes_into_the_game() {
        let f = Fixture::new("update");
        let game = FakeGame {
            installs: vec![f.game()],
            ..FakeGame::default()
        };
        let backend = f.backend(&game);
        backend.apply().expect("applied");
        backend
            .install_download(
                &f.mod_file("1.bin", "models/haze/body.vmdl_c"),
                &haze(1),
                &deadloader_core::import::NoHooks,
            )
            .expect("v1");
        let step = backend
            .install_update_file(
                &f.mod_file("2.bin", "models/haze/body.vmdl_c"),
                &haze(2),
                1,
                &deadloader_core::import::NoHooks,
            )
            .expect("v2");
        let UpdateStep::Applied { mod_id, changed } = step else {
            panic!("{step:?}");
        };
        assert_eq!(mod_id, "gb-655209");
        assert!(changed.applied, "138: straight into the game");
        let library = backend.library().expect("library");
        let active = library.mods[0].variant_groups[0].active.clone();
        let v2 = library.mods[0]
            .files
            .iter()
            .find(|x| x.version.as_deref() == Some("2.0"));
        assert_eq!(active, [v2.expect("v2").id.clone()]);
    }

    #[test]
    fn an_unclear_update_waits_for_the_user_and_then_applies_their_mapping() {
        let f = Fixture::new("updatemap");
        let backend = f.backend(&FakeGame::default());
        backend
            .install_download(
                &f.mod_file("1.bin", "models/haze/body.vmdl_c"),
                &haze(1),
                &deadloader_core::import::NoHooks,
            )
            .expect("v1");
        backend
            .install_download(
                &f.mod_file("1b.bin", "models/haze/hands.vmdl_c"),
                &haze(1),
                &deadloader_core::import::NoHooks,
            )
            .expect("v1, second file");
        let step = backend
            .install_update_file(
                &f.mod_file("2.bin", "models/haze/legs.vmdl_c"),
                &haze(2),
                1,
                &deadloader_core::import::NoHooks,
            )
            .expect("v2");
        let UpdateStep::NeedsMapping {
            mod_id,
            new_files,
            proposals,
            ..
        } = step
        else {
            panic!("{step:?}");
        };
        assert_eq!(proposals.len(), 2);
        // The user maps the body to the new file and keeps the hands as they are.
        let mappings: Vec<deadloader_core::updates::Mapping> = proposals
            .iter()
            .enumerate()
            .map(|(i, p)| deadloader_core::updates::Mapping {
                old: p.old.clone(),
                new: (i == 0).then(|| new_files[0].clone()),
            })
            .collect();
        backend
            .confirm_update(&mod_id, mappings, Some("2.0".to_owned()))
            .expect("confirmed");
        let library = backend.library().expect("library");
        let old = library.mods[0]
            .files
            .iter()
            .find(|x| x.id == proposals[0].old)
            .expect("kept");
        assert_eq!(old.newer_in_library.as_ref(), Some(&new_files[0]));
    }

    #[test]
    fn the_game_status_names_the_folder_the_profile_uses() {
        let f = Fixture::new("gamestatus");
        let none = f.backend(&FakeGame::default());
        assert_eq!(
            none.game_status().expect("status"),
            GameStatus {
                running: false,
                root: None,
                installations: 0
            }
        );
        let game = FakeGame {
            installs: vec![f.game(), f.dir.join("Other")],
            ..FakeGame::default()
        };
        let backend = f.backend(&game);
        game.running.store(true, Ordering::Relaxed);
        let status = backend.game_status().expect("status");
        assert!(status.running);
        assert_eq!(status.installations, 2);
        assert_eq!(
            status.root.as_deref(),
            Some(f.game().display().to_string().as_str())
        );
    }

    /// Every progress report the backend lets through, with no quiet start and no spacing.
    fn every_report(backend: &Backend) -> Arc<std::sync::Mutex<Vec<crate::progress::Applying>>> {
        let heard = Arc::new(std::sync::Mutex::new(Vec::new()));
        let sink = Arc::clone(&heard);
        backend.on_apply_progress(Box::new(move |a| sink.lock().expect("lock").push(*a)));
        backend.set_progress_timing(std::time::Duration::ZERO, std::time::Duration::ZERO);
        heard
    }

    #[test]
    fn apply_reports_its_progress_and_its_end() {
        let f = Fixture::new("progress");
        let game = FakeGame {
            installs: vec![f.game()],
            ..FakeGame::default()
        };
        let backend = f.backend(&game);
        backend
            .import_paths(&[
                f.mod_file("haze.vpk", "models/haze/body.vmdl_c"),
                f.mod_file("wraith.vpk", "models/wraith/body.vmdl_c"),
            ])
            .expect("imported");
        let heard = every_report(&backend);
        backend.apply().expect("applied");
        let heard = heard.lock().expect("lock").clone();
        let (last, running) = heard.split_last().expect("reports");
        assert!(last.finished);
        assert_eq!(last.progress.done, last.progress.total);
        assert_eq!(last.progress.linked + last.progress.copied, 2);
        assert!(running.iter().all(|a| !a.finished));
        assert_eq!(running.first().map(|a| a.progress.done), Some(0));
    }

    #[test]
    fn the_apply_after_the_game_closed_reports_its_progress_too() {
        let f = Fixture::new("progressafter");
        let game = FakeGame {
            installs: vec![f.game()],
            ..FakeGame::default()
        };
        let backend = f.backend(&game);
        backend
            .import_paths(&[f.mod_file("haze.vpk", "models/haze/body.vmdl_c")])
            .expect("imported");
        let id = backend.apply().expect("applied").library.mods[0].id.clone();
        game.running.store(true, Ordering::Relaxed);
        backend.set_enabled(&id, false).expect("waits");
        let heard = every_report(&backend);
        game.running.store(false, Ordering::Relaxed);
        backend
            .game_closed()
            .expect("applied")
            .expect("something applied");
        let heard = heard.lock().expect("lock").clone();
        assert!(heard.last().is_some_and(|a| a.finished), "{heard:?}");
    }

    #[test]
    fn an_apply_without_a_listener_works_as_before() {
        let f = Fixture::new("progressnone");
        let game = FakeGame {
            installs: vec![f.game()],
            ..FakeGame::default()
        };
        let backend = f.backend(&game);
        backend
            .import_paths(&[f.mod_file("haze.vpk", "models/haze/body.vmdl_c")])
            .expect("imported");
        assert!(backend.apply().expect("applied").changed);
    }

    #[test]
    fn when_steam_does_not_open_the_message_says_so_and_not_that_deadloader_is_at_fault() {
        let f = Fixture::new("nosteam");
        let game = with_game(&f);
        let backend = f.backend(&game);
        backend
            .import_paths(&[f.mod_file("haze.vpk", "models/haze/body.vmdl_c")])
            .expect("imported");
        game.steam_missing.store(true, Ordering::Relaxed);

        let play = backend.play().expect_err("Steam did not open");
        assert_eq!(play.id, MessageId::E2);
        assert_eq!(play.args.get("reason").map(String::as_str), Some("steam"));
        assert!(play.args.contains_key("detail"));
        assert!(
            f.addons().join("pak01_dir.vpk").exists(),
            "the profile was applied before the start was tried"
        );

        let verify = backend.verify_game_files().expect_err("Steam did not open");
        assert_eq!(verify.id, MessageId::E2);
        assert_eq!(verify.args.get("reason").map(String::as_str), Some("steam"));
    }

    #[test]
    fn play_applies_the_profile_then_starts_the_game() {
        let f = Fixture::new("play");
        let game = FakeGame {
            installs: vec![f.game()],
            ..FakeGame::default()
        };
        let backend = f.backend(&game);
        backend
            .import_paths(&[f.mod_file("haze.vpk", "models/haze/body.vmdl_c")])
            .expect("imported");
        let played = backend.play().expect("played");
        assert!(played.changed);
        assert!(
            f.addons().join("pak01_dir.vpk").exists(),
            "applied before the start"
        );
        assert_eq!(game.launched.load(Ordering::Relaxed), 1);

        game.running.store(true, Ordering::Relaxed);
        assert_eq!(backend.play().expect_err("running").id, MessageId::E13);
        assert_eq!(
            game.launched.load(Ordering::Relaxed),
            1,
            "not started twice"
        );
    }

    #[test]
    fn saved_settings_reach_every_listener() {
        let f = Fixture::new("listeners");
        let backend = f.backend(&FakeGame::default());
        let seen = Arc::new(std::sync::Mutex::new(Vec::new()));
        let record = Arc::clone(&seen);
        backend.on_settings(Box::new(move |s: &Settings| {
            record.lock().expect("lock").push(s.network.retries);
        }));
        let mut settings = backend.settings().expect("settings");
        settings.network.retries = 2;
        backend.update_settings(settings.clone()).expect("saved");
        // A refused change reaches nobody.
        settings.network.retries = 9999;
        assert!(backend.update_settings(settings).is_err());
        assert_eq!(*seen.lock().expect("lock"), [2]);
    }

    #[test]
    fn start_notices_are_kept_until_taken_once() {
        let f = Fixture::new("notices");
        let data = f.dir.join("deadloader-data");
        std::fs::create_dir_all(&data).expect("data");
        std::fs::write(data.join("settings.json"), r#"{"schema": 1, "zzz": 1}"#).expect("settings");
        let backend = f.backend(&FakeGame::default());
        assert_eq!(
            backend.take_notices(),
            [crate::events::Notice::SettingsCorrected {
                fields: vec!["zzz".to_owned()]
            }]
        );
        assert!(backend.take_notices().is_empty());
    }

    #[test]
    fn edits_to_a_profile_that_was_never_applied_only_change_the_profile() {
        let f = Fixture::new("notapplied");
        let game = FakeGame {
            installs: vec![f.game()],
            ..FakeGame::default()
        };
        let backend = f.backend(&game);
        let outcomes = backend
            .import_paths(&[f.mod_file("haze.vpk", "models/haze/body.vmdl_c")])
            .expect("imported");
        let id = outcomes[0].as_ref().expect("ok").mod_id.clone();
        let changed = backend.set_enabled(&id, false).expect("off");
        assert!(!changed.applied && !changed.waiting_for_game);
        assert!(!f.addons().exists());
    }

    #[test]
    fn removing_a_mod_that_is_in_the_game_takes_it_out_first() {
        let f = Fixture::new("removelive");
        let game = FakeGame {
            installs: vec![f.game()],
            ..FakeGame::default()
        };
        let backend = f.backend(&game);
        backend
            .import_paths(&[f.mod_file("haze.vpk", "models/haze/body.vmdl_c")])
            .expect("imported");
        let id = backend.apply().expect("applied").library.mods[0].id.clone();
        assert!(f.addons().join("pak01_dir.vpk").exists());

        let removed = backend.remove(&id, None, None).expect("removed");
        assert_eq!(removed.files.len(), 1);
        assert!(!f.addons().join("pak01_dir.vpk").exists());
        assert!(backend.library().expect("library").mods.is_empty());
    }

    #[test]
    fn removing_while_the_game_runs_waits_for_it() {
        let f = Fixture::new("removerunning");
        let game = FakeGame {
            installs: vec![f.game()],
            ..FakeGame::default()
        };
        let backend = f.backend(&game);
        backend
            .import_paths(&[f.mod_file("haze.vpk", "models/haze/body.vmdl_c")])
            .expect("imported");
        let id = backend.apply().expect("applied").library.mods[0].id.clone();
        game.running.store(true, Ordering::Relaxed);
        assert_eq!(
            backend.remove(&id, None, None).expect_err("refused").id,
            MessageId::E13
        );
        assert_eq!(backend.library().expect("library").mods.len(), 1);
    }

    #[test]
    fn the_recycle_bin_setting_sends_files_there() {
        let f = Fixture::new("recycle");
        let game = FakeGame::default();
        let backend = f.backend(&game);
        let outcomes = backend
            .import_paths(&[f.mod_file("haze.vpk", "models/haze/body.vmdl_c")])
            .expect("imported");
        let id = outcomes[0].as_ref().expect("ok").mod_id.clone();
        let mut settings = backend.settings().expect("settings");
        settings.library.deletion = deadloader_core::settings::Deletion::RecycleBin;
        backend.update_settings(settings).expect("saved");
        backend.remove(&id, None, None).expect("removed");
        assert_eq!(game.recycled.lock().expect("lock").len(), 1);
    }

    #[test]
    fn d6_can_send_one_deletion_to_the_recycle_bin_without_changing_the_setting() {
        let f = Fixture::new("recycleonce");
        let game = FakeGame::default();
        let backend = f.backend(&game);
        let outcomes = backend
            .import_paths(&[f.mod_file("haze.vpk", "models/haze/body.vmdl_c")])
            .expect("imported");
        let id = outcomes[0].as_ref().expect("ok").mod_id.clone();
        backend
            .remove(&id, None, Some(Deletion::RecycleBin))
            .expect("removed");
        assert_eq!(game.recycled.lock().expect("lock").len(), 1);
        assert_eq!(
            backend.settings().expect("settings").library.deletion,
            Deletion::Permanent
        );
    }

    #[test]
    fn a_profile_travels_through_a_file() {
        let f = Fixture::new("profilefile");
        let backend = f.backend(&FakeGame::default());
        let file = f.dir.join("shared").join("Default.json");
        std::fs::create_dir_all(file.parent().expect("parent")).expect("dir");
        backend
            .export_profile_to("Default", &file)
            .expect("exported");
        let text = std::fs::read_to_string(&file).expect("written");
        assert!(text.contains("deadloader_profile"));
        let imported = backend.import_profile_from(&file).expect("imported");
        assert_eq!(imported.name, "Default (2)");
    }

    #[test]
    fn an_exported_profile_says_where_it_went_and_can_be_shown_in_its_folder() {
        let f = Fixture::new("profileshown");
        let game = FakeGame::default();
        let backend = f.backend(&game);
        assert!(
            backend.show(&Place::ExportedProfile, false).is_err(),
            "nothing exported yet"
        );
        let file = f.dir.join("Default.json");
        let saved = backend
            .export_profile_to("Default", &file)
            .expect("exported");
        assert_eq!(saved, file.display().to_string());
        // A later export that fails doesn't change which file is shown.
        assert!(
            backend
                .export_profile_to("Default", &f.dir.join("missing").join("x.json"))
                .is_err()
        );
        backend
            .show(&Place::ExportedProfile, false)
            .expect("folder");
        assert_eq!(
            game.shown.lock().expect("lock").clone(),
            [ShellRequest::Reveal(file)]
        );
    }

    #[test]
    fn a_file_the_core_found_is_shown_in_file_explorer() {
        let f = Fixture::new("showfile");
        let game = FakeGame::default();
        let backend = f.backend(&game);
        let archive = f.dir.join("downloads").join("17.rar");
        let request = backend.show_file(archive.clone()).expect("shown");
        assert_eq!(request, ShellRequest::Reveal(archive.clone()));
        assert_eq!(
            game.shown.lock().expect("lock").clone(),
            [ShellRequest::Reveal(archive)]
        );
    }

    #[test]
    fn a_profile_file_that_is_not_one_is_refused_plainly() {
        let f = Fixture::new("profilebad");
        let backend = f.backend(&FakeGame::default());
        let file = f.dir.join("notes.json");
        std::fs::write(&file, "[1, 2, 3]").expect("write");
        assert_eq!(
            backend.import_profile_from(&file).expect_err("refused").id,
            MessageId::E17
        );
        assert_eq!(
            backend
                .import_profile_from(&f.dir.join("missing.json"))
                .expect_err("missing")
                .id,
            MessageId::E17
        );
    }

    #[test]
    fn profiles_are_managed_through_the_backend() {
        let f = Fixture::new("profiles");
        let backend = f.backend(&FakeGame::default());
        backend.create_profile("Evening").expect("created");
        backend.rename_profile("Evening", "Night").expect("renamed");
        backend
            .duplicate_profile("Night", "Night 2")
            .expect("duplicated");
        backend.delete_profile("Night 2").expect("deleted");
        assert_eq!(
            backend.profile_names().expect("names"),
            ["Default", "Night"]
        );
        let text = backend.export_profile("Night").expect("exported");
        let imported = backend.import_profile(&text).expect("imported");
        assert_eq!(imported.name, "Night (2)");
        assert_eq!(
            backend.library().expect("library").selected_profile,
            "Night (2)"
        );
    }

    /// Two mods imported and applied to the game Steam knows.
    fn two_applied(f: &Fixture, game: &FakeGame) -> (Backend, String, String) {
        let backend = f.backend(game);
        backend
            .import_paths(&[
                f.mod_file("haze.vpk", "models/haze/body.vmdl_c"),
                f.mod_file("wraith.vpk", "models/wraith/body.vmdl_c"),
            ])
            .expect("imported");
        let ids: Vec<String> = backend
            .apply()
            .expect("applied")
            .library
            .mods
            .iter()
            .map(|m| m.id.clone())
            .collect();
        (backend, ids[0].clone(), ids[1].clone())
    }

    pub(crate) fn with_game(f: &Fixture) -> FakeGame {
        FakeGame {
            installs: vec![f.game()],
            ..FakeGame::default()
        }
    }

    #[test]
    fn changes_made_while_the_game_runs_are_listed_and_can_be_taken_back() {
        let f = Fixture::new("pending");
        let game = with_game(&f);
        let (backend, first, _) = two_applied(&f, &game);
        game.running.store(true, Ordering::Relaxed);
        let changed = backend.set_enabled(&first, false).expect("off");
        assert_eq!(changed.library.pending_count, 1);
        let pending = backend.pending().expect("pending");
        assert_eq!(pending.view.changes.len(), 1);
        assert!(pending.applied_after_game.is_none());
        let changed = backend
            .revert_pending(&first, deadloader_core::pending::Aspect::Enabled)
            .expect("reverted");
        assert_eq!(changed.library.pending_count, 0);
        backend.set_enabled(&first, false).expect("off again");
        let changed = backend.discard_pending().expect("discarded");
        assert_eq!(changed.library.pending_count, 0);
    }

    #[test]
    fn discarded_changes_can_be_brought_back_until_the_next_change() {
        let f = Fixture::new("bringback");
        let game = with_game(&f);
        let (backend, first, second) = two_applied(&f, &game);
        game.running.store(true, Ordering::Relaxed);
        backend.set_enabled(&first, false).expect("off");
        backend.set_enabled(&second, false).expect("off");
        assert_eq!(
            backend
                .discard_pending()
                .expect("discarded")
                .library
                .pending_count,
            0
        );

        let back = backend.restore_discarded().expect("brought back");
        assert_eq!(back.library.pending_count, 2);
        assert!(back.waiting_for_game);
        let enabled = |id: &str| {
            let library = backend.library().expect("library");
            library
                .mods
                .iter()
                .find(|m| m.id == id)
                .expect("mod")
                .enabled
        };
        assert!(!enabled(&first) && !enabled(&second));

        // Only once, and not after something else changed.
        assert_eq!(
            backend.restore_discarded().expect_err("nothing left").id,
            MessageId::Internal
        );
        backend.discard_pending().expect("discarded again");
        backend.set_enabled(&first, false).expect("another edit");
        assert_eq!(
            backend.restore_discarded().expect_err("overtaken").id,
            MessageId::Internal
        );
        assert!(
            enabled(&second),
            "the later edit is not overwritten by an old snapshot"
        );
    }

    #[test]
    fn a_discarded_profile_switch_can_be_brought_back() {
        let f = Fixture::new("bringswitch");
        let game = with_game(&f);
        let (backend, _, _) = two_applied(&f, &game);
        backend.create_profile("Evening").expect("created");
        game.running.store(true, Ordering::Relaxed);
        backend.select_profile("Evening").expect("selected");
        let kept = backend.discard_pending().expect("kept the applied one");
        assert_ne!(kept.library.selected_profile, "Evening");

        let back = backend.restore_discarded().expect("brought back");
        assert_eq!(back.library.selected_profile, "Evening");
    }

    #[test]
    fn what_was_applied_after_the_game_closed_can_be_undone_until_the_next_change() {
        let f = Fixture::new("undoauto");
        let game = with_game(&f);
        let (backend, first, _) = two_applied(&f, &game);
        game.running.store(true, Ordering::Relaxed);
        backend.set_enabled(&first, false).expect("off");
        game.running.store(false, Ordering::Relaxed);
        backend.game_closed().expect("applied").expect("changes");
        let pending = backend.pending().expect("pending");
        let applied = pending.applied_after_game.expect("undo offered");
        assert_eq!(applied.changes.len(), 1);
        assert!(pending.view.changes.is_empty());

        // 147: the Undo is an edit; while the game runs again it waits and is marked as the Undo.
        game.running.store(true, Ordering::Relaxed);
        let changed = backend.undo_applied().expect("undone");
        assert!(changed.waiting_for_game);
        let pending = backend.pending().expect("pending");
        assert_eq!(pending.undoing, Some(applied.at_unix_ms));
        assert_eq!(pending.view.changes.len(), 1);
        assert!(pending.applied_after_game.is_none());
        assert!(backend.undo_applied().is_err(), "only once");

        // The next change ends it.
        backend.set_enabled(&first, false).expect("off");
        assert!(backend.pending().expect("pending").undoing.is_none());
    }

    #[test]
    fn another_order_of_variants_waits_for_the_game_and_can_be_undone_after_it() {
        let f = Fixture::new("undoorder");
        let game = with_game(&f);
        let backend = f.backend(&game);
        for (id, file) in [(1, "1.bin"), (2, "2.bin")] {
            backend
                .install_download(
                    &f.mod_file(file, "models/haze/body.vmdl_c"),
                    &haze(id),
                    &deadloader_core::import::NoHooks,
                )
                .expect("downloaded");
        }
        let mod_id = "gb-655209";
        let on = |b: &Backend| b.library().expect("library").mods[0].variant_groups[0].clone();
        let both = on(&backend).files;
        assert_eq!(both.len(), 2);
        backend.switch_variants(mod_id, &both).expect("both");
        backend.apply().expect("applied");
        let swapped: Vec<String> = both.iter().rev().cloned().collect();

        game.running.store(true, Ordering::Relaxed);
        let changed = backend.switch_variants(mod_id, &swapped).expect("swapped");
        assert!(changed.waiting_for_game && changed.library.pending);
        game.running.store(false, Ordering::Relaxed);
        backend.game_closed().expect("applied").expect("something");
        assert!(!backend.library().expect("library").pending);
        assert_eq!(on(&backend).active, swapped);
        let applied = backend.pending().expect("pending").applied_after_game;
        assert_eq!(applied.expect("undo offered").changes.len(), 1);

        assert!(backend.undo_applied().expect("undone").applied);
        assert_eq!(on(&backend).active, both);
        assert!(!backend.library().expect("library").pending);
    }

    #[test]
    fn another_change_ends_the_undo_of_an_automatic_apply() {
        let f = Fixture::new("undoends");
        let game = with_game(&f);
        let (backend, first, second) = two_applied(&f, &game);
        game.running.store(true, Ordering::Relaxed);
        backend.set_enabled(&first, false).expect("off");
        game.running.store(false, Ordering::Relaxed);
        backend.game_closed().expect("applied");
        backend.set_enabled(&second, false).expect("another change");
        assert!(
            backend
                .pending()
                .expect("pending")
                .applied_after_game
                .is_none()
        );
    }

    fn foreign_pak(f: &Fixture) {
        std::fs::create_dir_all(f.addons()).expect("addons");
        std::fs::write(
            f.addons().join("pak01_dir.vpk"),
            vpk("models/heroes/haze/body.vmdl_c"),
        )
        .expect("pak");
    }

    #[test]
    fn foreign_files_are_listed_left_and_taken_under_management() {
        let f = Fixture::new("foreign");
        let game = with_game(&f);
        let backend = f.backend(&game);
        foreign_pak(&f);
        std::fs::write(f.addons().join("notes.txt"), b"x").expect("notes");
        let report = backend.foreign_files().expect("listed");
        assert_eq!(
            report.root.as_deref(),
            Some(f.game().display().to_string().as_str())
        );
        assert_eq!(report.items.len(), 2);
        assert!(report.items.iter().any(|i| i.name == "notes.txt" && i.left));
        assert!(
            report
                .items
                .iter()
                .any(|i| i.name == "pak01_dir.vpk" && !i.left)
        );

        game.running.store(true, Ordering::Relaxed);
        assert_eq!(
            backend
                .take_foreign("pak01_dir.vpk", "Haze")
                .expect_err("running")
                .id,
            MessageId::E13
        );
        game.running.store(false, Ordering::Relaxed);
        let taken = backend
            .take_foreign("pak01_dir.vpk", "Haze")
            .expect("taken");
        assert!(
            taken
                .changed
                .library
                .mods
                .iter()
                .any(|m| m.id == taken.mod_id && m.enabled)
        );
        assert!(
            !backend
                .foreign_files()
                .expect("listed")
                .items
                .iter()
                .any(|i| i.name == "pak01_dir.vpk")
        );
    }

    #[test]
    fn the_start_notices_name_foreign_files_once() {
        let f = Fixture::new("foreignnotice");
        let game = with_game(&f);
        foreign_pak(&f);
        let backend = f.backend(&game);
        backend
            .acknowledge_notice(1, Lang::En, CatalogChoice::LocalMode, false)
            .expect("the first-run notice is behind the user");
        assert_eq!(
            backend.take_notices(),
            [crate::events::Notice::Foreign { files: 1 }]
        );
        assert!(backend.take_notices().is_empty());
    }

    #[test]
    fn the_first_start_says_nothing_about_foreign_files_while_the_wizard_is_open() {
        let f = Fixture::new("foreignfirstrun");
        let game = with_game(&f);
        foreign_pak(&f);
        let backend = f.backend(&game);
        // Nothing is acknowledged yet: the wizard is on screen, and its setup step lists these files itself.
        assert!(backend.take_notices().is_empty());
        assert_eq!(
            backend.foreign_to_report(),
            1,
            "they are still listed in the Library"
        );
    }

    #[test]
    fn the_start_counts_foreign_files_not_left_as_they_are() {
        let f = Fixture::new("foreigncount");
        let game = with_game(&f);
        let backend = f.backend(&game);
        assert_eq!(backend.foreign_to_report(), 0);
        foreign_pak(&f);
        std::fs::write(f.addons().join("notes.txt"), b"x").expect("notes");
        std::fs::create_dir_all(f.addons().join("rpt")).expect("empty folder");
        // Only the mod file waits for a decision; the text file and the empty folder do not.
        assert_eq!(backend.foreign_to_report(), 1);
        backend.leave_foreign("pak01_dir.vpk").expect("left");
        assert_eq!(backend.foreign_to_report(), 0);
    }

    fn dmm_gameinfo() -> String {
        VANILLA.replace(
            "\t\t\tGame\t\t\t\tcore\r\n",
            "\t\t\tGame\t\t\t\tcore\r\n\t\t\tGame\tcitadel/addons/dmm\r\n",
        )
    }

    /// One mod applied to the game, as after a normal session, and then Steam's update: the original file is back.
    pub(crate) fn applied_then_updated(f: &Fixture, game: &FakeGame) -> (Backend, PathBuf) {
        let backend = f.backend(game);
        backend
            .import_paths(&[f.mod_file("haze.vpk", "models/haze/body.vmdl_c")])
            .expect("imported");
        backend.apply().expect("applied");
        // Not through `f.game()`: that writes the original file again.
        let file = f
            .dir
            .join("Deadlock")
            .join("game")
            .join("citadel")
            .join("gameinfo.gi");
        assert!(read(&file).contains("citadel/addons"));
        std::fs::write(&file, VANILLA).expect("the update");
        (backend, file)
    }

    fn read(file: &Path) -> String {
        std::fs::read_to_string(file).expect("gameinfo.gi")
    }

    #[test]
    fn after_a_game_update_our_lines_come_back_by_themselves() {
        let f = Fixture::new("f5-fixed");
        let game = with_game(&f);
        let (backend, file) = applied_then_updated(&f, &game);
        assert_eq!(backend.guard_gameinfo(), Some(GameinfoGuard::Fixed));
        assert!(read(&file).contains("citadel/addons"));
        assert_eq!(backend.guard_gameinfo(), None, "nothing left to do");
    }

    #[test]
    fn with_automatic_fixing_off_the_file_is_left_alone_and_the_user_is_told_once() {
        let f = Fixture::new("f5-off");
        let game = with_game(&f);
        let (backend, file) = applied_then_updated(&f, &game);
        let mut settings = backend.settings().expect("settings");
        settings.game.auto_fix_gameinfo = false;
        backend.update_settings(settings).expect("saved");

        assert_eq!(backend.guard_gameinfo(), Some(GameinfoGuard::NeedsFix));
        assert_eq!(read(&file), VANILLA);
        assert_eq!(backend.guard_gameinfo(), None, "told once");

        // "Fix now", then the next update: told again.
        backend.gameinfo_status(true).expect("fixed");
        assert_eq!(backend.guard_gameinfo(), None);
        std::fs::write(&file, VANILLA).expect("the next update");
        assert_eq!(backend.guard_gameinfo(), Some(GameinfoGuard::NeedsFix));
    }

    #[test]
    fn a_game_folder_without_our_files_is_never_touched() {
        let f = Fixture::new("f5-untouched");
        let game = with_game(&f);
        let backend = f.backend(&game);
        let file = f.game().join("game").join("citadel").join("gameinfo.gi");
        assert_eq!(backend.guard_gameinfo(), None);
        assert_eq!(read(&file), VANILLA);
    }

    #[test]
    fn nothing_is_fixed_while_the_game_runs_or_after_another_program_changed_the_file() {
        let f = Fixture::new("f5-wait");
        let game = with_game(&f);
        let (backend, file) = applied_then_updated(&f, &game);
        game.running.store(true, Ordering::Relaxed);
        assert_eq!(backend.guard_gameinfo(), None);
        assert_eq!(read(&file), VANILLA);

        game.running.store(false, Ordering::Relaxed);
        std::fs::write(&file, dmm_gameinfo()).expect("dmm");
        assert_eq!(backend.guard_gameinfo(), None);
        assert_eq!(read(&file), dmm_gameinfo());
    }

    #[test]
    fn gameinfo_changed_by_another_program_comes_with_its_differences() {
        let f = Fixture::new("gameinfo");
        let game = with_game(&f);
        let backend = f.backend(&game);
        let status = backend.gameinfo_status(false).expect("status");
        assert_eq!(status.state, GameinfoState::Vanilla);
        assert!(status.diff.is_none());
        let status = backend.gameinfo_status(true).expect("fixed");
        assert_eq!(status.state, GameinfoState::Ours);

        let file = f.game().join("game").join("citadel").join("gameinfo.gi");
        std::fs::write(&file, dmm_gameinfo()).expect("dmm");
        let status = backend.gameinfo_status(true).expect("status");
        assert_eq!(status.state, GameinfoState::Foreign);
        assert!(status.diff.expect("diff").found.iter().any(|l| l.marked));
        assert_eq!(
            status.path.as_deref(),
            Some(file.display().to_string().as_str())
        );

        let none = Fixture::new("gameinfonone");
        let missing = none
            .backend(&FakeGame::default())
            .gameinfo_status(false)
            .expect("status");
        assert_eq!(missing.state, GameinfoState::Missing);
    }

    #[test]
    fn opening_files_goes_only_to_places_the_core_knows() {
        let f = Fixture::new("shellplaces");
        let game = with_game(&f);
        let backend = f.backend(&game);
        foreign_pak(&f);
        let outcomes = backend
            .import_paths(&[f.mod_file("haze.vpk", "models/haze/body.vmdl_c")])
            .expect("imported");
        let id = outcomes[0].as_ref().expect("ok").mod_id.clone();
        let gi = f.game().join("game").join("citadel").join("gameinfo.gi");
        backend.show(&Place::Gameinfo, true).expect("notepad");
        backend.show(&Place::Gameinfo, false).expect("folder");
        backend
            .show(
                &Place::Foreign {
                    name: "pak01_dir.vpk".into(),
                },
                false,
            )
            .expect("foreign");
        backend
            .show(&Place::ModFiles { mod_id: id }, false)
            .expect("mod");
        backend.verify_game_files().expect("steam");
        let shown = game.shown.lock().expect("lock").clone();
        assert_eq!(shown[0], ShellRequest::Notepad(gi.clone()));
        assert_eq!(shown[1], ShellRequest::Reveal(gi));
        assert_eq!(
            shown[2],
            ShellRequest::Reveal(f.addons().join("pak01_dir.vpk"))
        );
        assert!(
            matches!(&shown[3], ShellRequest::Reveal(p) if p.starts_with(f.dir.join("deadloader-data")))
        );
        assert_eq!(shown[4], ShellRequest::VerifyGameFiles);
        for refused in ["../../notepad.exe", "sub/pak.vpk", "missing.vpk"] {
            assert!(
                backend
                    .show(
                        &Place::Foreign {
                            name: refused.into()
                        },
                        false
                    )
                    .is_err(),
                "{refused}"
            );
        }
        assert_eq!(game.shown.lock().expect("lock").len(), 5);
    }

    #[test]
    fn rollback_takes_the_selected_profile_out_of_its_game_folder() {
        let f = Fixture::new("rollback");
        let game = FakeGame {
            installs: vec![f.game()],
            ..FakeGame::default()
        };
        let backend = f.backend(&game);
        backend
            .import_paths(&[f.mod_file("haze.vpk", "models/haze/body.vmdl_c")])
            .expect("imported");
        backend.apply().expect("applied");
        let preview = backend.rollback_preview().expect("preview");
        assert_eq!(preview.files, 1);
        game.running.store(true, Ordering::Relaxed);
        assert_eq!(
            backend.rollback(false).expect_err("running").id,
            MessageId::E13
        );
        game.running.store(false, Ordering::Relaxed);
        let done = backend.rollback(false).expect("rolled back");
        assert_eq!(done.removed, 1);
        assert!(!f.addons().join("pak01_dir.vpk").exists());
        assert!(backend.library().expect("library").pending);
    }

    #[test]
    fn rollback_without_a_game_says_deadlock_was_not_found() {
        let f = Fixture::new("rollbacknogame");
        let backend = f.backend(&FakeGame::default());
        assert_eq!(
            backend.rollback_preview().expect_err("no game").id,
            MessageId::E2
        );
    }

    #[test]
    fn a_folder_added_by_hand_is_checked_and_listed() {
        let f = Fixture::new("addinstall");
        let backend = f.backend(&FakeGame::default());
        let root = f.game();
        let added = backend
            .add_installation(&root.join("game").join("citadel"))
            .expect("added");
        assert_eq!(added, root);
        assert_eq!(
            backend
                .settings()
                .expect("settings")
                .game
                .manual_installations,
            [root.display().to_string()]
        );
        // Adding it again doesn't list it twice; a folder without Deadlock is refused.
        backend.add_installation(&root).expect("again");
        assert_eq!(backend.installations().expect("list").len(), 1);
        assert_eq!(
            backend.add_installation(&f.dir).expect_err("no game").id,
            MessageId::E2
        );
        backend
            .remove_installation(&root.display().to_string())
            .expect("removed");
        assert!(backend.installations().expect("list").is_empty());
    }

    #[test]
    fn the_notice_records_its_answers_and_local_mode_keeps_the_update_check_off() {
        let f = Fixture::new("notice");
        let backend = f.backend(&FakeGame::default());
        let local = backend
            .acknowledge_notice(1, Lang::De, CatalogChoice::LocalMode, true)
            .expect("local");
        assert!(local.is_local_mode());
        assert!(!local.general.check_app_updates, "157");
        let notice = local.acknowledgements.notice.expect("recorded");
        assert_eq!((notice.version, notice.language), (1, Lang::De));
        let on = backend.choose_catalog(true).expect("catalog");
        assert!(!on.is_local_mode());
        assert_eq!(
            on.acknowledgements.notice.expect("kept").catalog,
            CatalogChoice::Catalog
        );
    }

    #[test]
    fn a_reset_and_an_advanced_save_reach_the_listeners() {
        let f = Fixture::new("resetlisteners");
        let backend = f.backend(&FakeGame::default());
        let seen = Arc::new(std::sync::Mutex::new(Vec::new()));
        let record = Arc::clone(&seen);
        backend.on_settings(Box::new(move |s: &Settings| {
            record.lock().expect("lock").push(s.network.retries);
        }));
        let mut settings = backend.settings().expect("settings");
        settings.network.retries = 2;
        backend.update_settings(settings).expect("saved");
        let text = backend
            .settings_text()
            .expect("text")
            .replace("\"retries\": 2", "\"retries\": 3");
        assert!(backend.save_settings_text(&text).expect("ok").is_ok());
        assert!(
            backend
                .save_settings_text("{ broken")
                .expect("answered")
                .is_err()
        );
        let (saved, after) = backend.reset_settings().expect("reset");
        assert!(saved.backup.is_some());
        assert_eq!(after.network.retries, 5);
        assert_eq!(*seen.lock().expect("lock"), [2, 3, 5]);
    }

    #[test]
    fn one_bad_file_does_not_stop_the_others() {
        let f = Fixture::new("batch");
        let backend = f.backend(&FakeGame::default());
        let text = f.dir.join("notes.txt");
        std::fs::write(&text, "not a mod").expect("txt");
        let outcomes = backend
            .import_paths(&[text, f.mod_file("haze.vpk", "models/haze/body.vmdl_c")])
            .expect("imported");
        assert_eq!(outcomes[0].as_ref().expect_err("refused").id, MessageId::E8);
        assert!(outcomes[1].is_ok());
        assert_eq!(backend.library().expect("library").mods.len(), 1);
    }

    #[test]
    fn a_file_that_could_not_be_added_is_in_the_log_with_its_cause() {
        let f = Fixture::new("batchlog");
        let backend = f.backend(&FakeGame::default());
        let lines = Arc::new(Lines::default());
        backend.log_errors_to(Arc::clone(&lines) as Arc<dyn deadloader_catalog::AppLog>);
        let text = f.dir.join("notes.txt");
        std::fs::write(&text, "not a mod").expect("txt");
        let outcomes = backend
            .import_paths(&[text, f.mod_file("haze.vpk", "models/haze/body.vmdl_c")])
            .expect("imported");
        // The message names its entry, so the screen has no need for the technical text.
        let refused = outcomes[0].as_ref().expect_err("refused");
        assert_eq!(
            refused.args.get("log_id").map(String::as_str),
            Some("app-1")
        );
        let got = lines.0.lock().expect("lines").clone();
        assert_eq!(got.len(), 1, "only the file that failed: {got:?}");
        let args = &got[0].2["args"];
        assert!(args["detail"].as_str().is_some_and(|d| !d.is_empty()));
        assert!(
            args["source"]
                .as_str()
                .is_some_and(|s| s.ends_with("notes.txt")),
            "{args}"
        );
    }

    #[test]
    fn a_text_the_editor_refused_is_in_the_log_with_its_cause() {
        use deadloader_core::session::EditRefused;
        let f = Fixture::new("refusedlog");
        let backend = f.backend(&FakeGame::default());
        let lines = Arc::new(Lines::default());
        backend.log_errors_to(Arc::clone(&lines) as Arc<dyn deadloader_catalog::AppLog>);
        backend
            .import_paths(&[f.mod_file("haze.vpk", "models/haze/body.vmdl_c")])
            .expect("imported");
        let unsafe_path = backend.manifest_text().expect("text").replacen(
            "\"library_path\": \"library/",
            "\"library_path\": \"../",
            1,
        );
        let refused = backend
            .save_manifest_text(&unsafe_path)
            .expect("answered")
            .expect_err("not a manifest");
        let EditRefused::Invalid { detail, log_id } = refused else {
            panic!("{refused:?}");
        };
        assert_eq!(log_id.as_deref(), Some("app-1"));
        // A typo while editing is shown in the editor itself: line and column, nothing to look up.
        assert!(matches!(
            backend.save_settings_text("{ broken").expect("answered"),
            Err(EditRefused::Json { .. })
        ));
        let got = lines.0.lock().expect("lines").clone();
        assert_eq!(got.len(), 1, "{got:?}");
        assert_eq!(got[0].2["file"], "manifest.json");
        assert_eq!(got[0].2["error"], detail);
    }

    #[test]
    fn what_the_start_could_not_read_is_in_the_log_and_the_notices_name_the_entry() {
        use crate::events::Notice;
        let f = Fixture::new("startlog");
        let backend = f.backend(&FakeGame::default());
        backend
            .import_paths(&[f.mod_file("haze.vpk", "models/haze/body.vmdl_c")])
            .expect("imported");
        let file = backend.library().expect("library").mods[0].files[0]
            .id
            .clone();
        drop(backend);
        let data = f.dir.join("deadloader-data");
        std::fs::write(data.join("settings.json"), "{ broken").expect("settings");
        std::fs::rename(data.join("library"), f.dir.join("moved")).expect("files gone");

        let backend = f.backend(&FakeGame::default());
        let lines = Arc::new(Lines::default());
        backend.log_errors_to(Arc::clone(&lines) as Arc<dyn deadloader_catalog::AppLog>);
        let notices = backend.take_notices();
        let got = lines.0.lock().expect("lines").clone();
        assert_eq!(got.len(), 2, "{got:?}");

        let Some(Notice::SettingsUnreadable { message }) = notices
            .iter()
            .find(|n| matches!(n, Notice::SettingsUnreadable { .. }))
        else {
            panic!("{notices:?}");
        };
        assert_eq!(
            message.args.get("log_id").map(String::as_str),
            Some("app-1")
        );
        assert_eq!(got[0].2["message"], "E23");
        assert!(got[0].2["args"]["detail"].is_string());

        // The person knows the mod and the file they added; the id is for the log.
        let Some(Notice::DamagedFiles { files, log_id }) = notices
            .iter()
            .find(|n| matches!(n, Notice::DamagedFiles { .. }))
        else {
            panic!("{notices:?}");
        };
        assert_eq!(log_id.as_deref(), Some("app-2"));
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].id, file);
        assert_eq!(files[0].mod_name, "haze");
        assert_eq!(files[0].archive_name, "haze.vpk");
        assert_eq!(got[1].2["files"][0], file.as_str());
    }

    #[test]
    fn favourites_are_kept_between_starts() {
        let f = Fixture::new("favourites");
        let backend = f.backend(&FakeGame::default());
        let haze = deadloader_core::favourites::Favourite {
            section: deadloader_core::library::Section::Mod,
            id: 655_209,
            name: "Haze V2".to_owned(),
            author: Some("Nyx".to_owned()),
            root_category: None,
            subcategory: None,
            nsfw: false,
            date_updated: None,
        };
        assert_eq!(backend.favourites().expect("none"), []);
        assert_eq!(
            backend.set_favourite(haze.clone(), true).expect("marked"),
            std::slice::from_ref(&haze)
        );
        drop(backend);
        let backend = f.backend(&FakeGame::default());
        assert_eq!(
            backend.favourites().expect("kept"),
            std::slice::from_ref(&haze)
        );
        assert!(
            backend
                .set_favourite(haze, false)
                .expect("unmarked")
                .is_empty()
        );
    }

    #[test]
    fn the_profiles_screen_sees_every_installation_and_profile() {
        let f = Fixture::new("profilesview");
        let game = FakeGame {
            installs: vec![f.game()],
            ..FakeGame::default()
        };
        let backend = f.backend(&game);
        let manual = f.dir.join("E-Deadlock");
        let mut settings = backend.settings().expect("settings");
        settings.game.manual_installations = vec![manual.display().to_string()];
        backend.update_settings(settings).expect("saved");
        backend.create_profile("Sasha").expect("created");
        backend.apply().expect("applied");

        let view = backend.profiles_view().expect("view");
        // The field names `ui/src/lib/api.ts` relies on.
        let json = serde_json::to_value(&view).expect("json");
        let mut keys: Vec<&String> = json["profiles"][0]
            .as_object()
            .expect("profile")
            .keys()
            .collect();
        keys.sort();
        assert_eq!(
            keys,
            [
                "applied",
                "game_root",
                "last_applied_unix_ms",
                "mod_ids",
                "mod_names",
                "mods",
                "name"
            ]
        );
        assert_eq!(view.selected, "Default");
        assert_eq!(
            view.installations,
            [f.game().display().to_string(), manual.display().to_string()]
        );
        let names: Vec<(&str, bool)> = view
            .profiles
            .iter()
            .map(|p| (p.name.as_str(), p.applied))
            .collect();
        assert_eq!(names, [("Default", true), ("Sasha", false)]);

        let view = backend
            .set_profile_installation("Sasha", &manual.display().to_string())
            .expect("moved");
        let sasha = view
            .profiles
            .iter()
            .find(|p| p.name == "Sasha")
            .expect("sasha");
        assert_eq!(sasha.game_root, Some(manual.display().to_string()));
        assert_eq!(
            backend
                .set_profile_installation("Sasha", r"Z:\Nowhere")
                .expect_err("not a known installation")
                .id,
            MessageId::E2
        );
    }

    /// The app log of these tests: every line it was given, ids `app-1`, `app-2`…
    #[derive(Default)]
    pub(crate) struct Lines(
        pub(crate) std::sync::Mutex<Vec<(deadloader_core::log::Level, String, serde_json::Value)>>,
    );

    impl deadloader_catalog::AppLog for Lines {
        fn write(
            &self,
            level: deadloader_core::log::Level,
            msg: &str,
            fields: serde_json::Map<String, serde_json::Value>,
        ) -> Option<String> {
            let mut lines = self.0.lock().expect("lines");
            lines.push((level, msg.to_owned(), serde_json::Value::Object(fields)));
            Some(format!("app-{}", lines.len()))
        }
    }

    #[test]
    fn a_failed_command_is_logged_and_its_message_names_the_entry() {
        use deadloader_core::log::Level;
        let f = Fixture::new("reported");
        let backend = f.backend(&FakeGame::default());
        let lines = Arc::new(Lines::default());
        // Before the log is known (start): the message goes back as it is.
        let early = backend.reported(UserMessage::new(MessageId::E13));
        assert!(!early.args.contains_key("log_id"));

        backend.log_errors_to(Arc::clone(&lines) as Arc<dyn deadloader_catalog::AppLog>);
        let refused = backend.reported(UserMessage::new(MessageId::E13).arg("profile", "Evening"));
        assert_eq!(
            refused.args.get("log_id").map(String::as_str),
            Some("app-1")
        );
        assert_eq!(
            refused.args.get("profile").map(String::as_str),
            Some("Evening")
        );
        let broken = backend.reported(UserMessage::new(MessageId::Internal).arg("detail", "boom"));
        assert_eq!(broken.args.get("log_id").map(String::as_str), Some("app-2"));
        // A message that names its own entry already (E4) isn't logged twice.
        let named = UserMessage::new(MessageId::E4).arg("log_id", "net-7");
        assert_eq!(backend.reported(named.clone()), named);

        let got = lines.0.lock().expect("lines").clone();
        assert_eq!(got.len(), 2);
        assert_eq!(
            (got[0].0, got[0].1.as_str()),
            (Level::Warn, "command failed")
        );
        assert_eq!(got[0].2["message"], "E13");
        assert_eq!(got[0].2["args"]["profile"], "Evening");
        assert_eq!(
            got[1].0,
            Level::Error,
            "an internal error is an error, a refusal a warning"
        );
    }

    #[test]
    fn an_error_of_the_ui_is_logged_with_its_stack_and_named_by_its_entry() {
        use deadloader_core::log::Level;
        let f = Fixture::new("ui-error");
        let backend = f.backend(&FakeGame::default());
        // Before the log is known (start): nothing to name.
        assert_eq!(backend.ui_error("TypeError: early", None), None);

        let lines = Arc::new(Lines::default());
        backend.log_errors_to(Arc::clone(&lines) as Arc<dyn deadloader_catalog::AppLog>);
        let id = backend.ui_error(
            "TypeError: Cannot read properties of undefined (reading 'kind')",
            Some("TypeError: …\n    at finish (Wizard.svelte:362:48)"),
        );
        assert_eq!(id.as_deref(), Some("app-1"));
        // Without a stack (something thrown that isn't an Error), and far too long texts are cut.
        let long = "x".repeat(100_000);
        assert_eq!(
            backend.ui_error(&long, Some(&long)).as_deref(),
            Some("app-2")
        );

        let got = lines.0.lock().expect("lines").clone();
        assert_eq!((got[0].0, got[0].1.as_str()), (Level::Error, "ui error"));
        assert_eq!(
            got[0].2["error"],
            "TypeError: Cannot read properties of undefined (reading 'kind')"
        );
        assert_eq!(
            got[0].2["stack"],
            "TypeError: …\n    at finish (Wizard.svelte:362:48)"
        );
        let cut = |field: &str| got[1].2[field].as_str().map(|s| s.chars().count());
        assert_eq!(
            cut("error"),
            Some(UI_ERROR_TEXT + 1),
            "cut, with an ellipsis"
        );
        assert_eq!(cut("stack"), Some(UI_ERROR_STACK + 1));
        assert!(got[1].2["error"].as_str().is_some_and(|s| s.ends_with('…')));

        backend.ui_error("thrown: 42", None);
        let got = lines.0.lock().expect("lines").clone();
        assert!(got[2].2.get("stack").is_none());
    }

    #[test]
    fn the_age_confirmation_is_saved_and_heard_by_the_listeners() {
        let f = Fixture::new("age");
        let backend = f.backend(&FakeGame::default());
        let heard = Arc::new(AtomicBool::new(false));
        let record = Arc::clone(&heard);
        backend.on_settings(Box::new(move |s: &Settings| {
            record.store(
                s.acknowledgements.age_confirmed_at.is_some(),
                Ordering::Relaxed,
            );
        }));
        let saved = backend.confirm_age().expect("saved");
        assert!(saved.acknowledgements.age_confirmed_at.is_some());
        assert!(heard.load(Ordering::Relaxed));
    }

    #[test]
    fn deleting_the_applied_profile_takes_its_mods_out_of_the_game() {
        let f = Fixture::new("deleteapplied");
        let game = FakeGame {
            installs: vec![f.game()],
            ..FakeGame::default()
        };
        let backend = f.backend(&game);
        backend
            .import_paths(&[f.mod_file("haze.vpk", "models/haze/body.vmdl_c")])
            .expect("imported");
        backend.apply().expect("applied");
        backend.create_profile("Other").expect("created");
        assert!(f.addons().join("pak01_dir.vpk").exists());

        game.running.store(true, Ordering::Relaxed);
        assert_eq!(
            backend.delete_profile("Default").expect_err("running").id,
            MessageId::E13
        );
        assert_eq!(backend.profile_names().expect("names").len(), 2);

        game.running.store(false, Ordering::Relaxed);
        backend.delete_profile("Default").expect("deleted");
        assert!(!f.addons().join("pak01_dir.vpk").exists());
        assert_eq!(backend.profile_names().expect("names"), ["Other"]);
        // The mod stays in the library.
        assert_eq!(backend.library().expect("library").mods.len(), 1);
    }

    #[test]
    fn a_profile_file_names_itself_in_the_import_result_and_its_errors() {
        let f = Fixture::new("profilefilename");
        let backend = f.backend(&FakeGame::default());
        let file = f.dir.join("night.json");
        backend
            .export_profile_to("Default", &file)
            .expect("exported");
        let imported = backend.import_profile_from(&file).expect("imported");
        assert_eq!(imported.file.as_deref(), Some("night.json"));
        assert_eq!(imported.listed, 0);
        let bad = f.dir.join("skins-backup.zip");
        std::fs::write(&bad, "PK").expect("write");
        let err = backend.import_profile_from(&bad).expect_err("refused");
        assert_eq!(err.id, MessageId::E17);
        assert_eq!(
            err.args.get("file").map(String::as_str),
            Some("skins-backup.zip")
        );
    }
}
