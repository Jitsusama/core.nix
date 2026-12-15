//! What a quest whose session a carry took to another machine still
//! holds on the machine it left, by the mark the carry left in its
//! scratch. On 15 December a laptop's guard took six entries a quest had
//! left beside its `tmp/`, three minutes after its session was carried
//! off, since a carried session leaves no process, record or roster.

use crate::discover::{dir, file};
use crate::parked::{going, left_lately};
use crate::survey::{DAY, config, offers, real, written_ago};
use disk_guard::carried::holds;
use disk_guard::config::Config;
use std::fs;
use std::path::{Path, PathBuf};

/// A home holding quests and their workspaces, and a folder of sessions'
/// records that holds none, so no quest is worked by a session here.
struct Home {
    _root: tempfile::TempDir,
    home: PathBuf,
}

impl Home {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let home = real(root.path());
        for folder in ["quests", "workspaces", "sessions"] {
            dir(&home.join(folder));
        }
        Home { _root: root, home }
    }

    /// The workspace of the quest `id`, at work, with what it left
    /// lately: a script in its `tmp/` and a lab beside it.
    fn quest(&self, id: &str) -> (PathBuf, [PathBuf; 2]) {
        going(&self.home.join("quests"), id);
        let workspace = dir(&self.home.join("workspaces").join(id));
        let left = left_lately(&workspace);
        (workspace, left)
    }

    fn source(&self) -> Config {
        let home = self.home.display();
        config(&format!(
            r#""workspaces": {{ "kind": "workspaces", "path": "{home}/workspaces",
                "quests": "{home}/quests", "sessions": "{home}/sessions" }}"#
        ))
    }
}

// A quest whose session a carry took to another machine keeps what it
// left beside its `tmp/`, for as long as the carry's mark stands in its
// scratch: either of the two files a carry leaves, named for the
// session or for the quest, in the folder of any machine, and however
// old. Its `tmp/` it gives up as a quest nobody works on does: held as
// a live quest's, the build roots in it never went, and each survey
// read its old entries whole, for as long as a mark stood. With no mark
// the quest gives up both, which is the other half of the order a
// carry keeps: its session marks before it ends, so a session gone
// with no mark is one that ended. What a carry leaves beside its marks
// is none, the word of a carry refused or failed among them, nor is an
// ending with no name before it, a mark's name on a link or a folder,
// a file straight under the folder of handovers, or a mark reached
// through a link where that folder or a machine's goes: held by those,
// any quest that once packed a handover, or whose session pointed a
// link at another's, kept its scratch for good.
#[test]
fn a_quest_a_carry_marked_keeps_what_it_left_and_one_with_no_mark_gives_it_up() {
    let home = Home::new();
    let marked = |id: &str, marks: &[&str]| {
        let (workspace, left) = home.quest(id);
        for mark in marks {
            file(&workspace.join("handover").join(mark), "s-1\nelsewhere\n");
        }
        (id.to_owned(), workspace, left)
    };
    let beside = [
        "home/s-5.started",
        "home/.s-5.carry-held",
        "home/.s-5.going.part",
        "home/s-5.carry-failed.json",
        "home/s-5.refused.json",
        "home/.going",
        "home/.done.json",
    ];
    let quests = [
        marked("QEST-20200101-GOINGA", &["home/s-1.going"]),
        marked("QEST-20200101-DONEAA", &["home/s-2.done.json"]),
        marked("QEST-20200101-BYQEST", &["home/QEST-20200101-BYQEST.going"]),
        marked(
            "QEST-20200101-OTHERM",
            &["home/s-3.started", "other/s-3.going"],
        ),
        marked("QEST-20200101-OLDMRK", &["home/s-4.going"]),
        marked("QEST-20200101-NOMARK", &[]),
        marked("QEST-20200101-BESIDE", &beside),
        marked("QEST-20200101-ABOVEM", &["s-6.going"]),
        marked("QEST-20200101-LINKED", &["home/real"]),
        marked("QEST-20200101-FOLDER", &[]),
        marked("QEST-20200101-LNKMCH", &[]),
        marked("QEST-20200101-LNKHND", &[]),
    ];
    written_ago(&quests[4].1.join("handover/home/s-4.going"), 60.0 * DAY);
    let machine = quests[8].1.join("handover/home");
    std::os::unix::fs::symlink(machine.join("real"), machine.join("s-7.going")).unwrap();
    dir(&quests[9].1.join("handover/home/s-8.going"));
    let elsewhere = home.home.join("elsewhere");
    file(&elsewhere.join("home/s-9.going"), "s-9\nelsewhere\n");
    let by_link = |from: PathBuf, to: &Path| std::os::unix::fs::symlink(to, from).unwrap();
    by_link(
        dir(&quests[10].1.join("handover")).join("home"),
        &elsewhere.join("home"),
    );
    by_link(quests[11].1.join("handover"), &elsewhere);
    let found = offers(&home.source(), &[], &|_| false);
    let gave_up: Vec<_> = quests
        .iter()
        .map(|(id, _, left)| {
            let offered = |path: &PathBuf| found.iter().any(|offer| offer.candidate.path == *path);
            let gave: Vec<_> = ["its script", "its lab"]
                .into_iter()
                .zip(left)
                .filter_map(|(what, path)| offered(path).then_some(what))
                .collect();
            (&id[14..], gave.join(" and "))
        })
        .collect();
    let (held, gave) = ("its script".to_owned(), "its script and its lab".to_owned());
    assert_eq!(
        gave_up,
        [
            ("GOINGA", held.clone()),
            ("DONEAA", held.clone()),
            ("BYQEST", held.clone()),
            ("OTHERM", held.clone()),
            ("OLDMRK", held),
            ("NOMARK", gave.clone()),
            ("BESIDE", gave.clone()),
            ("ABOVEM", gave.clone()),
            ("LINKED", gave.clone()),
            ("FOLDER", gave.clone()),
            ("LNKMCH", gave.clone()),
            ("LNKHND", gave)
        ],
        "of the script in tmp/ and the lab beside it, a quest a carry marked gave up \
         its lab or kept its script, by either of its two files, by the quest's name, \
         in another machine's folder or sixty days old; or one with no mark kept \
         either: with none at all, with only what a carry leaves beside its marks, \
         with a mark's name straight under the folder of handovers, on a link or on \
         a folder, or with a mark reached through a link at a machine's folder or at \
         the folder of handovers"
    );
}

// What can't be read holds, as a marker of a parked session does: the
// folder of handovers or a machine's in it that won't list or can't be
// looked at, and a mark listed that can't be, since each may be a
// carry's. A file
// by another name that can't be looked at holds nothing, and neither
// does a workspace with no folder of handovers, one whose handover is a
// file, or one whose machines' folders hold no mark.
#[test]
fn a_handover_that_cannot_be_read_holds_its_quest_and_one_with_no_mark_holds_none() {
    use std::os::unix::fs::PermissionsExt;
    let kept = tempfile::tempdir().unwrap();
    let home = real(kept.path());
    let workspace = |name: &str| dir(&home.join(name));
    let (absent, plain, empty) = (workspace("absent"), workspace("plain"), workspace("empty"));
    file(&plain.join("handover"), "x");
    file(&empty.join("handover/home/s-1.started"), "x");
    assert_eq!(
        [&absent, &plain, &empty, &home.join("gone")].map(|workspace| holds(workspace)),
        [false; 4],
        "a workspace with no folder of handovers, with a file by that name, with a \
         machine's folder holding no mark, or not there at all, was held as carried"
    );
    // Root reads whatever the mode says, so this shows nothing as root.
    if unsafe { libc::geteuid() } == 0 {
        return;
    }
    let shut = |path: &Path, mode: u32| {
        fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
    };
    let folders = [
        (dir(&workspace("closed").join("handover")), 0o000),
        (dir(&workspace("machine").join("handover/home")), 0o000),
        (dir(&workspace("unseen").join("handover/home")), 0o444),
        (dir(&workspace("beside").join("handover/home")), 0o444),
        (workspace("shut"), 0o000),
    ];
    file(&folders[2].0.join("s-1.going"), "x");
    file(&folders[3].0.join("s-1.started"), "x");
    for (folder, mode) in &folders {
        shut(folder, *mode);
    }
    let held =
        ["closed", "machine", "unseen", "beside", "shut"].map(|name| holds(&home.join(name)));
    for (folder, _) in &folders {
        shut(folder, 0o755);
    }
    assert_eq!(
        held,
        [true, true, true, false, true],
        "a folder of handovers that couldn't be listed, a machine's in it that \
         couldn't, or a mark listed that couldn't be looked at didn't hold its quest; \
         or a file by another name that couldn't be looked at did; or a folder of \
         handovers that couldn't be looked at, in a workspace shut to all, held none"
    );
}

// A pass can come hours after its survey, and a carry meanwhile: what a
// survey offered beside the `tmp/` of a quest nobody worked is asked of
// the carry's marks again just before it goes, and kept once one
// stands, while what it offered in that `tmp/` goes, as does what a
// quest with no mark offered. A pass reads who uses what through a
// `/proc`, a stand-in here as in every test of one, so this runs on
// Linux alone.
#[cfg(target_os = "linux")]
#[test]
fn what_a_carry_marked_since_its_survey_is_kept_at_the_pass() {
    use disk_guard::pass::Outcome;
    let home = Home::new();
    let (carried, [script, lab]) = home.quest("QEST-20200101-SINCEA");
    let (_, [_, left]) = home.quest("QEST-20200101-NOCARY");
    let offers = offers(&home.source(), &[], &|_| false);
    file(&carried.join("handover/home/s-1.going"), "s-1\nelsewhere\n");
    let outcomes = crate::host::outcomes(&offers, [&lab, &script, &left]);
    let why = "a carry took a session of its quest elsewhere, or its handover can't be read";
    assert_eq!(
        (outcomes, [&lab, &script, &left].map(|path| path.exists())),
        (
            [
                Outcome::Kept(why.to_owned()),
                Outcome::Reclaimed,
                Outcome::Reclaimed
            ],
            [true, false, false]
        ),
        "a lab offered before a carry marked its quest went at the pass, or wasn't \
         said kept for the carry; or the script in that quest's tmp/ stayed; or a \
         lab of a quest no carry marked did"
    );
}
