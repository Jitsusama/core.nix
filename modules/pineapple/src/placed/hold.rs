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

/// How long a thread that waited a folder out waits no longer than
/// [`BRIEF`] for one, and how long one that said a folder can't be held
/// at all doesn't say so again.
const SPENT: Duration = Duration::from_secs(60);

/// How long a thread that waited a folder out waits for a folder
/// another holds.
const BRIEF: Duration = Duration::from_millis(50);

thread_local! {
    /// When this thread last waited a folder out.
    static RAN_OUT: Cell<Option<Instant>> = const { Cell::new(None) };
    /// When this thread last said a folder can't be held at all.
    static SAID_NONE: Cell<Option<Instant>> = const { Cell::new(None) };
}

/// A stops folder asked for alone: held to one writer until this is
/// dropped, or gone on with unheld.
#[must_use = "the folder is let go as soon as this is dropped"]
#[derive(Debug)]
pub(crate) struct Hold(Option<File>);

impl Drop for Hold {
    /// Lets the folder go as this is dropped, by unlocking it and not
    /// by its file's close alone: a child another thread started while
    /// this held keeps a copy of the file until it runs its program,
    /// and the unlock lets go for each copy. Where it fails the close
    /// does, as soon as no copy is left.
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

    /// A copy of the file this holds the folder by, as a child
    /// started while it is held keeps one, or why there is none.
    pub(crate) fn copied(&self) -> std::io::Result<File> {
        let unheld = || Err(std::io::Error::other("the folder isn't held"));
        self.0.as_ref().map_or_else(unheld, File::try_clone)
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
/// Stop, a widening, each record of a resume, a reader's own of a
/// resume Joel typed among them, and a reader's live stop kept over
/// a record that reads. A press so waits only while
/// another such record is read and put in place, its syncs included;
/// a resume of several lets go between them, for less long than a
/// folder found held is asked for again, so a press may wait through
/// all of them.
///
/// Whoever keeps a stop said where no record reads takes no hold,
/// so a stop said waits on no other record's syncs. Joel's own stop
/// on everything is kept so, by the daemon or his command, under an
/// id of its own moment that no alert offers a press under, so it
/// meets none. A reader keeping one said where it read no record
/// writes unheld, and nothing holds it off a press of the same
/// saying between that read and its place. A reader seldom
/// keeps a stop under a saying whose alert offers the press, as it
/// does one weighed again as a stop; where both fall in that moment
/// the reader's record lands over the press's. A live reader's
/// leaves a live stop standing all the same; one in shadow, or
/// Joel's own saying kept as resumed, leaves none, the press
/// answered as stopped. That window is left open. Where a reader
/// read one not live that nobody resumed, which a live one is kept
/// over (src/record.rs), it holds the folder, reads the record
/// again and leaves what a resume or a press has made of it since,
/// so only there does a stop said wait on another's syncs. Nor does
/// the script that keeps a stop another machine gave this one
/// (src/pause/stop.sh) take a hold. And every writer of a record writes it
/// through the one file beside it, so two writing one record at
/// once, as one gone on unheld and the holder it waited for, may
/// each put the other's bytes in place, or fail at its rename and
/// answer so of a record the other placed; where both open that
/// file before either writes, what is placed may be the shorter's
/// bytes with the longer's end after them, a record that can't be
/// read and so stands for no stop.
///
/// A stop comes before its record's lasting, so the folder is never
/// what refuses a press, a widening or a resume. One still held once
/// [`WAIT`] is up, asked for a last time then, is waited for no
/// longer, as a holder stopped at its sync, or anything of his login
/// that holds the folder, may not let go; and one that can't be
/// opened or asked for, as on a disk
/// that holds nothing so, isn't held at all. What asked goes on with
/// it unheld, which is said as a warning, and what it then places
/// may be a copy read before another placed its own. One that can't
/// be held at all is said so once in a minute on a thread, whatever
/// the folder and why, or until the thread takes one: a resume of
/// many stops, or a reader's round, asks for each record, and would
/// say the same of each. A later act on the thread within that
/// minute, as another press on the launcher's connection, so places
/// unheld with only the earlier line said, which says as much. The
/// minute is counted from the saying: an ask left unsaid doesn't
/// begin it again. A thread that
/// waited one out waits no longer than [`BRIEF`] for each folder it
/// asks for in the minute after, and goes on unheld, saying no more,
/// where that isn't enough, so a resume of many stops, or a reader's
/// round, waits out a holder that keeps the folder once and not for
/// each record. Taking a folder ends that minute, as what was waited
/// out has let go: one that lets go now and then may so be waited
/// out in full, and said, once for each time the folder was taken
/// between. The minute is the thread's, which in the daemon is a connection's,
/// the launcher's for as long as it is open: a press there within
/// the minute, behind another writer's syncs longer than that brief
/// wait, goes on unheld with only the earlier warning said.
pub(crate) fn alone(folder: &Path) -> Hold {
    within(folder, WAIT)
}

/// As [`alone`], waiting no longer than `wait`.
pub(super) fn within(folder: &Path, wait: Duration) -> Hold {
    let unheld = |why: &str, rationed: &str| {
        super::warned(&format!(
            "the stops' folder {} isn't held, as {why}, so a record is read and placed \
             there without holding it, and may be placed over one another placed since it \
             was read{rationed}",
            folder.display()
        ));
        Hold(None)
    };
    // No hold to be had, said once in the thread's minute.
    let none = |why: &str| {
        if SAID_NONE.get().is_some_and(|at| at.elapsed() < SPENT) {
            return Hold(None);
        }
        SAID_NONE.set(Some(Instant::now()));
        unheld(
            why,
            "; the command or connection that asked says no more of one that can't be \
             held at all, this or another, for a minute or until it holds a folder",
        )
    };
    let held = match File::open(folder) {
        Ok(held) => held,
        Err(why) => return none(&format!("it couldn't be opened: {why}")),
    };
    let spent = RAN_OUT.get().is_some_and(|at| at.elapsed() < SPENT);
    let wait = if spent { wait.min(BRIEF) } else { wait };
    let began = Instant::now();
    #[cfg(test)]
    let mut first = true;
    loop {
        // Asked once more as its wait is up, so one let go while this
        // slept, or was kept from running, is taken however late.
        let last = began.elapsed() >= wait;
        match ask(&held) {
            Ok(()) => {
                RAN_OUT.set(None);
                SAID_NONE.set(None);
                return Hold(Some(held));
            }
            Err(TryLockError::Error(why)) => {
                return none(&format!("it couldn't be asked for: {why}"));
            }
            Err(TryLockError::WouldBlock) => {}
        }
        #[cfg(test)]
        {
            tests::waited(first);
            first = false;
        }
        if last {
            if spent {
                // Said when its wait ran out, within the minute.
                return Hold(None);
            }
            RAN_OUT.set(Some(Instant::now()));
            return unheld(
                &format!(
                    "another still holds it after {wait:?}, and for the next minute, or \
                     until one is taken, a folder asked for here is waited for no longer \
                     than {BRIEF:?}"
                ),
                "",
            );
        }
        std::thread::sleep(AGAIN);
    }
}

/// Asks for `held`, answering at once whether it is had. A case may
/// have the ask refused, as by a disk that holds nothing so, and
/// nothing is then asked of the folder, as nothing is taken there.
fn ask(held: &File) -> Result<(), TryLockError> {
    #[cfg(test)]
    if let Some(refused) = tests::ask_refused() {
        return Err(refused);
    }
    held.try_lock()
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
        /// How often a folder was asked for on this thread and found
        /// held, each time one ask asked again counted.
        static ASKED: Cell<usize> = const { Cell::new(0) };
        /// How many of the next asks for a folder on this thread are
        /// refused.
        static REFUSING: Cell<usize> = const { Cell::new(0) };
    }

    /// Has the next ask for a folder on this thread refused, as by a
    /// disk that holds nothing so.
    pub(in crate::placed) fn refusing_the_ask() {
        refusing_asks(1);
    }

    /// Has the next `asks` for a folder on this thread refused, in
    /// place of however many it had refused before.
    pub(crate) fn refusing_asks(asks: usize) {
        REFUSING.set(asks);
    }

    /// The refusal a case asked for, for as many asks as it asked.
    pub(super) fn ask_refused() -> Option<TryLockError> {
        let left = REFUSING.get().checked_sub(1)?;
        REFUSING.set(left);
        Some(TryLockError::Error(std::io::Error::other(
            "a case refuses it",
        )))
    }

    /// How often a folder was asked for on this thread and found held
    /// by another, counting each time one that waited asked again.
    pub(in crate::placed) fn asked_held() -> usize {
        ASKED.get()
    }

    /// The most a thread that waited a folder out asks for one kept
    /// from it: at each [`AGAIN`] of its [`BRIEF`] wait, and once more
    /// as that is up, a last stretch shorter than [`AGAIN`] counted
    /// whole. A slow machine asks less often, never more.
    pub(crate) fn brief_asks() -> usize {
        let asks = BRIEF.as_millis().div_ceil(AGAIN.as_millis());
        usize::try_from(asks).map_or(usize::MAX, |asks| asks + 1)
    }

    /// How many asks for a folder on this thread found it held by
    /// another, one that then waited counted once.
    pub(in crate::placed) fn found_held() -> usize {
        FOUND.get()
    }

    /// When this thread last waited a folder out, if it is spent by it.
    pub(in crate::placed) fn ran_out() -> Option<Instant> {
        RAN_OUT.get()
    }

    /// Makes this thread one that waited a folder out `ago`, and
    /// answers when that was.
    pub(in crate::placed) fn ran_out_since(ago: Duration) -> Option<Instant> {
        let at = Instant::now().checked_sub(ago);
        assert!(at.is_some(), "the machine has run for {ago:?}");
        RAN_OUT.set(at);
        at
    }

    /// When this thread last said a folder can't be held at all.
    pub(in crate::placed) fn said_none() -> Option<Instant> {
        SAID_NONE.get()
    }

    /// Makes this thread one that said a folder can't be held at all
    /// `ago`, and answers when that was.
    pub(in crate::placed) fn said_none_since(ago: Duration) -> Option<Instant> {
        let at = Instant::now().checked_sub(ago);
        assert!(at.is_some(), "the machine has run for {ago:?}");
        SAID_NONE.set(at);
        at
    }

    /// Has `then` done on this thread, once, where it next finds a
    /// folder held by another, before it asks for the folder again.
    pub(crate) fn waiting(then: impl FnOnce() + 'static) {
        WAITING.set(Some(Box::new(then)));
    }

    /// Does what [`waiting`] was given, where a folder is found held,
    /// and counts the ask that `first` found it so.
    pub(super) fn waited(first: bool) {
        FOUND.set(FOUND.get() + usize::from(first));
        ASKED.set(ASKED.get() + 1);
        if let Some(then) = WAITING.take() {
            then();
        }
    }

    /// What `act` answers on this thread as one that has just waited
    /// a folder out, how many of its asks found a folder held by
    /// another, and how often it asked in all of them.
    pub(crate) fn spent<T>(act: impl FnOnce() -> T) -> (T, usize, usize) {
        RAN_OUT.set(Some(Instant::now()));
        let before = (FOUND.get(), ASKED.get());
        let answered = act();
        (answered, FOUND.get() - before.0, ASKED.get() - before.1)
    }

    /// Whether another holds the folder that `other` is an open of:
    /// it is asked for the hold, and lets go at once where it gets
    /// it, by an unlock as a hold does ([`Hold`]'s drop). A child
    /// another case's thread started meanwhile keeps a copy of the
    /// file until it runs its program, and by a close alone would
    /// read as holding the folder to whoever asks next. `other` is
    /// an open of its own: given a copy of the file a hold is kept
    /// by ([`Hold::copied`]), this would find that hold its own and
    /// let the holder's go.
    pub(crate) fn held_by_another(other: &File) -> bool {
        let asked = other.try_lock();
        if asked.is_ok() {
            let _ = other.unlock();
        }
        matches!(asked, Err(TryLockError::WouldBlock))
    }

    /// Notes whether `folder` is held as a sync in it is asked, where
    /// a case on this thread watches ([`held_by_another`]).
    pub(in crate::placed) fn noted(folder: &Path) {
        HELD.with_borrow_mut(|watched| {
            if let Some(held) = watched {
                held.push(File::open(folder).is_ok_and(|other| held_by_another(&other)));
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
