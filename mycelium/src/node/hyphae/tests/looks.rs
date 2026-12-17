//! How long a reader waits on a look: a look is made on a thread of
//! its own, so the reader whose ask begins one, and one that finds the
//! first under way, each wait no longer than the node's wait for it,
//! and a look past that goes on and is said once. A look here is one
//! the test holds open and ends as it likes ([`held`]), so nothing
//! rests on how long a store takes to walk.

use std::io;
use std::path::Path;
use std::sync::{Mutex, PoisonError, mpsc};
use std::time::{Duration, Instant};

use super::super::{Hyphae, Indexed, MOST, Most, Read, Reading, Walk, index};
use super::{KESTRL, PATIENCE, README, holds, write};

/// What a look held open is ended with: the walk it makes once let
/// go.
pub(super) type Ending = Box<dyn FnOnce(&Path, &mut Read, &Most) -> io::Result<Indexed> + Send>;

/// A walk that says when it starts and then waits to be told how to
/// end.
struct Held {
    starts: Mutex<mpsc::Sender<()>>,
    endings: Mutex<mpsc::Receiver<Ending>>,
}

impl Walk for Held {
    fn index(&self, store: &Path, read: &mut Read, most: &Most) -> io::Result<Indexed> {
        let starts = self.starts.lock().unwrap_or_else(PoisonError::into_inner);
        // The test may have ended; then nobody hears it.
        let _ = starts.send(());
        drop(starts);
        let endings = self.endings.lock().unwrap_or_else(PoisonError::into_inner);
        let ending = endings.recv();
        drop(endings);
        match ending {
            Ok(ending) => ending(store, read, most),
            Err(_) => Err(io::Error::other("the test ended")),
        }
    }
}

/// The looks of an index whose every look is held open: what says
/// each started, and what ends them.
pub(super) struct Looks {
    started: mpsc::Receiver<()>,
    ends: mpsc::Sender<Ending>,
}

impl Looks {
    /// Waits for a look to have started on a thread of its own.
    pub(super) fn under_way(&self) {
        self.started
            .recv_timeout(PATIENCE)
            .expect("a look starts on a thread of its own");
    }

    /// Ends one look with `ending`: the one under way, or else the
    /// next to start.
    pub(super) fn end(&self, ending: Ending) {
        self.ends.send(ending).expect("the index stands");
    }

    /// Ends one look as the walk of its store does.
    pub(super) fn end_walked(&self) {
        self.end(Box::new(index));
    }
}

/// An index of `store` whose looks are held open, a reader waiting on
/// one no longer than `patience`, and those looks.
pub(super) fn held(store: &Path, patience: Duration) -> (Hyphae, Looks) {
    let (starts, started) = mpsc::channel();
    let (ends, endings) = mpsc::channel();
    let walk = Held {
        starts: Mutex::new(starts),
        endings: Mutex::new(endings),
    };
    let hyphae = Hyphae::walking(store.to_owned(), patience, walk);
    (hyphae, Looks { started, ends })
}

/// The lines of the log that say a look outlasted a reader's wait.
fn outlasted() -> Vec<String> {
    crate::lines::said()
        .into_iter()
        .filter(|line| line.contains("a look at the store of hyphae is still under way"))
        .collect()
}

#[test]
fn a_reader_waits_on_a_look_under_way_no_longer_than_its_wait_and_the_log_says_so_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    write(dir.path(), &format!("{KESTRL}/README.md"), README);
    let wait = Duration::from_secs(20);
    let left = Duration::from_millis(300);
    let hyphae = Hyphae::held_to(Some(dir.path().to_owned()), MOST, wait);
    // A look that never ends, as on a store that stopped answering,
    // begun all but the last of its readers' wait ago: this stands in
    // for its thread.
    let began = Instant::now();
    let since = began.checked_sub(wait.saturating_sub(left));
    hyphae.looking().under_way = Some(since.expect("a machine up twenty seconds"));
    assert_eq!(hyphae.ready(began), None);
    let waited = began.elapsed();
    assert!(
        waited >= left && waited < wait / 2,
        "the first look is waited for until the wait from when it began is out, and no \
         longer: {waited:?}"
    );
    assert!(
        hyphae.records().is_empty() && hyphae.reading() == Reading::NotYet,
        "and nothing is made up of a look that hasn't ended"
    );
    // Past its wait it holds no reader again, however many ask.
    let again = Instant::now();
    for _ in 0..3 {
        assert_eq!(hyphae.ready(Instant::now()), None);
    }
    let waited = again.elapsed();
    assert!(
        waited < wait / 2,
        "a look past its wait is waited on by nobody: {waited:?}"
    );
    let said = outlasted();
    assert_eq!(said.len(), 1, "said once of one look: {said:?}");
}

#[tokio::test]
async fn a_look_goes_on_off_its_readers_thread_once_the_reader_has_waited_its_most() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = dir.path();
    write(store, &format!("{KESTRL}/README.md"), README);
    let (hyphae, looks) = held(store, Duration::ZERO);
    let mut told = hyphae.told();
    let began = Instant::now();
    assert_eq!(hyphae.ready(began), None);
    looks.under_way();
    assert!(
        hyphae.looking().under_way.is_some() && hyphae.reading() == Reading::NotYet,
        "the look goes on though the reader that began it waits no longer"
    );
    let said = outlasted();
    assert_eq!(said.len(), 1, "and the log says it is under way: {said:?}");
    // Twelve waits on, which is no time at all of a reader that waits
    // none, a look still under way is a store that stopped answering.
    assert_eq!(hyphae.ready(began), None);
    assert_eq!(
        hyphae.reading(),
        Reading::Cant,
        "so what was held before it says nothing of the store"
    );
    looks.end_walked();
    holds(&hyphae, &mut told, KESTRL).await;
    assert_eq!(
        (hyphae.records().len(), hyphae.reading()),
        (1, Reading::Read),
        "what it found is held once it ends, with nobody waiting on it"
    );
    // The next outlasts its reader's wait as that one did, and the
    // log isn't told the same of every look.
    assert_eq!(hyphae.ready(began + Duration::from_secs(60)), None);
    looks.under_way();
    let said = outlasted();
    assert_eq!(said.len(), 1, "said once while looks stay so: {said:?}");
    looks.end_walked();
}

#[tokio::test]
async fn the_log_says_again_that_looks_are_slow_once_one_ended_within_its_readers_wait() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = dir.path();
    write(store, &format!("{KESTRL}/README.md"), README);
    let (hyphae, looks) = held(store, Duration::from_secs(2));
    let mut told = hyphae.told();
    let began = Instant::now();
    // One that outlasts its reader, one that ends as it is asked for,
    // and one that outlasts its reader again.
    assert_eq!(hyphae.ready(began), None);
    looks.under_way();
    assert_eq!(outlasted().len(), 1, "the first is said");
    looks.end_walked();
    holds(&hyphae, &mut told, KESTRL).await;
    looks.end_walked();
    assert_eq!(hyphae.ready(began + Duration::from_secs(60)), None);
    looks.under_way();
    assert!(
        hyphae.looking().under_way.is_none(),
        "the second ended within its reader's wait"
    );
    assert_eq!(hyphae.ready(began + Duration::from_secs(120)), None);
    looks.under_way();
    let said = outlasted();
    assert_eq!(
        said.len(),
        2,
        "a second spell of slow looks is said as the first was: {said:?}"
    );
    looks.end_walked();
}

#[test]
fn a_look_that_stops_reads_as_a_store_that_cant_be_read_and_the_next_is_made() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = dir.path();
    write(store, &format!("{KESTRL}/README.md"), README);
    let (hyphae, looks) = held(store, PATIENCE);
    looks.end(Box::new(|_, _, _| panic!("a look that stops")));
    let began = Instant::now();
    assert_eq!(hyphae.ready(began), None);
    looks.under_way();
    assert!(
        hyphae.looking().under_way.is_none() && hyphae.reading() == Reading::Cant,
        "one that stopped is under way no longer, and couldn't read the store"
    );
    let said = crate::lines::said();
    assert!(
        said.iter()
            .any(|line| line.contains("can't be read") && line.contains("the look stopped")),
        "which the log says: {said:?}"
    );
    looks.end_walked();
    assert_eq!(hyphae.ready(began + Duration::from_secs(60)), None);
    assert_eq!(
        (hyphae.records().len(), hyphae.reading()),
        (1, Reading::Read),
        "and the next look is made, and reads it"
    );
}
