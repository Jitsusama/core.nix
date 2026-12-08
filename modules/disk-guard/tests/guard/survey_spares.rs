//! A survey going only into the folders straight under a root that changed
//! since a walk kept what they held, as the hourly marks do. On 8 December
//! 17 surveys of about 1,700 work trees read 170 GB, each walking every
//! tree again, while the marks between them spared all but those at work.

#[cfg(target_os = "linux")]
use crate::daemon::{CALM, Home, tick};
use crate::discover::{CARGO_TAG, checkout, dir, file};
use crate::survey::{BOOT, config, find, now, real, src};
use disk_guard::activity::Process;
use disk_guard::clock::Awake;
use disk_guard::config::Config;
use disk_guard::marks::{Marks, WALK_AGAIN_AFTER};
use disk_guard::replaced::Uses;
use disk_guard::sizes::{SETTLED, Sizes};
use disk_guard::survey::{LedgerNotes, Offer, Reads, World, survey};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// What says of a folder whether it is so: finished, or pinned.
type Says<'a> = &'a dyn Fn(&Path) -> bool;

/// As `surveyed_asking`, keeping its walks in `marks` and going on from
/// those kept there, as a daemon's surveys do, with how many folders
/// straight under a root its walks went no further into.
pub fn surveyed_marking(
    config: &Config,
    processes: &[Process],
    (finished, pinned): (Says, Says),
    (ran, uses): (&BTreeMap<String, f64>, &Uses),
    (at, sizes, awake, stop, only): (f64, Sizes, &Awake, &dyn Fn() -> bool, Option<&[PathBuf]>),
    marks: &mut Marks,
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
    let mut world = World {
        processes,
        me: std::process::id(),
        uid: unsafe { libc::geteuid() },
        home: None,
        boot: BOOT,
        awake,
        now: at,
        finished: &mut finished,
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
        only,
        marks,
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
    let none = BTreeMap::new();
    let (found, .., spared) = surveyed_marking(
        config,
        &[],
        (&|_| false, &|_| false),
        (&none, &Uses::default()),
        (at, Sizes::default(), &Awake::default(), &|| false, None),
        marks,
    );
    (found, spared)
}

/// Waits out the time a stamp must settle for, so a walk keeps one the
/// next can match.
fn settle() {
    std::thread::sleep(std::time::Duration::from_secs_f64(2.0 * SETTLED));
}

/// A cargo source and an installs source over the one root.
fn builds_under(roots: &Path) -> Config {
    config(&format!(
        r#""cargo": {{ "kind": "cargo", "roots": ["{0}"] }},
           "installs": {{ "kind": "installs", "roots": ["{0}"] }}"#,
        roots.display()
    ))
}

/// A root in a home of its own, both resolved.
fn roots() -> (tempfile::TempDir, PathBuf) {
    let home = tempfile::tempdir().unwrap();
    let roots = dir(&real(home.path()).join("src"));
    (home, roots)
}

/// A built target at `at`.
fn built(at: &Path) -> PathBuf {
    let target = dir(at);
    file(&target.join("CACHEDIR.TAG"), CARGO_TAG);
    file(
        &target.join("debug/deps/libapp-0123456789abcdef.rlib"),
        "rlib",
    );
    target
}

/// Whether anything is offered at `path` or under it.
fn offered_under(offers: &[Offer], path: &Path) -> bool {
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
        !offered_under(&again, &app) && !offered_under(&again, &elsewhere),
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
}
