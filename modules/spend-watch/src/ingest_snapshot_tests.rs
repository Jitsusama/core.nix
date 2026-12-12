//! The tests of a fork whose header names, as its parent, a snapshot
//! taken for the fork itself: a file named `.fork-` and the fork's own
//! id, gone once the fork was made of it. What counts the fork's copies
//! is asked of the history, never of the disk.

use super::tests::{HEADER, TURN, hours, own, turn_at, turns, write_fork};

#[path = "ingest_forks_tests.rs"]
mod forks_tests;
use super::*;

/// The path a fork named `id` gives for the snapshot taken for it, in
/// `project`. No file is ever there.
pub(super) fn snapshot_for(project: &Path, id: &str) -> String {
    project
        .join(format!(".fork-{id}.jsonl"))
        .to_string_lossy()
        .into_owned()
}

/// A project folder under `dir` holding s1's log: one turn of a half.
pub(super) fn with_parent(dir: &Path) -> PathBuf {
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
pub(super) fn held(history: &History) -> (i64, f64, i64) {
    (turns(history), hours(history), owed(history))
}

/// What is held once this machine's own logs under `mine` were read
/// `times` over.
pub(super) fn held_after(history: &History, mine: &Path, times: u32) -> (i64, f64, i64) {
    for _ in 0..times {
        scan(history, &own(mine), Reading::default()).unwrap();
    }
    held(history)
}

// A fork of this machine's whose parent is a snapshot taken for it names
// no session, and no log is ever at that name. The log the snapshot was
// taken of is read as any is, so the turn the fork copied is held under
// that log's session as its own: what the fork copied is counted there
// already, and the fork counts its own alone.
#[test]
fn a_fork_of_a_snapshot_taken_for_it_counts_what_it_copied_once() {
    let dir = tempfile::tempdir().unwrap();
    let project = with_parent(dir.path());
    write_fork(&project, &snapshot_for(&project, "s2"), &[]);
    assert_eq!(
        held_after(&History::memory(), dir.path(), 3),
        (2, 1.0, 0),
        "a fork of a snapshot taken for it doesn't hold 2 turns, a dollar in the hours \
         and no session owed: its parent's turn of a half was counted under it too, or \
         it waits on a parent that can't land"
    );
}

// The fork's log may be read before the log its snapshot was taken of,
// as home's fourteen of 1 December 2026 were: read whole and waiting.
// Nothing the history holds counts what it copied yet, whatever folders
// this machine has, so it keeps it. Once that log is read, the fork
// gives back what it copied and waits no more.
#[test]
fn a_fork_read_before_the_log_it_was_taken_of_waits_and_then_gives_back_what_it_copied() {
    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("project");
    write_fork(&project, &snapshot_for(&project, "s2"), &[]);
    let history = History::memory();
    assert_eq!(
        held_after(&history, dir.path(), 1),
        (2, 1.0, 2),
        "a fork read before the log its snapshot was taken of doesn't hold both its \
         turns, a dollar in the hours and its session owed them: what it copied, \
         counted nowhere yet, was dropped for a folder this machine has"
    );
    with_parent(dir.path());
    assert_eq!(
        held_after(&history, dir.path(), 3),
        (2, 1.0, 0),
        "a fork that waited doesn't hold 2 turns, a dollar in the hours and no session \
         owed once the log its snapshot was taken of was read"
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

/// Where another machine took a snapshot, as a fork carried in from it
/// says. Only a name: nothing looks for it.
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
// logs. The log its snapshot was taken of was never read here, so no
// session holds what the fork copied as its own: it may be the only
// count there is, and the fork waits as any copy does.
#[test]
fn a_fork_whose_snapshot_was_taken_elsewhere_keeps_what_it_copied() {
    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("project");
    write_fork(&project, &snapshot_for(Path::new(ELSEWHERE), "s2"), &[]);
    assert_eq!(
        held_once_read(&History::memory(), dir.path(), None),
        (2, 1.0, 2),
        "a fork of this machine's whose snapshot's log was never read here doesn't hold \
         both its turns, a dollar in the hours and its session owed them: what it \
         copied, counted nowhere else, was dropped"
    );
}

// A folder of the name a carried-in fork's snapshot was taken in may be
// made on this machine afterwards, by a sessions tree brought over say.
// It says nothing of what the history counts, so the fork keeps what it
// copied: taken as made here for the folder, it would give that up and
// leave it counted nowhere.
#[test]
fn a_folder_made_later_takes_nothing_from_a_fork_carried_in() {
    let dir = tempfile::tempdir().unwrap();
    let taken_in = dir.path().join("taken-elsewhere");
    write_fork(
        &dir.path().join("project"),
        &snapshot_for(&taken_in, "s2"),
        &[],
    );
    let history = History::memory();
    assert_eq!(
        held_after(&history, dir.path(), 3),
        (2, 1.0, 2),
        "a fork carried in doesn't wait, holding what it copied"
    );
    std::fs::create_dir_all(&taken_in).unwrap();
    assert_eq!(
        held_after(&history, dir.path(), 3),
        (2, 1.0, 2),
        "a fork carried in doesn't hold both its turns, a dollar in the hours and its \
         session owed them once a folder was made where its snapshot was taken: what \
         it copied, counted nowhere else, was dropped for the folder"
    );
}

// The folder a fork's snapshot was taken in may be gone when its log is
// read: cleared away, or the sessions tree moved whole and a history
// built anew over it. The log the snapshot was taken of is read all the
// same, so the fork counts what it copied once.
#[test]
fn a_fork_whose_snapshot_s_folder_is_gone_counts_what_it_copied_once() {
    let dir = tempfile::tempdir().unwrap();
    let project = with_parent(dir.path());
    let gone = dir.path().join("moved-away");
    write_fork(&project, &snapshot_for(&gone, "s2"), &[]);
    assert_eq!(
        held_once_read(&History::memory(), dir.path(), None),
        (2, 1.0, 0),
        "a fork made here, its snapshot's folder gone, doesn't hold 2 turns, a dollar in \
         the hours and no session owed: it was read as carried in, and what it copied \
         counted twice"
    );
}

// A fork's log is filed by where the fork started, and its snapshot was
// taken beside the log it was taken of, so the two may lie in different
// folders of one machine. What it copied is counted once all the same.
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
// no letters. Neither path is held against the other.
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
// brought log is the same session's, which is kept as counted elsewhere
// once this machine's own log of it was, so the brought log counts none
// of what it copied again.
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

// The folder a fork's snapshot was taken in may go between the read of
// this machine's own log of it and the read of one brought back. What
// was found for the session is kept, and no folder is looked for, so
// the brought log counts none of what it copied again.
#[test]
fn a_brought_log_read_once_the_snapshot_s_folder_went_counts_what_it_copied_once() {
    let dir = tempfile::tempdir().unwrap();
    let taken_in = dir.path().join("snapshots");
    std::fs::create_dir_all(&taken_in).unwrap();
    let (mine, teal) = fork_here_and_brought(dir.path(), Some(&taken_in));
    let history = History::memory();
    assert_eq!(
        held_after(&history, &mine, 3),
        (2, 1.0, 0),
        "a fork made here doesn't count what it copied once"
    );
    std::fs::remove_dir(&taken_in).unwrap();
    for _ in 0..3 {
        scan(&history, &brought_from_teal(&teal), Reading::default()).unwrap();
    }
    assert_eq!(
        held(&history),
        (2, 1.0, 0),
        "a fork made here and brought back once its snapshot's folder went doesn't hold \
         2 turns, a dollar in the hours and no session owed: the brought log looked for \
         the folder, and counted what it copied again"
    );
}

// The brought log may be read before this machine's own. It waits, read
// whole, until the log the snapshot was taken of is read, and then gives
// back what it copied.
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
         session owed once this machine's own logs were read"
    );
}

// A fork carried in, which this machine now has its own log of, may be
// brought from the machine that made it too. The log its snapshot was
// taken of was read from neither, so both logs wait and the session
// keeps what it copied: that this machine has a log of the session
// doesn't make what it copied counted.
#[test]
fn a_brought_log_of_a_fork_carried_in_keeps_what_it_copied() {
    let dir = tempfile::tempdir().unwrap();
    let (mine, teal) = (dir.path().join("mine"), dir.path().join("teal"));
    let snapshot = snapshot_for(Path::new(ELSEWHERE), "s2");
    write_fork(&mine.join("project"), &snapshot, &[]);
    write_fork(&teal.join("project"), &snapshot, &[]);
    let history = History::memory();
    scan(&history, &brought_from_teal(&teal), Reading::default()).unwrap();
    assert_eq!(
        held_once_read(&history, &mine, Some(&teal)),
        (2, 1.0, 2),
        "a fork carried in and brought too doesn't hold both its turns, a dollar in the \
         hours and its session owed them: one log took what it copied for counted"
    );
}

// Two forks may be carried in, one of them a fork of the other, with the
// log the first was taken of read nowhere. Each holds what the other
// copied. The second copied the first's own turn, which the first counts
// as its own, so the second gives its copies back; the first's copy is
// held by the second only as a copy, which proves nothing, so the first
// keeps it. Were a copy taken as proof, each would give up what it
// copied for the other's and the oldest turn would be counted nowhere.
#[test]
fn two_forks_carried_in_one_of_the_other_count_the_oldest_turn_once() {
    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("project");
    let elsewhere = Path::new(ELSEWHERE);
    write_fork(&project, &snapshot_for(elsewhere, "s2"), &[]);
    let header = serde_json::json!({
        "type": "session", "id": "s3", "timestamp": "2026-10-14T10:40:00Z",
        "cwd": "/z", "parentSession": snapshot_for(elsewhere, "s3"),
    });
    let body = [TURN.to_owned(), turn_at(31), turn_at(41)].join("\n");
    std::fs::write(project.join("2026_s3.jsonl"), format!("{header}\n{body}\n")).unwrap();
    assert_eq!(
        held_once_read(&History::memory(), dir.path(), None),
        (3, 1.5, 2),
        "two forks carried in, one of the other, don't hold the oldest turn once under \
         the first, the first's own and the second's own, a dollar and a half in the \
         hours and the first owed its turns: a copy was taken as proof of a count"
    );
}

/// Writes s9's log under `mine`, a session of 6 January 2027 with one
/// turn of a half, reads every log there but the fork's, and lets go
/// what is older than the days kept, counted back from that turn:
/// how many turns went. A fork that waits keeps its own.
fn gone_by_a_later_session(history: &History, mine: &Path) -> Result<usize, String> {
    let new = [
        HEADER.replace("s1", "s9"),
        TURN.replace("2026-10-14", "2027-01-06"),
    ];
    std::fs::write(mine.join("project/2027_s9.jsonl"), new.join("\n") + "\n").unwrap();
    let others: Vec<Found> = own(mine)
        .into_iter()
        .filter(|found| !found.path.ends_with("2026_s2.jsonl"))
        .collect();
    scan(history, &others, Reading::default()).unwrap();
    crate::aged::let_go(history, crate::time::parse("2027-01-06T12:00:00Z").unwrap())
}

/// Writes s1's log under `dir` as one that went on after the fork: its
/// turn of a half the fork copied, and one more at 10:45. Let go, its
/// latest turn is no copy of the fork's, so only a twin held or the
/// earlier rule can say what the fork copied is counted.
fn with_parent_gone_on(dir: &Path) {
    let parent = with_parent(dir).join("2026_s1.jsonl");
    std::fs::write(parent, format!("{HEADER}\n{TURN}\n{}\n", turn_at(45))).unwrap();
}

/// Says every log the history holds was read under the earlier rule, as
/// a spend-watch of 12 December 2026 left them: what it kept of a log
/// names no rule at all, so the word is taken out, not changed.
fn read_under_the_earlier_rule(history: &History) {
    let kept: Vec<(String, String)> = history
        .db
        .prepare("SELECT path, carry FROM files")
        .unwrap()
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert!(!kept.is_empty(), "no log was held to say so of");
    for (path, carry) in kept {
        let mut carry: serde_json::Value = serde_json::from_str(&carry).unwrap();
        let said = carry.as_object_mut().unwrap().remove("copies");
        assert_eq!(
            said,
            Some(serde_json::json!("History")),
            "what was kept of {path} doesn't say its copies are asked of the history"
        );
        history
            .db
            .execute(
                "UPDATE files SET carry = ?2 WHERE path = ?1",
                rusqlite::params![path, carry.to_string()],
            )
            .unwrap();
    }
}

// A fork taken of a session whose turns all went, as one left more days
// than turns are kept: no twin of what it copied is held, but the hours
// keep what those turns cost, and the session's latest turn let go is
// the fork's newest copy. So it counts its own alone, as beside a twin.
#[test]
fn a_fork_of_a_session_whose_turns_all_went_counts_what_it_copied_once() {
    let dir = tempfile::tempdir().unwrap();
    let project = with_parent(dir.path());
    let history = History::memory();
    assert_eq!(
        gone_by_a_later_session(&history, dir.path()),
        Ok(1),
        "the old turn of the session to be forked didn't go"
    );
    write_fork(&project, &snapshot_for(&project, "s2"), &[]);
    assert_eq!(
        held_after(&history, dir.path(), 3),
        (2, 1.5, 0),
        "a fork of a session whose turns all went doesn't hold its own turn and the \
         new session's, a dollar and a half in the hours and no session owed: what it \
         copied was counted beside the hours that keep it"
    );
}

// A brought fork of a session only elsewhere waited under the earlier
// rule whatever folders this machine had, since its snapshot was taken
// on the machine it was brought from. Asked that rule once more, it
// still waits.
#[test]
fn a_brought_fork_that_waited_under_the_earlier_rule_still_waits() {
    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("project");
    write_fork(&project, &snapshot_for(&project, "s2"), &[]);
    let history = History::memory();
    scan(&history, &brought_from_teal(dir.path()), Reading::default()).unwrap();
    read_under_the_earlier_rule(&history);
    for _ in 0..3 {
        scan(&history, &brought_from_teal(dir.path()), Reading::default()).unwrap();
    }
    assert_eq!(
        held(&history),
        (2, 1.0, 2),
        "a brought fork that waited under the earlier rule doesn't hold both its \
         turns, a dollar in the hours and its session owed them: it was taken as made \
         here for a folder this machine has"
    );
}

// A fork that waited under the earlier rule may have had every twin of
// what it copied let go while it waited, as home's fourteen had been
// waiting eleven days. The history can no longer say its copies are
// counted, so it is settled by the rule it was read under, once: its
// snapshot's folder is here, so it gives back what it copied, and the
// hours keep what the log it was taken of cost.
#[test]
fn a_fork_that_waited_under_the_earlier_rule_is_settled_by_that_rule_once() {
    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("project");
    write_fork(&project, &snapshot_for(&project, "s2"), &[]);
    let history = History::memory();
    assert_eq!(
        held_after(&history, dir.path(), 1),
        (2, 1.0, 2),
        "a fork read with no log to count what it copied doesn't wait"
    );
    with_parent_gone_on(dir.path());
    assert_eq!(
        gone_by_a_later_session(&history, dir.path()),
        Ok(2),
        "the turns of the log the fork was taken of didn't go while it waited"
    );
    assert_eq!(
        held(&history),
        (3, 2.5, 2),
        "a fork that waits, the twin of what it copied let go, doesn't hold its two \
         turns and the later session's, with its copy counted beside the hours"
    );
    read_under_the_earlier_rule(&history);
    assert_eq!(
        held_after(&history, dir.path(), 3),
        (2, 2.0, 0),
        "a fork that waited under the earlier rule, its snapshot's folder here, doesn't \
         hold its own turn and the later session's, two dollars in the hours and no \
         session owed"
    );
}

// The earlier rule is asked once of a log read under it and never again:
// one whose snapshot's folder wasn't here then keeps what it copied
// whatever folder is made afterwards.
#[test]
fn a_fork_settled_by_the_earlier_rule_is_asked_of_no_folder_again() {
    let dir = tempfile::tempdir().unwrap();
    let taken_in = dir.path().join("made-later");
    write_fork(
        &dir.path().join("project"),
        &snapshot_for(&taken_in, "s2"),
        &[],
    );
    let history = History::memory();
    held_after(&history, dir.path(), 1);
    read_under_the_earlier_rule(&history);
    assert_eq!(
        held_after(&history, dir.path(), 3),
        (2, 1.0, 2),
        "a fork that waited under the earlier rule, its snapshot's folder not here, \
         doesn't keep waiting"
    );
    std::fs::create_dir_all(&taken_in).unwrap();
    assert_eq!(
        held_after(&history, dir.path(), 3),
        (2, 1.0, 2),
        "a fork settled by the earlier rule once was asked of a folder again, and gave \
         up what it copied for one made afterwards"
    );
}

// A fork the earlier rule took as made here dropped what it copied and
// kept no word of that. Its log read again from its start, once every
// twin of what it copied was let go, would count the copies as its own
// and wait for good. So the word is kept the first time the log is
// looked at, whether or not its snapshot's folder still stands, and the
// log read again counts none of them.
#[test]
fn a_fork_the_earlier_rule_took_as_made_here_counts_no_copy_when_read_again() {
    let dir = tempfile::tempdir().unwrap();
    with_parent_gone_on(dir.path());
    let project = dir.path().join("project");
    let gone = dir.path().join("gone-since");
    write_fork(&project, &snapshot_for(&gone, "s2"), &[]);
    let history = History::memory();
    assert_eq!(
        held_after(&history, dir.path(), 3),
        (3, 1.5, 0),
        "a fork made here doesn't count what it copied once"
    );
    // As the earlier rule left it: no word kept for the session, and the
    // twin of what it copied let go since, its own turn with it.
    history
        .db
        .execute("DELETE FROM meta WHERE key LIKE 'copies_counted:%'", [])
        .unwrap();
    assert_eq!(
        gone_by_a_later_session(&history, dir.path()),
        Ok(3),
        "the old turns didn't go"
    );
    read_under_the_earlier_rule(&history);
    held_after(&history, dir.path(), 1);
    let log = project.join("2026_s2.jsonl");
    history.forget_file(&log.to_string_lossy()).unwrap();
    assert_eq!(
        held_after(&history, dir.path(), 3),
        (1, 2.0, 0),
        "a fork the earlier rule took as made here, read again from its start, doesn't \
         hold the later session's turn alone, two dollars in the hours and no session \
         owed: it counted what it copied again, or waits for good"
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
        !crate::logs::copies::for_itself(&header),
        "a header with no id of its own was taken as a fork of a snapshot taken for it"
    );
}

// Only a snapshot named for the fork itself is taken as one: a parent
// named for another fork's is a log that isn't here, waited on as any,
// whatever the history holds of what it copied.
#[test]
fn a_fork_naming_another_fork_s_snapshot_waits_on_it() {
    let dir = tempfile::tempdir().unwrap();
    let project = with_parent(dir.path());
    write_fork(&project, &snapshot_for(&project, "s9"), &[]);
    assert_eq!(
        held_after(&History::memory(), dir.path(), 3),
        (3, 1.5, 2),
        "a fork naming another fork's snapshot doesn't hold its parent's turn and both \
         its own, a dollar and a half in the hours and its session owed them"
    );
}
