//! What a look costs whatever the store's writer left in it: one
//! folder shut stops no look, every entry walked is counted whatever
//! it is named, the entries walked have a most across the quests,
//! only what was read is charged, and the log says what a look left
//! out.

use std::ffi::{OsStr, OsString};
use std::fs;
use std::os::unix::ffi::OsStrExt as _;
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::super::{Hyphae, MOST, Most, Read, index};
use super::{PATIENCE, names, parsed, write};

/// Lets nobody but its owner do `mode` allows with what is at `path`.
fn allow(path: &Path, mode: u32) {
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).expect("its mode set");
}

/// A name that is no text, the `at`th of them.
fn no_text(at: u8) -> OsString {
    OsStr::from_bytes(&[b'a', 0xff, b'0' + at]).to_owned()
}

/// Whether this test proves nothing here, for `why`, which it says
/// where a green would else read as proof.
fn proves_nothing(here: bool, why: &str) -> bool {
    if here {
        eprintln!("proved nothing: {why}");
    }
    here
}

/// The lines of the log that say how the store stands past a most.
fn stood() -> Vec<String> {
    crate::lines::said()
        .into_iter()
        .filter(|line| line.starts_with("mycelium: the store of hyphae holds"))
        .collect()
}

#[test]
fn a_documents_folder_that_cant_be_listed_is_passed_over_and_stops_no_look() {
    let root = rustix::process::geteuid().is_root();
    if proves_nothing(root, "root lists a folder whatever its mode says") {
        return;
    }
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = dir.path();
    write(store, "QEST-A/README.md", "# Alder\n");
    write(store, "QEST-A/plans/PLAN-1.md", "a plan");
    write(store, "QEST-A/research/RSCH-1.md", "a finding");
    write(store, "QEST-B/README.md", "# Birch\n");
    // Opened and never listed: one quest's folder, which whoever
    // writes the store may leave so.
    let shut = store.join("QEST-A/plans");
    allow(&shut, 0o444);
    let found = index(store, &mut Read::new(), &MOST);
    allow(&shut, 0o755);
    let records = parsed(found.expect("one folder shut stops no look"));
    assert_eq!(
        (
            names(&records["hypha:QEST-A"]),
            names(&records["hypha:QEST-B"])
        ),
        (vec!["README.md", "research/RSCH-1.md"], vec!["README.md"]),
        "the folder is passed over as one that isn't there, and the rest are indexed"
    );
}

#[test]
fn a_look_walks_no_more_entries_of_every_quests_folders_than_its_most_in_all() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = dir.path();
    for id in ["QEST-A", "QEST-B", "QEST-C"] {
        write(store, &format!("{id}/README.md"), "# A Quest\n");
        for at in 0..3 {
            write(store, &format!("{id}/plans/PLAN-{at}.md"), "a plan");
        }
    }
    let most = Most {
        walked_in_all: 5,
        ..MOST
    };
    let found = index(store, &mut Read::new(), &most).expect("the store is read");
    let unwalked = found.unwalked;
    let records = parsed(found);
    assert_eq!(
        (
            names(&records["hypha:QEST-A"]).len(),
            names(&records["hypha:QEST-B"]),
            names(&records["hypha:QEST-C"]),
            unwalked,
        ),
        (4, vec!["README.md"], vec!["README.md"], 2),
        "the first quests by id are walked, and those past the most name their own alone"
    );
    assert_eq!(
        (
            &records["hypha:QEST-A"]["more"],
            &records["hypha:QEST-B"]["more"],
            &records["hypha:QEST-C"]["more"],
        ),
        (&Value::Null, &json!(2), &json!(1)),
        "and each says its list was cut, as the entries the look had left for it, one at least"
    );
    let within = index(store, &mut Read::new(), &MOST).expect("the store is read");
    assert_eq!(within.unwalked, 0, "a store within it is walked whole");
    // Said in the log, once while it stays so.
    let hyphae = Hyphae::held_to(Some(store.to_owned()), most, PATIENCE);
    let began = Instant::now();
    assert_eq!(hyphae.ready(began), None, "a look");
    assert_eq!(
        hyphae.ready(began + Duration::from_secs(60)),
        None,
        "and one more"
    );
    let said = stood();
    assert!(
        said.len() == 1
            && said[0].contains(
                "holds 2 hyphae whose folders a look had no entries left to walk, past the 5 it \
                 walks"
            ),
        "the log says how many: {said:?}"
    );
}

#[test]
fn an_entry_named_in_no_text_counts_toward_what_a_look_walks() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = dir.path();
    write(store, "QEST-A/README.md", "# Alder\n");
    let plans = store.join("QEST-A/plans");
    fs::create_dir_all(&plans).expect("a folder");
    for at in 0..3 {
        let kept = fs::write(plans.join(no_text(at)), "named in no text").is_ok();
        if proves_nothing(!kept, "this file system keeps only names that are text") {
            return;
        }
        fs::write(store.join(no_text(at)), "named in no text").expect("written");
    }
    let within = |most: Most| index(store, &mut Read::new(), &most).expect("the store is read");
    let record = &parsed(within(Most { walked: 2, ..MOST }))["hypha:QEST-A"];
    assert_eq!(
        (names(record), &record["more"]),
        (vec!["README.md"], &json!(2)),
        "a quest's folders past the most walked, whatever their entries are named"
    );
    assert!(
        within(Most { seen: 3, ..MOST }).cut,
        "and the store's own entries past its most"
    );
    let whole = within(MOST);
    assert!(
        !whole.cut && parsed(whole).len() == 1,
        "none of them is a quest or a document"
    );
}

#[test]
fn a_readme_that_cant_be_opened_costs_a_look_nothing_of_what_it_reads() {
    let root = rustix::process::geteuid().is_root();
    if proves_nothing(root, "root opens a file whatever its mode says") {
        return;
    }
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = dir.path();
    write(store, "QEST-A/README.md", "# Alder\n");
    write(store, "QEST-B/README.md", "# Birch\n");
    let shut = store.join("QEST-A/README.md");
    allow(&shut, 0o000);
    // Bytes for one README: the first by id can't be opened, and
    // charged for it, the second would wait for a look that never
    // has any left.
    let most = Most { reads: 8, ..MOST };
    let found = index(store, &mut Read::new(), &most);
    allow(&shut, 0o644);
    let found = found.expect("the store is read");
    let unread = found.unread;
    let keys: Vec<String> = parsed(found).into_keys().collect();
    assert_eq!(
        (keys, unread),
        (vec!["hypha:QEST-B".to_owned()], 0),
        "the one that can be read is, at this look"
    );
}

#[test]
fn a_look_says_how_many_quests_it_left_unread_for_want_of_bytes() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = dir.path();
    for (id, title) in [
        ("QEST-A", "Alder"),
        ("QEST-B", "Birch"),
        ("QEST-C", "Cedar"),
    ] {
        write(store, &format!("{id}/README.md"), &format!("# {title}\n"));
    }
    let most = Most { reads: 8, ..MOST };
    let mut read = Read::new();
    let unread = |read: &mut Read| {
        let found = index(store, read, &most).expect("the store is read");
        (found.records.len(), found.unread)
    };
    assert_eq!(unread(&mut read), (1, 2), "two wait for a later look");
    assert_eq!(unread(&mut read), (2, 1));
    assert_eq!(unread(&mut read), (3, 0), "and none once each was read");
    let hyphae = Hyphae::held_to(Some(store.to_owned()), most, PATIENCE);
    assert_eq!(hyphae.ready(Instant::now()), None, "a look");
    let said = stood();
    assert!(
        said.len() == 1
            && said[0].contains(
                "holds 2 hyphae a look had no bytes left to read the README of, past the 8 it \
                 reads"
            ),
        "the log says how many are in no list yet: {said:?}"
    );
}

#[test]
fn a_store_past_what_a_look_holds_is_said_in_the_log_once_while_it_stays_so() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = dir.path();
    for id in ["QEST-A", "QEST-B", "QEST-C", "QEST-D"] {
        write(store, &format!("{id}/README.md"), "# A Quest\n");
    }
    // Three of its four entries are walked, each a quest, and two of
    // those held.
    let most = Most {
        held: 2,
        seen: 3,
        ..MOST
    };
    let hyphae = Hyphae::held_to(Some(store.to_owned()), most, PATIENCE);
    let began = Instant::now();
    assert_eq!(hyphae.ready(began), None, "a look");
    assert_eq!(hyphae.records().len(), 2, "held to its most");
    for later in [60, 120] {
        let asked = began + Duration::from_secs(later);
        assert_eq!(hyphae.ready(asked), None, "and one more");
    }
    let said = stood();
    assert_eq!(
        said,
        [
            "mycelium: the store of hyphae holds more entries than the 3 the node walks, so it \
          indexes those it reached, and holds 1 more hyphae than the 2 the node indexes, so \
          those last by id are in no list"
        ],
        "what it holds past each most, said once over three looks"
    );
}
