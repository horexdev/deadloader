//! What the app works with: deadloader's data folder opened, the library as the Library screen shows it, and the
//! user's actions on it (S4, flows F2, F3, F6). Every change is saved before the call returns; the app layer only
//! translates calls and results.
//!
//! The folder layout is ADR 0003's. The library's VPK directories are read once when the session opens and after each
//! import; variant groups and conflicts are computed from them.

use crate::addons::{AppliedFile, ForeignKind, Origin, scan};
use crate::apply::{Direction, Wanted, layout, slot_of};
use crate::engine::{Engine, EngineError, same_root};
use crate::fs::{Counted, Disk, Logged};
use crate::gamedir::{GuardOutcome, addons_path, ensure_mods_load};
use crate::import::{
    ArchiveError, Hooks, ImportError, ImportRequest, Imported, NoHooks, import, limits_from,
};
use crate::journal::{self, FileJournal, Recovery, Step};
use crate::library::{
    CameraNote, InstallationState, Manifest, ModelError, Profile, ProfileEntry, Section, Source,
    load_manifest, save_manifest,
};
use crate::log::{FileEvent, FileLog, FileOp, Outcome};
use crate::message::{Area, MessageId, ToUserMessage, UserMessage, data_file, from_io};
use crate::overlap::{FileIndex, Grouping, conflicts, group};
use crate::pending::{self, Aspect, InGame, PendingChange};
use crate::profiles::{self, ProfileError};
use crate::remove::{
    self as removal, Delete, Permanently, RemovalPlan, RemoveError, Removed, Target,
    forget_missing, sweep,
};
use crate::selection;
use crate::settings::{self, Settings, SettingsError, Warning};
use crate::updates::{self, ConfirmedUpdate, OverlapOutcome, UpdateError};
use crate::vpk::read_index;
use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

mod maintenance;
pub use maintenance::{
    Detected, EditProblem, EditRefused, EditSaved, ForeignFile, InstallSource, InstallationView,
    OtherInstallation, ProblemKind, RollbackPreview, RolledBack,
};

/// Where the session reports file operations (the files log).
pub type SharedLog = Arc<dyn FileLog + Send + Sync>;

/// What linking a mod to its GameBanana page found, per archive of the mod (F10, 171).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LinkReport {
    pub mod_id: String,
    pub archives: Vec<LinkedArchive>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LinkedArchive {
    pub archive_name: String,
    /// The library files extracted from it.
    pub files: Vec<String>,
    /// The GameBanana file it is; `None` when nothing matched (link it by hand).
    pub remote_file_id: Option<u64>,
    pub matched_by: Option<LinkMatch>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LinkMatch {
    /// The same bytes: certain.
    Md5,
    /// The same name (ignoring case, and GameBanana's `_xxxxx` suffix): likely.
    Name,
}

/// The one listed file an archive is: by md5, else by name. Several equally good ones are left to the user.
fn match_listed(
    listed: &[updates::RemoteFile],
    md5: Option<&str>,
    name: &str,
) -> Option<(u64, LinkMatch)> {
    let unique = |hits: Vec<&updates::RemoteFile>| match hits.as_slice() {
        [one] => Some(one.id),
        _ => None,
    };
    if let Some(md5) = md5 {
        let hits = listed
            .iter()
            .filter(|l| {
                l.md5
                    .as_deref()
                    .is_some_and(|m| m.eq_ignore_ascii_case(md5))
            })
            .collect();
        if let Some(id) = unique(hits) {
            return Some((id, LinkMatch::Md5));
        }
    }
    let same = |a: &str, b: &str| a.to_lowercase() == b.to_lowercase();
    let exact = listed
        .iter()
        .filter(|l| same(&l.file_name, name))
        .collect::<Vec<_>>();
    if !exact.is_empty() {
        return unique(exact).map(|id| (id, LinkMatch::Name));
    }
    let bare = updates::without_suffix(name);
    let hits = listed
        .iter()
        .filter(|l| same(&updates::without_suffix(&l.file_name), &bare))
        .collect();
    unique(hits).map(|id| (id, LinkMatch::Name))
}

/// What applying the selected profile changes in the game folder, by mod name (D13).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct ApplyPreview {
    pub turned_off: Vec<String>,
    pub turned_on: Vec<String>,
}

/// Where a file of a replaced download goes (D5).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct UpdateProposal {
    /// The old library file.
    pub old: String,
    pub proposed: Proposed,
}

impl UpdateProposal {
    /// One clear partner: applied without asking. A tie or no overlap needs the user (169).
    pub fn is_settled(&self) -> bool {
        matches!(
            self.proposed,
            Proposed::Pair { .. } | Proposed::Overlap { .. }
        )
    }

    /// The proposed new library file, when settled.
    pub fn new_file(&self) -> Option<&str> {
        match &self.proposed {
            Proposed::Pair { new } | Proposed::Overlap { new, .. } => Some(new),
            Proposed::Tie { .. } | Proposed::NoOverlap => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Proposed {
    /// The same place in the old and the new archive.
    Pair { new: String },
    /// The new file changing most of the same game files.
    Overlap {
        new: String,
        shared_paths: usize,
        identical: usize,
    },
    /// Several new files score the same: the user picks.
    Tie {
        candidates: Vec<String>,
        shared_paths: usize,
        identical: usize,
    },
    /// No new file changes any game file of the old one: the user maps it, or keeps it.
    NoOverlap,
}

/// What the download queue knows about a verified download: which GameBanana file of which mod it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Download {
    pub section: Section,
    pub mod_id: u64,
    pub file_id: u64,
    /// The file's name on GameBanana.
    pub file_name: String,
    pub mod_name: String,
    pub author: Option<String>,
    pub version: Option<String>,
}

/// Something the user should hear about after start (a toast or banner).
#[derive(Debug)]
pub enum Notice {
    /// Settings were corrected while loading (unknown fields, values out of range).
    SettingsCorrected(Vec<Warning>),
    /// `settings.json` could not be read: defaults are used and the file is left as it is (E23).
    SettingsUnreadable(UserMessage),
    /// An interrupted change to the game folder was finished or undone (N5).
    Recovered(Recovery),
    /// Library files nothing referred to were deleted (left by a crash or a failed delete).
    Swept(usize),
    /// Profile files that could not be read; they are left as they are.
    BrokenProfiles(Vec<String>),
    /// Library files that are missing or no longer readable VPKs (E14).
    DamagedFiles(Vec<DamagedFile>),
}

/// A library file that is missing or no longer readable: its id for the log, and the names the user knows it by.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DamagedFile {
    pub id: String,
    pub mod_name: String,
    /// The download or imported file it came from.
    pub archive_name: String,
}

#[derive(Debug)]
pub struct Opened {
    pub session: Session,
    pub notices: Vec<Notice>,
}

#[derive(Debug)]
pub enum SessionError {
    /// `manifest.json` can't be read; the start stops rather than risk losing the library (E23).
    Manifest(ModelError),
    Settings(SettingsError),
    Profile(ProfileError),
    Engine(EngineError),
    Import(ImportError),
    Remove(RemoveError),
    UnknownMod(String),
    UnknownFile(String),
    Update(UpdateError),
    /// Linking files to GameBanana needs a mod linked to a GameBanana page first.
    NotLinked(String),
    /// A mod name can't be empty.
    EmptyName,
    /// The game folder has no `gameinfo.gi` (moved, uninstalled, or its drive is gone): nothing is written there (E2).
    GameNotFound(PathBuf),
    /// Only a self-contained `pakNN_dir.vpk` of another tool can be taken under management (D11).
    NotTakeable(String),
    /// The name is not a foreign item of the game's mod folder (F9).
    NotForeign(String),
    Io(io::Error),
    /// `favourites.json` can't be read or written; it is left as it is (E23).
    Favourites(ModelError),
    /// The camera of a library file could not be repaired (E26).
    Camera(crate::camera::RepairError),
    /// The file is not one whose camera can be repaired: it has no old camera, or a newer version replaced it.
    NotRepairable(String),
    /// The file is not a camera repair that can be taken back.
    NotARepair(String),
}

impl std::fmt::Display for SessionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Manifest(e) => write!(f, "manifest.json: {e}"),
            Self::Settings(e) => write!(f, "settings.json: {e}"),
            Self::Profile(e) => write!(f, "{e}"),
            Self::Engine(e) => write!(f, "{e}"),
            Self::Import(e) => write!(f, "{e}"),
            Self::Remove(e) => write!(f, "{e}"),
            Self::UnknownMod(id) => write!(f, "the mod \"{id}\" is not in the library"),
            Self::UnknownFile(id) => write!(f, "the file \"{id}\" is not in the library"),
            Self::Update(e) => write!(f, "{e}"),
            Self::NotLinked(id) => write!(f, "the mod \"{id}\" is not linked to a GameBanana page"),
            Self::EmptyName => f.write_str("a mod name can't be empty"),
            Self::Camera(e) => write!(f, "{e}"),
            Self::NotRepairable(id) => write!(f, "the file \"{id}\" has no old camera to repair"),
            Self::NotARepair(id) => write!(f, "the file \"{id}\" is not a camera repair in use"),
            Self::GameNotFound(root) => {
                write!(f, "no Deadlock installation in {}", root.display())
            }
            Self::NotForeign(name) => {
                write!(f, "{name} is not a foreign item of the game's mod folder")
            }
            Self::NotTakeable(name) => {
                write!(
                    f,
                    "{name} is not a mod file deadloader can take under management"
                )
            }
            Self::Io(e) => write!(f, "{e}"),
            Self::Favourites(e) => write!(f, "{}: {e}", crate::favourites::FILE_NAME),
        }
    }
}

impl std::error::Error for SessionError {}

impl ToUserMessage for SessionError {
    fn user_message(&self) -> UserMessage {
        match self {
            Self::Manifest(e) => data_file(e, "manifest.json"),
            Self::Settings(e) => e.user_message(),
            Self::Profile(e) => e.user_message(),
            Self::Engine(e) => e.user_message(),
            Self::Import(e) => e.user_message(),
            Self::Remove(e) => e.user_message(),
            Self::Io(e) => from_io(e, Area::Data),
            Self::Favourites(e) => data_file(e, crate::favourites::FILE_NAME),
            Self::GameNotFound(root) => UserMessage::new(MessageId::E2)
                .arg("path", root.display())
                .arg("detail", self),
            Self::Update(e) => e.user_message(),
            Self::Camera(e) => e.user_message(),
            Self::UnknownMod(_)
            | Self::UnknownFile(_)
            | Self::NotLinked(_)
            | Self::EmptyName
            | Self::NotTakeable(_)
            | Self::NotRepairable(_)
            | Self::NotARepair(_)
            | Self::NotForeign(_) => UserMessage::new(MessageId::Internal).arg("detail", self),
        }
    }
}

impl From<ProfileError> for SessionError {
    fn from(e: ProfileError) -> Self {
        Self::Profile(e)
    }
}

impl From<ModelError> for SessionError {
    fn from(e: ModelError) -> Self {
        Self::Profile(ProfileError::Model(e))
    }
}

impl From<io::Error> for SessionError {
    fn from(e: io::Error) -> Self {
        Self::Io(e)
    }
}

/// The Library screen's content for the selected profile (S4).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LibraryView {
    pub selected_profile: String,
    /// The profile last applied to the game folder this profile uses, if any.
    pub applied_profile: Option<String>,
    /// The selected profile differs from what is in that game folder.
    pub pending: bool,
    /// How many pending changes S9 lists: 1 for a profile switch, else one per mod and aspect (the sidebar's count).
    pub pending_count: usize,
    /// The profile's mods in priority order (first wins), then library mods it doesn't use, switched off.
    pub mods: Vec<ModView>,
    pub conflicts: Vec<ConflictView>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ModView {
    pub id: String,
    pub name: String,
    pub author: Option<String>,
    pub source: Source,
    pub enabled: bool,
    pub files: Vec<FileView>,
    /// Files that replace each other; one of each group is active, or several the user switched on.
    pub variant_groups: Vec<VariantGroupView>,
    /// Files used together (parts / add-ons) and whether each is on.
    pub add_ons: Vec<(String, bool)>,
    pub bytes: u64,
    /// Some change of this mod waits to be applied (S4's "Pending" badge).
    pub pending: bool,
    /// Files of this mod are in the game folder now (`None`: none are).
    pub in_game: Option<InGameView>,
}

/// How a mod's files are in the game folder: hard links take no extra space; copies do (124).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct InGameView {
    pub copied: bool,
    /// The size of its files there; extra disk space when `copied`.
    pub bytes: u64,
}

/// The pending-changes panel (S9).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PendingView {
    /// The selected profile isn't the one in its game folder: it waits for Apply or Play (138), shown as one change.
    pub switch: Option<ProfileSwitch>,
    /// Edits of the applied profile not in the game yet (while it runs, or after a failed apply).
    pub changes: Vec<PendingChange>,
    /// What applying does to the game folder.
    pub folder: FolderSummary,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ProfileSwitch {
    /// The profile in the game folder now; `None` when deadloader never applied one there.
    pub from: Option<String>,
    pub to: String,
    pub turned_on: usize,
    pub turned_off: usize,
}

/// Applying's effect on the game's `addons` folder, in files.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct FolderSummary {
    pub added: usize,
    pub removed: usize,
    /// Files that stay but move to another `pakNN` slot.
    pub renumbered: usize,
    pub addons: Option<String>,
    /// Each of those files ("Show the file list"): added in slot order, then removed, then renumbered.
    pub files: Vec<FolderFile>,
}

/// One of our files in the game's `addons` folder that applying adds, removes or moves to another `pakNN` slot.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FolderFile {
    pub kind: FolderChange,
    /// The library file.
    pub file: String,
    /// The library mod it belongs to; `None` if the library no longer has it.
    pub mod_id: Option<String>,
    pub name: Option<String>,
    /// Its slot now (`None`: added) and after applying (`None`: removed).
    pub from_slot: Option<u8>,
    pub to_slot: Option<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FolderChange {
    Added,
    Removed,
    Renumbered,
}

/// An item of the game's `addons` folder deadloader didn't put there (decision 16, F9).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ForeignView {
    pub name: String,
    pub kind: ForeignKind,
    pub slot: Option<u8>,
    /// A folder: everything in it.
    pub bytes: u64,
    /// A folder: how many files it holds, at every level (counted up to a limit).
    pub files: Option<u64>,
    pub modified_unix_ms: Option<i64>,
    pub origin: Option<Origin>,
    /// What a readable mod file contains.
    pub vpk: Option<VpkSummary>,
    /// D11 can take it: a self-contained `pakNN_dir.vpk`.
    pub takeable: bool,
    /// The user chose to leave it as it is.
    pub left: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct VpkSummary {
    pub entries: usize,
    /// The hero folder most of its files are in (the game's internal name), when there is one.
    pub hero: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FileView {
    pub id: String,
    /// The GameBanana file it was downloaded as (or linked to); the mod page tells installed files by it.
    pub remote_file_id: Option<u64>,
    pub archive_name: String,
    pub inner_path: String,
    pub version: Option<String>,
    pub len: u64,
    /// Missing from the library or no longer readable (E14).
    pub damaged: bool,
    /// The newest library file that replaced this one through confirmed updates; the UI hints at it when this old
    /// version is the active one (170).
    pub newer_in_library: Option<String>,
    /// What the camera check found (ADR 0010); `None` until the file has been looked at.
    pub camera: Option<crate::library::CameraState>,
    /// A copy deadloader made by repairing the camera of this other file of the mod.
    pub repaired_from: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct VariantGroupView {
    pub files: Vec<String>,
    /// The files that are on; the first one wins what they share.
    pub active: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ConflictView {
    pub winner_mod: String,
    pub winner_file: String,
    pub loser_mod: String,
    pub loser_file: String,
    pub paths: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ImportOutcome {
    pub mod_id: String,
    pub new_files: Vec<String>,
    /// Variant groups the user must pick from (D4); empty means the mod was enabled at once.
    pub choices: Vec<Vec<String>>,
    /// Archive entries that are not mod files (shown in the task details).
    pub skipped: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ProfileImported {
    pub name: String,
    /// Mods and files this library doesn't have (D9).
    pub missing: Vec<profiles::Missing>,
    /// How many mods the file lists.
    pub listed: usize,
    /// The file it came from (its name only), when it was read from one.
    pub file: Option<String>,
}

/// A profile as the Profiles screen lists it (S5).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ProfileOverview {
    pub name: String,
    /// The game folder it goes into: its own, else the one it is applied to; `None` until one is chosen or applied.
    pub game_root: Option<String>,
    /// Enabled mods (that the library has).
    pub mods: usize,
    /// Their ids, in priority order.
    pub mod_ids: Vec<String>,
    /// Their names, in the same order.
    pub mod_names: Vec<String>,
    /// Its files are in its game folder now ("applied" is per installation, 153).
    pub applied: bool,
    pub last_applied_unix_ms: Option<u64>,
}

#[derive(Debug)]
pub struct Applied {
    pub changed: bool,
    pub gameinfo: GuardOutcome,
    pub recovered: Recovery,
    pub foreign: usize,
}

pub struct Session {
    data_dir: PathBuf,
    log: SharedLog,
    manifest: Manifest,
    profiles: Vec<Profile>,
    settings: Settings,
    /// `settings.json` was unreadable: never overwrite the user's file.
    settings_locked: bool,
    selected: String,
    indexes: HashMap<String, FileIndex>,
    damaged: HashSet<String>,
    direction: Direction,
}

impl std::fmt::Debug for Session {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Session")
            .field("data_dir", &self.data_dir)
            .field("selected", &self.selected)
            .field("mods", &self.manifest.mods.len())
            .finish_non_exhaustive()
    }
}

/// Deletes through `inner` (permanently or to the recycle bin) and reports each deletion.
struct LoggedDelete<'a> {
    inner: &'a dyn Delete,
    log: &'a (dyn FileLog + Send + Sync),
}

impl Delete for LoggedDelete<'_> {
    fn delete(&self, path: &Path) -> io::Result<()> {
        let result = self.inner.delete(path);
        let mut event = FileEvent {
            src: Some(path.display().to_string()),
            ..FileEvent::new(FileOp::Delete)
        };
        if let Err(e) = &result {
            event.result = Outcome::Failed;
            event.error = Some(e.to_string());
        }
        self.log.record("library file deleted", &event);
        result
    }
}

/// What [`Session::repair_camera`] did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CameraRepair {
    pub mod_id: String,
    pub original: String,
    /// The new library file.
    pub repaired: String,
    /// The hero models that were converted, by their path in the VPK.
    pub models: Vec<String>,
    pub points: usize,
    /// Whether the game's own models were at hand to compare with.
    pub with_game: bool,
    /// How many of the points took their rotation from the game's model.
    pub aligned: usize,
    /// The size of the new file: what the repair costs on disk.
    pub bytes: u64,
}

/// No answer yet, or an answer of an earlier revision of the check.
fn camera_is_due(note: Option<CameraNote>) -> bool {
    note.is_none_or(|n| n.rev < crate::camera::REVISION)
}

impl Session {
    pub fn open(data_dir: &Path, log: SharedLog) -> Result<Opened, SessionError> {
        std::fs::create_dir_all(data_dir)?;
        let mut notices = Vec::new();
        let (settings, settings_locked) = match settings::load(&data_dir.join("settings.json")) {
            Ok(loaded) => {
                if !loaded.warnings.is_empty() {
                    notices.push(Notice::SettingsCorrected(loaded.warnings));
                }
                (loaded.settings, false)
            }
            Err(e) => {
                notices.push(Notice::SettingsUnreadable(e.user_message()));
                (Settings::default(), true)
            }
        };
        let mut manifest =
            load_manifest(&data_dir.join("manifest.json")).map_err(SessionError::Manifest)?;

        let direction = Direction::default();
        let journal = FileJournal::new(data_dir.join("journal.jsonl"));
        // Whatever recovery does to the game folder finishes a change a crash cut off (186).
        let change = crate::log::InChange {
            log: &*log,
            txn: unique_number(),
            change: crate::log::Change::Recovered,
        };
        let fs = Logged {
            fs: &Disk,
            log: &change,
        };
        let engine = Engine {
            fs: &fs,
            journal: &journal,
            data_dir,
            direction,
        };
        let manifest_path = data_dir.join("manifest.json");
        let recovered = engine
            .recover(&mut manifest, |m| save_io(&manifest_path, m))
            .map_err(SessionError::Engine)?;
        if recovered != Recovery::Clean {
            notices.push(Notice::Recovered(recovered));
        }

        let profiles_dir = data_dir.join("profiles");
        profiles::ensure_default(&profiles_dir)?;
        let listed = profiles::list(&profiles_dir)?;
        if !listed.broken.is_empty() {
            notices.push(Notice::BrokenProfiles(
                listed.broken.into_iter().map(|(name, _)| name).collect(),
            ));
        }
        // "Profile at start" names one profile for every start; it is selected, never applied by itself.
        let at_start = match &settings.general.startup_profile {
            settings::StartupProfile::Named(name) => Some(name.clone()),
            settings::StartupProfile::LastSelected => None,
        };
        let exists = |name: &String| listed.profiles.iter().any(|p| &p.name == name);
        let selected = at_start
            .filter(exists)
            .or_else(|| settings.ui.last_selected_profile.clone().filter(exists))
            .or_else(|| {
                listed
                    .profiles
                    .iter()
                    .find(|p| p.name == profiles::DEFAULT_NAME)
                    .or(listed.profiles.first())
                    .map(|p| p.name.clone())
            })
            .unwrap_or_else(|| profiles::DEFAULT_NAME.to_owned());

        let swept = sweep(
            data_dir,
            &manifest,
            &LoggedDelete {
                inner: &Permanently,
                log: &*log,
            },
        )?;
        if !swept.is_empty() {
            notices.push(Notice::Swept(swept.len()));
        }

        let mut session = Session {
            data_dir: data_dir.to_path_buf(),
            log,
            manifest,
            profiles: listed.profiles,
            settings,
            settings_locked,
            selected,
            indexes: HashMap::new(),
            damaged: HashSet::new(),
            direction,
        };
        let ids: Vec<String> = session
            .manifest
            .mods
            .iter()
            .flat_map(|m| &m.files)
            .map(|f| f.id.clone())
            .collect();
        session.index(&ids);
        if !session.damaged.is_empty() {
            let damaged = session
                .manifest
                .mods
                .iter()
                .flat_map(|m| m.files.iter().map(move |f| (m, f)))
                .filter(|(_, f)| session.damaged.contains(&f.id))
                .map(|(m, f)| DamagedFile {
                    id: f.id.clone(),
                    mod_name: m.name.clone(),
                    archive_name: f.archive_name.clone(),
                })
                .collect();
            notices.push(Notice::DamagedFiles(damaged));
        }
        Ok(Opened { session, notices })
    }

    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    pub fn manifest(&self) -> &Manifest {
        &self.manifest
    }

    pub fn selected_profile(&self) -> &str {
        &self.selected
    }

    pub fn profile_names(&self) -> Vec<String> {
        self.profiles.iter().map(|p| p.name.clone()).collect()
    }

    /// The game folder the selected profile uses: its own (set when it was applied), else the one it was last
    /// applied to. `None` until the user picks or applies one.
    /// The game folders that hold files we placed (F5 looks only at these).
    pub fn roots_with_our_files(&self) -> Vec<PathBuf> {
        self.manifest
            .installations
            .iter()
            .filter(|i| !i.applied.is_empty())
            .filter_map(|i| local_root(&i.game_root))
            .collect()
    }

    pub fn game_root(&self) -> Option<PathBuf> {
        self.profile()
            .and_then(|p| p.game_root.clone())
            .or_else(|| self.installation().map(|i| i.game_root.clone()))
            .and_then(|root| local_root(&root))
    }

    pub fn library(&self) -> LibraryView {
        let profile = self.profile();
        let mut mods = Vec::new();
        let mut shown = HashSet::new();
        let empty = Vec::new();
        for entry in profile.map(|p| &p.entries).unwrap_or(&empty) {
            if let Some(view) = self.mod_view(&entry.mod_id, Some(entry)) {
                shown.insert(entry.mod_id.clone());
                mods.push(view);
            }
        }
        for m in &self.manifest.mods {
            if !shown.contains(&m.id)
                && let Some(view) = self.mod_view(&m.id, None)
            {
                mods.push(view);
            }
        }
        let wanted = self.wanted_files();
        let owner: HashMap<&str, &str> = self
            .manifest
            .mods
            .iter()
            .flat_map(|m| m.files.iter().map(move |f| (f.id.as_str(), m.id.as_str())))
            .collect();
        let ordered: Vec<FileIndex> = wanted
            .iter()
            .filter_map(|id| self.indexes.get(id).cloned())
            .collect();
        let conflicts = conflicts(&ordered)
            .into_iter()
            .filter_map(|c| {
                let (wm, lm) = (owner.get(c.winner.as_str())?, owner.get(c.loser.as_str())?);
                (wm != lm).then(|| ConflictView {
                    winner_mod: (*wm).to_owned(),
                    winner_file: c.winner,
                    loser_mod: (*lm).to_owned(),
                    loser_file: c.loser,
                    paths: c.paths,
                })
            })
            .collect();
        let installation = self.installation();
        // A profile without a game folder of its own goes to the first one (as Apply does with Steam's first).
        let target = installation.or_else(|| {
            self.profile()
                .filter(|p| p.game_root.is_none())
                .and_then(|_| self.manifest.installations.first())
        });
        let (switch, changes) = self.pending_parts(target);
        for m in &mut mods {
            m.pending = changes.iter().any(|c| c.mod_id == m.id);
        }
        LibraryView {
            selected_profile: self.selected.clone(),
            applied_profile: installation.and_then(|i| i.applied_profile.clone()),
            pending: self.pending(&wanted),
            pending_count: if switch.is_some() { 1 } else { changes.len() },
            mods,
            conflicts,
        }
    }

    /// Imports a `.vpk` / `.zip` / `.7z` / `.rar` from disk as a new local mod (decision 134) and enables it on top
    /// of the selected profile, unless the user has to pick variants first (then call [`Session::choose`]).
    pub fn import_file(&mut self, path: &Path, name: &str) -> Result<ImportOutcome, SessionError> {
        let mod_id = self.free_local_id();
        let req = ImportRequest {
            source: path.to_path_buf(),
            mod_id,
            name: name.to_owned(),
            mod_source: Source::Local {
                imported_from: Some(path.display().to_string()),
            },
            version: None,
            remote_file_id: None,
            archive_name: None,
        };
        self.import_request(&req, None, true, &NoHooks)
    }

    /// A verified download from the catalog (F2): its files join the library mod of that GameBanana mod, a new one
    /// the first time (144), with the GameBanana file id and name for update detection (164). Then as
    /// [`Session::import_file`]: enabled on top (136), unless the user has to pick variants first.
    pub fn import_download(
        &mut self,
        path: &Path,
        download: &Download,
    ) -> Result<ImportOutcome, SessionError> {
        self.import_download_with(path, download, &NoHooks)
    }

    /// [`Session::import_download`] that stops when `hooks` says it was cancelled, until the files go into the
    /// library; nothing of it is in the library then (`ArchiveError::Cancelled`).
    pub fn import_download_with(
        &mut self,
        path: &Path,
        download: &Download,
        hooks: &dyn Hooks,
    ) -> Result<ImportOutcome, SessionError> {
        let req = self.download_request(path, download);
        self.import_request(&req, download.author.as_deref(), true, hooks)
    }

    /// A downloaded update (D5): its files join the mod but nothing is enabled; [`Session::propose_update`] and
    /// [`Session::apply_update`] put them where the old files were. Returns the new library file ids.
    pub fn import_update_file(
        &mut self,
        path: &Path,
        download: &Download,
    ) -> Result<ImportOutcome, SessionError> {
        self.import_update_file_with(path, download, &NoHooks)
    }

    /// [`Session::import_update_file`] that can be cancelled like [`Session::import_download_with`].
    pub fn import_update_file_with(
        &mut self,
        path: &Path,
        download: &Download,
        hooks: &dyn Hooks,
    ) -> Result<ImportOutcome, SessionError> {
        let req = self.download_request(path, download);
        self.import_request(&req, download.author.as_deref(), false, hooks)
    }

    /// The library mod of a GameBanana mod: one linked to it already (a local mod linked in F10), else `gb-<id>`.
    fn download_request(&self, path: &Path, download: &Download) -> ImportRequest {
        let source = Source::GameBanana {
            section: download.section,
            mod_id: download.mod_id,
        };
        let mod_id = self
            .manifest
            .mods
            .iter()
            .find(|m| m.source == source)
            .map(|m| m.id.clone())
            .unwrap_or_else(|| match download.section {
                Section::Mod => format!("gb-{}", download.mod_id),
                Section::Sound => format!("gb-sound-{}", download.mod_id),
            });
        ImportRequest {
            source: path.to_path_buf(),
            mod_id,
            name: download.mod_name.clone(),
            mod_source: Source::GameBanana {
                section: download.section,
                mod_id: download.mod_id,
            },
            version: download.version.clone(),
            remote_file_id: Some(download.file_id),
            archive_name: Some(download.file_name.clone()),
        }
    }

    /// Which new library file holds the newer version of each file of the replaced GameBanana file (step 2 of
    /// decision 164): by place in the archive first, then by the game files they change. Only a settled proposal
    /// for every file may be applied without asking (169).
    pub fn propose_update(
        &self,
        mod_id: &str,
        replaced_remote_id: u64,
        new_files: &[String],
    ) -> Result<Vec<UpdateProposal>, SessionError> {
        let m = self
            .manifest
            .mods
            .iter()
            .find(|m| m.id == mod_id)
            .ok_or_else(|| SessionError::UnknownMod(mod_id.to_owned()))?;
        let old: Vec<&crate::library::ModFile> = m
            .files
            .iter()
            .filter(|f| {
                f.remote_file_id == Some(replaced_remote_id)
                    && !matches!(f.successor, Some(crate::library::Successor::File(_)))
            })
            .collect();
        let mut new: Vec<&crate::library::ModFile> = Vec::new();
        for id in new_files {
            new.push(
                m.files
                    .iter()
                    .find(|f| &f.id == id)
                    .ok_or_else(|| SessionError::UnknownFile(id.clone()))?,
            );
        }
        let pairing = updates::pair_within_archive(&old, &new);
        let mut proposals: Vec<UpdateProposal> = pairing
            .pairs
            .into_iter()
            .map(|p| UpdateProposal {
                old: p.old,
                proposed: Proposed::Pair { new: p.new },
            })
            .collect();
        let index_of = |id: &String| {
            self.indexes.get(id).cloned().unwrap_or(FileIndex {
                id: id.clone(),
                entries: Vec::new(),
            })
        };
        let old_left: Vec<FileIndex> = pairing.old_left.iter().map(index_of).collect();
        let new_left: Vec<FileIndex> = pairing.new_left.iter().map(index_of).collect();
        proposals.extend(
            updates::match_by_overlap(&old_left, &new_left)
                .into_iter()
                .map(|m| UpdateProposal {
                    old: m.old,
                    proposed: match m.outcome {
                        OverlapOutcome::Match {
                            new,
                            shared_paths,
                            identical,
                        } => Proposed::Overlap {
                            new,
                            shared_paths,
                            identical,
                        },
                        OverlapOutcome::Tie {
                            candidates,
                            shared_paths,
                            identical,
                        } => Proposed::Tie {
                            candidates,
                            shared_paths,
                            identical,
                        },
                        OverlapOutcome::NoOverlap => Proposed::NoOverlap,
                    },
                }),
        );
        Ok(proposals)
    }

    /// A confirmed update (39): the old files stay (22) and point at their successors, and the new files are active
    /// wherever the old ones were (137). The manifest and the changed profiles are saved; nothing changes on error.
    pub fn apply_update(&mut self, update: &ConfirmedUpdate) -> Result<(), SessionError> {
        let mut manifest = self.manifest.clone();
        let mut profiles = self.profiles.clone();
        let changed = updates::apply_update(&mut manifest, &mut profiles, update)
            .map_err(SessionError::Update)?;
        // The profiles first: when a save fails half-way, the old files don't look updated yet, so the update can be
        // done again, also after a restart.
        for &i in &changed {
            profiles::save(&self.profiles_dir(), &profiles[i])?;
        }
        save_manifest(&self.manifest_path(), &manifest)?;
        self.manifest = manifest;
        self.profiles = profiles;
        let added: Vec<String> = update.added.iter().map(|f| f.id.clone()).collect();
        self.index(&added);
        Ok(())
    }

    /// The files of `req` in the library and its manifest, or on error nothing new in either.
    fn add_to_library(
        &mut self,
        req: &ImportRequest,
        author: Option<&str>,
        hooks: &dyn Hooks,
    ) -> Result<Imported, SessionError> {
        let mut updated = self.manifest.clone();
        let imported = import(
            &self.data_dir,
            &mut updated,
            req,
            // The limits the user set (127), not the defaults.
            &limits_from(&self.settings.downloads),
            hooks,
        )
        .map_err(SessionError::Import)?;
        if let Some(author) = author
            && let Some(m) = updated.mods.iter_mut().find(|m| m.id == req.mod_id)
            && m.author.is_none()
        {
            m.author = Some(author.to_owned());
        }
        if let Err(e) = save_manifest(&self.manifest_path(), &updated) {
            let deleter = LoggedDelete {
                inner: &Permanently,
                log: &*self.log,
            };
            // What can't be deleted now is swept at the next start.
            for id in &imported.added {
                if let Some((_, f)) = updated.file(id) {
                    let path = library_path(&self.data_dir, &f.library_path);
                    let _ = deleter.delete(&path);
                    for folder in path.ancestors().skip(1).take(2) {
                        let _ = std::fs::remove_dir(folder);
                    }
                }
            }
            return Err(e.into());
        }
        self.manifest = updated;
        Ok(imported)
    }

    fn import_request(
        &mut self,
        req: &ImportRequest,
        author: Option<&str>,
        install: bool,
        hooks: &dyn Hooks,
    ) -> Result<ImportOutcome, SessionError> {
        let path = &req.source;
        let mod_id = req.mod_id.clone();
        let imported = match self.add_to_library(req, author, hooks) {
            // Not every step on the way asks. Nothing of it is in the library, so what failed doesn't matter any more
            // to a user who cancelled. From here on nobody asks: it is in the library.
            Err(_) if hooks.cancelled() => {
                return Err(SessionError::Import(ImportError::Archive(
                    ArchiveError::Cancelled,
                )));
            }
            other => other?,
        };
        for path in &imported.repeated {
            let event = FileEvent {
                src: Some(path.display().to_string()),
                ..FileEvent::new(FileOp::Delete)
            };
            self.log
                .record("unpacked copy deleted: the library has the file", &event);
        }
        for id in &imported.added {
            if let Some((_, f)) = self.manifest.file(id) {
                let event = FileEvent {
                    src: Some(format!("{} | {}", path.display(), f.inner_path)),
                    dst: Some(
                        library_path(&self.data_dir, &f.library_path)
                            .display()
                            .to_string(),
                    ),
                    bytes: Some(f.len),
                    sha256: Some(f.sha256),
                    ..FileEvent::new(FileOp::Copy)
                };
                self.log.record("imported into the library", &event);
            }
        }
        self.index(&imported.new_files);
        if !install {
            return Ok(ImportOutcome {
                mod_id,
                new_files: imported.new_files,
                choices: Vec::new(),
                skipped: imported.skipped,
            });
        }
        let choices = selection::choices_needed(&imported.grouping, &imported.new_files);
        if choices.is_empty() {
            let grouping = imported.grouping.clone();
            let new_files = imported.new_files.clone();
            self.edit_profile(|p| selection::install(p, &mod_id, &grouping, &new_files))?;
        }
        Ok(ImportOutcome {
            mod_id,
            new_files: imported.new_files,
            choices,
            skipped: imported.skipped,
        })
    }

    /// F10 + 171: a mod imported from disk is linked to its GameBanana page. Each of its archives is matched to a
    /// listed file by md5, else by name (ignoring case and GameBanana's `_xxxxx` suffix); a matched archive's files get
    /// that file's id, so the update check can follow them. What nothing matches stays unlinked ([`Session::link_files`]).
    pub fn link_mod(
        &mut self,
        mod_id: &str,
        section: Section,
        gamebanana_id: u64,
        listed: &[updates::RemoteFile],
    ) -> Result<LinkReport, SessionError> {
        let mut updated = self.manifest.clone();
        let m = updated
            .mods
            .iter_mut()
            .find(|m| m.id == mod_id)
            .ok_or_else(|| SessionError::UnknownMod(mod_id.to_owned()))?;
        m.source = Source::GameBanana {
            section,
            mod_id: gamebanana_id,
        };
        let mut archives: Vec<LinkedArchive> = Vec::new();
        let mut md5s: Vec<Option<String>> = Vec::new();
        for f in &m.files {
            let key = (f.archive_md5.clone(), f.archive_name.clone());
            match archives
                .iter_mut()
                .zip(&md5s)
                .find(|(a, md5)| (*md5).clone() == key.0 && a.archive_name == key.1)
            {
                Some((a, _)) => a.files.push(f.id.clone()),
                None => {
                    archives.push(LinkedArchive {
                        archive_name: f.archive_name.clone(),
                        files: vec![f.id.clone()],
                        remote_file_id: None,
                        matched_by: None,
                    });
                    md5s.push(key.0);
                }
            }
        }
        for (archive, md5) in archives.iter_mut().zip(&md5s) {
            let found = match_listed(listed, md5.as_deref(), &archive.archive_name);
            if let Some((id, by)) = found {
                archive.remote_file_id = Some(id);
                archive.matched_by = Some(by);
                for f in m.files.iter_mut().filter(|f| archive.files.contains(&f.id)) {
                    f.remote_file_id = Some(id);
                }
            }
        }
        save_manifest(&self.manifest_path(), &updated)?;
        self.manifest = updated;
        Ok(LinkReport {
            mod_id: mod_id.to_owned(),
            archives,
        })
    }

    /// "Link" by hand (171): these files of a linked mod came from GameBanana file `remote_file_id` (`None` unlinks).
    pub fn link_files(
        &mut self,
        mod_id: &str,
        files: &[String],
        remote_file_id: Option<u64>,
    ) -> Result<(), SessionError> {
        let mut updated = self.manifest.clone();
        let m = updated
            .mods
            .iter_mut()
            .find(|m| m.id == mod_id)
            .ok_or_else(|| SessionError::UnknownMod(mod_id.to_owned()))?;
        if !matches!(m.source, Source::GameBanana { .. }) {
            return Err(SessionError::NotLinked(mod_id.to_owned()));
        }
        for id in files {
            let f = m
                .files
                .iter_mut()
                .find(|f| &f.id == id)
                .ok_or_else(|| SessionError::UnknownFile(id.clone()))?;
            f.remote_file_id = remote_file_id;
        }
        save_manifest(&self.manifest_path(), &updated)?;
        self.manifest = updated;
        Ok(())
    }

    /// F10: the name a mod is shown under.
    pub fn rename_mod(&mut self, mod_id: &str, name: &str) -> Result<(), SessionError> {
        let name = name.trim();
        if name.is_empty() {
            return Err(SessionError::EmptyName);
        }
        let mut updated = self.manifest.clone();
        let m = updated
            .mods
            .iter_mut()
            .find(|m| m.id == mod_id)
            .ok_or_else(|| SessionError::UnknownMod(mod_id.to_owned()))?;
        m.name = name.to_owned();
        save_manifest(&self.manifest_path(), &updated)?;
        self.manifest = updated;
        Ok(())
    }

    /// Library files the camera check ([`crate::camera`]) has not looked at, or looked at in an earlier revision:
    /// their ids and where they are on disk.
    pub fn camera_unchecked(&self) -> Vec<(String, PathBuf)> {
        self.manifest
            .mods
            .iter()
            .flat_map(|m| &m.files)
            .filter(|f| camera_is_due(f.camera))
            .map(|f| (f.id.clone(), library_path(&self.data_dir, &f.library_path)))
            .collect()
    }

    /// Stores what the camera check found. Ids that are no longer in the library are skipped; the manifest is
    /// written once, and only if something changed. Returns how many files got a note.
    pub fn record_camera(&mut self, notes: &[(String, CameraNote)]) -> Result<usize, SessionError> {
        let mut updated = self.manifest.clone();
        let mut recorded = 0;
        for file in updated.mods.iter_mut().flat_map(|m| &mut m.files) {
            let found = notes.iter().find(|(id, _)| *id == file.id);
            if let Some((_, note)) = found
                && file.camera != Some(*note)
            {
                file.camera = Some(*note);
                recorded += 1;
            }
        }
        if recorded > 0 {
            save_manifest(&self.manifest_path(), &updated)?;
            self.manifest = updated;
        }
        Ok(recorded)
    }

    /// Repairs the camera of a library file whose hero body was built before the game update of 2026-10-16
    /// (ADR 0010). The file itself is never changed: a repaired copy joins the mod as its newer version, exactly
    /// like an update, so every profile that used the original uses the copy and the original stays in the library.
    ///
    /// With the game installed (the selected profile's folder, else `fallback_root`), the game's own models are the
    /// reference for points that were never in the old frame; without it everything is converted as it is.
    pub fn repair_camera(
        &mut self,
        file_id: &str,
        fallback_root: Option<&Path>,
    ) -> Result<CameraRepair, SessionError> {
        use crate::library::{CameraState, Successor};
        let (m, original) = self
            .manifest
            .file(file_id)
            .ok_or_else(|| SessionError::UnknownFile(file_id.to_owned()))?;
        let old_camera = original.camera.is_some_and(|n| n.state == CameraState::Old);
        if !old_camera || matches!(original.successor, Some(Successor::File(_))) {
            return Err(SessionError::NotRepairable(file_id.to_owned()));
        }
        // A copy left from a repair that was taken back is the same file: it is put to use again.
        let left = m.files.iter().find(|f| {
            f.repaired_from.as_deref() == Some(file_id)
                && !matches!(f.successor, Some(Successor::File(_)))
                && !self.damaged.contains(&f.id)
        });
        if let Some(copy) = left {
            let repair = CameraRepair {
                mod_id: m.id.clone(),
                original: file_id.to_owned(),
                repaired: copy.id.clone(),
                models: Vec::new(),
                points: 0,
                with_game: false,
                aligned: 0,
                bytes: copy.len,
            };
            self.apply_update(&crate::updates::ConfirmedUpdate {
                mod_id: repair.mod_id.clone(),
                added: Vec::new(),
                mappings: vec![crate::updates::Mapping {
                    old: repair.original.clone(),
                    new: Some(repair.repaired.clone()),
                }],
                version: None,
            })?;
            return Ok(repair);
        }
        let (mod_id, original) = (m.id.clone(), original.clone());
        let req_base = (m.name.clone(), m.source.clone());

        // The repaired package is put together outside the library and enters it the way every file does.
        let work = self.data_dir.join("repair");
        std::fs::create_dir_all(&work).map_err(SessionError::Io)?;
        let temp = work.join(format!("{file_id}.vpk"));
        let source = library_path(&self.data_dir, &original.library_path);
        let game_pak = self
            .game_root()
            .or_else(|| fallback_root.map(Path::to_path_buf))
            .map(|root| root.join("game").join("citadel").join("pak01_dir.vpk"));
        let built = crate::camera::repair_vpk(&source, &temp, game_pak.as_deref());
        let work_file = |op: FileOp| FileEvent {
            src: matches!(op, FileOp::Write).then(|| source.display().to_string()),
            dst: Some(temp.display().to_string()),
            bytes: std::fs::metadata(&temp).ok().map(|m| m.len()),
            ..FileEvent::new(op)
        };
        if built.is_ok() {
            let event = work_file(FileOp::Write);
            self.log.record("camera repair written", &event);
        }
        let outcome = built.map_err(SessionError::Camera).and_then(|repaired| {
            let req = ImportRequest {
                source: temp.clone(),
                mod_id: mod_id.clone(),
                name: req_base.0,
                mod_source: req_base.1,
                version: original.version.clone(),
                remote_file_id: original.remote_file_id,
                archive_name: None,
            };
            let imported = self.import_request(&req, None, false, &NoHooks)?;
            Ok((repaired, imported.new_files))
        });
        if temp.exists() {
            let event = work_file(FileOp::Delete);
            if std::fs::remove_file(&temp).is_ok() {
                self.log
                    .record("camera repair working file deleted", &event);
            }
        }
        let _ = std::fs::remove_dir(&work);
        let (repaired, new_files) = outcome?;
        let [new_id] = new_files.as_slice() else {
            return Err(SessionError::NotRepairable(file_id.to_owned()));
        };

        // The new file is the same mod file as the original in everything but its content.
        let finished = (|| {
            let mut updated = self.manifest.clone();
            let file = updated
                .mods
                .iter_mut()
                .flat_map(|m| &mut m.files)
                .find(|f| &f.id == new_id)
                .ok_or_else(|| SessionError::UnknownFile(new_id.clone()))?;
            file.archive_name.clone_from(&original.archive_name);
            file.inner_path.clone_from(&original.inner_path);
            file.archive_md5.clone_from(&original.archive_md5);
            file.camera = Some(repaired.note);
            file.repaired_from = Some(original.id.clone());
            let bytes = file.len;
            save_manifest(&self.manifest_path(), &updated)?;
            self.manifest = updated;
            self.apply_update(&crate::updates::ConfirmedUpdate {
                mod_id: mod_id.clone(),
                added: Vec::new(),
                mappings: vec![crate::updates::Mapping {
                    old: original.id.clone(),
                    new: Some(new_id.clone()),
                }],
                version: None,
            })?;
            Ok(bytes)
        })();
        match finished {
            Ok(bytes) => Ok(CameraRepair {
                mod_id,
                original: original.id,
                repaired: new_id.clone(),
                models: repaired.models,
                points: repaired.points,
                with_game: repaired.with_game,
                aligned: repaired.aligned,
                bytes,
            }),
            Err(error) => {
                // The copy is in the library but not in use: take it out again rather than leave a stray variant.
                let _ = self.remove(&Target::Files(vec![new_id.clone()]), &Permanently);
                Err(error)
            }
        }
    }

    /// Takes a camera repair back: the profiles use the original again. The repaired copy stays in the library,
    /// unused, because it may still be in a game folder; [`Session::drop_unused_camera_repairs`] deletes it once
    /// it is not. Returns the original file's id.
    pub fn undo_camera_repair(&mut self, repaired_id: &str) -> Result<String, SessionError> {
        use crate::library::Successor;
        let not_a_repair = || SessionError::NotARepair(repaired_id.to_owned());
        let (m, repaired) = self
            .manifest
            .file(repaired_id)
            .ok_or_else(|| SessionError::UnknownFile(repaired_id.to_owned()))?;
        let original_id = repaired.repaired_from.clone().ok_or_else(not_a_repair)?;
        // A repair that an update has replaced since is history, not something to take back.
        if matches!(repaired.successor, Some(Successor::File(_))) {
            return Err(not_a_repair());
        }
        let mod_id = m.id.clone();

        let mut manifest = self.manifest.clone();
        let original = manifest
            .mods
            .iter_mut()
            .flat_map(|m| &mut m.files)
            .find(|f| f.id == original_id)
            .ok_or_else(not_a_repair)?;
        if original.successor != Some(Successor::File(repaired_id.to_owned())) {
            return Err(not_a_repair());
        }
        original.successor = None;
        let mut profiles = self.profiles.clone();
        let changed = selection::replace_file(&mut profiles, &mod_id, repaired_id, &original_id);
        save_manifest(&self.manifest_path(), &manifest)?;
        for &i in &changed {
            profiles::save(&self.profiles_dir(), &profiles[i])?;
        }
        self.manifest = manifest;
        self.profiles = profiles;
        Ok(original_id)
    }

    /// Deletes the camera repairs that nothing uses any more (taken back, see [`Session::undo_camera_repair`]) and
    /// that are not in a game folder. Returns how many went.
    pub fn drop_unused_camera_repairs(&mut self) -> Result<usize, SessionError> {
        use crate::library::Successor;
        let in_a_profile = |id: &str| {
            self.profiles
                .iter()
                .any(|p| p.entries.iter().any(|e| e.files().any(|f| f == id)))
        };
        let unused: Vec<String> = self
            .manifest
            .mods
            .iter()
            .flat_map(|m| m.files.iter().map(move |f| (m, f)))
            .filter(|(m, f)| {
                f.repaired_from.is_some()
                    && !m
                        .files
                        .iter()
                        .any(|other| other.successor == Some(Successor::File(f.id.clone())))
                    && !in_a_profile(&f.id)
            })
            .map(|(_, f)| f.id.clone())
            .collect();
        let mut dropped = 0;
        for id in unused {
            match self.remove(&Target::Files(vec![id]), &Permanently) {
                Ok(_) => dropped += 1,
                // Still in a game folder: it goes at a later call.
                Err(SessionError::Remove(RemoveError::StillInGame(_))) => {}
                Err(other) => return Err(other),
            }
        }
        Ok(dropped)
    }

    /// D13: which mods applying the selected profile takes out of the game folder and which it brings in (by name,
    /// in library order). Play asks first when the selected profile isn't the applied one and mods would go (146).
    /// `fallback_root` is where Apply goes for a profile that has no game folder yet (the first one Steam knows).
    pub fn apply_preview(&self, fallback_root: Option<&Path>) -> ApplyPreview {
        let Some(root) = self
            .game_root()
            .or_else(|| fallback_root.map(Path::to_path_buf))
        else {
            return ApplyPreview::default();
        };
        let root = root.display().to_string();
        let in_game: HashSet<&str> = self
            .manifest
            .installations
            .iter()
            .find(|i| i.game_root == root)
            .map(|i| i.applied.iter().map(|r| r.file.as_str()).collect())
            .unwrap_or_default();
        let wanted: HashSet<String> = self.wanted_files().into_iter().collect();
        let mut preview = ApplyPreview::default();
        for m in &self.manifest.mods {
            let now = m.files.iter().any(|f| in_game.contains(f.id.as_str()));
            let then = m.files.iter().any(|f| wanted.contains(&f.id));
            if now && !then {
                preview.turned_off.push(m.name.clone());
            } else if then && !now {
                preview.turned_on.push(m.name.clone());
            }
        }
        preview
    }

    /// "Hide" on "new files available" (168): these GameBanana files of the mod are not reported again.
    pub fn dismiss_new_files(
        &mut self,
        mod_id: &str,
        file_ids: &[u64],
    ) -> Result<(), SessionError> {
        if !self.manifest.mods.iter().any(|m| m.id == mod_id) {
            return Err(SessionError::UnknownMod(mod_id.to_owned()));
        }
        let mut updated = self.manifest.clone();
        let hidden = updated
            .dismissed_new_files
            .entry(mod_id.to_owned())
            .or_default();
        hidden.extend(file_ids);
        hidden.sort_unstable();
        hidden.dedup();
        save_manifest(&self.manifest_path(), &updated)?;
        self.manifest = updated;
        Ok(())
    }

    /// The catalog mods marked as favourites (34), newest first.
    pub fn favourites(&self) -> Result<Vec<crate::favourites::Favourite>, SessionError> {
        crate::favourites::load(&self.favourites_path()).map_err(SessionError::Favourites)
    }

    /// Marks (`on`) or unmarks a catalog mod as a favourite and saves the list; an unreadable file is never
    /// overwritten.
    pub fn set_favourite(
        &mut self,
        favourite: crate::favourites::Favourite,
        on: bool,
    ) -> Result<Vec<crate::favourites::Favourite>, SessionError> {
        let path = self.favourites_path();
        let mut items = self.favourites()?;
        if !crate::favourites::set(&mut items, favourite, on) {
            return Ok(items);
        }
        let result = crate::favourites::save(&path, &items);
        let mut event = FileEvent {
            dst: Some(path.display().to_string()),
            ..FileEvent::new(FileOp::Write)
        };
        if let Err(e) = &result {
            event.result = Outcome::Failed;
            event.error = Some(e.to_string());
        }
        self.log.record("favourites saved", &event);
        result.map_err(SessionError::Favourites)?;
        Ok(items)
    }

    /// The user confirmed legal age in D3 (109): recorded now and saved with the settings. The caller logs it.
    pub fn confirm_age(&mut self) -> Result<(), SessionError> {
        let mut settings = self.settings.clone();
        settings.confirm_age(time::OffsetDateTime::now_utc());
        self.update_settings(settings)
    }

    fn favourites_path(&self) -> PathBuf {
        self.data_dir.join(crate::favourites::FILE_NAME)
    }

    /// The user's pick in D4: `chosen` become the active variants, several of a group in the order given (the first one
    /// wins). The parts that came with them are switched on too; of a mod the profile already uses, the other parts stay
    /// as they are.
    pub fn choose(&mut self, mod_id: &str, chosen: &[String]) -> Result<(), SessionError> {
        let grouping = self.grouping(mod_id)?;
        for file in chosen {
            if !self.mod_files(mod_id)?.contains(file) {
                return Err(SessionError::UnknownFile(file.clone()));
            }
        }
        let batch = |id: &str| {
            let (_, f) = self.manifest.file(id)?;
            Some(f.library_path.rsplit_once('/')?.0)
        };
        let known = self
            .profile()
            .is_some_and(|p| p.entries.iter().any(|e| e.mod_id == mod_id));
        let came_along = |part: &String| chosen.iter().any(|c| batch(c) == batch(part));
        let mut files = chosen.to_vec();
        files.extend(
            grouping
                .standalone
                .iter()
                .filter(|part| !known || came_along(part))
                .cloned(),
        );
        self.edit_profile(|p| {
            let entry = selection::entry_of(p, mod_id);
            entry.enabled = true;
            selection::switch_to_all(entry, &grouping, &files);
        })
    }

    /// "Turn on several at once": of their variant group exactly `files` are on, in this order; the first one wins what
    /// they share. One file is "Keep one version". A mod that is off stays off and remembers it; one the profile
    /// doesn't use yet comes in. Nothing in `files` changes nothing: the last one goes off with [`Session::switch_part`].
    pub fn switch_variants(&mut self, mod_id: &str, files: &[String]) -> Result<(), SessionError> {
        let grouping = self.grouping(mod_id)?;
        let known = self.mod_files(mod_id)?;
        if let Some(file) = files.iter().find(|f| !known.contains(f)) {
            return Err(SessionError::UnknownFile(file.clone()));
        }
        if files.is_empty() {
            return Ok(());
        }
        self.edit_profile(|p| {
            selection::switch_to_all(selection::entry_of(p, mod_id), &grouping, files);
        })
    }

    /// The toggle in the list. A mod the profile doesn't use yet is added on top with its first variant of each
    /// group and all add-ons.
    pub fn set_enabled(&mut self, mod_id: &str, enabled: bool) -> Result<(), SessionError> {
        let grouping = self.grouping(mod_id)?;
        let present = self
            .profile()
            .is_some_and(|p| p.entries.iter().any(|e| e.mod_id == mod_id));
        if present {
            self.edit_profile(|p| {
                selection::set_enabled(p, mod_id, enabled);
            })
        } else if enabled {
            let defaults = default_files(&grouping);
            self.edit_profile(|p| selection::install(p, mod_id, &grouping, &defaults))
        } else {
            Ok(())
        }
    }

    /// Moves a mod to `index` in the priority order (0 = wins over all).
    pub fn move_mod(&mut self, mod_id: &str, index: usize) -> Result<(), SessionError> {
        let grouping = self.grouping(mod_id)?;
        self.edit_profile(|p| {
            let entry = match p.entries.iter().position(|e| e.mod_id == mod_id) {
                Some(i) => p.entries.remove(i),
                None => {
                    let mut e = ProfileEntry::new(mod_id, false);
                    for f in default_files(&grouping) {
                        selection::switch_to(&mut e, &grouping, &f);
                    }
                    e
                }
            };
            let at = index.min(p.entries.len());
            p.entries.insert(at, entry);
        })
    }

    /// "Switch to" a variant, or enable an add-on. With several variants on, an older or newer version of one of them
    /// takes its place, and any other file goes on top.
    pub fn switch_variant(&mut self, mod_id: &str, file: &str) -> Result<(), SessionError> {
        let grouping = self.grouping(mod_id)?;
        if !self.mod_files(mod_id)?.iter().any(|f| f == file) {
            return Err(SessionError::UnknownFile(file.to_owned()));
        }
        let present = self
            .profile()
            .is_some_and(|p| p.entries.iter().any(|e| e.mod_id == mod_id));
        // The older and newer versions of the file among those it replaces.
        let updated = |a: &str, b: &str| pending::updated(&self.manifest, a, b);
        let versions: Vec<String> = grouping
            .variant_groups
            .iter()
            .filter(|g| g.iter().any(|f| f == file))
            .flatten()
            .filter(|f| updated(f, file) || updated(file, f))
            .cloned()
            .collect();
        if present {
            self.edit_profile(|p| {
                if let Some(e) = p.entries.iter_mut().find(|e| e.mod_id == mod_id) {
                    match selection::in_game_order(e, &grouping)
                        .iter()
                        .find(|on| versions.contains(on))
                    {
                        Some(old) => selection::put_in_place(e, &grouping, old, file),
                        None => selection::switch_to(e, &grouping, file),
                    }
                }
            })
        } else {
            let file = file.to_owned();
            self.edit_profile(|p| selection::install(p, mod_id, &grouping, &[file]))
        }
    }

    /// Switches one of a mod's files on or off. The last one that is on goes off together with the mod, which remembers
    /// it; the first one of a mod the profile doesn't use yet brings the whole mod.
    pub fn switch_part(&mut self, mod_id: &str, file: &str, on: bool) -> Result<(), SessionError> {
        let grouping = self.grouping(mod_id)?;
        if !self.mod_files(mod_id)?.iter().any(|f| f == file) {
            return Err(SessionError::UnknownFile(file.to_owned()));
        }
        let used = self
            .profile()
            .is_some_and(|p| p.entries.iter().any(|e| e.mod_id == mod_id));
        match (used, on) {
            (true, true) => return self.switch_variant(mod_id, file),
            (false, _) => return self.set_enabled(mod_id, on),
            (true, false) => {}
        }
        self.edit_profile(|p| {
            let Some(e) = p.entries.iter_mut().find(|e| e.mod_id == mod_id) else {
                return;
            };
            let on = selection::in_game_order(e, &grouping)
                .iter()
                .any(|f| f == file);
            if on && !selection::switch_off(e, &grouping, file) {
                e.enabled = false;
            }
        })
    }

    pub fn select_profile(&mut self, name: &str) -> Result<(), SessionError> {
        let found = self
            .profiles
            .iter()
            .find(|p| p.name.to_lowercase() == name.to_lowercase())
            .map(|p| p.name.clone())
            .ok_or_else(|| ProfileError::NotFound(name.to_owned()))?;
        self.selected = found.clone();
        self.settings.ui.last_selected_profile = Some(found);
        self.save_settings()
    }

    pub fn create_profile(&mut self, name: &str) -> Result<(), SessionError> {
        profiles::create(
            &self.profiles_dir(),
            &Profile {
                name: name.to_owned(),
                game_root: None,
                entries: Vec::new(),
            },
        )?;
        self.reload_profiles()
    }

    /// What removing `target` means, for D6.
    pub fn removal_plan(&self, target: &Target) -> Result<RemovalPlan, SessionError> {
        removal::plan(&self.manifest, target, &self.profiles).map_err(SessionError::Remove)
    }

    /// Removes a mod or some of its files (decision 42), through `deleter` (permanently or to the recycle bin), and
    /// drops them from every profile; a profile that used a newer version uses the one before it again. Files still
    /// in a game folder are refused: apply without them first. Nothing changes on error.
    pub fn remove(
        &mut self,
        target: &Target,
        deleter: &dyn Delete,
    ) -> Result<Removed, SessionError> {
        let logged = LoggedDelete {
            inner: deleter,
            log: &*self.log,
        };
        let manifest_path = self.manifest_path();
        let dir = self.profiles_dir();
        let plan = self.removal_plan(target)?;
        let mut profiles = self.profiles.clone();
        let mut left = Grouping::default();
        if let Some(m) = self.manifest.mods.iter().find(|m| m.id == plan.mod_id) {
            left = self.group_files(m.files.iter().filter(|f| !plan.files.contains(&f.id)));
            for profile in &mut profiles {
                removal::use_older(profile, m, &plan.files, &left);
            }
        }
        let current = &self.profiles;
        let removed = removal::remove(&self.data_dir, &mut self.manifest, target, &logged, |m| {
            for profile in &mut profiles {
                if forget_missing(profile, m) {
                    // The next variant takes the place of a top one that is gone.
                    let entry = profile.entries.iter_mut().find(|e| e.mod_id == plan.mod_id);
                    if let Some(entry) = entry {
                        selection::normalise(entry, &left);
                    }
                }
            }
            // The profiles first: a crash in between leaves them on an older version the library still has, not on a
            // file that is gone.
            save_changed_profiles(&dir, current, &profiles)?;
            save_io(&manifest_path, m).inspect_err(|_| {
                let _ = save_changed_profiles(&dir, &profiles, current);
            })
        })
        .map_err(SessionError::Remove)?;
        self.profiles = profiles;
        for id in &removed.files {
            self.indexes.remove(id);
            self.damaged.remove(id);
        }
        Ok(removed)
    }

    pub fn rename_profile(&mut self, old: &str, new: &str) -> Result<(), SessionError> {
        let manifest_path = self.manifest_path();
        profiles::rename(&self.profiles_dir(), &mut self.manifest, old, new, |m| {
            save_io(&manifest_path, m)
        })?;
        self.reload_profiles()?;
        if self.selected.to_lowercase() == old.to_lowercase() {
            self.select_profile(new)?;
        }
        // "Profile at start" keeps pointing at the same profile under its new name.
        if let settings::StartupProfile::Named(name) = &self.settings.general.startup_profile
            && name.to_lowercase() == old.to_lowercase()
        {
            let mut settings = self.settings.clone();
            settings.general.startup_profile = settings::StartupProfile::Named(new.to_owned());
            self.update_settings(settings)?;
        }
        Ok(())
    }

    pub fn duplicate_profile(&mut self, name: &str, new_name: &str) -> Result<(), SessionError> {
        profiles::duplicate(&self.profiles_dir(), name, new_name)?;
        self.reload_profiles()
    }

    /// Deletes a profile (the UI confirms first). If it was selected, the default profile (or the first) is
    /// selected instead.
    pub fn delete_profile(&mut self, name: &str) -> Result<(), SessionError> {
        let manifest_path = self.manifest_path();
        profiles::delete(&self.profiles_dir(), &mut self.manifest, name, |m| {
            save_io(&manifest_path, m)
        })?;
        self.reload_profiles()?;
        if self.selected.to_lowercase() == name.to_lowercase() {
            let next = self
                .profiles
                .iter()
                .find(|p| p.name == profiles::DEFAULT_NAME)
                .or(self.profiles.first())
                .map(|p| p.name.clone())
                .ok_or(ProfileError::LastProfile)?;
            self.select_profile(&next)?;
        }
        Ok(())
    }

    /// The shareable JSON of a profile (F14).
    pub fn export_profile(&self, name: &str) -> Result<String, SessionError> {
        let profile = self
            .profiles
            .iter()
            .find(|p| p.name.to_lowercase() == name.to_lowercase())
            .ok_or_else(|| ProfileError::NotFound(name.to_owned()))?;
        Ok(profiles::export(profile, &self.manifest)?)
    }

    /// Imports an exported profile under a free name and selects it (not applied, F14); what this library lacks is
    /// listed for D9.
    pub fn import_profile(&mut self, text: &str) -> Result<ProfileImported, SessionError> {
        let imported = profiles::import(text, &self.manifest)?;
        let mut profile = imported.profile;
        // One of the files may be missing here, or the library may group them otherwise.
        for entry in &mut profile.entries {
            if let Ok(grouping) = self.grouping(&entry.mod_id) {
                selection::normalise(entry, &grouping);
            }
        }
        profile.name = profiles::free_name(&self.profiles, &profile.name);
        profiles::create(&self.profiles_dir(), &profile)?;
        self.reload_profiles()?;
        self.select_profile(&profile.name)?;
        Ok(ProfileImported {
            name: profile.name,
            missing: imported.missing,
            listed: imported.listed,
            file: None,
        })
    }

    /// Every profile with its game folder, enabled mods and whether and when it was applied (S5).
    pub fn profiles_overview(&self) -> Vec<ProfileOverview> {
        let same = |a: &str, b: &str| a.to_lowercase() == b.to_lowercase();
        self.profiles
            .iter()
            .map(|p| {
                let applied_in = self.manifest.installations.iter().find(|i| {
                    i.applied_profile
                        .as_deref()
                        .is_some_and(|n| same(n, &p.name))
                        && p.game_root.as_ref().is_none_or(|r| *r == i.game_root)
                });
                let (mod_ids, mod_names): (Vec<String>, Vec<String>) = p
                    .entries
                    .iter()
                    .filter(|e| e.enabled)
                    .filter_map(|e| self.manifest.mods.iter().find(|m| m.id == e.mod_id))
                    .map(|m| (m.id.clone(), m.name.clone()))
                    .unzip();
                let last_applied = self
                    .manifest
                    .last_applied
                    .iter()
                    .find(|(k, _)| same(k, &p.name))
                    .map(|(_, v)| *v);
                ProfileOverview {
                    name: p.name.clone(),
                    game_root: p
                        .game_root
                        .clone()
                        .or_else(|| applied_in.map(|i| i.game_root.clone())),
                    mods: mod_ids.len(),
                    mod_ids,
                    mod_names,
                    applied: applied_in.is_some(),
                    last_applied_unix_ms: last_applied,
                }
            })
            .collect()
    }

    /// "Change game installation" (153): the folder Apply and Play use for this profile. Nothing is applied.
    pub fn set_profile_game_root(&mut self, name: &str, root: &Path) -> Result<(), SessionError> {
        let mut profile = self
            .profiles
            .iter()
            .find(|p| p.name.to_lowercase() == name.to_lowercase())
            .cloned()
            .ok_or_else(|| ProfileError::NotFound(name.to_owned()))?;
        profile.game_root = Some(root.display().to_string());
        profiles::save(&self.profiles_dir(), &profile)?;
        self.reload_profiles()
    }

    /// Before an applied profile is deleted: its files leave every game folder it is applied to (the confirmation
    /// says so). Returns how many folders changed; refused while the game runs if there is anything to take out.
    pub fn take_out_of_game(
        &mut self,
        name: &str,
        game_running: bool,
    ) -> Result<usize, SessionError> {
        let roots: Vec<String> = self
            .manifest
            .installations
            .iter()
            .filter(|i| {
                !i.applied.is_empty()
                    && i.applied_profile
                        .as_deref()
                        .is_some_and(|n| n.to_lowercase() == name.to_lowercase())
            })
            .map(|i| i.game_root.clone())
            .collect();
        if roots.is_empty() {
            return Ok(0);
        }
        if game_running {
            return Err(SessionError::Engine(EngineError::GameRunning));
        }
        // The profile's name as it is stored, whatever case the caller used.
        let profile = self
            .manifest
            .installations
            .iter()
            .filter_map(|i| i.applied_profile.as_deref())
            .find(|n| n.to_lowercase() == name.to_lowercase())
            .unwrap_or(name)
            .to_owned();
        let change = crate::log::InChange {
            log: &*self.log,
            txn: unique_number(),
            change: crate::log::Change::ProfileRemoved { profile },
        };
        let fs = Logged {
            fs: &Disk,
            log: &change,
        };
        let journal = FileJournal::new(self.data_dir.join("journal.jsonl"));
        let engine = Engine {
            fs: &fs,
            journal: &journal,
            data_dir: &self.data_dir,
            direction: self.direction,
        };
        let manifest_path = self.manifest_path();
        for root in &roots {
            let empty = Profile {
                name: name.to_owned(),
                game_root: Some(root.clone()),
                entries: Vec::new(),
            };
            engine
                .apply(
                    &mut self.manifest,
                    &empty,
                    Path::new(root),
                    false,
                    unique_number(),
                    |m| save_io(&manifest_path, m),
                )
                .map_err(SessionError::Engine)?;
        }
        Ok(roots.len())
    }

    /// Replaces the settings; refused (and nothing saved) if any value is invalid. An unreadable `settings.json`
    /// kept from start is overwritten only now, by the user's own change; the previous file stays as `.bak`.
    pub fn update_settings(&mut self, settings: Settings) -> Result<(), SessionError> {
        settings::save(&self.data_dir.join("settings.json"), &settings)
            .map_err(SessionError::Settings)?;
        self.settings = settings;
        self.settings_locked = false;
        Ok(())
    }

    /// Puts the selected profile into the game folder `game_root` (F3/F6): our line in `gameinfo.gi` if it is
    /// vanilla, then the files. Nothing is touched while the game runs.
    pub fn apply(&mut self, game_root: &Path, game_running: bool) -> Result<Applied, SessionError> {
        self.apply_reporting(game_root, game_running, &mut |_| {})
    }

    /// [`Session::apply`], telling `on_progress` how far the change to the game folder is (the applying banner).
    pub fn apply_reporting(
        &mut self,
        game_root: &Path,
        game_running: bool,
        on_progress: &mut dyn FnMut(&crate::engine::ApplyProgress),
    ) -> Result<Applied, SessionError> {
        if game_running {
            return Err(SessionError::Engine(EngineError::GameRunning));
        }
        let mut profile = self
            .profile()
            .cloned()
            .ok_or_else(|| ProfileError::NotFound(self.selected.clone()))?;
        let backup_name = format!("{}.gi", unique_number());
        // Every file operation of this apply names it, the gameinfo.gi fix included (Activity: "part of change").
        let tx = unique_number();
        let change = crate::log::InChange {
            log: &*self.log,
            txn: tx,
            change: crate::log::Change::Apply {
                profile: profile.name.clone(),
            },
        };
        let fs = Logged {
            fs: &Disk,
            log: &change,
        };
        let gameinfo = ensure_mods_load(
            &fs,
            game_root,
            &self.data_dir.join("backups").join("gameinfo"),
            &backup_name,
        )?;
        // Never recreate a game folder that is gone: the files would land in an empty tree no game reads.
        if gameinfo == GuardOutcome::Missing {
            return Err(SessionError::GameNotFound(game_root.to_path_buf()));
        }
        let journal = FileJournal::new(self.data_dir.join("journal.jsonl"));
        let counted = Counted::new(&fs);
        let engine = Engine {
            fs: &counted,
            journal: &journal,
            data_dir: &self.data_dir,
            direction: self.direction,
        };
        let manifest_path = self.manifest_path();
        // The engine places the files as the entries list them. Only this copy is put in order, not the saved profile.
        let mut in_order = profile.clone();
        for entry in &mut in_order.entries {
            let files = self.files_in_order(entry);
            for list in entry.lists_mut() {
                list.clear();
            }
            entry.variants = files;
        }
        let report = engine
            .apply_reporting(
                &mut self.manifest,
                &in_order,
                game_root,
                false,
                tx,
                |m| save_io(&manifest_path, m),
                on_progress,
            )
            .map_err(SessionError::Engine)?;
        let root = game_root.display().to_string();
        if counted.linked() + counted.copied() > 0 {
            let copies = Some(counted.copied() > 0);
            if let Some(i) = self
                .manifest
                .installations
                .iter_mut()
                .find(|i| same_root(&i.game_root, &root))
                && i.copies != copies
            {
                i.copies = copies;
                save_manifest(&manifest_path, &self.manifest)?;
            }
        }
        if profile.game_root.as_deref() != Some(root.as_str()) {
            profile.game_root = Some(root);
            profiles::save(&self.profiles_dir(), &profile)?;
            self.reload_profiles()?;
        }
        let mut stamped = self.manifest.clone();
        stamped
            .last_applied
            .retain(|k, _| k.to_lowercase() != profile.name.to_lowercase());
        stamped
            .last_applied
            .insert(profile.name.clone(), now_unix_ms());
        save_io(&self.manifest_path(), &stamped)?;
        self.manifest = stamped;
        Ok(Applied {
            changed: report.changed,
            gameinfo,
            recovered: report.recovered,
            foreign: report.foreign.len(),
        })
    }

    /// S9: what applying the selected profile would change in its game folder (`fallback_root` as in
    /// [`Session::apply_preview`]).
    pub fn pending_view(&self, fallback_root: Option<&Path>) -> PendingView {
        let root = self.root_or(fallback_root);
        let installation = root.as_deref().and_then(|r| self.installation_at(r));
        let (switch, changes) = self.pending_parts(installation);
        PendingView {
            switch,
            changes,
            folder: self.folder_summary(root.as_deref(), installation),
        }
    }

    /// S9 "Undo this change": that part of the mod's entry goes back to what the game folder has.
    pub fn revert_pending(
        &mut self,
        mod_id: &str,
        aspect: Aspect,
        fallback_root: Option<&Path>,
    ) -> Result<(), SessionError> {
        let game = self.game_side(fallback_root);
        let mut profile = self
            .profile()
            .cloned()
            .ok_or_else(|| ProfileError::NotFound(self.selected.clone()))?;
        pending::revert(
            &mut profile,
            &game,
            &|id| self.grouping(id).unwrap_or_default(),
            mod_id,
            aspect,
        );
        self.edit_profile(|p| p.entries = profile.entries)
    }

    /// S9 "Discard all": a profile switch selects the applied profile again ("Keep Evening"); edits make the profile
    /// match the game folder.
    pub fn discard_pending(&mut self, fallback_root: Option<&Path>) -> Result<(), SessionError> {
        let root = self.root_or(fallback_root);
        let applied = root
            .as_deref()
            .and_then(|r| self.installation_at(r))
            .and_then(|i| i.applied_profile.clone());
        match applied {
            Some(name) if name == self.selected => {
                let matched = self
                    .profile_matching_game(fallback_root)
                    .ok_or_else(|| ProfileError::NotFound(self.selected.clone()))?;
                self.restore_profile(&matched)
            }
            Some(name) => self.select_profile(&name),
            None => Ok(()),
        }
    }

    /// The selected profile as the game folder has it now: what Undo after an automatic apply goes back to (143, 147).
    pub fn profile_matching_game(&self, fallback_root: Option<&Path>) -> Option<Profile> {
        let game = self.game_side(fallback_root);
        let profile = self.profile()?;
        Some(pending::matching_game(profile, &game, &|id| {
            self.grouping(id).unwrap_or_default()
        }))
    }

    /// Puts a profile's mods back as they were (Undo); only for the selected profile.
    pub fn restore_profile(&mut self, profile: &Profile) -> Result<(), SessionError> {
        if profile.name != self.selected {
            return Err(ProfileError::NotFound(profile.name.clone()).into());
        }
        let entries = profile.entries.clone();
        self.edit_profile(|p| p.entries = entries)
    }

    /// F9: what is in the game's `addons` folder that deadloader didn't put there, by name.
    pub fn foreign(&self, game_root: &Path) -> Vec<ForeignView> {
        let installation = self.installation_at(game_root);
        let applied: Vec<AppliedFile> = installation
            .map(|i| {
                i.applied
                    .iter()
                    .map(|r| AppliedFile {
                        slot: r.slot,
                        id: r.file.clone(),
                        len: r.len,
                    })
                    .collect()
            })
            .unwrap_or_default();
        let addons = addons_path(game_root);
        let Ok(found) = scan(&Disk, &addons, &applied) else {
            return Vec::new();
        };
        let chunked = |slot: u8| {
            found.foreign.iter().any(|o| {
                o.kind == ForeignKind::ModFile && o.slot == Some(slot) && slot_of(&o.name).is_none()
            })
        };
        let mut out: Vec<ForeignView> = found
            .foreign
            .iter()
            .filter_map(|item| {
                let path = addons.join(&item.name);
                let modified_unix_ms = std::fs::metadata(&path)
                    .and_then(|m| m.modified())
                    .ok()
                    .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                    .and_then(|d| i64::try_from(d.as_millis()).ok());
                let (bytes, files) = if item.kind == ForeignKind::Folder {
                    let (bytes, files) = folder_size(&path);
                    // A folder tree with no file in it is nothing to show or to decide about.
                    if files == 0 {
                        return None;
                    }
                    (bytes, Some(files))
                } else {
                    (item.len, None)
                };
                let dir_file =
                    matches!(item.kind, ForeignKind::ModFile | ForeignKind::ReplacedOurs)
                        && slot_of(&item.name).is_some();
                let read = dir_file.then(|| summarize(&path)).flatten();
                let takeable = read.as_ref().is_some_and(|(_, inline)| *inline)
                    && !item.slot.is_some_and(chunked);
                // Only a mod file loads in the game and holds a slot, so only it waits for the user's decision.
                // Anything else is left as it is from the start.
                let decided = matches!(item.kind, ForeignKind::OtherFile | ForeignKind::Folder);
                Some(ForeignView {
                    name: item.name.clone(),
                    kind: item.kind,
                    slot: item.slot,
                    bytes,
                    files,
                    modified_unix_ms,
                    origin: item.origin,
                    vpk: read.map(|(summary, _)| summary),
                    takeable,
                    left: decided
                        || installation.is_some_and(|i| {
                            i.left_foreign
                                .iter()
                                .any(|n| n.eq_ignore_ascii_case(&item.name))
                        }),
                })
            })
            .collect();
        out.sort_by_key(|i| i.name.to_lowercase());
        out
    }

    /// F9 "Leave as is": the item stays where it is and listed, but is never reported again.
    pub fn leave_foreign(&mut self, game_root: &Path, name: &str) -> Result<(), SessionError> {
        let name = self
            .foreign(game_root)
            .into_iter()
            .find(|i| i.name.eq_ignore_ascii_case(name))
            .map(|i| i.name)
            .ok_or_else(|| SessionError::NotForeign(name.to_owned()))?;
        let name = name.as_str();
        let root = game_root.display().to_string();
        let mut updated = self.manifest.clone();
        let index = match updated
            .installations
            .iter()
            .position(|i| same_root(&i.game_root, &root))
        {
            Some(i) => i,
            None => {
                updated.installations.push(InstallationState {
                    game_root: root,
                    ..InstallationState::default()
                });
                updated.installations.len() - 1
            }
        };
        let left = &mut updated.installations[index].left_foreign;
        if !left.iter().any(|n| n.eq_ignore_ascii_case(name)) {
            left.push(name.to_owned());
            left.sort_by_key(|n| n.to_lowercase());
        }
        save_manifest(&self.manifest_path(), &updated)?;
        self.manifest = updated;
        Ok(())
    }

    /// D11: a foreign mod file becomes a local mod. It is copied into the library (the copy keeps its bytes, so this
    /// can be undone), the original leaves the game folder through the intent journal, and the mod is enabled at the
    /// bottom of the selected profile; the next apply puts our copy in. Returns the new mod's id.
    pub fn take_foreign(
        &mut self,
        game_root: &Path,
        name: &str,
        mod_name: &str,
        game_running: bool,
    ) -> Result<String, SessionError> {
        if game_running {
            return Err(SessionError::Engine(EngineError::GameRunning));
        }
        let item = self
            .foreign(game_root)
            .into_iter()
            .find(|i| i.name.eq_ignore_ascii_case(name) && i.takeable)
            .ok_or_else(|| SessionError::NotTakeable(name.to_owned()))?;
        let path = addons_path(game_root).join(&item.name);
        let title = match mod_name.trim() {
            "" => item.name.trim_end_matches(".vpk").to_owned(),
            given => given.to_owned(),
        };
        let req = ImportRequest {
            source: path.clone(),
            mod_id: self.free_local_id(),
            name: title,
            mod_source: Source::Local {
                imported_from: Some(path.display().to_string()),
            },
            version: None,
            remote_file_id: None,
            archive_name: None,
        };
        let imported = self.import_request(&req, None, false, &NoHooks)?;
        let journal = FileJournal::new(self.data_dir.join("journal.jsonl"));
        let tx = unique_number();
        let change = crate::log::InChange {
            log: &*self.log,
            txn: tx,
            change: crate::log::Change::TakeForeign {
                file: item.name.clone(),
            },
        };
        let fs = Logged {
            fs: &Disk,
            log: &change,
        };
        if let Err(e) = journal::run(&fs, &journal, tx, &[Step::Delete { path }]) {
            // The original stays where it was; the copy goes again.
            let _ = self.remove(&Target::Mod(imported.mod_id.clone()), &Permanently);
            return Err(SessionError::Engine(EngineError::Tx(e)));
        }
        let grouping = self.grouping(&imported.mod_id)?;
        let mod_id = imported.mod_id.clone();
        self.edit_profile(|p| {
            p.entries.retain(|e| e.mod_id != mod_id);
            let mut entry = ProfileEntry::new(&mod_id, true);
            for file in default_files(&grouping) {
                selection::switch_to(&mut entry, &grouping, &file);
            }
            p.entries.push(entry);
        })?;
        Ok(imported.mod_id)
    }

    /// D10 "Check again": our line goes into a `gameinfo.gi` that is the original again (after Steam restored it);
    /// a file another program changed is left as it is. Never while the game runs.
    pub fn fix_gameinfo(
        &mut self,
        game_root: &Path,
        game_running: bool,
    ) -> Result<GuardOutcome, SessionError> {
        if game_running {
            return Err(SessionError::Engine(EngineError::GameRunning));
        }
        let change = crate::log::InChange {
            log: &*self.log,
            txn: unique_number(),
            change: crate::log::Change::GameinfoFixed,
        };
        let fs = Logged {
            fs: &Disk,
            log: &change,
        };
        Ok(ensure_mods_load(
            &fs,
            game_root,
            &self.data_dir.join("backups").join("gameinfo"),
            &format!("{}.gi", unique_number()),
        )?)
    }

    /// Where a mod's first file is in the library ("Open folder" in the mod details).
    pub fn mod_file_path(&self, mod_id: &str) -> Option<PathBuf> {
        let m = self.manifest.mods.iter().find(|m| m.id == mod_id)?;
        let f = m.files.first()?;
        Some(library_path(&self.data_dir, &f.library_path))
    }

    /// The pending switch or the pending edits against `installation`.
    fn pending_parts(
        &self,
        installation: Option<&InstallationState>,
    ) -> (Option<ProfileSwitch>, Vec<PendingChange>) {
        let Some(profile) = self.profile() else {
            return (None, Vec::new());
        };
        let game = pending::in_game(&self.manifest, installation, self.direction);
        let changes = pending::changes(&self.manifest, profile, &game, &|id| {
            self.grouping(id).unwrap_or_default()
        });
        let applied = installation.and_then(|i| i.applied_profile.clone());
        if applied.as_deref() == Some(self.selected.as_str()) {
            return (None, changes);
        }
        // A profile never applied to an empty folder has nothing to switch.
        if applied.is_none() && changes.is_empty() {
            return (None, Vec::new());
        }
        let count = |kind: pending::Change| changes.iter().filter(|c| c.change == kind).count();
        (
            Some(ProfileSwitch {
                from: applied,
                to: self.selected.clone(),
                turned_on: count(pending::Change::Enable),
                turned_off: count(pending::Change::Disable),
            }),
            Vec::new(),
        )
    }

    /// Files added, removed and renumbered in `root`'s `addons` folder by applying the selected profile.
    fn folder_summary(
        &self,
        root: Option<&Path>,
        installation: Option<&InstallationState>,
    ) -> FolderSummary {
        let applied: Vec<&crate::library::AppliedRecord> = installation
            .map(|i| i.applied.iter().collect())
            .unwrap_or_default();
        let foreign_slots = root
            .and_then(|r| {
                let records: Vec<AppliedFile> = applied
                    .iter()
                    .map(|r| AppliedFile {
                        slot: r.slot,
                        id: r.file.clone(),
                        len: r.len,
                    })
                    .collect();
                scan(&Disk, &addons_path(r), &records).ok()
            })
            .map(|s| s.foreign_slots())
            .unwrap_or_default();
        let wanted: Vec<Wanted> = self
            .wanted_files()
            .into_iter()
            .map(|id| Wanted {
                id,
                source: PathBuf::new(),
                sha256: [0; 32],
            })
            .collect();
        let target = layout(&foreign_slots, &wanted, self.direction).unwrap_or_default();
        let slot_now = |id: &str| applied.iter().find(|r| r.file == id).map(|r| r.slot);
        let entry = |kind: FolderChange, file: &str, from_slot: Option<u8>, to_slot: Option<u8>| {
            let owner = self.manifest.file(file).map(|(m, _)| m);
            FolderFile {
                kind,
                file: file.to_owned(),
                mod_id: owner.map(|m| m.id.clone()),
                name: owner.map(|m| m.name.clone()),
                from_slot,
                to_slot,
            }
        };
        let mut added: Vec<FolderFile> = target
            .iter()
            .filter(|(_, id)| slot_now(id).is_none())
            .map(|(slot, id)| entry(FolderChange::Added, id, None, Some(*slot)))
            .collect();
        let mut removed: Vec<FolderFile> = applied
            .iter()
            .filter(|r| !target.iter().any(|(_, id)| *id == r.file))
            .map(|r| entry(FolderChange::Removed, &r.file, Some(r.slot), None))
            .collect();
        let mut renumbered: Vec<FolderFile> = target
            .iter()
            .filter_map(|(slot, id)| {
                let now = slot_now(id).filter(|s| s != slot)?;
                Some(entry(FolderChange::Renumbered, id, Some(now), Some(*slot)))
            })
            .collect();
        added.sort_by_key(|f| f.to_slot);
        removed.sort_by_key(|f| f.from_slot);
        renumbered.sort_by_key(|f| f.to_slot);
        FolderSummary {
            added: added.len(),
            removed: removed.len(),
            renumbered: renumbered.len(),
            addons: root.map(|r| addons_path(r).display().to_string()),
            files: added.into_iter().chain(removed).chain(renumbered).collect(),
        }
    }

    /// What deadloader put into the game folder the selected profile goes to, by mod.
    fn game_side(&self, fallback_root: Option<&Path>) -> Vec<InGame> {
        let root = self.root_or(fallback_root);
        let installation = root.as_deref().and_then(|r| self.installation_at(r));
        pending::in_game(&self.manifest, installation, self.direction)
    }

    fn root_or(&self, fallback_root: Option<&Path>) -> Option<PathBuf> {
        self.game_root()
            .or_else(|| fallback_root.map(Path::to_path_buf))
    }

    fn installation_at(&self, root: &Path) -> Option<&InstallationState> {
        let root = root.display().to_string();
        self.manifest
            .installations
            .iter()
            .find(|i| same_root(&i.game_root, &root))
    }

    /// The selected profile with its mods, as it is now.
    pub fn profile(&self) -> Option<&Profile> {
        self.profiles.iter().find(|p| p.name == self.selected)
    }

    fn edit_profile(&mut self, change: impl FnOnce(&mut Profile)) -> Result<(), SessionError> {
        let mut profile = self
            .profile()
            .cloned()
            .ok_or_else(|| ProfileError::NotFound(self.selected.clone()))?;
        change(&mut profile);
        profiles::save(&self.profiles_dir(), &profile)?;
        if let Some(p) = self.profiles.iter_mut().find(|p| p.name == profile.name) {
            *p = profile;
        }
        Ok(())
    }

    fn reload_profiles(&mut self) -> Result<(), SessionError> {
        self.profiles = profiles::list(&self.profiles_dir())?.profiles;
        Ok(())
    }

    fn save_settings(&self) -> Result<(), SessionError> {
        if self.settings_locked {
            return Ok(());
        }
        settings::save(&self.data_dir.join("settings.json"), &self.settings)
            .map_err(SessionError::Settings)
    }

    fn mod_files(&self, mod_id: &str) -> Result<Vec<String>, SessionError> {
        self.manifest
            .mods
            .iter()
            .find(|m| m.id == mod_id)
            .map(|m| m.files.iter().map(|f| f.id.clone()).collect())
            .ok_or_else(|| SessionError::UnknownMod(mod_id.to_owned()))
    }

    fn grouping(&self, mod_id: &str) -> Result<Grouping, SessionError> {
        let m = self
            .manifest
            .mods
            .iter()
            .find(|m| m.id == mod_id)
            .ok_or_else(|| SessionError::UnknownMod(mod_id.to_owned()))?;
        Ok(self.group_files(m.files.iter()))
    }

    fn group_files<'a>(
        &self,
        files: impl Iterator<Item = &'a crate::library::ModFile>,
    ) -> Grouping {
        let indexes: Vec<FileIndex> = files
            .map(|f| {
                self.indexes.get(&f.id).cloned().unwrap_or(FileIndex {
                    id: f.id.clone(),
                    entries: Vec::new(),
                })
            })
            .collect();
        group(&indexes)
    }

    fn mod_view(&self, mod_id: &str, entry: Option<&ProfileEntry>) -> Option<ModView> {
        fn newest_successor(
            m: &crate::library::Mod,
            f: &crate::library::ModFile,
        ) -> Option<String> {
            let mut newest: Option<&str> = None;
            let mut at = f;
            // The manifest refuses successor loops; the bound only guards against a damaged one.
            for _ in 0..m.files.len() {
                let Some(crate::library::Successor::File(next)) = &at.successor else {
                    break;
                };
                let Some(file) = m.files.iter().find(|x| &x.id == next) else {
                    break;
                };
                newest = Some(&file.id);
                at = file;
            }
            newest.map(str::to_owned)
        }
        let m = self.manifest.mods.iter().find(|m| m.id == mod_id)?;
        let grouping = self.grouping(mod_id).ok()?;
        let on = entry
            .map(|e| selection::in_game_order(e, &grouping))
            .unwrap_or_default();
        Some(ModView {
            id: m.id.clone(),
            name: m.name.clone(),
            author: m.author.clone(),
            source: m.source.clone(),
            enabled: entry.is_some_and(|e| e.enabled),
            files: m
                .files
                .iter()
                .map(|f| FileView {
                    id: f.id.clone(),
                    remote_file_id: f.remote_file_id,
                    archive_name: f.archive_name.clone(),
                    inner_path: f.inner_path.clone(),
                    version: f.version.clone(),
                    len: f.len,
                    damaged: self.damaged.contains(&f.id),
                    newer_in_library: newest_successor(m, f),
                    camera: f.camera.map(|note| note.state),
                    repaired_from: f.repaired_from.clone(),
                })
                .collect(),
            variant_groups: grouping
                .variant_groups
                .iter()
                .map(|g| VariantGroupView {
                    files: g.clone(),
                    active: on.iter().filter(|f| g.contains(f)).cloned().collect(),
                })
                .collect(),
            add_ons: grouping
                .standalone
                .iter()
                .map(|f| (f.clone(), on.contains(f)))
                .collect(),
            bytes: m.files.iter().map(|f| f.len).sum(),
            pending: false,
            in_game: self.in_game_view(m),
        })
    }

    /// The files of `m` deadloader put into the selected profile's game folder.
    fn in_game_view(&self, m: &crate::library::Mod) -> Option<InGameView> {
        let installation = self.installation()?;
        let bytes: u64 = installation
            .applied
            .iter()
            .filter(|r| m.files.iter().any(|f| f.id == r.file))
            .map(|r| r.len)
            .sum();
        let any = installation
            .applied
            .iter()
            .any(|r| m.files.iter().any(|f| f.id == r.file));
        any.then_some(InGameView {
            copied: installation.copies == Some(true),
            bytes,
        })
    }

    /// The files the selected profile puts into the game, in priority order.
    fn wanted_files(&self) -> Vec<String> {
        self.profile()
            .map(|p| {
                p.entries
                    .iter()
                    .filter(|e| e.enabled)
                    .flat_map(|e| self.files_in_order(e))
                    .filter(|id| self.manifest.file(id).is_some())
                    .collect()
            })
            .unwrap_or_default()
    }

    /// The files of `entry` that are on, the one that wins what they share first.
    fn files_in_order(&self, entry: &ProfileEntry) -> Vec<String> {
        selection::files_on(entry, || self.grouping(&entry.mod_id).unwrap_or_default())
    }

    /// The game folder the selected profile uses: its own, or the one it was last applied to.
    fn installation(&self) -> Option<&crate::library::InstallationState> {
        let profile = self.profile()?;
        match &profile.game_root {
            Some(root) => self
                .manifest
                .installations
                .iter()
                .find(|i| i.game_root == *root),
            None => self
                .manifest
                .installations
                .iter()
                .find(|i| i.applied_profile.as_deref() == Some(self.selected.as_str())),
        }
    }

    /// Whether the game folder has other files than `wanted`, or the mods, or the variants of a mod, in another order.
    /// Which part of a mod comes first is not the user's choice, so another order of them (from a version that ordered
    /// them differently) is not a change to list or to apply by itself; the next apply puts it right.
    fn pending(&self, wanted: &[String]) -> bool {
        let wanted: Vec<Wanted> = wanted
            .iter()
            .filter_map(|id| {
                let (_, f) = self.manifest.file(id)?;
                Some(Wanted {
                    id: f.id.clone(),
                    source: PathBuf::new(),
                    sha256: f.sha256,
                })
            })
            .collect();
        let Ok(mut expected) = layout(&[], &wanted, self.direction) else {
            return true;
        };
        expected.sort();
        let mut applied: Vec<(u8, String)> = self
            .installation()
            .map(|i| i.applied.iter().map(|r| (r.slot, r.file.clone())).collect())
            .unwrap_or_default();
        applied.sort();
        let by_mod = |slots: Vec<(u8, String)>| {
            let mut mods: Vec<(Option<&str>, Vec<String>)> = Vec::new();
            for (_, file) in slots {
                let owner = self.manifest.file(&file).map(|(m, _)| m.id.as_str());
                match mods.last_mut() {
                    Some((last, files)) if *last == owner => files.push(file),
                    _ => mods.push((owner, vec![file])),
                }
            }
            mods
        };
        let (expected, applied) = (by_mod(expected), by_mod(applied));
        if expected == applied {
            return false;
        }
        let comparable = |mods: Vec<(Option<&str>, Vec<String>)>| -> Vec<_> {
            mods.into_iter()
                .map(|(owner, files)| {
                    let grouping = owner.and_then(|id| self.grouping(id).ok());
                    let files = selection::comparable(files, &grouping.unwrap_or_default());
                    (owner.map(str::to_owned), files)
                })
                .collect()
        };
        comparable(expected) != comparable(applied)
    }

    fn index(&mut self, ids: &[String]) {
        for id in ids {
            let Some((_, f)) = self.manifest.file(id) else {
                continue;
            };
            let path = library_path(&self.data_dir, &f.library_path);
            let read = std::fs::File::open(&path)
                .ok()
                .and_then(|file| read_index(&mut io::BufReader::new(file)).ok());
            match read {
                Some(index) => {
                    self.damaged.remove(id);
                    self.indexes.insert(
                        id.clone(),
                        FileIndex {
                            id: id.clone(),
                            entries: index
                                .entries
                                .into_iter()
                                .map(|e| (e.path, e.crc32))
                                .collect(),
                        },
                    );
                }
                None => {
                    self.damaged.insert(id.clone());
                }
            }
        }
    }

    fn free_local_id(&self) -> String {
        (1..)
            .map(|n| format!("local-{n}"))
            .find(|id| self.manifest.mods.iter().all(|m| &m.id != id))
            .expect("a free id")
    }

    fn manifest_path(&self) -> PathBuf {
        self.data_dir.join("manifest.json")
    }

    fn profiles_dir(&self) -> PathBuf {
        self.data_dir.join("profiles")
    }
}

/// The first file of each variant group and every add-on.
fn default_files(grouping: &Grouping) -> Vec<String> {
    grouping
        .variant_groups
        .iter()
        .filter_map(|g| g.first().cloned())
        .chain(grouping.standalone.iter().cloned())
        .collect()
}

/// At most this many files of a foreign folder are counted (a replays folder can be big).
const FOLDER_COUNT_LIMIT: u64 = 10_000;

/// The size and number of files of a folder, at every level, up to [`FOLDER_COUNT_LIMIT`] files.
fn folder_size(dir: &Path) -> (u64, u64) {
    let mut bytes = 0u64;
    let mut files = 0u64;
    let mut pending = vec![dir.to_path_buf()];
    while let Some(at) = pending.pop() {
        let Ok(entries) = std::fs::read_dir(&at) else {
            continue;
        };
        for entry in entries.flatten() {
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            if kind.is_dir() {
                pending.push(entry.path());
            } else {
                files += 1;
                bytes += entry.metadata().map_or(0, |m| m.len());
                if files >= FOLDER_COUNT_LIMIT {
                    return (bytes, files);
                }
            }
        }
    }
    (bytes, files)
}

/// What a foreign `pakNN_dir.vpk` holds, and whether all its data is inside it (no `pakNN_000.vpk` chunks needed).
fn summarize(path: &Path) -> Option<(VpkSummary, bool)> {
    let file = std::fs::File::open(path).ok()?;
    let index = read_index(&mut io::BufReader::new(file)).ok()?;
    let inline = index.entries.iter().all(crate::vpk::Entry::in_dir_file);
    let mut heroes: HashMap<String, usize> = HashMap::new();
    for e in &index.entries {
        let parts: Vec<&str> = e.path.split('/').collect();
        if let Some(i) = parts
            .iter()
            .position(|p| p.to_ascii_lowercase().starts_with("heroes"))
            && let Some(hero) = parts.get(i + 1).filter(|_| i + 2 < parts.len())
        {
            *heroes.entry(hero.to_ascii_lowercase()).or_default() += 1;
        }
    }
    let hero = heroes
        .into_iter()
        .max_by(|a, b| a.1.cmp(&b.1).then_with(|| b.0.cmp(&a.0)))
        .map(|(name, _)| name);
    Some((
        VpkSummary {
            entries: index.entries.len(),
            hero,
        },
        inline,
    ))
}

fn library_path(data_dir: &Path, relative: &str) -> PathBuf {
    relative
        .split('/')
        .fold(data_dir.to_path_buf(), |p, c| p.join(c))
}

/// Saves the profiles of `to` that differ from `from` (the same profiles, in the same order). When one can't be
/// saved, the ones before it are put back; one that can't be put back still names files the library has.
fn save_changed_profiles(dir: &Path, from: &[Profile], to: &[Profile]) -> io::Result<()> {
    let changed: Vec<_> = from.iter().zip(to).filter(|(a, b)| a != b).collect();
    for (i, (_, profile)) in changed.iter().enumerate() {
        if let Err(e) = profiles::save(dir, profile) {
            for (before, _) in &changed[..i] {
                let _ = profiles::save(dir, before);
            }
            return Err(match e {
                profiles::ProfileError::Io(e) => e,
                other => io::Error::other(other.to_string()),
            });
        }
    }
    Ok(())
}

fn save_io(path: &Path, manifest: &Manifest) -> io::Result<()> {
    save_manifest(path, manifest).map_err(|e| match e {
        ModelError::Io(text) => io::Error::other(text),
        other => io::Error::new(io::ErrorKind::InvalidData, other.to_string()),
    })
}

/// Distinct per call within this process and across restarts: transaction ids and backup names.
fn now_unix_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
        .unwrap_or(0)
}

fn unique_number() -> u64 {
    use std::sync::atomic::{AtomicU64, Ordering};
    static LAST: AtomicU64 = AtomicU64::new(0);
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| u64::try_from(d.as_micros()).unwrap_or(u64::MAX))
        .unwrap_or(0);
    let mut last = LAST.load(Ordering::Relaxed);
    loop {
        let next = now.max(last + 1);
        match LAST.compare_exchange(last, next, Ordering::Relaxed, Ordering::Relaxed) {
            Ok(_) => return next,
            Err(seen) => last = seen,
        }
    }
}

/// A game folder written in a profile or the manifest, if it is on a drive of this PC. Both files can be edited by
/// hand; a network or device path in them must not be read from or written to.
fn local_root(root: &str) -> Option<PathBuf> {
    crate::settings::is_local_drive_path(root).then(|| PathBuf::from(root))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::log::{FileOp, MemFileLog};
    use crate::testing::{remove_all, temp_dir, vpk};
    use crate::updates::Mapping;
    use std::path::PathBuf;
    use std::sync::Arc;

    const VANILLA: &str = "\"GameInfo\"\r\n{\r\n\tFileSystem\r\n\t{\r\n\t\tSearchPaths\r\n\t\t{\r\n\t\t\tGame\t\t\t\tcitadel\r\n\t\t\tGame\t\t\t\tcore\r\n\t\t}\r\n\t}\r\n}\r\n";

    struct Fixture {
        dir: PathBuf,
        log: Arc<MemFileLog>,
    }

    impl Fixture {
        fn new(name: &str) -> Self {
            Self {
                dir: temp_dir("session", name),
                log: Arc::new(MemFileLog::default()),
            }
        }
        fn ops(&self) -> Vec<(FileOp, String)> {
            self.log
                .events()
                .into_iter()
                .map(|(_, e)| (e.op, e.dst.or(e.src).unwrap_or_default()))
                .collect()
        }
        fn data(&self) -> PathBuf {
            self.dir.join("deadloader-data")
        }
        fn game(&self) -> PathBuf {
            let root = self.dir.join("Deadlock");
            let citadel = root.join("game").join("citadel");
            if !citadel.join("gameinfo.gi").exists() {
                std::fs::create_dir_all(&citadel).expect("game dir");
                std::fs::write(citadel.join("gameinfo.gi"), VANILLA).expect("gameinfo");
            }
            root
        }
        fn source_with(&self, name: &str, files: &[(&str, &[u8])]) -> PathBuf {
            let path = self.dir.join(name);
            std::fs::write(&path, crate::testing::vpk_with(files)).expect("source vpk");
            path
        }
        fn source(&self, name: &str, files: &[(&str, u32)]) -> PathBuf {
            let path = self.dir.join(name);
            std::fs::write(&path, vpk(files)).expect("source vpk");
            path
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            remove_all(&self.dir);
        }
    }

    fn open(f: &Fixture) -> Session {
        Session::open(&f.data(), f.log.clone())
            .expect("opened")
            .session
    }

    fn names(view: &LibraryView) -> Vec<(&str, bool)> {
        view.mods
            .iter()
            .map(|m| (m.name.as_str(), m.enabled))
            .collect()
    }

    fn haze_download(file_id: u64, file_name: &str) -> Download {
        Download {
            section: crate::library::Section::Mod,
            mod_id: 655_209,
            file_id,
            file_name: file_name.to_owned(),
            mod_name: "Haze V2".to_owned(),
            author: Some("Nyx".to_owned()),
            version: Some("2.0".to_owned()),
        }
    }

    use crate::library::CameraState;

    fn note(state: CameraState) -> CameraNote {
        CameraNote {
            rev: crate::camera::REVISION,
            state,
        }
    }

    const UNICORN: &str = "models/heroes_wip/unicorn/unicorn.vmdl_c";

    fn hero_body(rotation: [f32; 4]) -> Vec<u8> {
        use deadloader_source2::testing::{model, point};
        let pivots = [
            point("standing_pivot", "root_motion", rotation),
            point("crouching_pivot", "root_motion", rotation),
        ];
        model(&[&pivots])
    }

    /// A session with one imported skin, its camera checked the way the app does it.
    fn with_skin(f: &Fixture, body: &[u8]) -> Session {
        let mut s = open(f);
        let source = f.source_with(
            "skin.vpk",
            &[(UNICORN, body), ("materials/skin.vmat_c", b"material")],
        );
        s.import_file(&source, "Skin").expect("imported");
        let notes: Vec<(String, CameraNote)> = s
            .camera_unchecked()
            .into_iter()
            .map(|(id, path)| (id, crate::camera::check_file(&path).note))
            .collect();
        s.record_camera(&notes).expect("recorded");
        s
    }

    #[test]
    fn a_repaired_variant_keeps_its_place_among_several_and_so_does_the_way_back() {
        use deadloader_source2::testing::OLD_ROTATION;
        use std::io::Write;
        let f = Fixture::new("repair-several");
        let mut s = open(&f);
        let archive = f.dir.join("skins.zip");
        let mut w = zip::ZipWriter::new(std::fs::File::create(&archive).expect("zip"));
        let opts = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored);
        for (name, extra) in [
            ("red.vpk", b"red"),
            ("old.vpk", b"old"),
            ("tan.vpk", b"tan"),
        ] {
            let body = hero_body(OLD_ROTATION);
            let vpk = f.source_with(name, &[(UNICORN, &body), ("materials/skin.vmat_c", extra)]);
            w.start_file(name, opts).expect("entry");
            w.write_all(&std::fs::read(vpk).expect("vpk"))
                .expect("write");
        }
        w.finish().expect("finish");
        let outcome = s.import_file(&archive, "Skins").expect("imported");
        let [red, old, tan] = outcome.choices[0].as_slice() else {
            panic!("{outcome:?}");
        };
        let all = [red.clone(), old.clone(), tan.clone()];
        s.choose(&outcome.mod_id, &all).expect("chosen");
        let notes: Vec<(String, CameraNote)> = s
            .camera_unchecked()
            .into_iter()
            .map(|(id, path)| (id, crate::camera::check_file(&path).note))
            .collect();
        s.record_camera(&notes).expect("recorded");

        let repair = s.repair_camera(old, None).expect("repaired");
        assert_eq!(
            chosen(&s),
            [red.clone(), repair.repaired.clone(), tan.clone()]
        );
        s.undo_camera_repair(&repair.repaired).expect("undone");
        assert_eq!(chosen(&s), all);
        assert_eq!(s.drop_unused_camera_repairs().expect("dropped"), 1);

        // One that is used only under another is in use as well.
        let repair = s.repair_camera(old, None).expect("repaired");
        assert_eq!(s.drop_unused_camera_repairs().expect("none"), 0);
        assert!(chosen(&s).contains(&repair.repaired));
    }

    fn chosen(s: &Session) -> Vec<String> {
        let profile = s.profile().expect("profile");
        profile
            .entries
            .iter()
            .flat_map(|e| e.files().cloned())
            .collect()
    }

    #[test]
    fn repairing_a_skin_adds_a_repaired_version_and_the_profile_uses_it() {
        use deadloader_source2::testing::OLD_ROTATION;
        let f = Fixture::new("repair");
        let mut s = with_skin(&f, &hero_body(OLD_ROTATION));
        assert_eq!(chosen(&s), ["local-1-1-0"]);
        let original_path = f.data().join("library/local-1/1/0.vpk");
        let original_bytes = std::fs::read(&original_path).expect("original");

        let repair = s.repair_camera("local-1-1-0", None).expect("repaired");
        assert_eq!(repair.mod_id, "local-1");
        assert_eq!(repair.original, "local-1-1-0");
        assert_eq!(repair.repaired, "local-1-2-0");
        assert_eq!(repair.models, [UNICORN]);
        assert_eq!(repair.points, 2);

        let (_, original) = s.manifest.file("local-1-1-0").expect("original");
        assert_eq!(
            original.successor,
            Some(crate::library::Successor::File("local-1-2-0".to_owned()))
        );
        assert_eq!(original.repaired_from, None);
        let (_, repaired) = s.manifest.file("local-1-2-0").expect("repaired");
        assert_eq!(repaired.repaired_from.as_deref(), Some("local-1-1-0"));
        assert_eq!(repaired.camera, Some(note(CameraState::Current)));
        assert_eq!(repaired.archive_name, original.archive_name);
        assert_eq!(repaired.inner_path, original.inner_path);
        assert_eq!(repaired.archive_md5, original.archive_md5);
        assert_eq!(repaired.len, repair.bytes);
        assert_eq!(
            chosen(&s),
            ["local-1-2-0"],
            "the profile follows, as after an update"
        );

        // On disk: the original untouched, the repaired file a library file like any other, nothing temporary left.
        assert_eq!(
            std::fs::read(&original_path).expect("original"),
            original_bytes
        );
        let repaired_path = f.data().join("library/local-1/2/0.vpk");
        assert_eq!(
            crate::camera::check_file(&repaired_path).note.state,
            CameraState::Current
        );
        assert!(!f.data().join("repair").exists());
        assert_eq!(
            s.camera_unchecked(),
            [],
            "the repaired file needs no second look"
        );
        // The working file is in the file log like every other file operation.
        let work = f
            .data()
            .join("repair")
            .join("local-1-1-0.vpk")
            .display()
            .to_string();
        let on_work: Vec<FileOp> = f
            .ops()
            .into_iter()
            .filter(|(_, path)| *path == work)
            .map(|(op, _)| op)
            .collect();
        assert_eq!(on_work, [FileOp::Write, FileOp::Delete]);

        // The library view tells the UI what it needs: which file has the old camera, and which is the repair.
        let view = s.library();
        let files = &view.mods[0].files;
        assert_eq!(files[0].camera, Some(CameraState::Old));
        assert_eq!(files[0].newer_in_library.as_deref(), Some("local-1-2-0"));
        assert_eq!(files[0].repaired_from, None);
        assert_eq!(files[1].camera, Some(CameraState::Current));
        assert_eq!(files[1].repaired_from.as_deref(), Some("local-1-1-0"));

        // And it is all in the files: a restart sees the same.
        let reopened = open(&f);
        assert_eq!(chosen(&reopened), ["local-1-2-0"]);
        let (_, repaired) = reopened.manifest.file("local-1-2-0").expect("repaired");
        assert_eq!(repaired.repaired_from.as_deref(), Some("local-1-1-0"));
    }

    #[test]
    fn with_the_game_installed_the_repair_compares_with_the_games_models() {
        use deadloader_source2::testing::{CURRENT_ROTATION, OLD_ROTATION, model, point};
        let odd = [
            0.0,
            -std::f32::consts::FRAC_1_SQRT_2,
            0.0,
            std::f32::consts::FRAC_1_SQRT_2,
        ];
        let skin = model(&[&[
            point("standing_pivot", "root_motion", OLD_ROTATION),
            point("aim", "root_motion", odd),
        ]]);
        let games = model(&[&[
            point("standing_pivot", "root_motion", CURRENT_ROTATION),
            point("aim", "root_motion", CURRENT_ROTATION),
        ]]);
        let f = Fixture::new("repair-game");
        let root = f.game();
        let (pak_dir, pak_part) = crate::testing::vpk_in_parts(&[(UNICORN, &games)]);
        let citadel = root.join("game").join("citadel");
        std::fs::write(citadel.join("pak01_dir.vpk"), pak_dir).expect("pak");
        std::fs::write(citadel.join("pak01_000.vpk"), pak_part).expect("pak part");

        let mut s = with_skin(&f, &skin);
        // The profile has no game folder yet: the one the caller knows is used.
        let repair = s
            .repair_camera("local-1-1-0", Some(&root))
            .expect("repaired");
        assert!(repair.with_game);
        assert_eq!((repair.points, repair.aligned), (2, 1));

        s.undo_camera_repair(&repair.repaired).expect("undone");
        s.drop_unused_camera_repairs().expect("dropped");
        let alone = s.repair_camera("local-1-1-0", None).expect("repaired");
        assert!(!alone.with_game);
        assert_eq!(alone.aligned, 0);
    }

    #[test]
    fn only_a_file_with_the_old_camera_that_nothing_replaced_is_repaired() {
        use deadloader_source2::testing::{CURRENT_ROTATION, OLD_ROTATION};
        let f = Fixture::new("repair-refused");
        let mut s = with_skin(&f, &hero_body(CURRENT_ROTATION));
        let refused = |r: Result<CameraRepair, SessionError>| match r {
            Err(SessionError::NotRepairable(id)) => id,
            other => panic!("{other:?}"),
        };
        assert_eq!(refused(s.repair_camera("local-1-1-0", None)), "local-1-1-0");
        assert!(matches!(
            s.repair_camera("nope", None),
            Err(SessionError::UnknownFile(_))
        ));
        drop(s);

        let f = Fixture::new("repair-twice");
        let mut s = with_skin(&f, &hero_body(OLD_ROTATION));
        s.repair_camera("local-1-1-0", None).expect("repaired");
        assert_eq!(
            refused(s.repair_camera("local-1-1-0", None)),
            "local-1-1-0",
            "already replaced"
        );
        assert_eq!(
            refused(s.repair_camera("local-1-2-0", None)),
            "local-1-2-0",
            "the repaired file is current"
        );
        assert_eq!(s.manifest.mods[0].files.len(), 2);
    }

    #[test]
    fn a_repair_that_fails_leaves_the_library_as_it_was() {
        use deadloader_source2::testing::{
            OLD_ROTATION, Packing, Version, kv3, mesh, point, resource,
        };
        // An old body in a layout that is read but not rewritten.
        let pivots = [point("standing_pivot", "root_motion", OLD_ROTATION)];
        let block = kv3(&mesh(&pivots), Version::V4, Packing::Raw);
        let body = resource(&[(*b"MDAT", &block)]);
        let f = Fixture::new("repair-fails");
        let mut s = with_skin(&f, &body);
        let before = s.manifest.clone();
        assert!(matches!(
            s.repair_camera("local-1-1-0", None),
            Err(SessionError::Camera(
                crate::camera::RepairError::Model { .. }
            ))
        ));
        assert_eq!(s.manifest, before);
        assert_eq!(chosen(&s), ["local-1-1-0"]);
        assert!(!f.data().join("repair").exists());
        assert!(!f.data().join("library/local-1/2").exists());
    }

    #[test]
    fn taking_a_repair_back_puts_the_original_in_use_and_the_unused_copy_can_be_dropped() {
        use deadloader_source2::testing::OLD_ROTATION;
        let f = Fixture::new("repair-undo");
        let mut s = with_skin(&f, &hero_body(OLD_ROTATION));
        s.repair_camera("local-1-1-0", None).expect("repaired");
        assert_eq!(
            s.drop_unused_camera_repairs().expect("nothing to drop"),
            0,
            "the copy is in use"
        );

        assert!(matches!(
            s.undo_camera_repair("local-1-1-0"),
            Err(SessionError::NotARepair(_))
        ));
        assert_eq!(
            s.undo_camera_repair("local-1-2-0").expect("undone"),
            "local-1-1-0"
        );
        let (_, original) = s.manifest.file("local-1-1-0").expect("original");
        assert_eq!(original.successor, None);
        assert_eq!(original.camera, Some(note(CameraState::Old)));
        assert_eq!(chosen(&s), ["local-1-1-0"]);
        // The copy may still be in a game folder, so taking back does not delete it.
        assert!(s.manifest.file("local-1-2-0").is_some());
        assert!(
            matches!(
                s.undo_camera_repair("local-1-2-0"),
                Err(SessionError::NotARepair(_))
            ),
            "it is not in use any more"
        );

        assert_eq!(s.drop_unused_camera_repairs().expect("dropped"), 1);
        assert!(s.manifest.file("local-1-2-0").is_none());
        assert!(!f.data().join("library/local-1/2/0.vpk").exists());
        assert!(f.data().join("library/local-1/1/0.vpk").is_file());
        assert_eq!(s.drop_unused_camera_repairs().expect("nothing left"), 0);

        // It can be repaired again.
        let again = s
            .repair_camera("local-1-1-0", None)
            .expect("repaired again");
        assert_eq!(chosen(&s), [again.repaired]);
    }

    #[test]
    fn a_copy_left_from_a_repair_that_was_taken_back_is_used_again_instead_of_a_second_one() {
        use deadloader_source2::testing::OLD_ROTATION;
        let f = Fixture::new("repair-again");
        let mut s = with_skin(&f, &hero_body(OLD_ROTATION));
        let first = s.repair_camera("local-1-1-0", None).expect("repaired");
        s.undo_camera_repair(&first.repaired).expect("undone");

        let second = s
            .repair_camera("local-1-1-0", None)
            .expect("repaired again");
        assert_eq!(second.repaired, first.repaired, "the same file");
        assert_eq!(second.bytes, first.bytes);
        assert_eq!(s.manifest.mods[0].files.len(), 2);
        assert_eq!(chosen(&s), std::slice::from_ref(&first.repaired));
        let (_, original) = s.manifest.file("local-1-1-0").expect("original");
        assert_eq!(
            original.successor,
            Some(crate::library::Successor::File(first.repaired))
        );
    }

    #[test]
    fn a_new_library_file_waits_for_its_camera_check_until_a_note_is_recorded() {
        let f = Fixture::new("camera-due");
        let mut s = open(&f);
        assert_eq!(s.camera_unchecked(), []);
        s.import_file(&f.source("a.vpk", &[("models/a.vmdl_c", 1)]), "A")
            .expect("a");
        s.import_file(&f.source("b.vpk", &[("models/b.vmdl_c", 2)]), "B")
            .expect("b");

        let due = s.camera_unchecked();
        let ids: Vec<&str> = due.iter().map(|(id, _)| id.as_str()).collect();
        assert_eq!(ids, ["local-1-1-0", "local-2-1-0"]);
        assert_eq!(
            due[0].1,
            f.data()
                .join("library")
                .join("local-1")
                .join("1")
                .join("0.vpk")
        );
        assert!(due[0].1.is_file());

        let recorded = s
            .record_camera(&[("local-1-1-0".to_owned(), note(CameraState::Old))])
            .expect("recorded");
        assert_eq!(recorded, 1);
        let due = s.camera_unchecked();
        assert_eq!(due.len(), 1);
        assert_eq!(due[0].0, "local-2-1-0");
        let (_, file) = s.manifest.file("local-1-1-0").expect("file");
        assert_eq!(file.camera, Some(note(CameraState::Old)));

        // It is in the manifest on disk: the next start does not look at the file again.
        let reopened = open(&f);
        let ids: Vec<String> = reopened
            .camera_unchecked()
            .into_iter()
            .map(|(id, _)| id)
            .collect();
        assert_eq!(ids, ["local-2-1-0"]);
    }

    #[test]
    fn a_note_from_an_earlier_revision_of_the_check_is_due_again_and_gets_replaced() {
        let f = Fixture::new("camera-rev");
        let mut s = open(&f);
        s.import_file(&f.source("a.vpk", &[("models/a.vmdl_c", 1)]), "A")
            .expect("a");
        let earlier = CameraNote {
            rev: crate::camera::REVISION - 1,
            state: CameraState::Current,
        };
        assert_eq!(
            s.record_camera(&[("local-1-1-0".to_owned(), earlier)])
                .expect("recorded"),
            1
        );
        assert_eq!(
            s.camera_unchecked().len(),
            1,
            "an answer of the earlier check does not count"
        );

        assert_eq!(
            s.record_camera(&[("local-1-1-0".to_owned(), note(CameraState::Old))])
                .expect("recorded"),
            1
        );
        assert_eq!(s.camera_unchecked(), []);
        let (_, file) = s.manifest.file("local-1-1-0").expect("file");
        assert_eq!(file.camera, Some(note(CameraState::Old)));
    }

    #[test]
    fn recording_nothing_new_leaves_the_manifest_file_alone() {
        let f = Fixture::new("camera-idle");
        let mut s = open(&f);
        s.import_file(&f.source("a.vpk", &[("models/a.vmdl_c", 1)]), "A")
            .expect("a");
        let same = [("local-1-1-0".to_owned(), note(CameraState::Current))];
        assert_eq!(s.record_camera(&same).expect("recorded"), 1);

        let manifest = f.data().join("manifest.json");
        std::fs::remove_file(&manifest).expect("removed");
        // The same answer again, a file that left the library, and nothing at all: no reason to write.
        assert_eq!(s.record_camera(&same).expect("nothing to do"), 0);
        let gone = [("local-9-1-0".to_owned(), note(CameraState::Old))];
        assert_eq!(s.record_camera(&gone).expect("nothing to do"), 0);
        assert_eq!(s.record_camera(&[]).expect("nothing to do"), 0);
        assert!(!manifest.exists(), "the manifest was not written");
    }

    /// Says "cancelled" from question number `from` on, and counts the questions.
    struct CancelFrom {
        from: usize,
        asked: std::cell::Cell<usize>,
    }

    impl CancelFrom {
        fn question(from: usize) -> Self {
            Self {
                from,
                asked: std::cell::Cell::new(0),
            }
        }
    }

    impl Hooks for CancelFrom {
        fn cancelled(&self) -> bool {
            let n = self.asked.get();
            self.asked.set(n + 1);
            n >= self.from
        }
    }

    /// The same failing import twice: undisturbed, then with Cancel pressed after the `on_the_way` questions it asks
    /// before it fails.
    fn fail_then_cancel(
        s: &mut Session,
        source: &Path,
        on_the_way: usize,
    ) -> (SessionError, SessionError) {
        let download = haze_download(1_480_331, "haze_v2.vpk");
        let never = CancelFrom::question(usize::MAX);
        let failed = s
            .import_download_with(source, &download, &never)
            .expect_err("fails");
        assert_eq!(never.asked.get(), on_the_way + 1, "once more at the end");
        let late = CancelFrom::question(on_the_way);
        let cancelled = s
            .import_download_with(source, &download, &late)
            .expect_err("fails");
        (failed, cancelled)
    }

    fn is_cancelled(e: &SessionError) -> bool {
        matches!(
            e,
            SessionError::Import(ImportError::Archive(ArchiveError::Cancelled))
        )
    }

    #[test]
    fn a_cancelled_import_that_fails_before_the_library_has_it_is_cancelled() {
        let f = Fixture::new("cancelfail");
        let mut s = open(&f);
        let broken = f.dir.join("17.bin");
        std::fs::write(&broken, b"not a vpk").expect("source");
        let (failed, cancelled) = fail_then_cancel(&mut s, &broken, 3);
        assert!(
            matches!(failed, SessionError::Import(ImportError::NotAVpk { .. })),
            "nobody cancelled: {failed:?}"
        );
        assert!(is_cancelled(&cancelled), "{cancelled:?}");
        assert!(s.manifest().mods.is_empty());
        assert!(!f.data().join("library").join("gb-655209").exists());
    }

    #[test]
    fn an_import_that_cannot_be_saved_is_taken_back() {
        let f = Fixture::new("cancelsave");
        let mut s = open(&f);
        let source = f.source("17.bin", &[("models/haze/body.vmdl_c", 1)]);
        let folder = f.data().join("library").join("gb-655209");
        let blocker = f.data().join("manifest.json.tmp");
        std::fs::create_dir_all(&blocker).expect("the manifest can't be written");
        let (failed, cancelled) = fail_then_cancel(&mut s, &source, 4);
        assert!(!is_cancelled(&failed), "nobody cancelled: {failed:?}");
        assert!(is_cancelled(&cancelled), "{cancelled:?}");
        assert!(s.manifest().mods.is_empty());
        assert!(!folder.exists(), "no file without its mod");
        std::fs::remove_dir(&blocker).expect("unblocked");
        s.import_download(&source, &haze_download(1_480_331, "haze_v2.vpk"))
            .expect("imported");
        assert_eq!(s.manifest().mods[0].files.len(), 1);
    }

    #[test]
    fn an_update_that_could_not_be_saved_goes_on_after_a_restart() {
        let f = Fixture::new("updateretry");
        let (mut s, v1, new) = haze_v1_and_its_update(&f, "models/haze/body.vmdl_c");
        let update = ConfirmedUpdate {
            mod_id: "gb-655209".to_owned(),
            added: Vec::new(),
            mappings: vec![Mapping {
                old: v1,
                new: Some(new[0].clone()),
            }],
            version: None,
        };
        let blocker = f.data().join("profiles").join("Default.json.tmp");
        std::fs::create_dir_all(&blocker).expect("the profile can't be written");
        s.apply_update(&update).expect_err("not saved");
        drop(s);
        std::fs::remove_dir(&blocker).expect("unblocked");

        let mut s = open(&f);
        let again = s
            .import_update_file(&f.dir.join("2.bin"), &haze_download(2, "haze.vpk"))
            .expect("v2 again");
        assert_eq!(again.new_files, new, "the files that are there");
        let proposals = s.propose_update("gb-655209", 1, &new).expect("proposed");
        let mappings = proposals
            .iter()
            .map(|p| Mapping {
                old: p.old.clone(),
                new: p.new_file().map(str::to_owned),
            })
            .collect();
        s.apply_update(&ConfirmedUpdate { mappings, ..update })
            .expect("applied");
        assert_eq!(chosen(&s), new, "v2 is on instead of v1");
        assert_eq!(s.manifest().mods[0].files.len(), 2);
    }

    #[test]
    fn a_download_becomes_a_gamebanana_mod_enabled_on_top() {
        let f = Fixture::new("download");
        let mut s = open(&f);
        s.import_file(
            &f.source("old.vpk", &[("models/old/body.vmdl_c", 1)]),
            "Old",
        )
        .expect("local mod");
        // The queue keeps the archive under its task number.
        let queued = f.source("17.bin", &[("models/haze/body.vmdl_c", 1)]);
        let outcome = s
            .import_download(&queued, &haze_download(1_480_331, "haze_v2.vpk"))
            .expect("imported");
        assert_eq!(outcome.mod_id, "gb-655209");
        assert!(outcome.choices.is_empty());
        let view = s.library();
        assert_eq!(
            names(&view),
            [("Haze V2", true), ("Old", true)],
            "136: on top"
        );
        let haze = &view.mods[0];
        assert_eq!(haze.author.as_deref(), Some("Nyx"));
        assert_eq!(
            haze.source,
            Source::GameBanana {
                section: crate::library::Section::Mod,
                mod_id: 655_209
            }
        );
        assert_eq!(haze.files[0].archive_name, "haze_v2.vpk");
        assert_eq!(haze.files[0].version.as_deref(), Some("2.0"));
        let (_, file) = s.manifest.file(&haze.files[0].id).expect("file");
        assert_eq!(file.remote_file_id, Some(1_480_331));
    }

    #[test]
    fn another_file_of_the_same_mod_joins_it() {
        let f = Fixture::new("download2");
        let mut s = open(&f);
        s.import_download(
            &f.source("17.bin", &[("models/haze/body.vmdl_c", 1)]),
            &haze_download(1, "haze_pink.vpk"),
        )
        .expect("first");
        s.import_download(
            &f.source("18.bin", &[("models/haze/body.vmdl_c", 2)]),
            &haze_download(2, "haze_blue.vpk"),
        )
        .expect("second");
        let view = s.library();
        assert_eq!(view.mods.len(), 1, "one GameBanana mod (144)");
        assert_eq!(view.mods[0].files.len(), 2);
    }

    /// v1 of Haze installed and active, v2 imported as its update (D5): the old one stays active until confirmed.
    fn haze_v1_and_its_update(f: &Fixture, v2_path: &str) -> (Session, String, Vec<String>) {
        let mut s = open(f);
        s.import_download(
            &f.source("1.bin", &[("models/haze/body.vmdl_c", 1)]),
            &haze_download(1, "haze.vpk"),
        )
        .expect("v1");
        let v1 = s.manifest.mods[0].files[0].id.clone();
        let new = s
            .import_update_file(
                &f.source("2.bin", &[(v2_path, 2)]),
                &haze_download(2, "haze.vpk"),
            )
            .expect("v2");
        (s, v1, new.new_files)
    }

    #[test]
    fn an_update_file_joins_the_mod_without_being_enabled() {
        let f = Fixture::new("updatefile");
        let (s, v1, new) = haze_v1_and_its_update(&f, "models/haze/body.vmdl_c");
        assert_eq!(new.len(), 1);
        let view = s.library();
        assert_eq!(view.mods[0].files.len(), 2);
        let group = &view.mods[0].variant_groups[0];
        assert_eq!(group.active, std::slice::from_ref(&v1), "v1 stays active");
    }

    #[test]
    fn the_update_is_paired_by_its_place_in_the_archive_and_applied() {
        let f = Fixture::new("updateapply");
        let (mut s, v1, new) = haze_v1_and_its_update(&f, "models/haze/body.vmdl_c");
        let proposals = s.propose_update("gb-655209", 1, &new).expect("proposed");
        assert_eq!(
            proposals,
            [UpdateProposal {
                old: v1.clone(),
                proposed: Proposed::Pair {
                    new: new[0].clone()
                },
            }]
        );
        assert!(proposals.iter().all(UpdateProposal::is_settled));
        s.apply_update(&ConfirmedUpdate {
            mod_id: "gb-655209".to_owned(),
            added: Vec::new(),
            mappings: vec![Mapping {
                old: v1.clone(),
                new: Some(new[0].clone()),
            }],
            version: Some("2.0".to_owned()),
        })
        .expect("applied");
        // 137: the new version is active where the old one was; the old one stays (22) and knows its successor.
        let view = open(&f).library();
        assert_eq!(view.mods[0].variant_groups[0].active, new);
        let old = view.mods[0]
            .files
            .iter()
            .find(|x| x.id == v1)
            .expect("kept");
        assert_eq!(old.newer_in_library.as_deref(), Some(new[0].as_str()));
    }

    #[test]
    fn an_update_that_changes_other_game_files_needs_the_user() {
        let f = Fixture::new("updatenooverlap");
        let (mut s, v1, new) = haze_v1_and_its_update(&f, "models/haze/legs.vmdl_c");
        // Different archive layout: one file each still pairs by place; force overlap matching with two old files.
        s.import_download(
            &f.source("3.bin", &[("models/haze/hands.vmdl_c", 1)]),
            &haze_download(1, "haze.vpk"),
        )
        .expect("a second file of v1's download");
        let proposals = s.propose_update("gb-655209", 1, &new).expect("proposed");
        assert!(proposals.iter().any(|p| p.old == v1));
        assert!(
            proposals
                .iter()
                .all(|p| matches!(p.proposed, Proposed::NoOverlap)),
            "{proposals:?}"
        );
        assert!(!proposals.iter().any(UpdateProposal::is_settled));
    }

    #[test]
    fn an_old_version_shows_the_newest_one_in_the_library() {
        let f = Fixture::new("newer");
        let mut s = open(&f);
        for (n, crc) in [(1, 1), (2, 2), (3, 3)] {
            s.import_download(
                &f.source(&format!("{n}.bin"), &[("models/haze/body.vmdl_c", crc)]),
                &haze_download(n, &format!("haze_v{n}.vpk")),
            )
            .expect("imported");
        }
        let ids: Vec<String> = s.manifest.mods[0]
            .files
            .iter()
            .map(|f| f.id.clone())
            .collect();
        // v1 → v2 → v3, as two confirmed updates leave it (170).
        s.manifest.mods[0].files[0].successor =
            Some(crate::library::Successor::File(ids[1].clone()));
        s.manifest.mods[0].files[1].successor =
            Some(crate::library::Successor::File(ids[2].clone()));
        let view = s.library();
        let newer: Vec<Option<&str>> = view.mods[0]
            .files
            .iter()
            .map(|f| f.newer_in_library.as_deref())
            .collect();
        assert_eq!(newer, [Some(ids[2].as_str()), Some(ids[2].as_str()), None]);
    }

    #[test]
    fn hidden_new_files_are_remembered_across_starts() {
        let f = Fixture::new("dismiss");
        let mut s = open(&f);
        s.import_download(
            &f.source("17.bin", &[("models/haze/body.vmdl_c", 1)]),
            &haze_download(1, "haze.vpk"),
        )
        .expect("imported");
        s.dismiss_new_files("gb-655209", &[7, 8]).expect("hidden");
        s.dismiss_new_files("gb-655209", &[8, 9])
            .expect("hidden again");
        assert_eq!(
            open(&f).manifest().dismissed_new_files["gb-655209"],
            [7, 8, 9]
        );
        assert!(matches!(
            s.dismiss_new_files("gb-1", &[1]),
            Err(SessionError::UnknownMod(_))
        ));
    }

    fn listed_file(id: u64, name: &str, md5: Option<String>) -> crate::updates::RemoteFile {
        crate::updates::RemoteFile {
            id,
            file_name: name.to_owned(),
            size_bytes: 1,
            date_added: None,
            version: None,
            description: None,
            md5,
        }
    }

    const HAZE: (crate::library::Section, u64) = (crate::library::Section::Mod, 655_209);

    #[test]
    fn applying_a_switched_profile_says_which_mods_leave_the_game() {
        let f = Fixture::new("turnoff");
        let mut s = open(&f);
        s.import_file(
            &f.source("haze.vpk", &[("models/haze/body.vmdl_c", 1)]),
            "Haze",
        )
        .expect("haze");
        s.import_file(
            &f.source("seven.vpk", &[("models/seven/body.vmdl_c", 1)]),
            "Seven",
        )
        .expect("seven");
        let game = f.game();
        s.apply(&game, false).expect("applied");
        assert_eq!(
            s.apply_preview(Some(&game)),
            ApplyPreview::default(),
            "nothing waits"
        );

        // D13: another profile keeps Seven, adds Wraith and leaves Haze out.
        s.create_profile("Evening").expect("created");
        s.select_profile("Evening").expect("selected");
        s.set_enabled("local-2", true).expect("seven on");
        s.import_file(
            &f.source("wraith.vpk", &[("models/wraith/body.vmdl_c", 1)]),
            "Wraith",
        )
        .expect("wraith");
        // The new profile has no game folder yet: Apply would use the one Steam knows.
        assert_eq!(
            s.apply_preview(Some(&game)),
            ApplyPreview {
                turned_off: vec!["Haze".to_owned()],
                turned_on: vec!["Wraith".to_owned()],
            }
        );
        assert_eq!(
            s.apply_preview(None),
            ApplyPreview::default(),
            "no game folder at all"
        );
    }

    #[test]
    fn a_local_mod_is_linked_by_the_md5_of_its_archive() {
        let f = Fixture::new("linkmd5");
        let mut s = open(&f);
        // Downloaded by hand in a browser and renamed: only the md5 can tell.
        let source = f.source("my haze.vpk", &[("models/haze/body.vmdl_c", 1)]);
        let md5 = crate::fs::md5_file(&source).expect("md5");
        s.import_file(&source, "Haze").expect("imported");
        let listed = [
            listed_file(101, "haze_v2.vpk", Some(md5)),
            listed_file(102, "other.vpk", Some("00".repeat(16))),
        ];
        let report = s
            .link_mod("local-1", HAZE.0, HAZE.1, &listed)
            .expect("linked");
        assert_eq!(report.archives.len(), 1);
        assert_eq!(report.archives[0].remote_file_id, Some(101));
        assert_eq!(report.archives[0].matched_by, Some(LinkMatch::Md5));
        let reopened = open(&f);
        let m = &reopened.manifest().mods[0];
        assert_eq!(
            m.source,
            Source::GameBanana {
                section: HAZE.0,
                mod_id: HAZE.1
            }
        );
        assert_eq!(m.files[0].remote_file_id, Some(101));
    }

    #[test]
    fn without_a_matching_md5_the_archive_name_links_it() {
        let f = Fixture::new("linkname");
        let mut s = open(&f);
        s.import_file(
            &f.source("Haze_V2.vpk", &[("models/haze/body.vmdl_c", 1)]),
            "Haze",
        )
        .expect("imported");
        let listed = [
            listed_file(101, "haze_v2_ea17d.vpk", Some("11".repeat(16))),
            listed_file(102, "other.vpk", None),
        ];
        let report = s
            .link_mod("local-1", HAZE.0, HAZE.1, &listed)
            .expect("linked");
        assert_eq!(report.archives[0].remote_file_id, Some(101));
        assert_eq!(report.archives[0].matched_by, Some(LinkMatch::Name));
    }

    #[test]
    fn an_archive_nothing_matches_is_linked_by_hand() {
        let f = Fixture::new("linkhand");
        let mut s = open(&f);
        s.import_file(
            &f.source("repack.vpk", &[("models/haze/body.vmdl_c", 1)]),
            "Haze",
        )
        .expect("imported");
        let listed = [listed_file(101, "haze_v2.vpk", None)];
        let report = s
            .link_mod("local-1", HAZE.0, HAZE.1, &listed)
            .expect("linked");
        assert_eq!(report.archives[0].remote_file_id, None);
        assert_eq!(report.archives[0].matched_by, None);
        let files = report.archives[0].files.clone();
        s.link_files("local-1", &files, Some(101))
            .expect("linked by hand");
        assert_eq!(
            open(&f).manifest().mods[0].files[0].remote_file_id,
            Some(101)
        );
        // A file of another mod, or a mod that is still local, is refused.
        assert!(
            s.link_files("local-1", &["local-9-1-0".to_owned()], Some(1))
                .is_err()
        );
    }

    #[test]
    fn a_linked_mod_takes_its_later_downloads() {
        let f = Fixture::new("linkjoin");
        let mut s = open(&f);
        s.import_file(
            &f.source("haze.vpk", &[("models/haze/body.vmdl_c", 1)]),
            "Haze",
        )
        .expect("imported");
        s.link_mod(
            "local-1",
            HAZE.0,
            HAZE.1,
            &[listed_file(101, "haze.vpk", None)],
        )
        .expect("linked");
        let outcome = s
            .import_download(
                &f.source("7.bin", &[("models/haze/hands.vmdl_c", 1)]),
                &haze_download(102, "hands.vpk"),
            )
            .expect("downloaded");
        assert_eq!(
            outcome.mod_id, "local-1",
            "one library mod per GameBanana mod (144)"
        );
        assert_eq!(s.library().mods.len(), 1);
    }

    #[test]
    fn a_mod_can_be_renamed() {
        let f = Fixture::new("rename");
        let mut s = open(&f);
        s.import_file(&f.source("x.vpk", &[("models/haze/body.vmdl_c", 1)]), "x")
            .expect("imported");
        s.rename_mod("local-1", "  Haze, blue  ").expect("renamed");
        assert_eq!(open(&f).library().mods[0].name, "Haze, blue");
        assert!(s.rename_mod("local-1", "   ").is_err(), "a name is needed");
    }

    #[test]
    fn imports_keep_to_the_archive_limits_in_the_settings() {
        use std::io::Write as _;
        let f = Fixture::new("limits");
        let mut s = open(&f);
        let mut settings = s.settings().clone();
        settings.downloads.max_vpk_files = 1;
        s.update_settings(settings).expect("saved");
        let archive = f.dir.join("two.zip");
        let mut w = zip::ZipWriter::new(std::fs::File::create(&archive).expect("zip"));
        let opts = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored);
        for name in ["a/pak01_dir.vpk", "b/pak01_dir.vpk"] {
            w.start_file(name, opts).expect("entry");
            w.write_all(&vpk(&[("models/haze/body.vmdl_c", 1)]))
                .expect("write");
        }
        w.finish().expect("finish");
        let err = s.import_file(&archive, "Two").expect_err("over the limit");
        assert!(
            matches!(err, SessionError::Import(ImportError::Limit(_))),
            "{err}"
        );
    }

    #[test]
    fn sound_mods_have_their_own_ids() {
        let f = Fixture::new("downloadsound");
        let mut s = open(&f);
        let download = Download {
            section: crate::library::Section::Sound,
            ..haze_download(1, "haze.vpk")
        };
        let outcome = s
            .import_download(
                &f.source("1.bin", &[("sounds/haze/a.vsnd_c", 1)]),
                &download,
            )
            .expect("imported");
        assert_eq!(outcome.mod_id, "gb-sound-655209");
    }

    #[test]
    fn a_first_start_has_an_empty_library_and_the_default_profile() {
        let f = Fixture::new("first");
        let opened = Session::open(&f.data(), f.log.clone()).expect("opened");
        assert!(opened.notices.is_empty(), "{:?}", opened.notices);
        let s = opened.session;
        assert_eq!(s.selected_profile(), crate::profiles::DEFAULT_NAME);
        assert_eq!(
            s.profile_names(),
            [crate::profiles::DEFAULT_NAME.to_owned()]
        );
        assert!(s.library().mods.is_empty());
        assert!(f.data().join("profiles").join("Default.json").exists());
    }

    #[test]
    fn an_imported_mod_is_enabled_on_top_and_survives_a_restart() {
        let f = Fixture::new("import");
        let mut s = open(&f);
        let first = f.source("haze.vpk", &[("models/haze/body.vmdl_c", 1)]);
        let second = f.source("sounds.vpk", &[("sounds/haze/ult.vsnd_c", 2)]);
        let a = s.import_file(&first, "Haze skin").expect("imported");
        assert!(a.choices.is_empty());
        s.import_file(&second, "Haze sounds").expect("imported");

        let view = s.library();
        assert_eq!(names(&view), [("Haze sounds", true), ("Haze skin", true)]);
        assert_eq!(view.mods[1].files.len(), 1);
        assert_eq!(
            view.mods[1].files[0].len,
            vpk(&[("models/haze/body.vmdl_c", 1)]).len() as u64
        );

        let again = open(&f);
        assert_eq!(names(&again.library()), names(&view));
    }

    #[test]
    fn colour_options_in_one_archive_wait_for_a_choice() {
        let f = Fixture::new("choice");
        let mut s = open(&f);
        let archive = f.dir.join("colours.zip");
        {
            use std::io::Write;
            let mut w = zip::ZipWriter::new(std::fs::File::create(&archive).expect("zip"));
            let opts = zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Stored);
            for (name, crc) in [("red.vpk", 1), ("blue.vpk", 2)] {
                w.start_file(name, opts).expect("entry");
                w.write_all(&vpk(&[("models/haze/body.vmdl_c", crc)]))
                    .expect("write");
            }
            w.finish().expect("finish");
        }
        let imported = s.import_file(&archive, "Haze colours").expect("imported");
        assert_eq!(imported.choices.len(), 1);
        assert_eq!(imported.choices[0].len(), 2);
        // Until the user picks, the mod is in the library but off.
        assert_eq!(names(&s.library()), [("Haze colours", false)]);

        let blue = imported.choices[0][1].clone();
        s.choose(&imported.mod_id, std::slice::from_ref(&blue))
            .expect("chosen");
        let view = s.library();
        assert!(view.mods[0].enabled);
        assert_eq!(view.mods[0].variant_groups.len(), 1);
        assert_eq!(
            view.mods[0].variant_groups[0].active,
            std::slice::from_ref(&blue)
        );
    }

    /// Two files of one mod that belong together: a hero's costume and the hero's helpers in the same one. They share
    /// a texture of the author and one the mod tools add to every package.
    const COSTUME: &[(&str, u32)] = &[
        ("models/heroes/rem/rem.vmdl_c", 1),
        ("models/heroes/rem/materials/coat.vtex_c", 1),
        ("models/heroes/rem/materials/hair.vmat_c", 1),
        ("materials/default/default_mask_tga_1.vtex_c", 1),
    ];
    const HELPERS: &[(&str, u32)] = &[
        ("models/abilities/rem/helper.vmdl_c", 2),
        ("models/heroes/rem/materials/hair.vmat_c", 2),
        ("materials/default/default_mask_tga_1.vtex_c", 2),
    ];
    const REM: &str = "gb-655209";

    fn download_part(s: &mut Session, f: &Fixture, id: u64, files: &[(&str, u32)]) -> String {
        let outcome = s
            .import_download(
                &f.source(&format!("{id}.bin"), files),
                &haze_download(id, &format!("part{id}.vpk")),
            )
            .expect("downloaded");
        assert!(outcome.choices.is_empty(), "no question");
        outcome.new_files[0].clone()
    }

    fn zip_of(f: &Fixture, name: &str, files: &[(&str, &[(&str, u32)])]) -> PathBuf {
        use std::io::Write;
        let path = f.dir.join(name);
        let mut w = zip::ZipWriter::new(std::fs::File::create(&path).expect("zip"));
        let opts = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored);
        for (inner, content) in files {
            w.start_file(*inner, opts).expect("entry");
            w.write_all(&vpk(content)).expect("write");
        }
        w.finish().expect("finish");
        path
    }

    /// The library as 0.2.2 left it: it took the two files for variants, and the costume was the chosen one. The
    /// helpers were downloaded first. Returns the ids of the costume and the helpers.
    fn saved_as_variants(f: &Fixture) -> (Session, String, String) {
        let mut s = open(f);
        let helpers = download_part(&mut s, f, 1, HELPERS);
        let costume = download_part(&mut s, f, 2, COSTUME);
        let chosen = costume.clone();
        s.edit_profile(|p| {
            p.entries[0].variants = vec![chosen];
            p.entries[0].add_ons = Vec::new();
        })
        .expect("saved");
        (open(f), costume, helpers)
    }

    fn parts(s: &Session) -> Vec<(String, bool)> {
        let view = s.library();
        let m = view.mods.iter().find(|m| m.id == REM).expect("the mod");
        assert!(m.variant_groups.is_empty());
        m.add_ons.clone()
    }

    fn placed(game: &Path) -> Vec<Vec<u8>> {
        (1..=3)
            .map_while(|n| std::fs::read(addons(game).join(format!("pak0{n}_dir.vpk"))).ok())
            .collect()
    }

    #[test]
    fn a_choice_saved_before_the_files_became_parts_is_kept() {
        let f = Fixture::new("legacyparts");
        let (_, costume, helpers) = saved_as_variants(&f);
        let on_disk = || {
            std::fs::read_dir(f.data().join("profiles"))
                .expect("profiles")
                .map(|e| std::fs::read(e.expect("entry").path()).expect("profile"))
                .collect::<Vec<_>>()
        };
        let saved = on_disk();
        let mut s = open(&f);
        assert_eq!(parts(&s), [(costume.clone(), true), (helpers, false)]);
        assert_eq!(on_disk(), saved, "looking changes nothing");
        s.apply(&f.game(), false).expect("applied");
        assert_eq!(placed(&f.game()), [vpk(COSTUME)]);

        let mut s = open(&f);
        let view = s.library();
        assert!(!view.pending);
        assert_eq!(view.pending_count, 0);
        // The mod's own switch keeps the choice too.
        s.set_enabled(REM, false).expect("off");
        s.set_enabled(REM, true).expect("on");
        assert_eq!(chosen(&s), [costume]);
        s.move_mod(REM, 0).expect("moved");
        assert!(!s.library().pending, "still what the game has");
    }

    #[test]
    fn the_other_part_can_be_switched_on_and_off_again() {
        let f = Fixture::new("partswitch");
        let (mut s, costume, helpers) = saved_as_variants(&f);
        let game = f.game();
        s.apply(&game, false).expect("applied");

        s.switch_part(REM, &helpers, true).expect("on");
        assert_eq!(
            parts(&s),
            [(costume.clone(), true), (helpers.clone(), true)]
        );
        let pending = s.pending_view(None);
        assert_eq!(pending.changes.len(), 1);
        assert_eq!(
            pending.changes[0].change,
            pending::Change::Variant {
                from: Vec::new(),
                to: vec![helpers.clone()]
            }
        );
        // Taken back, and on again.
        s.revert_pending(REM, Aspect::Files, None).expect("back");
        assert_eq!(
            parts(&s),
            [(costume.clone(), true), (helpers.clone(), false)]
        );
        assert!(!s.library().pending);
        s.switch_part(REM, &helpers, true).expect("on");
        s.apply(&game, false).expect("applied");
        // The costume, the bigger one, wins the texture they share; no conflict is shown inside the mod.
        assert_eq!(placed(&game), [vpk(COSTUME), vpk(HELPERS)]);
        assert!(s.library().conflicts.is_empty());
        assert!(!s.library().pending);

        s.switch_part(REM, &helpers, false).expect("off");
        s.apply(&game, false).expect("applied");
        assert_eq!(placed(&game), [vpk(COSTUME)]);
    }

    #[test]
    fn switching_the_last_part_off_switches_the_mod_off_and_remembers_it() {
        let f = Fixture::new("lastpart");
        let (mut s, costume, helpers) = saved_as_variants(&f);
        s.switch_part(REM, &costume, false).expect("off");
        assert!(!s.library().mods[0].enabled);
        assert_eq!(parts(&s), [(costume.clone(), true), (helpers, false)]);
        s.set_enabled(REM, true).expect("on");
        assert_eq!(chosen(&s), [costume]);
        assert!(matches!(
            s.switch_part(REM, "nope", false),
            Err(SessionError::UnknownFile(_))
        ));
    }

    #[test]
    fn a_part_of_a_mod_the_profile_does_not_use_brings_the_whole_mod() {
        let f = Fixture::new("partunused");
        let (mut s, costume, helpers) = saved_as_variants(&f);
        s.create_profile("Evening").expect("created");
        s.select_profile("Evening").expect("selected");
        s.switch_part(REM, &helpers, false).expect("nothing to do");
        assert!(chosen(&s).is_empty());
        s.switch_part(REM, &helpers, true).expect("on");
        assert!(s.library().mods[0].enabled);
        assert_eq!(chosen(&s), [costume, helpers]);
    }

    #[test]
    fn a_new_mod_of_two_parts_has_both_on_without_a_question() {
        // The same files win in every order of download and from one archive.
        for (name, order) in [("ab", [COSTUME, HELPERS]), ("ba", [HELPERS, COSTUME])] {
            let f = Fixture::new(&format!("freshparts{name}"));
            let mut s = open(&f);
            for (id, files) in (1..).zip(order) {
                download_part(&mut s, &f, id, files);
            }
            assert!(parts(&s).iter().all(|(_, on)| *on));
            s.apply(&f.game(), false).expect("applied");
            assert_eq!(placed(&f.game()), [vpk(COSTUME), vpk(HELPERS)], "{name}");
        }
        let f = Fixture::new("freshpartszip");
        let mut s = open(&f);
        let archive = zip_of(&f, "rem.zip", &[("b.vpk", HELPERS), ("a.vpk", COSTUME)]);
        let outcome = s.import_file(&archive, "Rem").expect("imported");
        assert!(outcome.choices.is_empty());
        s.apply(&f.game(), false).expect("applied");
        assert_eq!(placed(&f.game()), [vpk(COSTUME), vpk(HELPERS)]);
    }

    #[test]
    fn mods_that_share_only_stock_textures_do_not_conflict() {
        let f = Fixture::new("stock");
        let mut s = open(&f);
        for (name, hero) in [("a.vpk", 1), ("b.vpk", 2)] {
            let model = format!("models/heroes/h{hero}/body.vmdl_c");
            let src = f.source(
                name,
                &[
                    (model.as_str(), 1),
                    ("materials/default/default_mask_tga_1.vtex_c", hero),
                ],
            );
            s.import_file(&src, name).expect("imported");
        }
        assert!(s.library().conflicts.is_empty());
    }

    #[test]
    fn a_profile_exported_before_the_files_became_parts_imports_with_the_same_files_on() {
        let f = Fixture::new("partsexport");
        let (mut s, costume, helpers) = saved_as_variants(&f);
        let before = s
            .export_profile(crate::profiles::DEFAULT_NAME)
            .expect("exported");
        assert!(before.contains("\"variant\""), "the role 0.2.2 wrote");
        s.import_profile(&before).expect("imported");
        assert_eq!(
            parts(&s),
            [(costume.clone(), true), (helpers.clone(), false)]
        );

        s.switch_part(REM, &helpers, true).expect("on");
        let name = s.selected_profile().to_owned();
        let after = s.export_profile(&name).expect("exported");
        s.import_profile(&after).expect("imported");
        assert_eq!(chosen(&s), [costume, helpers]);
    }

    fn update_part(
        s: &mut Session,
        f: &Fixture,
        id: u64,
        old: &str,
        files: &[(&str, u32)],
    ) -> String {
        let new = s
            .import_update_file(
                &f.source(&format!("{id}.bin"), files),
                &haze_download(id, &format!("part{id}.vpk")),
            )
            .expect("update file")
            .new_files
            .remove(0);
        s.apply_update(&ConfirmedUpdate {
            mod_id: REM.to_owned(),
            added: Vec::new(),
            mappings: vec![Mapping {
                old: old.to_owned(),
                new: Some(new.clone()),
            }],
            version: None,
        })
        .expect("updated");
        new
    }

    #[test]
    fn an_update_of_one_part_leaves_the_other_as_it_was() {
        let f = Fixture::new("partsupdate");
        let (mut s, costume, helpers) = saved_as_variants(&f);
        let costume_2 = update_part(
            &mut s,
            &f,
            3,
            &costume,
            &[COSTUME, &[("a/new", 1)]].concat(),
        );
        assert_eq!(
            chosen(&s),
            std::slice::from_ref(&costume_2),
            "helpers stay off"
        );
        s.switch_part(REM, &helpers, true).expect("on");

        let helpers_2 = update_part(
            &mut s,
            &f,
            4,
            &helpers,
            &[HELPERS, &[("b/new", 1)]].concat(),
        );
        assert_eq!(chosen(&s), [costume_2.clone(), helpers_2.clone()]);
        let view = s.library();
        let active: Vec<_> = view.mods[0]
            .variant_groups
            .iter()
            .flat_map(|g| g.active.clone())
            .collect();
        assert_eq!(active, [costume_2, helpers_2]);
        assert!(view.mods[0].add_ons.is_empty());
        assert_eq!(chosen(&open(&f)).len(), 2, "saved");
    }

    #[test]
    fn an_update_of_one_part_does_not_change_which_part_wins() {
        let bigger: Vec<(String, u32)> = (0..9).map(|n| (format!("b/{n}"), 1)).collect();
        let bigger: Vec<(&str, u32)> = bigger.iter().map(|(p, c)| (p.as_str(), *c)).collect();
        for (name, extra) in [("same", &[][..]), ("bigger", &bigger[..])] {
            let f = Fixture::new(&format!("partswin{name}"));
            let game = f.game();
            let mut s = open(&f);
            let helpers = download_part(&mut s, &f, 1, HELPERS);
            let costume = download_part(&mut s, &f, 2, COSTUME);
            s.apply(&game, false).expect("applied");
            assert_eq!(placed(&game), [vpk(COSTUME), vpk(HELPERS)]);

            let new = [
                &[("models/abilities/rem/helper.vmdl_c", 9)],
                &HELPERS[1..],
                extra,
            ]
            .concat();
            let helpers_2 = update_part(&mut s, &f, 3, &helpers, &new);
            assert!(s.library().pending);
            s.apply(&game, false).expect("applied");
            assert_eq!(placed(&game), [vpk(COSTUME), vpk(&new)], "{name}");
            assert!(!s.library().pending);

            // Nor does the next edit of the mod.
            s.switch_part(REM, &helpers_2, true).expect("on already");
            s.switch_variant(REM, &helpers).expect("the old version");
            s.apply(&game, false).expect("applied");
            assert_eq!(placed(&game), [vpk(COSTUME), vpk(HELPERS)], "{name}");
            assert_eq!(s.wanted_files(), [costume, helpers]);
        }
    }

    #[test]
    fn a_profile_applied_with_another_order_inside_a_mod_has_nothing_pending() {
        // Before, the chosen variant always came first; now the files go in the order of the grouping.
        let f = Fixture::new("partsorder");
        let mut s = open(&f);
        download_part(&mut s, &f, 1, &[("sounds/rem/q.vsnd_c", 1)]);
        download_part(&mut s, &f, 2, COSTUME);
        let red = download_part(&mut s, &f, 3, COSTUME_2);
        s.apply(&f.game(), false).expect("applied");
        let applied = &mut s.manifest.installations[0].applied;
        assert_eq!(applied.len(), 2);
        assert_eq!(applied[1].file, red, "the grouping's order");
        let slots = (applied[0].slot, applied[1].slot);
        (applied[1].slot, applied[0].slot) = slots;
        save_manifest(&s.manifest_path(), &s.manifest).expect("saved");

        let s = open(&f);
        let view = s.library();
        assert!(!view.pending);
        assert_eq!(view.pending_count, 0);
        assert!(s.pending_view(None).changes.is_empty());
    }

    const COSTUME_2: &[(&str, u32)] = &[("models/heroes/rem/rem.vmdl_c", 3)];

    #[test]
    fn choosing_a_variant_later_does_not_switch_on_a_part_that_was_off() {
        let f = Fixture::new("partschoose");
        let (mut s, _, helpers) = saved_as_variants(&f);
        let archive = zip_of(
            &f,
            "colours.zip",
            &[
                ("red.vpk", COSTUME_2),
                ("blue.vpk", &[("models/heroes/rem/rem.vmdl_c", 4)]),
                ("sounds.vpk", &[("sounds/rem/q.vsnd_c", 1)]),
            ],
        );
        let outcome = s
            .import_download(&archive, &haze_download(3, "colours.zip"))
            .expect("downloaded");
        assert_eq!(outcome.choices.len(), 1);
        let [red, _, sounds] = outcome.new_files.as_slice() else {
            panic!("{outcome:?}");
        };
        s.choose(REM, std::slice::from_ref(red)).expect("chosen");
        assert_eq!(chosen(&s), [red.clone(), sounds.clone()]);
        assert!(!chosen(&s).contains(&helpers));
    }

    /// A costume in three colours that differ in what else they change, and a part. All were downloaded one by one, so
    /// the last colour is on.
    const RED: &[(&str, u32)] = &[("models/heroes/rem/rem.vmdl_c", 11), ("a/red", 1)];
    const BLUE: &[(&str, u32)] = &[("models/heroes/rem/rem.vmdl_c", 12), ("a/blue", 1)];
    const GREEN: &[(&str, u32)] = &[("models/heroes/rem/rem.vmdl_c", 13)];
    const SOUNDS: &[(&str, u32)] = &[("sounds/rem/q.vsnd_c", 1)];

    fn three_colours(f: &Fixture) -> (Session, [String; 3], String) {
        let mut s = open(f);
        let colours = [(1, RED), (2, BLUE), (3, GREEN)];
        let colours = colours.map(|(id, files)| download_part(&mut s, f, id, files));
        let sounds = download_part(&mut s, f, 4, SOUNDS);
        (s, colours, sounds)
    }

    fn active(s: &Session) -> Vec<String> {
        s.library().mods[0].variant_groups[0].active.clone()
    }

    #[test]
    fn several_variants_are_on_at_once_in_the_order_the_user_gives() {
        let f = Fixture::new("several");
        let (mut s, [red, blue, green], sounds) = three_colours(&f);
        let game = f.game();
        assert_eq!(active(&s), std::slice::from_ref(&green));
        s.switch_variants(REM, &[red.clone(), blue.clone()])
            .expect("both");
        for s in [&s, &open(&f)] {
            assert_eq!(active(s), [red.clone(), blue.clone()]);
            assert_eq!(s.library().mods[0].add_ons, [(sounds.clone(), true)]);
        }
        s.apply(&game, false).expect("applied");
        assert_eq!(placed(&game), [vpk(RED), vpk(BLUE), vpk(SOUNDS)]);
        assert!(!s.library().pending);
        assert!(s.library().conflicts.is_empty(), "not between mods");

        // Another order waits to be applied, and changes the game.
        s.switch_variants(REM, &[blue.clone(), red.clone()])
            .expect("the other way round");
        let view = s.library();
        assert!(view.pending && view.mods[0].pending);
        assert_eq!(view.pending_count, 1);
        let pending = s.pending_view(None);
        assert_eq!(
            pending.changes[0].change,
            pending::Change::VariantOrder {
                files: vec![blue.clone(), red.clone()]
            }
        );
        assert_eq!(pending.folder.renumbered, 2);
        s.apply(&game, false).expect("applied");
        assert_eq!(placed(&game), [vpk(BLUE), vpk(RED), vpk(SOUNDS)]);
        assert!(!s.library().pending);

        // One again: the top one.
        s.switch_variants(REM, std::slice::from_ref(&blue))
            .expect("one");
        s.apply(&game, false).expect("applied");
        assert_eq!(placed(&game), [vpk(BLUE), vpk(SOUNDS)]);
        assert!(matches!(
            s.switch_variants(REM, &[blue.clone(), "nope".into()]),
            Err(SessionError::UnknownFile(_))
        ));
        s.switch_variants(REM, &[]).expect("nothing to do");
        assert_eq!(active(&s), [blue]);
    }

    #[test]
    fn another_order_of_variants_can_be_taken_back_in_every_way() {
        let f = Fixture::new("severalundo");
        let (mut s, [red, blue, _], _) = three_colours(&f);
        let before = [red.clone(), blue.clone()];
        s.switch_variants(REM, &before).expect("both");
        s.apply(&f.game(), false).expect("applied");
        let swapped = [blue, red];

        s.switch_variants(REM, &swapped).expect("swapped");
        s.revert_pending(REM, Aspect::Files, None).expect("back");
        assert_eq!(active(&s), before);
        assert!(!s.library().pending);

        s.switch_variants(REM, &swapped).expect("swapped");
        s.discard_pending(None).expect("discarded");
        assert_eq!(active(&s), before);

        // Off and on with one of them alone, then what the game has.
        s.switch_variants(REM, &swapped[..1]).expect("one");
        s.set_enabled(REM, false).expect("off");
        s.revert_pending(REM, Aspect::Enabled, None).expect("back");
        assert_eq!(active(&s), before);
        assert!(!s.library().pending);

        // The Undo of what went in after the game closed.
        let as_in_game = s.profile_matching_game(None).expect("a profile");
        s.switch_variants(REM, &swapped).expect("swapped");
        s.apply(&f.game(), false).expect("applied");
        s.restore_profile(&as_in_game).expect("undone");
        assert_eq!(active(&s), before);
    }

    #[test]
    fn switching_variants_off_one_by_one_ends_with_the_mod_off() {
        let f = Fixture::new("severaloff");
        let (mut s, [red, blue, _], sounds) = three_colours(&f);
        s.switch_variants(REM, &[red.clone(), blue.clone()])
            .expect("both");
        s.switch_part(REM, &red, false).expect("off");
        assert_eq!(active(&s), std::slice::from_ref(&blue));
        s.switch_part(REM, &sounds, false).expect("off");
        assert!(s.library().mods[0].enabled);
        s.switch_part(REM, &blue, false).expect("the last one");
        assert!(!s.library().mods[0].enabled);
        assert_eq!(active(&s), std::slice::from_ref(&blue), "remembered");

        // With a part on, a mod can do without any of its variants.
        s.set_enabled(REM, true).expect("on");
        s.switch_part(REM, &sounds, true).expect("on");
        s.switch_part(REM, &blue, false).expect("off");
        assert!(active(&s).is_empty());
        assert_eq!(chosen(&s), [sounds]);
        assert!(s.library().mods[0].enabled);
        s.switch_variants(REM, std::slice::from_ref(&red))
            .expect("on");
        assert_eq!(active(&s), [red]);
    }

    #[test]
    fn variants_of_a_mod_that_is_off_or_not_in_the_profile() {
        let f = Fixture::new("severalunused");
        let (mut s, [red, blue, _], _) = three_colours(&f);
        let both = [red, blue];
        s.set_enabled(REM, false).expect("off");
        s.switch_variants(REM, &both).expect("both");
        assert!(!s.library().mods[0].enabled, "it stays off");
        assert_eq!(active(&s), both);
        s.create_profile("Evening").expect("created");
        s.select_profile("Evening").expect("selected");
        assert!(active(&s).is_empty());
        s.switch_variants(REM, &both).expect("both");
        assert!(s.library().mods[0].enabled);
        assert_eq!(active(&s), both);
    }

    #[test]
    fn a_choice_after_an_install_can_be_several_in_order() {
        let f = Fixture::new("severalchoice");
        let mut s = open(&f);
        let archive = zip_of(
            &f,
            "colours.zip",
            &[("red.vpk", RED), ("blue.vpk", BLUE), ("green.vpk", GREEN)],
        );
        let outcome = s.import_file(&archive, "Rem").expect("imported");
        let [red, blue, green] = outcome.choices[0].as_slice() else {
            panic!("{outcome:?}");
        };
        s.choose(&outcome.mod_id, &[green.clone(), red.clone()])
            .expect("chosen");
        assert_eq!(active(&s), [green.clone(), red.clone()]);
        // A later choice is exactly what it says.
        s.choose(&outcome.mod_id, std::slice::from_ref(blue))
            .expect("chosen");
        assert_eq!(active(&s), std::slice::from_ref(blue));
    }

    #[test]
    fn a_file_downloaded_later_goes_on_top_of_several_variants() {
        let f = Fixture::new("severalmore");
        let (mut s, [red, blue, _], _) = three_colours(&f);
        s.switch_variants(REM, &[red.clone(), blue.clone()])
            .expect("both");
        let new = download_part(&mut s, &f, 5, &[("models/heroes/rem/rem.vmdl_c", 15)]);
        assert_eq!(active(&s), [new, red, blue]);
    }

    #[test]
    fn a_new_version_takes_the_place_of_the_old_one_among_several_variants() {
        let f = Fixture::new("severalupdate");
        let (mut s, [red, blue, green], _) = three_colours(&f);
        s.switch_variants(REM, &[red.clone(), blue.clone(), green.clone()])
            .expect("all");
        let blue_2 = update_part(&mut s, &f, 5, &blue, &[BLUE, &[("a/more", 1)]].concat());
        assert_eq!(active(&s), [red.clone(), blue_2.clone(), green.clone()]);
        let red_2 = update_part(&mut s, &f, 6, &red, &[RED, &[("a/more", 2)]].concat());
        assert_eq!(active(&s), [red_2.clone(), blue_2.clone(), green.clone()]);
        assert_eq!(active(&open(&f)), active(&s), "saved");

        // Back to the old version, and to the new one again.
        s.switch_variant(REM, &blue).expect("the old one");
        assert_eq!(active(&s), [red_2.clone(), blue.clone(), green.clone()]);
        s.switch_variant(REM, &blue_2).expect("the new one");
        assert_eq!(active(&s), [red_2.clone(), blue_2.clone(), green.clone()]);

        // Without the new version, the one before it is back in its place; without both, the next one is on top.
        delete(&mut s, &[&red_2]).expect("deleted");
        assert_eq!(active(&s), [red.clone(), blue_2.clone(), green.clone()]);
        delete(&mut s, &[&red]).expect("deleted");
        for s in [&s, &open(&f)] {
            assert_eq!(active(s), [blue_2.clone(), green.clone()]);
            let entry = &s.profile().expect("profile").entries[0];
            assert_eq!(entry.variants, std::slice::from_ref(&blue_2), "for 0.2.2");
        }
    }

    #[test]
    fn several_variants_travel_with_an_exported_profile() {
        let f = Fixture::new("severalexport");
        let (mut s, [red, blue, green], _) = three_colours(&f);
        s.switch_variants(REM, &[blue.clone(), green.clone(), red.clone()])
            .expect("all");
        let text = s
            .export_profile(crate::profiles::DEFAULT_NAME)
            .expect("exported");
        s.import_profile(&text).expect("imported");
        assert_ne!(s.selected_profile(), crate::profiles::DEFAULT_NAME);
        assert_eq!(active(&s), [blue.clone(), green.clone(), red.clone()]);

        // The PC it comes to has no top one: the next one is.
        delete(&mut s, &[&blue]).expect("deleted");
        s.import_profile(&text).expect("imported");
        assert_eq!(active(&s), [green.clone(), red]);
        let entry = &s.profile().expect("profile").entries[0];
        assert_eq!(entry.variants, [green]);
    }

    #[test]
    fn a_profile_saved_with_two_files_of_a_group_uses_the_first() {
        let f = Fixture::new("severallegacy");
        let (mut s, [red, blue, _], sounds) = three_colours(&f);
        let both = vec![blue.clone(), red];
        s.edit_profile(|p| p.entries[0].variants = both)
            .expect("saved");
        let mut s = open(&f);
        assert_eq!(active(&s), std::slice::from_ref(&blue));
        s.apply(&f.game(), false).expect("applied");
        assert_eq!(placed(&f.game()), [vpk(BLUE), vpk(SOUNDS)]);
        assert!(!s.library().pending);
        s.switch_part(REM, &sounds, false).expect("an edit");
        assert_eq!(chosen(&s), [blue]);
    }

    #[test]
    fn switching_a_mod_off_keeps_its_place_and_order_can_change() {
        let f = Fixture::new("order");
        let mut s = open(&f);
        for (file, name, path) in [
            ("a.vpk", "A", "models/a/x.vmdl_c"),
            ("b.vpk", "B", "models/b/x.vmdl_c"),
            ("c.vpk", "C", "models/c/x.vmdl_c"),
        ] {
            let src = f.source(file, &[(path, 1)]);
            s.import_file(&src, name).expect("imported");
        }
        assert_eq!(names(&s.library()), [("C", true), ("B", true), ("A", true)]);
        let b = s.library().mods[1].id.clone();
        s.set_enabled(&b, false).expect("off");
        assert_eq!(
            names(&s.library()),
            [("C", true), ("B", false), ("A", true)]
        );
        s.move_mod(&b, 0).expect("moved");
        assert_eq!(
            names(&open(&f).library()),
            [("B", false), ("C", true), ("A", true)]
        );
    }

    #[test]
    fn conflicts_between_enabled_mods_are_shown_with_the_winner_first() {
        let f = Fixture::new("conflict");
        let mut s = open(&f);
        let old = f.source("old.vpk", &[("models/yamato/body.vmdl_c", 1)]);
        let new = f.source("new.vpk", &[("models/yamato/body.vmdl_c", 2)]);
        s.import_file(&old, "Old").expect("imported");
        s.import_file(&new, "New").expect("imported");
        let view = s.library();
        assert_eq!(view.conflicts.len(), 1);
        assert_eq!(view.conflicts[0].winner_mod, view.mods[0].id);
        assert_eq!(view.conflicts[0].loser_mod, view.mods[1].id);
        assert_eq!(view.conflicts[0].paths, ["models/yamato/body.vmdl_c"]);
    }

    #[test]
    fn applying_puts_the_files_into_the_game_and_adds_our_line() {
        let f = Fixture::new("apply");
        let mut s = open(&f);
        let src = f.source("haze.vpk", &[("models/haze/body.vmdl_c", 1)]);
        s.import_file(&src, "Haze").expect("imported");
        let game = f.game();
        let applied = s.apply(&game, false).expect("applied");
        assert!(applied.changed);
        assert!(matches!(applied.gameinfo, GuardOutcome::Added { .. }));
        let addons = game.join("game").join("citadel").join("addons");
        assert_eq!(
            std::fs::read(addons.join("pak01_dir.vpk")).expect("placed"),
            vpk(&[("models/haze/body.vmdl_c", 1)])
        );
        let gameinfo =
            std::fs::read_to_string(game.join("game").join("citadel").join("gameinfo.gi"))
                .expect("gameinfo");
        assert!(gameinfo.contains("citadel/addons"));
        let view = s.library();
        assert_eq!(
            view.applied_profile.as_deref(),
            Some(crate::profiles::DEFAULT_NAME)
        );
        assert!(!view.pending, "nothing left to apply");

        // Switching the mod off is now a pending change until it is applied again.
        let id = view.mods[0].id.clone();
        s.set_enabled(&id, false).expect("off");
        assert!(s.library().pending);
        s.apply(&game, false).expect("applied");
        assert!(!addons.join("pak01_dir.vpk").exists());
    }

    #[test]
    fn a_game_folder_that_is_gone_is_not_recreated() {
        let f = Fixture::new("gone");
        let mut s = open(&f);
        let src = f.source("haze.vpk", &[("models/haze/body.vmdl_c", 1)]);
        s.import_file(&src, "Haze").expect("imported");
        // Steam moved the game, or its drive is unplugged: the folder the profile remembers has no gameinfo.gi.
        let gone = f.dir.join("Deadlock");
        let err = s.apply(&gone, false).expect_err("no game there");
        assert!(
            matches!(err, SessionError::GameNotFound(ref p) if p == &gone),
            "{err}"
        );
        assert_eq!(err.user_message().id, MessageId::E2);
        assert!(!gone.exists(), "nothing was created");
        assert!(s.library().applied_profile.is_none());
    }

    #[test]
    fn the_game_folder_is_remembered_by_the_profile_after_applying() {
        let f = Fixture::new("root");
        let mut s = open(&f);
        assert_eq!(s.game_root(), None, "nothing chosen yet");
        let game = f.game();
        s.apply(&game, false).expect("applied");
        assert_eq!(s.game_root(), Some(game.clone()));
        assert_eq!(open(&f).game_root(), Some(game));
    }

    #[test]
    fn files_put_into_the_library_and_the_game_are_logged() {
        let f = Fixture::new("logged");
        let mut s = open(&f);
        let src = f.source("haze.vpk", &[("models/haze/body.vmdl_c", 1)]);
        s.import_file(&src, "Haze").expect("imported");
        let ops = f.ops();
        assert!(
            ops.iter().any(|(op, dst)| *op == FileOp::Copy
                && dst.contains("library")
                && dst.ends_with("0.vpk")),
            "{ops:?}"
        );
        s.apply(&f.game(), false).expect("applied");
        let ops = f.ops();
        // Two-phase: linked under a temporary name in addons, then renamed into its slot.
        assert!(
            ops.iter()
                .any(|(op, dst)| matches!(op, FileOp::Hardlink | FileOp::Copy)
                    && dst.contains("addons")),
            "{ops:?}"
        );
        assert!(
            ops.iter()
                .any(|(op, dst)| *op == FileOp::Rename && dst.ends_with("pak01_dir.vpk")),
            "{ops:?}"
        );
        assert!(
            ops.iter()
                .any(|(op, dst)| *op == FileOp::Rename && dst.ends_with("gameinfo.gi")),
            "{ops:?}"
        );
        assert!(
            f.log
                .events()
                .iter()
                .all(|(_, e)| e.result == crate::log::Outcome::Ok),
            "a normal apply logs no failures: {ops:?}"
        );
    }

    #[test]
    fn the_file_operations_of_one_apply_carry_one_change_id() {
        let f = Fixture::new("txn");
        let mut s = open(&f);
        let src = f.source("haze.vpk", &[("models/haze/body.vmdl_c", 1)]);
        s.import_file(&src, "Haze").expect("imported");
        let imported = f.log.events().len();
        s.apply(&f.game(), false).expect("applied");
        let events = f.log.events();
        assert!(events[..imported].iter().all(|(_, e)| e.txn.is_none()));
        let txns: std::collections::BTreeSet<Option<u64>> =
            events[imported..].iter().map(|(_, e)| e.txn).collect();
        assert_eq!(txns.len(), 1, "{events:?}");
        assert!(txns.iter().all(Option::is_some), "{events:?}");
    }

    /// The file operations logged since `from`: every one says it was part of `change` (186).
    fn all_part_of(f: &Fixture, from: usize, change: &crate::log::Change) {
        let events = f.log.events();
        let since = &events[from..];
        assert!(!since.is_empty(), "nothing logged");
        assert!(
            since.iter().all(|(_, e)| e.change.as_ref() == Some(change)),
            "{since:?}"
        );
        let txns: std::collections::BTreeSet<Option<u64>> =
            since.iter().map(|(_, e)| e.txn).collect();
        assert_eq!(txns.len(), 1, "one change id: {since:?}");
        assert!(txns.iter().all(Option::is_some), "{since:?}");
    }

    #[test]
    fn every_change_to_the_game_folder_says_what_it_was() {
        use crate::log::Change;
        let f = Fixture::new("changes");
        let mut s = open(&f);
        let game = f.game();
        s.import_file(
            &f.source("haze.vpk", &[("models/haze/body.vmdl_c", 1)]),
            "Haze",
        )
        .expect("haze");

        let at = f.log.events().len();
        s.apply(&game, false).expect("applied");
        all_part_of(
            &f,
            at,
            &Change::Apply {
                profile: "Default".to_owned(),
            },
        );

        let at = f.log.events().len();
        s.take_out_of_game("default", false).expect("taken out");
        all_part_of(
            &f,
            at,
            &Change::ProfileRemoved {
                profile: "Default".to_owned(),
            },
        );
    }

    #[test]
    fn finishing_a_change_a_crash_cut_off_says_so() {
        use crate::log::Change;
        let f = Fixture::new("changesrecovered");
        let addons = f.game().join("game").join("citadel").join("addons");
        std::fs::create_dir_all(&addons).expect("addons");
        let from = addons.join("pak01_dir.vpk.tmp");
        std::fs::write(&from, b"vpk").expect("placed");
        std::fs::create_dir_all(f.data()).expect("data");
        // A change that renamed nothing yet when the process died.
        let begin = serde_json::json!({
            "rec": "begin",
            "tx": 42,
            "steps": [crate::journal::Step::Rename { from: from.clone(), to: addons.join("pak01_dir.vpk") }],
        });
        std::fs::write(f.data().join("journal.jsonl"), format!("{begin}\n")).expect("journal");
        let at = f.log.events().len();
        open(&f);
        assert!(addons.join("pak01_dir.vpk").exists(), "rolled forward");
        let events = f.log.events();
        let renamed: Vec<_> = events[at..]
            .iter()
            .filter(|(_, e)| e.op == crate::log::FileOp::Rename)
            .collect();
        assert!(!renamed.is_empty(), "{events:?}");
        assert!(
            renamed
                .iter()
                .all(|(_, e)| e.change == Some(Change::Recovered) && e.txn.is_some()),
            "{renamed:?}"
        );
    }

    #[test]
    fn taking_a_foreign_file_and_fixing_gameinfo_say_what_they_were() {
        use crate::log::Change;
        let f = Fixture::new("changesforeign");
        let mut s = open(&f);
        let game = foreign_game(&f);
        let at = f.log.events().len();
        s.take_foreign(&game, "pak01_dir.vpk", "Haze skin", false)
            .expect("taken");
        // The copy into the library only reads the game folder (an import); the change to it is the original leaving.
        let events = f.log.events();
        let in_addons = |p: &Option<String>| p.as_deref().is_some_and(|p| p.contains("addons"));
        let in_game: Vec<_> = events[at..]
            .iter()
            .filter(|(_, e)| {
                in_addons(&e.dst)
                    || (matches!(
                        e.op,
                        crate::log::FileOp::Rename | crate::log::FileOp::Delete
                    ) && in_addons(&e.src))
            })
            .collect();
        assert!(!in_game.is_empty());
        assert!(
            in_game.iter().all(|(_, e)| e.txn.is_some()
                && e.change
                    == Some(Change::TakeForeign {
                        file: "pak01_dir.vpk".to_owned()
                    })),
            "{in_game:?}"
        );

        let f = Fixture::new("changesgameinfo");
        let mut s = open(&f);
        let at = f.log.events().len();
        s.fix_gameinfo(&f.game(), false).expect("fixed");
        all_part_of(&f, at, &Change::GameinfoFixed);
    }

    #[test]
    fn stray_library_files_are_deleted_on_start_and_logged() {
        let f = Fixture::new("stray");
        open(&f);
        let stray = f.data().join("library").join("ghost").join("1");
        std::fs::create_dir_all(&stray).expect("dir");
        std::fs::write(stray.join("0.vpk"), b"x").expect("write");
        let opened = Session::open(&f.data(), f.log.clone()).expect("opened");
        assert!(opened.notices.iter().any(|n| matches!(n, Notice::Swept(1))));
        assert!(
            f.ops()
                .iter()
                .any(|(op, path)| *op == FileOp::Delete && path.ends_with("0.vpk")),
            "{:?}",
            f.ops()
        );
    }

    #[test]
    fn nothing_is_applied_while_the_game_runs() {
        let f = Fixture::new("running");
        let mut s = open(&f);
        let src = f.source("haze.vpk", &[("models/haze/body.vmdl_c", 1)]);
        s.import_file(&src, "Haze").expect("imported");
        let game = f.game();
        let err = s.apply(&game, true).expect_err("running");
        assert!(matches!(
            err,
            SessionError::Engine(crate::engine::EngineError::GameRunning)
        ));
        assert!(!game.join("game").join("citadel").join("addons").exists());
    }

    #[test]
    fn a_removed_mod_leaves_the_library_the_disk_and_every_profile() {
        let f = Fixture::new("remove");
        let mut s = open(&f);
        let src = f.source("haze.vpk", &[("models/haze/body.vmdl_c", 1)]);
        let id = s.import_file(&src, "Haze").expect("imported").mod_id;
        s.create_profile("Evening").expect("created");
        s.select_profile("Evening").expect("selected");
        s.set_enabled(&id, true).expect("on");

        let plan = s.removal_plan(&Target::Mod(id.clone())).expect("plan");
        assert_eq!(plan.profiles.len(), 2);
        assert!(plan.bytes > 0 && plan.applied_in.is_empty());

        s.remove(&Target::Mod(id.clone()), &Permanently)
            .expect("removed");
        assert!(s.library().mods.is_empty());
        assert!(!f.data().join("library").join(&id).exists());
        let again = open(&f);
        assert!(again.library().mods.is_empty());
        assert!(
            f.ops().iter().any(|(op, _)| *op == FileOp::Delete),
            "deletions are logged"
        );
    }

    #[test]
    fn a_mod_still_in_the_game_is_not_removed() {
        let f = Fixture::new("removeapplied");
        let mut s = open(&f);
        let src = f.source("haze.vpk", &[("models/haze/body.vmdl_c", 1)]);
        let id = s.import_file(&src, "Haze").expect("imported").mod_id;
        s.apply(&f.game(), false).expect("applied");
        let err = s
            .remove(&Target::Mod(id.clone()), &Permanently)
            .expect_err("refused");
        assert!(matches!(
            err,
            SessionError::Remove(RemoveError::StillInGame(_))
        ));
        assert_eq!(s.library().mods.len(), 1);
    }

    /// The next version of Haze arrives as an update of `old` and is confirmed (137).
    fn haze_updates(f: &Fixture, s: &mut Session, n: u64, old: &[&str], path: &str) -> String {
        let new = s
            .import_update_file(
                &f.source(&format!("{n}.bin"), &[(path, n as u32)]),
                &haze_download(n, "haze.vpk"),
            )
            .expect("the next version")
            .new_files
            .remove(0);
        s.apply_update(&ConfirmedUpdate {
            mod_id: "gb-655209".to_owned(),
            added: Vec::new(),
            mappings: old
                .iter()
                .map(|old| Mapping {
                    old: (*old).to_owned(),
                    new: Some(new.clone()),
                })
                .collect(),
            version: Some(format!("{n}.0")),
        })
        .expect("updated");
        new
    }

    const HAZE_BODY: &str = "models/haze/body.vmdl_c";

    /// Haze after two updates, all three versions kept; the profile uses the third.
    fn three_versions_of_haze(f: &Fixture) -> (Session, [String; 3]) {
        let mut s = open(f);
        s.import_download(
            &f.source("1.bin", &[(HAZE_BODY, 1)]),
            &haze_download(1, "haze.vpk"),
        )
        .expect("v1");
        let v1 = s.manifest.mods[0].files[0].id.clone();
        let v2 = haze_updates(f, &mut s, 2, &[&v1], HAZE_BODY);
        let v3 = haze_updates(f, &mut s, 3, &[&v2], HAZE_BODY);
        (s, [v1, v2, v3])
    }

    fn delete(s: &mut Session, files: &[&String]) -> Result<Removed, SessionError> {
        let files = files.iter().map(|id| (*id).clone()).collect();
        s.remove(&Target::Files(files), &Permanently)
    }

    /// Every file of the first mod with the one that replaced it.
    fn replaced_by(s: &Session) -> Vec<(String, Option<crate::library::Successor>)> {
        s.manifest.mods[0]
            .files
            .iter()
            .map(|f| (f.id.clone(), f.successor.clone()))
            .collect()
    }

    /// The files `profile` uses of its first mod.
    fn used(s: &Session, profile: &str) -> Vec<String> {
        let entry = &s
            .profiles
            .iter()
            .find(|p| p.name == profile)
            .expect("profile")
            .entries[0];
        entry.files().cloned().collect()
    }

    /// `save` of the JSON file at `path` fails from now on.
    fn block_saving(path: &Path) {
        let mut name = path.file_name().expect("a file").to_os_string();
        name.push(".tmp");
        std::fs::create_dir(path.with_file_name(name)).expect("in the way");
    }

    #[test]
    fn deleting_the_newer_version_brings_the_old_one_back() {
        let f = Fixture::new("deletenew");
        let (mut s, v1, _) = haze_v1_and_its_update(&f, HAZE_BODY);
        let v2 = s.manifest.mods[0].files[1].id.clone();
        s.apply_update(&ConfirmedUpdate {
            mod_id: "gb-655209".to_owned(),
            added: Vec::new(),
            mappings: vec![Mapping {
                old: v1.clone(),
                new: Some(v2.clone()),
            }],
            version: None,
        })
        .expect("updated");
        s.duplicate_profile(crate::profiles::DEFAULT_NAME, "Evening")
            .expect("a second profile");
        s.select_profile("Evening").expect("selected");
        s.set_enabled("gb-655209", false).expect("off there");

        delete(&mut s, &[&v2]).expect("deleted");

        for s in [&s, &open(&f)] {
            assert_eq!(replaced_by(s), [(v1.clone(), None)]);
            assert_eq!(used(s, crate::profiles::DEFAULT_NAME), [v1.as_str()]);
            assert_eq!(used(s, "Evening"), [v1.as_str()]);
            let on = |name: &str| {
                let p = s.profiles.iter().find(|p| p.name == name);
                p.expect("profile").entries[0].enabled
            };
            assert!(on(crate::profiles::DEFAULT_NAME));
            assert!(!on("Evening"), "a mod switched off stays off");
            assert_eq!(s.library().mods[0].files[0].newer_in_library, None);
        }
        let old = &s.manifest.mods[0].files[0].library_path;
        assert!(library_path(&f.data(), old).exists());
    }

    #[test]
    fn deleting_the_version_in_the_middle_joins_its_neighbours() {
        let f = Fixture::new("deletemiddle");
        let (mut s, [v1, v2, v3]) = three_versions_of_haze(&f);
        s.duplicate_profile(crate::profiles::DEFAULT_NAME, "Evening")
            .expect("a second profile");
        s.select_profile("Evening").expect("selected");
        s.switch_variant("gb-655209", &v2)
            .expect("back to v2 there");

        delete(&mut s, &[&v2]).expect("deleted");

        for s in [&s, &open(&f)] {
            assert_eq!(
                replaced_by(s),
                [
                    (
                        v1.clone(),
                        Some(crate::library::Successor::File(v3.clone()))
                    ),
                    (v3.clone(), None)
                ]
            );
            assert_eq!(used(s, crate::profiles::DEFAULT_NAME), [v3.as_str()]);
            assert_eq!(used(s, "Evening"), [v1.as_str()], "the version before it");
        }
    }

    #[test]
    fn deleting_the_last_versions_goes_back_to_the_newest_one_left() {
        let f = Fixture::new("deletelast");
        let (mut s, [v1, v2, v3]) = three_versions_of_haze(&f);
        delete(&mut s, &[&v3]).expect("deleted");
        let again = open(&f);
        assert_eq!(
            replaced_by(&again),
            [
                (
                    v1.clone(),
                    Some(crate::library::Successor::File(v2.clone()))
                ),
                (v2.clone(), None)
            ]
        );
        assert_eq!(used(&again, crate::profiles::DEFAULT_NAME), [v2]);

        // Two of three at once.
        let f = Fixture::new("deletelasttwo");
        let (mut s, [v1, v2, v3]) = three_versions_of_haze(&f);
        delete(&mut s, &[&v2, &v3]).expect("deleted");
        let again = open(&f);
        assert_eq!(replaced_by(&again), [(v1.clone(), None)]);
        assert_eq!(used(&again, crate::profiles::DEFAULT_NAME), [v1]);
    }

    /// Two files of Haze, both in use, that one new file replaced.
    fn two_files_became_one(f: &Fixture, second: &str) -> (Session, [String; 3]) {
        let mut s = open(f);
        for (n, path) in [(1, HAZE_BODY), (2, second)] {
            s.import_download(
                &f.source(&format!("{n}.bin"), &[(path, n)]),
                &haze_download(u64::from(n), &format!("haze{n}.vpk")),
            )
            .expect("imported");
        }
        let [a, b] = [0, 1].map(|i| s.manifest.mods[0].files[i].id.clone());
        let new = haze_updates(f, &mut s, 3, &[&a, &b], HAZE_BODY);
        assert_eq!(used(&s, crate::profiles::DEFAULT_NAME), [new.as_str()]);
        (s, [a, b, new])
    }

    #[test]
    fn deleting_a_file_that_replaced_two_brings_both_back() {
        let f = Fixture::new("deletemerged");
        let (mut s, [body, legs, new]) = two_files_became_one(&f, "models/haze/legs.vmdl_c");
        delete(&mut s, &[&new]).expect("deleted");
        let again = open(&f);
        assert_eq!(
            replaced_by(&again),
            [(body.clone(), None), (legs.clone(), None)]
        );
        assert_eq!(used(&again, crate::profiles::DEFAULT_NAME), [body, legs]);
    }

    #[test]
    fn parts_that_share_a_texture_both_come_back() {
        let f = Fixture::new("deletemergedparts");
        let mut s = open(&f);
        let costume = download_part(&mut s, &f, 1, COSTUME);
        let helpers = download_part(&mut s, &f, 2, HELPERS);
        let new = haze_updates(
            &f,
            &mut s,
            3,
            &[&costume, &helpers],
            "models/heroes/rem/rem.vmdl_c",
        );
        delete(&mut s, &[&new]).expect("deleted");
        assert_eq!(
            used(&open(&f), crate::profiles::DEFAULT_NAME),
            [costume, helpers]
        );
    }

    #[test]
    fn two_old_files_that_change_the_same_things_are_not_both_put_in_use() {
        let f = Fixture::new("deletemergedvariants");
        let (mut s, [first, second, new]) = two_files_became_one(&f, HAZE_BODY);
        delete(&mut s, &[&new]).expect("deleted");
        let again = open(&f);
        assert_eq!(replaced_by(&again), [(first.clone(), None), (second, None)]);
        assert_eq!(
            used(&again, crate::profiles::DEFAULT_NAME),
            [first],
            "one file per variant group"
        );
    }

    #[test]
    fn a_deletion_that_cannot_be_saved_changes_nothing() {
        for blocked in ["profiles/Evening.json", "manifest.json"] {
            let f = Fixture::new("deletehalfway");
            let (mut s, [_, _, v3]) = three_versions_of_haze(&f);
            s.duplicate_profile(crate::profiles::DEFAULT_NAME, "Evening")
                .expect("a second profile");
            let (manifest, profiles) = (s.manifest.clone(), s.profiles.clone());
            let path = library_path(&f.data(), &manifest.mods[0].files[2].library_path);
            block_saving(&library_path(&f.data(), blocked));

            delete(&mut s, &[&v3]).expect_err("can't be saved");

            for s in [&s, &open(&f)] {
                assert_eq!(s.manifest, manifest, "{blocked}");
                assert_eq!(s.profiles, profiles, "{blocked}");
            }
            assert!(path.exists(), "{blocked}");
        }
    }

    #[test]
    fn a_newer_version_that_cannot_be_deleted_from_the_disk_goes_at_the_next_start() {
        struct Refusing;
        impl Delete for Refusing {
            fn delete(&self, _: &Path) -> std::io::Result<()> {
                Err(std::io::ErrorKind::PermissionDenied.into())
            }
        }
        let f = Fixture::new("deleterefused");
        let (mut s, [_, v2, v3]) = three_versions_of_haze(&f);
        let removed = s
            .remove(&Target::Files(vec![v3]), &Refusing)
            .expect("out of the library");
        let [left] = removed.leftovers.as_slice() else {
            panic!("{removed:?}");
        };
        assert!(left.exists());
        let again = open(&f);
        assert!(!left.exists());
        assert_eq!(used(&again, crate::profiles::DEFAULT_NAME), [v2]);
    }

    #[test]
    fn a_newer_version_still_in_the_game_is_not_deleted() {
        let f = Fixture::new("deletenewapplied");
        let (mut s, [_, _, v3]) = three_versions_of_haze(&f);
        s.apply(&f.game(), false).expect("applied");
        let (manifest, profiles) = (s.manifest.clone(), s.profiles.clone());
        let err = delete(&mut s, &[&v3]).expect_err("refused");
        assert!(matches!(
            err,
            SessionError::Remove(RemoveError::StillInGame(_))
        ));
        assert_eq!((s.manifest, s.profiles), (manifest, profiles));
    }

    #[test]
    fn profiles_can_be_renamed_duplicated_and_deleted() {
        let f = Fixture::new("profileops");
        let mut s = open(&f);
        let src = f.source("haze.vpk", &[("models/haze/body.vmdl_c", 1)]);
        s.import_file(&src, "Haze").expect("imported");
        s.rename_profile(crate::profiles::DEFAULT_NAME, "Main")
            .expect("renamed");
        assert_eq!(s.selected_profile(), "Main", "the selection follows");
        s.duplicate_profile("Main", "Copy").expect("duplicated");
        s.select_profile("Copy").expect("selected");
        assert_eq!(
            names(&s.library()),
            [("Haze", true)],
            "the copy has the same mods"
        );
        s.delete_profile("Copy").expect("deleted");
        assert_eq!(s.selected_profile(), "Main", "another profile is selected");
        assert_eq!(s.profile_names(), ["Main"]);
        assert!(matches!(
            s.delete_profile("Main"),
            Err(SessionError::Profile(ProfileError::LastProfile))
        ));
        assert_eq!(open(&f).selected_profile(), "Main");
    }

    #[test]
    fn the_start_selects_the_profile_named_in_the_settings_without_applying_it() {
        let f = Fixture::new("startup-profile");
        let mut s = open(&f);
        s.create_profile("Evening").expect("created");
        s.create_profile("Ranked").expect("created");
        let mut settings = s.settings().clone();
        settings.general.startup_profile =
            crate::settings::StartupProfile::Named("Ranked".to_owned());
        s.update_settings(settings).expect("saved");
        s.select_profile("Evening").expect("selected");

        let reopened = open(&f);
        assert_eq!(reopened.selected_profile(), "Ranked");
        assert_eq!(
            reopened.library().applied_profile,
            s.library().applied_profile,
            "what is in the game stays as it was"
        );
    }

    #[test]
    fn the_startup_profile_follows_a_rename() {
        let f = Fixture::new("startup-renamed");
        let mut s = open(&f);
        s.create_profile("Evening").expect("created");
        s.create_profile("Ranked").expect("created");
        let mut settings = s.settings().clone();
        settings.general.startup_profile =
            crate::settings::StartupProfile::Named("Ranked".to_owned());
        s.update_settings(settings).expect("saved");
        s.select_profile("Evening").expect("selected");
        s.rename_profile("Ranked", "Scrims").expect("renamed");

        assert_eq!(open(&f).selected_profile(), "Scrims");
    }

    #[test]
    fn a_startup_profile_that_is_gone_falls_back_to_the_last_selected_one() {
        let f = Fixture::new("startup-gone");
        let mut s = open(&f);
        s.create_profile("Evening").expect("created");
        s.create_profile("Ranked").expect("created");
        let mut settings = s.settings().clone();
        settings.general.startup_profile =
            crate::settings::StartupProfile::Named("Ranked".to_owned());
        s.update_settings(settings).expect("saved");
        s.select_profile("Evening").expect("selected");
        s.delete_profile("Ranked").expect("deleted");

        assert_eq!(open(&f).selected_profile(), "Evening");
    }

    #[test]
    fn an_exported_profile_imports_under_a_free_name() {
        let f = Fixture::new("exchange");
        let mut s = open(&f);
        let src = f.source("haze.vpk", &[("models/haze/body.vmdl_c", 1)]);
        s.import_file(&src, "Haze").expect("imported");
        let text = s
            .export_profile(crate::profiles::DEFAULT_NAME)
            .expect("exported");
        let imported = s.import_profile(&text).expect("imported");
        assert_eq!(imported.name, "Default (2)");
        assert!(imported.missing.is_empty());
        assert_eq!(
            s.selected_profile(),
            "Default (2)",
            "selected, not applied (F14)"
        );
        assert_eq!(names(&s.library()), [("Haze", true)]);
    }

    #[test]
    fn settings_changes_are_saved_and_invalid_ones_refused() {
        let f = Fixture::new("settings");
        let mut s = open(&f);
        let mut changed = s.settings().clone();
        changed.downloads.parallel = 2;
        s.update_settings(changed).expect("saved");
        assert_eq!(open(&f).settings().downloads.parallel, 2);
        let mut bad = s.settings().clone();
        bad.downloads.parallel = 999;
        assert!(matches!(
            s.update_settings(bad),
            Err(SessionError::Settings(_))
        ));
        assert_eq!(open(&f).settings().downloads.parallel, 2);
    }

    #[test]
    fn profiles_can_be_switched_and_each_keeps_its_own_setup() {
        let f = Fixture::new("profiles");
        let mut s = open(&f);
        let src = f.source("haze.vpk", &[("models/haze/body.vmdl_c", 1)]);
        s.import_file(&src, "Haze").expect("imported");
        s.create_profile("Evening").expect("created");
        s.select_profile("Evening").expect("selected");
        // A new profile starts empty: the mod is in the library but off here.
        assert_eq!(names(&s.library()), [("Haze", false)]);
        s.select_profile(crate::profiles::DEFAULT_NAME)
            .expect("selected");
        assert_eq!(names(&s.library()), [("Haze", true)]);
        assert_eq!(open(&f).selected_profile(), crate::profiles::DEFAULT_NAME);
        s.select_profile("Evening").expect("selected");
        assert_eq!(
            open(&f).selected_profile(),
            "Evening",
            "the selection is remembered"
        );
    }

    #[test]
    fn a_damaged_manifest_stops_the_start_instead_of_losing_the_library() {
        let f = Fixture::new("damaged");
        open(&f);
        std::fs::write(f.data().join("manifest.json"), "{ not json").expect("damage");
        let err = Session::open(&f.data(), f.log.clone()).expect_err("refused");
        assert!(matches!(err, SessionError::Manifest(_)));
        assert!(f.data().join("manifest.json").exists(), "left for the user");
    }

    /// Haze and Wraith imported (Wraith on top) and applied to a fresh game folder.
    fn applied_two(f: &Fixture) -> (Session, PathBuf, String, String) {
        let mut s = open(f);
        let haze = s
            .import_file(
                &f.source("haze.vpk", &[("models/haze/body.vmdl_c", 1)]),
                "Haze",
            )
            .expect("haze")
            .mod_id;
        let wraith = s
            .import_file(
                &f.source("wraith.vpk", &[("models/wraith/body.vmdl_c", 1)]),
                "Wraith",
            )
            .expect("wraith")
            .mod_id;
        let game = f.game();
        s.apply(&game, false).expect("applied");
        (s, game, haze, wraith)
    }

    fn addons(game: &Path) -> PathBuf {
        game.join("game").join("citadel").join("addons")
    }

    #[test]
    fn edits_not_in_the_game_yet_are_listed_counted_and_badged() {
        let f = Fixture::new("pendinglist");
        let (mut s, _, haze, wraith) = applied_two(&f);
        assert!(s.pending_view(None).changes.is_empty());
        assert_eq!(s.library().pending_count, 0);

        s.set_enabled(&haze, false).expect("off");
        let view = s.pending_view(None);
        assert!(view.switch.is_none());
        assert_eq!(view.changes.len(), 1);
        assert_eq!(view.changes[0].mod_id, haze);
        assert_eq!(view.changes[0].change, crate::pending::Change::Disable);
        assert_eq!(
            (
                view.folder.added,
                view.folder.removed,
                view.folder.renumbered
            ),
            (0, 1, 0)
        );
        let library = s.library();
        assert_eq!(library.pending_count, 1);
        let badge = |id: &str| {
            library
                .mods
                .iter()
                .find(|m| m.id == id)
                .expect("mod")
                .pending
        };
        assert!(badge(&haze) && !badge(&wraith));
    }

    #[test]
    fn a_profile_switch_lists_each_file_it_adds_removes_or_renumbers() {
        let f = Fixture::new("folderfiles");
        let (mut s, game, haze, wraith) = applied_two(&f);
        let file_of = |s: &Session, id: &str| {
            s.manifest()
                .mods
                .iter()
                .find(|m| m.id == id)
                .expect("mod")
                .files[0]
                .id
                .clone()
        };
        let (haze_file, wraith_file) = (file_of(&s, &haze), file_of(&s, &wraith));
        // Wraith is pak01, Haze pak02. Weekend has only Haze: Wraith goes, Haze moves up.
        s.create_profile("Weekend").expect("created");
        s.select_profile("Weekend").expect("selected");
        s.set_enabled(&haze, true).expect("haze on");
        let view = s.pending_view(Some(&game));
        assert!(view.switch.is_some());
        assert_eq!(
            view.folder.files,
            [
                FolderFile {
                    kind: FolderChange::Removed,
                    file: wraith_file,
                    mod_id: Some(wraith.clone()),
                    name: Some("Wraith".to_owned()),
                    from_slot: Some(1),
                    to_slot: None,
                },
                FolderFile {
                    kind: FolderChange::Renumbered,
                    file: haze_file,
                    mod_id: Some(haze.clone()),
                    name: Some("Haze".to_owned()),
                    from_slot: Some(2),
                    to_slot: Some(1),
                },
            ]
        );
        assert_eq!(
            (
                view.folder.added,
                view.folder.removed,
                view.folder.renumbered
            ),
            (0, 1, 1)
        );
        assert_eq!(
            serde_json::to_value(&view.folder.files[0]).expect("json")["kind"],
            "removed"
        );
    }

    #[test]
    fn the_file_list_names_added_files_with_their_new_slot() {
        let f = Fixture::new("folderadded");
        let (mut s, game, _, _) = applied_two(&f);
        let yamato = s
            .import_file(
                &f.source("yamato.vpk", &[("models/yamato/body.vmdl_c", 1)]),
                "Yamato",
            )
            .expect("yamato")
            .mod_id;
        let files = s.pending_view(Some(&game)).folder.files;
        let added: Vec<&FolderFile> = files
            .iter()
            .filter(|f| f.kind == FolderChange::Added)
            .collect();
        assert_eq!(added.len(), 1);
        assert_eq!(added[0].mod_id.as_deref(), Some(yamato.as_str()));
        assert_eq!((added[0].from_slot, added[0].to_slot), (None, Some(1)));
        // The two below it move down one slot each.
        assert_eq!(
            files
                .iter()
                .filter(|f| f.kind == FolderChange::Renumbered)
                .map(|f| (f.from_slot, f.to_slot))
                .collect::<Vec<_>>(),
            [(Some(1), Some(2)), (Some(2), Some(3))]
        );
    }

    #[test]
    fn a_pending_change_is_taken_back_one_by_one_or_all_at_once() {
        let f = Fixture::new("pendingrevert");
        let (mut s, _, haze, wraith) = applied_two(&f);
        s.set_enabled(&haze, false).expect("off");
        s.move_mod(&haze, 0).expect("moved");
        s.revert_pending(&haze, crate::pending::Aspect::Enabled, None)
            .expect("reverted");
        assert_eq!(s.pending_view(None).changes.len(), 1, "the move is left");
        s.discard_pending(None).expect("discarded");
        assert!(s.pending_view(None).changes.is_empty());
        let order: Vec<String> = s.library().mods.into_iter().map(|m| m.id).collect();
        assert_eq!(order, [wraith.clone(), haze.clone()]);
        assert_eq!(open(&f).library().pending_count, 0, "saved");
    }

    #[test]
    fn a_profile_switch_is_one_change_and_discarding_it_selects_the_applied_profile_again() {
        let f = Fixture::new("pendingswitch");
        let (mut s, game, _, _) = applied_two(&f);
        s.create_profile("Evening").expect("created");
        s.select_profile("Evening").expect("selected");
        // A profile that was never applied goes to the first game folder (the caller passes Steam's).
        let view = s.pending_view(Some(&game));
        let switch = view.switch.expect("a switch");
        assert_eq!(switch.from.as_deref(), Some(crate::profiles::DEFAULT_NAME));
        assert_eq!(switch.to, "Evening");
        assert_eq!((switch.turned_on, switch.turned_off), (0, 2));
        assert!(view.changes.is_empty());
        assert_eq!(view.folder.removed, 2);
        assert_eq!(s.library().pending_count, 1);
        s.discard_pending(Some(&game))
            .expect("kept the applied one");
        assert_eq!(s.selected_profile(), crate::profiles::DEFAULT_NAME);
    }

    #[test]
    fn a_fresh_empty_profile_has_nothing_pending() {
        let f = Fixture::new("pendingfresh");
        let s = open(&f);
        let view = s.pending_view(Some(&f.game()));
        assert!(view.switch.is_none() && view.changes.is_empty());
        assert_eq!(s.library().pending_count, 0);
    }

    #[test]
    fn the_game_state_before_a_change_can_be_restored_as_an_edit() {
        let f = Fixture::new("pendingrestore");
        let (mut s, game, haze, _) = applied_two(&f);
        s.set_enabled(&haze, false).expect("off");
        // What the game had before the waiting change goes in (143's Undo).
        let before = s.profile_matching_game(None).expect("a profile");
        s.apply(&game, false).expect("applied");
        assert!(s.pending_view(None).changes.is_empty());
        s.restore_profile(&before).expect("restored");
        let changes = s.pending_view(None).changes;
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].change, crate::pending::Change::Enable);
    }

    #[test]
    fn mods_in_the_game_say_how_they_got_there() {
        let f = Fixture::new("placement");
        let (s, _, haze, _) = applied_two(&f);
        let view = s.library();
        let m = view.mods.iter().find(|m| m.id == haze).expect("haze");
        // The test folders share a drive, so the files are hard links.
        assert_eq!(
            m.in_game,
            Some(InGameView {
                copied: false,
                bytes: m.bytes
            })
        );
        let mut s = s;
        s.set_enabled(&haze, false).expect("off");
        assert!(
            s.library()
                .mods
                .iter()
                .find(|m| m.id == haze)
                .expect("haze")
                .in_game
                .is_some(),
            "still in the game until applied"
        );
    }

    fn foreign_game(f: &Fixture) -> PathBuf {
        let game = f.game();
        let addons = addons(&game);
        std::fs::create_dir_all(addons.join("replays")).expect("addons");
        std::fs::write(
            addons.join("pak01_dir.vpk"),
            vpk(&[
                ("models/heroes/haze/body.vmdl_c", 1),
                ("models/heroes/haze/head.vmdl_c", 2),
            ]),
        )
        .expect("pak");
        std::fs::write(addons.join(".dmm.json"), b"{}").expect("dmm");
        std::fs::write(addons.join("replays").join("a.dem"), b"aaaa").expect("dem");
        std::fs::write(addons.join("replays").join("b.dem"), b"bb").expect("dem");
        game
    }

    #[test]
    fn foreign_items_are_listed_with_what_they_seem_to_be() {
        let f = Fixture::new("foreignlist");
        let s = open(&f);
        let game = foreign_game(&f);
        let items = s.foreign(&game);
        let names: Vec<&str> = items.iter().map(|i| i.name.as_str()).collect();
        assert_eq!(names, [".dmm.json", "pak01_dir.vpk", "replays"]);
        let pak = &items[1];
        assert_eq!(pak.kind, crate::addons::ForeignKind::ModFile);
        assert_eq!(pak.slot, Some(1));
        assert!(pak.takeable && !pak.left);
        assert_eq!(
            pak.vpk,
            Some(VpkSummary {
                entries: 2,
                hero: Some("haze".into())
            })
        );
        assert!(pak.modified_unix_ms.is_some());
        let dmm = &items[0];
        assert_eq!(dmm.origin, Some(crate::addons::Origin::DeadlockModManager));
        assert!(!dmm.takeable && dmm.vpk.is_none());
        let replays = &items[2];
        assert_eq!(replays.kind, crate::addons::ForeignKind::Folder);
        assert_eq!((replays.files, replays.bytes), (Some(2), 6));
    }

    #[test]
    fn a_folder_without_files_is_not_listed_among_other_files() {
        let f = Fixture::new("foreignempty");
        let s = open(&f);
        let game = foreign_game(&f);
        // What 0.1.0 left behind: a folder tree of the game's own reports with nothing in it.
        std::fs::create_dir_all(addons(&game).join("rpt").join("2026_10_16")).expect("folders");
        let items = s.foreign(&game);
        assert!(items.iter().all(|i| i.name != "rpt"), "{items:?}");
        assert!(
            items.iter().any(|i| i.name == "replays"),
            "a folder with files stays listed"
        );
        assert!(addons(&game).join("rpt").exists(), "never touched");
    }

    #[test]
    fn only_mod_files_wait_for_a_decision() {
        let f = Fixture::new("foreigndecide");
        let s = open(&f);
        let game = foreign_game(&f);
        let items = s.foreign(&game);
        let left = |name: &str| items.iter().find(|i| i.name == name).expect("listed").left;
        // A mod file loads in the game and holds a slot: the user decides. A folder or a settings file of another
        // tool does neither; deadloader leaves it as it is without asking.
        assert!(!left("pak01_dir.vpk"));
        assert!(left("replays"));
        assert!(left(".dmm.json"));
    }

    #[test]
    fn leaving_a_foreign_item_as_it_is_is_remembered() {
        let f = Fixture::new("foreignleave");
        let mut s = open(&f);
        let game = foreign_game(&f);
        let left = |s: &Session, name: &str| {
            let items = s.foreign(&game);
            items.iter().find(|i| i.name == name).expect("listed").left
        };
        assert!(!left(&s, "pak01_dir.vpk"));
        s.leave_foreign(&game, "pak01_dir.vpk").expect("left");
        let again = open(&f);
        assert!(left(&again, "pak01_dir.vpk"));
        assert!(
            addons(&game).join("pak01_dir.vpk").exists(),
            "never touched"
        );
    }

    #[test]
    fn only_a_listed_foreign_item_can_be_left_as_it_is() {
        let f = Fixture::new("foreignleaveunknown");
        let mut s = open(&f);
        let game = foreign_game(&f);
        assert!(matches!(
            s.leave_foreign(&game, "nothing_here.vpk"),
            Err(SessionError::NotForeign(_))
        ));
        assert!(
            open(&f)
                .manifest()
                .installations
                .iter()
                .all(|i| i.left_foreign.is_empty()),
            "nothing written"
        );
    }

    #[test]
    fn a_foreign_mod_taken_under_management_is_copied_and_then_replaced_by_ours() {
        let f = Fixture::new("foreigntake");
        let mut s = open(&f);
        let game = foreign_game(&f);
        let original = std::fs::read(addons(&game).join("pak01_dir.vpk")).expect("pak");
        s.import_file(
            &f.source("wraith.vpk", &[("models/wraith/body.vmdl_c", 1)]),
            "Wraith",
        )
        .expect("wraith");
        let id = s
            .take_foreign(&game, "pak01_dir.vpk", "Haze skin", false)
            .expect("taken");
        assert!(
            !addons(&game).join("pak01_dir.vpk").exists(),
            "the original left"
        );
        let view = s.library();
        let m = view
            .mods
            .iter()
            .find(|m| m.id == id)
            .expect("in the library");
        assert_eq!(m.name, "Haze skin");
        assert!(m.enabled);
        assert_eq!(
            view.mods.last().map(|m| m.id.as_str()),
            Some(id.as_str()),
            "at the bottom"
        );
        assert!(
            matches!(&m.source, Source::Local { imported_from: Some(p) } if p.ends_with("pak01_dir.vpk"))
        );
        assert!(
            f.ops()
                .iter()
                .any(|(op, path)| *op == FileOp::Delete && path.ends_with("pak01_dir.vpk")),
            "logged"
        );

        s.apply(&game, false).expect("applied");
        // Ours now: Wraith on top in slot 1, the taken mod below it in slot 2.
        assert_eq!(
            std::fs::read(addons(&game).join("pak02_dir.vpk")).expect("ours"),
            original
        );
        assert!(
            s.foreign(&game)
                .iter()
                .all(|i| i.name != "pak01_dir.vpk" && i.name != "pak02_dir.vpk")
        );
    }

    #[test]
    fn taking_over_waits_while_the_game_runs_and_refuses_what_is_not_a_mod() {
        let f = Fixture::new("foreignrefuse");
        let mut s = open(&f);
        let game = foreign_game(&f);
        assert!(matches!(
            s.take_foreign(&game, "pak01_dir.vpk", "Haze", true),
            Err(SessionError::Engine(
                crate::engine::EngineError::GameRunning
            ))
        ));
        assert!(matches!(
            s.take_foreign(&game, "replays", "Replays", false),
            Err(SessionError::NotTakeable(_))
        ));
        assert!(addons(&game).join("pak01_dir.vpk").exists());
        assert!(s.library().mods.is_empty());
    }

    #[test]
    fn a_multi_part_pak_of_another_tool_is_not_taken() {
        let f = Fixture::new("foreignchunks");
        let s = open(&f);
        let game = foreign_game(&f);
        std::fs::write(addons(&game).join("pak01_000.vpk"), b"data").expect("chunk");
        let items = s.foreign(&game);
        assert!(
            !items
                .iter()
                .find(|i| i.name == "pak01_dir.vpk")
                .expect("listed")
                .takeable
        );
    }

    #[test]
    fn a_game_folder_on_another_machine_is_never_used() {
        let f = Fixture::new("uncroot");
        let mut s = open(&f);
        // A hand-edited manifest: an installation on a network share, said to hold our files.
        s.manifest
            .installations
            .push(crate::library::InstallationState {
                game_root: r"\\host\share\Deadlock".to_owned(),
                applied: vec![crate::library::AppliedRecord {
                    slot: 1,
                    file: "x".to_owned(),
                    len: 1,
                }],
                ..crate::library::InstallationState::default()
            });
        assert!(s.roots_with_our_files().is_empty());
        assert_eq!(local_root(r"\\host\share\Deadlock"), None);
        assert_eq!(local_root(r"//host/share/Deadlock"), None);
        assert_eq!(
            local_root(r"D:\SteamLibrary\steamapps\common\Deadlock"),
            Some(PathBuf::from(r"D:\SteamLibrary\steamapps\common\Deadlock"))
        );
    }

    #[test]
    fn checking_gameinfo_again_adds_our_line_only_to_the_original() {
        let f = Fixture::new("gifix");
        let mut s = open(&f);
        let game = f.game();
        let file = game.join("game").join("citadel").join("gameinfo.gi");
        assert!(matches!(
            s.fix_gameinfo(&game, true),
            Err(SessionError::Engine(
                crate::engine::EngineError::GameRunning
            ))
        ));
        assert!(matches!(
            s.fix_gameinfo(&game, false).expect("fixed"),
            GuardOutcome::Added { .. }
        ));
        assert!(
            std::fs::read_to_string(&file)
                .expect("gi")
                .contains("citadel/addons")
        );
        let foreign = VANILLA.replace(
            "\t\t\tGame\t\t\t\tcore\r\n",
            "\t\t\tGame\t\t\t\tcore\r\n\t\t\tGame\tcitadel/addons/dmm\r\n",
        );
        std::fs::write(&file, &foreign).expect("dmm");
        assert!(matches!(
            s.fix_gameinfo(&game, false).expect("checked"),
            GuardOutcome::Foreign(_)
        ));
        assert_eq!(std::fs::read_to_string(&file).expect("gi"), foreign);
    }

    #[test]
    fn unknown_mods_are_refused_plainly() {
        let f = Fixture::new("unknown");
        let mut s = open(&f);
        assert!(matches!(
            s.set_enabled("nope", true),
            Err(SessionError::UnknownMod(id)) if id == "nope"
        ));
        assert!(matches!(
            s.move_mod("nope", 0),
            Err(SessionError::UnknownMod(_))
        ));
    }

    #[test]
    fn library_files_say_which_gamebanana_file_they_came_from() {
        let f = Fixture::new("remote-id");
        let mut s = open(&f);
        let queued = f.source("3.bin", &[("models/haze/body.vmdl_c", 1)]);
        s.import_download(&queued, &haze_download(1_480_331, "haze_v2.vpk"))
            .expect("imported");
        s.import_file(&f.source("own.vpk", &[("models/own.vmdl_c", 1)]), "Own")
            .expect("local mod");
        let view = s.library();
        let remote = |name: &str| {
            view.mods
                .iter()
                .find(|m| m.name == name)
                .and_then(|m| m.files.first())
                .map(|file| file.remote_file_id)
        };
        assert_eq!(remote("Haze V2"), Some(Some(1_480_331)));
        assert_eq!(remote("Own"), Some(None));
    }

    fn favourite(id: u64, name: &str) -> crate::favourites::Favourite {
        crate::favourites::Favourite {
            section: Section::Mod,
            id,
            name: name.to_owned(),
            author: None,
            root_category: None,
            subcategory: None,
            nsfw: false,
            date_updated: None,
        }
    }

    #[test]
    fn favourites_are_saved_next_to_the_library_and_logged() {
        let f = Fixture::new("favourites");
        let mut s = open(&f);
        assert_eq!(s.favourites().expect("none yet"), []);
        let list = s
            .set_favourite(favourite(655_209, "Haze V2"), true)
            .expect("marked");
        assert_eq!(list, [favourite(655_209, "Haze V2")]);
        let path = f.data().join("favourites.json");
        assert!(
            f.ops()
                .contains(&(FileOp::Write, path.display().to_string())),
            "{:?}",
            f.ops()
        );
        assert_eq!(open(&f).favourites().expect("kept"), list);
        let list = s
            .set_favourite(favourite(655_209, "Haze V2"), false)
            .expect("unmarked");
        assert!(list.is_empty());
        assert!(open(&f).favourites().expect("kept").is_empty());
    }

    #[test]
    fn an_unreadable_favourites_file_is_reported_and_left_alone() {
        let f = Fixture::new("favourites-broken");
        let mut s = open(&f);
        let path = f.data().join("favourites.json");
        std::fs::write(&path, "{ not json").expect("damage");
        let err = s.favourites().expect_err("refused");
        assert_eq!(err.user_message().id, MessageId::E23);
        assert!(s.set_favourite(favourite(1, "One"), true).is_err());
        assert_eq!(
            std::fs::read_to_string(&path).expect("kept"),
            "{ not json",
            "never overwritten"
        );
    }

    #[test]
    fn the_age_confirmation_is_saved_with_the_settings() {
        let f = Fixture::new("age");
        let mut s = open(&f);
        assert!(s.settings().acknowledgements.age_confirmed_at.is_none());
        s.confirm_age().expect("saved");
        assert!(s.settings().acknowledgements.age_confirmed_at.is_some());
        assert!(
            open(&f)
                .settings()
                .acknowledgements
                .age_confirmed_at
                .is_some()
        );
    }

    fn overview<'a>(list: &'a [ProfileOverview], name: &str) -> &'a ProfileOverview {
        list.iter().find(|p| p.name == name).expect("listed")
    }

    fn now_ms() -> u64 {
        u64::try_from(
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("clock")
                .as_millis(),
        )
        .expect("ms")
    }

    #[test]
    fn the_overview_counts_enabled_mods_and_knows_where_each_profile_is_applied() {
        let f = Fixture::new("overview");
        let mut s = open(&f);
        s.import_file(
            &f.source("haze.vpk", &[("models/haze/body.vmdl_c", 1)]),
            "Haze",
        )
        .expect("haze");
        s.import_file(
            &f.source("wraith.vpk", &[("models/wraith/body.vmdl_c", 2)]),
            "Wraith",
        )
        .expect("wraith");
        let wraith = s.library().mods[0].id.clone();
        s.set_enabled(&wraith, false).expect("off");
        s.create_profile("Evening").expect("created");

        let before = s.profiles_overview();
        let default = overview(&before, crate::profiles::DEFAULT_NAME);
        assert_eq!(
            (default.mods, default.mod_names.clone()),
            (1, vec!["Haze".to_owned()])
        );
        let haze = s.library().mods.into_iter().find(|m| m.name == "Haze");
        assert_eq!(default.mod_ids, [haze.expect("in the library").id]);
        assert!(!default.applied);
        assert_eq!(default.last_applied_unix_ms, None);
        assert_eq!(default.game_root, None);

        let game = f.game();
        let start = now_ms();
        s.apply(&game, false).expect("applied");
        let end = now_ms();
        let after = open(&f).profiles_overview();
        let default = overview(&after, crate::profiles::DEFAULT_NAME);
        assert!(default.applied);
        assert_eq!(
            default.game_root.as_deref(),
            Some(game.to_string_lossy().as_ref())
        );
        let when = default.last_applied_unix_ms.expect("stamped");
        assert!(start <= when && when <= end, "{start} <= {when} <= {end}");
        let evening = overview(&after, "Evening");
        assert!(!evening.applied);
        assert_eq!((evening.mods, evening.last_applied_unix_ms), (0, None));
    }

    #[test]
    fn the_last_apply_follows_a_rename_and_not_a_copy() {
        let f = Fixture::new("lastapplied");
        let mut s = open(&f);
        s.apply(&f.game(), false).expect("applied");
        s.rename_profile(crate::profiles::DEFAULT_NAME, "Main")
            .expect("renamed");
        s.duplicate_profile("Main", "Copy").expect("duplicated");
        let list = s.profiles_overview();
        assert!(overview(&list, "Main").last_applied_unix_ms.is_some());
        assert_eq!(overview(&list, "Copy").last_applied_unix_ms, None);
        s.delete_profile("Main").expect("deleted");
        assert!(s.manifest().last_applied.is_empty());
    }

    #[test]
    fn a_profile_can_be_given_another_game_installation() {
        let f = Fixture::new("otherinstall");
        let mut s = open(&f);
        s.create_profile("Sasha").expect("created");
        let other = f.dir.join("E-Deadlock");
        s.set_profile_game_root("sasha", &other).expect("set");
        let list = open(&f).profiles_overview();
        let sasha = overview(&list, "Sasha");
        assert_eq!(
            sasha.game_root.as_deref(),
            Some(other.to_string_lossy().as_ref())
        );
        assert!(!sasha.applied, "nothing is applied by choosing a folder");
        assert!(matches!(
            s.set_profile_game_root("nobody", &other),
            Err(SessionError::Profile(ProfileError::NotFound(_)))
        ));
    }

    #[test]
    fn a_profile_taken_out_of_the_game_leaves_no_files_there() {
        let f = Fixture::new("outofgame");
        let mut s = open(&f);
        s.import_file(
            &f.source("haze.vpk", &[("models/haze/body.vmdl_c", 1)]),
            "Haze",
        )
        .expect("haze");
        let game = f.game();
        s.apply(&game, false).expect("applied");
        let addons = game.join("game").join("citadel").join("addons");
        assert!(addons.join("pak01_dir.vpk").exists());
        assert!(matches!(
            s.take_out_of_game("Default", true),
            Err(SessionError::Engine(EngineError::GameRunning))
        ));
        assert!(
            addons.join("pak01_dir.vpk").exists(),
            "untouched while the game runs"
        );
        assert_eq!(s.take_out_of_game("default", false).expect("taken out"), 1);
        assert!(!addons.join("pak01_dir.vpk").exists());
        assert_eq!(
            s.take_out_of_game("Default", true).expect("nothing left"),
            0
        );
    }

    #[test]
    fn an_imported_profile_says_how_many_mods_its_file_lists() {
        let f = Fixture::new("listed");
        let mut s = open(&f);
        s.import_file(
            &f.source("haze.vpk", &[("models/haze/body.vmdl_c", 1)]),
            "Haze",
        )
        .expect("haze");
        let text = s
            .export_profile(crate::profiles::DEFAULT_NAME)
            .expect("exported");
        assert_eq!(s.import_profile(&text).expect("imported").listed, 1);
    }
}
