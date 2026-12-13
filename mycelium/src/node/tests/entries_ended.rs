//! The tests of what ends a follow that stands, which no clock
//! does: its session carried to another machine, after which the
//! reader here has no more to say of it, and its reader's own bad
//! end, said a second on at the latest whatever holds the reader's
//! error stream open.
//!
//! Each asker speaks the node's socket in JSON as written, and each
//! time that passes does so on a clock the case holds ([`passes`]),
//! as in `entries_followed.rs`, whose helpers these share.

use super::entries_followed::{QUIET_EVERY, follows};
use super::entries_said::{
    as_far_as, asks, entering, entries_of, entry, next, passes, reader_saying, rest,
    said_its_reader_failed, skiff, skiff_keeping,
};
use super::recalled::socket_in;
use super::*;

/// How long past a reader's bad end the node waits for the
/// reader's error stream to end, as the page has it.
const WHY_WITHIN: Duration = Duration::from_secs(1);

/// Leaves skiff's node in `dir` a reader that writes its process's
/// number to the file this answers, then says `lines` and then does
/// `then`, a shell's words: so the number is there to read once a
/// line of its has come.
fn numbered_reader_saying(dir: &Path, lines: &str, then: &str) -> PathBuf {
    let (number, says) = (dir.join("reader"), dir.join("says"));
    fs::write(&says, lines).expect("what it says is left");
    let then = format!(
        "echo $$ > '{}'; cat '{}'; {then}",
        number.display(),
        says.display()
    );
    reader_saying(dir, "", &then);
    number
}

/// Whether the reader that left its number at `number` is a process
/// still: one the node has ended, or whose end it has taken, is
/// none.
fn reader_is_there(number: &Path) -> bool {
    let number = fs::read_to_string(number).expect("the reader wrote its number");
    let number = number.trim().parse().expect("a process's number");
    let reader = rustix::process::Pid::from_raw(number).expect("a process's number");
    rustix::process::test_kill_process(reader).is_ok()
}

/// Has skiff's node in `dir` refuse an ask at once, and waits for
/// its refusal: the node has by then done all it had to do when the
/// ask came, and no clock was set on for it.
async fn refused_at_once(dir: &Path) {
    let mut refused = asks(dir, &entries_of("../s-a")).await;
    let refused = next(&mut refused).await;
    assert!(refused.get("Err").is_some(), "a refusal: {refused}");
}

// The harness's reader ends with status 1, a line on its error
// stream saying why, where it can't find its place in a log again:
// another stands where the one read was, or the log became shorter
// than what was read of it. A follow so ended is failed, after the
// entries its reader had said, in words that end with the reader's
// own last line, and the node's log says the same once and names no
// session: so its asker knows the log it read is no longer the one
// there, which a status alone told nobody.
#[tokio::test]
async fn a_reader_that_ends_badly_under_a_follow_fails_it_in_the_readers_own_last_words() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let first = entry("e1", 5);
    let then = "echo 'a line said before the last' >&2; \
                echo 'another log stands where the one read was' >&2; exit 1";
    reader_saying(dir.path(), &first, then);
    let _node = skiff(dir.path());

    let ask = json!({"Entries": {"session": "s-a", "after": "e0", "follow": true}});
    let (text, ended) = rest(&mut entering(dir.path(), &ask).await).await;
    assert_eq!(text, first, "the entry it said before it ended");
    let why = ended["Failed"].as_str().unwrap_or_default();
    assert!(
        why.ends_with(" ended as exit status: 1: another log stands where the one read was"),
        "failed in the reader's own last words: {ended}"
    );
    assert!(said_its_reader_failed(), "the log says a reader failed");
    let said = crate::lines::said();
    let failed = said
        .iter()
        .filter(|line| line.contains("a reader of entries failed"));
    assert_eq!(
        failed.collect::<Vec<_>>(),
        [&format!("a reader of entries failed: {why}")],
        "once, in the words its asker was told"
    );
}

// A session carried to another machine writes its log there from
// then on, so the reader here has no more to say of it, ever, and
// no clock ends a follow that stands: left so, its asker is said
// `Quiet` for as long as it stays, of a session that writes
// elsewhere, where a cut at 300 seconds had it ask again, over the
// link. So at each beat a follow that stands asks the record where
// its session runs: the beat after the record shows it on tern is a
// `Cut` after the last entry said whole, in words that say where it
// runs, and no `Quiet` comes after it. The reader is ended with it,
// and the asker that asks again as the `Cut` says is asked of tern,
// which no link reaches here.
#[tokio::test]
async fn a_follow_that_stands_is_cut_at_the_beat_after_its_session_is_carried_to_another_machine() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let first = entry("e1", 5);
    // It stays until the node lets go of its input.
    let number = numbered_reader_saying(dir.path(), &first, "cat > /dev/null");
    let store = Memory::default();
    let at = jiff::Timestamp::now().to_string();
    let here = json!({"session": "s-a", "addresses": ["QUAY"], "groups": [], "busy": true,
                      "state": "working", "at": at, "owner": {"pid": P4242}});
    store.start_here("s-a", here, true);
    let _node = skiff_keeping(dir.path(), &store);

    let mut said = entering(dir.path(), &follows("s-a")).await;
    assert_eq!(
        as_far_as(&mut said, &first).await,
        first,
        "what the log held"
    );
    passes(QUIET_EVERY).await;
    assert_eq!(
        next(&mut said).await,
        json!("Quiet"),
        "a beat, while the record shows the session here"
    );
    assert!(reader_is_there(&number), "and its reader stands");

    let there = json!({"session": "s-a", "addresses": ["QUAY"], "groups": [], "busy": true,
                       "state": "working", "at": at});
    store.start_elsewhere("s-a", "tern", there);
    listed_as(socket_in(dir.path()), "s-a", |one| one.machine == "tern").await;
    passes(QUIET_EVERY).await;
    assert_eq!(
        next(&mut said).await,
        json!({"Cut": {"after": "e1", "why": "that session runs on tern now: ask again after \
                                             this entry"}}),
        "the beat after its session was carried is the cut"
    );
    let after = tokio::time::timeout(PATIENCE, said.next_line()).await;
    let after = after.expect("the answer ends in time");
    assert_eq!(
        after.expect("the answer's end is read"),
        None,
        "and no `Quiet` follows: the answer has ended"
    );
    assert!(!reader_is_there(&number), "its reader was ended with it");
    assert!(!said_its_reader_failed(), "and the log says no failure");

    let again = json!({"Entries": {"session": "s-a", "after": "e1", "follow": true}});
    assert_eq!(
        next(&mut asks(dir.path(), &again).await).await,
        json!({"Err": "that session runs on tern: no link reaches tern now"}),
        "asked again after that entry, the follow is tern's to answer"
    );
}

// A follow that named no entry and was said none before its session
// was carried is cut naming none, in the words any such cut ends
// with: its asker asks for the whole, of the machine that has it.
#[tokio::test]
async fn a_follow_that_stands_and_was_said_no_entry_is_cut_naming_none_once_its_session_is_carried()
{
    let dir = tempfile::tempdir().expect("a temporary folder");
    let header = "{\"type\":\"header\",\"header\":{\"id\":\"s-a\"}}\n";
    reader_saying(dir.path(), header, "cat > /dev/null");
    let store = Memory::default();
    let _node = skiff_keeping(dir.path(), &store);

    let mut said = entering(dir.path(), &follows("s-a")).await;
    assert_eq!(as_far_as(&mut said, header).await, header, "the header");
    let at = jiff::Timestamp::now().to_string();
    let there = json!({"session": "s-a", "addresses": ["QUAY"], "groups": [], "busy": true,
                       "state": "working", "at": at});
    store.start_elsewhere("s-a", "tern", there);
    listed_as(socket_in(dir.path()), "s-a", |one| one.machine == "tern").await;
    passes(QUIET_EVERY).await;
    assert_eq!(
        next(&mut said).await,
        json!({"Cut": {"why": "that session runs on tern now: ask again"}}),
        "its first beat is the cut, with no entry named"
    );
}

// What a reader started may hold the reader's error stream open
// after it. A node that waits for that stream's end before it says
// a reader ended badly says `Quiet` to a follow that stands for as
// long as its asker stays: a dead reader then sounds like a session
// at rest. The reader has ended, so what it wrote is written: the
// node waits a second for the stream's end and then fails the
// follow with the last line the reader wrote there, and its log
// says so once. The case takes the reader's end from its number,
// which is no process's once the node has taken that end, and has
// the second pass on the clock it holds: the node has said so by
// the next ask it answers, so one that waits longer fails here.
#[tokio::test]
async fn a_reader_that_ended_badly_is_said_failed_a_second_on_though_its_error_stream_stays_open() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let first = entry("e1", 5);
    // What it leaves running holds its error stream and no other.
    let then = "echo 'another log stands where the one read was' >&2; \
                sleep 300 > /dev/null & exit 1";
    let number = numbered_reader_saying(dir.path(), &first, then);
    let _node = skiff(dir.path());

    let ask = json!({"Entries": {"session": "s-a", "after": "e0", "follow": true}});
    let mut said = entering(dir.path(), &ask).await;
    assert_eq!(
        as_far_as(&mut said, &first).await,
        first,
        "the entry it said before it ended"
    );
    // Nothing tells a case that the node has taken the reader's end,
    // so an ask the node refuses at once is made until the reader's
    // number is no process's.
    let taken = async {
        while reader_is_there(&number) {
            refused_at_once(dir.path()).await;
        }
    };
    tokio::time::timeout(PATIENCE, taken)
        .await
        .expect("the reader's end is taken");
    let failed = || crate::lines::said_holding("a reader of entries failed");
    // A node's clock counts whole milliseconds and rounds a time to
    // come up to the next, so one more has the second surely past.
    passes(WHY_WITHIN + Duration::from_millis(1)).await;
    refused_at_once(dir.path()).await;
    assert_eq!(failed().len(), 1, "a second past its end the log says so");
    let ended = next(&mut said).await;
    let why = ended["Failed"].as_str().unwrap_or_default();
    assert!(
        why.ends_with(" ended as exit status: 1: another log stands where the one read was"),
        "failed in the reader's own last words: {ended}"
    );
    assert_eq!(
        failed(),
        [format!("a reader of entries failed: {why}")],
        "once, in the words its asker was told"
    );
}
