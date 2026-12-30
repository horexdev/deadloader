//! Mod update checks (decisions 38, 164): every GameBanana mod of the library against its current file list, at start
//! when the setting says so and on "Check for updates". Installing an update (D5) is a separate step.

use deadloader_catalog::{CatalogError, Initiator};
use deadloader_core::library::{Manifest, Section, Source};
use deadloader_core::updates::{self, ModCheck, RemoteMod, Status, UpdatePost};
use serde::Serialize;
use std::collections::{BTreeSet, HashMap};

/// Where the answers come from: the catalog, or a fake in tests.
pub trait Remote {
    fn remote_mod(
        &self,
        section: Section,
        id: u64,
        initiator: Initiator,
    ) -> Result<RemoteMod, CatalogError>;
    fn update_posts(
        &self,
        section: Section,
        id: u64,
        initiator: Initiator,
    ) -> Result<Vec<UpdatePost>, CatalogError>;
}

impl Remote for crate::catalog::AppCatalog {
    fn remote_mod(
        &self,
        section: Section,
        id: u64,
        initiator: Initiator,
    ) -> Result<RemoteMod, CatalogError> {
        deadloader_catalog::Catalog::remote_mod(self, gamebanana(section), id, initiator)
    }

    fn update_posts(
        &self,
        section: Section,
        id: u64,
        initiator: Initiator,
    ) -> Result<Vec<UpdatePost>, CatalogError> {
        deadloader_catalog::Catalog::update_posts(self, gamebanana(section), id, initiator)
    }
}

fn gamebanana(section: Section) -> deadloader_catalog::Section {
    match section {
        Section::Mod => deadloader_catalog::Section::Mod,
        Section::Sound => deadloader_catalog::Section::Sound,
    }
}

/// The result of one check: a status per library mod and the N3 count.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct UpdateReport {
    pub checks: Vec<ModCheck>,
    /// Mods with an update (N3); new files alone don't count (164).
    pub available: usize,
    /// Why the check stopped before asking about every mod (local mode, offline, GameBanana busy or changed); the
    /// mods not asked are `not_checked`.
    pub stopped: Option<CatalogError>,
}

/// What GameBanana answered in one check. What it means depends on the library, which changes afterwards (an update is
/// installed, a file deleted), so the answers are kept and the report is made from them again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answers {
    mods: HashMap<(Section, u64), RemoteMod>,
    stopped: Option<CatalogError>,
}

impl Answers {
    pub fn report(&self, manifest: &Manifest) -> UpdateReport {
        let checks = updates::check(manifest, |s, id| self.mods.get(&(s, id)));
        UpdateReport {
            available: updates::updates_available(&checks),
            checks,
            stopped: self.stopped.clone(),
        }
    }
}

/// Asks about every GameBanana mod once, then fetches the update posts of the mods that have an update.
pub fn ask_all(manifest: &Manifest, remote: &dyn Remote, initiator: Initiator) -> Answers {
    let wanted: BTreeSet<(Section, u64)> = manifest
        .mods
        .iter()
        .filter_map(|m| match m.source {
            Source::GameBanana { section, mod_id } => Some((section, mod_id)),
            Source::Local { .. } => None,
        })
        .collect();
    let mut answers: HashMap<(Section, u64), RemoteMod> = HashMap::new();
    let mut stopped = None;
    for &(section, id) in &wanted {
        match remote.remote_mod(section, id, initiator) {
            Ok(answer) => {
                answers.insert((section, id), answer);
            }
            Err(e) if stops_the_check(&e) => {
                stopped = Some(e);
                break;
            }
            // This mod only (e.g. a redirect the allowlist refused); it stays "not checked".
            Err(_) => {}
        }
    }
    let first = updates::check(manifest, |s, id| answers.get(&(s, id)));
    if stopped.is_none() {
        for m in &manifest.mods {
            let Source::GameBanana { section, mod_id } = m.source else {
                continue;
            };
            let has_update = first
                .iter()
                .any(|c| c.mod_id == m.id && matches!(c.status, Status::UpdateAvailable(_)));
            if !has_update {
                continue;
            }
            if let Ok(posts) = remote.update_posts(section, mod_id, initiator)
                && let Some(RemoteMod::Listed(listed)) = answers.get_mut(&(section, mod_id))
            {
                listed.posts = posts;
            }
        }
    }
    Answers {
        mods: answers,
        stopped,
    }
}

/// The user's answer in D5 for one replaced GameBanana file: the listed file that replaces it, or `None` to keep the
/// old one and stop reporting it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize)]
pub struct UpdatePick {
    pub replaced: u64,
    pub file: Option<u64>,
}

/// What a pick takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PickPlan {
    /// "Keep the old file": these library files get no successor and are not reported again.
    Keep { old_files: Vec<String> },
    /// The replacement is in the library already (downloaded before, decision 39's "download automatically").
    Present {
        replaced: u64,
        new_files: Vec<String>,
    },
    /// The replacement has to be downloaded (169: only what the user picked).
    Download { replaced: u64, file: u64 },
    /// Every pick was installed before: "Update" was pressed again with what the UI knew earlier. Never beside others.
    Installed,
}

/// The library mod an update is for, with its GameBanana id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateTarget {
    pub section: Section,
    pub mod_id: u64,
    pub name: String,
    pub author: Option<String>,
    pub plans: Vec<PickPlan>,
}

/// Turns the picks of D5 into what each needs, checking they belong to the mod.
pub fn plan_picks(
    manifest: &Manifest,
    library_mod: &str,
    picks: &[UpdatePick],
) -> Result<UpdateTarget, deadloader_core::message::UserMessage> {
    let mistake = |detail: String| {
        deadloader_core::message::UserMessage::new(deadloader_core::message::MessageId::Internal)
            .arg("detail", detail)
    };
    let m = manifest
        .mods
        .iter()
        .find(|m| m.id == library_mod)
        .ok_or_else(|| mistake(format!("no mod {library_mod}")))?;
    let Source::GameBanana { section, mod_id } = m.source else {
        return Err(mistake(format!("{library_mod} is not from GameBanana")));
    };
    let files_of = |remote: u64, current_only: bool| -> Vec<String> {
        m.files
            .iter()
            .filter(|f| f.remote_file_id == Some(remote))
            .filter(|f| {
                !current_only
                    || !matches!(
                        f.successor,
                        Some(deadloader_core::library::Successor::File(_))
                    )
            })
            .map(|f| f.id.clone())
            .collect()
    };
    let mut plans = Vec::new();
    let mut installed = false;
    for pick in picks {
        let old_files = files_of(pick.replaced, true);
        if old_files.is_empty() {
            // The old version was replaced already, or the new one is here and the old one was deleted since.
            let is_here = |file| !files_of(file, false).is_empty();
            if is_here(pick.replaced) || pick.file.is_some_and(is_here) {
                installed = true;
                continue;
            }
            return Err(mistake(format!(
                "{library_mod} has no current file from GameBanana file {}",
                pick.replaced
            )));
        }
        plans.push(match pick.file {
            None => PickPlan::Keep { old_files },
            Some(file) => {
                let present = files_of(file, false);
                if present.is_empty() {
                    PickPlan::Download {
                        replaced: pick.replaced,
                        file,
                    }
                } else {
                    PickPlan::Present {
                        replaced: pick.replaced,
                        new_files: present,
                    }
                }
            }
        });
    }
    if installed && plans.is_empty() {
        plans.push(PickPlan::Installed);
    }
    Ok(UpdateTarget {
        section,
        mod_id,
        name: m.name.clone(),
        author: m.author.clone(),
        plans,
    })
}

/// Why a pasted address can't link a mod (F10); the UI says it next to the field.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum LinkProblem {
    /// Not the address of a GameBanana mod or sound page.
    NotAPage,
    /// The page exists no more, or is hidden.
    Removed { reason: updates::RemovedReason },
}

/// A failed link: our own problem, the catalog's answer (local mode, offline…), or a message.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum LinkFailure {
    Problem(LinkProblem),
    Catalog(CatalogError),
    Message(deadloader_core::message::UserMessage),
}

impl From<deadloader_core::message::UserMessage> for LinkFailure {
    fn from(m: deadloader_core::message::UserMessage) -> Self {
        Self::Message(m)
    }
}

/// F10 + 171: the pasted page address → its listed files → the mod's archives matched to them.
pub fn link_to_page(
    backend: &crate::backend::Backend,
    remote: &dyn Remote,
    library_mod: &str,
    address: &str,
) -> Result<deadloader_core::session::LinkReport, LinkFailure> {
    let (section, id) = deadloader_gamebanana::submission_from_url(address)
        .ok_or(LinkFailure::Problem(LinkProblem::NotAPage))?;
    let section = match section {
        deadloader_catalog::Section::Mod => Section::Mod,
        deadloader_catalog::Section::Sound => Section::Sound,
    };
    match remote.remote_mod(section, id, Initiator::User) {
        Ok(RemoteMod::Listed(listed)) => {
            Ok(backend.link_mod(library_mod, section, id, &listed.files)?)
        }
        Ok(RemoteMod::Removed(reason)) => {
            Err(LinkFailure::Problem(LinkProblem::Removed { reason }))
        }
        Err(e) => Err(LinkFailure::Catalog(e)),
    }
}

/// Errors that would repeat for every other mod.
fn stops_the_check(e: &CatalogError) -> bool {
    matches!(
        e,
        CatalogError::LocalMode
            | CatalogError::Offline { .. }
            | CatalogError::RateLimited { .. }
            | CatalogError::ApiChanged { .. }
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use deadloader_core::library::{Mod, ModFile};
    use deadloader_core::updates::{ListedMod, RemoteFile, RemovedReason};
    use std::cell::RefCell;

    fn lib_file(id: &str, remote: u64, archive: &str) -> ModFile {
        ModFile {
            id: id.to_owned(),
            remote_file_id: Some(remote),
            archive_name: archive.to_owned(),
            inner_path: "pak01_dir.vpk".to_owned(),
            library_path: format!("library/m/{id}.vpk"),
            len: 1,
            sha256: [0; 32],
            version: None,
            successor: None,
            archive_md5: None,
            camera: None,
            repaired_from: None,
        }
    }

    fn gb_mod(id: u64, files: Vec<ModFile>) -> Mod {
        Mod {
            id: format!("gb-{id}"),
            name: format!("mod {id}"),
            author: None,
            source: Source::GameBanana {
                section: Section::Mod,
                mod_id: id,
            },
            files,
        }
    }

    fn listed(files: &[(u64, &str)]) -> RemoteMod {
        RemoteMod::Listed(ListedMod {
            version: Some("2.0".to_owned()),
            date_updated: None,
            files: files
                .iter()
                .map(|&(id, name)| RemoteFile {
                    id,
                    file_name: name.to_owned(),
                    size_bytes: 1,
                    date_added: None,
                    version: None,
                    description: None,
                    md5: None,
                })
                .collect(),
            posts: Vec::new(),
        })
    }

    /// Answers from a table and records what was asked.
    struct Table {
        answers: HashMap<u64, Result<RemoteMod, CatalogError>>,
        asked: RefCell<Vec<String>>,
    }

    impl Remote for Table {
        fn remote_mod(&self, _: Section, id: u64, _: Initiator) -> Result<RemoteMod, CatalogError> {
            self.asked.borrow_mut().push(format!("files {id}"));
            self.answers
                .get(&id)
                .cloned()
                .unwrap_or(Err(CatalogError::NotFound { other_game: None }))
        }

        fn update_posts(
            &self,
            _: Section,
            id: u64,
            _: Initiator,
        ) -> Result<Vec<UpdatePost>, CatalogError> {
            self.asked.borrow_mut().push(format!("posts {id}"));
            Ok(vec![UpdatePost {
                id: 1,
                title: "v2".to_owned(),
                version: Some("2.0".to_owned()),
                date_added: None,
                changelog: Vec::new(),
                file_ids: vec![21],
                text_html: String::new(),
            }])
        }
    }

    fn manifest() -> Manifest {
        Manifest {
            mods: vec![
                gb_mod(1, vec![lib_file("gb-1-1-0", 11, "a.zip")]),
                gb_mod(2, vec![lib_file("gb-2-1-0", 20, "b.zip")]),
                gb_mod(3, vec![lib_file("gb-3-1-0", 30, "c.zip")]),
            ],
            ..Manifest::default()
        }
    }

    #[test]
    fn every_mod_is_asked_once_and_updates_get_their_posts() {
        let table = Table {
            answers: HashMap::from([
                (1, Ok(listed(&[(11, "a.zip")]))),
                // Our file 20 is gone; 21 has the same name.
                (2, Ok(listed(&[(21, "b.zip")]))),
                (3, Ok(RemoteMod::Removed(RemovedReason::Withheld))),
            ]),
            asked: RefCell::new(Vec::new()),
        };
        let report = ask_all(&manifest(), &table, Initiator::User).report(&manifest());
        assert_eq!(report.available, 1);
        assert!(report.stopped.is_none());
        assert_eq!(report.checks[0].status, Status::UpToDate);
        let Status::UpdateAvailable(update) = &report.checks[1].status else {
            panic!("{:?}", report.checks[1]);
        };
        assert_eq!(update.posts.len(), 1, "D5's changelog");
        assert!(matches!(report.checks[2].status, Status::Removed { .. }));
        assert_eq!(
            *table.asked.borrow(),
            ["files 1", "files 2", "files 3", "posts 2"]
        );
    }

    #[test]
    fn local_mode_or_offline_stops_the_check_at_once() {
        let table = Table {
            answers: HashMap::from([(1, Err(CatalogError::Offline { since_unix_ms: 5 }))]),
            asked: RefCell::new(Vec::new()),
        };
        let report = ask_all(&manifest(), &table, Initiator::Auto).report(&manifest());
        assert_eq!(
            report.stopped,
            Some(CatalogError::Offline { since_unix_ms: 5 })
        );
        assert_eq!(*table.asked.borrow(), ["files 1"]);
        assert!(report.checks.iter().all(|c| c.status == Status::NotChecked));
        assert_eq!(report.available, 0);
    }

    #[test]
    fn picks_become_keep_present_or_download() {
        let mut m = manifest();
        // File 21 of mod 2 was downloaded already.
        m.mods[1].files.push(lib_file("gb-2-2-0", 21, "b.zip"));
        let target = plan_picks(
            &m,
            "gb-2",
            &[UpdatePick {
                replaced: 20,
                file: Some(21),
            }],
        )
        .expect("planned");
        assert_eq!((target.section, target.mod_id), (Section::Mod, 2));
        assert_eq!(
            target.plans,
            [PickPlan::Present {
                replaced: 20,
                new_files: vec!["gb-2-2-0".to_owned()]
            }]
        );
        let target = plan_picks(
            &m,
            "gb-1",
            &[UpdatePick {
                replaced: 11,
                file: Some(12),
            }],
        )
        .expect("planned");
        assert_eq!(
            target.plans,
            [PickPlan::Download {
                replaced: 11,
                file: 12
            }]
        );
        let target = plan_picks(
            &m,
            "gb-3",
            &[UpdatePick {
                replaced: 30,
                file: None,
            }],
        )
        .expect("planned");
        assert_eq!(
            target.plans,
            [PickPlan::Keep {
                old_files: vec!["gb-3-1-0".to_owned()]
            }]
        );
    }

    #[test]
    fn picks_that_are_not_the_mods_are_refused() {
        let m = manifest();
        assert!(plan_picks(&m, "gb-9", &[]).is_err());
        assert!(
            plan_picks(
                &m,
                "gb-1",
                &[UpdatePick {
                    replaced: 99,
                    file: None
                }]
            )
            .is_err()
        );
    }

    /// A library with version 1 of a mod in the game, and what the user picks in D5: file 1 replaced by file 2.
    fn haze_v1(
        f: &crate::backend::tests::Fixture,
        game: &crate::backend::tests::FakeGame,
    ) -> (crate::backend::Backend, [UpdatePick; 1]) {
        let backend = f.backend(game);
        backend.apply().expect("applied once, so edits follow");
        backend
            .install_download(
                &f.mod_file("1.bin", "models/haze/body.vmdl_c"),
                &haze(1),
                &deadloader_core::import::NoHooks,
            )
            .expect("version 1");
        let pick = UpdatePick {
            replaced: 1,
            file: Some(2),
        };
        (backend, [pick])
    }

    fn haze(file_id: u64) -> deadloader_core::session::Download {
        deadloader_core::session::Download {
            section: Section::Mod,
            mod_id: 2,
            file_id,
            file_name: "haze.vpk".to_owned(),
            mod_name: "Haze V2".to_owned(),
            author: None,
            version: Some(format!("{file_id}.0")),
        }
    }

    /// The update arrives, as after its download.
    fn haze_v2(
        f: &crate::backend::tests::Fixture,
        backend: &crate::backend::Backend,
    ) -> crate::backend::Changed {
        let step = backend
            .install_update_file(
                &f.mod_file("2.bin", "models/haze/body.vmdl_c"),
                &haze(2),
                1,
                &deadloader_core::import::NoHooks,
            )
            .expect("version 2");
        let crate::backend::UpdateStep::Applied { changed, .. } = step else {
            panic!("{step:?}");
        };
        changed
    }

    #[test]
    fn update_pressed_again_after_the_old_version_was_deleted_is_not_a_mistake() {
        use crate::backend::tests::{Fixture, with_game};
        let f = Fixture::new("updatedeleted");
        let game = with_game(&f);
        let (backend, picks) = haze_v1(&f, &game);
        haze_v2(&f, &backend);
        backend
            .remove("gb-2", Some(vec!["gb-2-1-0".to_owned()]), None)
            .expect("the old version is deleted");
        let target = plan_picks(&backend.manifest().expect("manifest"), "gb-2", &picks)
            .expect("the update is installed");
        assert_eq!(target.plans, [PickPlan::Installed]);
    }

    #[test]
    fn update_pressed_again_after_it_arrived_while_the_game_ran_finishes_it() {
        use crate::backend::UpdateStep;
        use crate::backend::tests::{Fixture, with_game};
        use std::sync::atomic::Ordering;
        let f = Fixture::new("updateagain");
        let game = with_game(&f);
        let (backend, picks) = haze_v1(&f, &game);

        // The download arrives while Deadlock runs: it is in the library and waits for the game to close.
        game.running.store(true, Ordering::Relaxed);
        assert!(haze_v2(&f, &backend).waiting_for_game);

        // The game is closed, and "Update" is pressed again with what the dialog knew.
        game.running.store(false, Ordering::Relaxed);
        let target = plan_picks(&backend.manifest().expect("manifest"), "gb-2", &picks)
            .expect("not a mistake");
        assert_eq!(target.plans, [PickPlan::Installed]);
        let finish = || match backend.finish_update("gb-2").expect("finished") {
            UpdateStep::AlreadyInstalled { mod_id, changed } => {
                assert_eq!(mod_id, "gb-2");
                changed
            }
            step => panic!("{step:?}"),
        };
        let changed = finish();
        assert!(changed.applied, "what waited is in the game now");
        assert!(!changed.library.pending);
        assert!(!finish().applied, "once more changes nothing");
    }

    #[test]
    fn a_pick_that_is_installed_already_does_not_stop_the_others() {
        let mut m = manifest();
        let files = &mut m.mods[1].files;
        files[0].successor = Some(deadloader_core::library::Successor::File(
            "gb-2-2-0".to_owned(),
        ));
        files.push(lib_file("gb-2-2-0", 21, "b.zip"));
        files.push(lib_file("gb-2-3-0", 22, "c.zip"));
        let pick = |replaced, file| UpdatePick {
            replaced,
            file: Some(file),
        };
        let target = plan_picks(&m, "gb-2", &[pick(20, 21), pick(22, 23)]).expect("planned");
        assert_eq!(
            target.plans,
            [PickPlan::Download {
                replaced: 22,
                file: 23
            }]
        );
    }

    #[test]
    fn the_list_of_updates_follows_the_library() {
        use crate::backend::tests::{Fixture, with_game};
        use std::sync::{Arc, Mutex};
        let f = Fixture::new("updatelist");
        let game = with_game(&f);
        let (backend, _) = haze_v1(&f, &game);
        let heard = Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::clone(&heard);
        backend.on_updates(Box::new(move |report| {
            sink.lock().expect("heard").push(report.clone());
        }));
        let take = || std::mem::take(&mut *heard.lock().expect("heard"));
        let table = Table {
            answers: HashMap::from([(2, Ok(listed(&[(2, "haze.vpk")])))]),
            asked: RefCell::new(Vec::new()),
        };
        let ask = || {
            let manifest = backend.manifest().expect("manifest");
            ask_all(&manifest, &table, Initiator::User)
        };

        let report = backend.updates_checked(ask()).expect("report");
        assert_eq!(report.available, 1);
        backend.set_enabled("gb-2", true).expect("on");
        assert!(take().is_empty(), "nothing about updates changed");

        haze_v2(&f, &backend);
        let last = take().pop().expect("the list changed");
        assert_eq!(last.available, 0);
        assert_eq!(last.checks[0].status, Status::UpToDate);
        assert_eq!(table.asked.borrow().len(), 2, "nothing was asked again");

        // The new version is in the game: it can't be deleted from there while the game runs.
        let new_version = || Some(vec!["gb-2-2-0".to_owned()]);
        let running = |on| game.running.store(on, std::sync::atomic::Ordering::Relaxed);
        running(true);
        let refused = backend
            .remove("gb-2", new_version(), None)
            .expect_err("in the game");
        assert_eq!(refused.id, deadloader_core::message::MessageId::E13);
        running(false);
        assert!(take().is_empty());

        // With the new version deleted, the update is there to install again.
        backend.set_enabled("gb-2", false).expect("off");
        backend
            .remove("gb-2", new_version(), None)
            .expect("the new version is deleted");
        let last = take().pop().expect("the list changed");
        assert_eq!(last.available, 1);
        haze_v2(&f, &backend);
        assert_eq!(take().pop().expect("the list changed").available, 0);

        // A deleted mod leaves the list.
        backend.remove("gb-2", None, None).expect("removed");
        assert!(take().pop().expect("changed").checks.is_empty());
    }

    #[test]
    fn a_check_reports_on_the_library_as_it_is_when_the_answers_are_in() {
        use crate::backend::tests::{Fixture, with_game};
        let f = Fixture::new("updaterace");
        let game = with_game(&f);
        let (backend, _) = haze_v1(&f, &game);
        let table = Table {
            answers: HashMap::from([(2, Ok(listed(&[(2, "haze.vpk")])))]),
            asked: RefCell::new(Vec::new()),
        };
        let before = backend.manifest().expect("manifest");
        let answers = ask_all(&before, &table, Initiator::Auto);
        // The update was installed while GameBanana was being asked.
        haze_v2(&f, &backend);
        assert_eq!(
            backend.updates_checked(answers).expect("report").available,
            0
        );
    }

    #[test]
    fn a_pasted_page_links_a_local_mod() {
        use crate::backend::tests::{FakeGame, Fixture};
        let f = Fixture::new("linkpage");
        let backend = f.backend(&FakeGame::default());
        backend
            .import_paths(&[f.mod_file("haze.vpk", "models/haze/body.vmdl_c")])
            .expect("imported");
        let table = Table {
            answers: HashMap::from([(655_209, Ok(listed(&[(101, "haze.vpk")])))]),
            asked: RefCell::new(Vec::new()),
        };
        let report = link_to_page(
            &backend,
            &table,
            "local-1",
            "https://gamebanana.com/mods/655209",
        )
        .expect("linked");
        assert_eq!(report.archives[0].remote_file_id, Some(101));
        assert_eq!(*table.asked.borrow(), ["files 655209"]);
        let manifest = backend.manifest().expect("manifest");
        assert!(matches!(
            manifest.mods[0].source,
            Source::GameBanana {
                mod_id: 655_209,
                ..
            }
        ));
    }

    #[test]
    fn a_bad_address_or_a_removed_page_is_said_plainly() {
        use crate::backend::tests::{FakeGame, Fixture};
        let f = Fixture::new("linkbad");
        let backend = f.backend(&FakeGame::default());
        let table = Table {
            answers: HashMap::from([(7, Ok(RemoteMod::Removed(RemovedReason::Trashed)))]),
            asked: RefCell::new(Vec::new()),
        };
        assert_eq!(
            link_to_page(&backend, &table, "local-1", "https://example.org/mods/7"),
            Err(LinkFailure::Problem(LinkProblem::NotAPage))
        );
        assert!(
            table.asked.borrow().is_empty(),
            "nothing asked for a bad address"
        );
        assert_eq!(
            link_to_page(&backend, &table, "local-1", "gamebanana.com/mods/7"),
            Err(LinkFailure::Problem(LinkProblem::Removed {
                reason: RemovedReason::Trashed
            }))
        );
        assert_eq!(
            serde_json::to_value(LinkFailure::Problem(LinkProblem::NotAPage)).expect("json"),
            serde_json::json!({"kind": "not_a_page"})
        );
    }

    #[test]
    fn a_failure_for_one_mod_leaves_the_others_checked() {
        let table = Table {
            answers: HashMap::from([
                (1, Ok(listed(&[(11, "a.zip")]))),
                (
                    2,
                    Err(CatalogError::Blocked {
                        message: deadloader_core::message::UserMessage::new(
                            deadloader_core::message::MessageId::E16,
                        ),
                    }),
                ),
                (3, Ok(listed(&[(30, "c.zip")]))),
            ]),
            asked: RefCell::new(Vec::new()),
        };
        let report = ask_all(&manifest(), &table, Initiator::User).report(&manifest());
        assert_eq!(report.checks[1].status, Status::NotChecked);
        assert_eq!(report.checks[2].status, Status::UpToDate);
    }
}
