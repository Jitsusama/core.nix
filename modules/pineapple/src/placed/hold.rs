//! Holding a stops folder to one writer at a time, for whoever reads
//! a record there and then puts one in its place.

use std::fs::{File, TryLockError};
use std::io;
use std::path::Path;
use std::time::{Duration, Instant};

/// How long a folder another holds is waited for.
const WAIT: Duration = Duration::from_secs(5);

/// How long until a folder found held is asked for again.
const AGAIN: Duration = Duration::from_millis(5);

/// Holds `folder` to one writer for as long as what this answers is
/// kept. Whoever reads a record there and then puts one in its place
/// holds it from that read to the place, so none of them writes the
/// copy it read over what another placed since: Joel's press of
/// Stop, a widening, and each record of a resume, a reader's own of
/// a resume Joel typed among them. A press so waits only while
/// another such record is read and put in place, its syncs included;
/// a resume of several lets go between them, for less long than a
/// folder found held is asked for again, so a press may wait through
/// all of them. A reader keeping a stop said doesn't hold the folder,
/// so a stop said waits on no other record's syncs. It writes only
/// where it read no record, and nothing holds it off a press of the
/// same saying between that read and its place: no reader keeps a
/// stop under a saying whose alert offers the press, and one that
/// did would leave a live stop standing either way.
///
/// A folder still held once [`WAIT`] is up is waited for no longer,
/// and what asked goes on with it unheld, which is said as a
/// warning: a stop comes before its record's lasting, so Joel's press
/// is never kept waiting by a holder that doesn't let go, as one
/// stopped at its sync or anything of his login that holds the folder
/// may not, and neither is a resume or a widening he asked for. What
/// is then placed may be a copy read before another placed its own.
///
/// # Errors
///
/// Why the folder couldn't be opened or held, naming it.
pub(crate) fn alone(folder: &Path) -> io::Result<File> {
    within(folder, WAIT)
}

/// As [`alone`], waiting no longer than `wait`.
pub(super) fn within(folder: &Path, wait: Duration) -> io::Result<File> {
    let named = |why: io::Error| {
        let folder = folder.display();
        io::Error::new(
            why.kind(),
            format!("couldn't hold the stops' folder {folder}: {why}"),
        )
    };
    let held = File::open(folder).map_err(named)?;
    let began = Instant::now();
    loop {
        match held.try_lock() {
            Ok(()) => return Ok(held),
            Err(TryLockError::Error(why)) => return Err(named(why)),
            Err(TryLockError::WouldBlock) => {}
        }
        #[cfg(test)]
        tests::waited();
        if began.elapsed() >= wait {
            super::warned(&format!(
                "the stops' folder {} is still held by another after {wait:?}, so a record \
                 is read and placed there without holding it, and may be placed over one \
                 another placed since it was read",
                folder.display()
            ));
            return Ok(held);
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
    }

    /// Has `then` done on this thread, once, where it next finds a
    /// folder held by another, before it asks for the folder again.
    pub(crate) fn waiting(then: impl FnOnce() + 'static) {
        WAITING.set(Some(Box::new(then)));
    }

    /// Does what [`waiting`] was given, where a folder is found held.
    pub(super) fn waited() {
        if let Some(then) = WAITING.take() {
            then();
        }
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
