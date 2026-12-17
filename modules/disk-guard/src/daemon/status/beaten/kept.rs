//! What the heartbeat's thread keeps beside the status, held as out
//! on the guard's state for as long as its keepers write there.

use super::super::super::wall_now;
use super::{Asking, Beaten, By, Out};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

/// What the heartbeat's thread keeps beside the status, held as
/// out on the guard's state from its beginning until it is let
/// go: its keepers write there, on a disk the guard watches and as
/// likely the one a step waits on. Held as out by nothing, a write
/// that didn't return left a step that went out after it with no
/// line, and no thread to name a disk. Its last field is what the
/// thread says its keepers done by (`Kept::done`).
pub(in crate::daemon) struct Kept<'a>(&'a Mutex<Beaten>, &'a Path, Arc<AtomicBool>);

impl Beaten {
    /// Begins what the heartbeat's thread keeps in `state`, or
    /// nothing while the step is out: out on the state too, this
    /// thread made no second beat to name the disk that holds the
    /// step. Begun with the status held, so no step goes out
    /// between the look and the first write, and with what `read`
    /// reads of the status read in that hold: read in a hold of
    /// its own after, this thread's wait for a status the step
    /// was writing read as a write into the state that nobody had
    /// made. The step is looked for once: one that goes out as
    /// the keepers keep finds them writing still, and says so as
    /// it goes.
    pub(in crate::daemon) fn keeps<'a, T>(
        beaten: &'a Mutex<Beaten>,
        state: &'a Path,
        read: impl FnOnce(&Beaten) -> T,
    ) -> Option<(Kept<'a>, T)> {
        let mut held = beaten.lock().unwrap_or_else(PoisonError::into_inner);
        if held.waits() {
            return None;
        }
        let read = read(&held);
        let done = Arc::new(AtomicBool::new(false));
        let out = Out::asked(state, wall_now(), By::Heartbeat).of(Asking::Write);
        held.out.push(out.ended_by(&done));
        Some((Kept(beaten, state, done), read))
    }

    /// Lets the heartbeat's thread go from what it kept in `state`,
    /// done at `now`, with what is said of it handed back unsaid:
    /// that it is back from its write, where a step warned of it.
    fn kept(&mut self, state: &Path, now: f64) -> Option<String> {
        self.returned(state, By::Heartbeat)?.back(now)
    }
}

impl Kept<'_> {
    /// Says the keepers done, and answers when, with no hold of
    /// the status: a write of the step's can hold that for as
    /// long as its disk takes, and a step that goes out
    /// meanwhile finds this thread out on no write
    /// (`Out::is_out`).
    fn done(&self) -> f64 {
        self.2.store(true, Ordering::Release);
        wall_now()
    }
}

impl Drop for Kept<'_> {
    fn drop(&mut self) {
        let now = self.done();
        let back = self
            .0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .kept(self.1, now);
        // Said with the status let go: the thread is listed as out
        // no longer, so no line of its write can follow this one,
        // and the guard's lines may go to a file on the disk that
        // was slow, which a step shouldn't wait behind.
        if let Some(back) = back {
            say!("{back}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::stepped::of_two_disks;
    use super::{Asking, Beaten, By, Out, wall_now};
    use std::path::{Path, PathBuf};
    use std::time::{Duration, Instant};

    /// The longest a case waits for a thread to say its keepers
    /// done. Met only by one that says nothing before it has the
    /// status, so such a case fails and doesn't wait for good.
    const SAID_WITHIN: Duration = Duration::from_secs(30);

    // What the heartbeat's thread kept is let go with what is to
    // be said of it: that the thread is back from its write, where
    // a step warned behind it. Said as the write answered, a state
    // that failed the keeper's write read as taking writes again.
    #[test]
    fn the_heartbeats_thread_is_let_go_as_back_from_a_write_a_step_warned_of() {
        let (_home, guard) = of_two_disks();
        let state = guard.state();
        let mut beaten = guard.beaten.lock().unwrap();
        (beaten.out).push(Out::asked(state, 100.0, By::Heartbeat).of(Asking::Write));
        let warned = beaten.steps((Path::new("/one"), Asking::Room), 103.0);
        let back = beaten.kept(state, 104.0);
        let held = beaten.returned(state, By::Heartbeat);
        let said = format!(
            "disk-guard: the heartbeat's thread is back from its write into {} after 4 s",
            state.display()
        );
        assert_eq!(
            (warned.is_some(), back, held.is_some()),
            (true, Some(said), false),
            "a step that went out three seconds behind the heartbeat's write into the \
             state didn't warn of it; or that thread, let go, wasn't handed the line \
             of its return from the write; or it was held as out still"
        );
    }

    // Keepers that are done are out on no write, though their
    // thread still waits for the status to be let go in: a step
    // that holds the status through its own write, and takes it
    // again first, finds the state's disk free to ask and says
    // nothing of a write that returned; and the thread lets
    // itself go as it is dropped. Found out until let go, the
    // step warned of a write nobody was making, for as long as
    // its own had taken. The case holds the status as that step
    // does, and the thread is let go on a thread of its own:
    // while its keepers write a step warns of them, and from the
    // thread's saying them done, which it does with no status
    // had, none does.
    #[test]
    fn keepers_done_are_out_on_no_write_while_their_thread_waits_for_the_status() {
        let (_home, guard) = of_two_disks();
        let (state, two) = (Path::new("/one"), Path::new("/two"));
        let (kept, ()) = Beaten::keeps(&guard.beaten, state, |_| ()).unwrap();
        let (later, began) = (wall_now() + 3.0, Instant::now());
        let keeps = |held: &Beaten| {
            let writes = |out: &Out| out.by == By::Heartbeat && out.is_out();
            held.out.iter().any(writes)
        };
        let (writing, pacer, beside, of_it) = std::thread::scope(|scope| {
            let mut held = guard.beaten.lock().unwrap();
            let writing = held.steps((two, Asking::Room), later).is_some();
            held.returned(two, By::Step);
            scope.spawn(move || drop(kept));
            while keeps(&held) {
                assert!(
                    began.elapsed() < SAID_WITHIN,
                    "the heartbeat's thread, let go while a step held the status, \
                     didn't say its keepers done before it had the status"
                );
                std::thread::yield_now();
            }
            let pacer = held.asks(later, By::Step).0;
            let beside = held.begun(two, later, By::Step);
            (writing, pacer, beside, held.begun(state, later, By::Step))
        });
        let listed = guard.beaten.lock().unwrap();
        let listed = keeps(&listed);
        assert_eq!(
            (writing, pacer, beside, of_it, listed),
            (
                true,
                vec![PathBuf::from("/one"), PathBuf::from("/two")],
                (true, None),
                (true, None),
                false
            ),
            "a step that went out while the heartbeat's keepers wrote didn't warn \
             of their write; or a pacer's beat left out the disk they had written \
             on, the keepers done and their thread only waiting for the status; or \
             a step that went out beside that disk, or on it, three seconds on said \
             something of the write or made no measure; or the thread, let go, was \
             listed as out still"
        );
    }

    // What the keepers are told is read before the thread is held
    // as out: read with the thread held already, a read that
    // unwound left it held with nothing to let it go.
    #[test]
    fn what_the_keepers_are_told_is_read_before_the_thread_is_held_as_out() {
        let (_home, guard) = of_two_disks();
        let held = |held: &Beaten| held.out.iter().any(|out| out.by == By::Heartbeat);
        let read = Beaten::keeps(&guard.beaten, guard.state(), held).map(|(_kept, read)| read);
        assert_eq!(
            read,
            Some(false),
            "the heartbeat's thread began no keeping with the step in; or what its \
             keepers are told was read with the thread held as out on the state \
             already"
        );
    }
}
