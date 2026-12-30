//! Which files of a mod a profile uses: after an install, when the user must pick a variant, switching variants and
//! moving profiles to an updated file (decisions 23, 24, 136, 137, 144; flow F2, dialog D4).
//!
//! The rule everywhere: per variant group (files that replace each other) one file is active, kept in `variants`; the
//! other files are parts used together, kept in `add_ons`. The user may switch on several files of a group by hand: then
//! `variants` keeps the top one, which wins what they share, and `more_variants` the ones under it, from the top down.
//! Only that list puts more than one file of a group into the game. Otherwise the lists only say which files are on: the
//! order they go into the game in comes from the grouping ([`in_game_order`]).
//!
//! An entry saved when the mod was grouped differently, or before an update, may keep a file in another list. It is read
//! as [`normalise`] would repair it; the next edit of the entry saves it so.

use crate::library::{Profile, ProfileEntry};
use crate::overlap::Grouping;

/// The groups the user must choose in (D4): those with two or more of the just-installed files. One new file in a
/// group simply becomes its active variant (144).
pub fn choices_needed(grouping: &Grouping, new_files: &[String]) -> Vec<Vec<String>> {
    grouping
        .variant_groups
        .iter()
        .map(|g| {
            g.iter()
                .filter(|f| new_files.contains(f))
                .cloned()
                .collect::<Vec<_>>()
        })
        .filter(|news| news.len() >= 2)
        .collect()
}

/// Makes `chosen` active for `mod_id` in `profile`: a mod new to the profile goes to the top (136); a mod already in
/// it keeps its place and is switched on.
pub fn install(profile: &mut Profile, mod_id: &str, grouping: &Grouping, chosen: &[String]) {
    let entry = entry_of(profile, mod_id);
    entry.enabled = true;
    for file in chosen {
        switch_to(entry, grouping, file);
    }
}

/// The entry of `mod_id`; a mod new to the profile gets one at the top (136), switched on.
pub fn entry_of<'a>(profile: &'a mut Profile, mod_id: &str) -> &'a mut ProfileEntry {
    let index = match profile.entries.iter().position(|e| e.mod_id == mod_id) {
        Some(i) => i,
        None => {
            profile.entries.insert(0, ProfileEntry::new(mod_id, true));
            0
        }
    };
    &mut profile.entries[index]
}

/// Activates `file`: in a variant group it takes the place of the group's active file, or goes on top when the user has
/// several of them on; otherwise it is enabled.
pub fn switch_to(entry: &mut ProfileEntry, grouping: &Grouping, file: &str) {
    normalise(entry, grouping);
    let Some(group) = group_of(grouping, file) else {
        entry.add_ons.push(file.to_owned());
        return normalise(entry, grouping);
    };
    let several = entry.more_variants.iter().any(|f| group.contains(f));
    match entry.variants.iter().position(|f| group.contains(f)) {
        Some(i) => {
            let before = std::mem::replace(&mut entry.variants[i], file.to_owned());
            if several {
                entry.more_variants.insert(0, before);
            }
        }
        None => entry.variants.push(file.to_owned()),
    }
    normalise(entry, grouping);
}

/// Of every variant group with a file in `files`, exactly these are on, in this order: the first one wins what they
/// share. Parts among them are enabled.
pub fn switch_to_all(entry: &mut ProfileEntry, grouping: &Grouping, files: &[String]) {
    normalise(entry, grouping);
    for (i, file) in files.iter().enumerate() {
        match group_of(grouping, file) {
            Some(group) if files[..i].iter().any(|f| group.contains(f)) => {
                entry.more_variants.push(file.clone());
            }
            Some(group) => {
                for list in entry.lists_mut() {
                    list.retain(|f| !group.contains(f));
                }
                entry.variants.push(file.clone());
            }
            None => entry.add_ons.push(file.clone()),
        }
    }
    normalise(entry, grouping);
}

/// Another version of a file that is on takes its place among the files of its group.
pub fn put_in_place(entry: &mut ProfileEntry, grouping: &Grouping, old: &str, new: &str) {
    replace_in(entry, old, new);
    normalise(entry, grouping);
}

/// Switches one file off. Whether anything changed: the last file that is on goes off with the mod ([`set_enabled`]).
pub fn switch_off(entry: &mut ProfileEntry, grouping: &Grouping, file: &str) -> bool {
    let mut left = entry.clone();
    normalise(&mut left, grouping);
    if !left.files().any(|f| f == file) || left.files().all(|f| f == file) {
        return false;
    }
    for list in left.lists_mut() {
        list.retain(|f| f != file);
    }
    // The next variant of the group moves up.
    normalise(&mut left, grouping);
    *entry = left;
    true
}

/// Repairs an entry against the mod's grouping: unknown files dropped, every file in its list, and one file per group
/// (the first listed) with those of `more_variants` under it.
pub fn normalise(entry: &mut ProfileEntry, grouping: &Grouping) {
    let mut active_groups: Vec<usize> = Vec::new();
    let mut fixed = ProfileEntry::new(&entry.mod_id, entry.enabled);
    let chosen = entry.variants.iter().chain(&entry.add_ons);
    let listed = chosen
        .map(|f| (f, false))
        .chain(entry.more_variants.iter().map(|f| (f, true)));
    for (file, more) in listed {
        if let Some(g) = group_index(grouping, file) {
            if !active_groups.contains(&g) {
                active_groups.push(g);
                fixed.variants.push(file.clone());
            } else if more && !fixed.files().any(|f| f == file) {
                fixed.more_variants.push(file.clone());
            }
        } else if grouping.standalone.contains(file) && !fixed.add_ons.contains(file) {
            fixed.add_ons.push(file.clone());
        }
    }
    *entry = fixed;
}

/// The files of an entry that are on, in the order the game gets them: by the units of the grouping, so neither the list
/// a file is kept in nor what was switched on first decides which part wins a shared texture. Several files of one unit
/// go in the order the user gave them. Files the grouping doesn't know come last.
pub fn in_game_order(entry: &ProfileEntry, grouping: &Grouping) -> Vec<String> {
    let mut known = entry.clone();
    normalise(&mut known, grouping);
    let unknown = entry
        .files()
        .filter(|f| group_index(grouping, f).is_none() && !grouping.standalone.contains(f));
    let mut files: Vec<String> = known.files().chain(unknown).cloned().collect();
    files.sort_by_key(|f| {
        let unit = grouping.units.iter().position(|u| u.contains(f));
        unit.unwrap_or(usize::MAX)
    });
    files
}

/// [`in_game_order`], working out the grouping only when there is something to order: most mods have one file.
pub fn files_on(entry: &ProfileEntry, grouping: impl FnOnce() -> Grouping) -> Vec<String> {
    if entry.files().nth(1).is_none() {
        return entry.files().cloned().collect();
    }
    in_game_order(entry, &grouping())
}

/// `files` of one mod, first wins, in a form in which two lists are equal when the user would call them the same: the
/// order counts only among the files of a variant group. Which part comes first is not the user's choice.
pub fn comparable(mut files: Vec<String>, grouping: &Grouping) -> Vec<String> {
    fn unit<'a>(file: &'a String, grouping: &'a Grouping) -> &'a String {
        group_of(grouping, file)
            .and_then(|g| g.first())
            .unwrap_or(file)
    }
    files.sort_by(|a, b| unit(a, grouping).cmp(unit(b, grouping)));
    files
}

/// After an update (137): every profile that used `old` of `mod_id` uses `new` instead. Returns the indexes of the
/// profiles that changed (the caller saves them).
pub fn replace_file(profiles: &mut [Profile], mod_id: &str, old: &str, new: &str) -> Vec<usize> {
    let mut changed = Vec::new();
    for (i, profile) in profiles.iter_mut().enumerate() {
        let mut touched = false;
        for entry in profile.entries.iter_mut().filter(|e| e.mod_id == mod_id) {
            touched |= replace_in(entry, old, new);
        }
        if touched {
            changed.push(i);
        }
    }
    changed
}

/// Whether the entry names `old`; `new` stands in its place then.
fn replace_in(entry: &mut ProfileEntry, old: &str, new: &str) -> bool {
    let mut found = false;
    for f in entry.lists_mut().into_iter().flatten() {
        if f == old {
            *f = new.to_owned();
            found = true;
        }
    }
    found
}

/// The toggle in the library list: the mod keeps its place and choices. Whether anything changed.
pub fn set_enabled(profile: &mut Profile, mod_id: &str, enabled: bool) -> bool {
    match profile.entries.iter_mut().find(|e| e.mod_id == mod_id) {
        Some(e) if e.enabled != enabled => {
            e.enabled = enabled;
            true
        }
        _ => false,
    }
}

fn group_of<'a>(grouping: &'a Grouping, file: &str) -> Option<&'a Vec<String>> {
    grouping.variant_groups.get(group_index(grouping, file)?)
}

fn group_index(grouping: &Grouping, file: &str) -> Option<usize> {
    grouping
        .variant_groups
        .iter()
        .position(|g| g.iter().any(|f| f == file))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::{Profile, ProfileEntry};
    use crate::overlap::Grouping;

    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| x.to_string()).collect()
    }

    fn grouping(groups: &[&[&str]], standalone: &[&str]) -> Grouping {
        Grouping {
            variant_groups: groups.iter().map(|g| s(g)).collect(),
            standalone: s(standalone),
            units: Vec::new(),
        }
    }

    fn entry(mod_id: &str, variants: &[&str], add_ons: &[&str]) -> ProfileEntry {
        several(mod_id, variants, &[], add_ons)
    }

    fn several(mod_id: &str, variants: &[&str], more: &[&str], add_ons: &[&str]) -> ProfileEntry {
        ProfileEntry {
            mod_id: mod_id.into(),
            variants: s(variants),
            more_variants: s(more),
            add_ons: s(add_ons),
            enabled: true,
        }
    }

    /// What is on; the grouping of a test may leave out the units, then in the order of the groups.
    fn on(e: &ProfileEntry, g: &Grouping) -> Vec<String> {
        let units = g.variant_groups.iter().cloned();
        let units = units.chain(g.standalone.iter().map(|f| vec![f.clone()]));
        let g = Grouping {
            units: units.collect(),
            ..g.clone()
        };
        in_game_order(e, &g)
    }

    fn profile(entries: Vec<ProfileEntry>) -> Profile {
        Profile {
            name: "Main".into(),
            game_root: None,
            entries,
        }
    }

    #[test]
    fn several_new_files_of_one_group_need_a_choice() {
        // A fresh archive with colour options (D4).
        let g = grouping(&[&["red", "blue", "green"]], &["hat"]);
        assert_eq!(
            choices_needed(&g, &s(&["red", "blue", "green", "hat"])),
            [s(&["red", "blue", "green"])]
        );
    }

    #[test]
    fn one_new_file_in_a_group_needs_no_choice() {
        // The second colour of a mod downloaded later becomes the active variant (144).
        let g = grouping(&[&["red", "blue"]], &[]);
        assert!(choices_needed(&g, &s(&["blue"])).is_empty());
    }

    #[test]
    fn a_choice_is_only_among_the_new_files() {
        let g = grouping(&[&["old", "new1", "new2"]], &[]);
        assert_eq!(
            choices_needed(&g, &s(&["new1", "new2"])),
            [s(&["new1", "new2"])]
        );
    }

    #[test]
    fn a_new_mod_goes_to_the_top_with_its_add_ons() {
        let mut p = profile(vec![entry("other", &[], &["o"])]);
        let g = grouping(&[&["red", "blue"]], &["hat"]);
        install(&mut p, "skin", &g, &s(&["blue", "hat"]));
        assert_eq!(p.entries[0], entry("skin", &["blue"], &["hat"]));
        assert_eq!(p.entries[1].mod_id, "other");
    }

    #[test]
    fn a_new_variant_replaces_the_active_one_and_the_mod_keeps_its_place() {
        let mut p = profile(vec![
            entry("other", &[], &["o"]),
            entry("skin", &["red"], &["hat"]),
        ]);
        let g = grouping(&[&["red", "blue"]], &["hat"]);
        install(&mut p, "skin", &g, &s(&["blue"]));
        assert_eq!(p.entries[1], entry("skin", &["blue"], &["hat"]));
        assert_eq!(p.entries[0].mod_id, "other");
    }

    #[test]
    fn an_add_on_that_now_overlaps_the_new_file_becomes_a_variant() {
        // "hat" was alone; the new "hat2" changes the same files, so they form a group and the new one wins.
        let mut p = profile(vec![entry("skin", &[], &["hat"])]);
        let g = grouping(&[&["hat", "hat2"]], &[]);
        install(&mut p, "skin", &g, &s(&["hat2"]));
        assert_eq!(p.entries[0], entry("skin", &["hat2"], &[]));
    }

    #[test]
    fn switching_picks_one_variant_of_its_group() {
        let mut e = entry("skin", &["red", "big"], &["hat"]);
        let g = grouping(&[&["red", "blue"], &["big", "small"]], &["hat"]);
        switch_to(&mut e, &g, "blue");
        assert_eq!(e, entry("skin", &["blue", "big"], &["hat"]));
    }

    #[test]
    fn switching_to_a_standalone_file_enables_it() {
        let mut e = entry("skin", &["red"], &[]);
        let g = grouping(&[&["red", "blue"]], &["hat"]);
        switch_to(&mut e, &g, "hat");
        assert_eq!(e, entry("skin", &["red"], &["hat"]));
    }

    #[test]
    fn normalising_leaves_at_most_one_file_per_group() {
        // A hand-edited profile listing two colours keeps the first.
        let mut e = entry("skin", &["red", "blue"], &["blue", "hat", "gone"]);
        let g = grouping(&[&["red", "blue"]], &["hat"]);
        normalise(&mut e, &g);
        assert_eq!(e, entry("skin", &["red"], &["hat"]));
    }

    #[test]
    fn a_variant_that_is_a_part_now_stays_on_when_the_other_part_joins_it() {
        // Saved when the two still were variants of each other.
        let mut e = entry("rem", &["costume"], &[]);
        let g = grouping(&[], &["costume", "helpers"]);
        switch_to(&mut e, &g, "helpers");
        assert_eq!(e, entry("rem", &[], &["costume", "helpers"]));
    }

    #[test]
    fn the_order_in_the_game_comes_from_the_grouping_and_not_from_the_lists() {
        let g = Grouping {
            units: vec![s(&["costume"]), s(&["helpers-1", "helpers-2"]), s(&["hat"])],
            ..grouping(&[&["helpers-1", "helpers-2"]], &["costume", "hat"])
        };
        for e in [
            entry("rem", &["helpers-2"], &["costume", "hat"]),
            entry("rem", &["costume"], &["hat", "helpers-2"]),
        ] {
            assert_eq!(in_game_order(&e, &g), ["costume", "helpers-2", "hat"]);
        }
        let e = several("rem", &["helpers-2"], &["helpers-1"], &["hat", "costume"]);
        assert_eq!(
            in_game_order(&e, &g),
            ["costume", "helpers-2", "helpers-1", "hat"]
        );
    }

    #[test]
    fn a_part_is_switched_off_wherever_the_profile_keeps_it() {
        let g = grouping(&[], &["costume", "helpers"]);
        let mut e = entry("rem", &["costume"], &["helpers"]);
        assert!(switch_off(&mut e, &g, "costume"));
        assert_eq!(e, entry("rem", &[], &["helpers"]));
        assert!(!switch_off(&mut e, &g, "costume"), "already off");
    }

    #[test]
    fn the_last_file_is_not_switched_off() {
        // The mod's own switch does that.
        let g = grouping(&[&["red", "blue"]], &["hat"]);
        for (mut only, file) in [
            (entry("skin", &[], &["hat"]), "hat"),
            (entry("skin", &["red"], &[]), "red"),
        ] {
            let before = only.clone();
            assert!(!switch_off(&mut only, &g, file));
            assert_eq!(only, before);
        }
        let mut e = entry("skin", &["red"], &["hat"]);
        assert!(!switch_off(&mut e, &g, "blue"), "off already");
        assert!(switch_off(&mut e, &g, "red"), "the part stays on");
        assert_eq!(e, entry("skin", &[], &["hat"]));
    }

    #[test]
    fn several_variants_of_a_group_are_on_in_the_order_given() {
        let g = grouping(&[&["red", "blue", "green"], &["big", "small"]], &["hat"]);
        let mut e = entry("skin", &["red", "big"], &["hat"]);
        switch_to_all(&mut e, &g, &s(&["green", "red"]));
        assert_eq!(e, several("skin", &["big", "green"], &["red"], &["hat"]));
        assert_eq!(on(&e, &g), ["green", "red", "big", "hat"]);
        // Another order, and a file named twice.
        switch_to_all(&mut e, &g, &s(&["red", "green", "red"]));
        assert_eq!(e, several("skin", &["big", "red"], &["green"], &["hat"]));
        // Back to one.
        switch_to_all(&mut e, &g, &s(&["red"]));
        assert_eq!(e, entry("skin", &["big", "red"], &["hat"]));
    }

    #[test]
    fn a_file_that_joins_several_variants_goes_on_top_of_them() {
        let g = grouping(&[&["red", "blue", "green"]], &[]);
        let mut e = several("skin", &["red"], &["blue"], &[]);
        switch_to(&mut e, &g, "green");
        assert_eq!(e, several("skin", &["green"], &["red", "blue"], &[]));
        switch_to(&mut e, &g, "blue");
        assert_eq!(e, several("skin", &["blue"], &["green", "red"], &[]));
    }

    #[test]
    fn another_version_of_a_variant_takes_its_place() {
        let g = grouping(&[&["red", "blue", "blue-2"]], &[]);
        let mut e = several("skin", &["red"], &["blue"], &[]);
        put_in_place(&mut e, &g, "blue", "blue-2");
        assert_eq!(e, several("skin", &["red"], &["blue-2"], &[]));
        // It was on as well.
        let mut e = several("skin", &["blue"], &["red", "blue-2"], &[]);
        put_in_place(&mut e, &g, "blue", "blue-2");
        assert_eq!(e, several("skin", &["blue-2"], &["red"], &[]));
    }

    #[test]
    fn switching_the_top_variant_off_leaves_the_next_one_on_top() {
        let g = grouping(&[&["red", "blue", "green"]], &[]);
        let mut e = several("skin", &["red"], &["blue", "green"], &[]);
        assert!(switch_off(&mut e, &g, "red"));
        assert_eq!(e, several("skin", &["blue"], &["green"], &[]));
        assert!(switch_off(&mut e, &g, "green"));
        assert_eq!(e, entry("skin", &["blue"], &[]));
    }

    #[test]
    fn two_files_of_a_group_are_both_on_only_when_the_user_said_so() {
        // Saved when red and hat did not overlap yet, or by hand: one per group, as 0.2.2 left it.
        let g = grouping(&[&["red", "blue", "hat"]], &[]);
        for e in [
            entry("skin", &["red", "blue"], &[]),
            entry("skin", &["red"], &["hat"]),
        ] {
            assert_eq!(on(&e, &g), ["red"]);
        }
        let mut e = several("skin", &["red"], &["blue", "red", "blue"], &["hat"]);
        assert_eq!(on(&e, &g), ["red", "blue"]);
        normalise(&mut e, &g);
        assert_eq!(e, several("skin", &["red"], &["blue"], &[]));
    }

    #[test]
    fn several_variants_stay_on_when_the_grouping_changes() {
        let e = several("skin", &["red"], &["blue", "hat"], &[]);
        for (g, repaired) in [
            // The top one is a part now: the next one leads the group.
            (
                grouping(&[&["blue", "hat"]], &["red"]),
                several("skin", &["blue"], &["hat"], &["red"]),
            ),
            // One of the others is.
            (
                grouping(&[&["red", "blue"]], &["hat"]),
                several("skin", &["red"], &["blue"], &["hat"]),
            ),
            // All are.
            (
                grouping(&[], &["red", "blue", "hat"]),
                entry("skin", &[], &["red", "blue", "hat"]),
            ),
            // The top one is gone.
            (
                grouping(&[&["blue", "hat"]], &[]),
                several("skin", &["blue"], &["hat"], &[]),
            ),
        ] {
            let mut e = e.clone();
            normalise(&mut e, &g);
            assert_eq!(e, repaired);
        }
    }

    #[test]
    fn a_file_the_grouping_does_not_know_is_kept_for_the_caller() {
        // The caller says that it is gone; without a grouping (one file) nothing is dropped either.
        let g = grouping(&[&["red", "blue"]], &[]);
        assert_eq!(on(&entry("skin", &["red"], &["gone"]), &g), ["red", "gone"]);
        let none = Grouping::default();
        assert_eq!(on(&entry("skin", &["red"], &[]), &none), ["red"]);
    }

    #[test]
    fn an_order_is_compared_only_among_the_variants_of_a_group() {
        let g = grouping(&[&["red", "blue"]], &["hat", "belt"]);
        let same = |a: &[&str], b: &[&str]| comparable(s(a), &g) == comparable(s(b), &g);
        assert!(same(
            &["hat", "red", "belt", "blue"],
            &["red", "blue", "belt", "hat"]
        ));
        assert!(!same(&["red", "blue"], &["blue", "red"]));
        assert!(!same(&["red", "hat"], &["blue", "hat"]));
    }

    #[test]
    fn an_update_moves_every_profile_to_the_new_file() {
        // 137: the new version becomes active wherever the old one was used; the old file stays in the library.
        let mut profiles = [
            profile(vec![entry("skin", &["v1"], &[])]),
            profile(vec![entry("skin", &[], &["v1"])]),
            profile(vec![entry("skin", &["other"], &[])]),
        ];
        let changed = replace_file(&mut profiles, "skin", "v1", "v2");
        assert_eq!(changed, [0, 1]);
        assert_eq!(profiles[0].entries[0], entry("skin", &["v2"], &[]));
        assert_eq!(profiles[1].entries[0], entry("skin", &[], &["v2"]));
        assert_eq!(profiles[2].entries[0], entry("skin", &["other"], &[]));
        // Also below the top one, in its place.
        let mut profiles = [profile(vec![several("skin", &["a"], &["v1", "b"], &[])])];
        assert_eq!(replace_file(&mut profiles, "skin", "v1", "v2"), [0]);
        assert_eq!(
            profiles[0].entries[0],
            several("skin", &["a"], &["v2", "b"], &[])
        );
    }

    #[test]
    fn a_disabled_mod_keeps_its_place_in_the_order() {
        // S4 shows every mod of the profile in order, with a toggle; switching off and on again must not move it.
        let mut p = profile(vec![entry("a", &[], &["a1"]), entry("b", &[], &["b1"])]);
        assert!(set_enabled(&mut p, "a", false));
        assert!(!set_enabled(&mut p, "a", false), "already off");
        assert_eq!(p.entries[0].mod_id, "a");
        assert!(!p.entries[0].enabled);
        assert!(set_enabled(&mut p, "a", true));
        assert_eq!(p.entries[0], entry("a", &[], &["a1"]));
        assert!(!set_enabled(&mut p, "missing", true), "not in the profile");
    }

    #[test]
    fn installing_a_file_of_a_disabled_mod_turns_it_on_where_it_is() {
        let mut p = profile(vec![
            entry("other", &[], &["o"]),
            entry("skin", &["red"], &[]),
        ]);
        p.entries[1].enabled = false;
        let g = grouping(&[&["red", "blue"]], &[]);
        install(&mut p, "skin", &g, &s(&["blue"]));
        assert_eq!(p.entries[1], entry("skin", &["blue"], &[]));
    }
}
