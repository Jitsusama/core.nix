//! What stands in a roster's, a session's record's or a broker's
//! record's place that the harness never left there, and a folder
//! that lies past a link to one that is gone: each is there and says
//! nothing, so what did read rules nothing out, and none is waited on
//! or read through.

use crate::roster_unread::laid;
use disk_guard::parks::Parks;
use disk_guard::snapshots::Boot;
use disk_guard::workspaces::{
    Quests, held_trees, holds, names_a_quest, session_trees, standing, worked_on,
};
use rustix::fs::{CWD, Mode, mkfifoat};
use std::collections::HashSet;
use std::fs;
use std::os::unix::net::UnixListener;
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
    let worked = worked_on(sessions, rests, &[], &BOOT);
    let lived = session_trees(&read, Some(sessions), rests, "boot", |_, _| false);
    let held = held_trees(records, rests, |_, _| false).map(|mut held| {
        held.sort();
        held
    });
    (worked, lived.unlisted, held)
}

const BOOT: Boot = Boot {
    wall: 0.0,
    ticks: 100.0,
};

fn why(folder: &Path, fault: &str) -> String {
    format!("{}: {fault}", disk_guard::quoted(folder))
}

// The guard opened a roster, a session's record and a broker's
// record through a link and waited on a pipe, and read each to its
// end: whoever may write those folders could stop the guard at that
// step, with nothing in its log, by a pipe left there. Each is
// opened once, through no link and waited on by nobody, and read no
// further than a roster goes; what a link leads to, a pipe or a
// socket would say or a file past that holds nobody can say, so the
// folder reads short, by the entry's name: a link to nothing too,
// and under any name where the folder is read by every name. A
// folder left there holds nothing, as before.
#[test]
fn a_link_a_pipe_and_a_file_too_long_in_a_rosters_or_a_records_place_are_read_by_nobody() {
    type Lay = fn(&Path);
    let link: Lay = |at| {
        let elsewhere = at.parent().unwrap().with_file_name("elsewhere.json");
        fs::write(&elsewhere, r#"{"sessions":[],"path":"/r/linked"}"#).unwrap();
        std::os::unix::fs::symlink(elsewhere, at).unwrap();
    };
    let dangling: Lay = |at| std::os::unix::fs::symlink(at.with_file_name("nothing"), at).unwrap();
    let pipe: Lay = |at| mkfifoat(CWD, at, Mode::RUSR | Mode::WUSR).unwrap();
    let socket: Lay = |at| drop(UnixListener::bind(at).unwrap());
    let long: Lay = |at| fs::write(at, vec![b' '; (4 << 20) + 1]).unwrap();
    let all = |tree: &[&str]| tree.iter().map(PathBuf::from).collect::<Vec<_>>();
    let refused = "is a link, which nobody reads through";
    let unread = "is unread: No such device or address (os error 6)";
    for (name, lay, fault) in [
        ("linked.json", link, refused),
        ("dangling.json", dangling, refused),
        ("latest", link, refused),
        ("piped.json", pipe, "is no file"),
        ("socket.json", socket, unread),
        ("long.json", long, "is more than 4194304 bytes"),
    ] {
        let fault = format!("its \"{name}\" {fault}");
        for short in ["rosters", "sessions", "cut"] {
            let root = tempfile::tempdir().unwrap();
            laid(root.path());
            let at = |name: &str| root.path().join(name);
            let (sessions, rosters, records) = (at("sessions"), at("rosters"), at("cut"));
            lay(&at(short).join(name));
            let told = found(root.path(), [&sessions, &rosters, &records]);
            let worked = Some(HashSet::from(["ABC123".to_owned()]));
            let hosted = Ok(all(&["/r/hosted"]));
            let wanted = match short {
                // A roster goes by the name a host writes, so another
                // name is nobody's roster.
                "rosters" if name == "latest" => (worked, None, hosted),
                "rosters" => {
                    let both = Ok(all(&["/r/ended", "/r/hosted"]));
                    (None, Some(why(&rosters, &fault)), both)
                }
                "sessions" => (None, Some(why(&sessions, &fault)), hosted),
                _ => (worked, None, Err(why(&records, &fault))),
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
// there as the link is, and won't list, for the guard and for an
// account's reader of the same folders alike. A folder under one
// that is there, or under none, is no folder still.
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
        // With no rosters to ask, the sessions alone say who works.
        let alone = worked_on(&sessions, (None, &Parks::default()), &[], &BOOT);
        let told = found(root.path(), [&sessions, &rosters, &records]);
        let parks = Parks::default();
        let account = holds(&records, (Some(&rosters), &parks), |_, _| false).unread;
        let hyphae = standing(&at(state).join("quests"), false).unlisted;
        let hyphae = hyphae.map(|unlisted| unlisted.why);
        (
            (made, alone),
            told,
            (account, hyphae),
            [sessions, rosters, records],
        )
    };
    let (made, told, account, [sessions, rosters, records]) = under("a-link/state");
    assert_eq!(
        (made, told),
        (
            (true, None),
            (
                None,
                Some(why(&sessions, missing)),
                Err(why(&records, missing))
            )
        ),
        "past a link to a folder gone, the sessions, rosters and records read as no \
         folder, or weren't said short by the folder"
    );
    assert_eq!(
        account,
        (
            vec![why(&rosters, missing), why(&records, missing)],
            Some(why(&at("a-link/state/quests"), missing))
        ),
        "past a link to a folder gone, an account read the rosters, the records or \
         the hyphae as no folder"
    );
    for state in ["absent/state", "unnamed/state"] {
        let (made, told, account, _) = under(state);
        assert_eq!(
            (made, told, account),
            (
                (false, Some(HashSet::new())),
                (Some(HashSet::new()), None, Ok(Vec::new())),
                (Vec::new(), None)
            ),
            "under {state}, which holds no such folder, one was taken as there"
        );
    }
}
