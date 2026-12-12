//! The tests of a fork whose header names, as its parent, a snapshot
//! taken for the fork itself: a file named `.fork-` and the fork's own
//! id, gone once the fork was made of it.

use super::tests::{HEADER, TURN, hours, own, turns, write_fork};
use super::*;

/// The path a fork named `id` gives for the snapshot taken for it, in
/// `project`. No file is ever there.
fn snapshot_for(project: &Path, id: &str) -> String {
    project
        .join(format!(".fork-{id}.jsonl"))
        .to_string_lossy()
        .into_owned()
}

/// A project folder under `dir` holding s1's log: one turn of a half.
fn with_parent(dir: &Path) -> PathBuf {
    let project = dir.join("project");
    std::fs::create_dir_all(&project).unwrap();
    let parent = project.join("2026_s1.jsonl");
    std::fs::write(parent, format!("{HEADER}\n{TURN}\n")).unwrap();
    project
}

/// How many marks say a session is owed its turns.
fn owed(history: &History) -> i64 {
    history
        .db
        .query_row(
            "SELECT COUNT(*) FROM meta WHERE key LIKE 'turns_owed%'",
            [],
            |row| row.get(0),
        )
        .unwrap()
}

/// What is held: the turns, what the hours hold, and the marks of
/// sessions owed their turns.
fn held(history: &History) -> (i64, f64, i64) {
    (turns(history), hours(history), owed(history))
}

// A fork of this machine's whose parent is a snapshot taken for it names
// no session, and no log is ever at that name. The snapshot was taken of
// a log on this machine, which was read as any is, so what the fork
// copied is counted there already and the fork counts its own alone.
#[test]
fn a_fork_of_a_snapshot_taken_for_it_counts_what_it_copied_once() {
    let dir = tempfile::tempdir().unwrap();
    let project = with_parent(dir.path());
    write_fork(&project, &snapshot_for(&project, "s2"), &[]);
    let history = History::memory();
    for _ in 0..3 {
        scan(&history, &own(dir.path()), Reading::default()).unwrap();
    }
    assert_eq!(
        held(&history),
        (2, 1.0, 0),
        "a fork of a snapshot taken for it doesn't hold 2 turns, a dollar in the hours \
         and no session owed: its parent's turn of a half was counted under it too, or \
         it waits on a parent that can't land"
    );
}

// As home's history stood on 12 December 2026: fourteen such forks read
// whole and waiting since 1 December, each counted for what it copied
// beside the session it was copied from. At the next pass what each
// copied leaves the turns and the hours, and it waits no more. It is
// read first as a brought log still is, which is as a spend-watch
// before this read it: whole, its parent awaited.
#[test]
fn a_fork_read_whole_while_it_waited_gives_back_what_it_copied() {
    let dir = tempfile::tempdir().unwrap();
    let project = with_parent(dir.path());
    write_fork(&project, &snapshot_for(&project, "s2"), &[]);
    let history = History::memory();
    let teal = "teal".to_owned();
    let brought: Vec<Found> = machine_logs(dir.path(), &[], Some(&teal)).collect();
    scan(&history, &brought, Reading::default()).unwrap();
    assert_eq!(
        held(&history),
        (3, 1.5, 2),
        "a fork read whole, waiting on its parent, isn't counted for what it copied"
    );
    for _ in 0..3 {
        scan(&history, &own(dir.path()), Reading::default()).unwrap();
    }
    assert_eq!(
        held(&history),
        (2, 1.0, 0),
        "a fork that waited on a snapshot taken for it doesn't hold 2 turns, a dollar in \
         the hours and no session owed once it is looked at again"
    );
}

// A brought fork's snapshot was taken on the machine it was brought
// from, and nothing says the log it was taken of was ever brought. What
// the fork copied may be the only count there is, so it waits as any
// brought copy does.
#[test]
fn a_brought_fork_of_a_snapshot_keeps_what_it_copied() {
    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("project");
    write_fork(&project, &snapshot_for(&project, "s2"), &[]);
    let history = History::memory();
    let teal = "teal".to_owned();
    for _ in 0..3 {
        let brought: Vec<Found> = machine_logs(dir.path(), &[], Some(&teal)).collect();
        scan(&history, &brought, Reading::default()).unwrap();
    }
    assert_eq!(
        held(&history),
        (2, 1.0, 2),
        "a brought fork of a snapshot doesn't hold both its turns, a dollar in the hours \
         and its session owed them"
    );
}

/// A folder no machine these cases run on has: where another machine
/// took a snapshot.
const ELSEWHERE: &str = "/home/elsewhere/sessions/project";

/// What is held once this machine's own logs under `mine`, and after
/// them teal's brought ones under `teal` where any are given, were each
/// read three times over.
fn held_once_read(history: &History, mine: &Path, teal: Option<&Path>) -> (i64, f64, i64) {
    for _ in 0..3 {
        scan(history, &own(mine), Reading::default()).unwrap();
        if let Some(teal) = teal {
            scan(history, &brought_from_teal(teal), Reading::default()).unwrap();
        }
    }
    held(history)
}

// A fork carried in from another machine lies among this machine's own
// logs, and its header still names the snapshot where that machine took
// it. The log it was taken of was never read here, so what the fork
// copied may be the only count there is, and it waits as any copy does.
#[test]
fn a_fork_whose_snapshot_was_taken_elsewhere_keeps_what_it_copied() {
    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("project");
    write_fork(&project, &snapshot_for(Path::new(ELSEWHERE), "s2"), &[]);
    assert_eq!(
        held_once_read(&History::memory(), dir.path(), None),
        (2, 1.0, 2),
        "a fork of this machine's whose snapshot was taken in a folder this machine \
         doesn't have doesn't hold both its turns, a dollar in the hours and its \
         session owed them: what it copied, counted nowhere else, was dropped"
    );
}

// A fork's log is filed by where the fork started, and its snapshot was
// taken beside the log it was taken of, so the two may lie in different
// folders of one machine. It was made here all the same.
#[test]
fn a_fork_filed_in_another_folder_than_its_snapshot_counts_what_it_copied_once() {
    let dir = tempfile::tempdir().unwrap();
    let project = with_parent(dir.path());
    let started = dir.path().join("started-in-another");
    write_fork(&started, &snapshot_for(&project, "s2"), &[]);
    assert_eq!(
        held_once_read(&History::memory(), dir.path(), None),
        (2, 1.0, 0),
        "a fork made here, filed in another folder than the one its snapshot was taken \
         in, doesn't hold 2 turns, a dollar in the hours and no session owed: it was \
         read as carried in, and what it copied counted twice"
    );
}

// Whoever makes a fork writes its snapshot's folder resolved, and this
// machine may find its logs through a link, so the two paths may share
// no letters. The folder is looked for as written, never held against
// the path the log was found by.
#[test]
fn a_fork_found_through_a_link_counts_what_it_copied_once() {
    let dir = tempfile::tempdir().unwrap();
    let mine = dir.path().join("mine");
    let project = with_parent(&mine).canonicalize().unwrap();
    write_fork(&project, &snapshot_for(&project, "s2"), &[]);
    let linked = dir.path().join("linked");
    std::os::unix::fs::symlink(&mine, &linked).unwrap();
    assert_eq!(
        held_once_read(&History::memory(), &linked, None),
        (2, 1.0, 0),
        "a fork made here, its logs found through a link, doesn't hold 2 turns, a dollar \
         in the hours and no session owed: it was read as carried in, and what it \
         copied counted twice"
    );
}

/// This machine's own logs, in the first folder given back, and teal's
/// brought ones, in the second, both under `dir` and each holding s2's
/// log: a fork of a snapshot taken for it in `taken_in`, or where none
/// is given in this machine's own project folder, which holds s1's log.
fn fork_here_and_brought(dir: &Path, taken_in: Option<&Path>) -> (PathBuf, PathBuf) {
    let (mine, teal) = (dir.join("mine"), dir.join("teal"));
    let project = with_parent(&mine);
    let snapshot = snapshot_for(taken_in.unwrap_or(&project), "s2");
    write_fork(&project, &snapshot, &[]);
    write_fork(&teal.join("project"), &snapshot, &[]);
    (mine, teal)
}

/// Teal's brought logs, found afresh.
fn brought_from_teal(teal: &Path) -> Vec<Found> {
    let name = "teal".to_owned();
    machine_logs(teal, &[], Some(&name)).collect()
}

// A fork made here may be brought back from a machine it went on at. The
// brought log is the same session's, which this machine has its own log
// of, and its snapshot was taken in a folder here, so what it copied is
// counted here already and the brought log counts none of it again.
#[test]
fn a_brought_log_of_a_fork_made_here_counts_what_it_copied_once() {
    let dir = tempfile::tempdir().unwrap();
    let (mine, teal) = fork_here_and_brought(dir.path(), None);
    assert_eq!(
        held_once_read(&History::memory(), &mine, Some(&teal)),
        (2, 1.0, 0),
        "a fork made here and brought back doesn't hold 2 turns, a dollar in the hours \
         and no session owed: the brought log counted what it copied again, or waits on \
         a parent that can't land"
    );
}

// The brought log may be read before this machine's own. It waits, read
// whole, until the own log is read, and then gives back what it copied.
#[test]
fn a_brought_log_read_before_the_fork_s_own_gives_back_what_it_copied() {
    let dir = tempfile::tempdir().unwrap();
    let (mine, teal) = fork_here_and_brought(dir.path(), None);
    let history = History::memory();
    scan(&history, &brought_from_teal(&teal), Reading::default()).unwrap();
    assert_eq!(
        held(&history),
        (2, 1.0, 2),
        "a brought fork read before this machine's own log of it doesn't wait, read whole"
    );
    assert_eq!(
        held_once_read(&history, &mine, Some(&teal)),
        (2, 1.0, 0),
        "a brought fork that waited doesn't hold 2 turns, a dollar in the hours and no \
         session owed once this machine's own log of it was read"
    );
}

// A fork carried in, which this machine now has its own log of, may be
// brought from the machine that made it too. Neither log's snapshot was
// taken here, so both wait, and the session keeps what it copied: that
// this machine has a log of the session doesn't make the fork its own.
// The brought log is read first, so it is looked at again once this
// machine has its own, which is when it would give back what it copied.
#[test]
fn a_brought_log_of_a_fork_carried_in_keeps_what_it_copied() {
    let dir = tempfile::tempdir().unwrap();
    let (mine, teal) = fork_here_and_brought(dir.path(), Some(Path::new(ELSEWHERE)));
    let history = History::memory();
    scan(&history, &brought_from_teal(&teal), Reading::default()).unwrap();
    assert_eq!(
        held_once_read(&history, &mine, Some(&teal)),
        (3, 1.5, 2),
        "a fork carried in and brought too doesn't hold s1's turn and both its own, a \
         dollar and a half in the hours and its session owed them: the brought log \
         took what it copied for counted here"
    );
}

// A header that says no id of its own has no snapshot named for it,
// whatever the parent it names is called and wherever that lies.
#[test]
fn a_header_without_an_id_names_no_snapshot_taken_for_it() {
    let dir = tempfile::tempdir().unwrap();
    let header = serde_json::json!({
        "type": "session", "parentSession": dir.path().join(".fork-.jsonl"),
    });
    assert!(
        !crate::logs::copies::taken_here(&header),
        "a header with no id of its own was taken as a fork of a snapshot taken for it"
    );
}

// Only a snapshot named for the fork itself is taken as one: a parent
// named for another fork's is a log that isn't here, waited on as any.
#[test]
fn a_fork_naming_another_fork_s_snapshot_waits_on_it() {
    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("project");
    write_fork(&project, &snapshot_for(&project, "s9"), &[]);
    let history = History::memory();
    for _ in 0..3 {
        scan(&history, &own(dir.path()), Reading::default()).unwrap();
    }
    assert_eq!(
        held(&history),
        (2, 1.0, 2),
        "a fork naming another fork's snapshot doesn't hold both its turns, a dollar in \
         the hours and its session owed them"
    );
}
