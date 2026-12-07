//! What a room's node owes a seat ([`super::rouse`]) where two of its
//! own threads, or two of its own starts, meet: a judgement of the
//! sessions and a look at what is owed, a line its store held as it
//! started and a seat that ran across that start, and a look that
//! can't list the folder of holds.
//!
//! Round council-20261207T000350730-000073 found each by reading:
//! no test before these ran a look beside a judgement, started a
//! node again with a seat that ran, or shut the folder of holds.

use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::time::Duration;

use super::super::own_uid;
use super::connects;
use super::kept::{rests, said_as};
use super::rouse::{hold_of, kept, lands, line, looked, parked_room, woken_for};
use super::roused::{made_again, sent};
use crate::node::Shared;
use crate::node::worker::Holdings;
use crate::store::memory::Memory;

/// Whether another thread holds the sessions of `shared` for fifty
/// milliseconds on end, within two seconds: one that waits while it
/// holds them, not one that passes through.
fn sessions_stay_held(shared: &Shared<Memory>) -> bool {
    let mut held = 0;
    for _ in 0..1_000 {
        held = match shared.inner.try_lock() {
            Err(std::sync::TryLockError::WouldBlock) => held + 1,
            _ => 0,
        };
        if held == 25 {
            return true;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    false
}

// F1, F8: a judgement set its sessions, let them go, and only then
// said whether it read every presence; a look took that word first
// and read the sessions after. So a look could pair the word of the
// last whole judgement with the sessions a short one had just set,
// read a seat the short reading left out as gone, and drop what it
// was owed. Each now holds the sessions across both, so the word a
// look goes by is that of the judgement whose sessions it reads.
#[tokio::test]
async fn a_look_goes_by_the_word_of_the_judgement_whose_sessions_it_reads() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let (shared, _holdings) = parked_room(room.path()).await;

    let word = shared.rousing.hold_judged();
    let judging = std::thread::spawn({
        let shared = shared.clone();
        move || shared.read_sessions()
    });
    assert!(
        sessions_stay_held(&shared),
        "a judgement lets go of the sessions it set before it has said its word"
    );
    drop(word);
    judging.join().expect("the judgement ends");

    let word = shared.rousing.hold_judged();
    let looking = std::thread::spawn({
        let shared = shared.clone();
        move || shared.rouse(tokio::time::Instant::now())
    });
    assert!(
        sessions_stay_held(&shared),
        "a look takes a judgement's word before it holds the sessions it reads"
    );
    drop(word);
    looking.join().expect("the look ends");
}

// F22: a seat's presence is its node's process's, so a seat that
// runs across its node's start reads as ended until it presents to
// the node started after. A line that landed while no node ran was
// judged against no seat as that node read its store, and let go at
// its next judgement of the sessions, a moment before the seat came
// back: the seat then parked without it and slept on its question.
// A line read as a node starts stays to be judged for five minutes
// after, and is owed a seat from when the seat is first read, since
// that is when its harness can first have heard it.
#[tokio::test(start_paused = true)]
async fn a_line_read_as_a_node_starts_is_owed_a_seat_that_ran_across_the_start() {
    for (later, woken) in [(299_999, true), (300_000, false)] {
        let room = tempfile::tempdir().expect("a temporary folder");
        let (shared, holdings) = parked_room(room.path()).await;
        let (hold, wake, _) = hold_of(&shared);
        // The seat is woken and runs on, so its node settles a line
        // and keeps a floor beside its holds.
        let first = lands(&shared, &sent(3_000, &["@3WRKR5"])).await;
        assert_eq!(woken_for(&wake), Some(first));
        fs::remove_file(&wake).expect("the wake is taken");
        rests(&hold, false);
        let seat = connects(&shared, &holdings, Some(500));
        said_as(&seat, "listening").expect("it is present, idle");
        shared.read_sessions();

        // Its node ends and a line lands while none runs. The node
        // started after judges its sessions, reads its store, and
        // judges its sessions once more before the seat presents.
        let apart = tempfile::tempdir().expect("a temporary folder");
        let again = made_again(apart.path(), &shared);
        let missed = kept(&again, &sent(1_000, &["@3WRKR5"]));
        again.read_sessions();
        again.read_messages();
        looked(&again).await;
        tokio::time::advance(Duration::from_millis(later)).await;
        again.read_sessions();
        let holdings = Holdings::default();
        let seat = connects(&again, &holdings, Some(500));
        said_as(&seat, "listening").expect("it is present again, idle");
        again.read_sessions();
        assert!(!wake.exists(), "a seat that runs is woken");

        // It parks at once, before it can have taken the line.
        said_as(&seat, "parked").expect("it is present, parked");
        rests(&hold, true);
        seat.leave();
        looked(&again).await;
        assert_eq!(
            woken_for(&wake),
            woken.then_some(missed),
            "a seat that presents {later} ms after its node read the line"
        );
    }
}

// F23: a look that couldn't list the folder of holds read every
// hold as parked no more, so it forgot each seat it had woken and
// was waiting on, and the next line for one wrote a second wake: a
// start for nothing once the seat next parked. A folder that can't
// be listed says nothing of its holds, as it ends none.
#[tokio::test]
async fn a_look_that_cant_list_its_holds_forgets_no_seat_being_started() {
    if own_uid() == 0 {
        // An account that is refused nothing lists any folder.
        return;
    }
    let room = tempfile::tempdir().expect("a temporary folder");
    let (shared, _holdings) = parked_room(room.path()).await;
    let (_, wake, _) = hold_of(&shared);
    let open = |mode| {
        fs::set_permissions(&shared.held, fs::Permissions::from_mode(mode))
            .expect("the folder of holds is set");
    };
    let first = lands(&shared, &line(1, "@3WRKR5", "question")).await;
    assert_eq!(woken_for(&wake), Some(first));
    // Its holder takes the wake and waits its turn to start it.
    fs::remove_file(&wake).expect("the wake is taken");
    open(0o300);
    lands(&shared, &line(2, "@3WRKR5", "question")).await;
    open(0o700);
    lands(&shared, &line(3, "@3WRKR5", "question")).await;
    assert!(
        !wake.exists(),
        "a seat being started is woken again after a look that listed no holds"
    );
}
