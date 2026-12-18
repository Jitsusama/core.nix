//! The tests of a session's entries a link's end asks a node for
//! another machine: said the machine that made this one alone, by
//! this machine's own reader, a few at once apart from the person's
//! own, and refused every other asker in one fixed line before a
//! reader hears of it.
//!
//! Each asker here speaks JSON as written, on a connection the node
//! serves as it serves its socket's, so what a case holds is what a
//! link's end would read.

use super::makers::{BESIDE, Keeps, MAKER, a_machine};
use super::*;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt};
use tokio::net::UnixStream;

pub(super) mod as_session;
mod carried;
mod given_back;
mod looser;

/// What a node says on one connection, a line at a time.
type Said = tokio::io::Lines<BufReader<UnixStream>>;

/// The line a node refuses an ask for entries by that no maker of
/// its machine made over its link.
const ONLY_ITS_MAKER: &str =
    "only the machine that made this one is answered what its sessions wrote";

/// The line a node refuses an ask for entries over a link by while
/// it answers as many as it answers at once.
const BUSY: &str = "4 asks for a session's entries made over links are being answered here \
                    already, the most at once: ask again once one has ended";

/// The line a node refuses an ask to follow over a link by while it
/// answers as many of those as it follows at once.
const FOLLOWS_BUSY: &str = "8 asks to follow a session's entries made over links are being \
                            answered here already, the most at once: ask without following, \
                            and follow again once one has ended";

/// Skiff as a machine tern made and keeps as a worker, with nobody
/// working on it: the machine an ask over a link is put to.
pub(super) fn made_by_tern(dir: &Path) -> Shared<Memory> {
    a_machine(dir, Keeps::AsAWorker, false).0
}

/// Has the machine in `dir` read this process, which the kernel names as
/// the one at each connection's other end, as its end of a link, or as a
/// session's process where `a_sessions`.
pub(super) fn asks_as(dir: &Path, a_sessions: bool) {
    let pid = std::process::id();
    let process = dir.join("proc").join(pid.to_string());
    fs::create_dir_all(&process).expect("its folder is made");
    let status = if a_sessions {
        "Name:\tmycelium\nPPid:\t1\nNoNewPrivs:\t1\n"
    } else {
        "Name:\tmycelium\nPPid:\t30\n"
    };
    fs::write(process.join("status"), status).expect("its status is written");
    fs::write(
        process.join("cgroup"),
        "0::/user.slice/user-1000.slice/session-4.scope\n",
    )
    .expect("its group is written");
    let stat = format!("{pid} (x) S 1 1 1 0 -1 0 0 0 0 0 0 0 0 0 20 0 1 0 {pid}0 0\n");
    fs::write(process.join("stat"), stat).expect("its stat is written");
}

/// Gives `link` a reader of entries that keeps the line it is
/// handed as `asked` in `dir`, does `first`, a shell's words, and
/// says `lines` as they are.
fn reads(link: &mut Shared<Memory>, dir: &Path, first: &str, lines: &str) {
    let said = dir.join("said");
    fs::write(&said, lines).expect("what it says is left");
    let script = format!(
        "read -r ask; printf '%s\\n' \"$ask\" > '{}'; {first}; cat '{}'",
        dir.join("asked").display(),
        said.display()
    );
    link.entries = Arc::from(vec!["/bin/sh".to_owned(), "-c".to_owned(), script]);
}

/// The line a reader says of the entry `id`.
fn entry(id: &str) -> String {
    let line = json!({"type": "entry", "entry": {"type": "message", "id": id, "text": "tide"}});
    format!("{line}\n")
}

/// Asks `link` for the entries `asked` names as its link's end says
/// `from` asked, proven and made as given, on a connection of its
/// own, in the words an end writes, and answers what it says there.
pub(super) async fn asks(
    link: &Shared<Memory>,
    (from, proven, made): (&str, bool, bool),
    asked: Value,
) -> Said {
    let mut ask = json!({"from": from, "asked": asked});
    if proven {
        ask["proven"] = json!(true);
    }
    if made {
        ask["made"] = json!(true);
    }
    let (mut asking, answering) = UnixStream::pair().expect("a connection's two ends");
    tokio::spawn(serve(answering, link.clone()));
    asking
        .write_all(format!("{}\n", json!({"EntriesFor": ask})).as_bytes())
        .await
        .expect("the ask is written whole");
    BufReader::new(asking).lines()
}

/// The next line `said` holds, as JSON.
async fn next(said: &mut Said) -> Value {
    let line = tokio::time::timeout(PATIENCE, said.next_line())
        .await
        .expect("the node says a line in time")
        .expect("the node's line is read")
        .expect("the node says a line before it hangs up");
    serde_json::from_str(&line).expect("the node says JSON")
}

/// What `said` holds from here on: the bytes of each piece, in
/// order, and the line that ends them.
async fn rest(said: &mut Said) -> (String, Value) {
    let mut bytes = Vec::new();
    loop {
        let line = next(said).await;
        let Some(piece) = line.get("Out").and_then(Value::as_str) else {
            let text = String::from_utf8(bytes).expect("what the reader said is text");
            return (text, line);
        };
        bytes.extend(run::bytes(piece).expect("a piece is base64"));
    }
}

/// The line an agents' machine named skiff says first of entries it reads.
fn entering() -> Value {
    json!({"Ok": {"Entering": {"machine": "skiff"}}})
}

// A lead's terms of 10 December 2026 for a session's entries read
// across a link: the far node answers only the machine it reads as
// its maker, judged as a recall asked over a link is, whether a
// person works there or none does, and its own reader says them.
#[tokio::test]
async fn a_worker_machine_says_the_machine_that_made_it_a_sessions_entries() {
    for attended in [false, true] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (mut link, _) = a_machine(dir.path(), Keeps::AsAWorker, attended);
        asks_as(dir.path(), false);
        let lines = format!("{}{}", entry("e1"), entry("e2"));
        reads(&mut link, dir.path(), "true", &lines);
        // What the machine before this one said stays on the thread.
        let said_before = crate::lines::said().len();
        let asked = json!({"session": "s-a", "after": "e0"});
        let mut said = asks(&link, (MAKER, true, true), asked.clone()).await;
        assert_eq!(
            next(&mut said).await,
            entering(),
            "attended {attended}: its maker's ask is answered, this machine's reader reading"
        );
        let (text, ended) = rest(&mut said).await;
        assert_eq!(text, lines, "attended {attended}: each line, unchanged");
        assert_eq!(ended, json!("Ended"), "attended {attended}: then its end");
        let handed = fs::read_to_string(dir.path().join("asked")).expect("what it was handed");
        assert_eq!(
            serde_json::from_str::<Value>(&handed).expect("an ask is JSON"),
            asked,
            "attended {attended}: its reader is handed the ask as the node read it"
        );
        let told = "entries: \"tern\", the machine that made this one, is answered what";
        let said_since = crate::lines::said().split_off(said_before);
        assert!(
            said_since.iter().any(|line| line.contains(told)),
            "attended {attended}: and the log says a machine was answered, naming it"
        );
    }
}

// The fourth of those terms: an agents' machine never says the entries of
// the machine that made it, nor a machine beside it's, and no process of a
// session's reads another's by saying a link's words. The test above is the
// control: the same reader answers the maker's ask on the same machine. A
// session's process asking where a person works has no case here: there the
// node believes its own process, and each case's asker is the process the
// node runs in, so it is recall's case of it that holds the judging the two
// share.
#[tokio::test]
async fn entries_asked_over_a_link_are_refused_every_asker_but_the_maker() {
    /// How a case asks: what the machine keeps of its maker, whether a
    /// person works on it, whether a session's process asks in the
    /// link's end's place, and what the ask says of who asked.
    type Case = (&'static str, Keeps, bool, bool, (&'static str, bool, bool));
    let cases: [Case; 10] = [
        (
            "a room beside this one, key-proved",
            Keeps::AsAWorker,
            false,
            false,
            (BESIDE, true, false),
        ),
        (
            "the maker's name over a link no key proved",
            Keeps::AsAWorker,
            false,
            false,
            (MAKER, false, true),
        ),
        (
            "the maker's name, not said to have made this one",
            Keeps::AsAWorker,
            false,
            false,
            (MAKER, true, false),
        ),
        (
            "a session's process saying a link's words",
            Keeps::AsAWorker,
            false,
            true,
            (MAKER, true, true),
        ),
        (
            "a room beside this one, where a person works",
            Keeps::AsAWorker,
            true,
            false,
            (BESIDE, true, false),
        ),
        (
            "no key proved, where a person works",
            Keeps::AsAWorker,
            true,
            false,
            (MAKER, false, true),
        ),
        (
            "a machine that keeps no maker, where none works",
            Keeps::None,
            false,
            false,
            (MAKER, true, true),
        ),
        (
            "a machine that keeps no maker, where a person works",
            Keeps::None,
            true,
            false,
            (MAKER, true, true),
        ),
        (
            "the person's own machine, which an end said first it made",
            Keeps::AsNoWorker,
            true,
            false,
            (MAKER, true, true),
        ),
        (
            "the person's own machine, asked by a room it made",
            Keeps::AsNoWorker,
            true,
            false,
            (BESIDE, true, false),
        ),
    ];
    for (what, keeps, attended, a_sessions, asker) in cases {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (mut link, _) = a_machine(dir.path(), keeps, attended);
        asks_as(dir.path(), a_sessions);
        reads(&mut link, dir.path(), "true", &entry("e1"));
        let mut said = asks(&link, asker, json!({"session": "s-a"})).await;
        assert_eq!(
            next(&mut said).await,
            json!({"Err": ONLY_ITS_MAKER}),
            "{what}: refused in the one fixed line"
        );
        assert!(
            !dir.path().join("asked").exists(),
            "{what}: and no reader heard of it"
        );
    }
}

// Joel, 9 December 2026: «protect against thundering herds». A
// machine's maker follows a few sessions at a time; whatever else
// says the maker's words asks as many as it likes, and each runs a
// reader over a whole log. Four are answered at once and a fifth
// is refused at once, saying the count, never queued behind them;
// and they are four of their own, so nothing asked over a link
// takes a turn from the person's own login here.
#[tokio::test]
async fn a_machine_answers_four_asks_for_entries_over_links_at_once_and_refuses_a_fifth() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut link = made_by_tern(dir.path());
    asks_as(dir.path(), false);
    let (marks, go) = (dir.path().join("marks"), dir.path().join("go"));
    fs::create_dir(&marks).expect("a folder for each reader's mark");
    let waits = format!(
        "touch '{}'/$$; while [ ! -e '{}' ]; do sleep 0.05; done",
        marks.display(),
        go.display()
    );
    reads(&mut link, dir.path(), &waits, &entry("e1"));
    let asked = || json!({"session": "s-a"});
    let mut answering = Vec::new();
    for nth in 1..=4 {
        let mut said = asks(&link, (MAKER, true, true), asked()).await;
        assert_eq!(next(&mut said).await, entering(), "ask {nth} is answered");
        answering.push(said);
    }
    let begun = || fs::read_dir(&marks).map_or(0, Iterator::count);
    let waited = tokio::time::Instant::now();
    while begun() < 4 {
        assert!(waited.elapsed() < PATIENCE, "four readers begin in time");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    let mut fifth = asks(&link, (MAKER, true, true), asked()).await;
    assert_eq!(
        next(&mut fifth).await,
        json!({"Err": BUSY}),
        "a fifth is refused in a fixed line that says the count"
    );
    assert_eq!(begun(), 4, "and runs no reader");
    assert_eq!(
        link.entering.here.available_permits(),
        entries::HERE_AT_ONCE,
        "and none of the person's own turns here is taken by them"
    );
    fs::write(&go, "").expect("the readers are let answer");
    for mut said in answering {
        let (text, ended) = rest(&mut said).await;
        assert_eq!(
            (text, ended),
            (entry("e1"), json!("Ended")),
            "each is said whole"
        );
    }
    let waited = tokio::time::Instant::now();
    loop {
        let mut said = asks(&link, (MAKER, true, true), asked()).await;
        if next(&mut said).await == entering() {
            break;
        }
        assert!(
            waited.elapsed() < PATIENCE,
            "once they ended the next is answered"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

// Follows made over links take turns of their own as the person's
// own do here: the pages its maker's person keeps open hold eight
// readers at the most, never one of the four that read, and a ninth
// is refused at once in words of its own.
#[tokio::test]
async fn a_machine_answers_eight_follows_over_links_beside_four_reads_and_refuses_a_ninth() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut link = made_by_tern(dir.path());
    asks_as(dir.path(), false);
    reads(&mut link, dir.path(), "sleep 30", &entry("e1"));
    let read = || json!({"session": "s-a"});
    let follow = || json!({"session": "s-a", "follow": true});
    let mut answering = Vec::new();
    for nth in 1..=4 {
        let mut said = asks(&link, (MAKER, true, true), read()).await;
        assert_eq!(next(&mut said).await, entering(), "read {nth}");
        answering.push(said);
    }
    for nth in 1..=8 {
        let mut said = asks(&link, (MAKER, true, true), follow()).await;
        assert_eq!(next(&mut said).await, entering(), "follow {nth}");
        answering.push(said);
    }
    let mut ninth = asks(&link, (MAKER, true, true), follow()).await;
    assert_eq!(
        next(&mut ninth).await,
        json!({"Err": FOLLOWS_BUSY}),
        "a ninth follow is refused in words of its own"
    );
    let mut fifth = asks(&link, (MAKER, true, true), read()).await;
    assert_eq!(
        next(&mut fifth).await,
        json!({"Err": BUSY}),
        "and a fifth read as it was"
    );
}

// An ask over a link is held to what the person's own is, before a
// reader hears of it, and to this machine's sessions: the node asks
// no machine on, so a session the record shows elsewhere is refused,
// naming where it runs.
#[tokio::test]
async fn entries_asked_over_a_link_are_held_to_an_asks_shape_and_to_this_machines_sessions() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut link = made_by_tern(dir.path());
    asks_as(dir.path(), false);
    let maker = (MAKER, true, true);
    let mut said = asks(&link, maker, json!({"session": "s-a"})).await;
    assert_eq!(
        next(&mut said).await,
        json!({"Err": "this machine's node was given no reader of entries (--entries-with)"}),
        "a room given no reader says so"
    );
    reads(&mut link, dir.path(), "true", &entry("e1"));
    let mut said = asks(&link, maker, json!({"session": "../s-a"})).await;
    let refused = next(&mut said).await;
    let why = refused["Err"].as_str().unwrap_or_default();
    assert!(why.starts_with("a session is named by its id"), "{refused}");
    let mut said = asks(&link, maker, json!({"session": "s-a", "after": "e 1"})).await;
    let refused = next(&mut said).await;
    let why = refused["Err"].as_str().unwrap_or_default();
    assert!(
        why.starts_with("the entry to read after is named by its id"),
        "{refused}"
    );
    let far = on_quest("s-far", "FARAWY", MAKER, "busy", "QEST-20261128-TERNAA");
    link.lock().state.set_sessions(vec![far]);
    let mut said = asks(&link, maker, json!({"session": "s-far"})).await;
    assert_eq!(
        next(&mut said).await,
        json!({"Err": "that session runs on tern: a node asked over a link says the \
                       entries of its own machine's sessions alone"}),
        "a session elsewhere is refused, naming where, and no machine is asked on"
    );
    assert!(
        !dir.path().join("asked").exists(),
        "and no reader heard of any of them"
    );
}

// A page asked over a link is the person's own page: the reader of
// the machine that answers is handed how many of the last entries
// are wanted, before which and how light, as the far node said
// them, and the node that answers holds them to a page's shape
// itself, whatever the node that asked read of them.
#[tokio::test]
async fn a_page_of_entries_asked_over_a_link_is_handed_the_reader_as_said_and_held_to_its_shape() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut link = made_by_tern(dir.path());
    asks_as(dir.path(), false);
    reads(&mut link, dir.path(), "true", &entry("e7"));
    let maker = (MAKER, true, true);
    for (asked, why) in [
        (
            json!({"session": "s-a", "last": 2001}),
            "an ask for the last of a session's entries says how many, from 1 to 2000: the \
             most is `mycelium --realm work entries s-a --last 2000`",
        ),
        (
            json!({"session": "s-a", "before": "e9"}),
            "an ask for the entries before one says how many of the last it wants, from 1 to \
             2000: the most is `mycelium --realm work entries s-a --last 2000 --before e9`",
        ),
    ] {
        let mut said = asks(&link, maker, asked.clone()).await;
        assert_eq!(next(&mut said).await, json!({"Err": why}), "{asked}");
    }
    assert!(
        !dir.path().join("asked").exists(),
        "no reader heard of either"
    );

    let asked = json!({"session": "s-a", "last": 50, "before": "e9", "lean": true});
    let mut said = asks(&link, maker, asked.clone()).await;
    assert_eq!(next(&mut said).await, entering(), "a page in shape is read");
    let (text, ended) = rest(&mut said).await;
    assert_eq!((text, ended), (entry("e7"), json!("Ended")), "to its end");
    let handed = fs::read_to_string(dir.path().join("asked")).expect("what it was handed");
    assert_eq!(
        serde_json::from_str::<Value>(&handed).expect("an ask is JSON"),
        asked,
        "its reader is handed each word as the far node said it"
    );
}

// A reader that pages says so in a first line of its own, which
// names no entry. An agents' machine reads of a line only an entry's id, so
// the machine that made it is said that line first and as it is,
// and reads by it that a page follows.
#[tokio::test]
async fn a_readers_line_that_names_its_page_is_said_first_and_unchanged_over_a_link() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut link = made_by_tern(dir.path());
    asks_as(dir.path(), false);
    let page = "{\"type\":\"page\",\"last\":2}\n";
    let lines = format!("{page}{}{}", entry("e7"), entry("e8"));
    reads(&mut link, dir.path(), "true", &lines);

    let asked = json!({"session": "s-a", "last": 2});
    let mut said = asks(&link, (MAKER, true, true), asked).await;
    assert_eq!(next(&mut said).await, entering(), "the page is read");
    let (text, ended) = rest(&mut said).await;
    assert!(
        text.starts_with(page),
        "the page's line comes first: {text}"
    );
    assert_eq!((text, ended), (lines, json!("Ended")), "and all, unchanged");
}

/// The line an ask is refused by where its process isn't known to
/// be the one that connected.
const TAKEN: &str = "the process that asked can't be told from one that took its number since";

/// The ask for the entries of the session `s-a` that a link's end
/// says [`MAKER`] made over a link its key proved, as a line.
fn makers_ask() -> String {
    let ask = json!({"from": MAKER, "asked": {"session": "s-a"}, "proven": true, "made": true});
    format!("{}\n", json!({"EntriesFor": ask}))
}

// A reading of 10 December 2026: where a person works, a node said
// a session's entries to whatever process held the asker's number
// as the answer began, where the person's own ask is held to the
// process that connected. A process's number is taken again once it
// ends, so one that took a link's end's number could read a
// session's log. The first test of this file is the control: the
// same room answers the same words from a process that still is
// the one that connected.
#[tokio::test]
async fn entries_asked_over_a_link_are_held_to_the_process_that_asked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut link, _) = a_machine(dir.path(), Keeps::AsAWorker, true);
    asks_as(dir.path(), false);
    reads(&mut link, dir.path(), "true", &entry("e1"));
    let pid = std::process::id();
    let stat = dir.path().join(format!("proc/{pid}/stat"));
    let (asking, answering) = UnixStream::pair().expect("a connection's two ends");
    tokio::spawn(serve(answering, link.clone()));
    let mut said = BufReader::new(asking).lines();
    // A line the node answers at once, so it has read by now when
    // the process at its connection began.
    let asker = said.get_mut().get_mut();
    let unknown = asker.write_all(b"\"NoWordOfTheNodes\"\n").await;
    unknown.expect("a first line is written whole");
    let first = next(&mut said).await;
    assert!(first.get("Err").is_some(), "the node refuses it: {first}");
    // The number its end connected by is another process's by now:
    // one that began later.
    let later = format!("{pid} (x) S 1 1 1 0 -1 0 0 0 0 0 0 0 0 0 20 0 1 0 {pid}1 0\n");
    fs::write(&stat, later).expect("its stat is written again");
    let asker = said.get_mut().get_mut();
    let written = asker.write_all(makers_ask().as_bytes()).await;
    written.expect("the ask is written whole");
    assert_eq!(
        next(&mut said).await,
        json!({"Err": TAKEN}),
        "a process that took the asker's number is said nothing"
    );
    // When its end began can't be read as its connection is taken up.
    fs::remove_file(&stat).expect("its stat is gone");
    let (mut asking, answering) = UnixStream::pair().expect("a connection's two ends");
    tokio::spawn(serve(answering, link.clone()));
    let written = asking.write_all(makers_ask().as_bytes()).await;
    written.expect("the ask is written whole");
    let mut said = BufReader::new(asking).lines();
    assert_eq!(
        next(&mut said).await,
        json!({"Err": START_UNREAD}),
        "nor is one the node can't tell from such a process"
    );
    assert!(
        !dir.path().join("asked").exists(),
        "and no reader heard of either"
    );
}
