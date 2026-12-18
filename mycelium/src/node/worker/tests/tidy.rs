//! The node's own tidy of the mesh's messages, on a machine whose node
//! serves workers: a message six hours old moves to its day's folder,
//! a standing hold and its thread stay at the top, and one a week old
//! goes, with each read marker and staged write as old, once as the
//! node starts and each hour after.
//!
//! Long because its cases are all of it: each builds a mesh on disk,
//! by its own messages, days, markers and refusals, and walks a node's
//! tidy over it by what the node's log then says.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use serde_json::{Value, json};

use super::{Client, alone_with, bare, own_uid, presence, worker_beside};
use crate::store::folders::Folders;
use crate::store::memory::Memory;

/// An hour, in the milliseconds a message's id counts.
const HOUR: i64 = 60 * 60 * 1000;

/// A day, in the same.
const DAY: i64 = 24 * HOUR;

/// How long a test waits on the node before failing; each wait ends the
/// moment what it waits for happens.
const PATIENCE: Duration = Duration::from_secs(30);

/// The line a node says once a tidy moved or let go of anything.
const TIDIED: &str = "tidied the mesh's messages";

/// A mesh's folders under `dir`, opened, and where its messages are.
fn mesh(dir: &Path) -> (PathBuf, Folders) {
    let mesh = dir.join("mesh");
    let store = Folders::open(&mesh, &dir.join("claims")).expect("the folders open");
    (mesh.join("messages"), store)
}

/// The id of a message `from` sent `ago` milliseconds before now.
fn sent(ago: i64, from: &str) -> String {
    static SAID: AtomicU32 = AtomicU32::new(0);
    let tail = SAID.fetch_add(1, Ordering::SeqCst);
    let at = jiff::Timestamp::now().as_millisecond() - ago;
    format!("{at}-{from}-1-{tail:08x}")
}

/// The name of the day folder the message `id` moves into.
fn day(id: &str) -> String {
    let at = (id.split('-').next())
        .and_then(|at| at.parse().ok())
        .expect("an id opens with when it was sent");
    let at = jiff::Timestamp::from_millisecond(at).expect("a time");
    at.strftime("%Y-%m-%d").to_string()
}

/// What the file of the message `id` holds, with each field of `more`.
fn body(id: &str, more: &Value) -> String {
    let from = id.split('-').nth(1).expect("an id names its sender");
    let mut body = json!({"v": 1, "id": id, "at": "2026-12-05T05:00:00.000Z", "from": from,
                          "to": ["#harness"], "text": "a word", "pid": 1});
    for (field, value) in more.as_object().into_iter().flatten() {
        body[field] = value.clone();
    }
    body.to_string()
}

/// Writes the message `id` at the top of `messages`, saying `more`.
fn put(messages: &Path, id: &str, more: &Value) {
    fs::write(messages.join(format!("{id}.json")), body(id, more)).expect("a message at the top");
}

/// Writes the message `id` in its day's folder under `messages`.
fn put_in_day(messages: &Path, id: &str, more: &Value) {
    let folder = messages.join(day(id));
    fs::create_dir_all(&folder).expect("its day's folder");
    fs::write(folder.join(format!("{id}.json")), body(id, more)).expect("a message in its day");
}

/// Whether the message `id` is at the top of `messages`.
fn at_top(messages: &Path, id: &str) -> bool {
    messages.join(format!("{id}.json")).is_file()
}

/// Whether the message `id` is in its day's folder under `messages`.
fn in_day(messages: &Path, id: &str) -> bool {
    messages.join(day(id)).join(format!("{id}.json")).is_file()
}

/// Waits, at most `patience`, until the node has said `passes` tidies
/// that moved or let go of anything, and answers with the last's line.
async fn tidied(passes: usize, patience: Duration) -> String {
    let said = || {
        let lines = crate::lines::said();
        let tidies: Vec<String> = (lines.into_iter())
            .filter(|line| line.contains(TIDIED))
            .collect();
        (tidies.len() >= passes).then(|| tidies[passes - 1].clone())
    };
    tokio::time::timeout(patience, async {
        loop {
            if let Some(line) = said() {
                return line;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .unwrap_or_else(|_| panic!("the node says tidy {passes} of its messages"))
}

/// Waits, at most `patience`, until the node has said `times` lines
/// holding `words`, looking six hundred times in that, and answers
/// with those it has said by then.
async fn said_of(words: &str, times: usize, patience: Duration) -> Vec<String> {
    let said = || -> Vec<String> {
        let lines = crate::lines::said();
        (lines.into_iter())
            .filter(|line| line.contains(words))
            .collect()
    };
    tokio::time::timeout(patience, async {
        loop {
            let lines = said();
            if lines.len() >= times {
                return lines;
            }
            tokio::time::sleep(patience / 600).await;
        }
    })
    .await
    .unwrap_or_else(|_| panic!("the node says {times} lines of {words:?}: {:?}", said()))
}

// On a worker nothing but the harness's sweep moved a message out of the
// top or let go of one a week old, and the node, which writes most of
// them there, left every one where a reader lists it. As it starts,
// a node that serves workers moves each message six hours old into
// its day's folder and lets go of each a week old, at the top or in a
// day's folder, with the folder once it is empty; one under six hours
// old, one that reads as no message and a file that names no time
// stay where they are. A hold a week old goes with the rest, whether
// or not anything ended it. A name that opens with a number said when
// a message was sent, so a file named for a date, a count or a time
// in seconds read as sent in 1970 and went at the first tidy: only a
// name of a message id's whole shape, stamped in milliseconds, is one
// the node may move or let go. One that opens with such a stamp yet
// is of another shape stayed at the top for good with no word of it,
// so a harness that minted its ids a little differently would fill
// the top unseen: the node counts those and says the first by name.
#[tokio::test]
async fn a_node_that_serves_workers_moves_old_messages_to_their_days_and_lets_a_weeks_go() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let (messages, store) = mesh(dir.path());
    let plain = json!({});

    let fresh = sent(HOUR, "OWN001");
    put(&messages, &fresh, &plain);
    let old = sent(7 * HOUR, "OWN001");
    put(&messages, &old, &plain);
    let unread = sent(7 * HOUR, "OWN002");
    fs::write(messages.join(format!("{unread}.json")), b"not a message").expect("a file");
    let ancient = sent(8 * DAY, "OWN001");
    put(&messages, &ancient, &plain);
    let ancient_unread = sent(8 * DAY, "OWN002");
    fs::write(messages.join(format!("{ancient_unread}.json")), b"nor this").expect("a file");
    let settled = sent(2 * DAY, "OWN001");
    put_in_day(&messages, &settled, &plain);
    let expired = sent(9 * DAY, "OWN001");
    put_in_day(&messages, &expired, &plain);
    let just_past = sent(7 * DAY + HOUR, "OWN001");
    put_in_day(&messages, &just_past, &plain);
    let just_short = sent(7 * DAY - HOUR, "OWN001");
    put_in_day(&messages, &just_short, &plain);
    fs::write(messages.join("notes.json"), b"{}").expect("a file that names no time");
    fs::create_dir(messages.join("kept")).expect("a folder that is no day's");
    let held = sent(8 * DAY, "OWN003");
    put(&messages, &held, &json!({"intent": "hold"}));
    // Each a week old by the number it opens with, whenever this runs.
    let whole = sent(8 * DAY, "OWN001");
    let (stamp, tail) = (&whole[..13], &whole[whole.len() - 8..]);
    let no_message = [
        messages.join("2024-notes.json"),
        messages.join("7.json"),
        messages.join("20261205.json"),
        messages.join(format!("{}-OWN001-1-{tail}.json", &stamp[..10])),
        messages.join(format!("000{}-OWN001-1-{tail}.json", &stamp[..10])),
        messages.join(format!("{stamp}-OWN001.json")),
        messages.join(format!("{stamp}-OWN001-one-{tail}.json")),
        messages.join(format!("{whole}.old.json")),
        messages.join(day(&settled)).join("2024-12-05-notes.json"),
    ];
    for path in &no_message {
        fs::write(path, b"{}").expect("a file named as no message is");
    }
    fs::write(messages.join(".writing"), b"").expect("a file where writes are staged");

    let (stop, node) = alone_with(&store, &socket, worker_beside(dir.path(), own_uid()));
    let line = tidied(1, PATIENCE).await;

    assert!(
        line.contains(": 1 moved") && line.contains(", 5 a week old"),
        "it says how many moved and how many went: {line}"
    );
    let refused = said_of(REFUSED, 1, PATIENCE).await;
    let opened = refused[0].contains("\".writing\" couldn't be opened: ");
    assert!(opened, "staged writes it can't open are said: {refused:?}");
    // It counts what a stamp opens yet no id names, the first by name.
    let first = format!("leaves 3 at the top that {MISNAMED}, the first \"{whole}.old.json\"");
    said_of(&first, 1, PATIENCE).await;
    assert!(
        !at_top(&messages, &held) && !in_day(&messages, &held),
        "a hold a week old goes with the rest, though nothing ended it"
    );
    for path in &no_message {
        assert!(
            path.is_file(),
            "a name of no message's shape is left, whatever number opens it: {}",
            path.display()
        );
    }
    assert!(
        !at_top(&messages, &old) && in_day(&messages, &old),
        "one six hours old moves to its day's folder"
    );
    assert!(
        at_top(&messages, &fresh) && !in_day(&messages, &fresh),
        "one under six hours old stays at the top"
    );
    assert!(
        at_top(&messages, &unread),
        "one that reads as no message stays until its week is over"
    );
    for id in [&ancient, &ancient_unread] {
        assert!(
            !at_top(&messages, id) && !in_day(&messages, id),
            "one a week old at the top goes: {id}"
        );
    }
    assert!(in_day(&messages, &settled), "one in its day stays its week");
    assert!(
        !messages.join(day(&expired)).exists(),
        "a day's folder goes once every message in it has"
    );
    assert!(
        !in_day(&messages, &just_past) && in_day(&messages, &just_short),
        "a week is counted from each message's own stamp"
    );
    assert!(
        messages.join("notes.json").is_file() && messages.join("kept").is_dir(),
        "what names no time, and a folder that is no day's, is left"
    );

    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// A hold is read from the top alone, so one that stands stays there
// however old, and what answers it stays beside it; one its holder
// ended, or another ended on the person's word, moves with its end
// once both are six hours old. A hold whose end an earlier tidy moved
// away is found ended among its holder's files in the day folders. Its
// end is judged by who said it or by `endsHold`, never by the process
// that wrote it: on a worker every session's is numbered within its own
// hold, so two sessions share one.
#[tokio::test]
async fn a_standing_hold_and_its_thread_stay_at_the_top_until_it_ends() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let (messages, store) = mesh(dir.path());
    let hold = json!({"intent": "hold"});
    let answers = |id: &str| json!({"intent": "fyi", "re": id});

    let standing = sent(9 * HOUR, "HOLD01");
    put(&messages, &standing, &hold);
    let parked = sent(8 * HOUR, "PEER01");
    put(&messages, &parked, &answers(&standing));
    let corrected = sent(8 * HOUR, "PEER02");
    put(&messages, &corrected, &json!({"supersedes": standing}));

    let ended = sent(9 * HOUR, "HOLD02");
    put(&messages, &ended, &hold);
    let its_end = sent(8 * HOUR, "HOLD02");
    put(&messages, &its_end, &answers(&ended));

    let ended_by_word = sent(9 * HOUR, "HOLD03");
    put(&messages, &ended_by_word, &hold);
    let the_word = sent(8 * HOUR, "PEER03");
    put(
        &messages,
        &the_word,
        &json!({"intent": "fyi", "re": ended_by_word, "endsHold": true}),
    );

    let ended_away = sent(30 * HOUR, "HOLD04");
    put(&messages, &ended_away, &hold);
    let moved_end = sent(29 * HOUR, "HOLD04");
    put_in_day(&messages, &moved_end, &answers(&ended_away));

    let ending = sent(9 * HOUR, "HOLD05");
    put(&messages, &ending, &hold);
    let new_end = sent(HOUR, "HOLD05");
    put(&messages, &new_end, &answers(&ending));

    // Both written by a process numbered 1, as `body` says of each.
    let same_process = sent(9 * HOUR, "HOLD06");
    put(&messages, &same_process, &hold);
    let anothers = sent(8 * HOUR, "PEER06");
    put(&messages, &anothers, &answers(&same_process));

    // An address may hold a dash, and is its holder's whole.
    let dashed = sent(30 * HOUR, "HOLD-07");
    let its_hold = json!({"intent": "hold", "from": "HOLD-07"});
    put(&messages, &dashed, &its_hold);
    let dashed_end = json!({"intent": "fyi", "re": dashed, "from": "HOLD-07"});
    put_in_day(&messages, &sent(29 * HOUR, "HOLD-07"), &dashed_end);

    let (stop, node) = alone_with(&store, &socket, worker_beside(dir.path(), own_uid()));
    let line = tidied(1, PATIENCE).await;

    assert!(line.contains("6 moved"), "six moved: {line}");
    let refused = said_of(REFUSED, 0, PATIENCE).await;
    assert!(refused.is_empty(), "refused nothing: {refused:?}");
    for id in [&standing, &parked, &corrected] {
        assert!(
            at_top(&messages, id),
            "a standing hold, and what answers or replaces it, stays: {id}"
        );
    }
    assert!(in_day(&messages, &dashed), "as is a hold from HOLD-07");
    for id in [&ended, &its_end, &ended_by_word, &the_word, &ended_away] {
        assert!(
            !at_top(&messages, id) && in_day(&messages, id),
            "an ended hold moves with its end: {id}"
        );
    }
    for id in [&ending, &new_end] {
        assert!(
            at_top(&messages, id),
            "a hold stays until its end is six hours old too: {id}"
        );
    }
    for id in [&same_process, &anothers] {
        assert!(
            at_top(&messages, id),
            "another session's answer ends no hold, whatever process wrote it: {id}"
        );
    }

    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// The tidy runs again each hour by the node's own clock, and only
// where the node serves workers: on a machine whose sessions write
// the mesh themselves the harness's sweep tidies it, and a node that
// serves none leaves every message where it is.
#[tokio::test(start_paused = true)]
async fn the_tidy_runs_each_hour_and_only_where_the_node_serves_workers() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let plain = json!({});
    let home = dir.path().join("home");
    fs::create_dir(&home).expect("a folder for the machine that serves no worker");
    let (left, at_home) = mesh(&home);
    let untouched = sent(7 * HOUR, "OWN001");
    put(&left, &untouched, &plain);
    let unserved = alone_with(
        &at_home,
        &home.join("mycelium").join("work.sock"),
        bare(home.join("steer"), None),
    );
    let (messages, store) = mesh(dir.path());
    let socket = dir.path().join("mycelium").join("work.sock");
    let served = alone_with(&store, &socket, worker_beside(dir.path(), own_uid()));

    // Each node has started, and an hour has passed for both.
    tokio::time::sleep(Duration::from_secs(61 * 60)).await;
    assert!(
        at_top(&left, &untouched),
        "a node that serves no worker tidies nothing"
    );
    let later = sent(7 * HOUR, "OWN001");
    put(&messages, &later, &plain);
    tokio::time::sleep(Duration::from_secs(30 * 60)).await;
    assert!(
        at_top(&messages, &later),
        "nothing is tidied between two hours"
    );
    let line = tidied(1, Duration::from_secs(40 * 60)).await;
    assert!(line.contains("1 moved"), "the next hour's tidy: {line}");
    assert!(
        !at_top(&messages, &later) && in_day(&messages, &later),
        "what grew old since the node started moves at the next hour"
    );
    assert!(at_top(&left, &untouched), "and still nothing where none is");

    for (stop, node) in [unserved, served] {
        let _ = stop.send(());
        node.await.expect("the node's task").expect("the node ends");
    }
}

/// The line a node says of a read marker it can't read a message's id
/// in.
const UNREAD: &str = "names no message";

/// What a node's line says of the files at the top that a stamp
/// opens yet no id names.
const MISNAMED: &str = "open with a stamp yet aren't of an id's whole shape";

/// Sets when the file or folder at `path` was last touched to `ago`
/// milliseconds before now.
fn touched(path: &Path, ago: i64) {
    let at = std::time::SystemTime::now() - Duration::from_millis(ago.unsigned_abs());
    let file = fs::File::open(path).expect("what is touched opens");
    file.set_modified(at).expect("its time is set");
}

/// Writes `holds` at `path`, last touched `ago` milliseconds before
/// now, and answers with the path.
fn left(path: PathBuf, holds: &str, ago: i64) -> PathBuf {
    fs::write(&path, holds).expect("a file is written");
    touched(&path, ago);
    path
}

// The harness's sweep also lets go of a read marker once the message
// it names is a week old, and of a write staged and never renamed into
// place once it was last touched a week ago. Where the node tidies in
// its stead those stayed for good: a marker for every address a worker ever
// held, and a staged file for every writer that died. The node lets go of
// exactly those, a marker being the id its harness wrote whole and nothing
// after it, a node's own id among them, whose sender holds `@` and `_`: a
// marker naming a newer message stays, as does one it can read no id in,
// which it says once and no more: one holding a date, a count, a time in
// seconds or an id cut short holds no id, where each read as a message sent
// in 1970 and so went. A staged write goes by its own time alone, only a
// plain file in `.writing` or one at the top ending `.tmp`, never a folder,
// never through a link, and nothing else however old.
#[tokio::test(start_paused = true)]
async fn a_tidy_lets_go_of_a_weeks_old_marker_and_staged_write_and_nothing_else() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let (messages, store) = mesh(dir.path());
    let outside = dir.path().join("outside");
    fs::create_dir(&outside).expect("a folder outside the messages'");
    let old = 8 * DAY;
    let top = |name: &str| messages.join(name);
    let link_to = |to: &Path, name: &str| {
        std::os::unix::fs::symlink(to, top(name)).expect("a link at the top");
        top(name)
    };

    let stale = left(top(".read-OLD001"), &sent(old, "PEER01"), 0);
    let by_a_node = sent(old, "mycelium@skiff_wren_1795000000");
    let node_said = left(top(".read-NOD001"), &by_a_node, 0);
    let read_lately = format!("{}\n", sent(6 * DAY, "PEER01"));
    let live = left(top(".read-NEW001"), &read_lately, old);
    let odd = left(top(".read-ODD001"), "no id at all", old);
    let empty = left(top(".read-NIL001"), "", old);
    let dated = left(top(".read-DAT001"), "2026-11-20T05:00:00.000Z", old);
    let seconds = left(top(".read-SEC001"), "1795000000", old);
    let counted = left(top(".read-CNT001"), "42\n", old);
    let cut = sent(old, "PEER01");
    let cut = cut.rsplit_once("-1-").expect("an id's process").0;
    let cut_short = left(top(".read-CUT001"), cut, old);
    let no_id = [&odd, &empty, &dated, &seconds, &counted, &cut_short];
    let far_marker = left(outside.join("marker"), &sent(old, "PEER01"), old);
    let linked_marker = link_to(&far_marker, ".read-LNK001");

    let writing = top(".writing");
    fs::create_dir(&writing).expect("the folder writes are staged in");
    let dropped = left(writing.join("a.json.1.2"), "{}", old);
    let under_way = left(writing.join("b.json.1.3"), "{}", 0);
    let deeper = writing.join("deeper");
    fs::create_dir(&deeper).expect("a folder among the staged");
    touched(&deeper, old);
    let old_way = left(top("left.tmp"), "{}", old);
    let own = left(top(".c.json.1.2.mycelium.tmp"), "{}", old);
    let fresh = left(top("fresh.tmp"), "{}", 0);
    let folder = top("folder.tmp");
    fs::create_dir(&folder).expect("a folder named as a staged write");
    touched(&folder, old);
    let far = left(outside.join("far.tmp"), "{}", old);
    let linked = link_to(&far, "linked.tmp");
    let other = left(top("notes.txt"), "kept", old);

    let (stop, node) = alone_with(&store, &socket, worker_beside(dir.path(), own_uid()));
    let words = tidied(1, PATIENCE).await;

    assert!(
        words.contains("5 old markers and staged writes"),
        "it says how many it let go: {words}"
    );
    for gone in [&stale, &node_said, &dropped, &old_way, &own] {
        assert!(
            !gone.exists(),
            "a marker or staged write a week old goes: {}",
            gone.display()
        );
    }
    for kept in (no_id.into_iter()).chain([&live, &under_way, &fresh, &other]) {
        assert!(
            kept.is_file(),
            "one newer, unread or of another kind stays: {}",
            kept.display()
        );
    }
    assert!(
        deeper.is_dir() && folder.is_dir(),
        "a folder is never taken, wherever it is and whatever its name"
    );
    assert!(
        linked.is_symlink() && far.is_file() && linked_marker.is_symlink() && far_marker.is_file(),
        "a link is neither followed nor taken"
    );

    // An hour on the node tidies again, and finds the same markers it
    // can read no id in.
    put(&messages, &sent(7 * HOUR, "OWN001"), &json!({}));
    tidied(2, Duration::from_secs(61 * 60)).await;
    let said = crate::lines::said();
    let unread = [
        "ODD001", "NIL001", "LNK001", "DAT001", "SEC001", "CNT001", "CUT001",
    ];
    for marker in unread.map(|address| format!(".read-{address}")) {
        let told = (said.iter())
            .filter(|line| line.contains(UNREAD) && line.contains(&marker))
            .count();
        assert_eq!(told, 1, "a marker it can't read is said once: {marker}");
    }

    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

/// How a node's line begins where a tidy let nothing go, the newest
/// message being over a week old by its clock.
const LATE: &str = "nothing of the mesh's messages is tidied";

/// How a refusal's line ends where it stopped the whole tidy.
const STOPPED: &str = "nothing is tidied while the newest message can't be found";

/// Lets 23 hours more pass for two nodes that each said [`LATE`] an
/// hour ago, a day from their first tidy, and waits on each saying it
/// once more: one with the stamp of `top_newest` and two held at the
/// top, the other with that of `days_newest` and none. Neither says
/// it an hour short of that day, and each says it a second day on.
/// Where a third is `unlisted`, refused a day's folder so its tidy
/// stops whole, it says that refusal as often. Meanwhile a file at
/// the top of `messages`, the first node's, that a stamp opens yet
/// no id names is counted though its tidy does nothing: said once,
/// and again as a second is left there.
async fn each_says_late_again_a_day_on(
    messages: &Path,
    top_newest: &str,
    days_newest: &str,
    unlisted: bool,
) {
    let misnamed = |ending: &str| messages.join(format!("{top_newest}.{ending}.json"));
    fs::write(misnamed("old"), b"{}").expect("a file no id names");
    tokio::time::sleep(Duration::from_secs(22 * 60 * 60)).await;
    let late = said_of(LATE, 2, PATIENCE).await;
    let unlike = said_of(MISNAMED, 1, PATIENCE).await;
    let short = (late.len(), unlike.len()) == (2, 1) && unlike[0].contains("leaves 1 at the top");
    assert!(short, "an hour short of a day: {late:?} {unlike:?}");
    if unlisted {
        let refused = said_of(REFUSED, 1, PATIENCE).await;
        assert_eq!(refused.len(), 1, "nor its refusal: {refused:?}");
    }
    tokio::time::sleep(Duration::from_secs(60 * 60)).await;
    let daily = said_of(LATE, 4, PATIENCE).await;
    assert_eq!(daily.len(), 4, "once more each a day on: {daily:?}");
    if unlisted {
        let refused = said_of(REFUSED, 2, PATIENCE).await;
        let whole = refused.iter().filter(|line| line.contains(STOPPED));
        let again = (refused.len(), whole.count()) == (2, 2);
        assert!(again, "what stopped a tidy is said a day on: {refused:?}");
    }
    fs::write(misnamed("older"), b"{}").expect("another no id names");
    said_of("leaves 2 at the top", 1, Duration::from_secs(61 * 60)).await;
    let unlike = said_of(MISNAMED, 2, PATIENCE).await;
    assert_eq!(unlike.len(), 2, "said once, and as it changed: {unlike:?}");
    let second = said_of(LATE, 6, Duration::from_secs(24 * 60 * 60)).await;
    assert_eq!(second.len(), 6, "and each a second day on: {second:?}");
    for (newest, held) in [(top_newest, 2), (days_newest, 0)] {
        let found = format!("stamped {},", &newest[..13]);
        let holds = format!("the top holds {held} ");
        let told = (daily[2..].iter())
            .filter(|line| line.contains(&found) && line.contains(&holds))
            .count();
        assert_eq!(told, 1, "it says {found} and {holds}: {daily:?}");
    }
}

// A week is counted from the node's own clock, so one whose clock led
// by a week let go of every message the mesh held in one tidy, and of
// every marker with them. Where the newest message is itself over a
// week old by that clock, either nothing was sent for a week or the
// clock is wrong, and the node can't tell which: it moves nothing and
// lets nothing go, and says so once, until a newer message is there.
// Once was too few where the clock is the fault: messages carried in
// go on filling the top, and a month on the log held one line a month
// old. It says so again each day it stays so, with the newest's stamp
// and how many the top holds, a count that grows being the clock's.
// The newest is of those at the top, or where that is old or none is
// there, of the latest day's folder that holds any: an old message
// left at the top stalled every tidy. A day's folder it can't list
// leaves the newest unknown: nothing goes, and it says the refusal.
#[tokio::test(start_paused = true)]
async fn a_tidy_lets_nothing_go_where_the_newest_message_is_over_a_week_old() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let plain = json!({});
    let (messages, store) = mesh(dir.path());
    let newest = sent(7 * DAY + HOUR, "OWN001");
    put(&messages, &newest, &plain);
    let older = sent(9 * DAY, "OWN001");
    put(&messages, &older, &plain);
    let settled = sent(10 * DAY, "OWN001");
    put_in_day(&messages, &settled, &plain);
    let marker = left(messages.join(".read-OLD001"), &sent(8 * DAY, "PEER01"), 0);
    let staged = left(messages.join("left.tmp"), "{}", 8 * DAY);
    let socket = dir.path().join("mycelium").join("work.sock");
    let at_top_old = alone_with(&store, &socket, worker_beside(dir.path(), own_uid()));

    let bare_top = dir.path().join("bare");
    fs::create_dir(&bare_top).expect("a folder for a mesh whose top holds no message");
    let (in_days, days_store) = mesh(&bare_top);
    let moved_long_ago = sent(9 * DAY, "OWN001");
    put_in_day(&in_days, &moved_long_ago, &plain);
    let emptied = in_days.join(day(&sent(DAY, "OWN001")));
    fs::create_dir(&emptied).expect("a later day's folder");
    fs::write(emptied.join("notes.json"), b"{}").expect("a file that is no message");
    let days_marker = left(in_days.join(".read-OLD001"), &sent(8 * DAY, "PEER01"), 0);
    let days_socket = bare_top.join("mycelium").join("work.sock");
    let in_days_old = alone_with(
        &days_store,
        &days_socket,
        worker_beside(&bare_top, own_uid()),
    );

    let served = |under: &str| {
        let under = dir.path().join(under);
        fs::create_dir(&under).expect("a folder for another mesh");
        let (messages, store) = mesh(&under);
        let socket = under.join("mycelium").join("work.sock");
        let node = move || alone_with(&store, &socket, worker_beside(&under, own_uid()));
        (messages, node)
    };
    let (busy, busy_node) = served("busy");
    let leftover = sent(8 * DAY, "OWN001");
    put(&busy, &leftover, &plain);
    let since = sent(2 * DAY, "OWN001");
    put_in_day(&busy, &since, &plain);
    let busy_node = busy_node();
    // An account that is refused nothing lists any folder.
    let (unlisted, unlisted_node) = served("unlisted");
    let hidden = sent(2 * DAY, "OWN001");
    put_in_day(&unlisted, &hidden, &plain);
    let unjudged = left(unlisted.join(".read-OLD001"), &sent(8 * DAY, "PEER01"), 0);
    let shut = (own_uid() != 0).then(|| Shut::at(&unlisted.join(day(&hidden)), 0o000));
    let unlisted_node = unlisted_node();

    said_of(LATE, 2, PATIENCE).await;
    said_of(", 1 a week old", 1, PATIENCE).await;
    let left_goes = !at_top(&busy, &leftover) && in_day(&busy, &since);
    assert!(left_goes, "what a day outdates at the top goes");
    if shut.is_some() {
        let refused = said_of(REFUSED, 1, PATIENCE).await;
        assert!(
            refused[0].contains("couldn't be listed: ") && unjudged.is_file(),
            "a day it can't list is said, and nothing goes: {refused:?}"
        );
    }
    let all_stay = || {
        at_top(&messages, &newest)
            && at_top(&messages, &older)
            && in_day(&messages, &settled)
            && marker.is_file()
            && staged.is_file()
            && in_day(&in_days, &moved_long_ago)
            && days_marker.is_file()
    };
    assert!(all_stay(), "nothing is moved or let go");

    // An hour on each finds the same, and says no more of it.
    tokio::time::sleep(Duration::from_secs(61 * 60)).await;
    assert!(all_stay(), "nor an hour on");
    assert_eq!(
        said_of(LATE, 2, PATIENCE).await.len(),
        2,
        "each node whose newest is old says it once, not each hour"
    );

    // A day on from the first it stands yet, and each says it again.
    each_says_late_again_a_day_on(&messages, &newest, &moved_long_ago, shut.is_some()).await;

    // A message sent since shows the week is a week.
    let fresh = sent(HOUR, "OWN001");
    put(&messages, &fresh, &plain);
    let lines = said_of(", 3 a week old", 1, Duration::from_secs(61 * 60)).await;
    let line = &lines[0];
    assert!(
        line.contains(", 3 a week old") && line.contains(", 2 old markers"),
        "with a newer message there, what is a week old goes: {line}"
    );
    assert!(
        at_top(&messages, &fresh) && !at_top(&messages, &newest) && !marker.exists(),
        "and only that"
    );
    assert!(
        in_day(&in_days, &moved_long_ago) && days_marker.is_file(),
        "the mesh nothing newer came to is left as it was"
    );

    // With that one gone and an old one in its place, it says so again.
    fs::remove_file(messages.join(format!("{fresh}.json"))).expect("the newer is taken away");
    put(&messages, &sent(8 * DAY, "OWN001"), &plain);
    said_of(LATE, 7, Duration::from_secs(61 * 60)).await;

    for (stop, node) in [at_top_old, in_days_old, busy_node, unlisted_node] {
        let _ = stop.send(());
        node.await.expect("the node's task").expect("the node ends");
    }
}

// The node named at most sixteen unread markers a tidy, the first
// sixteen the folder listed, before asking which it had named already.
// A marker it can't read is left, so each hour listed the same sixteen,
// all named, and a seventeenth was never said: many at once is what a
// marker format the node can't read looks like, and the log showed
// sixteen and stopped. It names sixteen it hasn't yet at each tidy,
// each once, up to 256 in all.
#[tokio::test(start_paused = true)]
async fn a_node_names_sixteen_more_unread_markers_each_tidy_up_to_256() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let (messages, store) = mesh(dir.path());
    for marker in 0..260 {
        fs::write(messages.join(format!(".read-N{marker:05}")), "no id").expect("a marker");
    }
    let (stop, node) = alone_with(&store, &socket, worker_beside(dir.path(), own_uid()));

    let first = said_of(UNREAD, 16, PATIENCE).await;
    assert_eq!(first.len(), 16, "sixteen as it starts");
    let second = said_of(UNREAD, 17, Duration::from_secs(61 * 60)).await;
    assert_eq!(second.len(), 32, "sixteen more an hour on");
    let all = said_of(UNREAD, 256, Duration::from_secs(20 * 60 * 60)).await;
    tokio::time::sleep(Duration::from_secs(3 * 60 * 60)).await;
    let said = said_of(UNREAD, 256, PATIENCE).await;
    assert_eq!(said.len(), 256, "and no more of any past 256");
    let named: std::collections::BTreeSet<&String> = all.iter().collect();
    assert_eq!(named.len(), 256, "each is said once");

    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

/// What a node's line says of the files a tidy was refused.
const REFUSED: &str = "couldn't read, move or let go of";

/// A path whose mode a test set, its owner's to open again once this
/// is dropped, so a test that fails leaves nothing it can't remove.
struct Shut(PathBuf);

impl Shut {
    /// Sets `mode` on `path` until what this answers is dropped.
    fn at(path: &Path, mode: u32) -> Self {
        fs::set_permissions(path, fs::Permissions::from_mode(mode)).expect("its mode is set");
        Self(path.to_owned())
    }
}

impl Drop for Shut {
    fn drop(&mut self) {
        let _ = fs::set_permissions(&self.0, fs::Permissions::from_mode(0o755));
    }
}

// A tidy that was refused a file said nothing of it: a message it
// couldn't move, a staged write it couldn't unlink, each hour again.
// A marker it was refused the reading of it said "names no message",
// which sends whoever reads the log after the wrong fault. The node
// counts what it was refused and says the first with its reason, and
// keeps "names no message" for a marker it read. A refusal that
// stands, as each of these does until a hand mends it, was then said
// each hour for good, 24 lines a day of one fault: it is said once,
// and again only once what the node is refused changes.
#[tokio::test]
async fn a_tidy_says_what_it_was_refused_and_why() {
    // Its hours pass as the test asks for them, from before the node.
    tokio::time::pause();
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let (messages, store) = mesh(dir.path());

    // Its day's folder can't be made or opened: a file has the name.
    let unmoved = sent(7 * HOUR, "OWN001");
    put(&messages, &unmoved, &json!({}));
    fs::write(messages.join(day(&unmoved)), b"").expect("a file named as a day");
    // What only an account that is refused nothing can read or unlink.
    let refused_by_mode = own_uid() != 0;
    let shut = left(messages.join(".read-SHUT01"), &sent(8 * DAY, "PEER01"), 0);
    let writing = messages.join(".writing");
    fs::create_dir(&writing).expect("the folder writes are staged in");
    let stuck = left(writing.join("a.json.1.2"), "{}", 8 * DAY);
    let _shut = refused_by_mode.then(|| (Shut::at(&shut, 0o000), Shut::at(&writing, 0o555)));

    let (stop, node) = alone_with(&store, &socket, worker_beside(dir.path(), own_uid()));
    let lines = said_of(REFUSED, 1, PATIENCE).await;

    let line = &lines[0];
    let refused = if refused_by_mode { 3 } else { 1 };
    assert!(
        line.contains(&format!("{REFUSED} {refused} of its files")),
        "it counts what it was refused: {line}"
    );
    assert!(at_top(&messages, &unmoved), "what it couldn't move stays");
    if refused_by_mode {
        assert!(
            line.contains(".read-SHUT01") && line.contains("couldn't be read: "),
            "and says the first with its reason: {line}"
        );
        assert!(shut.is_file() && stuck.is_file(), "each is left");
        let said = crate::lines::said();
        assert!(
            !said.iter().any(|line| line.contains(UNREAD)),
            "a marker it couldn't read isn't said to name no message: {said:?}"
        );
    } else {
        assert!(
            line.contains(&day(&unmoved)) && line.contains("couldn't be opened: "),
            "and says the first with its reason: {line}"
        );
    }

    // An hour on the node tidies again, as the one it lets go shows,
    // and is refused the same: it says no more of it.
    put(&messages, &sent(8 * DAY, "OWN001"), &json!({}));
    said_of(", 1 a week old", 1, Duration::from_secs(61 * 60)).await;
    let standing = said_of(REFUSED, 1, PATIENCE).await;
    assert_eq!(standing.len(), 1, "what stands is said once: {standing:?}");
    // With the message's day a folder again it is refused one fewer.
    fs::remove_file(messages.join(day(&unmoved))).expect("the file named as a day goes");
    if refused_by_mode {
        let fewer = said_of(REFUSED, 2, Duration::from_secs(61 * 60)).await;
        assert!(
            fewer[1].contains(&format!("{REFUSED} 2 of its files")),
            "and it says what it is refused again once that changes: {fewer:?}"
        );
    }

    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// A harness swept the folder itself wherever it ran, and a node that
// tidies in its stead said so nowhere a session could read: a harness
// that stopped sweeping on every worker's link would leave the folder
// of a node from before the tidy to grow. A session asks, on the
// connection that holds its presence, and the node names each kind of
// file its own tidy clears. A node from before this says "not an
// ask", which this one never says to it, so those words tell a
// harness to go on sweeping. The answer is the store's own: the node
// answered all three from a list of its own whatever kept the mesh,
// so over a store that tidies nothing a harness stopped a sweep that
// nobody then did. Such a store names no kind.
#[tokio::test]
async fn a_node_tells_a_session_that_asks_what_it_tidies() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (files, memory) = (dir.path().join("files"), dir.path().join("memory"));
    for folder in [&files, &memory] {
        fs::create_dir(folder).expect("a folder for a node");
    }
    assert_eq!(
        told_what_it_tidies(&mesh(&files).1, &files).await,
        json!({"Ok": {"Tidies": {"kinds": ["messages", "markers", "staged"]}}}),
        "each kind of file the tidy of a mesh kept as files clears"
    );
    assert_eq!(
        told_what_it_tidies(&Memory::default(), &memory).await,
        json!({"Ok": {"Tidies": {"kinds": []}}}),
        "a store that tidies nothing names no kind"
    );
}

/// What a node over `store`, its sockets under `dir`, answers a
/// session that asks what it tidies on the connection that holds its
/// presence, once one that opens a connection with the ask is refused
/// in words of its own, one that names it bare in an old node's and
/// one that names anything in it as naming what the ask can't hold.
async fn told_what_it_tidies(store: &impl crate::store::Store, dir: &Path) -> Value {
    let socket = dir.join("mycelium").join("work.sock");
    let worker = dir.join("worker").join("socket");
    let (stop, node) = alone_with(store, &socket, worker_beside(dir, own_uid()));
    let answered = tokio::task::spawn_blocking(move || {
        let asked = json!({"Tidies": {}});
        let mut first = Client::connect(&worker).patient(PATIENCE);
        let refused = first.ask(&asked);
        let why = refused["Err"].as_str().unwrap_or_default();
        assert!(
            why.contains("opens with a presence or a watch") && !why.contains("not an ask"),
            "one that opens a connection is refused in words of its own: {refused}"
        );

        let mut present = Client::connect(&worker).patient(PATIENCE);
        let taken = present.ask(&json!({"Presence": {"presence": presence("01b2", "7WRKR1")}}));
        assert_eq!(taken, json!({"Ok": "Present"}));
        let unbraced = present.ask(&json!("Tidies"));
        assert!(
            unbraced["Err"]
                .as_str()
                .is_some_and(|why| why.contains("not an ask")),
            "an ask that isn't `{{\"Tidies\": {{}}}}` names no kind: {unbraced}"
        );
        // The yes is of the node's own folder, so one that names
        // another, or anything, isn't told it as though it had been read.
        let naming = present.ask(&json!({"Tidies": {"folder": "/elsewhere"}}));
        assert!(
            (naming["Err"].as_str()).is_some_and(|why| why.contains("names nothing")),
            "an ask that names anything is refused: {naming}"
        );
        present.ask(&asked)
    })
    .await
    .expect("the worker's run");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
    answered
}
