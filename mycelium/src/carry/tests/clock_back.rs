//! What a carry says of a done file its session wrote after this
//! machine's clock went back.
//!
//! A carry reads a done file as its own by the file's date: one
//! dated before the carry was ordered is waited on as one an earlier
//! carry left. A clock set back between the order and the session's
//! done file dates the session's own word so, and the carry waits its
//! patience out on a session that has carried. Nothing here tells
//! the two apart, so the carry says what it read and what that may
//! be where the clock went back.

use std::path::{Path, PathBuf};

use super::*;
use crate::carry::through::{self, Through};
use crate::share::exchange::Places;

/// The hands of a carry of [`QUEST`] from this machine, ordered at
/// `began`, that wait for nothing, over folders under `dir`, and the
/// quest's handover here, made.
fn ordered_at(dir: &Path, began: jiff::Timestamp) -> (Through, PathBuf) {
    let places = Places {
        quests: dir.join("quests"),
        scratch: dir.join("scratch"),
        home: dir.join("home"),
        state: dir.join("state"),
    };
    let host = rustix::system::uname()
        .nodename()
        .to_string_lossy()
        .into_owned();
    let handover = through::handover(&places.scratch, QUEST, &host);
    std::fs::create_dir_all(&handover).expect("its handover");
    let hands = Through::new(dir.join("work.sock"), places, QUEST, Duration::ZERO).since(began);
    (hands, handover)
}

/// What the carry `hands` make gathers of the sessions that go by
/// `addresses`, each told.
fn gathers(hands: &mut Through, addresses: &[&str]) -> Result<usize, String> {
    let told: Vec<Session> = addresses
        .iter()
        .map(|address| session(address, "skiff", QUEST, "busy", &json!({})))
        .collect();
    let names = (QUEST, "skiff", "tern");
    super::super::gathered(hands, names, (&told, false), &mut |_| {}).map(|done| done.len())
}

/// Hands of a carry ordered as the clock read an hour more than it
/// reads now, the done file of each of `sessions`, by its id, written
/// in its handover since.
fn after_the_clock_went_back(dir: &Path, sessions: &[&str]) -> Through {
    let ordered = jiff::Timestamp::now() + jiff::SignedDuration::from_hours(1);
    let (hands, handover) = ordered_at(dir, ordered);
    let at = jiff::Timestamp::now();
    for id in sessions {
        let done = format!(r#"{{"session": "{id}", "trees": [], "at": "{at}"}}"#);
        std::fs::write(handover.join(format!("{id}.done.json")), done).expect("a done file");
    }
    hands
}

// The carry was ordered as the clock read an hour more than it reads
// now, and the session, told, wrote its done file since. That file
// is dated before the order, so it is waited on as an earlier
// carry's. Said only to be late, the session would read as one that
// never carried.
#[test]
fn a_done_file_written_after_the_clock_went_back_is_said_as_dated_before_its_carry() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut hands = after_the_clock_went_back(dir.path(), &["s-busy01"]);
    assert_eq!(
        gathers(&mut hands, &["BUSY01"]),
        Err(
            "BUSY01 didn't carry its work in time; BUSY01's done file in the handover is \
             dated before this carry was ordered, so it was waited on as one an earlier \
             carry left; where this machine's clock went back since, it may be this carry's"
                .to_owned()
        ),
        "it says how its done file is dated, and what that may be where the clock went back"
    );
}

// Told beside one that wrote nothing, it alone has a done file to
// say anything of.
#[test]
fn it_is_said_of_the_session_whose_done_file_it_is_and_of_no_other() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut hands = after_the_clock_went_back(dir.path(), &["s-busy01"]);
    assert_eq!(
        gathers(&mut hands, &["BUSY01", "NAPS02"]),
        Err(
            "BUSY01, NAPS02 didn't carry its work in time; BUSY01's done file in the \
             handover is dated before this carry was ordered, so it was waited on as one \
             an earlier carry left; where this machine's clock went back since, it may be \
             this carry's"
                .to_owned()
        ),
        "NAPS02 left no done file, so nothing is said of one"
    );
}

// Both wrote a done file since the clock went back. Said of the
// first alone, the second would read as one that never carried.
// NAPS02 is told first, so told order and the order of their ids
// part.
#[test]
fn it_is_said_of_each_session_whose_done_file_is_dated_so() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut hands = after_the_clock_went_back(dir.path(), &["s-busy01", "s-naps02"]);
    assert_eq!(
        gathers(&mut hands, &["NAPS02", "BUSY01"]),
        Err(
            "NAPS02, BUSY01 didn't carry its work in time; NAPS02's done file in the \
             handover is dated before this carry was ordered, so it was waited on as one \
             an earlier carry left; where this machine's clock went back since, it may be \
             this carry's; BUSY01's done file in the handover is dated before this carry \
             was ordered, so it was waited on as one an earlier carry left; where this \
             machine's clock went back since, it may be this carry's"
                .to_owned()
        ),
        "each is said, in the order they were told"
    );
}

// A session that wrote nothing has no done file to say anything of:
// that it was late is the whole of it.
#[test]
fn one_with_no_done_file_is_said_to_be_late_and_no_more() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut hands, _) = ordered_at(dir.path(), jiff::Timestamp::now());
    assert_eq!(
        gathers(&mut hands, &["BUSY01"]),
        Err("BUSY01 didn't carry its work in time".to_owned()),
        "no done file is in the handover to be dated before the order"
    );
}
