//! Which mod files change the same game files: variant groups inside a mod (decision 144) and conflicts between
//! mods (decision 133).
//!
//! Works on VPK directory entries (path + CRC32). Paths are compared without case, like the game's filesystem.
//! Files in the package root (`README.txt`, credits) are ignored: authors put them in every VPK and the game doesn't
//! load them, so they would make unrelated files look like variants or conflicts. So are the engine's stock textures,
//! which every package brings along.

use std::collections::{BTreeMap, BTreeSet, HashMap};

/// The directory of one mod file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileIndex {
    pub id: String,
    pub entries: Vec<(String, u32)>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Grouping {
    /// Files that replace each other; one per group can be active. Members in input order.
    pub variant_groups: Vec<Vec<String>>,
    /// Files that are used together (parts / add-ons), see [`group`].
    pub standalone: Vec<String>,
    /// Every file, in the order the game gets them: the first unit wins what units share. A unit is a variant group or
    /// a standalone file.
    pub units: Vec<Vec<String>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Conflict {
    pub winner: String,
    pub loser: String,
    /// Game files both change differently, sorted.
    pub paths: Vec<String>,
}

/// The engine's own textures, which the mod tools compile into every package they build. The pictures are the same in
/// all of them; the bytes are not, because each copy names the author's own addon.
const STOCK_TEXTURES: &str = "materials/default/";

/// The key a game file is compared by, or `None` for files that say nothing about what a mod changes: those in the
/// package root and the stock textures.
pub(crate) fn game_path(path: &str) -> Option<String> {
    let key = path.to_ascii_lowercase();
    (key.contains('/') && !key.starts_with(STOCK_TEXTURES)).then_some(key)
}

/// The key of a stock texture, `None` for every other file.
pub(crate) fn stock_path(path: &str) -> Option<String> {
    let key = path.to_ascii_lowercase();
    key.starts_with(STOCK_TEXTURES).then_some(key)
}

fn is_model(key: &str) -> bool {
    key.ends_with(".vmdl_c")
}

fn is_texture_or_material(key: &str) -> bool {
    key.ends_with(".vtex_c") || key.ends_with(".vmat_c")
}

/// Sets of indexes that can be joined; a set is named by its lowest member.
struct Sets(Vec<usize>);

impl Sets {
    fn new(len: usize) -> Self {
        Self((0..len).collect())
    }
    fn root(&mut self, mut i: usize) -> usize {
        while self.0[i] != i {
            self.0[i] = self.0[self.0[i]];
            i = self.0[i];
        }
        i
    }
    fn join(&mut self, a: usize, b: usize) {
        let (a, b) = (self.root(a), self.root(b));
        self.0[a.max(b)] = a.min(b);
    }
}

/// Groups the files of one mod into variant groups and standalone files.
///
/// Two files that change the same game file are variants, with one exception: when both bring models of their own and
/// share only textures and materials, they are parts of one look (a hero and the hero's pet in the same costume) and
/// are used together. Overlaps chain: a file that is a variant of two parts puts all three into one group, because only
/// one of them can be on beside it. The grouping doesn't depend on the order of `files`.
///
/// Units (a variant group, or a part on its own) that share a texture are ordered by how many game files they change,
/// most first, whatever order they were downloaded in: the first one wins the shared texture. A variant group counts as
/// its first file, so another version of one part doesn't change who wins.
pub fn group(files: &[FileIndex]) -> Grouping {
    struct Shared {
        first: usize,
        /// Whoever changes this game file is a variant of the others that do.
        variants: bool,
    }
    let keys: Vec<Vec<String>> = files
        .iter()
        .map(|f| f.entries.iter().filter_map(|(p, _)| game_path(p)).collect())
        .collect();
    let mut shared: HashMap<&str, Shared> = HashMap::new();
    for (i, own) in keys.iter().enumerate() {
        let has_model = own.iter().any(|k| is_model(k));
        for key in own {
            let variants = !has_model || !is_texture_or_material(key);
            shared
                .entry(key)
                .and_modify(|s| s.variants |= variants)
                .or_insert(Shared { first: i, variants });
        }
    }
    let mut variants = Sets::new(files.len());
    // Variants, and parts that share something.
    let mut related = Sets::new(files.len());
    for (i, own) in keys.iter().enumerate() {
        for s in own.iter().filter_map(|key| shared.get(key.as_str())) {
            related.join(i, s.first);
            if s.variants {
                variants.join(i, s.first);
            }
        }
    }

    let mut members: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for i in 0..files.len() {
        members.entry(variants.root(i)).or_default().push(i);
    }
    let units: Vec<Vec<usize>> = members.into_values().collect();
    // Related units swap places among themselves; the others keep the place the input gave them.
    let mut places: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (u, unit) in units.iter().enumerate() {
        places.entry(related.root(unit[0])).or_default().push(u);
    }
    let size = |u: usize| keys[units[u][0]].len();
    let mut order: Vec<usize> = (0..units.len()).collect();
    for places in places.into_values() {
        let mut sorted = places.clone();
        sorted.sort_by_key(|&u| std::cmp::Reverse(size(u)));
        for (place, u) in places.into_iter().zip(sorted) {
            order[place] = u;
        }
    }

    let mut grouping = Grouping::default();
    for u in order {
        let ids: Vec<String> = units[u].iter().map(|&i| files[i].id.clone()).collect();
        if ids.len() > 1 {
            grouping.variant_groups.push(ids.clone());
        } else {
            grouping.standalone.extend(ids.iter().cloned());
        }
        grouping.units.push(ids);
    }
    grouping
}

/// Conflicts between enabled files in priority order (first wins). Identical content (same CRC32) is not a conflict.
pub fn conflicts(ordered: &[FileIndex]) -> Vec<Conflict> {
    let mut first: HashMap<String, (usize, u32, &str)> = HashMap::new();
    let mut pairs: BTreeMap<(usize, usize), BTreeSet<String>> = BTreeMap::new();
    for (i, file) in ordered.iter().enumerate() {
        for (path, crc) in &file.entries {
            let Some(key) = game_path(path) else { continue };
            match first.get(&key) {
                Some(&(w, wcrc, wpath)) if w != i && wcrc != *crc => {
                    pairs.entry((w, i)).or_default().insert(wpath.to_owned());
                }
                Some(_) => {}
                None => {
                    first.insert(key, (i, *crc, path.as_str()));
                }
            }
        }
    }
    pairs
        .into_iter()
        .map(|((w, l), paths)| Conflict {
            winner: ordered[w].id.clone(),
            loser: ordered[l].id.clone(),
            paths: paths.into_iter().collect(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn index(id: &str, entries: &[(&str, u32)]) -> FileIndex {
        FileIndex {
            id: id.to_owned(),
            entries: entries.iter().map(|&(p, c)| (p.to_owned(), c)).collect(),
        }
    }

    fn ids(v: &[String]) -> Vec<&str> {
        v.iter().map(String::as_str).collect()
    }

    #[test]
    fn colour_options_of_one_skin_form_one_variant_group() {
        let files: Vec<FileIndex> = ["base", "crimson", "cherry", "skyblue"]
            .iter()
            .map(|c| {
                index(
                    c,
                    &[
                        ("models/heroes/celeste/legs.vmdl_c", 1),
                        ("materials/celeste/legs.vtex_c", 2),
                    ],
                )
            })
            .collect();
        let g = group(&files);
        assert_eq!(g.variant_groups.len(), 1);
        assert_eq!(
            ids(&g.variant_groups[0]),
            ["base", "crimson", "cherry", "skyblue"]
        );
        assert!(g.standalone.is_empty());
    }

    #[test]
    fn files_that_change_different_things_are_standalone() {
        let g = group(&[
            index("skin", &[("models/heroes/haze/body.vmdl_c", 1)]),
            index("sounds", &[("sounds/heroes/haze/ult.vsnd_c", 2)]),
        ]);
        assert!(g.variant_groups.is_empty());
        assert_eq!(ids(&g.standalone), ["skin", "sounds"]);
    }

    #[test]
    fn files_in_the_package_root_do_not_make_files_variants() {
        // Mod authors put README.txt / credits in the root of every VPK; the game doesn't care about them.
        let g = group(&[
            index(
                "skin",
                &[("README.txt", 0), ("models/heroes/haze/body.vmdl_c", 1)],
            ),
            index(
                "sounds",
                &[("README.txt", 0), ("sounds/heroes/haze/ult.vsnd_c", 2)],
            ),
        ]);
        assert!(g.variant_groups.is_empty());
    }

    #[test]
    fn paths_match_without_case() {
        let g = group(&[
            index("a", &[("Models/Heroes/Haze/Body.vmdl_c", 1)]),
            index("b", &[("models/heroes/haze/body.vmdl_c", 2)]),
        ]);
        assert_eq!(g.variant_groups.len(), 1);
    }

    #[test]
    fn overlaps_chain_into_one_group() {
        let g = group(&[
            index("a", &[("x/1", 1)]),
            index("b", &[("x/1", 1), ("x/2", 1)]),
            index("c", &[("x/2", 1)]),
            index("d", &[("y/1", 1)]),
        ]);
        assert_eq!(g.variant_groups.len(), 1);
        assert_eq!(ids(&g.variant_groups[0]), ["a", "b", "c"]);
        assert_eq!(ids(&g.standalone), ["d"]);
    }

    #[test]
    fn two_independent_variant_groups_stay_apart() {
        let g = group(&[
            index("red", &[("models/body", 1)]),
            index("blue", &[("models/body", 2)]),
            index("voice-a", &[("sounds/vo", 3)]),
            index("voice-b", &[("sounds/vo", 4)]),
        ]);
        assert_eq!(g.variant_groups.len(), 2);
        assert_eq!(ids(&g.variant_groups[0]), ["red", "blue"]);
        assert_eq!(ids(&g.variant_groups[1]), ["voice-a", "voice-b"]);
    }

    #[test]
    fn the_higher_file_wins_a_conflict() {
        let c = conflicts(&[
            index(
                "yamato-redesign",
                &[
                    ("models/heroes/yamato/body.vmdl_c", 10),
                    ("ui/icon.vtex_c", 1),
                ],
            ),
            index(
                "yamato-remodel",
                &[("models/heroes/yamato/body.vmdl_c", 20)],
            ),
        ]);
        assert_eq!(
            c,
            [Conflict {
                winner: "yamato-redesign".into(),
                loser: "yamato-remodel".into(),
                paths: vec!["models/heroes/yamato/body.vmdl_c".into()],
            }]
        );
    }

    #[test]
    fn identical_files_are_not_conflicts() {
        assert!(
            conflicts(&[
                index("a", &[("x/shared", 5)]),
                index("b", &[("x/shared", 5)])
            ])
            .is_empty()
        );
    }

    #[test]
    fn root_files_are_not_conflicts() {
        assert!(
            conflicts(&[
                index("a", &[("README.txt", 1)]),
                index("b", &[("README.txt", 2)])
            ])
            .is_empty()
        );
    }

    #[test]
    fn the_winner_is_reported_against_each_loser() {
        let c = conflicts(&[
            index("a", &[("x/p", 1)]),
            index("b", &[("x/p", 2)]),
            index("c", &[("x/p", 3)]),
        ]);
        let pairs: Vec<(&str, &str)> = c
            .iter()
            .map(|c| (c.winner.as_str(), c.loser.as_str()))
            .collect();
        assert_eq!(pairs, [("a", "b"), ("a", "c")]);
    }

    #[test]
    fn reordering_flips_the_winner() {
        let c = conflicts(&[index("b", &[("x/p", 2)]), index("a", &[("x/p", 1)])]);
        assert_eq!((c[0].winner.as_str(), c[0].loser.as_str()), ("b", "a"));
    }

    #[test]
    fn conflicting_paths_are_sorted_and_grouped_per_pair() {
        let c = conflicts(&[
            index("a", &[("z/2", 1), ("z/1", 1), ("q/3", 1)]),
            index("b", &[("z/1", 9), ("z/2", 9), ("q/3", 1)]),
        ]);
        assert_eq!(c.len(), 1);
        assert_eq!(c[0].paths, ["z/1", "z/2"]);
    }

    /// The costume of a hero: its model, its own textures, and what the mod tools add to every package.
    fn costume() -> FileIndex {
        index(
            "costume",
            &[
                ("models/heroes/rem/rem.vmdl_c", 1),
                ("models/heroes/rem/materials/coat.vtex_c", 2),
                ("models/heroes/rem/materials/hair.vmat_c", 3),
                ("materials/default/default_mask_tga_1.vtex_c", 4),
            ],
        )
    }

    /// The hero's helpers in the same costume: other models, some of the same textures.
    fn helpers() -> FileIndex {
        index(
            "helpers",
            &[
                ("models/abilities/rem/helper.vmdl_c", 11),
                ("models/heroes/rem/materials/hair.vmat_c", 13),
                ("materials/default/default_mask_tga_1.vtex_c", 14),
            ],
        )
    }

    #[test]
    fn stock_textures_do_not_make_files_variants() {
        let g = group(&[
            index(
                "skin",
                &[
                    ("models/heroes/haze/body.vmdl_c", 1),
                    ("materials/default/default_ao_tga_1.vtex_c", 1),
                ],
            ),
            index(
                "recolour",
                &[
                    ("materials/heroes/haze/gun.vtex_c", 1),
                    ("Materials/Default/default_ao_tga_1.vtex_c", 2),
                ],
            ),
        ]);
        assert!(g.variant_groups.is_empty());
        assert_eq!(ids(&g.standalone), ["skin", "recolour"]);
    }

    #[test]
    fn stock_textures_are_not_conflicts() {
        // The mod tools write the author's own addon name into each copy, so the CRC32 differs.
        let stock = "materials/default/default_ao_tga_1.vtex_c";
        assert!(conflicts(&[index("a", &[(stock, 1)]), index("b", &[(stock, 2)])]).is_empty());
        let own = "materials/defaults/ao.vtex_c";
        assert_eq!(
            conflicts(&[index("a", &[(own, 1)]), index("b", &[(own, 2)])]).len(),
            1
        );
    }

    #[test]
    fn a_shared_texture_that_differs_is_still_a_conflict_between_mods() {
        let c = conflicts(&[costume(), helpers()]);
        assert_eq!(c.len(), 1);
        assert_eq!(c[0].paths, ["models/heroes/rem/materials/hair.vmat_c"]);
    }

    #[test]
    fn files_with_models_of_their_own_that_share_only_textures_are_parts() {
        let g = group(&[costume(), helpers()]);
        assert!(g.variant_groups.is_empty());
        assert_eq!(ids(&g.standalone), ["costume", "helpers"]);
    }

    #[test]
    fn a_file_without_a_model_is_a_variant_of_the_skin_it_recolours() {
        let recolour = index(
            "recolour",
            &[("models/heroes/rem/materials/coat.vtex_c", 9)],
        );
        let g = group(&[costume(), recolour]);
        assert_eq!(g.variant_groups.len(), 1);
        assert_eq!(ids(&g.variant_groups[0]), ["costume", "recolour"]);
    }

    #[test]
    fn files_that_share_a_model_or_anything_else_than_textures_are_variants() {
        for shared in ["models/heroes/rem/rem.vmdl_c", "particles/rem/q.vpcf_c"] {
            let mut a = costume();
            let mut b = helpers();
            for file in [&mut a, &mut b] {
                file.entries.push((shared.to_owned(), 7));
            }
            assert_eq!(group(&[a, b]).variant_groups.len(), 1, "{shared}");
        }
    }

    #[test]
    fn colours_of_one_part_are_variants_and_the_other_part_stays_on_its_own() {
        let mut red = costume();
        red.id = "red".into();
        let g = group(&[costume(), helpers(), red]);
        assert_eq!(g.variant_groups.len(), 1);
        assert_eq!(ids(&g.variant_groups[0]), ["costume", "red"]);
        assert_eq!(ids(&g.standalone), ["helpers"]);
    }

    #[test]
    fn a_file_that_overlaps_two_parts_puts_them_all_into_one_group() {
        // One of three can be on: the third replaces something of both.
        let recolour = index(
            "recolour",
            &[("models/heroes/rem/materials/hair.vmat_c", 9)],
        );
        let g = group(&[costume(), helpers(), recolour]);
        assert_eq!(g.variant_groups.len(), 1);
        assert_eq!(g.variant_groups[0].len(), 3);
        assert!(g.standalone.is_empty());
    }

    #[test]
    fn the_order_of_the_files_does_not_change_the_grouping() {
        let mut red = costume();
        red.id = "red".into();
        let files = [
            costume(),
            helpers(),
            red,
            index(
                "recolour",
                &[("models/heroes/rem/materials/coat.vtex_c", 9)],
            ),
            index("sounds", &[("sounds/rem/q.vsnd_c", 1)]),
            index(
                "pet",
                &[
                    ("models/pets/cat.vmdl_c", 1),
                    ("models/heroes/rem/materials/hair.vmat_c", 5),
                ],
            ),
        ];
        let sets = |files: &[FileIndex]| {
            let g = group(files);
            let mut groups: Vec<BTreeSet<String>> = g
                .variant_groups
                .into_iter()
                .map(|v| v.into_iter().collect())
                .collect();
            groups.sort();
            (groups, g.standalone.into_iter().collect::<BTreeSet<_>>())
        };
        let expected = sets(&files);
        assert_eq!(expected.0.len(), 1);
        assert_eq!(expected.1.len(), 3);
        for turn in 0..files.len() {
            let mut turned = files.to_vec();
            turned.rotate_left(turn);
            assert_eq!(sets(&turned), expected);
            turned.reverse();
            assert_eq!(sets(&turned), expected);
        }
    }

    #[test]
    fn of_parts_that_share_a_texture_the_one_with_more_game_files_comes_first() {
        // Whichever was downloaded first: the first one wins the shared texture.
        let sounds = index("sounds", &[("sounds/rem/q.vsnd_c", 1)]);
        let g = group(&[helpers(), sounds, costume()]);
        assert_eq!(ids(&g.standalone), ["costume", "sounds", "helpers"]);
        // Files that share nothing keep the order they came in.
        let g = group(&[index("small", &[("a/1", 1)]), costume()]);
        assert_eq!(ids(&g.standalone), ["small", "costume"]);
    }

    #[test]
    fn variant_groups_that_share_a_texture_are_ordered_like_parts() {
        let named = |mut f: FileIndex, id: &str| {
            f.id = id.into();
            f
        };
        let g = group(&[
            named(helpers(), "helpers-1"),
            named(costume(), "costume-1"),
            named(helpers(), "helpers-2"),
            named(costume(), "costume-2"),
        ]);
        assert_eq!(g.variant_groups.len(), 2);
        assert_eq!(ids(&g.variant_groups[0]), ["costume-1", "costume-2"]);
        assert_eq!(ids(&g.variant_groups[1]), ["helpers-1", "helpers-2"]);
    }

    #[test]
    fn variant_groups_and_parts_share_one_order_that_a_new_version_does_not_change() {
        let mut newer = helpers();
        newer.id = "newer".into();
        for n in 0..9 {
            newer.entries.push((format!("b/{n}"), 1));
        }
        let g = group(&[helpers(), costume(), newer]);
        assert_eq!(g.units.len(), 2);
        assert_eq!(ids(&g.units[0]), ["costume"]);
        assert_eq!(ids(&g.units[1]), ["helpers", "newer"]);
    }
}
