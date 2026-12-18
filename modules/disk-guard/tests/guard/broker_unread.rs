//! What a daemon keeps while a broker's records don't read whole:
//! every tree's build, since a record unread may name any tree and
//! a holder that runs. Linux only, as the daemon's cases are.

use crate::daemon::{CALM, Home, held_tree, owned_trees, tick, tick_at};
use std::fs;
use std::path::Path;

/// Set where the case runs again as a process of its own, whose
/// words the case reads.
const SAYING: &str = "DISK_GUARD_TEST_BROKER_UNREAD_SAID";

/// Whether the build of a tree a finished hypha lists, which a
/// broker's record names a running holder of, outlasts a guard's
/// first two steps with the broker's records as `records` leaves
/// them.
fn outlasts(records: impl Fn(&Path)) -> bool {
    let home = Home::new();
    let built = held_tree(&home, 400);
    let readme = home.root.join("quests/ABC123/README.md");
    let listing = format!(
        "---\nstatus: concluded\ntrees:\n  - path: {}/trees/app\n---\n",
        home.root.display()
    );
    fs::create_dir_all(readme.parent().unwrap()).unwrap();
    fs::write(&readme, listing).unwrap();
    records(&home.root.join("cut"));
    let mut guard = home.guard(owned_trees(&home));
    guard.step(&tick(), &CALM).unwrap();
    guard.step(&tick_at(3661.0), &CALM).unwrap();
    built.exists()
}

// A tree a finished hypha lists is spent, and one a broker's record
// names a running holder of is held whatever its hypha says. Records
// that don't read whole named no tree, so the tree its holder still
// ran in was held by nobody and lost its build to the hypha's
// listing. A record unread may name any tree, so while they don't
// read no tree's build is finished, and the log says why by their
// folder, once.
#[test]
fn a_finished_hyphas_tree_keeps_its_build_while_the_brokers_records_wont_read() {
    if std::env::var_os(SAYING).is_some() {
        let gone = |records: &Path| fs::remove_dir_all(records).unwrap();
        let no_folder = |records: &Path| {
            gone(records);
            fs::write(records, "a file\n").unwrap();
        };
        assert_eq!(
            [outlasts(|_| ()), outlasts(gone), outlasts(no_folder)],
            [true, false, true],
            "a finished hypha's tree lost its build with its holder's record read, \
             or kept it with no record of a holder, or lost it with records that \
             are there and won't list"
        );
        return;
    }
    let case = "broker_unread::\
                a_finished_hyphas_tree_keeps_its_build_while_the_brokers_records_wont_read";
    let said = crate::said_in(case, SAYING, "1");
    let warned = format!(
        "{}disk-guard: what says which sessions go on won't read (",
        disk_guard::WARNING_LEVEL
    );
    let of_records: Vec<_> = said
        .lines()
        .filter(|line| line.starts_with(&warned))
        .collect();
    assert!(
        matches!(of_records.as_slice(), [line] if line.contains("/cut\": Not a directory")),
        "three guards, one of them with records that won't list, didn't warn once of \
         records unread, by their folder and why: {said}"
    );
}
