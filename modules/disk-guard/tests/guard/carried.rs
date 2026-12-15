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

// A quest whose session a carry took to another machine keeps what a
// quest a live session works on keeps, for as long as the carry's mark
// stands in its scratch: either of the two files a carry leaves, named
// for the session or for the quest, in the folder of any machine, and
// however old. With no mark the quest gives up what a quest nobody
// works on does, which is the other half of the order a carry keeps: it
// marks before it lets its session go, so a session gone with no mark
// is one that ended. What a carry leaves beside its marks is none, nor
// is a mark's name on a link or a folder, or a file straight under the
// folder of handovers: held by those, any quest that once packed a
// handover kept its scratch for good.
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
        "home/s-5.going.part",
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
    ];
    written_ago(&quests[4].1.join("handover/home/s-4.going"), 60.0 * DAY);
    let machine = quests[8].1.join("handover/home");
    std::os::unix::fs::symlink(machine.join("real"), machine.join("s-7.going")).unwrap();
    dir(&quests[9].1.join("handover/home/s-8.going"));
    let found = offers(&home.source(), &[], &|_| false);
    let gave_up: Vec<_> = quests
        .iter()
        .map(|(id, _, left)| {
            let offered =
                |path: &&PathBuf| found.iter().any(|offer| offer.candidate.path == **path);
            (&id[14..], left.iter().filter(offered).count())
        })
        .collect();
    assert_eq!(
        gave_up,
        [
            ("GOINGA", 0),
            ("DONEAA", 0),
            ("BYQEST", 0),
            ("OTHERM", 0),
            ("OLDMRK", 0),
            ("NOMARK", 2),
            ("BESIDE", 2),
            ("ABOVEM", 2),
            ("LINKED", 2),
            ("FOLDER", 2)
        ],
        "of the script in tmp/ and the lab beside it, a quest a carry marked gave one \
         up, by either of its two files, by the quest's name, in another machine's \
         folder or sixty days old; or one with no mark kept one: with none at all, \
         with only what a carry leaves beside its marks, with a mark's name straight \
         under the folder of handovers, on a link or on a folder"
    );
}

// What can't be read holds, as a marker of a parked session does: the
// folder of handovers or a machine's in it that won't list, and a mark
// listed that can't be looked at, since each may be a carry's. A file
// by another name that can't be looked at holds nothing, and neither
// does a workspace with no folder of handovers, one whose handover is a
// file, or one whose machines' folders hold no mark.
#[test]
fn a_handover_that_cannot_be_read_holds_its_quest_and_one_with_no_mark_holds_none() {
    use std::os::unix::fs::PermissionsExt;
    let home = tempfile::tempdir().unwrap();
    let home = real(home.path());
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
    ];
    file(&folders[2].0.join("s-1.going"), "x");
    file(&folders[3].0.join("s-1.started"), "x");
    for (folder, mode) in &folders {
        shut(folder, *mode);
    }
    let held = ["closed", "machine", "unseen", "beside"].map(|name| holds(&home.join(name)));
    for (folder, _) in &folders {
        shut(folder, 0o755);
    }
    assert_eq!(
        held,
        [true, true, true, false],
        "a folder of handovers that couldn't be listed, a machine's in it that \
         couldn't, or a mark listed that couldn't be looked at didn't hold its quest; \
         or a file by another name that couldn't be looked at did"
    );
}

// A pass can come hours after its survey, and a carry meanwhile: what a
// survey offered of a quest nobody worked is asked of the carry's marks
// again just before it goes, and kept once one stands, while a quest
// with none gives up what it offered. A pass reads who uses what
// through a `/proc`, a stand-in here as in every test of one, so this
// runs on Linux alone.
#[cfg(target_os = "linux")]
#[test]
fn what_a_carry_marked_since_its_survey_is_kept_at_the_pass() {
    use disk_guard::pass::Outcome;
    let home = Home::new();
    let (carried, [_, lab]) = home.quest("QEST-20200101-SINCEA");
    let (_, [_, left]) = home.quest("QEST-20200101-NOCARY");
    let offers = offers(&home.source(), &[], &|_| false);
    file(&carried.join("handover/home/s-1.going"), "s-1\nelsewhere\n");
    let outcomes = crate::host::outcomes(&offers, [&lab, &left]);
    assert_eq!(
        (outcomes, lab.exists(), left.exists()),
        (
            [
                Outcome::Kept("a carry took a session of its quest elsewhere".to_owned()),
                Outcome::Reclaimed
            ],
            true,
            false
        ),
        "a lab offered before a carry marked its quest went at the pass, or wasn't \
         said kept for the carry; or one of a quest no carry marked stayed"
    );
}
