//! Holds agents' work to one processor while the machine runs on its
//! battery, and gives it back at the charger.
//!
//! On 15 December the laptop ran 49 minutes off its dock, 77% to 51%,
//! with a terminal and a browser in use. A read of every cgroup put the
//! whole machine at 336% of one processor, 303% of it not Joel's, and
//! 87% of one processor sat in jobs-work.slice, where agents' commands
//! run. Nothing held that work down on battery, and a check begun there
//! could have taken every processor.
//!
//! So while the machine runs on its battery, as src/power.rs follows it,
//! jobs-work.slice is held to one processor by a quota, a runtime
//! property on the account's manager, gone at the next boot. One
//! processor is that night's figure: half of one, laid by hand on all of
//! jobs.slice, made a timed read a cloud check waits on miss its second
//! and plain commands take fifteen to thirty seconds where they take
//! one, and one whole missed none.
//!
//! It holds jobs-work.slice alone. jobs.slice holds Joel's own terminal
//! work too, in jobs-awaited.slice, and timed work whose results fail
//! when it waits; agents.slice holds the kitty that draws the window he
//! is at; and build.slice holds his own builds beside agents', which
//! nothing here tells apart. A call brakes those (src/brake.rs) for its
//! length; a battery lasts hours. So an agent's Nix build is not held on
//! battery, nor is what the agents, the node and the daemons draw at
//! rest, each its own program's to mend.
//!
//! A call's brake never touches jobs-work.slice, so the two don't meet:
//! under a call the slice is held to one processor inside a jobs.slice
//! held to a quarter.
//!
//! A quota the slice holds as the hold takes it is somebody's, a hand's,
//! and is kept and put back at the charger; one at or under one
//! processor is left as it is and the hold never claims it. One laid
//! over the hold while it stands is somebody's too: the slice is held
//! again, and theirs is what the charger puts back. A quota cleared
//! while the hold stands is laid again, since nothing says who cleared
//! it. At the charger a slice that reads other than the hold's own
//! quota was changed by somebody, and is left as they set it. What
//! stood is kept in memory alone: a sorter that stops gives the slice
//! back to no quota, as the unit's stop does for a call's brake.
//!
//! A set to hold that was said to fail may still have landed, as one
//! the manager took after busctl gave up waiting. So after such a set a
//! slice reading the hold's own quota is taken for this sorter's: on
//! battery it is laid again, which changes nothing and claims it, and at
//! the charger it is let go. A hand that laid exactly one processor in
//! that half minute is told from it by nothing, and loses it at the
//! charger; the doubt ends at the first set that lands, or the first
//! look at the charger that reads the slice otherwise.
//!
//! The work held can lift the hold itself, since the quota is a
//! property any process of the account may set: it is laid again, but a
//! set made within [`AGAIN`] of the last waits, so a job clearing it
//! every second runs free most of that time. The journal says each
//! time; a quota the account can't write is a larger thing than this.

use crate::brake;
use std::time::{Duration, Instant};

/// The slice held on battery, and the manager it's on.
pub const HELD: (&str, &str) = ("--user", "jobs-work.slice");

/// What it's held to: one processor's time, in microseconds each second.
pub const QUOTA: u64 = 1_000_000;

/// A quota systemd reads as none.
const UNLIMITED: u64 = u64::MAX;

/// How long after a set, landed or failed, the next waits, so a refusal
/// or something clearing the hold costs one busctl run and one journal
/// line each half minute rather than each look.
pub const AGAIN: Duration = Duration::from_secs(30);

/// Where the hold stands on [`HELD`].
#[derive(Default)]
pub struct Hold {
    /// Whether the slice stands held by this sorter.
    holding: bool,
    /// The quota the slice held as the hold took it, or that somebody
    /// laid over it since, which the charger puts back.
    stood: Option<u64>,
    /// What the set now out asks: to hold, or to let go.
    asking: Option<bool>,
    /// Whether a set to hold was said to fail and may have landed.
    unsure: bool,
    /// When the last set was made.
    last: Option<Instant>,
}

impl Hold {
    /// The quota to set on the slice `now`, if any, the machine
    /// `on_battery` or not and the slice's cpu.max reading `cpu_max`:
    /// none where the slice can't be read, as before it is first made.
    pub fn step(&mut self, on_battery: bool, cpu_max: Option<&str>, now: Instant) -> Option<u64> {
        let cpu_max = cpu_max?;
        let reads = brake::per_second(cpu_max);
        if self
            .last
            .is_some_and(|last| now.saturating_duration_since(last) < AGAIN)
        {
            return None;
        }
        // A set to hold said to fail that landed all the same.
        let landed_late = self.unsure && !self.holding && reads == Some(QUOTA);
        if on_battery {
            if landed_late {
                // Laid again to claim it; what stood is as that set kept it.
                self.asking = Some(true);
                return Some(QUOTA);
            }
            if reads.is_some_and(|reads| reads <= QUOTA) {
                return None;
            }
            if reads.is_some() || !self.holding {
                self.stood = reads;
            }
            self.asking = Some(true);
            return Some(QUOTA);
        }
        if !self.holding && !landed_late {
            self.unsure = false;
            return None;
        }
        if reads != Some(QUOTA) {
            // Somebody changed it under the hold, and theirs stays.
            self.holding = false;
            self.stood = None;
            return None;
        }
        self.asking = Some(false);
        Some(self.stood.unwrap_or(UNLIMITED))
    }

    /// The set [`Hold::step`] gave landed at `now`. It answers what the
    /// journal says of it.
    pub fn set(&mut self, now: Instant) -> String {
        self.last = Some(now);
        self.unsure = false;
        if self.asking.take() == Some(true) {
            let again = self.holding;
            self.holding = true;
            match (again, self.stood) {
                (true, _) => {
                    "Found agents' work no longer held on battery, and held it again".to_owned()
                }
                (false, Some(stood)) => format!(
                    "Held agents' work to one processor, the machine on its battery, over the \
                     {stood} microseconds a second another laid on it"
                ),
                (false, None) => {
                    "Held agents' work to one processor, the machine on its battery".to_owned()
                }
            }
        } else {
            self.holding = false;
            match self.stood.take() {
                Some(stood) => format!(
                    "Put agents' work back to the {stood} microseconds a second another laid \
                     on it, the machine on its charger"
                ),
                None => "Let go of agents' work, the machine on its charger".to_owned(),
            }
        }
    }

    /// The set [`Hold::step`] gave failed at `now`, and is tried again
    /// once [`AGAIN`] has passed.
    pub fn failed(&mut self, now: Instant) {
        self.last = Some(now);
        self.unsure |= self.asking.take() == Some(true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FREE: Option<&str> = Some("max 100000\n");
    const ONE: Option<&str> = Some("100000 100000\n");

    /// A hold standing on a slice that held no quota, and when it was set.
    fn standing() -> (Hold, Instant) {
        let now = Instant::now();
        let mut hold = Hold::default();
        assert_eq!(
            hold.step(true, FREE, now),
            Some(QUOTA),
            "a free slice on battery wasn't held to one processor"
        );
        hold.set(now);
        (hold, now + AGAIN)
    }

    #[test]
    fn the_battery_holds_agents_work_and_the_charger_lets_it_go() {
        let now = Instant::now();
        let mut hold = Hold::default();
        assert_eq!(
            hold.step(false, FREE, now),
            None,
            "a slice on the charger was set"
        );
        assert_eq!(HELD, ("--user", "jobs-work.slice"), "the slice held moved");
        assert_eq!(
            hold.step(true, FREE, now),
            Some(1_000_000),
            "a free slice on battery wasn't held to one processor"
        );
        assert_eq!(
            hold.set(now),
            "Held agents' work to one processor, the machine on its battery"
        );
        let later = now + AGAIN;
        assert_eq!(
            hold.step(true, ONE, later),
            None,
            "a hold that stood was set again"
        );
        assert_eq!(
            hold.step(false, ONE, later),
            Some(u64::MAX),
            "the charger didn't give every processor back"
        );
        assert_eq!(
            hold.set(later),
            "Let go of agents' work, the machine on its charger"
        );
        assert_eq!(
            hold.step(false, FREE, later + AGAIN),
            None,
            "a slice let go was set again"
        );
    }

    // On 8 December a call's end wrote jobs.slice's quota to none over
    // one a hand had set that afternoon, and nobody was told.
    #[test]
    fn a_quota_that_stood_is_put_back_at_the_charger() {
        let now = Instant::now();
        let mut hold = Hold::default();
        assert_eq!(
            hold.step(true, Some("400000 100000\n"), now),
            Some(QUOTA),
            "a hand's 4 processors kept the hold off"
        );
        assert_eq!(
            hold.set(now),
            "Held agents' work to one processor, the machine on its battery, over the 4000000 \
             microseconds a second another laid on it"
        );
        let later = now + AGAIN;
        assert_eq!(
            hold.step(false, ONE, later),
            Some(4_000_000),
            "the charger didn't put back the 4 processors that stood"
        );
        assert_eq!(
            hold.set(later),
            "Put agents' work back to the 4000000 microseconds a second another laid on it, the \
             machine on its charger"
        );
    }

    #[test]
    fn a_quota_at_or_under_the_holds_is_somebodys_and_is_never_claimed() {
        let now = Instant::now();
        for theirs in ["50000 100000\n", "100000 100000\n"] {
            let mut hold = Hold::default();
            assert_eq!(
                hold.step(true, Some(theirs), now),
                None,
                "a slice somebody held to {theirs:?} was set on battery"
            );
            assert_eq!(
                hold.step(false, Some(theirs), now),
                None,
                "a quota of {theirs:?} this sorter never laid was cleared at the charger"
            );
        }
    }

    #[test]
    fn a_quota_somebody_set_under_the_hold_is_left_at_the_charger() {
        for theirs in [Some("50000 100000\n"), Some("400000 100000\n"), FREE] {
            // A hold over the 3 processors a hand had laid.
            let now = Instant::now();
            let mut hold = Hold::default();
            assert_eq!(hold.step(true, Some("300000 100000\n"), now), Some(QUOTA));
            hold.set(now);
            let later = now + AGAIN;
            assert_eq!(
                hold.step(false, theirs, later),
                None,
                "{theirs:?}, set under the hold, was written over at the charger"
            );
            assert_eq!(
                hold.step(true, FREE, later + AGAIN),
                Some(QUOTA),
                "the next battery didn't hold the slice anew"
            );
            assert_eq!(
                hold.set(later + AGAIN),
                "Held agents' work to one processor, the machine on its battery",
                "a hold let go by somebody's hand still kept what stood before it"
            );
        }
    }

    #[test]
    fn a_hold_cleared_or_raised_on_battery_is_laid_again_once_it_has_waited() {
        let (mut hold, later) = standing();
        let sooner = later
            .checked_sub(Duration::from_secs(1))
            .expect("an instant the wait past now has no second before it");
        assert_eq!(
            hold.step(true, FREE, sooner),
            None,
            "a hold cleared within the wait was fought at once"
        );
        assert_eq!(
            hold.step(true, FREE, later),
            Some(QUOTA),
            "a hold cleared on battery wasn't laid again"
        );
        assert_eq!(
            hold.set(later),
            "Found agents' work no longer held on battery, and held it again"
        );
        // Raised by a hand to 2 processors: held again, and theirs is
        // what the charger puts back.
        let raised = later + AGAIN;
        assert_eq!(
            hold.step(true, Some("200000 100000\n"), raised),
            Some(QUOTA),
            "a hold raised on battery wasn't laid again"
        );
        assert_eq!(
            hold.set(raised),
            "Found agents' work no longer held on battery, and held it again"
        );
        // Cleared after that: laid again, and the hand's 2 processors,
        // which no clearing names anybody's, are still what stood.
        let cleared = raised + AGAIN;
        assert_eq!(
            hold.step(true, FREE, cleared),
            Some(QUOTA),
            "a hold cleared on battery wasn't laid again"
        );
        hold.set(cleared);
        assert_eq!(
            hold.step(false, ONE, cleared + AGAIN),
            Some(2_000_000),
            "the 2 processors a hand laid over the hold weren't put back"
        );
    }

    // Council 000003 on core#12398: a set to hold that busctl gave up on
    // and the manager took all the same was never claimed, so the slice
    // stayed at one processor on the charger.
    #[test]
    fn a_hold_said_to_fail_that_landed_is_this_sorters() {
        // Found landed while still on battery: laid again and claimed,
        // the hand's 4 processors kept.
        let now = Instant::now();
        let mut hold = Hold::default();
        assert_eq!(hold.step(true, Some("400000 100000\n"), now), Some(QUOTA));
        hold.failed(now);
        let later = now + AGAIN;
        assert_eq!(
            hold.step(true, ONE, later),
            Some(QUOTA),
            "a hold that landed after its set was said to fail wasn't claimed"
        );
        assert_eq!(
            hold.set(later),
            "Held agents' work to one processor, the machine on its battery, over the 4000000 \
             microseconds a second another laid on it"
        );
        assert_eq!(
            hold.step(false, ONE, later + AGAIN),
            Some(4_000_000),
            "the 4 processors that stood under a hold landed late weren't put back"
        );
        // Found landed only at the charger: let go.
        let mut hold = Hold::default();
        assert_eq!(hold.step(true, FREE, now), Some(QUOTA));
        hold.failed(now);
        assert_eq!(
            hold.step(false, ONE, later),
            Some(u64::MAX),
            "a hold that landed late stayed on the slice at the charger"
        );
        assert_eq!(
            hold.set(later),
            "Let go of agents' work, the machine on its charger"
        );
        // One that never landed leaves no doubt behind it: a hand's one
        // processor laid on the charger afterwards is the hand's.
        let mut hold = Hold::default();
        assert_eq!(hold.step(true, FREE, now), Some(QUOTA));
        hold.failed(now);
        assert_eq!(hold.step(false, FREE, later), None, "a free slice was set");
        assert_eq!(
            hold.step(false, ONE, later + AGAIN),
            None,
            "a hand's one processor was cleared for a set that never landed"
        );
        assert_eq!(
            hold.step(true, ONE, later + AGAIN),
            None,
            "a hand's one processor was claimed for a set that never landed"
        );
    }

    #[test]
    fn a_set_that_failed_is_tried_again_once_it_has_waited() {
        let now = Instant::now();
        let mut hold = Hold::default();
        assert_eq!(hold.step(true, FREE, now), Some(QUOTA), "nothing was set");
        hold.failed(now);
        assert_eq!(
            hold.step(true, FREE, now + AGAIN / 2),
            None,
            "a refused set was tried again within the wait"
        );
        assert_eq!(
            hold.step(true, FREE, now + AGAIN),
            Some(QUOTA),
            "a refused set was never tried again"
        );
        assert_eq!(
            hold.set(now + AGAIN),
            "Held agents' work to one processor, the machine on its battery",
            "a hold that landed after a refusal was said as one found let go"
        );
        // A let-go that failed is tried again too.
        let later = now + AGAIN * 2;
        assert_eq!(hold.step(false, ONE, later), Some(u64::MAX), "not let go");
        hold.failed(later);
        assert_eq!(
            hold.step(false, ONE, later + AGAIN),
            Some(u64::MAX),
            "a let-go that failed left the slice held on the charger"
        );
    }

    #[test]
    fn a_slice_that_cant_be_read_is_never_set() {
        let now = Instant::now();
        let mut hold = Hold::default();
        assert_eq!(
            hold.step(true, None, now),
            None,
            "a slice not yet made was set on battery"
        );
        let (mut hold, later) = standing();
        assert_eq!(
            hold.step(false, None, later),
            None,
            "a slice that couldn't be read was set at the charger"
        );
        assert_eq!(
            hold.step(false, ONE, later),
            Some(u64::MAX),
            "a hold whose slice went unread a look was never let go"
        );
    }
}
