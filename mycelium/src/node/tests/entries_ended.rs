//! The tests of what ends a follow that stands, which no clock
//! does: its session carried to another machine, after which the
//! reader here has no more to say of it; its reader's own bad end,
//! said a second on at the latest whatever holds the reader's
//! error stream open or writes on it, in the reader's last words
//! to its asker and in none of them to the log; and an asker that
//! reads nothing, whose connection the node asks to hold the least.
//!
//! Each asker speaks the node's socket in JSON as written, and each
//! time that passes does so on a clock the case holds ([`passes`]),
//! as in `entries_followed.rs`, whose helpers these share. Until a
//! case holds it the node's beat runs on the machine's own, so how
//! an answer ends is read past each beat said before its end
//! ([`past_each_quiet`]).

use super::entries_followed::{QUIET_EVERY, afar, entering_afar, follows};
use super::entries_said::{
    Said, as_far_as, asks, entering, entries_of, entry, next, passes, reader_saying, rest,
    said_its_reader_failed, skiff, skiff_keeping,
};
use super::recalled::{Node, socket_in};
use super::*;

/// The most lines the connection of an asker that reads nothing
/// takes before the node's write to it waits, with room, as the
/// page has it: as Linux gives what the node asks, it takes 6,
/// and a system that gives the 256 bytes asked takes 28.
const UNTAKEN_MOST: usize = 32;

/// The most beats a case passes for an asker that reads nothing
/// before it says the node never hung up on it: more than the
/// lines a connection takes as it comes, 278 on Linux and 1,020
/// on a Mac, so a node that asked nothing of its end is still
/// hung up on here, and fails its case by the lines counted.
const BEATS_MOST: usize = 2048;

/// What a reader here says last on its error stream, as the
/// harness's does where another log stands in the one it read.
const LAST_WORDS: &str = "another log stands where the one read was";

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

/// The line `said` holds next that is no `Quiet`, and how many
/// `Quiet` came before it. A busy machine has the node say a beat
/// no case set its clock on for, so a case holds how an answer
/// ends, and that a beat came first, never how many did. The
/// whole wait is one patience long: an answer that only beats, as
/// a follow never cut or a reader never said failed would have it,
/// fails its case where it would hold it for good.
async fn past_each_quiet(said: &mut Said) -> (usize, Value) {
    let mut beats = 0;
    let ended = async {
        loop {
            let line = next(said).await;
            if line != json!("Quiet") {
                return line;
            }
            beats += 1;
        }
    };
    let line = tokio::time::timeout(PATIENCE, ended).await;
    let line = line.unwrap_or_else(|_| panic!("{beats} beats, and the answer said nothing else"));
    (beats, line)
}

/// What the log on this thread says of a reader that `failed`, the
/// line its asker was told: once, how the reader ended, and none
/// of the reader's own words, `words`, which the line ends with.
fn logged_without(failed: &str, words: &str) {
    let how = failed.strip_suffix(&format!(": {words}"));
    let how = how.unwrap_or_else(|| panic!("failed in the reader's own last words: {failed}"));
    assert_eq!(
        crate::lines::said_holding("a reader of entries failed"),
        [format!("a reader of entries failed: {how}")],
        "the log says once how the reader ended, and none of its words"
    );
}

/// Follows `ask` on skiff's node in `dir`, whose reader says a
/// header and no entry and stays, and has the record show the
/// session on tern before that answer's first beat, which then
/// passes. Answers the node, how many `Quiet` the answer said and
/// the line after them.
async fn carried_before_its_first_beat(dir: &Path, ask: &Value) -> (Node, usize, Value) {
    let header = "{\"type\":\"header\",\"header\":{\"id\":\"s-a\"}}\n";
    reader_saying(dir, header, "cat > /dev/null");
    let store = Memory::default();
    let node = skiff_keeping(dir, &store);

    let mut said = entering(dir, ask).await;
    assert_eq!(as_far_as(&mut said, header).await, header, "the header");
    let at = jiff::Timestamp::now().to_string();
    let there = json!({"session": "s-a", "addresses": ["QUAY"], "groups": [], "busy": true,
                       "state": "working", "at": at});
    store.start_elsewhere("s-a", "tern", there);
    listed_as(socket_in(dir), "s-a", |one| one.machine == "tern").await;
    passes(QUIET_EVERY).await;
    let (beats, ended) = past_each_quiet(&mut said).await;
    (node, beats, ended)
}

// The harness's reader ends with status 1, a line on its error
// stream saying why, where it can't find its place in a log again:
// another stands where the one read was, or the log became shorter
// than what was read of it. A follow so ended is failed, after the
// entries its reader had said, in words that end with the reader's
// own last line, so its asker knows the log it read is no longer
// the one there, which a status alone told nobody. The node's log
// says once how the reader ended, in none of the reader's words,
// and names no session.
#[tokio::test]
async fn a_reader_that_ends_badly_under_a_follow_fails_it_in_the_readers_own_last_words() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let first = entry("e1", 5);
    let then = format!("echo 'a line said before the last' >&2; echo '{LAST_WORDS}' >&2; exit 1");
    reader_saying(dir.path(), &first, &then);
    let _node = skiff(dir.path());

    let ask = json!({"Entries": {"session": "s-a", "after": "e0", "follow": true}});
    let (text, ended) = rest(&mut entering(dir.path(), &ask).await).await;
    assert_eq!(text, first, "the entry it said before it ended");
    let why = ended["Failed"].as_str().unwrap_or_default();
    assert!(
        why.ends_with(&format!(" ended as exit status: 1: {LAST_WORDS}")),
        "failed in the reader's own last words: {ended}"
    );
    assert!(said_its_reader_failed(), "the log says a reader failed");
    logged_without(why, LAST_WORDS);
}

// A session carried to another machine writes its log there from
// then on, so the reader here has no more to say of it, ever, and
// no clock ends a follow that stands: left so, its asker is said
// `Quiet` for as long as it stays, of a session that writes
// elsewhere, where a cut at 300 seconds had it ask again, over the
// link. So after each beat a follow that stands asks the record
// where its session runs: once the record shows it on tern the
// beat is said and then a `Cut` after the last entry said whole,
// in words that say where it runs, and nothing comes after it. The
// reader is ended with it, and the asker that asks again as the
// `Cut` says is asked of tern, which no link reaches here.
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
    let (beats, cut) = past_each_quiet(&mut said).await;
    assert_eq!(
        cut,
        json!({"Cut": {"after": "e1", "why": "that session runs on tern now: ask again after \
                                             this entry"}}),
        "at the beat after its session was carried the follow is cut"
    );
    assert!(beats > 0, "once that beat was said, never in its place");
    let after = tokio::time::timeout(PATIENCE, said.next_line()).await;
    let after = after.expect("the answer ends in time");
    assert_eq!(
        after.expect("the answer's end is read"),
        None,
        "and nothing follows: the answer has ended"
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

// The corner a cut in the beat's place left: a session carried
// before its follow's first beat, the follow having named no entry
// and been said none. `mycelium entries --follow` asks again at a
// `Cut` only where the `Cut` names an entry past the one it asked
// after or its answer said `Quiet`, and otherwise ends 75, saying
// why: a `Cut` said with no `Quiet` before it met neither here. So
// the beat is said and then the `Cut`, naming none, in the words
// any such cut ends with. The command's own rule is met, it asks
// again for the whole, and that ask goes the road any ask takes
// for a session the record shows on another machine: over the
// link to tern, which none reaches here.
#[tokio::test]
async fn a_follow_carried_before_its_first_beat_is_said_quiet_and_then_cut_naming_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let asked = follows("s-a");
    let (_node, beats, cut) = carried_before_its_first_beat(dir.path(), &asked).await;
    assert_eq!(
        cut,
        json!({"Cut": {"why": "that session runs on tern now: ask again"}}),
        "cut with no entry named"
    );
    assert!(
        beats > 0,
        "its answer said `Quiet` before the `Cut`, which the command asks again by"
    );
    assert_eq!(
        next(&mut asks(dir.path(), &asked).await).await,
        json!({"Err": "that session runs on tern: no link reaches tern now"}),
        "asked again as the `Cut` says, the follow goes the road an ask over a link takes"
    );
}

// And one that named an entry and was said none is cut after the
// entry it named, as a follow past its time over a link is: its
// asker asks again after that entry, of tern.
#[tokio::test]
async fn a_follow_carried_that_was_said_no_entry_is_cut_after_the_entry_it_named() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let asked = json!({"Entries": {"session": "s-a", "after": "e7", "follow": true}});
    let (_node, beats, cut) = carried_before_its_first_beat(dir.path(), &asked).await;
    assert_eq!(
        cut,
        json!({"Cut": {"after": "e7", "why": "that session runs on tern now: ask again after \
                                             this entry"}}),
        "cut after the entry the ask named"
    );
    assert!(beats > 0, "once the beat was said");
}

// What a reader started may hold the reader's error stream open
// after it. A node that waits for that stream's end before it says
// a reader ended badly says `Quiet` to a follow that stands for as
// long as its asker stays: a dead reader then sounds like a session
// at rest. The reader has ended, so what it wrote is written: the
// node waits a second for the stream's end and then fails the
// follow with the last line the reader wrote there, and its log
// says once how it ended. The case takes the reader's end from its
// number, which is no process's once the node has taken that end,
// and has the second pass on the clock it holds: the node has said
// so by the next ask it answers, so one that waits longer fails
// here.
#[tokio::test]
async fn a_reader_that_ended_badly_is_said_failed_a_second_on_though_its_error_stream_stays_open() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let first = entry("e1", 5);
    // What it leaves running holds its error stream and no other.
    let then = format!("echo '{LAST_WORDS}' >&2; sleep 300 > /dev/null & exit 1");
    let number = numbered_reader_saying(dir.path(), &first, &then);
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
        why.ends_with(&format!(" ended as exit status: 1: {LAST_WORDS}")),
        "failed in the reader's own last words: {ended}"
    );
    logged_without(why, LAST_WORDS);
}

// What a reader left behind may write on the reader's error stream
// without end, as well as hold it. A reading that takes all the
// stream has before it looks at the time never looks while the
// stream always has more: the follow is never failed, and its turn
// is held for good. So the time is looked at first. The reader
// here says its last words, leaves `yes` writing empty lines there
// and ends 1, beside seven follows that hold every other turn: the
// follow is failed within a case's patience, in the reader's own
// last words, whose place no line that holds nothing takes, and a
// follow asked then is answered, on the turn the failed one held.
#[tokio::test]
async fn a_reader_that_ended_badly_is_left_though_what_it_left_writes_on_its_error_stream_for_good()
{
    let dir = tempfile::tempdir().expect("a temporary folder");
    let first = entry("e1", 5);
    // Asked after an entry it stays, as it is by the seven, and by
    // the one asked once the eighth has failed.
    let then = format!(
        "case \"$ask\" in *'\"after\"'*) cat > /dev/null ;; esac; \
         echo '{LAST_WORDS}' >&2; yes '' >&2 & exit 1"
    );
    reader_saying(dir.path(), &first, &then);
    let _node = skiff(dir.path());
    let stays = json!({"Entries": {"session": "s-a", "after": "e1", "follow": true}});
    let mut held = Vec::new();
    for _ in 0..7 {
        held.push(entering(dir.path(), &stays).await);
    }

    let mut said = entering(dir.path(), &follows("s-a")).await;
    assert_eq!(
        as_far_as(&mut said, &first).await,
        first,
        "the entry it said before it ended"
    );
    let (_, ended) = past_each_quiet(&mut said).await;
    let why = ended["Failed"].as_str().unwrap_or_default();
    assert!(
        why.ends_with(&format!(" ended as exit status: 1: {LAST_WORDS}")),
        "failed in the reader's own last words: {ended}"
    );
    // Refused, were the turn held still: seven others are.
    held.push(entering(dir.path(), &stays).await);
}

// A reader's last line on its error stream is the reader's own
// words, and may name a session or quote what a session wrote: a
// reader that can't read a line of a log may say the line. Its
// asker is told them, whose session it is. The node's log, which
// others read, says how the reader ended, by its status or by the
// signal that ended it, and no word of the reader's.
#[tokio::test]
async fn the_log_says_how_a_reader_ended_and_none_of_the_words_its_asker_is_told() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let first = entry("e1", 5);
    let words = "session s-a: no entry is read of {\"id\":\"e2\",\"text\":\"a word it wrote\"}";
    reader_saying(
        dir.path(),
        &first,
        &format!("echo '{words}' >&2; kill -TERM $$"),
    );
    let _node = skiff(dir.path());

    let (text, ended) = rest(&mut entering(dir.path(), &follows("s-a")).await).await;
    assert_eq!(text, first, "the entry it said before it ended");
    let why = ended["Failed"].as_str().unwrap_or_default();
    assert!(
        why.ends_with(&format!(" ended as signal: 15 (SIGTERM): {words}")),
        "its asker is told how it ended and its own last words: {ended}"
    );
    logged_without(why, words);
    let said = crate::lines::said();
    let told = |line: &String| line.contains("s-a") || line.contains("a word it wrote");
    assert!(
        !said.iter().any(told),
        "the log holds neither the session the reader named nor the entry it quoted: {said:?}"
    );
}

// A reader may write as much as it likes on its error stream: the
// node reads it as it comes, so the reader never waits on the
// node, and keeps of it a line's last 256 bytes and no more. Those
// are what a reader that ended badly is said to have failed with,
// and where they are the end of a longer line they open with
// `...`, so nobody reads them as the line whole. The reader here
// writes one line of a mebibyte and its last words, sixteen times
// what a pipe holds: left unread it would never end.
#[tokio::test]
async fn a_readers_last_words_are_the_last_256_bytes_of_its_line_and_say_where_they_were_cut() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let first = entry("e1", 5);
    let last = " and then its own last words";
    let then = format!("head -c 1048576 /dev/zero | tr '\\0' 'x' >&2; echo '{last}' >&2; exit 1");
    reader_saying(dir.path(), &first, &then);
    let _node = skiff(dir.path());

    let (text, ended) = rest(&mut entering(dir.path(), &follows("s-a")).await).await;
    assert_eq!(text, first, "the entry it said before it ended");
    let kept = format!("{}{last}", "x".repeat(256 - last.len()));
    let why = ended["Failed"].as_str().unwrap_or_default();
    assert!(
        why.ends_with(&format!(" ended as exit status: 1: ...{kept}")),
        "failed in the mark of a line cut and that line's last 256 bytes: {ended}"
    );
}

// The second holds every ask for entries, not a follow that stands
// alone: a read made over a link whose reader ended badly, with
// its error stream held open, waited for that stream until its
// 300 seconds. It is failed within a case's patience.
#[tokio::test]
async fn a_read_over_a_link_whose_reader_ended_badly_is_failed_though_its_error_stream_stays_open()
{
    let dir = tempfile::tempdir().expect("a temporary folder");
    let first = entry("e1", 5);
    let then = format!("echo '{LAST_WORDS}' >&2; sleep 300 > /dev/null & exit 1");
    reader_saying(dir.path(), &first, &then);
    let link = afar(dir.path());

    let mut said = entering_afar(&link, json!({"session": "s-a", "after": "e0"})).await;
    let (text, ended) = rest(&mut said).await;
    assert_eq!(text, first, "the entry it said before it ended");
    let why = ended["Failed"].as_str().unwrap_or_default();
    assert!(
        why.ends_with(&format!(" ended as exit status: 1: {LAST_WORDS}")),
        "failed in the reader's own last words: {ended}"
    );
}

// An asker that leaves within that second is told nothing, having
// gone. The log says the failure all the same once the second has
// passed: that a reader failed is the machine's to know, whoever
// stayed to hear it.
#[tokio::test]
async fn a_reader_that_ended_badly_is_said_to_have_in_the_log_though_its_asker_left_meanwhile() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let first = entry("e1", 5);
    let then = format!("echo '{LAST_WORDS}' >&2; sleep 300 > /dev/null & exit 1");
    let number = numbered_reader_saying(dir.path(), &first, &then);
    let _node = skiff(dir.path());

    let mut said = entering(dir.path(), &follows("s-a")).await;
    assert_eq!(
        as_far_as(&mut said, &first).await,
        first,
        "the entry it said before it ended"
    );
    let taken = async {
        while reader_is_there(&number) {
            refused_at_once(dir.path()).await;
        }
    };
    tokio::time::timeout(PATIENCE, taken)
        .await
        .expect("the reader's end is taken");
    drop(said);
    passes(WHY_WITHIN + Duration::from_millis(1)).await;
    refused_at_once(dir.path()).await;
    assert_eq!(
        crate::lines::said_holding("a reader of entries failed").len(),
        1,
        "a second past its end the log says so, its asker gone"
    );
}

// Only a bad end is waited on: a reader that ended well is said to
// have, at once, whatever it left holding its error stream.
#[tokio::test]
async fn a_reader_that_ended_well_is_said_to_have_though_its_error_stream_stays_open() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let first = entry("e1", 5);
    reader_saying(dir.path(), &first, "sleep 300 > /dev/null &");
    let _node = skiff(dir.path());

    let (text, ended) = rest(&mut entering(dir.path(), &follows("s-a")).await).await;
    assert_eq!(
        (text, ended),
        (first, json!("Ended")),
        "what it said, and that it ended well"
    );
    assert!(!said_its_reader_failed(), "and the log says no failure");
}

// A node learns that a line was not taken only as its own write of
// it waits, and a write waits only once the connection holds no
// more. As a connection comes it takes 278 of the node's `Quiet`,
// so an asker that stayed and read nothing of a session at rest
// kept its turn for 70 minutes. The node's end of a follow that
// stands asks to hold the least it may. The asker here reads
// nothing while a beat passes again and again on the clock the
// case holds, until the log says it was hung up on. How many
// beats that takes is held to nothing: a beat the case passes is
// a line only where the node's task had its turn before the next,
// and how many lines a connection takes is its system's. What is
// held is what the connection took, counted once it has been: 32
// lines at the most, that its reader reads here and then each
// beat. The log names it by what it asked, after no entry.
#[tokio::test]
async fn an_asker_that_reads_nothing_of_a_follow_at_rest_is_hung_up_on_few_lines_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    // It says nothing, and stays until the node lets go of its input.
    reader_saying(dir.path(), "", "cat > /dev/null");
    let _node = skiff(dir.path());

    let mut said = asks(dir.path(), &follows("s-a")).await;
    let hung_up = || crate::lines::said_holding("hung up on");
    let mut beats = 0;
    while hung_up().is_empty() {
        beats += 1;
        assert!(
            beats <= BEATS_MOST,
            "{beats} beats, and the asker that read nothing was never hung up on"
        );
        passes(QUIET_EVERY).await;
        refused_at_once(dir.path()).await;
    }
    let mut lines = Vec::new();
    let left = async {
        while let Ok(Some(line)) = said.next_line().await {
            // The line it was hung up on within reads as none.
            lines.extend(serde_json::from_str::<Value>(&line));
        }
    };
    tokio::time::timeout(PATIENCE, left)
        .await
        .expect("the asker is hung up on");
    let (first, quiet) = lines.split_first().expect("a line was written");
    assert_eq!(
        *first,
        json!({"Ok": {"Entering": {"machine": "skiff"}}}),
        "that skiff's reader reads them"
    );
    assert!(
        quiet.iter().all(|line| *line == json!("Quiet")),
        "and then each beat, no last line: {lines:?}"
    );
    assert!(
        lines.len() <= UNTAKEN_MOST,
        "its connection took {} lines before the node's write waited",
        lines.len()
    );
    assert_eq!(
        hung_up(),
        [
            "a follow of session s-a, asked after no entry, was hung up on: its asker took no \
             line within 30 seconds"
        ],
        "the log says the hang-up once, naming what was asked and no more"
    );
}
