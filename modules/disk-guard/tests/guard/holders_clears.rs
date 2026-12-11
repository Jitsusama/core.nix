//! What ends a costly place's rest: a clear that took from it, however
//! the clear named it and whichever run of the guard made it, another
//! folder in its place, and a disk nearly full. And what an older
//! guard kept still reads.

use super::holders::{home, taken};
use super::holders_rest::{COSTS, Disk, HOUR, THEN, grow, plain_kept, stamp, told};
use crate::odd;
use disk_guard::band::Band;
use disk_guard::holders::{self, RESTS, Sized, places};
use disk_guard::journal::{Journal, Line};
use disk_guard::pass::{Outcome, WRITTEN_AGAIN};
use std::fs;
use std::path::{Path, PathBuf};

#[test]
fn a_place_a_clear_took_from_since_its_walk_is_sized_whatever_rest_it_had() {
    let dir = tempfile::tempdir().unwrap();
    let root = fs::canonicalize(dir.path()).unwrap();
    let config = home(&root);
    let tree = root.join("trees/fix-1");
    // How a source named through a link names what it cleared.
    std::os::unix::fs::symlink(root.join("trees"), root.join("link")).unwrap();
    let after = THEN + 60.0;
    // What a clear took from and when, and whether the place rests on.
    let cases = [
        // Something within the place, a folder holding it, and itself.
        (tree.join("target"), after, false),
        (root.join("trees"), after, false),
        (tree.clone(), after, false),
        // Something gone since, within it.
        (tree.join("gone/for/good"), after, false),
        // The place beside it, and another altogether.
        (root.join("trees/fix-10"), after, true),
        (root.join("src/app"), after, true),
        // A command's clear, named for its folder and its source.
        (root.join("trees/fix-1#cargo"), after, false),
        (root.join("trees/fix-10#cargo"), after, true),
        // Named through a link, as its source's path is.
        (root.join("link/fix-1/target"), after, false),
        (root.join("link/fix-1#cargo"), after, false),
        // The second its walk's measure began, and the one before.
        (tree.join("target"), THEN, false),
        (tree.join("target"), THEN - 1.0, true),
    ];
    for (took, at, rests) in cases {
        let mut disk = Disk::new(&COSTS);
        let mut kept = Sized::default();
        disk.measure(&config, &mut kept, THEN);
        holders::took(&mut disk.cleared, &took, at);
        let again = disk.measure(&config, &mut kept, THEN + HOUR);
        assert_eq!(
            again.rested.contains_key(&tree),
            rests,
            "after a clear took from {} at {at}",
            took.display()
        );
    }
}

#[test]
fn clears_are_kept_a_day_by_their_newest_time_and_past_their_most_folders_stand_for_them() {
    let mut clears = holders::Clears::new();
    let path = Path::new("/proc/nowhere/scratch/old");
    holders::took(&mut clears, path, 200.0);
    holders::took(&mut clears, path, 100.0);
    assert_eq!(
        clears,
        holders::Clears::from([(path.to_owned(), 200.0)]),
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
        let folded = holders::took(&mut clears, Path::new(&path), 300.0 + f64::from(index));
        assert_eq!(folded, None, "a fold is said of clears within the most");
    }
    assert_eq!(clears.len(), holders::CLEARS, "each within the most");
    // A path kept already is no more to keep.
    let again = holders::took(&mut clears, Path::new("/proc/nowhere/work/7"), 200.0);
    assert!(
        again.is_none() && clears.len() == holders::CLEARS,
        "a path cleared again at the most kept had folders stand for the clears"
    );
    let folded = holders::took(&mut clears, Path::new("/proc/nowhere/one-more"), 250.0);
    let said = holders::Folded {
        kept: 3,
        shallowest: PathBuf::from("/proc/nowhere/work"),
    };
    assert_eq!(
        folded,
        Some(said),
        "what is kept once folders stand for the clears before, the clear that brought \
         the fold among it, and the shallowest folder standing aren't said"
    );
    let newest = 299.0 + f64::from(most);
    assert_eq!(
        clears,
        holders::Clears::from([
            (elsewhere.to_owned(), 150.0),
            (PathBuf::from("/proc/nowhere/work"), newest),
            (PathBuf::from("/proc/nowhere/one-more"), 250.0),
        ]),
        "past the most, the deepest paths give way to the folders holding them, each at \
         the newest of its clears' times, and no further up than brings them under half"
    );
}

#[test]
fn clears_no_folder_but_the_root_holds_are_stood_for_by_the_root() {
    let mut clears = holders::Clears::new();
    let most = u32::try_from(holders::CLEARS).unwrap();
    // Half lie a level down and half at the root: folding the deeper
    // half alone leaves more than half the most, so the root is reached.
    for index in 0..most {
        let path = match index % 2 {
            0 => format!("/proc-nowhere-{index}"),
            _ => format!("/proc/nowhere-{index}"),
        };
        holders::took(&mut clears, Path::new(&path), 300.0 + f64::from(index));
    }
    assert_eq!(clears.len(), holders::CLEARS, "each within the most");
    let folded = holders::took(&mut clears, Path::new("/proc/nowhere/one-more"), 250.0);
    let said = holders::Folded {
        kept: 2,
        shallowest: PathBuf::from("/"),
    };
    assert_eq!(
        folded,
        Some(said),
        "the root alone stands for the clears before, and is said to"
    );
    assert_eq!(
        clears,
        holders::Clears::from([
            (PathBuf::from("/"), 299.0 + f64::from(most)),
            (PathBuf::from("/proc/nowhere/one-more"), 250.0),
        ]),
        "where folding reaches the root, it stands for all at the newest of their times"
    );
    // A path that names no folder from the root has none above it to
    // fold to, so such paths past the most are stood for by the root,
    // at the newest of their times.
    let mut clears = holders::Clears::new();
    for index in 0..=most {
        let path = format!("relative-{index}");
        holders::took(&mut clears, Path::new(&path), 9.0 + f64::from(index));
    }
    let last = PathBuf::from(format!("relative-{most}"));
    assert_eq!(
        clears,
        holders::Clears::from([
            (PathBuf::from("/"), 8.0 + f64::from(most)),
            (last, 9.0 + f64::from(most)),
        ]),
        "paths with no folder above them were kept past the most, or stood for at \
         another time than their newest"
    );
}

/// Notes a clear at `at` from each of `count` paths, `name` giving the
/// `index`th, and gives what the last noting said of a fold.
fn noted(
    clears: &mut holders::Clears,
    count: usize,
    at: f64,
    name: &dyn Fn(usize) -> String,
) -> Option<holders::Folded> {
    let mut said = None;
    for index in 0..count {
        said = holders::took(clears, Path::new(&name(index)), at);
    }
    said
}

// A fold by depth alone carried every clear as deep as the crowded
// ones up with them: one clear deep in a work tree came to stand as
// the folder of every work tree, which nothing took from.
#[test]
fn a_clear_alone_in_its_folder_stays_as_it_is_however_deep_as_crowded_folders_fold() {
    let mut clears = holders::Clears::new();
    let alone = Path::new("/proc/elsewhere/trees/fix-1/target/debug/deps/gone");
    holders::took(&mut clears, alone, 150.0);
    // Two to a folder, so one level folded leaves more than half the
    // most and the folder of those folders stands for them all.
    let pairs = |index: usize| format!("/proc/nowhere/work/{}/{index}", index / 2);
    let within = noted(&mut clears, holders::CLEARS - 1, 300.0, &pairs);
    assert_eq!(within, None, "a fold is said of clears within the most");
    let folded = holders::took(&mut clears, Path::new("/proc/nowhere/one-more"), 250.0);
    let work = PathBuf::from("/proc/nowhere/work");
    assert_eq!(
        folded.map(|folded| folded.shallowest),
        Some(work.clone()),
        "the shallowest folder standing isn't the one two levels up"
    );
    assert_eq!(
        clears,
        holders::Clears::from([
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
        again.map(|folded| (folded.kept, folded.shallowest)),
        Some((5, PathBuf::from("/proc/nowhere/other"))),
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
    let mut clears = holders::Clears::new();
    let half = holders::CLEARS / 2;
    // One short of half lie alone at the root, and the rest in one
    // folder: with it standing for them exactly half are kept.
    let solo = |index: usize| format!("/proc-solo-{index}");
    let busy = |index: usize| format!("/proc/nowhere/busy/{index}");
    noted(&mut clears, half - 1, 100.0, &solo);
    let within = noted(&mut clears, holders::CLEARS - (half - 1), 200.0, &busy);
    assert_eq!(within, None, "a fold is said of clears within the most");
    let folded = holders::took(&mut clears, Path::new("/proc/nowhere/busy/more"), 300.0);
    assert_eq!(
        folded.map(|folded| (folded.kept, folded.shallowest)),
        Some((half + 1, PathBuf::from("/proc/nowhere/busy"))),
        "at exactly half the most kept the fold went on up, to the root"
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
    let scratch = |index: usize| format!("{}/gone/scratch/{index}", root.display());
    let folded = noted(
        &mut disk.cleared,
        holders::CLEARS + 1,
        THEN + 60.0,
        &scratch,
    );
    assert_eq!(
        folded.map(|folded| folded.shallowest),
        Some(root.join("gone/scratch")),
        "the folder the clears lie in doesn't stand for them"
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

#[test]
fn a_folder_removed_and_made_again_is_walked_whatever_rest_its_path_had() {
    let dir = tempfile::tempdir().unwrap();
    let root = fs::canonicalize(dir.path()).unwrap();
    let config = home(&root);
    let tree = root.join("trees/fix-1");
    let disk = Disk::new(&COSTS);
    let mut kept = Sized::default();
    let first = disk.measure(&config, &mut kept, THEN);
    // Moved aside before the new one is made, so the two are apart
    // whatever number the disk would hand a folder made after a removal.
    fs::rename(&tree, root.join("moved-aside")).unwrap();
    fs::create_dir(&tree).unwrap();
    fs::write(tree.join(".git"), "gitdir: elsewhere").unwrap();
    let again = disk.measure(&config, &mut kept, THEN + HOUR);
    assert_eq!(
        again.rested.get(&tree),
        None,
        "another folder at the path took the rest of the one walked"
    );
    assert!(
        taken(&again.sized, "fix-1") < taken(&first.sized, "fix-1"),
        "the folder made again wasn't walked: {again:?}"
    );
}

#[test]
fn no_place_rests_at_a_measure_that_may_rest_none() {
    let dir = tempfile::tempdir().unwrap();
    let root = fs::canonicalize(dir.path()).unwrap();
    let config = home(&root);
    let mut disk = Disk::new(&COSTS);
    let mut kept = Sized::default();
    let first = disk.measure(&config, &mut kept, THEN);
    grow(&root, "trees/fix-1/more", 256);
    disk.rest = None;
    let nearly_full = disk.measure(&config, &mut kept, THEN + HOUR);
    assert_eq!(
        nearly_full.rested.len(),
        0,
        "a place rested: {nearly_full:?}"
    );
    assert!(
        taken(&nearly_full.sized, "fix-1") >= taken(&first.sized, "fix-1") + 256 * 1024,
        "the costly place wasn't walked: {nearly_full:?}"
    );
    // What that walk cost is kept, so the place rests again once it may.
    disk.rest = Some(RESTS);
    let roomy = disk.measure(&config, &mut kept, THEN + 2.0 * HOUR);
    assert_eq!(
        roomy.rested.get(&root.join("trees/fix-1")),
        Some(&(THEN + HOUR)),
        "by the walk the measure that rested none made"
    );
}

// A guard before places rested kept each stamped size and nothing of
// its walk. Read as nothing, every place of a machine would be walked
// at the first measure after a switch, which is what stamps spare.
#[test]
fn sizes_a_guard_before_places_rested_kept_spare_their_places_as_they_did() {
    let dir = tempfile::tempdir().unwrap();
    let root = fs::canonicalize(dir.path()).unwrap();
    let config = home(&root);
    let state = root.join("state");
    fs::create_dir(&state).unwrap();
    let stamps = [("fix-1", stamp(258, 40))];
    let boot = || Some("a-boot".to_owned());
    let first = plain_kept(&state, places(&config), boot(), &told(&stamps))
        .expect("a measure nothing stopped was cut short");
    let file = state.join("sized.json");
    let mut kept: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&file).unwrap()).unwrap();
    let fields = kept.as_object_mut().unwrap();
    assert!(fields.remove("walks").is_some(), "no walk was kept: {kept}");
    let named: Vec<&String> = fields.keys().collect();
    assert_eq!(named, ["boot", "places"], "what the guard before kept");
    fs::write(&file, kept.to_string()).unwrap();
    grow(&root, "trees/fix-1/more", 256);
    let (again, spared) = plain_kept(&state, places(&config), boot(), &told(&stamps))
        .expect("a measure nothing stopped was cut short");
    assert_eq!(spared, 1, "the stamped place was walked: {again:?}");
    assert_eq!(
        taken(&again, "fix-1"),
        taken(&first.0, "fix-1"),
        "spared, it takes the size kept"
    );
}

/// An action of a pass at `at`, as the journal keeps it.
fn action(path: &Path, at: f64, outcome: Outcome) -> Line {
    Line::Action {
        at,
        band: Band::Filling,
        path: path.to_owned(),
        kind: "scratch".to_owned(),
        size: 4096,
        outcome,
    }
}

#[test]
fn a_guard_starting_reads_from_its_journal_where_earlier_clears_took_from_and_when() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("journal.jsonl");
    let named_oddly = odd(b"/home/u/scratch/caf\xe9");
    let took = [
        ("/home/u/scratch/0", 100.0, Outcome::Reclaimed, true),
        (
            "/home/u/scratch/1",
            101.0,
            Outcome::Failed("no such folder".to_owned()),
            true,
        ),
        (
            "/home/u/scratch/2",
            102.0,
            Outcome::Kept(WRITTEN_AGAIN.to_owned()),
            true,
        ),
        (
            "/home/u/scratch/3",
            103.0,
            Outcome::Kept("a program holds it open".to_owned()),
            false,
        ),
    ];
    let mut journal = Journal::new(&path, 1 << 20);
    for (place, at, outcome, takes) in took {
        assert_eq!(outcome.took(), takes, "{outcome:?}");
        journal
            .write(&action(Path::new(place), at, outcome))
            .unwrap();
    }
    journal
        .write(&action(&named_oddly, 200.0, Outcome::Reclaimed))
        .unwrap();
    assert_eq!(
        journal.took().len(),
        0,
        "what this run cleared is noted as it clears, not read back"
    );
    let mut started = Journal::new(&path, 1 << 20);
    assert_eq!(
        started.took(),
        [
            (PathBuf::from("/home/u/scratch/0"), 100.0),
            (PathBuf::from("/home/u/scratch/1"), 101.0),
            (PathBuf::from("/home/u/scratch/2"), 102.0),
            (named_oddly, 200.0),
        ],
        "each clear that may have taken from the disk, by its very path"
    );
    assert_eq!(started.took().len(), 0, "given once, to the first measure");
}

#[cfg(target_os = "linux")]
mod on_a_machine {
    use super::super::holders_rest::on_a_machine::{holder, laid};
    use super::{HOUR, Outcome, action};
    use crate::counting_by_night::{until, until_or};
    use crate::daemon::{Home, fake_system, socket_dir, walks, wall};
    use disk_guard::daemon::{Guard, Places};
    use disk_guard::journal::{Journal, Line};
    use disk_guard::units::Size;
    use std::fs;
    use std::path::Path;

    /// A home whose scratch a guard before walked at `walked`, costly,
    /// and whose journal it left the line `left` gives of the scratch:
    /// how many places the first measure of a guard started after rests.
    fn rested_after(walked: f64, left: &dyn Fn(&Path) -> Line) -> serde_json::Value {
        let home = Home::new();
        // Fresh, so no pass clears it.
        fs::create_dir_all(home.root.join("scratch/fresh")).unwrap();
        fs::write(home.root.join("scratch/fresh/out"), "x".repeat(8192)).unwrap();
        let scratch = home.root.join("scratch");
        laid(&home, &scratch, walked);
        let journal = home.root.join("state/journal.jsonl");
        Journal::new(&journal, 1 << 20)
            .write(&left(&scratch))
            .unwrap();
        let began = wall();
        let mut guard = home.guard(home.config("100%", "100%"));
        until(&mut guard, began, &|| !walks(&home, "holders").is_empty());
        walks(&home, "holders")[0]["rested"].clone()
    }

    // The clears were the guard's to remember, so one started again
    // between a clear and the next measure rested the place for a day
    // on the size from before the clear.
    #[test]
    fn a_guard_started_after_a_clear_sizes_the_place_it_took_from() {
        let walked = wall() - HOUR;
        let cleared =
            |at: f64| move |scratch: &Path| action(&scratch.join("old"), at, Outcome::Reclaimed);
        assert_eq!(
            rested_after(walked, &cleared(walked + 60.0)),
            0,
            "a place an earlier run cleared in since its walk rested"
        );
        assert_eq!(
            rested_after(walked, &cleared(walked - 60.0)),
            1,
            "a clear before the walk ended the rest of the size taken after it"
        );
    }

    // What a guard that died mid reclaim left moved aside is emptied as
    // the next starts, by no pass, so no pass's action noted it.
    #[test]
    fn a_guard_that_empties_what_one_before_left_half_cleared_sizes_the_place_it_was_in() {
        let walked = wall() - HOUR;
        let begun = |scratch: &Path| Line::Begin {
            at: walked - HOUR,
            path: scratch.join("old"),
            root: scratch.to_owned(),
        };
        assert_eq!(
            rested_after(walked, &begun),
            0,
            "a place a delete was finished in after its walk rested"
        );
    }

    // The collect a user's guard asks of the system's was named for
    // the filesystem's mount, so its line read as a clear of the mount:
    // on a laptop one collection of the store ended every place's rest.
    #[test]
    fn a_store_collection_asked_of_the_system_ends_no_rest_outside_the_store() {
        let home = Home::new();
        // Fresh, so no pass clears it.
        fs::create_dir_all(home.root.join("scratch/fresh")).unwrap();
        fs::write(home.root.join("scratch/fresh/out"), "x".repeat(8192)).unwrap();
        let scratch = home.root.join("scratch");
        let sockets = socket_dir();
        let socket = sockets.path().join("system.socket");
        let _heard = fake_system(&socket, true);
        let places = Places {
            system: Some(socket),
            ..home.places()
        };
        let began = wall();
        // Named for the store, as the guard's own collect is: any
        // other name that isn't over the scratch would pass too.
        let store = format!("{}/no-nix/store#garbage", home.root.display());
        let collected = || {
            let journal = home.journal();
            let mut reclaimed = journal
                .iter()
                .filter(|line| line["kind"] == "garbage" && line["outcome"] == "reclaimed");
            reclaimed.any(|line| line["path"] == store.as_str())
        };
        let mut asking = Guard::new(crate::unpaced(home.config("100%", "100%")), &places).unwrap();
        // Its own first measure too, whose thread would otherwise keep
        // its sizes over the walk laid below, after this guard is gone.
        let asked = || collected() && !walks(&home, "holders").is_empty();
        until_or(&mut asking, began, &asked, &|| {
            let journal = home.journal();
            format!("no collection named {store} was journalled, or no measure: {journal:?}")
        });
        drop(asking);
        // Walked before the collection, by a guard before this one.
        laid(&home, &scratch, began - HOUR);
        let measures = walks(&home, "holders").len();
        let mut guard = home.guard(home.config("100%", "100%"));
        until(&mut guard, began + 7.0 * HOUR, &|| {
            walks(&home, "holders").len() > measures
        });
        assert_eq!(
            walks(&home, "holders")[measures]["rested"],
            1,
            "a collection of the store ended the rest of a place outside it"
        );
    }

    #[test]
    fn a_guard_rests_no_place_while_a_disk_is_nearly_full() {
        // How many places the first measure rests with the bands as
        // `nearly_full` has them, and what the costly place's holder says.
        let measured = |nearly_full: Size| {
            let home = Home::new();
            // A holder no source names, so no pass takes from it.
            let pile = home.root.join("piles/plain");
            fs::create_dir_all(&pile).unwrap();
            fs::write(pile.join("out"), "x".repeat(8192)).unwrap();
            // A source's folder, so a disk is watched.
            fs::create_dir_all(home.root.join("scratch")).unwrap();
            let began = wall();
            laid(&home, &pile, began - HOUR);
            let mut config = home.config("100%", "100%");
            config.bands.nearly_full = nearly_full;
            config.holders.roots.push(home.root.join("piles"));
            let mut guard = home.guard(config);
            until(&mut guard, began, &|| !walks(&home, "holders").is_empty());
            let rested = walks(&home, "holders")[0]["rested"].clone();
            until(&mut guard, began, &|| {
                home.status()["holders"]
                    .as_array()
                    .is_some_and(|holders| !holders.is_empty())
            });
            (rested, holder(&home, &pile)["as_of"].is_number())
        };
        assert_eq!(
            measured(Size::Percent(0.0)),
            (serde_json::json!(1), true),
            "with room, the costly place rests and says when its size is of"
        );
        assert_eq!(
            measured(Size::Percent(100.0)),
            (serde_json::json!(0), false),
            "nearly full, which place grew is worth every walk"
        );
    }
}
