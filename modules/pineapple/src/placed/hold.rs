//! Holding a stops folder to one writer at a time, for whoever reads
//! a record there and then puts one in its place.

use std::cell::Cell;
use std::fs::{File, TryLockError};
use std::path::Path;
use std::time::{Duration, Instant};

/// How long a folder another holds is waited for.
const WAIT: Duration = Duration::from_secs(5);

/// How long until a folder found held is asked for again.
const AGAIN: Duration = Duration::from_millis(5);

/// How long a thread that waited a folder out asks for one without
/// waiting again.
const SPENT: Duration = Duration::from_secs(60);

thread_local! {
    /// When this thread last waited a folder out.
    static RAN_OUT: Cell<Option<Instant>> = const { Cell::new(None) };
}

/// A stops folder asked for alone: held to one writer until this is
/// dropped, or gone on with unheld.
#[must_use = "the folder is let go as soon as this is dropped"]
#[derive(Debug)]
pub(crate) struct Hold(Option<File>);

impl Drop for Hold {
    /// Lets the folder go as this is dropped, said outright and not
    /// left to its file's close alone; where that fails the close does.
    fn drop(&mut self) {
        if let Some(held) = &self.0 {
            let _ = held.unlock();
        }
    }
}

#[cfg(test)]
impl Hold {
    /// Whether the folder is held.
    pub(crate) fn holds(&self) -> bool {
        self.0.is_some()
    }

    /// This, which a case needs to hold the folder.
    pub(crate) fn sure(self) -> Self {
        assert!(self.holds(), "the folder is held");
        self
    }
}

/// Holds `folder` to one writer for as long as what this answers is
/// kept. Whoever reads a record there and then puts one in its place
/// holds it from that read to the place, so none of them writes the
/// copy it read over what another placed since: Joel's press of
/// Stop, a widening, and each record of a resume, a reader's own of
/// a resume Joel typed among them. A press so waits only while
/// another such record is read and put in place, its syncs included;
/// a resume of several lets go between them, for less long than a
/// folder found held is asked for again, so a press may wait through
/// all of them.
///
/// Two writers take no hold. A reader keeping a stop said doesn't,
/// so a stop said waits on no other record's syncs. It writes only
/// where it read no record, and nothing holds it off a press of the
/// same saying between that read and its place. A reader seldom
/// keeps a stop under a saying whose alert offers the press, as it
/// does one weighed again as a stop; where both fall in that moment
/// the reader's record lands over the press's. A live reader's
/// leaves a live stop standing all the same; one in shadow, or
/// Joel's own saying kept as resumed, leaves none, the press
/// answered as stopped. That window is left open. Nor does the
/// script that keeps a stop another machine gave this one
/// (src/pause/stop.sh). And every writer of a record writes it
/// through the one file beside it, so two writing one record at
/// once, as one gone on unheld and the holder it waited for, may
/// each put the other's bytes in place, or fail at its rename and
/// answer so of a record the other placed.
///
/// A stop comes before its record's lasting, so the folder is never
/// what refuses a press, a widening or a resume. One still held once
/// [`WAIT`] is up is waited for no longer, as a holder stopped at
/// its sync, or anything of his login that holds the folder, may not
/// let go; and one that can't be opened or asked for, as on a disk
/// that holds nothing so, isn't held at all. What asked goes on with
/// it unheld, which is said as a warning, and what it then places
/// may be a copy read before another placed its own. A thread that
/// waited one out waits for none in the minute after: it asks once
/// each time, takes the folder where it is free and goes on unheld,
/// saying no more, where it isn't, so a resume of many stops, or a
/// reader's round, waits out a holder once and not for each record.
pub(crate) fn alone(folder: &Path) -> Hold {
    within(folder, WAIT)
}

/// As [`alone`], waiting no longer than `wait`.
pub(super) fn within(folder: &Path, wait: Duration) -> Hold {
    let unheld = |why: &str| {
        super::warned(&format!(
            "the stops' folder {} isn't held, as {why}, so a record is read and placed \
             there without holding it, and may be placed over one another placed since it \
             was read",
            folder.display()
        ));
        Hold(None)
    };
    let held = match File::open(folder) {
        Ok(held) => held,
        Err(why) => return unheld(&format!("it couldn't be opened: {why}")),
    };
    let spent = RAN_OUT.get().is_some_and(|at| at.elapsed() < SPENT);
    let began = Instant::now();
    loop {
        match held.try_lock() {
            Ok(()) => return Hold(Some(held)),
            Err(TryLockError::Error(why)) => {
                return unheld(&format!("it couldn't be asked for: {why}"));
            }
            Err(TryLockError::WouldBlock) => {}
        }
        #[cfg(test)]
        tests::waited();
        if spent {
            // Said when its wait ran out, within the minute.
            return Hold(None);
        }
        if began.elapsed() >= wait {
            RAN_OUT.set(Some(Instant::now()));
            return unheld(&format!(
                "another still holds it after {wait:?}, and none is waited for again here \
                 for a minute"
            ));
        }
        std::thread::sleep(AGAIN);
    }
}

/// What a case has done and noted of a folder's hold, on its thread.
#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::cell::RefCell;

    thread_local! {
        /// What the case on this thread has done, once, where a folder
        /// is next found held by another.
        static WAITING: RefCell<Option<Box<dyn FnOnce()>>> = const { RefCell::new(None) };
        /// Whether its folder was held at each sync asked on this
        /// thread, in order, while a case watches.
        static HELD: RefCell<Option<Vec<bool>>> = const { RefCell::new(None) };
        /// How often a folder asked for on this thread was found held.
        static FOUND: Cell<usize> = const { Cell::new(0) };
    }

    /// How often a folder asked for on this thread was found held by
    /// another, each ask of one that waits counted.
    pub(in crate::placed) fn found_held() -> usize {
        FOUND.get()
    }

    /// Has `then` done on this thread, once, where it next finds a
    /// folder held by another, before it asks for the folder again.
    pub(crate) fn waiting(then: impl FnOnce() + 'static) {
        WAITING.set(Some(Box::new(then)));
    }

    /// Does what [`waiting`] was given, where a folder is found held.
    pub(super) fn waited() {
        FOUND.set(FOUND.get() + 1);
        if let Some(then) = WAITING.take() {
            then();
        }
    }

    /// What `act` answers on this thread as one that has just waited
    /// a folder out, and how often it found a folder held by another.
    pub(crate) fn spent<T>(act: impl FnOnce() -> T) -> (T, usize) {
        RAN_OUT.set(Some(Instant::now()));
        let before = FOUND.get();
        let answered = act();
        (answered, FOUND.get() - before)
    }

    /// Notes whether `folder` is held as a sync in it is asked, where
    /// a case on this thread watches: another open of it is refused
    /// the hold then, and let go at once where it isn't.
    pub(in crate::placed) fn noted(folder: &Path) {
        HELD.with_borrow_mut(|watched| {
            if let Some(held) = watched {
                let asked = File::open(folder).map(|other| other.try_lock());
                held.push(matches!(asked, Ok(Err(TryLockError::WouldBlock))));
            }
        });
    }

    /// What `act` answers, and whether its folder was held at each
    /// sync it asked on this thread.
    pub(crate) fn held<T>(act: impl FnOnce() -> T) -> (T, Vec<bool>) {
        HELD.set(Some(Vec::new()));
        let answered = act();
        (answered, HELD.take().unwrap_or_default())
    }
}
