//! What becomes of the paths clears took from once more are noted
//! within a day than are kept apart: the fullest folders stand for the
//! clears beneath them, and a place elsewhere keeps its rest.

use super::holders::home;
use super::holders_rest::{COSTS, Disk, HOUR, THEN};
use disk_guard::holders::{self, Clears, Folded, RESTS, Sized};
use std::fs;
use std::path::{Path, PathBuf};

/// Notes a clear at `at` from each of `count` paths, `name` giving the
/// `index`th, and gives what each noting that said a fold said.
fn noted(
    clears: &mut Clears,
    count: usize,
    at: f64,
    name: &dyn Fn(usize) -> String,
) -> Vec<Folded> {
    (0..count)
        .filter_map(|index| holders::took(clears, Path::new(&name(index)), at))
        .collect()
}

/// What a fold that left `kept` paths said, `stood` the folders that
/// came to stand in it.
fn folded(kept: usize, stood: &[&str]) -> Vec<Folded> {
    let stood = stood.iter().map(PathBuf::from).collect();
    vec![Folded { kept, stood }]
}

/// Two to a folder beneath `/proc/nowhere/work`, so that folders hold
/// no more than a pair until the one over them all is weighed.
fn pairs(index: usize) -> String {
    format!("/proc/nowhere/work/{}/{index}", index / 2)
}

#[test]
fn clears_are_kept_a_day_by_their_newest_time_and_past_their_most_folders_stand_for_them() {
    let mut clears = Clears::new();
    let path = Path::new("/proc/nowhere/scratch/old");
    holders::took(&mut clears, path, 200.0);
    holders::took(&mut clears, path, 100.0);
    assert_eq!(
        clears,
        Clears::from([(path.to_owned(), 200.0)]),
        "a path cleared twice keeps the newer time"
    );
    holders::forget(&mut clears, 200.0 + RESTS - 1.0);
    assert_eq!(clears.len(), 1, "a clear within the day was let go");
    holders::forget(&mut clears, 200.0 + RESTS);
    assert_eq!(clears.len(), 0, "a clear a day old was kept");
    // More than are kept: the folder holding them stands for them, at
    // the newest of their times, and a clear elsewhere stays as it was.
    let elsewhere = Path::new("/proc/elsewhere/apart");
    holders::took(&mut clears, elsewhere, 150.0);
    let most = u32::try_from(holders::CLEARS).unwrap();
    for index in 1..most {
        let path = format!("/proc/nowhere/work/{index}");
        let said = holders::took(&mut clears, Path::new(&path), 300.0 + f64::from(index));
        assert_eq!(said, None, "a fold is said of clears within the most");
    }
    assert_eq!(clears.len(), holders::CLEARS, "each within the most");
    // A path kept already is no more to keep.
    let again = holders::took(&mut clears, Path::new("/proc/nowhere/work/7"), 200.0);
    assert!(
        again.is_none() && clears.len() == holders::CLEARS,
        "a path cleared again at the most kept had folders stand for the clears"
    );
    let said = holders::took(&mut clears, Path::new("/proc/nowhere/one-more"), 250.0);
    assert_eq!(
        said.into_iter().collect::<Vec<_>>(),
        folded(3, &["/proc/nowhere/work"]),
        "what is kept once folders stand for the clears before, the clear that brought \
         the fold among it, and the folder standing aren't said"
    );
    let newest = 299.0 + f64::from(most);
    assert_eq!(
        clears,
        Clears::from([
            (elsewhere.to_owned(), 150.0),
            (PathBuf::from("/proc/nowhere/work"), newest),
            (PathBuf::from("/proc/nowhere/one-more"), 250.0),
        ]),
        "past the most, the fullest folder stands for the clears lying in it, at the \
         newest of their times, and nothing else gives way"
    );
}

#[test]
fn clears_no_folder_but_the_root_holds_are_stood_for_by_the_root() {
    let mut clears = Clears::new();
    let most = u32::try_from(holders::CLEARS).unwrap();
    // Half lie a level down and half at the root: the folder of the
    // deeper half standing leaves more than half the most, so the
    // root, which holds the rest and that folder, stands for all.
    for index in 0..most {
        let path = match index % 2 {
            0 => format!("/proc-nowhere-{index}"),
            _ => format!("/proc/nowhere-{index}"),
        };
        holders::took(&mut clears, Path::new(&path), 300.0 + f64::from(index));
    }
    assert_eq!(clears.len(), holders::CLEARS, "each within the most");
    let said = holders::took(&mut clears, Path::new("/proc/nowhere/one-more"), 250.0);
    assert_eq!(
        said.into_iter().collect::<Vec<_>>(),
        folded(2, &["/"]),
        "the root alone stands for the clears before, and is said to, no folder it \
         came to stand for beside it"
    );
    assert_eq!(
        clears,
        Clears::from([
            (PathBuf::from("/"), 299.0 + f64::from(most)),
            (PathBuf::from("/proc/nowhere/one-more"), 250.0),
        ]),
        "where folding reaches the root, it stands for all at the newest of their times"
    );
    // A path that names no folder from the root has none above it to
    // fold to, so such paths past the most are stood for by the root,
    // at the newest of their times, and the root is said to stand.
    let mut clears = Clears::new();
    let said: Vec<Folded> = (0..=most)
        .filter_map(|index| {
            let path = format!("relative-{index}");
            holders::took(&mut clears, Path::new(&path), 9.0 + f64::from(index))
        })
        .collect();
    assert_eq!(
        said,
        folded(2, &["/"]),
        "the root coming to stand for paths with no folder above them isn't said, once"
    );
    let last = PathBuf::from(format!("relative-{most}"));
    assert_eq!(
        clears,
        Clears::from([
            (PathBuf::from("/"), 8.0 + f64::from(most)),
            (last, 9.0 + f64::from(most)),
        ]),
        "paths with no folder above them were kept past the most, or stood for at \
         another time than their newest"
    );
}

// A fold by depth alone carried every clear as deep as the crowded
// ones up with them: one clear deep in a work tree came to stand as
// the folder of every work tree, which nothing took from.
#[test]
fn a_clear_alone_in_its_folder_stays_as_it_is_however_deep_as_crowded_folders_fold() {
    let mut clears = Clears::new();
    let alone = Path::new("/proc/elsewhere/trees/fix-1/target/debug/deps/gone");
    holders::took(&mut clears, alone, 150.0);
    // Two to a folder, so each pair's folder standing leaves more than
    // half the most and the folder of those folders stands for them all.
    let within = noted(&mut clears, holders::CLEARS - 1, 300.0, &pairs);
    assert_eq!(within, [], "a fold is said of clears within the most");
    let said = holders::took(&mut clears, Path::new("/proc/nowhere/one-more"), 250.0);
    let work = PathBuf::from("/proc/nowhere/work");
    assert_eq!(
        said.into_iter().collect::<Vec<_>>(),
        folded(3, &["/proc/nowhere/work"]),
        "the folder standing isn't the one two levels up alone, the pairs' own \
         folders standing no longer"
    );
    assert_eq!(
        clears,
        Clears::from([
            (alone.to_owned(), 150.0),
            (work.clone(), 300.0),
            (PathBuf::from("/proc/nowhere/one-more"), 250.0),
        ]),
        "folding two levels to a folder short of the root, a clear alone in its folder \
         was carried up with the crowded ones"
    );
    // A second fold: the folder standing keeps its own time, and the
    // newly crowded one stands beside it.
    let other = |index: usize| format!("/proc/nowhere/other/{index}");
    let again = noted(&mut clears, holders::CLEARS - 2, 400.0, &other);
    assert_eq!(
        again,
        folded(5, &["/proc/nowhere/other"]),
        "a second fold, at the last path noted, isn't said as the first was"
    );
    assert_eq!(
        (clears.get(&work), clears.get(alone), clears.len()),
        (Some(&300.0), Some(&150.0), 5),
        "a second fold moved a folder already standing, or a clear alone in its folder"
    );
}

#[test]
fn folding_ends_at_half_the_most_kept_and_goes_no_further_up() {
    let mut clears = Clears::new();
    let half = holders::CLEARS / 2;
    // One short of half lie alone at the root, and the rest in one
    // folder: with it standing for them exactly half are kept.
    let solo = |index: usize| format!("/proc-solo-{index}");
    let busy = |index: usize| format!("/proc/nowhere/busy/{index}");
    noted(&mut clears, half - 1, 100.0, &solo);
    let within = noted(&mut clears, holders::CLEARS - (half - 1), 200.0, &busy);
    assert_eq!(within, [], "a fold is said of clears within the most");
    let said = holders::took(&mut clears, Path::new("/proc/nowhere/busy/more"), 300.0);
    assert_eq!(
        said.into_iter().collect::<Vec<_>>(),
        folded(half + 1, &["/proc/nowhere/busy"]),
        "at exactly half the most kept the fold went on up, to the root"
    );
}

// Clears that lie far apart give way only at the reach where two of
// them first share a folder, and one a great many names deep, alone
// in its folder, costs the fold no count of every path for each of
// its levels: it stays as it is.
#[test]
fn clears_far_apart_give_way_where_two_first_share_a_folder_and_a_deep_one_stays() {
    let mut clears = Clears::new();
    let deep = format!("/proc/deep{}", "/down".repeat(600));
    holders::took(&mut clears, Path::new(&deep), THEN);
    let apart = |index: usize| format!("/proc/far/{index}/a/b/gone");
    let said = noted(&mut clears, holders::CLEARS, THEN, &apart);
    assert_eq!(
        said,
        folded(3, &["/proc/far"]),
        "the one folder holding two within four levels doesn't stand for them alone"
    );
    assert_eq!(
        clears.keys().collect::<Vec<_>>(),
        [
            Path::new(&deep),
            Path::new("/proc/far"),
            Path::new(&apart(holders::CLEARS - 1))
        ],
        "the deep clear, the folder standing and the clear that brought the fold aren't \
         all that is kept"
    );
}

// A fold of every folder holding two carried two clears in two work
// trees up to the folder of every work tree, where a crowd elsewhere
// lay no deeper than it: on a day of one busy cache that is two stale
// trees cleared, and every other tree walked again.
#[test]
fn two_clears_beside_one_another_stay_apart_where_a_crowd_elsewhere_folds() {
    let crowd = |index: usize| format!("/proc/nowhere/{index}");
    // Whole trees, lying straight in their folder, and builds within
    // two trees, whose folder holds them two levels down.
    for [one, other] in [
        ["/proc/elsewhere/trees/fix-1", "/proc/elsewhere/trees/fix-2"],
        [
            "/proc/elsewhere/trees/fix-1/target",
            "/proc/elsewhere/trees/fix-2/target",
        ],
    ] {
        let mut clears = Clears::new();
        holders::took(&mut clears, Path::new(one), 150.0);
        holders::took(&mut clears, Path::new(other), 160.0);
        let said = noted(&mut clears, holders::CLEARS - 1, 300.0, &crowd);
        assert_eq!(
            said,
            folded(4, &["/proc/nowhere"]),
            "the crowd's folder alone doesn't stand, beside {one} and {other}"
        );
        assert_eq!(
            (clears.get(Path::new(one)), clears.get(Path::new(other))),
            (Some(&150.0), Some(&160.0)),
            "{one} and {other} gave way to the folder holding both, the crowd's own \
             folder standing being enough"
        );
    }
}

// A command's clear is kept under two names, its folder's and one
// beside it. Counted as two, one such clear crowded the folder its
// place lies in, which came to stand over every place beside it.
#[test]
fn a_commands_clear_is_one_clear_under_its_two_names_and_crowds_no_folder() {
    let mut clears = Clears::new();
    let named = Path::new("/proc/elsewhere/trees/fix-1#cargo");
    holders::took(&mut clears, named, 150.0);
    assert_eq!(
        clears.len(),
        2,
        "a command's clear isn't kept under two names"
    );
    // Pairs, so that every folder holding two clears is needed before
    // the folder over the pairs is weighed: the command's is no such.
    let within = noted(&mut clears, holders::CLEARS - 2, 300.0, &pairs);
    assert_eq!(within, [], "a fold is said of clears within the most");
    let said = holders::took(&mut clears, Path::new("/proc/nowhere/one-more"), 250.0);
    assert_eq!(
        said.into_iter().collect::<Vec<_>>(),
        folded(4, &["/proc/nowhere/work"]),
        "one command's clear had the folder its place lies in stand"
    );
    let folder = Path::new("/proc/elsewhere/trees/fix-1");
    assert_eq!(
        (clears.get(named), clears.get(folder)),
        (Some(&150.0), Some(&150.0)),
        "a command's clear alone in its folder was carried up"
    );
}

// A kept path that is itself a folder holding another kept path is the
// nearest folder to stand for both: weighed as holding nothing, it
// and the one beneath it gave way to the folder above, over every
// place beside it.
#[test]
fn a_kept_folder_stands_for_what_is_kept_beneath_it_before_the_folder_above_does() {
    let mut clears = Clears::new();
    let tree = Path::new("/proc/elsewhere/trees/fix-1");
    holders::took(&mut clears, tree, 100.0);
    holders::took(&mut clears, &tree.join("target"), 150.0);
    // Pairs once more, so every folder holding two is needed.
    let within = noted(&mut clears, holders::CLEARS - 2, 300.0, &pairs);
    assert_eq!(within, [], "a fold is said of clears within the most");
    let said = holders::took(&mut clears, Path::new("/proc/nowhere/one-more"), 250.0);
    let said = said.expect("a clear past the most brings a fold");
    assert_eq!(
        (
            said.kept,
            said.stood.len(),
            said.stood.first().map(PathBuf::as_path)
        ),
        (holders::CLEARS / 2 + 1, holders::CLEARS / 2, Some(tree)),
        "each folder holding two didn't stand for them, the kept folder among them"
    );
    assert_eq!(
        (clears.get(tree), clears.get(&tree.join("target"))),
        (Some(&150.0), None),
        "a kept folder didn't come to stand for the clear beneath it, at its time"
    );
    assert!(
        !clears.contains_key(Path::new("/proc/elsewhere/trees")),
        "the folder above a kept folder stands for it and what lay in it"
    );
}

// Which folders came to stand is the one sign of what a fold costs,
// so each is said, the shallowest first: over the most places.
#[test]
fn each_folder_that_came_to_stand_is_said_the_shallowest_first() {
    let mut clears = Clears::new();
    let half = holders::CLEARS / 2;
    let deep = |index: usize| format!("/proc/a/deep/{index}");
    let shallow = |index: usize| format!("/proc/b/{index}");
    noted(&mut clears, half, 100.0, &deep);
    let within = noted(&mut clears, half, 200.0, &shallow);
    assert_eq!(within, [], "a fold is said of clears within the most");
    let said = holders::took(&mut clears, Path::new("/proc-apart"), 300.0);
    assert_eq!(
        said.into_iter().collect::<Vec<_>>(),
        folded(3, &["/proc/b", "/proc/a/deep"]),
        "two folders coming to stand in one fold aren't both said, the shallower first"
    );
}

// Of folders as full as one another the deeper stand first, each
// lying over fewer places, and no more of them than bring the count
// to half: the shallowest of three as full keeps its clears apart.
#[test]
fn of_folders_as_full_the_deeper_stand_and_the_shallowest_keeps_its_clears_apart() {
    let mut clears = Clears::new();
    let each = 1100;
    let deep = |index: usize| format!("/proc/a/x/y/{index}");
    let middle = |index: usize| format!("/proc/b/x/{index}");
    let shallow = |index: usize| format!("/proc/c/{index}");
    let alone = |index: usize| format!("/proc/far/{index}/a/gone");
    noted(&mut clears, each, 100.0, &shallow);
    noted(&mut clears, each, 100.0, &middle);
    noted(&mut clears, each, 100.0, &deep);
    let within = noted(&mut clears, holders::CLEARS - 3 * each, 100.0, &alone);
    assert_eq!(within, [], "a fold is said of clears within the most");
    let said = holders::took(&mut clears, Path::new("/proc-one-more"), 200.0);
    // Two standing leave the third's clears, those alone, the two
    // folders and the clear that brought the fold.
    assert_eq!(
        said.into_iter().collect::<Vec<_>>(),
        folded(
            holders::CLEARS - 2 * each + 3,
            &["/proc/b/x", "/proc/a/x/y"]
        ),
        "of three folders as full the two deeper didn't stand, and they alone"
    );
    assert!(
        clears.contains_key(Path::new(&shallow(7))),
        "the shallowest folder's clears aren't kept apart"
    );
}

// A command's clear is kept under two names that lie beside one
// another. Taken for two clears sharing their folder, they set the
// reach at which folders give way to one, where no folder holds two
// clears: nothing stood, and the root came to stand for them all.
#[test]
fn a_commands_two_names_dont_set_how_near_clears_must_lie_to_give_way() {
    let mut clears = Clears::new();
    let named = Path::new("/proc/elsewhere/cache/go#gc");
    holders::took(&mut clears, named, 150.0);
    // Two under each folder, each in a folder of its own: no folder
    // holds two within one level, and each holds its pair within two.
    let apart = |index: usize| format!("/proc/far/{}/{}/gone", index / 2, index % 2);
    let within = noted(&mut clears, holders::CLEARS - 2, 300.0, &apart);
    assert_eq!(within, [], "a fold is said of clears within the most");
    let said = holders::took(&mut clears, Path::new("/proc-one-more"), 250.0);
    assert_eq!(
        said.into_iter().collect::<Vec<_>>(),
        folded(4, &["/proc/far"]),
        "the pairs' folders, and then the folder over them, didn't come to stand"
    );
    assert_eq!(
        (
            clears.get(named),
            clears.get(Path::new("/proc/elsewhere/cache/go"))
        ),
        (Some(&150.0), Some(&150.0)),
        "a command's clear alone in its folder was carried up"
    );
}

// A folder that stands does so for every path kept beneath it. One
// beneath it that is as crowded doesn't stand as well: counted as a
// second folder standing, it stayed kept under the first, and the
// fold took it to have let go of more than it had.
#[test]
fn a_crowded_folder_beneath_one_that_stands_doesnt_stand_as_well() {
    let mut clears = Clears::new();
    let trees = Path::new("/proc/elsewhere/trees");
    for (path, at) in [("fix-1", 100.0), ("fix-1/target", 150.0), ("fix-2", 120.0)] {
        holders::took(&mut clears, &trees.join(path), at);
    }
    holders::took(&mut clears, &trees.join("fix-3"), 130.0);
    let within = noted(&mut clears, holders::CLEARS - 4, 300.0, &pairs);
    assert_eq!(within, [], "a fold is said of clears within the most");
    let said = holders::took(&mut clears, Path::new("/proc-one-more"), 250.0);
    let said = said.expect("a clear past the most brings a fold");
    // The trees' folder for its four, and each pair's for its two.
    let half = holders::CLEARS / 2;
    assert_eq!(
        (
            said.kept,
            said.stood.len(),
            said.stood.first().map(PathBuf::as_path)
        ),
        (half, half - 1, Some(trees)),
        "the fullest folder and each pair's didn't come to stand, and they alone"
    );
    assert_eq!(
        (clears.get(trees), clears.get(&trees.join("fix-1"))),
        (Some(&150.0), None),
        "a folder standing doesn't stand for a crowded folder beneath it"
    );
}

// How near two clears lie is read from each folder's two nearest,
// whichever is met first: the farther met first and then forgotten,
// a folder holding two read as holding one, and they gave way only
// to a folder far above, over every place beside them.
#[test]
fn two_clears_in_a_folder_give_way_to_it_whichever_lies_deeper() {
    let mut clears = Clears::new();
    // By name the deeper of each two comes first.
    let two = |index: usize| {
        let folder = format!("/proc/far/{}/x/y/g", index / 2);
        let beneath = ["a/b/gone", "z"][index % 2];
        format!("{folder}/{beneath}")
    };
    let within = noted(&mut clears, holders::CLEARS, 300.0, &two);
    assert_eq!(within, [], "a fold is said of clears within the most");
    let said = holders::took(&mut clears, Path::new("/proc-one-more"), 250.0);
    let said = said.expect("a clear past the most brings a fold");
    let half = holders::CLEARS / 2;
    assert_eq!(
        (
            said.kept,
            said.stood.len(),
            said.stood.first().map(PathBuf::as_path)
        ),
        (half + 1, half, Some(Path::new("/proc/far/0/x/y/g"))),
        "each folder holding two clears didn't come to stand for them, and no folder above"
    );
}

// What the fold is for: a mass clear beside a costly place costs it
// no walk. With the root standing for them, every place was walked.
#[test]
fn clears_past_their_most_under_one_folder_cost_a_place_elsewhere_no_rest() {
    let dir = tempfile::tempdir().unwrap();
    let root = fs::canonicalize(dir.path()).unwrap();
    let config = home(&root);
    let tree = root.join("trees/fix-1");
    let mut disk = Disk::new(&COSTS);
    let mut kept = Sized::default();
    disk.measure(&config, &mut kept, THEN);
    // A command's clear in the tree beside it, and a crowd in a folder
    // no deeper than the trees' own.
    holders::took(
        &mut disk.cleared,
        &root.join("trees/fix-10#cargo"),
        THEN + 30.0,
    );
    let scratch = |index: usize| format!("{}/gone/{index}", root.display());
    let said = noted(&mut disk.cleared, holders::CLEARS, THEN + 60.0, &scratch);
    assert_eq!(
        said.first().map(|said| said.stood.clone()),
        Some(vec![root.join("gone")]),
        "the folder the clears lie in doesn't stand for them, alone"
    );
    let again = disk.measure(&config, &mut kept, THEN + HOUR);
    assert!(
        again.rested.contains_key(&tree),
        "a place no clear took from lost its rest to clears past the most elsewhere"
    );
    // And one that took from the place itself still ends its rest.
    holders::took(&mut disk.cleared, &tree.join("target"), THEN + 90.0);
    let after = disk.measure(&config, &mut kept, THEN + HOUR);
    assert!(
        !after.rested.contains_key(&tree),
        "a clear that took from a place after a fold left it resting"
    );
}
