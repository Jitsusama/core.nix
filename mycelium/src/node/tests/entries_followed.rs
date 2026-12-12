//! The tests of a session's entries followed: an ask that says
//! `follow` is answered what the log holds and then each entry as
//! the reader says it, for as long as an ask is answered, and one
//! that doesn't is answered as it was before the word.
//!
//! Each asker speaks the node's socket in JSON as written, and each
//! time that passes does so on a clock the case holds
//! ([`passes`]), so no case waits a beat out. Until a case holds
//! it the node's beat runs on the room's own, so a follow's end is
//! read past each beat a busy room had the node say first
//! ([`followed_to_its_end`]).

use super::entries_said::{
    Said, as_far_as, asks, entering, entries_of, entry, handed, next, passes, reader_saying, rest,
    said_its_reader_failed, skiff,
};
use super::*;

/// How long a followed ask says nothing before its node says so,
/// as the page has it.
const QUIET_EVERY: Duration = Duration::from_secs(15);

/// The line a node refuses an ask to follow by while it answers as
/// many as it follows at once.
const BUSY: &str = "8 asks to follow a session's entries are being answered here already, the \
                    most at once: ask without following, and follow again once one has ended";

/// The line a node refuses an ask that follows nothing by while it
/// answers as many of those as it answers at once.
const READS_BUSY: &str = "4 asks for a session's entries are being answered here already, the \
                          most at once: ask again once one has ended";

/// An ask to follow the entries of the session `session`, whole.
fn follows(session: &str) -> Value {
    json!({"Entries": {"session": session, "follow": true}})
}

/// What `said` ends with once the time an ask is answered for has
/// passed, `already` of it having passed before, and that nothing
/// but that came first. No more than that time passes in all: the
/// node hangs up on an asker not long after it.
async fn ended_at_its_time(said: &mut Said, already: Duration) -> Value {
    passes(entries::LONGEST.saturating_sub(already)).await;
    let (more, ended) = rest(said).await;
    assert_eq!(more, "", "nothing more is said first");
    ended
}

/// What `said`, the answer to an ask that follows, ends with once
/// its time has passed ([`ended_at_its_time`]), each `Quiet` said
/// first passed over, however many. Until a case holds the clock
/// the node's beat runs on the room's own: where fifteen seconds
/// pass there between an answer's last line and here, the node has
/// said so, truly, and a case that took that line for the answer's
/// end fails on a busy room. It ends as the answer does, which the
/// node cuts at its time, each line waited for no longer than
/// [`next`] waits.
async fn followed_to_its_end(said: &mut Said, already: Duration) -> Value {
    let mut ended = ended_at_its_time(said, already).await;
    while ended == json!("Quiet") {
        let (more, after) = rest(said).await;
        assert_eq!(more, "", "nothing more is said first");
        ended = after;
    }
    ended
}

// An ask that doesn't say `follow` is told nothing while its reader
// is quiet, however long: the beat is a follow's alone, so an asker
// that never learned the word reads no line it doesn't know.
#[tokio::test]
async fn an_ask_that_follows_nothing_is_said_no_quiet_while_its_reader_says_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let lines = entry("e1", 5);
    reader_saying(dir.path(), &lines, "sleep 30");
    let _node = skiff(dir.path());

    let mut said = entering(dir.path(), &entries_of("s-a")).await;
    assert_eq!(as_far_as(&mut said, &lines).await, lines, "the entry");
    passes(QUIET_EVERY).await;
    passes(QUIET_EVERY).await;
    let ended = ended_at_its_time(&mut said, QUIET_EVERY * 2).await;
    assert_eq!(
        ended["Cut"]["after"],
        json!("e1"),
        "the next line is its end: {ended}"
    );
}

// The portal's ask of 11 December 2026: a page that shows a session
// asks its entries again on a timer, since an ask ends once the
// reader has caught up. An ask says `follow` instead, and the node,
// which reads no log, hands the reader the word as the ask said it:
// the reader is what stays. An ask that doesn't say it hands the
// reader no such word, as before.
#[tokio::test]
async fn a_follow_is_handed_to_the_reader_as_the_ask_said_it_and_a_read_is_handed_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let lines = entry("e1", 5);
    reader_saying(dir.path(), &lines, "true");
    let _node = skiff(dir.path());

    let ask = json!({"Entries": {"session": "s-a", "after": "e0", "follow": true}});
    let mut said = entering(dir.path(), &ask).await;
    let (text, ended) = rest(&mut said).await;
    assert_eq!((text, ended), (lines.clone(), json!("Ended")), "a follow");
    assert_eq!(
        handed(dir.path()),
        Some(json!({"session": "s-a", "after": "e0", "follow": true})),
        "the reader is handed the word"
    );

    let mut said = entering(dir.path(), &entries_of("s-a")).await;
    let (text, ended) = rest(&mut said).await;
    assert_eq!((text, ended), (lines, json!("Ended")), "a read");
    assert_eq!(
        handed(dir.path()),
        Some(json!({"session": "s-a"})),
        "and a read is handed none"
    );
}

// A session that writes nothing for a while and an answer that has
// died look the same to an asker that follows: nothing comes. So
// the node that runs the reader says `Quiet` once it has sent
// nothing for 15 seconds, and again each 15 that nothing is sent,
// and the asker needs no clock of its own to guess by.
#[tokio::test]
async fn a_follow_that_is_sent_nothing_is_said_quiet_each_fifteen_seconds() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let lines = entry("e1", 5);
    reader_saying(dir.path(), &lines, "sleep 30");
    let _node = skiff(dir.path());

    let mut said = entering(dir.path(), &follows("s-a")).await;
    assert_eq!(as_far_as(&mut said, &lines).await, lines, "the entry");
    passes(QUIET_EVERY).await;
    assert_eq!(next(&mut said).await, json!("Quiet"), "the first beat");
    passes(QUIET_EVERY).await;
    assert_eq!(next(&mut said).await, json!("Quiet"), "the second");
    let ended = followed_to_its_end(&mut said, QUIET_EVERY * 2).await;
    assert_eq!(ended["Cut"]["after"], json!("e1"), "and its end: {ended}");
}

// A follow past its time has not failed for having sent no entry:
// its session wrote none. It is cut as any ask is, after the entry
// it named, so its asker asks again by the answer's own word and
// reads no failure's prose to learn to; and the log, which says a
// reader that failed, says nothing of it.
#[tokio::test]
async fn a_follow_past_its_time_that_sent_no_entry_is_cut_after_the_entry_it_named() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let header = "{\"type\":\"header\",\"header\":{\"id\":\"s-a\"}}\n";
    reader_saying(dir.path(), header, "sleep 30");
    let _node = skiff(dir.path());

    let ask = json!({"Entries": {"session": "s-a", "after": "e7", "follow": true}});
    let mut said = entering(dir.path(), &ask).await;
    assert_eq!(as_far_as(&mut said, header).await, header, "the header");
    let ended = followed_to_its_end(&mut said, Duration::ZERO).await;
    assert_eq!(
        ended,
        json!({"Cut": {"after": "e7", "why": "an ask for entries is answered for 300 seconds \
                                             at most: ask again after this entry"}}),
        "cut after the entry the ask named"
    );
    assert!(!said_its_reader_failed(), "and the log says no failure");
}

// And one that named no entry is cut with none named, which says to
// ask again for the whole: a `Cut` still, and no failure.
#[tokio::test]
async fn a_follow_past_its_time_that_named_no_entry_and_sent_none_is_cut_naming_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let header = "{\"type\":\"header\",\"header\":{\"id\":\"s-a\"}}\n";
    reader_saying(dir.path(), header, "sleep 30");
    let _node = skiff(dir.path());

    let mut said = entering(dir.path(), &follows("s-a")).await;
    assert_eq!(as_far_as(&mut said, header).await, header, "the header");
    let ended = followed_to_its_end(&mut said, Duration::ZERO).await;
    assert_eq!(
        ended,
        json!({"Cut": {"why": "an ask for entries is answered for 300 seconds at most: ask \
                              again"}}),
        "cut with no entry named"
    );
    assert!(!said_its_reader_failed(), "and the log says no failure");
}

// A beat said before a follow's time is up is no end of it: an asker
// that has read `Quiet` reads the cut after it all the same, with
// the entry to ask again after. So a room slow enough for the node
// to say a beat before a case holds the clock changes nothing of
// how the answer ends.
#[tokio::test]
async fn a_follow_said_quiet_and_then_past_its_time_is_cut_after_the_beat() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let lines = entry("e1", 5);
    reader_saying(dir.path(), &lines, "sleep 30");
    let _node = skiff(dir.path());

    let mut said = entering(dir.path(), &follows("s-a")).await;
    assert_eq!(as_far_as(&mut said, &lines).await, lines, "the entry");
    passes(QUIET_EVERY).await;
    // Read here, the beat is said before the clock is set on to the
    // answer's end: set on with the beat unread, this case read the
    // end and no beat before it.
    assert_eq!(next(&mut said).await, json!("Quiet"), "the beat");
    let ended = followed_to_its_end(&mut said, QUIET_EVERY).await;
    assert_eq!(
        ended,
        json!({"Cut": {"after": "e1", "why": "an ask for entries is answered for 300 seconds \
                                             at most: ask again after this entry"}}),
        "the beat passed over, and the cut after it"
    );
}

// A follow holds its turn for as long as an ask is answered, so
// follows take turns of their own: the pages a person keeps open
// never have a read refused, and the reads never a follow. Eight
// are followed at once beside four read, and a ninth is refused at
// once in words of its own, which say what to do instead.
#[tokio::test]
async fn eight_follows_are_answered_at_once_beside_four_reads_and_a_ninth_is_refused() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    reader_saying(dir.path(), &entry("e1", 5), "sleep 30");
    let _node = skiff(dir.path());

    let mut held = Vec::new();
    for nth in 1..=4 {
        let mut said = asks(dir.path(), &entries_of("s-a")).await;
        let first = next(&mut said).await;
        assert!(first["Ok"].get("Entering").is_some(), "read {nth}: {first}");
        held.push(said);
    }
    for nth in 1..=8 {
        let mut said = asks(dir.path(), &follows("s-a")).await;
        let first = next(&mut said).await;
        assert!(
            first["Ok"].get("Entering").is_some(),
            "follow {nth}: {first}"
        );
        held.push(said);
    }
    let mut ninth = asks(dir.path(), &follows("s-a")).await;
    assert_eq!(
        next(&mut ninth).await,
        json!({"Err": BUSY}),
        "a ninth follow is refused in words of its own"
    );
    let mut fifth = asks(dir.path(), &entries_of("s-a")).await;
    assert_eq!(
        next(&mut fifth).await,
        json!({"Err": READS_BUSY}),
        "and a fifth read as it was"
    );
}
