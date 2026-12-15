//! What the heartbeat's thread keeps beside the status, held as out
//! on the guard's state for as long as its keepers write there.

use super::super::super::wall_now;
use super::{Asking, Beaten, By, Out};
use std::path::Path;
use std::sync::{Mutex, PoisonError};

/// What the heartbeat's thread keeps beside the status, held as
/// out on the guard's state from its beginning until it is let
/// go: its keepers write there, on a disk the guard watches and as
/// likely the one a step waits on. Held as out by nothing, a write
/// that didn't return left a step that went out after it with no
/// line, and no thread to name a disk.
pub(in crate::daemon) struct Kept<'a>(&'a Mutex<Beaten>, &'a Path);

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
        let out = Out::asked(state, wall_now(), By::Heartbeat).of(Asking::Write);
        held.out.push(out);
        Some((Kept(beaten, state), read))
    }

    /// Lets the heartbeat's thread go from what it kept in `state`,
    /// done at `now`, with what is said of it handed back unsaid:
    /// that it is back from its write, where a step warned of it.
    fn kept(&mut self, state: &Path, now: f64) -> Option<String> {
        self.returned(state, By::Heartbeat)?.back(now)
    }
}

impl Drop for Kept<'_> {
    fn drop(&mut self) {
        // Timed before the status is waited for, which a write of
        // the step's can hold.
        let now = wall_now();
        let mut beaten = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(back) = beaten.kept(self.1, now) {
            say!("{back}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::stepped::of_two_disks;
    use super::{Asking, Beaten, By, Out};
    use std::path::Path;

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

    // What the keepers are told is read in the one hold that
    // begins them, before the thread is held as out. Read in a
    // hold of its own after, the thread's wait for a status the
    // step was writing read as a write into the state; read with
    // the thread held already, a read that unwound left it held
    // with nothing to let it go.
    #[test]
    fn what_the_keepers_are_told_is_read_in_the_hold_that_begins_them() {
        let (_home, guard) = of_two_disks();
        let looks = |held: &Beaten| {
            let out = held.out.iter().any(|out| out.by == By::Heartbeat);
            (guard.beaten.try_lock().is_err(), out)
        };
        let read = Beaten::keeps(&guard.beaten, guard.state(), looks).map(|(_kept, read)| read);
        assert_eq!(
            read,
            Some((true, false)),
            "the heartbeat's thread began no keeping with the step in; or what its \
             keepers are told was read with the status let go, or with the thread \
             held as out on the state already"
        );
    }
}
