//! Says whether a pass weighs the windows whole at its end.
//!
//! The windows are weighed at once when a mark comes or goes or niri's
//! focus moves, which wake the sorter (`src/low.rs`), and they were
//! weighed again at every pass's end, once a second, for what wakes
//! nothing: a pi starting in a window, a host's unit coming or going, a
//! window Joel stays at coming to be held, a hold ageing out, a weight
//! that couldn't be set. On 18 December that weigh was 14% of the
//! sorter's time, sixty a minute beside seven marks, each reading every
//! window's and host's processes and settings to find them as they were.
//!
//! So a pass's end weighs whole only while something stirs: for [`AFTER`]
//! ends after a wake, after what runs in the windows and hosts changes,
//! which is their names and process lists read at each end, far less than
//! a weigh, and while Joel is at a window that isn't held yet, which a
//! weigh takes up by the clock alone. With nothing stirring it weighs on
//! the pass after each that counts the orchestrators
//! ([`real_time::EVERY`]), whose count ranks the hosts, so what only the
//! clock moves waits that many passes at most: a hold ageing out, memory
//! no longer kept, a pi no longer starting, a host's memory crossing its
//! floor, a weight tried again after a failure, a program that execs
//! another in a window under the same pid.

use crate::real_time;

/// How many pass ends after something stirred weigh whole: the one that
/// ends the pass it stirred in, as every pass's did, and the next, which
/// tries again at once what the first couldn't set.
pub const AFTER: u32 = 2;

/// What stirred the windows last, and how long ago.
#[derive(Default)]
pub struct Stirred {
    /// What ran in the windows and hosts at the last pass's end.
    running: Option<String>,
    /// How many pass ends have gone by since something stirred.
    quiet: u32,
    /// How many passes have ended.
    passes: u32,
}

impl Stirred {
    /// Something stirred: a mark came or went, the focus moved, or Joel is
    /// at a window not held yet.
    pub fn stir(&mut self) {
        self.quiet = 0;
    }

    /// Whether the pass ending now weighs the windows whole, `running`
    /// being what runs in the windows and hosts.
    pub fn weighs(&mut self, running: String) -> bool {
        if self.running.as_deref() != Some(running.as_str()) {
            self.running = Some(running);
            self.quiet = 0;
        }
        let weighs = self.quiet < AFTER || self.passes % real_time::EVERY == 1;
        self.quiet = self.quiet.saturating_add(1);
        self.passes = self.passes.wrapping_add(1);
        weighs
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Which of `passes` ends weigh whole with the same processes running
    /// throughout.
    fn weighing(stirred: &mut Stirred, passes: u32) -> Vec<u32> {
        (0..passes)
            .filter(|_| stirred.weighs("kitty-1.scope 7\n".to_owned()))
            .collect()
    }

    #[test]
    fn a_sorter_just_started_weighs_at_its_first_ends() {
        let mut stirred = Stirred::default();
        assert_eq!(weighing(&mut stirred, 2), [0, 1]);
    }

    #[test]
    fn with_nothing_stirring_it_weighs_the_pass_after_each_that_counts_orchestrators() {
        let mut stirred = Stirred::default();
        assert_eq!(
            weighing(&mut stirred, 17),
            [0, 1, 6, 11, 16],
            "the orchestrators are counted on passes 0, 5, 10 and 15"
        );
    }

    #[test]
    fn a_stir_weighs_the_end_of_its_pass_and_the_next() {
        let mut stirred = Stirred::default();
        weighing(&mut stirred, 8);
        stirred.stir();
        assert_eq!(
            weighing(&mut stirred, 3),
            [0, 1],
            "passes 8 and 9, then quiet"
        );
    }

    #[test]
    fn a_change_in_what_runs_weighs_at_once_and_the_pass_after() {
        let mut stirred = Stirred::default();
        weighing(&mut stirred, 7);
        assert!(
            stirred.weighs("kitty-1.scope 7\n9\n".to_owned()),
            "a process started in a window"
        );
        assert_eq!(
            (0..3)
                .filter(|_| stirred.weighs("kitty-1.scope 7\n9\n".to_owned()))
                .collect::<Vec<_>>(),
            [0],
            "the pass after, then quiet again"
        );
    }

    #[test]
    fn a_window_unheld_through_every_pass_is_weighed_at_each() {
        let mut stirred = Stirred::default();
        let weighed: Vec<u32> = (0..6)
            .filter(|_| {
                stirred.stir();
                stirred.weighs("kitty-1.scope 7\n".to_owned())
            })
            .collect();
        assert_eq!(weighed, [0, 1, 2, 3, 4, 5]);
    }
}
