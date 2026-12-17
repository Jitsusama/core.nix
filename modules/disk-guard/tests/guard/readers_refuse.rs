//! What stands in a roster's or a record's place that the harness
//! never left there, and a folder that lies past a link to one that
//! is gone: each is there and says nothing, so what did read rules
//! nothing out, and none is waited on or read through.

use crate::roster_unread::laid;
use disk_guard::parks::Parks;
use disk_guard::snapshots::Boot;
use disk_guard::workspaces::{Quests, held_trees, names_a_quest, session_trees, worked_on};
use rustix::fs::{CWD, Mode, mkfifoat};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

/// The hyphae worked on, why the sessions aren't told whole and the
/// trees held, as the sessions, rosters and records under `root`
/// that `folders` names say them.
type Found = (
    Option<HashSet<String>>,
    Option<String>,
    Result<Vec<PathBuf>, String>,
);

fn found(root: &Path, [sessions, rosters, records]: [&Path; 3]) -> Found {
    let (read, parks) = (Quests::read(&root.join("quests"), true), Parks::default());
    let rests = (Some(rosters), &parks);
    let boot = Boot {
        wall: 0.0,
        ticks: 100.0,
    };
    let worked = worked_on(sessions, rests, &[], &boot);
    let lived = session_trees(&read, Some(sessions), rests, "boot", |_, _| false);
    let held = held_trees(records, rests, |_, _| false).map(|mut held| {
        held.sort();
        held
    });
    (worked, lived.unlisted, held)
}

fn why(folder: &Path, fault: &str) -> String {
    format!("{}: {fault}", disk_guard::quoted(folder))
}

// The guard opened a roster and a broker's record through a link and
// waited on a pipe, and read either to its end: whoever may write
// those folders could stop the guard at that step, with nothing in
// its log, by a pipe left there. Each is opened once, through no link
// and waited on by nobody, and read no further than a roster goes;
// what a link leads to, a pipe would say or a file past that holds
// nobody can say, so the folder reads short, by the entry's name. A
// folder left there holds nothing, as before.
#[test]
fn a_link_a_pipe_and_a_file_too_long_in_a_rosters_or_a_records_place_are_read_by_nobody() {
    type Lay = fn(&Path);
    let link: Lay = |at| {
        let elsewhere = at.parent().unwrap().with_file_name("elsewhere.json");
        fs::write(&elsewhere, r#"{"sessions":[],"path":"/r/linked"}"#).unwrap();
        std::os::unix::fs::symlink(elsewhere, at).unwrap();
    };
    let pipe: Lay = |at| mkfifoat(CWD, at, Mode::RUSR | Mode::WUSR).unwrap();
    let long: Lay = |at| fs::write(at, vec![b' '; (4 << 20) + 1]).unwrap();
    let all = |tree: &[&str]| tree.iter().map(PathBuf::from).collect::<Vec<_>>();
    for (name, lay, fault) in [
        ("linked.json", link, "is a link, which nobody reads through"),
        ("piped.json", pipe, "is no file"),
        ("long.json", long, "is more than 4194304 bytes"),
    ] {
        let fault = format!("its \"{name}\" {fault}");
        for short in ["rosters", "cut"] {
            let root = tempfile::tempdir().unwrap();
            laid(root.path());
            let at = |name: &str| root.path().join(name);
            let (sessions, rosters, records) = (at("sessions"), at("rosters"), at("cut"));
            lay(&at(short).join(name));
            let told = found(root.path(), [&sessions, &rosters, &records]);
            let whole = Some(HashSet::from(["ABC123".to_owned()]));
            let wanted = if short == "rosters" {
                let both = Ok(all(&["/r/ended", "/r/hosted"]));
                (None, Some(why(&rosters, &fault)), both)
            } else {
                (whole, None, Err(why(&records, &fault)))
            };
            assert_eq!(
                told, wanted,
                "with {name} among the {short}, they read whole or weren't said short \
                 by its name"
            );
        }
    }
}

// A state folder that is a link to a volume not mounted leaves every
// folder under it past a link to one that is gone. Read as no
// folder, each said no session lives, no host holds one and no
// broker cut a tree, so every hypha's builds were nobody's. It is
// there as the link is, and won't list. A folder under one that is
// there, or under none, is no folder still.
#[test]
fn folders_past_a_link_to_one_that_is_gone_are_there_and_say_nothing() {
    let root = tempfile::tempdir().unwrap();
    laid(root.path());
    let at = |name: &str| root.path().join(name);
    let missing = "No such file or directory (os error 2)";
    let under = |state: &str| {
        let [sessions, rosters, records] =
            ["sessions", "rosters", "cut"].map(|folder| at(state).join(folder));
        let made = names_a_quest(Some(&sessions), None);
        let told = found(root.path(), [&sessions, &rosters, &records]);
        (made, told, [sessions, rosters, records])
    };
    let (made, told, [sessions, _, records]) = under("a-link/state");
    assert_eq!(
        (made, told),
        (
            true,
            (
                None,
                Some(why(&sessions, missing)),
                Err(why(&records, missing))
            )
        ),
        "past a link to a folder gone, the sessions, rosters and records read as no \
         folder, or weren't said short by the folder"
    );
    for state in ["absent/state", "unnamed/state"] {
        let (made, told, _) = under(state);
        assert_eq!(
            (made, told),
            (false, (Some(HashSet::new()), None, Ok(Vec::new()))),
            "under {state}, which holds no such folder, one was taken as there"
        );
    }
}
