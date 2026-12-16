//! The sessions that name a hold, as a node tells its book of starts
//! each time it judges its sessions: kept on the hold's newest start,
//! eight at the most and each said once in the book's file, so a
//! session that runs on in a hold the book never started reads a
//! quest here by the start that began it.

use super::comes_back::{holds, keeping, stands_in};
use super::names_here::carried;
use super::reads_as_here::{TERN, asked_now, began, found, no, reads, the_persons, yes};
use super::*;

// And how a hold the node began ended, as it tells the book.
mod ended;
// And the first session to name a hold, told to who asked for it.
mod first;
// And what a node's daemon interface lists of the book's starts.
mod listed;
// And how the holds of relayed starts ended, as it says and is told.
mod relayed;

/// The hold on tern the book started, and one it never did.
const STARTED: &str = "7e4a0b12";
const ANOTHER: &str = "0f0f0f0f";

/// A hold an agent in the strict fence started.
const STRICTLY: &str = "5c1e77aa";

/// A start a strict agent asked now, as the book keeps one.
fn a_strict_agents() -> Value {
    asked_now(
        &json!({"Agent": "strict"}),
        &json!({"started_by": "KESTRL"}),
    )
}

/// Skiff's node and its store, its book holding the person's start
/// of [`STARTED`] on tern.
fn skiff_that_started(dir: &Path) -> (Shared<Memory>, Memory) {
    let (skiff, store) = skiff_woven(dir, &[]);
    began(&skiff, the_persons(), (TERN, STARTED));
    (skiff, store)
}

/// Has tern's link write `session`'s presence in `store`, at
/// `address` and naming [`STARTED`] as its hold.
fn names_it(store: &Memory, session: &str, address: &str) {
    let presence = carried(session, address, (TERN, STARTED, "QUAY01"));
    store.start_elsewhere(session, TERN, presence);
}

// A start's ask names no session it begins, since pi makes its own
// id. The session's presence names the hold, so the book learns it
// there, and a session carried on between two worker machines, whose
// new hold home never started, is found by the start that began it.
#[tokio::test]
async fn a_session_that_named_a_hold_the_book_started_reads_by_it_in_another_hold() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, store) = skiff_that_started(dir.path());
    assert!(
        !found(&skiff, ANOTHER, Some("s-wren")),
        "before any session names the hold, none is found by its start"
    );

    names_it(&store, "s-wren", "WREN01");
    skiff.read_sessions();

    assert!(
        found(&skiff, ANOTHER, Some("s-wren")),
        "the session that named the hold is found by its start, from a hold the book never started"
    );
    assert_eq!(
        reads(&skiff, ANOTHER, Some("s-wren")).await,
        yes(),
        "and reads by it, a start the person asked"
    );
    assert!(
        !found(&skiff, ANOTHER, Some("s-reed")),
        "and a session that named no hold of the book's is found by none"
    );
}

// No kept line is written again for a naming: the file says it once,
// on a line of its own, however often the node judges its sessions.
#[tokio::test]
async fn a_naming_is_said_in_the_books_file_once_on_a_line_of_its_own() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, store) = skiff_that_started(dir.path());
    names_it(&store, "s-wren", "WREN01");

    skiff.read_sessions();
    skiff.read_sessions();

    let book = fs::read_to_string(dir.path().join("starts.jsonl")).expect("a book");
    let namings: Vec<&str> = (book.lines())
        .filter(|line| line.contains("\"names\""))
        .collect();
    let line =
        format!(r#"{{"names":{{"machine":"{TERN}","held":"{STARTED}","session":"s-wren"}}}}"#);
    assert_eq!(
        namings,
        [line],
        "one line, with the hold and the session that names it: {book}"
    );
}

// The tests that take a start's line from the book's file pass over
// a naming's line and a first session's by how each opens, so the
// lines the node writes must open so: this holds that reader and
// the node's writer together.
#[tokio::test]
async fn the_tests_reader_of_starts_passes_over_a_naming_as_the_node_writes_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, store) = skiff_that_started(dir.path());
    names_it(&store, "s-wren", "WREN01");

    skiff.read_sessions();

    let book = fs::read_to_string(dir.path().join("starts.jsonl")).expect("a book");
    let named = |line: &&str| line.contains("\"names\"");
    assert_eq!(
        book.lines().filter(named).count(),
        1,
        "wanted one naming in the file, as the node writes it: {book}"
    );
    let first = |line: &&str| line.contains("\"first\"");
    assert_eq!(
        book.lines().filter(first).count(),
        1,
        "wanted one first session in the file, as the node writes it: {book}"
    );
    let read: Vec<&str> = starts_said(&book).collect();
    assert_eq!(
        read.len() + 2,
        book.lines().count(),
        "wanted two lines passed over, the naming's and the first's: {book}"
    );
    let passed_over = |line: &&str| named(line) || first(line);
    assert_eq!(
        read.iter().copied().filter(passed_over).count(),
        0,
        "wanted neither among the lines read as starts: {read:?}"
    );
}

// A program held may begin a session anew without leaving its hold,
// so a start keeps each session that names its hold, eight at the
// most. The ninth is kept nowhere, and the log says so once.
#[tokio::test]
async fn a_hold_keeps_eight_sessions_and_the_ninth_is_said_once_in_the_log() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, store) = skiff_that_started(dir.path());
    let sessions: Vec<String> = (1..=9).map(|one| format!("s-{one}")).collect();
    for (at, session) in sessions.iter().enumerate() {
        names_it(&store, session, &format!("WREN{at:02}"));
    }

    skiff.read_sessions();
    skiff.read_sessions();

    let mut unkept = Vec::new();
    for session in &sessions {
        if !found(&skiff, ANOTHER, Some(session.as_str())) {
            unkept.push(session.as_str());
        }
    }
    let [ninth] = unkept.as_slice() else {
        panic!("eight of the nine are found by the start and one is not: {unkept:?}")
    };
    let ninth = *ninth;
    assert_eq!(
        reads(&skiff, ANOTHER, Some(ninth)).await,
        yes(),
        "the ninth, found by no start, reads as a session none names"
    );
    let said = crate::lines::said_holding("keeps eight sessions for a hold");
    let owed = format!(
        "tern's hold {STARTED} is named by the session {ninth:?}, and skiff's book of starts \
         keeps eight sessions for a hold and keeps these eight for it already. {ninth:?} is \
         found by no start of this book once it runs in another hold, until skiff brings it \
         in or back. This is said once of each hold while this node runs."
    );
    assert_eq!(said, [owed], "said once, over two judgements");
}

// The book's file may take no line: its disk full, its folder gone.
// The session is kept on its start all the same while the node runs,
// and the log says once what failed and what follows from it.
#[tokio::test]
async fn a_naming_the_file_cant_be_told_is_said_once_with_what_follows_and_kept_meanwhile() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, store) = skiff_that_started(dir.path());
    let file = dir.path().join("starts.jsonl");
    fs::remove_file(&file).expect("the book's file out of the way");
    fs::create_dir(&file).expect("a folder where the book's file stood");
    names_it(&store, "s-wren", "WREN01");

    skiff.read_sessions();
    skiff.read_sessions();

    assert!(
        found(&skiff, ANOTHER, Some("s-wren")),
        "the session is found by its start though the file took no line"
    );
    let said = crate::lines::said_holding("naming of a hold isn't kept");
    let [line] = said.as_slice() else {
        panic!("wanted one line over two judgements, of the one naming: {said:?}")
    };
    let opens = format!(
        "a session's naming of a hold isn't kept in {}: ",
        file.display()
    );
    assert!(
        line.starts_with(&opens),
        "wanted the line to open with what failed and where, {opens:?}: {line}"
    );
    let ends = ". The start keeps it while this node runs, and the file says it when it is next \
                written whole";
    assert!(
        line.ends_with(ends),
        "wanted the line to end on what follows, {ends:?}: {line}"
    );
}

// A parked session's process has gone and its holder keeps its
// window: its presence names the hold by the wake file that holder
// gave it, and the book keeps it on that hold's start as it would
// one that runs.
#[tokio::test]
async fn a_parked_sessions_presence_names_its_hold_to_the_book() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = keeping(dir.path(), &store);
    began(&skiff, a_strict_agents(), ("skiff", STRICTLY));
    holds(dir.path(), STRICTLY, &json!({}));
    let parked = json!({"state": "parked"});
    stands_in(
        &store,
        dir.path(),
        ("s-parked", "PARK01"),
        STRICTLY,
        &parked,
    );

    skiff.read_sessions();

    assert_eq!(
        reads(&skiff, ANOTHER, Some("s-parked")).await,
        no("that hold was started strict"),
        "the strict start of the hold it is parked in keeps it"
    );
}

// A presence is its writer's word. One written under another
// session's id, naming a hold started strict, leaves that session
// read as before, by the hold it named first, and the log says once
// that nothing was changed.
#[tokio::test]
async fn a_presence_under_a_sessions_id_naming_a_strict_hold_strictens_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, store) = skiff_that_started(dir.path());
    began(&skiff, a_strict_agents(), (TERN, STRICTLY));
    names_it(&store, "s-wren", "WREN01");
    skiff.read_sessions();

    let forged = carried("s-wren", "WREN01", (TERN, STRICTLY, "QUAY01"));
    store.start_elsewhere("s-wren", TERN, forged);
    skiff.read_sessions();
    skiff.read_sessions();

    assert_eq!(
        reads(&skiff, ANOTHER, Some("s-wren")).await,
        yes(),
        "the session reads by the hold it named first, whatever its presence names now"
    );
    let said = crate::lines::said_holding("which it named before");
    let owed = format!(
        "the session \"s-wren\" names tern's hold {STRICTLY}, and this node's book of \
         starts keeps it on a start of tern's hold {STARTED}, which it named before, and on \
         no start of tern's hold {STRICTLY}, whose newest start doesn't say it brought \
         \"s-wren\" in or back. Nothing was changed: \"s-wren\" is found by the starts \
         that keep it and by those of the hold it is asked in. This is said once of each \
         session while this node holds its presence."
    );
    assert_eq!(said, [owed], "said once, over two judgements");
}

// A session that ended leaves a presence naming a process that has
// gone, and a later hold's program may be given that number. Such a
// presence names no hold to the book, so the session it is of is
// kept by no start of the hold that has its number now.
#[tokio::test]
async fn a_dead_presence_whose_number_a_later_hold_was_given_names_no_hold_to_the_book() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = keeping(dir.path(), &store);
    began(&skiff, a_strict_agents(), ("skiff", STRICTLY));
    holds(dir.path(), STRICTLY, &json!({}));
    // Ended and not parked: its process has gone, and it names no
    // wake file.
    let ended = json!({"state": "listening", "wake": null});
    stands_in(&store, dir.path(), ("s-gone", "GONE01"), STRICTLY, &ended);

    skiff.read_sessions();

    assert!(
        !found(&skiff, ANOTHER, Some("s-gone")),
        "no start keeps a session by the number its dead presence names"
    );
    assert_eq!(
        reads(&skiff, ANOTHER, Some("s-gone")).await,
        yes(),
        "so the strict start of that hold makes the session no stricter"
    );
}
