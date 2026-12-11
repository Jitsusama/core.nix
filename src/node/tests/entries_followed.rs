//! The tests of a session's entries followed: an ask that says
//! `follow` is answered what the log holds and then each entry as
//! the reader says it, for as long as an ask is answered, and one
//! that doesn't is answered as it was before the word.
//!
//! Each asker speaks the node's socket in JSON as written, and each
//! time that passes does so on a clock the case holds
//! ([`passes`]), so no case waits a beat out or turns on how busy
//! its machine is.

use super::entries_said::{
    Said, as_far_as, entering, entries_of, entry, passes, reader_saying, rest, skiff,
};
use super::*;

/// How long a followed ask says nothing before its node says so,
/// as the page has it.
const QUIET_EVERY: Duration = Duration::from_secs(15);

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
