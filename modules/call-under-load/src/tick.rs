//! Whether a run is the hour's own: its timer ticks at one minute past
//! each hour, and a tick off that minute, as a timer started late makes
//! at once, starts a run that isn't. systemd is asked which tick was the
//! timer's last and whether it started this run, since what it tells a
//! run in its environment is the first tick that started the unit since
//! the account's manager last read its units, not this one's.

use crate::gate::HOUR;
use std::time::Duration;

/// How far past its minute the timer's tick may be stamped and still be
/// the hour's own, in seconds: the timer's unit holds it a minute
/// accurate, and a wake-up under the heaviest load comes seconds late.
const ON_ITS_MINUTE: u64 = 2 * 60;

/// Why a run its timer's tick started isn't the hour's, if it isn't. The
/// timer ticked `ticked` microseconds since 1970 and ticks at `minute` past
/// each hour, UTC. A tick stamped off that minute is one systemd made
/// at once as the timer started: it counts a started timer's next tick
/// from its last, and finds it already past when the timer was stopped
/// over its minute. A switch starts a timer it finds stopped, so on
/// 7 December two switches each began a whole test call in their own
/// minute, after the timer had been stopped by hand. A machine that
/// slept over the minute ticks as it wakes, off its minute too, and
/// that hour is skipped the same: its line names both.
pub fn off_its_minute(ticked: u64, minute: u64) -> Option<String> {
    let past_the_hour = (ticked / 1_000_000) % HOUR;
    let late = (past_the_hour + HOUR - (minute % 60) * 60) % HOUR;
    (late >= ON_ITS_MINUTE).then(|| {
        format!(
            "its timer ticked at :{:02}, not at :{:02}, as one does at once when it starts \
             after its minute passed, or when the machine slept over it",
            past_the_hour / 60,
            minute % 60
        )
    })
}

/// The timer whose tick starts the hour's run.
pub const TIMER: &str = "call-under-load.timer";

/// The unit the timer's tick starts for the hour's run.
pub const UNIT: &str = "call-under-load.service";

/// How long systemd is given to show the timer's last tick and the
/// unit's last end: it answers in well under a second, and a run that
/// waited longer on a machine under its heaviest load would start its
/// call late in the hour.
pub const SHOWING: Duration = Duration::from_secs(5);

/// How long after a tick a run told of it is taken as that tick's own,
/// in seconds, where systemd can't be asked: it starts the run within
/// the second, and two minutes is room for a machine under its heaviest
/// load.
pub const OWN_TICK: u64 = 2 * 60;

/// When a run's timer last ticked, in seconds since 1970, and whether
/// that tick is the one that started the run.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct Tick {
    pub at: u64,
    pub own: bool,
}

/// A time as systemd shows it when asked with `--timestamp=unix`, in
/// seconds since 1970, as `@1796762100`: none where it says no time, as
/// of a timer that never ticked, and nothing from one said another way.
fn unix(said: &str) -> Option<u64> {
    if said.is_empty() {
        return Some(0);
    }
    said.strip_prefix('@')?.parse().ok()
}

/// The time `shown` gives `property`, a block of systemd's lines.
fn time_of(shown: &str, property: &str) -> Option<u64> {
    let said = shown
        .lines()
        .find_map(|line| line.strip_prefix(property)?.strip_prefix('='))?;
    unix(said.trim())
}

/// The timer's last tick and whether it's this run's own, from what
/// systemd shows of the timer and then of the unit, asked together for
/// `LastTriggerUSec` and `InactiveEnterTimestamp`: the timer's lines, a
/// blank one, the unit's. The tick is the run's own where it came after
/// the unit's last run ended: each tick starts a run, so one after that
/// end can only have started this one, however long its start was
/// held, and one before it had its run already, so a hand started this.
/// systemd shows whole seconds, so a tick in the very second a run
/// ended is taken as that run's. Nothing from a timer that never
/// ticked, from a unit not shown, or from a time said another way.
pub fn shown_tick(shown: &str) -> Option<Tick> {
    let (timer, unit) = shown.split_once("\n\n")?;
    let at = time_of(timer, "LastTriggerUSec").filter(|at| *at > 0)?;
    let ended = time_of(unit, "InactiveEnterTimestamp")?;
    Some(Tick {
        at,
        own: at > ended,
    })
}

/// The tick systemd told a run of in its environment, in microseconds
/// since 1970, taken as the run's own where it's under [`OWN_TICK`] old
/// at `now`; nothing from words that are no number. It's the first tick
/// that started the unit since the account's manager last read its
/// units, so an old one is another run's.
pub fn told_tick(told: Option<&str>, now: u64) -> Option<Tick> {
    let at = told?.trim().parse::<u64>().ok()? / 1_000_000;
    Some(Tick {
        at,
        own: now.saturating_sub(at) < OWN_TICK,
    })
}

/// The tick a run that starts at `now` is judged by: what systemd shows
/// of its timer and unit where it answered and can be read, and else
/// what it told the run.
pub fn tick(shown: Option<&str>, told: Option<&str>, now: u64) -> Option<Tick> {
    shown.and_then(shown_tick).or_else(|| told_tick(told, now))
}

/// Why a run isn't the hour's, if it isn't: `tick` is its timer's last
/// and the timer ticks at `minute`, the minute the unit names
/// ([`off_its_minute`]). A run with no tick or no minute is one started
/// by hand, and runs; so does one whose minute is no number, and one
/// the tick didn't start: a hand did, and the tick says nothing of it.
pub fn off_the_tick(tick: Option<Tick>, minute: Option<&str>) -> Option<String> {
    let tick = tick.filter(|tick| tick.own)?;
    off_its_minute(
        tick.at.saturating_mul(1_000_000),
        minute?.trim().parse().ok()?,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    // 17:00:00 UTC on 7 December 2026 is 1_796_662_800 s since 1970.
    #[test]
    fn a_tick_off_the_timer_s_minute_isn_t_the_hour_s() {
        let at = |minute: u64, second: u64| (1_796_662_800 + minute * 60 + second) * 1_000_000;
        assert_eq!(
            off_its_minute(at(35, 0), 35),
            None,
            "a tick on its minute was kept from its hour"
        );
        assert_eq!(
            off_its_minute(at(36, 59), 35),
            None,
            "a tick late by under two minutes was kept from its hour"
        );
        assert_eq!(
            off_its_minute(at(48, 18), 35).as_deref(),
            Some(
                "its timer ticked at :48, not at :35, as one does at once when it starts \
                 after its minute passed, or when the machine slept over it"
            ),
            "a tick thirteen minutes late was taken for the hour's"
        );
        assert!(
            off_its_minute(at(37, 0), 35).is_some(),
            "a tick two minutes late was taken for the hour's"
        );
        assert!(
            off_its_minute(at(34, 59), 35).is_some(),
            "a tick a second before its minute was taken for the hour's"
        );
        assert_eq!(
            off_its_minute(at(60, 30), 59),
            None,
            "a tick that ran into the next hour wasn't counted from its own minute"
        );
    }

    // On 8 December a timer started at 17:44:24 UTC ticked at once, off
    // its minute, and its next tick was on it, at 18:35:00.
    const OFF: u64 = 1_796_751_864;
    const ON: u64 = 1_796_754_900;
    // When the run before that late tick ended, 16:35:02 UTC.
    const BEFORE: u64 = 1_796_747_702;

    /// What systemd shows of a timer that last ticked at `ticked` and of
    /// its unit, whose last run ended at `ended`, as it was read on a
    /// workstation: the timer's lines, a blank one, the unit's.
    fn shown(ticked: u64, ended: u64) -> String {
        format!(
            "InactiveEnterTimestamp=@1796764772\nLastTriggerUSec=@{ticked}\n\n\
             InactiveEnterTimestamp=@{ended}"
        )
    }

    #[test]
    fn a_run_with_no_tick_or_no_minute_runs_and_one_with_both_is_judged() {
        let own = Some(Tick { at: OFF, own: true });
        assert!(
            off_the_tick(own, Some("35")).is_some(),
            "a run whose own tick was nine minutes off its minute ran"
        );
        assert_eq!(
            off_the_tick(own, Some(" 44\n")),
            None,
            "a run whose tick was on its minute, said with space about it, was skipped"
        );
        let last = Some(Tick {
            at: u64::MAX,
            own: true,
        });
        assert!(
            off_the_tick(last, Some("35")).is_some(),
            "a tick past any clock wasn't judged as the last moment there is"
        );
        let another = Some(Tick {
            at: OFF,
            own: false,
        });
        for (tick, minute) in [
            (None, Some("35")),
            (own, None),
            (None, None),
            (own, Some("")),
            (own, Some("soon")),
            (another, Some("35")),
        ] {
            assert_eq!(
                off_the_tick(tick, minute),
                None,
                "a run with {tick:?} and {minute:?}, as one started by hand has, was skipped"
            );
        }
    }

    // The 18:35:00 run was told the 17:44:24 tick again, since systemd
    // tells a unit the first tick that started it until its manager
    // reads its units anew, and was skipped for it.
    #[test]
    fn what_systemd_shows_is_taken_before_what_it_told_the_run() {
        let told_off = format!("{}", OFF * 1_000_000);
        let judged = |shown: Option<&str>, told: &str, now| {
            off_the_tick(tick(shown, Some(told), now), Some("35"))
        };
        assert_eq!(
            judged(Some(&shown(ON, OFF)), &told_off, ON),
            None,
            "a run on its minute was skipped for a tick fifty minutes before it"
        );
        let young = format!("{}", (ON - 50) * 1_000_000);
        assert_eq!(
            judged(Some(&shown(ON, ON - 50)), &young, ON),
            None,
            "a run on its minute was skipped for a late tick it was told of, a minute old"
        );
        let told_on = format!("{}", ON * 1_000_000);
        assert!(
            judged(Some(&shown(OFF + 3600, ON + 153)), &told_on, OFF + 3600).is_some(),
            "a run its timer started off its minute ran, told an old tick on it"
        );
    }

    #[test]
    fn a_tick_s_own_run_is_judged_however_late_it_starts() {
        for late in [0, 1, OWN_TICK, 600, 3 * HOUR] {
            assert!(
                off_the_tick(
                    tick(Some(&shown(OFF, BEFORE)), None, OFF + late),
                    Some("35")
                )
                .is_some(),
                "a run its timer started off its minute, held {late} s before it began, ran"
            );
        }
    }

    #[test]
    fn a_start_by_hand_once_a_tick_s_run_ended_runs() {
        for (ended, now) in [(OFF, OFF + 30), (OFF + 1, OFF + 2), (OFF + 2, OFF + 600)] {
            assert_eq!(
                off_the_tick(tick(Some(&shown(OFF, ended)), None, now), Some("35")),
                None,
                "a run started by hand at {now}, after the late tick's run ended at {ended}, \
                 was skipped"
            );
        }
    }

    // Read on a workstation at 21:45:48 UTC on 8 December, ten minutes
    // after the 21:35:00 tick, whose run ended at 21:37:33.
    const READ: &str = "InactiveEnterTimestamp=@1796764772\nLastTriggerUSec=@1796765700\n\n\
                        InactiveEnterTimestamp=@1796765853";

    #[test]
    fn the_tick_and_the_unit_s_last_end_are_read_as_systemd_shows_them() {
        let at = 1_796_765_700;
        let now = 1_796_766_348;
        for (shown, read) in [
            (READ, Some(Tick { at, own: false })),
            (
                "LastTriggerUSec=@1796765700\n\nInactiveEnterTimestamp=@1796762102",
                Some(Tick { at, own: true }),
            ),
            // A unit that never ended a run has no time for it.
            (
                "LastTriggerUSec=@1796765700\n\nInactiveEnterTimestamp=",
                Some(Tick { at, own: true }),
            ),
            // A timer that never ticked started no run.
            (
                "LastTriggerUSec=\n\nInactiveEnterTimestamp=@1796765853",
                None,
            ),
            // The timer alone: the unit wasn't shown.
            (
                "InactiveEnterTimestamp=@1796764772\nLastTriggerUSec=@1796765700",
                None,
            ),
            (
                "LastTriggerUSec=Tue 2026-12-08 16:35:00 EST\n\nInactiveEnterTimestamp=@1",
                None,
            ),
            (
                "LastTriggerUSec=@1796765700\n\nInactiveEnterTimestamp=n/a",
                None,
            ),
            ("LastTriggerUSec=@soon\n\nInactiveEnterTimestamp=@1", None),
            ("", None),
        ] {
            assert_eq!(tick(Some(shown), None, now), read, "from {shown:?}");
        }
    }

    #[test]
    fn the_tick_systemd_told_a_run_is_its_own_only_while_it_s_young() {
        let told = " 1796751864000000\n";
        for (shown, told, now, read) in [
            (None, Some(told), OFF + 1, Some((OFF, true))),
            (None, Some(told), OFF + OWN_TICK - 1, Some((OFF, true))),
            (None, Some(told), OFF + OWN_TICK, Some((OFF, false))),
            (None, Some(told), ON, Some((OFF, false))),
            // A tick stamped a second after the run read its clock.
            (None, Some(told), OFF - 1, Some((OFF, true))),
            // What systemd shows, unreadable, leaves what it told.
            (
                Some("Failed to connect"),
                Some(told),
                OFF + 1,
                Some((OFF, true)),
            ),
            (None, Some("soon"), OFF, None),
            (None, Some("-1"), OFF, None),
            (None, Some(""), OFF, None),
            (None, None, OFF, None),
        ] {
            assert_eq!(
                tick(shown, told, now),
                read.map(|(at, own)| Tick { at, own }),
                "from {shown:?} and {told:?} at {now}"
            );
        }
    }
}
