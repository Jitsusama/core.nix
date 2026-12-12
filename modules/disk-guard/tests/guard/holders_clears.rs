//! What ends a costly place's rest: a clear that took from it, however
//! the clear named it and whichever run of the guard made it, another
//! folder in its place, and a disk nearly full. And what an older
//! guard kept still reads.

use super::holders::{home, taken};
use super::holders_folds::took_entry;
use super::holders_rest::{COSTS, Disk, HOUR, THEN, grow, plain_kept, stamp, told};
use crate::odd;
use disk_guard::band::Band;
use disk_guard::holders::{self, Clears, Offered, Offers, RESTS, Sized, Taken, places};
use disk_guard::journal::{Journal, Line};
use disk_guard::pass::{LINKED_IN_PART, LINKING, Outcome, WRITTEN_AGAIN};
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
    // A name a clear took, made again since as a link to another place.
    std::os::unix::fs::symlink(root.join("src/app"), tree.join("made-again")).unwrap();
    // The place itself by another name, as a source may name its folder.
    std::os::unix::fs::symlink(&tree, root.join("linked-tree")).unwrap();
    let after = THEN + 60.0;
    let (entry, command) = (Taken::Entry, Taken::Command);
    // What a clear took and when, and whether the place rests on.
    let cases = [
        // Something within the place, a folder holding it, and itself.
        (entry(tree.join("target")), after, false),
        (entry(root.join("trees")), after, false),
        (entry(tree.clone()), after, false),
        // Something gone since, within it.
        (entry(tree.join("gone/for/good")), after, false),
        // The place beside it, and another altogether.
        (entry(root.join("trees/fix-10")), after, true),
        (entry(root.join("src/app")), after, true),
        // A command's clear, named for its folder and its source.
        (command(root.join("trees/fix-1#cargo")), after, false),
        (command(root.join("trees/fix-10#cargo")), after, true),
        // An entry beside the place, its name holding a command's mark.
        (entry(root.join("trees/fix-1#cargo")), after, true),
        // Named through a link, as its source's path is.
        (entry(root.join("link/fix-1/target")), after, false),
        (command(root.join("link/fix-1#cargo")), after, false),
        // A command's folder is where its own name leads: it ran there.
        (command(root.join("linked-tree#cargo")), after, false),
        // A command named for no folder is noted as an entry is, its
        // own name never followed: the made-again link lies in the
        // place, and leads to another. One whose source's name holds
        // the mark reads back to another folder, so its place rests
        // on: a config refuses such a name, and a journal's line may
        // hold any.
        (command(tree.join("target")), after, false),
        (command(tree.join("made-again")), after, false),
        (command(root.join("trees/fix-1#a#b")), after, true),
        // An expire, by the profile's link where it lay: a profile
        // that is the place's own made-again link ends its rest, and
        // not the rest of where the link leads.
        (
            Taken::of("generations", &tree.join("made-again#generations")),
            after,
            false,
        ),
        (
            Taken::of("generations", &root.join("linked-tree#generations:young")),
            after,
            true,
        ),
        // Noted where the name lay, and not where its link leads.
        (entry(tree.join("made-again")), after, false),
        // The second its walk's measure began, and the one before.
        (entry(tree.join("target")), THEN, false),
        (entry(tree.join("target")), THEN - 1.0, true),
    ];
    for (taken, at, rests) in cases {
        let mut disk = Disk::new(&COSTS);
        let mut kept = Sized::default();
        disk.measure(&config, &mut kept, THEN);
        holders::took(&mut disk.cleared, &taken, at);
        let again = disk.measure(&config, &mut kept, THEN + HOUR);
        assert_eq!(
            again.rested.contains_key(&tree),
            rests,
            "after a clear took {taken:?} at {at}"
        );
    }
}

// Clears are noted as a pass ends, which can be hours after an entry
// went, and anyone who may write beside it can make its name again as
// a link by then. Resolved through the link, the clear ended the rest
// of whatever the link names, every place's where it names the root,
// and left the place it took from resting on a size it had taken.
#[test]
fn a_clear_is_noted_where_its_name_lay_whatever_link_stands_there_since() {
    let dir = tempfile::tempdir().unwrap();
    let root = fs::canonicalize(dir.path()).unwrap();
    let (cache, elsewhere) = (root.join("cache"), root.join("elsewhere"));
    for folder in [&cache, &elsewhere] {
        fs::create_dir(folder).unwrap();
    }
    let gone = cache.join("gone");
    for names in [elsewhere.as_path(), Path::new("/")] {
        std::os::unix::fs::symlink(names, &gone).unwrap();
        let mut clears = Clears::new();
        took_entry(&mut clears, &gone, THEN);
        assert_eq!(
            clears.keys().collect::<Vec<_>>(),
            [&gone],
            "a clear of a name now a link to {} isn't noted where the name lay",
            names.display()
        );
        // An entry beside the link, named as a command's candidate
        // for it would be: read for one, it was noted where the link
        // leads too, the root where it leads there.
        let marked = cache.join("gone#x");
        let mut clears = Clears::new();
        took_entry(&mut clears, &marked, THEN);
        assert_eq!(
            clears.keys().collect::<Vec<_>>(),
            [&marked],
            "a clear of an entry named for a link to {} is noted where the link leads",
            names.display()
        );
        // An expire of a profile that is such a link: the link is the
        // account's to point anywhere, and is never followed.
        let mut clears = Clears::new();
        holders::took(&mut clears, &Taken::of("generations", &marked), THEN);
        assert_eq!(
            clears.keys().collect::<Vec<_>>(),
            [&gone],
            "an expire of a profile linked to {} is noted where the link leads",
            names.display()
        );
        fs::remove_file(&gone).unwrap();
    }
    // A link above the name is resolved, as a place's path is.
    std::os::unix::fs::symlink(&cache, root.join("link")).unwrap();
    let mut clears = Clears::new();
    took_entry(&mut clears, &root.join("link/gone"), THEN);
    assert_eq!(
        clears.keys().collect::<Vec<_>>(),
        [&gone],
        "a clear named through a link isn't noted where it lies"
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
    // A command's, which took from the folder it is named for, and a
    // writer frozen, which took nothing.
    let of = |kind: &str, path: &str, at: f64| Line::Action {
        at,
        band: Band::Filling,
        path: PathBuf::from(path),
        kind: kind.to_owned(),
        size: 0,
        outcome: Outcome::Reclaimed,
    };
    let linking = |at: f64| {
        let begun = Outcome::Kept(LINKING.to_owned());
        disk_guard::dedupe::line(at, Band::Filling, PathBuf::from("/nix/store"), 0, begun)
    };
    // A freeze that failed took nothing either, whatever its outcome
    // says of a clear.
    let refused = Line::Action {
        at: 303.0,
        band: Band::Filling,
        path: PathBuf::from("/home/u/src/app#rustc:71"),
        kind: "freeze".to_owned(),
        size: 0,
        outcome: Outcome::Failed("no such cgroup".to_owned()),
    };
    for line in [
        of("garbage", "/nix/store#garbage", 300.0),
        of("freeze", "/home/u/src/app#rustc:71", 301.0),
        of("thaw", "/home/u/src/app#rustc:71", 302.0),
        refused,
        of(
            "generations",
            "/nix/var/nix/profiles/system#generations:young",
            304.0,
        ),
        // The store's files linked, from a beginning to an end, each
        // read as when it was, and what a guard that died mid clear
        // left moved aside, emptied as the next started.
        linking(304.5),
        of("dedupe", "/nix/store", 305.0),
        of("resumed", "/home/u/scratch/half", 306.0),
        // A kind no class names and nothing here does took nothing
        // that anything says: read as a clear, a line of a kind
        // added later ended rests no running guard had ended.
        of("swept", "/home/u/elsewhere", 307.0),
    ] {
        journal.write(&line).unwrap();
    }
    assert_eq!(
        journal.took().len(),
        0,
        "what this run cleared is noted as it clears, not read back"
    );
    let mut started = Journal::new(&path, 1 << 20);
    assert_eq!(
        started.took(),
        [
            (Taken::Entry(PathBuf::from("/home/u/scratch/0")), 100.0),
            (Taken::Entry(PathBuf::from("/home/u/scratch/1")), 101.0),
            (Taken::Entry(PathBuf::from("/home/u/scratch/2")), 102.0),
            (Taken::Entry(named_oddly), 200.0),
            (Taken::Command(PathBuf::from("/nix/store#garbage")), 300.0),
            (
                Taken::Entry(PathBuf::from("/nix/var/nix/profiles/system")),
                304.0
            ),
            (Taken::Entry(PathBuf::from("/nix/store")), 304.5),
            (Taken::Entry(PathBuf::from("/nix/store")), 305.0),
            (Taken::Entry(PathBuf::from("/home/u/scratch/half")), 306.0),
        ],
        "each clear that may have taken from the disk, by its very path and as its \
         kind says what it took, a linking that ended as of its beginning and its end"
    );
    assert_eq!(started.took().len(), 0, "given once, to the first measure");
}

// A line of a kind this guard doesn't know may be a clear a guard of
// another version made, and is read as none: its kind is given to
// the guard starting, once however many lines hold it, with when its
// newest was written, since a line a day old leaves no place resting.
// A writer's freeze or thaw is no such line, nor one that says it
// took nothing.
#[test]
fn a_guard_starting_reads_each_kind_it_doesnt_know_once_by_its_newest_line() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("journal.jsonl");
    let of = |kind: &str, at: f64, outcome: Outcome| Line::Action {
        at,
        band: Band::Filling,
        path: PathBuf::from("/home/u/elsewhere"),
        kind: kind.to_owned(),
        size: 0,
        outcome,
    };
    let mut journal = Journal::new(&path, 1 << 20);
    for line in [
        of("swept", 307.0, Outcome::Reclaimed),
        of("swept", 309.0, Outcome::Reclaimed),
        of("swept", 308.0, Outcome::Reclaimed),
        of(
            "mown",
            310.0,
            Outcome::Kept("a program holds it open".to_owned()),
        ),
        of("raked", 311.0, Outcome::Failed("no such folder".to_owned())),
        of("freeze", 312.0, Outcome::Reclaimed),
        of("thaw", 313.0, Outcome::Reclaimed),
        of("scratch", 314.0, Outcome::Reclaimed),
    ] {
        journal.write(&line).unwrap();
    }
    let mut started = Journal::new(&path, 1 << 20);
    assert_eq!(
        (started.passed_over(), started.passed_over()),
        (
            vec![("raked".to_owned(), 311.0), ("swept".to_owned(), 309.0)],
            Vec::new()
        ),
        "a kind no class names that may have taken something isn't named, once, with \
         when its newest line was written; or a clear's own kind is, a writer's freeze \
         or thaw, or a kind whose line says it took nothing"
    );
}

// A linking of the store's files stopped part way keeps what it
// linked by then, so its line reads as a clear of the store's place to
// a guard started after, as the guard that ran it notes it: unread,
// the place rested on its size from before the linking.
#[test]
fn a_linking_stopped_part_way_reads_as_a_clear_of_the_store_to_a_guard_started_after() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("journal.jsonl");
    let kept = |why: &str, at: f64| Line::Action {
        at,
        band: Band::Healthy,
        path: PathBuf::from("/nix/store"),
        kind: "dedupe".to_owned(),
        size: 0,
        outcome: Outcome::Kept(why.to_owned()),
    };
    assert!(
        Outcome::Kept(LINKED_IN_PART.to_owned()).took(),
        "a linking stopped part way took nothing, to the guard that ran it"
    );
    let mut journal = Journal::new(&path, 1 << 20);
    journal.write(&kept(LINKED_IN_PART, 100.0)).unwrap();
    journal
        .write(&kept("a build holds the store", 101.0))
        .unwrap();
    let mut started = Journal::new(&path, 1 << 20);
    assert_eq!(
        started.took(),
        [(Taken::Entry(PathBuf::from("/nix/store")), 100.0)],
        "the stopped linking alone reads as a clear, of the store"
    );
}

// What a clear took is forgotten among what the survey offered as the
// offer it was, by its kind: forgotten by its path alone, a command
// run took with it the entry still lying at its very name, which the
// status then counted for nothing towards what a clear would take.
#[test]
fn a_clear_forgets_the_offer_it_took_and_never_another_at_its_name() {
    let named = Path::new("/home/u/scratch/plain#sweep");
    let at = |kind: &'static str| Offered {
        path: named.to_owned(),
        kind,
        size: 1 << 30,
        now: true,
    };
    let mut offers = Offers::new(vec![at("scratch"), at("producer")]);
    offers.forget(named, "producer");
    assert_eq!(
        offers,
        Offers::new(vec![at("scratch")]),
        "a command run forgot the entry at its name, or wasn't forgotten"
    );
    offers.forget(named, "scratch");
    assert_eq!(offers, Offers::default(), "the entry taken stays offered");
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

    // A line of a kind this guard doesn't know may be a clear that a
    // guard of another version made, and is read as none. The guard
    // says which kinds as its first measure begins: nothing else
    // shows that a place may rest on a size from before such a clear.
    #[test]
    fn a_guard_says_the_kinds_of_its_journals_lines_it_read_as_no_clear() {
        use crate::counting_by_night::NIGHT;
        use crate::holders_by_night::{halves, hearing, keeping, stepped};
        let said_of = |kinds: &[&str], before: f64| {
            let home = Home::new();
            fs::create_dir_all(home.root.join("state")).unwrap();
            let mut journal = Journal::new(&home.root.join("state/journal.jsonl"), 1 << 20);
            for kind in kinds {
                let line = Line::Action {
                    at: NIGHT - before,
                    band: disk_guard::band::Band::Filling,
                    path: home.root.join("elsewhere"),
                    kind: (*kind).to_owned(),
                    size: 4096,
                    outcome: Outcome::Reclaimed,
                };
                journal.write(&line).unwrap();
            }
            drop(journal);
            let mut guard = keeping(&home, halves()[0]);
            let heard = hearing(&mut guard);
            stepped(&mut guard, NIGHT);
            let heard = heard.lock().unwrap();
            assert!(
                heard.iter().any(|line| line.contains("begins")),
                "no measure began: {heard:?}"
            );
            heard
                .iter()
                .filter(|line| line.contains("kinds this guard doesn't know"))
                .cloned()
                .collect::<Vec<String>>()
        };
        let said = |kind: &str| said_of(&[kind], HOUR);
        let swept = said("swept");
        assert!(
            swept.len() == 1 && swept[0].contains("(\"swept\")"),
            "a line of a kind no guard here knows isn't said, once, by its kind: {swept:?}"
        );
        // No walk a day old rests, so a line that old leaves no place
        // resting: said for as long as the journal held it, the line
        // named a cause that could be none.
        assert_eq!(
            said_of(&["swept"], 25.0 * HOUR),
            Vec::<String>::new(),
            "a line a day old of a kind no guard here knows is said to leave a place resting"
        );
        // A journal is read back from a file: the first three kinds
        // are named and the rest counted.
        let many = said_of(&["e", "d", "c", "b", "a"], HOUR);
        assert!(
            many.len() == 1 && many[0].contains("(\"a\", \"b\", \"c\" and 2 more)"),
            "five kinds no guard here knows aren't said as three named and two more: {many:?}"
        );
        assert_eq!(
            (said("scratch"), said("thaw")),
            (Vec::new(), Vec::new()),
            "a clear's own kind or a writer's is said as one this guard doesn't know"
        );
    }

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

    // What a pass took is told by the offer it took it for, and never
    // by the name. An entry beside a place, its name the place's and a
    // command's mark, was read for a command that ran in the place:
    // its clear ended the place's rest, and where a link stood at the
    // place's name, the rest of wherever that led. The command's half
    // guards the same lookup the other way: read for an entry, a
    // command's clear would lie beside its folder and end no rest.
    #[test]
    fn a_pass_notes_a_clear_by_the_offer_it_took_and_never_by_its_name() {
        use disk_guard::config::Source;
        // How many places each of one guard's first two measures
        // rests, a costly walk of the pile kept from before: with a
        // command that runs in the pile at the first pass, with an
        // entry beside the pile that pass takes, or with neither.
        let rested = |clears: &str| {
            let home = Home::new();
            let runs = clears == "command" || clears == "both";
            // The folder of the source of entries, each a place too.
            let scratch = home.root.join("scratch");
            let pile = scratch.join("plain");
            fs::create_dir_all(&pile).unwrap();
            fs::write(pile.join("out"), "x".repeat(8192)).unwrap();
            if clears == "entry" {
                home.cold_scratch("plain#old");
            }
            if clears == "both" {
                // An entry at the very name of the command's candidate.
                home.cold_scratch("plain#sweep");
            }
            let began = wall();
            laid(&home, &pile, began - HOUR);
            let marker = home.root.join("ran");
            let mut config = home.config("100%", "100%");
            config.holders.roots.push(scratch.clone());
            if runs {
                let sweep = Source::Producer {
                    command: crate::daemon::echo_ran(&marker),
                    path: pile.clone(),
                    every: None,
                    from: Some(disk_guard::band::Band::Filling),
                    watch: Vec::new(),
                    leaves_files: true,
                    timeout: disk_guard::units::Span(std::time::Duration::from_secs(10)),
                };
                config.sources.insert("sweep".to_owned(), sweep);
            }
            let mut guard = home.guard(config);
            let taken = || {
                let old = scratch.join(["plain#old", "plain#sweep"][usize::from(runs)]);
                clears == "none" || clears == "command" || (!old.exists() && pile.exists())
            };
            until_or(
                &mut guard,
                began,
                &|| marker.exists() == runs && taken() && !walks(&home, "holders").is_empty(),
                &|| format!("no first measure, run or clear: {:?}", home.journal()),
            );
            // Half a day on, when a measure is due whatever the disks did.
            until(&mut guard, began + 13.0 * HOUR, &|| {
                walks(&home, "holders").len() > 1
            });
            let measures = walks(&home, "holders");
            (measures[0]["rested"].clone(), measures[1]["rested"].clone())
        };
        assert_eq!(
            rested("none"),
            (serde_json::json!(1), serde_json::json!(1)),
            "with no clear, the costly pile rests at both measures"
        );
        assert_eq!(
            rested("entry"),
            (serde_json::json!(1), serde_json::json!(1)),
            "an entry taken beside the pile, named for it and a command's mark, ended \
             the pile's rest"
        );
        assert_eq!(
            rested("command"),
            (serde_json::json!(1), serde_json::json!(0)),
            "a place a command ran in after its walk rested at the measure after"
        );
        // Each is noted as its own kind says: noted as the entry's,
        // the command's clear lay beside its folder and ended no rest.
        assert_eq!(
            rested("both"),
            (serde_json::json!(1), serde_json::json!(0)),
            "a command's clear was noted as the entry's that lay at its very name"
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
