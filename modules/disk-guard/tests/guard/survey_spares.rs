//! A survey going only into the folders straight under a root that changed
//! since a walk kept what they held, as the hourly marks do. On 8 December
//! 17 surveys of about 1,700 work trees read 170 GB, each walking every
//! tree again, while the marks between them spared all but those at work.

#[cfg(target_os = "linux")]
use crate::daemon::{CALM, Home, tick};
use crate::discover::{CARGO_TAG, checkout, dir, file};
use crate::survey::{BOOT, DAY, config, find, now, real, src, written_ago};
use disk_guard::activity::Process;
use disk_guard::clock::Awake;
use disk_guard::config::Config;
use disk_guard::marks::{
    Marks, Sparing, WALK_AGAIN_AFTER, WALK_AGAIN_CHANGED, WALK_AGAIN_LATEST, WALK_AGAIN_PRESSED,
};
use disk_guard::plan::Class;
use disk_guard::replaced::Uses;
use disk_guard::sizes::{SETTLED, Sizes};
use disk_guard::survey::{LedgerNotes, Offer, Reads, World, survey};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

/// What says of a folder whether it is so: finished, or pinned.
type Says<'a> = &'a dyn Fn(&Path) -> bool;

/// As `surveyed_asking`, keeping its walks in `marks` and going on from
/// those kept there, as a daemon's surveys do, with how many folders
/// straight under a root its walks went no further into; `pressed` the
/// devices of the disks nearly full or worse, and `calm` those of the
/// disks no pass reaches past filling for.
pub fn surveyed_marking(
    config: &Config,
    processes: &[Process],
    (finished, pinned): (Says, Says),
    (ran, uses): (&BTreeMap<String, f64>, &Uses),
    (at, sizes, awake, stop, only): (f64, Sizes, &Awake, &dyn Fn() -> bool, Option<&[PathBuf]>),
    (marks, pressed, calm): (&mut Marks, &BTreeSet<u64>, &BTreeSet<u64>),
) -> (
    Vec<Offer>,
    usize,
    Sizes,
    LedgerNotes,
    BTreeMap<String, String>,
    usize,
) {
    // As the daemon does before each survey.
    let mut sizes = sizes;
    sizes.began(at);
    let mut finished = |dir: &Path| finished(dir);
    let said = BTreeMap::new();
    // As the daemon does as each survey begins.
    let unread = disk_guard::parks::Token::Unread;
    let parks = disk_guard::parks::read_each(config, (BOOT.wall, at), &unread, awake);
    let mut world = World {
        processes,
        me: std::process::id(),
        uid: unsafe { libc::geteuid() },
        home: None,
        boot: BOOT,
        awake,
        now: at,
        finished: &mut finished,
        tracked: &crate::finished::tracks,
        pinned,
        ran,
        said: &said,
        uses,
        kept: Vec::new(),
        ledger_notes: std::cell::RefCell::default(),
        unoffered: std::cell::RefCell::default(),
        counted: std::cell::RefCell::default(),
        sizes: std::cell::RefCell::new(sizes),
        walked: 0,
        spared: 0,
        reads: Reads::default(),
        parks: &parks,
        parked: (0, Vec::new()),
        carried: disk_guard::carried::Held::default(),
        only,
        marks,
        pressed,
        calm,
        unread: Vec::new(),
        stop,
    };
    let mut found = survey(config, &mut world);
    found.sort_by(|a, b| a.candidate.path.cmp(&b.candidate.path));
    let (walked, notes) = (world.walked, world.ledger_notes.take());
    let (unoffered, spared) = (world.unoffered.take(), world.spared);
    // As the daemon does after each whole survey a stop didn't cut short.
    let mut sizes = world.sizes.take();
    if !stop() {
        sizes.ended();
    }
    (found, walked, sizes, notes, unoffered, spared)
}

/// What a survey at `at` offers, going on from the walks kept in `marks`
/// and keeping its own there, and how many folders its walks spared.
pub fn offers_marking(config: &Config, at: f64, marks: &mut Marks) -> (Vec<Offer>, usize) {
    offers_pressed(config, at, (marks, &BTreeSet::new()))
}

/// As `offers_marking`, with the disks of the devices `pressed` nearly
/// full or worse.
fn offers_pressed(
    config: &Config,
    at: f64,
    (marks, pressed): (&mut Marks, &BTreeSet<u64>),
) -> (Vec<Offer>, usize) {
    offers_sparing(config, at, (marks, pressed, &BTreeSet::new()))
}

/// As `offers_pressed`, with the disks of the devices `calm` reached for
/// by no pass past filling.
pub(crate) fn offers_sparing(
    config: &Config,
    at: f64,
    (marks, pressed, calm): (&mut Marks, &BTreeSet<u64>, &BTreeSet<u64>),
) -> (Vec<Offer>, usize) {
    let none = BTreeMap::new();
    let (found, .., spared) = surveyed_marking(
        config,
        &[],
        (&|_| false, &|_| false),
        (&none, &Uses::default()),
        (at, Sizes::default(), &Awake::default(), &|| false, None),
        (marks, pressed, calm),
    );
    (found, spared)
}

/// What a survey at `at` offers after earlier ones kept what `sizes`
/// holds, with the disks of the devices `calm` reached for by no pass
/// past filling, and what it leaves kept for the next.
pub(crate) fn offers_calm(
    config: &Config,
    at: f64,
    sizes: Sizes,
    calm: &BTreeSet<u64>,
) -> (Vec<Offer>, Sizes) {
    let none = BTreeMap::new();
    let (found, _, sizes, ..) = surveyed_marking(
        config,
        &[],
        (&|_| false, &|_| false),
        (&none, &Uses::default()),
        (at, sizes, &Awake::default(), &|| false, None),
        (&mut Marks::default(), &BTreeSet::new(), calm),
    );
    (found, sizes)
}

/// Waits out the time a stamp must settle for, so a walk keeps one the
/// next can match.
pub(crate) fn settle() {
    std::thread::sleep(std::time::Duration::from_secs_f64(2.0 * SETTLED));
}

/// A cargo source and an installs source over the one root.
pub(crate) fn builds_under(roots: &Path) -> Config {
    config(&format!(
        r#""cargo": {{ "kind": "cargo", "roots": ["{0}"] }},
           "installs": {{ "kind": "installs", "roots": ["{0}"] }}"#,
        roots.display()
    ))
}

/// A root in a home of its own, both resolved.
pub(crate) fn roots() -> (tempfile::TempDir, PathBuf) {
    let home = tempfile::tempdir().unwrap();
    let roots = dir(&real(home.path()).join("src"));
    (home, roots)
}

/// A built target at `at`.
pub(crate) fn built(at: &Path) -> PathBuf {
    let target = dir(at);
    file(&target.join("CACHEDIR.TAG"), CARGO_TAG);
    file(
        &target.join("debug/deps/libapp-0123456789abcdef.rlib"),
        "rlib",
    );
    target
}

/// Whether anything is offered at `path` or under it.
pub(crate) fn offered_under(offers: &[Offer], path: &Path) -> bool {
    offers
        .iter()
        .any(|offer| offer.candidate.path.starts_with(path))
}

#[test]
fn a_survey_goes_only_into_the_folders_that_changed_since_a_walk_kept_them() {
    let (_home, roots) = roots();
    src(&roots);
    settle();
    let config = builds_under(&roots);
    let (mut marks, at) = (Marks::default(), now());
    let (_, spared) = offers_marking(&config, at, &mut marks);
    assert_eq!(spared, 0, "a first survey spared a folder no walk had kept");
    // Another checkout moves the root, and nothing in the first.
    let other = built(&checkout(&roots, "other", ".").join("target"));
    settle();
    let (again, spared) = offers_marking(&config, at, &mut marks);
    assert_eq!(
        spared, 1,
        "the survey went again into a checkout nothing changed in"
    );
    let (whole, _) = offers_marking(&config, at, &mut Marks::default());
    find(&whole, &other);
    assert_eq!(
        again, whole,
        "a survey that spared a folder offered other than one that walked it"
    );
}

#[test]
fn a_build_gone_from_deep_in_a_spared_folder_is_offered_no_more() {
    // A folder's stamp reads it and its folders two levels down, so what
    // changes deeper leaves it standing, and the folder spared.
    let (_home, roots) = roots();
    let app = checkout(&roots, "app", "crates/kinds/deep");
    let deep = app.join("crates/kinds/deep");
    let target = built(&deep.join("target"));
    settle();
    let config = builds_under(&roots);
    let (mut marks, at) = (Marks::default(), now());
    let (first, _) = offers_marking(&config, at, &mut marks);
    find(&first, &target);
    fs::remove_dir_all(&target).unwrap();
    settle();
    let (again, spared) = offers_marking(&config, at, &mut marks);
    assert_eq!(spared, 1, "the folder wasn't spared, so this shows nothing");
    assert!(
        !offered_under(&again, &app),
        "a build gone since its folder's walk was offered: {again:?}"
    );
}

#[test]
fn a_folder_that_is_a_build_no_longer_deep_in_a_spared_one_is_offered_no_more() {
    let (_home, roots) = roots();
    let app = checkout(&roots, "app", "crates/kinds/deep");
    let deep = app.join("crates/kinds/deep");
    let target = built(&deep.join("target"));
    settle();
    let config = builds_under(&roots);
    let (mut marks, at) = (Marks::default(), now());
    let (first, _) = offers_marking(&config, at, &mut marks);
    find(&first, &target);
    // Now a folder of someone's own that happens to be named so.
    fs::remove_file(target.join("CACHEDIR.TAG")).unwrap();
    fs::remove_file(deep.join("Cargo.toml")).unwrap();
    settle();
    let (again, spared) = offers_marking(&config, at, &mut marks);
    assert_eq!(spared, 1, "the folder wasn't spared, so this shows nothing");
    assert!(
        !offered_under(&again, &app),
        "a folder no walk would take for a build was offered: {again:?}"
    );
}

#[test]
fn a_build_reached_through_a_link_since_its_folder_s_walk_is_offered_no_more() {
    let (home, roots) = roots();
    let app = checkout(&roots, "app", "crates/kinds/deep/more");
    let more = app.join("crates/kinds/deep/more");
    let target = built(&more.join("target"));
    settle();
    let config = builds_under(&roots);
    let (mut marks, at) = (Marks::default(), now());
    let (first, _) = offers_marking(&config, at, &mut marks);
    find(&first, &target);
    // The folder moved out of the root, and a link left where it was.
    let elsewhere = real(home.path()).join("elsewhere");
    fs::rename(&more, &elsewhere).unwrap();
    std::os::unix::fs::symlink(&elsewhere, &more).unwrap();
    settle();
    let (again, spared) = offers_marking(&config, at, &mut marks);
    assert_eq!(spared, 1, "the folder wasn't spared, so this shows nothing");
    assert!(
        again.is_empty(),
        "a build was offered through a link no walk follows: {again:?}"
    );
}

#[test]
fn folders_kept_a_day_are_walked_again_a_tenth_at_each_walk() {
    // Walked again all at once, every folder's day would end in one
    // survey that read as much as surveys did before any was spared.
    let (_home, roots) = roots();
    for n in 0..20 {
        built(&checkout(&roots, &format!("app-{n}"), ".").join("target"));
    }
    settle();
    let config = builds_under(&roots);
    let (mut marks, at) = (Marks::default(), now());
    offers_marking(&config, at, &mut marks);
    let spared: Vec<usize> = [1.0, WALK_AGAIN_AFTER + 1.0, WALK_AGAIN_AFTER + 2.0]
        .into_iter()
        .map(|after| offers_marking(&config, at + after, &mut marks).1)
        .collect();
    assert_eq!(
        spared,
        [20, 18, 18],
        "the folders kept a day weren't walked again two of twenty a walk"
    );
    let (offers, _) = offers_marking(&config, at + WALK_AGAIN_AFTER + 3.0, &mut marks);
    assert_eq!(
        offers.len(),
        20,
        "a survey that spared folders past their day lost a build: {offers:?}"
    );
}

#[test]
fn a_nearly_full_disk_s_survey_finds_a_build_made_deep_in_an_idle_folder_within_the_hour() {
    // A build made three levels down moves no stamp. On a disk short of
    // room it is what a pass must find: spared a day, the pass would end
    // with nothing left to take while the build filled the disk.
    let (_home, roots) = roots();
    let app = checkout(&roots, "app", "crates/kinds/deep");
    settle();
    let config = builds_under(&roots);
    let (mut marks, at) = (Marks::default(), now());
    offers_marking(&config, at, &mut marks);
    let target = built(&app.join("crates/kinds/deep/target"));
    settle();
    let (calm, spared) = offers_marking(&config, at + WALK_AGAIN_PRESSED, &mut marks);
    assert!(
        spared == 1 && !offered_under(&calm, &target),
        "the folder wasn't spared, so this shows nothing: {calm:?}"
    );
    // As a survey names a root's disk: its pool, whatever subvolume.
    let here = disk_guard::pool::pool(&roots).unwrap();
    let (short, other) = (BTreeSet::from([here]), BTreeSet::from([here + 1]));
    let (soon, spared) = offers_pressed(&config, at + 1.0, (&mut marks, &short));
    assert_eq!(
        (spared, offered_under(&soon, &target)),
        (1, false),
        "a nearly full disk's survey walked a folder again within its hour"
    );
    // A small disk that sits nearly full for days once had every survey
    // walk every folder an hour old on every other disk.
    let (others, spared) = offers_pressed(&config, at + WALK_AGAIN_PRESSED, (&mut marks, &other));
    assert_eq!(
        (spared, offered_under(&others, &target)),
        (1, false),
        "a survey walked a root as for a disk short of room for another disk's want of it"
    );
    let (pressed, spared) = offers_pressed(&config, at + WALK_AGAIN_PRESSED, (&mut marks, &short));
    assert_eq!(
        spared, 0,
        "a nearly full disk's survey spared a folder walked an hour ago"
    );
    find(&pressed, &target);
}

#[test]
fn a_calm_disk_s_walk_waits_six_hours_to_go_again_into_a_folder_that_changed() {
    // On 9 December the scratch of 40 quests at work was walked whole by
    // every survey and every hour's marks, 1 to 1.7 GB a walk: a folder
    // at work moves at every look.
    let (_home, roots) = roots();
    let app = checkout(&roots, "app", ".");
    settle();
    let config = builds_under(&roots);
    let (mut marks, at) = (Marks::default(), now());
    offers_marking(&config, at, &mut marks);
    // A build at the checkout's top moves its stamp.
    let target = built(&app.join("target"));
    settle();
    let here = disk_guard::pool::pool(&roots).unwrap();
    let (calm, none) = (BTreeSet::from([here]), BTreeSet::new());
    let short = at + WALK_AGAIN_CHANGED - 1.0;
    let (waiting, spared) = offers_sparing(&config, short, (&mut marks, &none, &calm));
    assert_eq!(
        (spared, offered_under(&waiting, &target)),
        (1, false),
        "a calm disk's survey went again into a folder that changed, short of six \
         hours from its walk"
    );
    let stamp = disk_guard::sizes::stamp(&roots);
    assert!(
        marks.targets.fresh((&roots, None), stamp, short).is_none(),
        "the marks wouldn't come back to a root holding a folder that waits its walk"
    );
    let later = at + WALK_AGAIN_CHANGED;
    let (found, spared) = offers_sparing(&config, later, (&mut marks, &none, &calm));
    assert_eq!(
        spared, 0,
        "a calm disk's survey spared a changed folder walked six hours before"
    );
    find(&found, &target);
    let soonest = [Class::Target, Class::Install].map(disk_guard::plan::calm_window);
    assert!(
        soonest
            .iter()
            .all(|window| Some(WALK_AGAIN_CHANGED) <= *window)
            && WALK_AGAIN_CHANGED >= 21_600.0,
        "a changed folder waits other than six hours, or longer than a disk up to \
         filling waits for what its walk finds: {soonest:?}"
    );
}

#[test]
fn a_folder_kept_a_day_and_ten_hours_is_walked_again_whatever_its_root_s_tenth() {
    // A Mac has no hourly marks: its surveys, six hours apart, would
    // take a tenth each and leave the last waiting two days more.
    let (_home, roots) = roots();
    for n in 0..20 {
        built(&checkout(&roots, &format!("app-{n}"), ".").join("target"));
    }
    settle();
    let config = builds_under(&roots);
    let (mut marks, at) = (Marks::default(), now());
    offers_marking(&config, at, &mut marks);
    let spared: Vec<usize> = [WALK_AGAIN_LATEST - 1.0, WALK_AGAIN_LATEST + 1.0]
        .into_iter()
        .map(|after| offers_marking(&config, at + after, &mut marks).1)
        .collect();
    assert_eq!(
        spared,
        [18, 2],
        "folders weren't walked two of twenty short of a day and ten hours, and \
         every one left past it"
    );
    assert_eq!(
        (WALK_AGAIN_AFTER, WALK_AGAIN_LATEST, WALK_AGAIN_PRESSED),
        (86_400.0, 122_400.0, 3600.0),
        "a walk is kept other than a day, a day and ten hours at most, and an hour \
         on a disk nearly full"
    );
}

#[test]
fn the_folders_walked_again_for_their_age_are_the_oldest_and_only_from_a_day() {
    let (_home, roots) = roots();
    let old = checkout(&roots, "old", "crates/kinds/deep");
    settle();
    let config = builds_under(&roots);
    let (mut marks, at) = (Marks::default(), now());
    offers_marking(&config, at, &mut marks);
    // Walked an hour after the first, as one cut then is.
    let new = checkout(&roots, "new", "crates/kinds/deep");
    settle();
    offers_marking(&config, at + 3600.0, &mut marks);
    // A build made deep in each, which only a walk of its folder finds.
    let in_old = built(&old.join("crates/kinds/deep/target"));
    let in_new = built(&new.join("crates/kinds/deep/target"));
    settle();
    let mut offered = |after: f64| {
        let (offers, _) = offers_marking(&config, at + after, &mut marks);
        (
            offered_under(&offers, &in_old),
            offered_under(&offers, &in_new),
        )
    };
    assert_eq!(
        offered(86_399.0),
        (false, false),
        "a folder was walked again short of a day"
    );
    // Both a day old by now, and one of the two a walk's share.
    assert_eq!(
        offered(90_000.0),
        (true, false),
        "the walk went into other than the older of two folders a day old"
    );
    assert_eq!(
        offered(90_001.0),
        (true, true),
        "the next walk didn't go into the folder left waiting its turn"
    );
}

#[test]
fn an_install_whose_lock_is_gone_from_deep_in_a_spared_folder_is_offered_no_more() {
    let (_home, roots) = roots();
    let app = checkout(&roots, "app", "crates/kinds/deep");
    let deep = app.join("crates/kinds/deep");
    file(&deep.join("package.json"), "{}");
    file(&deep.join("package-lock.json"), "{}");
    let modules = dir(&deep.join("node_modules/left-pad"));
    settle();
    let config = builds_under(&roots);
    let (mut marks, at) = (Marks::default(), now());
    let (first, _) = offers_marking(&config, at, &mut marks);
    find(&first, modules.parent().unwrap());
    // Nothing says any longer what the modules were installed from.
    fs::remove_file(deep.join("package-lock.json")).unwrap();
    settle();
    let (again, spared) = offers_marking(&config, at, &mut marks);
    assert_eq!(spared, 1, "the folder wasn't spared, so this shows nothing");
    assert!(
        !offered_under(&again, &app),
        "an install no walk would take for one was offered: {again:?}"
    );
}

#[test]
fn a_folder_a_walk_could_not_list_all_of_is_kept_by_none_and_walked_again() {
    use std::os::unix::fs::PermissionsExt;
    // Root reads whatever the mode says, so this shows nothing as root.
    if unsafe { libc::geteuid() } == 0 {
        return;
    }
    let (_home, roots) = roots();
    let app = checkout(&roots, "app", "crates/kinds/deep");
    let deep = app.join("crates/kinds/deep");
    let target = built(&deep.join("target"));
    let closed = |mode: u32| {
        fs::set_permissions(&deep, fs::Permissions::from_mode(mode)).unwrap();
    };
    closed(0o000);
    settle();
    let config = builds_under(&roots);
    let (mut marks, at) = (Marks::default(), now());
    let (first, _) = offers_marking(&config, at, &mut marks);
    closed(0o755);
    assert!(
        !offered_under(&first, &app),
        "the walk read past a folder it couldn't list: {first:?}"
    );
    // A change of mode moves a folder three levels down, and no stamp.
    settle();
    let (again, spared) = offers_marking(&config, at + 1.0, &mut marks);
    assert_eq!(
        spared, 0,
        "a folder whose walk couldn't list all of it was kept as walked whole"
    );
    find(&again, &target);
}

#[test]
fn a_folder_no_walk_can_list_is_walked_twice_and_then_spared_as_any_other() {
    use std::os::unix::fs::PermissionsExt;
    // Root reads whatever the mode says, so this shows nothing as root.
    if unsafe { libc::geteuid() } == 0 {
        return;
    }
    // Another account's folder in a work tree reads at no walk. Walked
    // again until it does, its tree was read whole by every survey and
    // its root by the marks every hour, for good.
    let (_home, roots) = roots();
    let app = checkout(&roots, "app", "crates/kinds/deep");
    let deep = app.join("crates/kinds/deep");
    let closed = |mode: u32| {
        fs::set_permissions(&deep, fs::Permissions::from_mode(mode)).unwrap();
    };
    closed(0o000);
    settle();
    let (mut marks, at) = (Marks::default(), now());
    let mut walk = |at: f64| {
        let stamp = disk_guard::sizes::stamp(&roots);
        let walked = marks
            .walk(
                (&roots, None),
                None,
                &|| false,
                (stamp, at, Sparing::Unchanged),
            )
            .unwrap();
        let hourly = marks.targets.fresh((&roots, None), stamp, at).is_none();
        (walked.spared, walked.unread, hourly)
    };
    let walks = [walk(at), walk(at + 1.0), walk(at + 2.0)];
    closed(0o755);
    assert_eq!(
        walks,
        [
            (0, vec![deep.clone()], true),
            (0, vec![deep], false),
            (1, Vec::new(), false)
        ],
        "a tree holding a folder that never lists wasn't walked twice, its root left \
         for the marks' next hour the once, and then spared as any other"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn a_survey_names_in_the_journal_the_folders_its_walks_could_not_list() {
    use std::os::unix::fs::PermissionsExt;
    if unsafe { libc::geteuid() } == 0 {
        return;
    }
    let home = Home::new();
    let (config, _) = home.replaced_build("0%");
    let hidden: Vec<_> = (0..4)
        .map(|n| dir(&home.root.join(format!("src/app/hidden-{n}"))))
        .collect();
    let closed = |mode: u32| {
        for folder in &hidden {
            fs::set_permissions(folder, fs::Permissions::from_mode(mode)).unwrap();
        }
    };
    closed(0o000);
    settle();
    let mut guard = home.guard(config);
    guard.step(&tick(), &CALM).unwrap();
    closed(0o755);
    let surveys: Vec<_> = home
        .journal()
        .into_iter()
        .filter(|line| line["event"] == "survey")
        .collect();
    let named: Vec<_> = surveys[0]["unread_first"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|folder| folder.as_str().map(PathBuf::from))
        .collect();
    assert_eq!(
        (&surveys[0]["unread"], named.len()),
        (&serde_json::json!(4), 3),
        "a survey that couldn't list four folders said other than four, naming three: \
         {surveys:?}"
    );
    assert!(
        named.iter().all(|folder| hidden.contains(folder)),
        "a survey named a folder other than those it couldn't list: {named:?}"
    );
}

#[test]
fn a_walk_kept_by_an_older_guard_without_its_installs_is_walked_once_more() {
    let (_home, roots) = roots();
    built(&checkout(&roots, "app", ".").join("target"));
    settle();
    let config = builds_under(&roots);
    let (mut marks, at) = (Marks::default(), now());
    offers_marking(&config, at, &mut marks);
    // As a guard from before the surveys spared folders saved it.
    let mut saved = serde_json::to_value(&marks).unwrap();
    for kept in saved["trees"].as_array_mut().unwrap() {
        kept.as_object_mut().unwrap().remove("installs");
    }
    let mut marks: Marks = serde_json::from_value(saved).unwrap();
    let spared: Vec<usize> = [1.0, 2.0]
        .into_iter()
        .map(|after| offers_marking(&config, at + after, &mut marks).1)
        .collect();
    assert_eq!(
        spared,
        [0, 1],
        "a folder kept without its installs wasn't walked once more and then spared"
    );
    // One dated ahead of now, as a clock set back leaves it, is walked.
    let (_, spared) = offers_marking(&config, at - 10.0, &mut marks);
    assert_eq!(spared, 0, "a walk dated after now was taken as kept");
}

#[cfg(target_os = "linux")]
#[test]
fn a_survey_that_walked_a_root_says_in_the_journal_what_it_spared() {
    let home = Home::new();
    let (config, _) = home.replaced_build("0%");
    settle();
    let mut guard = home.guard(config);
    guard.step(&tick(), &CALM).unwrap();
    let surveys: Vec<_> = home
        .journal()
        .into_iter()
        .filter(|line| line["event"] == "survey")
        .collect();
    assert_eq!(surveys.len(), 1, "the survey said nothing: {surveys:?}");
    assert_eq!(
        (&surveys[0]["walked"], &surveys[0]["spared"]),
        (&serde_json::json!(1), &serde_json::json!(0)),
        "a first survey of one root said other than one walk sparing none"
    );
    assert!(
        surveys[0].get("unread").is_none() && surveys[0].get("unread_first").is_none(),
        "a survey whose walks listed every folder said some went unread: {surveys:?}"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn a_daemon_s_survey_spares_a_folder_an_hour_and_no_longer_once_its_disk_is_nearly_full() {
    for (nearly_full, spared) in [(false, 1), (true, 0)] {
        let home = Home::new();
        let (mut config, _) = home.replaced_build("100%");
        if nearly_full {
            config.bands.nearly_full = disk_guard::units::Size::Percent(100.0);
        }
        settle();
        let mut guard = home.guard(config);
        let begun = crate::daemon::wall();
        guard.step(&tick(), &CALM).unwrap();
        // Two hours on, past any rest and the hour a walk stands for.
        guard
            .step(&crate::surveying::after(begun, 7200.0), &CALM)
            .unwrap();
        let surveys: Vec<_> = home
            .journal()
            .into_iter()
            .filter(|line| line["event"] == "survey")
            .map(|line| line["spared"].clone())
            .collect();
        assert_eq!(
            surveys,
            [serde_json::json!(0), serde_json::json!(spared)],
            "a disk{} nearly full had its second survey spare other than {spared} folder",
            if nearly_full { "" } else { " short of" }
        );
    }
}

/// A quest at work under `home` and the config surveying its scratch,
/// with `folder` in it holding a log, both last written `seconds` ago.
pub(crate) fn quest_at_work(home: &Path) -> (PathBuf, Config, impl Fn(PathBuf, f64) -> PathBuf) {
    let quests = dir(&home.join("quests"));
    file(
        &quests.join("QEST-20200101-ABCDEF/README.md"),
        "---\nid: QEST-20200101-ABCDEF\nstatus: active\nupdated: 2020-01-01\n---\n# At work\n",
    );
    let workspaces = dir(&home.join("workspaces"));
    let config = config(&format!(
        r#""workspaces": {{ "kind": "workspaces", "path": "{}", "quests": "{}" }}"#,
        workspaces.display(),
        quests.display()
    ));
    let aged = |folder: PathBuf, seconds: f64| {
        file(&dir(&folder).join("run.log"), "x");
        written_ago(&folder.join("run.log"), seconds);
        written_ago(&folder, seconds);
        folder
    };
    (dir(&workspaces.join("QEST-20200101-ABCDEF")), config, aged)
}

// On 9 December a laptop's guard, its disk filling, read 1.7 to 3.6 GB of
// quests' scratch at each of five surveys in three hours: 60,496 of the
// 79,693 entries in 315 quests' tmp/ were between six hours and a week
// unwritten, each dated four levels down every time, though a healthy or
// filling disk takes none under a week. On a disk no pass reaches past
// filling for, what a survey offered is offered as found until a week
// from its write: here its times are set back by hand, which only a
// reading shows. So is what lies beside tmp/. What it never offered is
// dated, and a link by itself, so a build's root still goes at a day.
#[test]
fn scratch_no_pass_reaching_its_disk_takes_is_offered_as_found_and_not_dated() {
    const HOUR: f64 = 3_600.0;
    let home = tempfile::tempdir().unwrap();
    let home = real(home.path());
    let (workspace, config, aged) = quest_at_work(&home);
    let lab = aged(workspace.join("tmp/lab"), 2.0 * DAY);
    let fresh = aged(workspace.join("tmp/fresh"), 3.0 * HOUR);
    let clone = aged(workspace.join("clone"), 2.0 * DAY);
    let root = workspace.join("tmp/result");
    std::os::unix::fs::symlink("/nix/store/0000-shell", &root).unwrap();
    written_ago(&root, 2.0 * DAY);
    // As a survey names a disk: its pool, on a Mac an APFS container.
    let device = disk_guard::pool::pool(&workspace).unwrap();
    let (calm, reached) = (BTreeSet::from([device]), BTreeSet::new());
    let began = now();
    let (found, kept) = offers_calm(&config, began, Sizes::default(), &calm);
    assert_eq!(
        found.len(),
        3,
        "a calm disk's first survey offered other than all two days unwritten: {found:?}"
    );
    assert_eq!(find(&found, &root).candidate.class, Class::QuestRoot);
    for folder in [&lab, &fresh, &clone] {
        aged(folder.clone(), 8.0 * DAY);
    }
    // What each was offered as: how long idle, and whether as an earlier
    // survey found it, to be read again before it goes.
    let offered = |found: &[Offer], path: &Path| {
        let offer = find(found, path);
        let week = offer.candidate.idle >= 7.0 * DAY;
        (week, offer.action.surveyed_write().is_some())
    };
    let (found, _) = offers_calm(&config, began + 4.0 * HOUR, kept, &calm);
    assert_eq!(
        [&lab, &fresh, &clone, &root].map(|path| offered(&found, path)),
        [(false, true), (true, false), (false, true), (false, false)],
        "four hours on, a calm disk's survey offered other than what it offered before as \
         found, beside tmp/ too, and dated what it hadn't and a link"
    );
    let (_, kept) = offers_calm(&config, began, Sizes::default(), &calm);
    aged(lab.clone(), 8.0 * DAY);
    let (found, _) = offers_calm(&config, began + HOUR, kept, &reached);
    assert_eq!(
        offered(&found, &lab),
        (true, false),
        "a pass reaching past filling was offered scratch as a calm survey found it"
    );
    let (_, kept) = offers_calm(&config, began, Sizes::default(), &calm);
    let (found, _) = offers_calm(&config, began + 5.0 * DAY + HOUR, kept, &calm);
    assert_eq!(
        offered(&found, &lab),
        (true, false),
        "a week from the write a survey found, scratch wasn't dated again"
    );
}
