//! The writers' hold: the mark and the call that keep the guard's own
//! reading and writing off the disk while its owner is using it.

use super::Guard;
use crate::calls::{Heard, UNSURE};
use std::fs;

/// Whether a call is on, given what the accounts' files say now, at the
/// monotonic time `now`, and when one was `last` heard on: one heard on
/// goes on through [`UNSURE`] of no file saying anything,
/// and ends at once when one says none is on. Answers with when a call
/// was last heard on, for the next look.
fn call_goes_on(heard: &Heard, last: Option<f64>, now: f64) -> Option<f64> {
    match heard {
        Heard::On(_) => Some(now),
        Heard::Off => None,
        Heard::Nothing => last.filter(|at| (0.0..UNSURE).contains(&(now - at))),
    }
}

impl Guard {
    /// Notes whether a writers' hold stands, and says so in the log as one
    /// begins and ends: a mark another program leaves while the disk's
    /// writes must wait for what Joel is using, of which only the presence
    /// counts, or a call an account's calls-heard says is on, at the
    /// monotonic time `now`.
    pub(super) fn heed_holds(&mut self, now: f64) {
        let mark = self
            .config
            .writer_holds
            .iter()
            .find(|mark| fs::symlink_metadata(mark).is_ok());
        let heard = self
            .config
            .calls_heard
            .as_ref()
            .map_or(Heard::Nothing, |runtimes| {
                crate::calls::heard(runtimes, std::time::SystemTime::now())
            });
        self.call_heard = call_goes_on(&heard, self.call_heard, now);
        let held = mark.is_some() || self.call_heard.is_some();
        if held != self.writers_held {
            let holds = "so no pass, listing, collection, measure or marks start short of \
                         nearly full";
            match (mark, heard) {
                (Some(mark), _) => say!("disk-guard: {} stands, {holds}", mark.display()),
                (None, Heard::On(file)) => {
                    say!(
                        "disk-guard: a call is on, as {} says, {holds}",
                        file.display()
                    );
                }
                _ => say!("disk-guard: the writers' hold is over"),
            }
        }
        self.writers_held = held;
    }
}

#[cfg(test)]
mod tests {
    use super::{Heard, call_goes_on};

    #[test]
    fn a_call_goes_on_a_minute_through_silence_and_ends_at_a_word() {
        let on = Heard::On(std::path::PathBuf::from("/run/user/1000/calls-heard"));
        assert_eq!(call_goes_on(&on, None, 100.0), Some(100.0));
        assert_eq!(
            call_goes_on(&Heard::Nothing, Some(100.0), 159.0),
            Some(100.0),
            "a call ended the moment its account said nothing"
        );
        assert_eq!(
            call_goes_on(&Heard::Nothing, Some(100.0), 160.0),
            None,
            "a call went on past a minute of nothing said"
        );
        assert_eq!(
            call_goes_on(&Heard::Off, Some(100.0), 101.0),
            None,
            "a call went on though its account said it ended"
        );
        assert_eq!(
            call_goes_on(&Heard::Nothing, None, 100.0),
            None,
            "silence began a call"
        );
    }
}
