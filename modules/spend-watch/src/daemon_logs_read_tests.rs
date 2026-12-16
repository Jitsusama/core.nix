//! A pass says in the status when the logs were last read whole, and a
//! read that couldn't go everywhere says how far short it fell.

use super::rent_tests::{Quiet, config_at, file_written};
use super::{Steps, Told, catch_up_kept, pass, read_kept, read_stamped, said_again};
use crate::history::History;
use crate::ingest::Walks;
use crate::interface::Hub;
use crate::picture::Kept;
use crate::status::Writer;
use serde_json::{Value, json};
use std::os::unix::fs::MetadataExt;

const NOW: f64 = 1_791_988_200.0; // 2026-10-14T14:30:00Z

/// Runs a pass over an empty history under `dir`, with what the loop
/// `kept` of its reads of the logs, for a case to read what it wrote.
fn passed(dir: &std::path::Path, mut kept: Kept) {
    let config = config_at(dir, Value::Null);
    let (mut writer, mut desk, hub) = (Writer::new(), Quiet, Hub::new(0));
    let told = Told {
        writer: &mut writer,
        desk: &mut desk,
        hub: &hub,
    };
    let steps = &mut Steps::begun();
    pass(&History::memory(), &config, told, &mut kept, NOW, steps).expect("the pass ends");
}

// The collection bears no stamp of when the logs were last read whole:
// it is written only when its text differs, and the stamp had it
// written again at every whole pass, the idle ones too, waking each
// reader of the file. Its reader takes the status's.
#[test]
fn a_pass_stamps_no_read_of_the_logs_in_its_collection() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let mut kept = Kept::default();
    read_kept(&mut kept, Some(0), NOW - 90.0);
    passed(dir.path(), kept);
    assert_eq!(
        file_written(dir.path(), "collection.json").get("logsReadAt"),
        None,
        "a pass stamped its collection with when the logs were last read whole"
    );
    assert_eq!(
        file_written(dir.path(), "status.json").get("logsReadAt"),
        Some(&json!("2026-10-14T14:28:30Z")),
        "the status didn't say what the collection no longer does"
    );
}

/// A watch's reads of the logs under one walker, as the loop's: what
/// one walk couldn't list is not held against the next.
struct Reads<'config> {
    config: &'config crate::config::Config,
    history: History,
    kept: Kept,
    walks: Walks,
}

impl<'config> Reads<'config> {
    fn of(config: &'config crate::config::Config) -> Self {
        Reads {
            config,
            history: History::memory(),
            kept: Kept::default(),
            walks: Walks::default(),
        }
    }

    /// Reads at `now`, and answers how many logs and folders the read
    /// passed over and when the last whole read began.
    fn at(&mut self, now: f64) -> (Option<u64>, Option<f64>) {
        let (history, kept) = (&self.history, &mut self.kept);
        read_stamped(history, self.config, &mut self.walks, None, kept, || now);
        (self.kept.logs_unread, self.kept.logs_read)
    }
}

/// A link at `at` that leads to itself: nothing can list it or look
/// through it, whoever runs the test, where a folder barred by its
/// mode opens to root.
fn looped(at: &std::path::Path) {
    let name = at.file_name().expect("the link has a name");
    std::os::unix::fs::symlink(name, at).expect("the link is made");
}

/// A log at `at` holding a session's header and nothing more.
fn log_at(at: &std::path::Path) {
    let header = r#"{"type":"session","id":"s1","timestamp":"2026-10-14T10:00:00Z","cwd":"/x"}"#;
    std::fs::write(at, format!("{header}\n")).expect("the log is written");
}

// A project's folder the walk can't list may hold a session's log, and
// so may a log the read can't look at: each is passed over and counted,
// so the read is not whole and the last whole one's instant stands.
// Taken as holding nothing, a watch out of file handles or refused its
// folders said every log read, and its reader took each session there
// as having spent nothing. A file among the projects, and a log gone
// since the walk, hold nothing to read and are not counted.
#[test]
fn a_folder_that_cant_be_listed_and_a_log_that_cant_be_looked_at_are_passed_over() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let config = config_at(dir.path(), Value::Null);
    let sessions = dir.path().join("sessions");
    let project = sessions.join("project");
    std::fs::create_dir_all(&project).expect("the project's folder is made");
    log_at(&project.join("2026_a.jsonl"));
    std::fs::write(sessions.join("note.txt"), "x").expect("a file among the projects");
    let gone = project.join("2026_gone.jsonl");
    std::os::unix::fs::symlink("nowhere", &gone).expect("a log that leads nowhere");
    let mut reads = Reads::of(&config);
    let mut read = |now: f64| reads.at(now);
    assert_eq!(
        read(NOW),
        (Some(0), Some(NOW)),
        "a file among the projects, or a log gone since the walk, was counted as passed over"
    );
    let barred = sessions.join("barred");
    looped(&barred);
    assert_eq!(
        read(NOW + 30.0),
        (Some(1), Some(NOW)),
        "a read whose walk couldn't list a project's folder was said whole"
    );
    let unseen = project.join("2026_b.jsonl");
    looped(&unseen);
    assert_eq!(
        read(NOW + 60.0),
        (Some(2), Some(NOW)),
        "a read that couldn't look at a log wasn't counted with the folder unlisted"
    );
    std::fs::remove_file(&barred).expect("the folder's link is removed");
    std::fs::remove_file(&unseen).expect("the log's link is removed");
    assert_eq!(
        read(NOW + 90.0),
        (Some(0), Some(NOW + 90.0)),
        "a whole read after the folder and the log were mended didn't take its place"
    );
}

// An agents' pattern's folder that can't be listed, and another
// machine's sessions brought here that can't be, are each a folder
// passed over. This machine's own sessions that can't be listed are
// the read itself: it says no count at all, and the last whole read's
// instant stands.
#[test]
fn the_walk_of_every_root_counts_what_it_cant_list() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let mut config = config_at(dir.path(), Value::Null);
    let sessions = dir.path().join("sessions");
    std::fs::create_dir_all(sessions.join("project")).expect("the project's folder is made");
    let run = dir.path().join("runs/r1");
    std::fs::create_dir_all(&run).expect("a run's folder is made");
    let pattern = format!("{}/runs/*/logs/*.jsonl", dir.path().display());
    let rooted = format!("{}/held/*/*.jsonl", dir.path().display());
    config.agents = serde_json::from_value(json!([
        {"pattern": pattern, "kind": "council"},
        {"pattern": rooted, "kind": "fleet"},
    ]))
    .expect("the agents' patterns read");
    let brought = dir.path().join("brought");
    config.machines = serde_json::from_value(json!([{"name": "other", "sessions": brought}]))
        .expect("the brought machine reads");
    let mut reads = Reads::of(&config);
    let mut read = |now: f64| reads.at(now);
    assert_eq!(
        read(NOW),
        (Some(0), Some(NOW)),
        "a run with no logs' folder, a pattern with no root, or a machine with nothing \
         brought, was counted"
    );
    looped(&run.join("logs"));
    assert_eq!(
        read(NOW + 30.0),
        (Some(1), Some(NOW)),
        "a read whose walk couldn't list an agents' folder was said whole"
    );
    looped(&brought);
    assert_eq!(
        read(NOW + 60.0),
        (Some(2), Some(NOW)),
        "another machine's sessions that couldn't be listed weren't counted as a folder"
    );
    looped(&dir.path().join("held"));
    assert_eq!(
        read(NOW + 75.0),
        (Some(3), Some(NOW)),
        "a pattern whose root couldn't be reached wasn't counted as a folder"
    );
    std::fs::rename(&sessions, dir.path().join("aside")).expect("the sessions are set aside");
    looped(&sessions);
    assert_eq!(
        read(NOW + 90.0),
        (None, Some(NOW)),
        "a read that couldn't list this machine's own sessions said a count, or was whole"
    );
    std::fs::remove_file(&sessions).expect("the sessions' link is removed");
    std::fs::rename(dir.path().join("aside"), &sessions).expect("the sessions are put back");
    assert_eq!(
        read(NOW + 120.0),
        (Some(3), Some(NOW)),
        "a read after this machine's own sessions were mended still said no count"
    );
}

/// A config under `dir` whose agents' logs are its runs', each run's in
/// its `logs`, with this machine's own sessions made and empty.
fn runs_at(dir: &std::path::Path) -> crate::config::Config {
    let mut config = config_at(dir, Value::Null);
    std::fs::create_dir_all(dir.join("sessions/project")).expect("the project's folder is made");
    let pattern = format!("{}/runs/*/logs/*.jsonl", dir.display());
    config.agents = serde_json::from_value(json!([{"pattern": pattern, "kind": "council"}]))
        .expect("the agents' pattern reads");
    config
}

/// Sets `folder`'s time two days before now, as a run long over.
fn long_quiet(folder: &std::path::Path) {
    let then = std::time::SystemTime::now() - std::time::Duration::from_hours(48);
    std::fs::File::open(folder)
        .and_then(|opened| opened.set_modified(then))
        .expect("the folder's time is set");
}

/// How many turns `history` holds.
fn turns(history: &History) -> i64 {
    history
        .db
        .query_row("SELECT COUNT(*) FROM turns", [], |row| row.get(0))
        .expect("the turns are counted")
}

// A run long quiet settles, and no walk goes into a settled run until
// the six-hourly sweep. One whose folder couldn't be listed must not:
// settled, the next read counted nothing passed over and was stamped
// whole, though the folder still hid whatever logs it held.
#[test]
fn a_quiet_run_holding_a_folder_that_cant_be_listed_is_counted_at_every_read() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let config = runs_at(dir.path());
    let run = dir.path().join("runs/r1");
    std::fs::create_dir_all(&run).expect("a run's folder is made");
    looped(&run.join("logs"));
    long_quiet(&run);
    let mut reads = Reads::of(&config);
    let mut read = |now: f64| reads.at(now);
    assert_eq!(
        read(NOW),
        (Some(1), None),
        "a read whose walk couldn't list a quiet run's folder was said whole"
    );
    assert_eq!(
        read(NOW + 30.0),
        (Some(1), None),
        "a quiet run was settled over a folder it couldn't list, and the read after said whole"
    );
    std::fs::remove_file(run.join("logs")).expect("the folder's link is removed");
    assert_eq!(
        read(NOW + 60.0),
        (Some(0), Some(NOW + 60.0)),
        "a whole read after the run's folder was mended didn't take its place"
    );
}

// Under an agents' pattern as among this machine's own sessions: a log
// that can't be looked at, and a run whose link can't be followed, may
// each hold a session's spend, and each is passed over and counted. A
// link that leads nowhere holds nothing and is not.
#[test]
fn an_agents_log_that_cant_be_looked_at_and_a_run_that_cant_be_followed_are_passed_over() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let config = runs_at(dir.path());
    let logs = dir.path().join("runs/r1/logs");
    std::fs::create_dir_all(&logs).expect("a run's logs are made");
    log_at(&logs.join("2026_a.jsonl"));
    std::os::unix::fs::symlink("nowhere", logs.join("2026_gone.jsonl")).expect("a log gone");
    std::os::unix::fs::symlink("nowhere", dir.path().join("runs/gone")).expect("a run gone");
    let mut reads = Reads::of(&config);
    let mut read = |now: f64| reads.at(now);
    assert_eq!(
        read(NOW),
        (Some(0), Some(NOW)),
        "a log or a run whose link leads nowhere was counted as passed over"
    );
    looped(&logs.join("2026_b.jsonl"));
    assert_eq!(
        read(NOW + 30.0),
        (Some(1), Some(NOW)),
        "an agent's log that couldn't be looked at was dropped uncounted"
    );
    looped(&dir.path().join("runs/r2"));
    assert_eq!(
        read(NOW + 60.0),
        (Some(2), Some(NOW)),
        "a run whose link couldn't be followed was dropped uncounted"
    );
    // A link whose own text leads out of the runs is left where it can
    // be followed, so one that can't be hides no log either: counted,
    // one dead link of a run long over kept every read after it short
    // of whole. One whose text names a place among the runs may.
    looped(&dir.path().join("elsewhere"));
    let link = |to: &std::path::Path, name: &str| {
        std::os::unix::fs::symlink(to, dir.path().join("runs").join(name)).expect("a link");
    };
    link(&dir.path().join("elsewhere"), "out");
    assert_eq!(
        read(NOW + 90.0),
        (Some(2), Some(NOW)),
        "a link that can't be followed was counted though its own text leads out of the runs"
    );
    let root = dir.path().canonicalize().expect("the folder's own name");
    link(&root.join("runs/r2"), "in");
    assert_eq!(
        read(NOW + 120.0),
        (Some(3), Some(NOW)),
        "a link that can't be followed, its text naming a place among the runs, was dropped"
    );
}

// A read is short by what its walk missed wherever that was, and only
// the run whose own walk missed a folder is kept from settling: a
// project's folder that can't be listed, or another run's, holds no
// run beside it to be walked at every pass. Nor is a name that doesn't
// fit the pattern's part asked its kind, so a link beside the runs
// that can't be followed is nothing of theirs.
#[test]
fn only_the_run_whose_own_walk_missed_a_folder_is_kept_from_settling() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let mut config = runs_at(dir.path());
    let pattern = format!("{}/runs/r*/logs/*.jsonl", dir.path().display());
    config.agents = serde_json::from_value(json!([{"pattern": pattern, "kind": "council"}]))
        .expect("the agents' pattern reads");
    looped(&dir.path().join("sessions/barred"));
    let (missed, whole) = (dir.path().join("runs/r1"), dir.path().join("runs/r2"));
    std::fs::create_dir_all(&missed).expect("a run's folder is made");
    looped(&dir.path().join("runs/other"));
    looped(&missed.join("logs"));
    std::fs::create_dir_all(whole.join("logs")).expect("a run's logs are made");
    long_quiet(&missed);
    long_quiet(&whole);
    let mut reads = Reads::of(&config);
    assert_eq!(
        reads.at(NOW),
        (Some(2), None),
        "a read didn't count the project's folder and the run's it couldn't list, and those \
         alone: a link beside the runs whose name doesn't fit the pattern is none of theirs"
    );
    assert_eq!(
        reads.walks.settled_tops(),
        [whole],
        "a quiet run whose own walk missed nothing didn't settle, or the one that did miss \
         settled with it"
    );
}

/// What a catch-up under `walks` hands back for the journal.
fn said_by(history: &History, config: &crate::config::Config, walks: &mut Walks) -> Vec<String> {
    let caught = catch_up_kept(history, config, walks).expect("the catch-up ends");
    caught.said
}

// A log that never reads is tried at every pass, as a folder that never
// lists is walked: said by the read itself it wrote a line each pass,
// its name as it stood. It is said once while it stands so, its line's
// ends written out, and again after the six-hourly sweep, so one that
// stands for weeks is in a journal still kept. Of one walk no more
// than twenty are said, the rest counted: a run's folder of dead links
// would bury the journal. And what a failed read says itself isn't
// said ahead of it.
#[test]
fn a_log_that_cant_be_read_is_said_once_and_again_after_a_sweep_and_many_are_counted() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let config = runs_at(dir.path());
    let logs = dir.path().join("runs/r1/logs");
    std::fs::create_dir_all(&logs).expect("a run's logs are made");
    looped(&logs.join("a\nb.jsonl"));
    let (history, mut walks) = (History::memory(), Walks::default());
    let first = said_by(&history, &config, &mut walks);
    assert!(
        matches!(first.as_slice(), [line] if line.starts_with("reading ")
            && line.contains("a\\nb.jsonl") && !line.contains('\n')),
        "a log that couldn't be read wasn't said once, or its name broke the line: {first:?}"
    );
    assert_eq!(
        said_by(&history, &config, &mut walks),
        Vec::<String>::new(),
        "a log still unread was said again at the next read"
    );
    walks.sweep_due();
    assert_eq!(
        said_by(&history, &config, &mut walks),
        first,
        "a log that stood unread through a sweep wasn't said again after it"
    );
    for number in 0..22 {
        looped(&logs.join(format!("c{number:02}.jsonl")));
    }
    let many = said_by(&history, &config, &mut walks);
    assert_eq!(
        (many.len(), many.last().map(String::as_str)),
        (21, Some("and 2 more that couldn't be listed or read")),
        "twenty-two logs newly unread weren't said as twenty and two more: {many:?}"
    );
    std::fs::remove_dir_all(dir.path().join("sessions")).expect("the sessions are removed");
    looped(&dir.path().join("sessions"));
    looped(&dir.path().join("runs/r2"));
    let caught = catch_up_kept(&history, &config, &mut walks).expect("the catch-up ends");
    let ahead: Vec<&str> = caught.ahead().map(String::as_str).collect();
    assert!(
        caught.said.len() == 2 && matches!(ahead.as_slice(), [line] if line.contains("runs/r2")),
        "a read that failed said its own failure ahead of itself, or not what else it \
         couldn't list: {ahead:?} of {:?}",
        caught.said
    );
}

// This machine's own sessions that can't be listed leave the read no
// read, and every other log is still read: the agents' spend is most of
// a month's, and the caps and warnings are worked from the history.
// Stopped before any log, the watch read nothing at all for as long as
// the one folder stood so.
#[test]
fn a_read_that_cant_list_its_own_sessions_still_reads_every_other_log() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let config = runs_at(dir.path());
    let sessions = dir.path().join("sessions");
    std::fs::remove_dir_all(&sessions).expect("the sessions are removed");
    looped(&sessions);
    let logs = dir.path().join("runs/r1/logs");
    std::fs::create_dir_all(&logs).expect("a run's logs are made");
    let header = r#"{"type":"session","id":"s1","timestamp":"2026-10-14T10:00:00Z","cwd":"/x"}"#;
    let turn = concat!(
        r#"{"type":"message","timestamp":"2026-10-14T10:01:00Z","message":{"role":"assistant","#,
        r#""model":"m","usage":{"input":1,"output":1,"cacheRead":0,"cacheWrite":0,"#,
        r#""cost":{"total":0.5}}}}"#
    );
    std::fs::write(logs.join("2026_a.jsonl"), format!("{header}\n{turn}\n"))
        .expect("the agent's log is written");
    let history = History::memory();
    let mut kept = Kept::default();
    let walks = &mut Walks::default();
    read_stamped(&history, &config, walks, None, &mut kept, || NOW);
    assert_eq!(
        (kept.logs_unread, kept.logs_read),
        (None, None),
        "a read that couldn't list this machine's own sessions said a count, or was whole"
    );
    assert_eq!(
        turns(&history),
        1,
        "an agent's log went unread because this machine's own sessions couldn't be listed"
    );
}

// A folder that never lists is walked at every pass: said at each, one
// folder wrote a line every pass for as long as it stood. Each is said
// once while it stands so, and again only once it has listed between.
// A name is said with its line's ends written out, so a folder's name
// can't start a line of its own in the journal.
#[test]
fn a_folder_that_cant_be_listed_is_said_once_while_it_stands_so() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let config = runs_at(dir.path());
    let run = dir.path().join("runs/r1");
    std::fs::create_dir_all(&run).expect("a run's folder is made");
    // Through the catch-up, as a pass and an import hear of it.
    let (history, mut walks) = (History::memory(), Walks::default());
    let mut said = || said_by(&history, &config, &mut walks);
    assert_eq!(
        said(),
        Vec::<String>::new(),
        "a walk that listed all said a folder"
    );
    looped(&run.join("logs"));
    let first = said();
    assert!(
        matches!(first.as_slice(), [line]
            if line.starts_with("listing ") && line.contains("runs/r1/logs")),
        "a folder that couldn't be listed wasn't said by its name, once: {first:?}"
    );
    assert_eq!(
        said(),
        Vec::<String>::new(),
        "a folder still unlisted was said again at the next walk"
    );
    let barred = dir.path().join("sessions/a\nb");
    looped(&barred);
    let second = said();
    assert!(
        matches!(second.as_slice(), [line] if line.contains("a\\nb") && !line.contains('\n')),
        "a second folder wasn't said alone, or its name broke the line: {second:?}"
    );
    std::fs::remove_file(run.join("logs")).expect("the folder's link is removed");
    assert_eq!(said(), Vec::<String>::new(), "a folder mended was said");
    looped(&run.join("logs"));
    assert_eq!(
        said().len(),
        1,
        "a folder that listed and then couldn't be again wasn't said anew"
    );
    std::fs::remove_file(&barred).expect("the project's link is removed");
    std::fs::remove_dir_all(dir.path().join("sessions")).expect("the sessions are removed");
    looped(&dir.path().join("sessions"));
    let own = said();
    assert!(
        matches!(own.as_slice(), [line]
            if line.starts_with("reading pi's logs: this machine's own sessions: ")),
        "this machine's own sessions that couldn't be listed weren't said once: {own:?}"
    );
    assert_eq!(
        said(),
        Vec::<String>::new(),
        "this machine's own sessions still unlisted were said again at the next walk"
    );
}

// The status says it too, at its top: the status is written at every
// pass anyway, beside the heartbeat, where the collection is written
// only when its text differs, and a stamp of the pass in it had it
// written again every pass, the idle ones too, waking each reader of
// the file. With no whole read kept the status leaves the key out. It
// says beside it how many logs the last read passed over, so a reader
// sees why an old instant stands.
#[test]
fn a_pass_says_in_its_status_when_the_logs_were_last_read_whole() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let written = |read: Option<f64>, unread: Option<u64>| -> Value {
        let mut kept = Kept::default();
        kept.logs_read = read;
        kept.logs_unread = unread;
        passed(dir.path(), kept);
        file_written(dir.path(), "status.json")
    };
    let none = written(None, None);
    assert_eq!(
        (none.get("logsReadAt"), none.get("logsUnread")),
        (None, None),
        "a status with no read of the logs behind it said when one was whole, or what it missed"
    );
    let passed_over = written(Some(NOW - 90.0), Some(2));
    assert_eq!(
        passed_over.get("logsReadAt"),
        Some(&json!("2026-10-14T14:28:30Z")),
        "a status didn't say when the last whole read of the logs began, as an instant"
    );
    assert_eq!(
        passed_over.get("logsUnread"),
        Some(&json!(2)),
        "a status didn't say how many logs the last read passed over"
    );
    // Each key is said by what the loop kept of it alone: a whole read
    // says none passed over, a first read that wasn't whole says its
    // count with no instant, and a read that was no read leaves the
    // count out under the last whole one's instant.
    let keys = |read: Option<f64>, unread: Option<u64>| {
        let said = written(read, unread);
        (
            said.get("logsReadAt").cloned(),
            said.get("logsUnread").cloned(),
        )
    };
    let instant = Some(json!("2026-10-14T14:28:30Z"));
    assert_eq!(
        keys(Some(NOW - 90.0), Some(0)),
        (instant.clone(), Some(json!(0))),
        "a whole read's status didn't say it passed over none"
    );
    assert_eq!(
        keys(None, Some(1)),
        (None, Some(json!(1))),
        "a first read that wasn't whole said an instant, or left out its count"
    );
    assert_eq!(
        keys(Some(NOW - 90.0), None),
        (instant, None),
        "a read that was no read said a count, or let go the last whole one's instant"
    );
}

// A beat says the status again between passes, under a new heartbeat:
// it carries both keys as the pass said them, so a reader that takes
// the newest status never finds the instant gone between two passes.
#[test]
fn a_beat_carries_when_the_logs_were_last_read_whole() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let mut status = crate::status::held(NOW);
    status.logs_read_at = Some("2026-10-14T14:28:30Z".into());
    status.logs_unread = Some(2);
    let runtime = dir.path().join("runtime");
    said_again(&runtime.join("status.json"), &mut status, NOW + 30.0);
    let said = file_written(dir.path(), "status.json");
    assert_eq!(
        (
            said.get("heartbeat"),
            said.get("logsReadAt"),
            said.get("logsUnread")
        ),
        (
            Some(&json!(NOW + 30.0)),
            Some(&json!("2026-10-14T14:28:30Z")),
            Some(&json!(2))
        ),
        "a beat didn't carry when the logs were last read whole and what the last read missed"
    );
}

// A stamp kept while the clock ran ahead, the clock since set right,
// stood ahead of the clock for as long as reads then passed over a
// log: a session begun in that stretch began before the stamp, though
// no read had seen it. A read lets go a stamp later than its own
// clock, whole or not; one not ahead stands as before.
#[test]
fn a_stamp_ahead_of_the_clock_is_let_go_by_a_read_that_is_not_whole() {
    let mut kept = Kept::default();
    kept.logs_read = Some(NOW + 3600.0);
    read_kept(&mut kept, Some(1), NOW);
    assert_eq!(
        kept.logs_read, None,
        "a stamp an hour ahead of the clock stood through a read that wasn't whole"
    );
    kept.logs_read = Some(NOW - 60.0);
    read_kept(&mut kept, Some(1), NOW);
    assert_eq!(
        kept.logs_read,
        Some(NOW - 60.0),
        "a stamp behind the clock didn't stand through a read that wasn't whole"
    );
    read_kept(&mut kept, None, NOW);
    assert_eq!(
        (kept.logs_read, kept.logs_unread),
        (Some(NOW - 60.0), None),
        "a read that failed whole took the last whole read's place, or said what it passed over"
    );
    // A read that was no read lets go a stamp ahead of its clock too.
    kept.logs_read = Some(NOW + 3600.0);
    read_kept(&mut kept, None, NOW);
    assert_eq!(
        (kept.logs_read, kept.logs_unread),
        (None, None),
        "a stamp an hour ahead of the clock stood through a read that was no read"
    );
}

// The clock is read before the walk and by the one function that walks
// and stamps: a log made as the clock is read is in the walk that
// follows, so the instant kept never vouches for a log its read didn't
// go to. Read after the walk, the clock here would find the log unread.
#[test]
fn the_clock_is_read_before_the_logs_it_stamps() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let config = config_at(dir.path(), Value::Null);
    let project = dir.path().join("sessions/project");
    std::fs::create_dir_all(&project).expect("the project's folder is made");
    let history = History::memory();
    let mut kept = Kept::default();
    let log = project.join("2026_a.jsonl");
    let clock = || {
        let header =
            r#"{"type":"session","id":"s1","timestamp":"2026-10-14T10:00:00Z","cwd":"/x"}"#;
        std::fs::write(&log, format!("{header}\n")).expect("the log is written");
        NOW
    };
    read_stamped(
        &history,
        &config,
        &mut Walks::default(),
        None,
        &mut kept,
        clock,
    );
    let made = std::fs::metadata(&log).expect("the log is there");
    let read_to = history
        .file(&log.to_string_lossy(), &made.ino().to_string())
        .map(|(offset, _)| offset);
    assert_eq!(
        read_to,
        Some(made.len()),
        "a log made as the clock was read went unread by the walk that the clock stamps"
    );
    assert_eq!(
        (kept.logs_read, kept.logs_unread),
        (Some(NOW), Some(0)),
        "a whole read wasn't stamped by the clock read before it"
    );
}

// A read that passes over a log it can't read is not whole, and leaves
// standing when the last whole one began: a session whose log went
// unread must not be vouched for by the pass that missed it. A folder
// named as a log can't be read as one, whoever runs the test; it holds
// a file, since a file system that keeps a small folder's size at
// nothing would give an empty one the look of a log with nothing new.
#[test]
fn a_read_that_passes_over_a_log_leaves_the_last_whole_read_standing() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let config = config_at(dir.path(), Value::Null);
    let project = dir.path().join("sessions/project");
    std::fs::create_dir_all(&project).expect("the project's folder is made");
    let header = r#"{"type":"session","id":"s1","timestamp":"2026-10-14T10:00:00Z","cwd":"/x"}"#;
    std::fs::write(project.join("2026_a.jsonl"), format!("{header}\n"))
        .expect("the log is written");
    let history = History::memory();
    let mut kept = Kept::default();
    let mut read = |now: f64| {
        let walks = &mut Walks::default();
        read_stamped(&history, &config, walks, None, &mut kept, || now);
        (kept.logs_unread, kept.logs_read)
    };
    assert_eq!(
        read(NOW),
        (Some(0), Some(NOW)),
        "a read of logs that all read wasn't whole, or its beginning wasn't kept"
    );
    let broken = project.join("2026_b.jsonl");
    std::fs::create_dir_all(&broken).expect("the folder named as a log is made");
    std::fs::write(broken.join("held"), "x").expect("the folder is given a file");
    assert_eq!(
        read(NOW + 30.0),
        (Some(1), Some(NOW)),
        "a read that passed over a log was said whole, or took the last whole read's place"
    );
    std::fs::remove_dir_all(&broken).expect("the folder named as a log is removed");
    assert_eq!(
        read(NOW + 60.0),
        (Some(0), Some(NOW + 60.0)),
        "a whole read after one that wasn't didn't take its place"
    );
}
