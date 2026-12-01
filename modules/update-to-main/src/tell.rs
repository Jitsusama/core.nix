//! What the follower tells the person: that the machine can't update, once
//! each time it stops being able to, so a machine that keeps itself
//! current says so when it no longer does. An update that failed at new
//! heads is told, and a refusal only a person's ask gets past; a refusal
//! for being busy isn't, since it passes by itself, nor a build that lost
//! its builders while it's still asked for again soon.
//!
//! A pause is told once it's a day old, once for each pause. On 18
//! November a laptop's follower was paused and its asks were refused once
//! a minute for twelve days, untold, while the machine sat on a generation
//! sixteen days old: a pause is a person's ask, so its refusal never
//! passes by itself, but one kept a minute or an hour on purpose shouldn't
//! be told either.

use crate::follows::Followed;
use crate::held::{self, By, RESUME};

/// How old a pause is before it's told, in seconds.
pub const PAUSE_TOLD_AFTER: u64 = 24 * 60 * 60;

/// The failures already told and the one still to tell.
#[derive(Debug, Default)]
pub struct Telling {
    /// The heads whose failure has been told, so heads that keep failing
    /// are told once however often they're asked for.
    told: Option<Followed>,
    /// Why the machine can't update, until it's been said.
    untold: Option<String>,
    /// The pause last told, so each is told once.
    pause_told: Option<By>,
}

impl Telling {
    /// Counts an update at `heads` that failed for `why`.
    pub fn failed(&mut self, heads: &Followed, why: &str) {
        if self.told.as_ref() != Some(heads) {
            self.told = Some(heads.clone());
            self.untold = Some(why.to_owned());
        }
    }

    /// Counts a refusal for `why` that waits for a person's ask.
    pub fn waits(&mut self, why: &str) {
        self.untold = Some(why.to_owned());
    }

    /// Counts an update that went through, so the next failure is told.
    pub fn went_through(&mut self) {
        self.told = None;
    }

    /// Counts an ask refused for `why` at `now`, in seconds since 1970,
    /// telling a pause once it's a day old, once.
    pub fn refused(&mut self, why: &str, now: u64) {
        let Some(by) = held::paused_by(why) else {
            return;
        };
        let old = now.saturating_sub(by.at);
        if old < PAUSE_TOLD_AFTER || self.pause_told.as_ref() == Some(&by) {
            return;
        }
        let days = old / PAUSE_TOLD_AFTER;
        self.untold = Some(format!(
            "updates have been paused for {days} day{}, since uid {} asked, so this machine \
             hasn't updated itself since; `update-to-main {RESUME}` lets it",
            if days == 1 { "" } else { "s" },
            by.uid
        ));
        self.pause_told = Some(by);
    }

    /// Why the machine can't update, once.
    pub fn take(&mut self) -> Option<String> {
        self.untold.take()
    }
}

#[cfg(test)]
mod tests {
    use super::PAUSE_TOLD_AFTER;
    use crate::follow::tests::{at, refused};
    use crate::follow::{DROPPED_AGAIN, DROPPED_TRIES, FAILED_AGAIN, Follower};
    use crate::follows::Followed;
    use crate::held::{self, Held};
    use crate::line::Line;
    use crate::update::NEEDS_HOLD;
    use std::time::Instant;

    /// A refusal of a pause asked by uid 1000 at `at`, in the daemon's own
    /// words.
    fn paused_at(at: u64) -> Line {
        let mut held = Held::default();
        held::changed(&mut held, "pause", 1000, at);
        refused(&held::said_of(&held))
    }

    #[test]
    fn a_pause_is_told_once_a_day_old_and_once() {
        let mut f = Follower::default();
        let t = Instant::now();
        let paused = paused_at(1_000);
        f.asked(at("a"), &paused, "", None, t);
        assert_eq!(f.to_tell(), None, "a pause was told as it was refused");
        f.refused(&paused, 1_000 + PAUSE_TOLD_AFTER - 1);
        assert_eq!(f.to_tell(), None, "a pause under a day old was told");
        f.refused(&paused, 1_000 + PAUSE_TOLD_AFTER * 12);
        let told = f.to_tell().expect("a pause twelve days old went untold");
        assert!(
            told.contains("12 days") && told.contains("uid 1000"),
            "a pause was told without how long or who: {told}"
        );
        assert!(
            told.contains("`update-to-main resume`"),
            "a pause was told without the way out: {told}"
        );
        f.refused(&paused, 1_000 + PAUSE_TOLD_AFTER * 13);
        assert_eq!(f.to_tell(), None, "the same pause was told again");
    }

    #[test]
    fn a_new_pause_is_told_again_and_a_busy_refusal_never() {
        let mut f = Follower::default();
        let day = PAUSE_TOLD_AFTER;
        f.refused(&paused_at(0), day * 2);
        assert!(f.to_tell().is_some(), "a pause two days old went untold");
        f.refused(&paused_at(day * 3), day * 5);
        assert!(
            f.to_tell().is_some(),
            "a pause asked after the first was resumed went untold"
        );
        f.refused(&refused("a call is on"), day * 9);
        assert_eq!(f.to_tell(), None, "a busy refusal was told as a pause");
    }

    fn failed(why: &str, line: &str) -> Line {
        Line::Failed {
            commit: None,
            why: why.to_owned(),
            lines: vec![line.to_owned()],
        }
    }

    #[test]
    fn a_failed_update_is_told_once_until_its_heads_move() {
        let mut f = Follower::default();
        let t = Instant::now();
        let broke = failed("it didn't evaluate", "error: undefined variable");
        f.asked(at("a"), &broke, "", None, t);
        assert_eq!(
            f.to_tell(),
            Some("it didn't evaluate".to_owned()),
            "a failure went untold"
        );
        assert_eq!(f.to_tell(), None, "what was told was told again");
        f.asked(at("a"), &broke, "", None, t + FAILED_AGAIN);
        assert_eq!(
            f.to_tell(),
            None,
            "the same heads failing again were told again"
        );
        f.asked(at("b"), &broke, "", None, t + FAILED_AGAIN);
        assert!(f.to_tell().is_some(), "new heads failing went untold");
    }

    #[test]
    fn heads_that_fail_after_an_update_went_through_are_told_again() {
        let mut f = Follower::default();
        let t = Instant::now();
        let broke = failed("it didn't evaluate", "error: undefined variable");
        f.asked(at("a"), &broke, "", None, t);
        f.to_tell();
        let through = Line::Unchanged {
            commit: "c".to_owned(),
            followed: Followed::new(),
            boots: None,
        };
        f.asked(at("a"), &through, "", None, t + FAILED_AGAIN);
        assert_eq!(f.to_tell(), None, "an update that went through was told");
        f.asked(at("a"), &broke, "", None, t + FAILED_AGAIN * 2);
        assert!(
            f.to_tell().is_some(),
            "a failure after one that went through went untold"
        );
    }

    #[test]
    fn lost_builders_are_told_only_once_asking_again_soon_gives_up() {
        let mut f = Follower::default();
        let mut t = Instant::now();
        let lost = failed(
            "building the system on the machine's builders failed (exit status: 1)",
            "error: Nix daemon disconnected unexpectedly (maybe it crashed?)",
        );
        for _ in 0..DROPPED_TRIES {
            f.asked(at("a"), &lost, "", None, t);
            assert_eq!(f.to_tell(), None, "a build asked for again soon was told");
            t += DROPPED_AGAIN;
        }
        f.asked(at("a"), &lost, "", None, t);
        assert!(
            f.to_tell().is_some(),
            "builders lost past its tries went untold"
        );
    }

    #[test]
    fn a_busy_machine_is_never_told_and_one_waiting_for_a_person_is() {
        let mut f = Follower::default();
        let t = Instant::now();
        f.asked(at("a"), &refused("a call is on"), "", None, t);
        assert_eq!(
            f.to_tell(),
            None,
            "a refusal that passes by itself was told"
        );
        let why = format!("{NEEDS_HOLD} nix-daemon.service, which waits for a hold");
        f.asked(at("a"), &refused(&why), "refused", None, t);
        assert_eq!(f.to_tell(), Some(why), "a wait for a person went untold");
    }
}
