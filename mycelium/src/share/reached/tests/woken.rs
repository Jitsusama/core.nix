//! A wait's pause, ended as a ledger the wait reads moves: which
//! files moving end one, told by hand, and a ledger kept, heard by
//! the watch itself.

use std::io::Write as _;

use super::super::woken::Woken;
use super::*;

/// A hypha above [`QUEST`], whose README a wait counts.
const ABOVE: &str = "QEST-20261013-4UHC5Q";

/// A hypha the wait reads nothing of.
const BESIDE: &str = "QEST-20261026-IZH11J";

/// No time at all: a pause so long ends by what was told before it
/// was asked, and by nothing else.
const AT_ONCE: Duration = Duration::ZERO;

/// More moves than a wait keeps of what its watch tells it.
const MORE_THAN_KEPT: usize = 1 << 16;

/// How long the system's watch is given to tell of a ledger kept.
const HEARD_WITHIN: Duration = Duration::from_secs(60);

/// Where `places` keeps the ledger of hypha `id`.
fn ledger_of(places: &Places, id: &str) -> PathBuf {
    places.state.join("shared").join(format!("{id}.json"))
}

/// Adds to the journal under `places` a line that names hypha
/// `id`, as a keep of its ledger does, and answers the journal.
fn journal_gains(places: &Places, id: &str) -> PathBuf {
    let journal = ledger_of(places, id).with_file_name("ledgers.since");
    let line = format!("\n{{\"quest\":\"{id}\",\"follows\":1,\"line\":1,\"moved\":{{}}}}\n");
    let file = (fs::OpenOptions::new().append(true).create(true)).open(&journal);
    let mut file = file.expect("the journal opened");
    file.write_all(line.as_bytes()).expect("a line added");
    journal
}

/// Keeps in the ledger of [`QUEST`] under `places` that skiff holds
/// every file of it kestrel does, as a node keeps a worker's word.
fn skiff_holds_all(places: &Places) {
    let here = holds_here(places, QUEST, "kestrel");
    says_skiff_holds(places, here.expect("read"));
}

// A share that waits for a machine to hold a hypha looked four
// times a second and no sooner: the word it waited for, written a
// twentieth of a second after its first look, was read a quarter
// of a second on.
#[test]
fn a_waits_pause_ends_as_a_file_of_its_hyphas_ledger_moves() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let places = kestrel(dir.path());
    let (mut woken, tell) = Woken::told_by_hand(&places, QUEST, "skiff");
    let other = ledger_of(&places, BESIDE);
    tell.send(Some(other)).expect("told");
    let lock = ledger_of(&places, QUEST).with_extension("lock");
    tell.send(Some(lock)).expect("told");
    assert!(
        !woken.wait(AT_ONCE),
        "another hypha's ledger moved, and the lock of the wait's own, which every look \
         takes, and its pause ended for them"
    );
    tell.send(Some(ledger_of(&places, QUEST))).expect("told");
    assert!(
        woken.wait(AT_ONCE),
        "the ledger of the wait's own hypha moved, and its pause ran on"
    );
    let beside = ledger_of(&places, QUEST).with_extension("apart1");
    tell.send(Some(beside)).expect("told");
    assert!(
        woken.wait(AT_ONCE),
        "a file kept beside the ledger of the wait's own hypha moved, and its pause ran on"
    );
}

// A wait counts the README of each hypha above its own that the
// machine it waits for is served, each held in a ledger of its
// own.
#[test]
fn a_waits_pause_ends_as_the_ledger_of_a_hypha_above_its_own_moves() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let places = places(dir.path());
    put(places.record(ABOVE).join("README.md"), TOP);
    let child = format!("---\nparent: {ABOVE}\n---\n# Child\n");
    put(places.record(QUEST).join("README.md"), &child);
    places.offer(QUEST, &[]).expect("shared");
    let given = places.give_a_session("skiff", QUEST);
    given.expect("a session given");
    let (mut woken, tell) = Woken::told_by_hand(&places, QUEST, "skiff");
    tell.send(Some(ledger_of(&places, BESIDE))).expect("told");
    assert!(
        !woken.wait(AT_ONCE),
        "the ledger of a hypha that isn't above the wait's own moved, and its pause \
         ended for it"
    );
    tell.send(Some(ledger_of(&places, ABOVE))).expect("told");
    assert!(
        woken.wait(AT_ONCE),
        "the ledger of a hypha above the wait's own moved, and its pause ran on"
    );
}

// A node writes most of what moves in a ledger as a line of its one
// journal, whose moving names no hypha: the lines it gained do.
#[test]
fn a_waits_pause_ends_as_the_journal_gains_a_line_of_its_hypha() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let places = kestrel(dir.path());
    let (mut woken, tell) = Woken::told_by_hand(&places, QUEST, "skiff");
    let journal = journal_gains(&places, BESIDE);
    tell.send(Some(journal.clone())).expect("told");
    assert!(
        woken.wait(AT_ONCE),
        "the journal moved before the wait had heard how long it was, so the line may be \
         one of its own hypha, and its pause ran on"
    );
    journal_gains(&places, BESIDE);
    tell.send(Some(journal.clone())).expect("told");
    assert!(
        !woken.wait(AT_ONCE),
        "the journal gained a line of another hypha, and the pause ended for it"
    );
    journal_gains(&places, QUEST);
    tell.send(Some(journal)).expect("told");
    assert!(
        woken.wait(AT_ONCE),
        "the journal gained a line of the wait's own hypha, and its pause ran on"
    );
}

// A watch that lost what it heard says only that something moved.
#[test]
fn a_waits_pause_ends_as_its_watch_cant_say_what_moved() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let places = kestrel(dir.path());
    let (mut woken, tell) = Woken::told_by_hand(&places, QUEST, "skiff");
    tell.send(None).expect("told");
    assert!(
        woken.wait(AT_ONCE),
        "something moved that the watch couldn't name, which may be the wait's own \
         ledger, and its pause ran on"
    );
}

// A ledger written whole tells of its file three times over, and
// the one look that follows reads what all three left.
#[test]
fn what_moved_by_the_time_a_pause_ends_ends_no_pause_after_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let places = kestrel(dir.path());
    let (mut woken, tell) = Woken::told_by_hand(&places, QUEST, "skiff");
    for _ in 0..3 {
        tell.send(Some(ledger_of(&places, QUEST))).expect("told");
    }
    assert!(
        woken.wait(AT_ONCE),
        "the ledger of the wait's own hypha moved, and its pause ran on"
    );
    assert!(
        !woken.wait(AT_ONCE),
        "the look after that pause read what each telling left, and the pause after it \
         ended for one of them"
    );
}

// A wait rests by its node's pause, which is the one a ledger
// ends: a pause that slept its length alone took nothing of what
// its watch had told it.
#[test]
fn a_wait_through_the_node_rests_by_the_pause_its_ledgers_end() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let places = kestrel(dir.path());
    let (woken, tell) = Woken::told_by_hand(&places, QUEST, "skiff");
    let mut node = Node {
        woken,
        ..Node::new(dir.path().join("none.sock"))
    };
    let moved = || Some(ledger_of(&places, QUEST));
    let kept = (0..MORE_THAN_KEPT).take_while(|_| tell.try_send(moved()).is_ok());
    assert!(
        kept.count() < MORE_THAN_KEPT,
        "the control: a watch is told no more than is kept of what it tells"
    );
    Watching::pause(&mut node);
    assert!(
        tell.try_send(moved()).is_ok(),
        "the ledger of the wait's own hypha moved, and the pause of a wait through the \
         node took nothing of what its watch told: as much is kept as before it"
    );
}

// The watch itself: a ledger kept by any process on the machine,
// as a node keeps what a worker says it holds.
#[test]
fn a_ledger_kept_ends_the_pause_of_the_wait_that_reads_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let places = kestrel(dir.path());
    let mut woken = Woken::of(&places, QUEST, "skiff");
    skiff_holds_all(&places);
    assert!(
        woken.wait(HEARD_WITHIN),
        "skiff's holding was kept in the ledger the wait reads, and its pause ran its \
         whole length"
    );
}

// What a share's wait is made with: a watch of this machine's
// ledgers, for the hypha it waits on.
#[test]
fn a_wait_through_the_node_is_woken_as_the_ledger_it_reads_is_kept() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let places = kestrel(dir.path());
    let socket = dir.path().join("none.sock");
    let mut node = Node::woken_by(socket, &places, QUEST, "skiff");
    skiff_holds_all(&places);
    assert!(
        node.woken.wait(HEARD_WITHIN),
        "skiff's holding was kept in the ledger the wait reads, and the pause of a wait \
         through the node ran its whole length"
    );
}
