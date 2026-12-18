//! A session another program makes present while a store's watch
//! stands has its process's end told, whenever the process ends:
//! before the store first looks at its file, where the look reads
//! the session as ended, or after it, where the end is told at
//! once. Each case waits on what it reads, never on a clock, and
//! says beside it the fault of its own that turns it red. They are
//! a Linux's alone, where a process's end is told by the system.

use super::super::super::Folders;
use super::super::{ended, present_sleeping};
use super::closed::watched;
use super::until;
use crate::store::Store;

/// Whether `store` reads `session` as living; none where it reads
/// no such session.
fn lives(store: &Folders, session: &str) -> Option<bool> {
    let read = store.presences();
    let one = read.iter().find(|one| one.session == session);
    one.map(|one| one.lives)
}

// Its own fault: a look that hands no process on as it reads a
// session of this machine's anew, so one made present under a
// standing watch ends untold.
#[tokio::test]
async fn a_session_made_present_under_a_watch_has_its_end_told_at_once() {
    let (_dir, store, mut changes) = watched();
    let mut child = present_sleeping(&store, "s-here");
    until("the session is read living", || {
        lives(&store, "s-here") == Some(true)
    });
    // Killed and left unreaped until the end is told, as a zombie,
    // which a signal still reaches.
    child.kill().expect("the child is killed");
    let told = ended(&mut changes, &store).await;
    let _ = child.wait();
    assert_eq!(
        told,
        Ok(true),
        "the end of a session made present under a standing watch wasn't told"
    );
}

// Its own fault: a process handed on unjudged, or its session's
// verdict kept from before its file was read, so a session whose
// process ended before the first look reads as living.
#[tokio::test]
async fn a_process_gone_before_the_first_look_is_read_ended_at_it() {
    let (_dir, store, _changes) = watched();
    let mut child = present_sleeping(&store, "s-here");
    child.kill().expect("the child is killed");
    // Reaped, so its number names no process by the first look.
    let _ = child.wait();
    assert_eq!(
        lives(&store, "s-here"),
        Some(false),
        "a session whose process ended between its file's writing and the first \
         look at it is read as ended at that look"
    );
}
