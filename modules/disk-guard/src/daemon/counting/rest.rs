//! What the guard tells a count under way: to stop, or, where its
//! machine walks disks that keep no trees, to rest where it is through
//! a writers' hold. A walk cut short keeps nothing of the disk it was
//! reading and begins again at its first folder, so on a machine whose
//! work lays a hold every few minutes a walk stood down for each would
//! never end. Resting, it reads nothing while the hold stands and goes
//! on from the folder it was in, with all it had in mind.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::Thread;

/// What every line said of a count under way opens with.
const COUNT: &str = "disk-guard: the count of the disks for their account";

/// What a count under way is told, which its own thread asks between
/// one read and the next.
#[derive(Clone, Default)]
pub(super) struct Told {
    /// Set for it to stop at the next file's runs, or the next folder.
    stop: Arc<AtomicBool>,
    /// Set for it to read nothing until it is told to go on or to stop.
    rests: Arc<AtomicBool>,
}

/// What a count under way is to do, as a step of the guard finds the
/// machine.
pub(super) enum Heed<'a> {
    /// Read on, from where it rested if it did.
    GoOn,
    /// Read nothing until the writers' hold is over.
    Rest,
    /// End, for what the words given say after «stands down for».
    Stop(&'a str),
}

impl Told {
    /// Whether the count is to stop, asked by its own thread. Told to
    /// rest, the thread waits here, reading nothing, until the guard
    /// tells it to go on or to stop: the guard wakes it as it tells
    /// either, and a wake for nothing finds it told to rest still.
    pub(super) fn stops(&self) -> bool {
        while self.rests.load(Ordering::Relaxed) && !self.stopped() {
            std::thread::park();
        }
        self.stopped()
    }

    fn stopped(&self) -> bool {
        self.stop.load(Ordering::Relaxed)
    }

    /// Tells the count on `thread` what `heed` says, and has `says`
    /// say it where it is news: once as a rest begins, once as it
    /// ends, once as the count is stopped, and nothing of a count
    /// already stopped. A rest is told before it is said and its end
    /// said before it is told, so a count never reads between the two
    /// lines; a stop is said first too, since the count's own thread
    /// says its end as it stops and the log reads in the order things
    /// came about.
    pub(super) fn heeds(&self, heed: &Heed<'_>, thread: &Thread, says: &dyn Fn(&str)) {
        if self.stopped() {
            return;
        }
        match heed {
            Heed::GoOn if self.rests.load(Ordering::Relaxed) => {
                says(&format!(
                    "{COUNT} goes on from where it rested, the writers' hold being over"
                ));
                self.rests.store(false, Ordering::Relaxed);
                thread.unpark();
            }
            Heed::GoOn => {}
            Heed::Rest => {
                if !self.rests.swap(true, Ordering::Relaxed) {
                    says(&format!(
                        "{COUNT} rests where it is for a writers' hold, reading nothing, \
                         and goes on from there as the hold ends"
                    ));
                }
            }
            Heed::Stop(why) => {
                says(&format!("{COUNT} stands down for {why}"));
                self.stop.store(true, Ordering::Relaxed);
                thread.unpark();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Heed, Told};
    use std::sync::Mutex;

    /// What `told` says as it heeds each of `heeds` in turn, for the
    /// thread that asks.
    fn said(told: &Told, heeds: &[Heed<'_>]) -> Vec<String> {
        let lines = Mutex::new(Vec::new());
        for heed in heeds {
            told.heeds(heed, &std::thread::current(), &|line| {
                lines.lock().unwrap().push(line.to_owned());
            });
        }
        lines.into_inner().unwrap()
    }

    #[test]
    fn a_rest_and_its_end_are_each_said_once_and_a_count_stopped_hears_no_more() {
        let told = Told::default();
        let lines = said(
            &told,
            &[Heed::GoOn, Heed::Rest, Heed::Rest, Heed::GoOn, Heed::GoOn],
        );
        let words: Vec<bool> = ["rests where it is for a writers' hold", "goes on from"]
            .iter()
            .zip(&lines)
            .map(|(words, line)| line.contains(words))
            .collect();
        assert_eq!(
            (lines.len(), words),
            (2, vec![true, true]),
            "a rest and its end, once each and in that order: {lines:?}"
        );
        assert!(!told.stops(), "a count told to go on isn't told to stop");
        let lines = said(
            &told,
            &[
                Heed::Rest,
                Heed::Stop("the end of its hours, keeping nothing"),
                Heed::GoOn,
                Heed::Rest,
                Heed::Stop("a nearly full disk"),
            ],
        );
        assert_eq!(lines.len(), 2, "a rest, a stop, and no more: {lines:?}");
        assert!(
            lines[1].ends_with("stands down for the end of its hours, keeping nothing"),
            "the stop says why as it was given: {lines:?}"
        );
        // Told to rest and to stop both, it stops: asked here on the
        // thread that was woken, which so waits for nothing.
        assert!(told.stops(), "a count stopped while it rests still rests");
    }
}
