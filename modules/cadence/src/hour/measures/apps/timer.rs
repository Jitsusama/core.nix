//! Whether the timer that makes the hour's test call is running. With
//! it stopped or masked no hour is written, and the card said nothing
//! of that for two hours, then only "a call or a fault". On 7 December
//! it was stopped by hand twice, for a demo's quiet, and his apps went
//! unmeasured for most of seven hours before anything asked why. So the
//! hour asks the account's systemd, and says how long the timer has
//! been off once that is longer than a switch takes.

use super::{Class, Measure, OWNER};
use crate::units::value;

/// The timer that starts the hour's test call.
const TIMER: &str = "call-under-load.timer";

/// The key its line takes.
pub const KEY: &str = "apps-under-load-timer";

/// How many minutes it may be off: a switch stops and starts a timer it
/// changed within one, and a stop meant to last is said within the hour.
pub const AT_MOST_MIN: f64 = 10.0;

/// The timer's line from the account's systemd, as the hour is read.
#[must_use]
pub fn read() -> Option<Measure> {
    let asked = [
        "--user",
        "show",
        TIMER,
        "--timestamp=unix",
        "--property=LoadState",
        "--property=ActiveState",
        "--property=InactiveEnterTimestamp",
    ];
    // An account whose systemd can't be asked has no timer to find
    // stopped, and apps-under-load's own line says when no hour comes.
    let shown = crate::command("systemctl", &asked).ok()?;
    let of_itself = [
        "--user",
        "show",
        "--timestamp=unix",
        "--property=UserspaceTimestamp",
    ];
    // A systemd that won't say when it started leaves a timer off
    // since before then unjudged, as `timer` says it.
    let started = crate::command("systemctl", &of_itself).unwrap_or_default();
    timer(&shown, &started, crate::now_ms() / 1000)
}

/// The timer's line at `now` from `shown`, what `systemctl show` says
/// of it with its times in seconds since 1970: how many minutes it has
/// been off, none while it runs. A machine with no such timer has no
/// line. One off since a time systemd doesn't hold, as one masked since
/// before the account's units started, has been off since the account's
/// systemd started at the least, which `started` holds as that systemd
/// shows it of itself: counted from then, and said so, since the
/// longest stop would else be the one never said. With neither time,
/// or with the one it counts from ahead of the clock, it is said
/// unjudged, not guessed: a stop stamped ahead is a stop systemd
/// holds, and no stop from before it started.
#[must_use]
pub fn timer(shown: &str, started: &str, now: i64) -> Option<Measure> {
    let load = value(shown, "LoadState");
    if matches!(load, "" | "not-found") {
        return None;
    }
    let line = |says: &str, minutes: f64, behind: Vec<String>| Measure {
        key: KEY.to_owned(),
        class: Class::Apps,
        says: says.to_owned(),
        now: minutes,
        target: Some(AT_MOST_MIN),
        owner: OWNER.to_owned(),
        behind,
    };
    let says = "his apps' test call's timer off, minutes";
    if value(shown, "ActiveState") == "active" {
        return Some(line(says, 0.0, Vec::new()));
    }
    let how = if load == "masked" {
        "masked"
    } else {
        "stopped"
    };
    let stamped = |text: &str, name: &str| {
        value(text, name)
            .strip_prefix('@')
            .and_then(|at| at.parse::<i64>().ok())
    };
    let stopped = stamped(shown, "InactiveEnterTimestamp");
    let since = stopped.or_else(|| stamped(started, "UserspaceTimestamp"));
    let Some(at) = since.filter(|at| *at <= now) else {
        let says = format!("his apps' test call's timer, {how} since a time systemd doesn't hold");
        return Some(Measure::unjudged(KEY, Class::Apps, says, OWNER));
    };
    let at_least = if stopped.is_some() {
        ""
    } else {
        ", and has been since before the account's systemd started (these minutes are the least)"
    };
    // Unmasking a timer doesn't start it, with `--now` or without.
    let unmask = if how == "masked" {
        format!("systemctl --user unmask {TIMER} && ")
    } else {
        String::new()
    };
    let behind = format!(
        "{TIMER} is {how}{at_least}, so no hour of his apps is measured until it runs again: \
         {unmask}systemctl --user start {TIMER}"
    );
    // Sixty times the seconds, as hours, is their minutes, whole where
    // the seconds are.
    let minutes = super::super::hours_of((now - at) * 60);
    Some(line(says, minutes, vec![behind]))
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: i64 = 1_796_680_000;

    /// What the account's systemd shows of itself, started two hours
    /// before [`NOW`].
    const STARTED: &str = "UserspaceTimestamp=@1796672800\n";

    fn shown(load: &str, active: &str, stopped: &str) -> String {
        format!("LoadState={load}\nActiveState={active}\nInactiveEnterTimestamp={stopped}\n")
    }

    #[test]
    fn a_running_timer_reads_nought_however_lately_it_was_stopped() {
        let read = timer(&shown("loaded", "active", "@1796679000"), "", NOW);
        let line = read.expect("a running timer has a line");
        assert_eq!(
            (line.key.as_str(), line.now, line.target),
            (KEY, 0.0, Some(AT_MOST_MIN)),
            "a running timer wasn't read as off for no time"
        );
        assert!(
            line.behind.is_empty(),
            "a running timer was said to need starting: {:?}",
            line.behind
        );
    }

    #[test]
    fn a_timer_stopped_or_masked_reads_the_minutes_since_and_how_to_start_it() {
        let stopped = timer(&shown("loaded", "inactive", "@1796676400"), STARTED, NOW)
            .expect("a stopped timer has a line");
        assert_eq!(
            (stopped.says.as_str(), stopped.now, stopped.target),
            (
                "his apps' test call's timer off, minutes",
                60.0,
                Some(AT_MOST_MIN)
            ),
            "a timer stopped an hour ago wasn't read as off for sixty minutes"
        );
        assert_eq!(
            stopped.behind,
            [
                "call-under-load.timer is stopped, so no hour of his apps is measured until it \
                 runs again: systemctl --user start call-under-load.timer"
            ],
            "a stopped timer's line didn't say how to start it"
        );
        let masked = timer(&shown("masked", "inactive", "@1796679700"), STARTED, NOW)
            .expect("a masked timer has a line");
        assert_eq!(
            (masked.now, masked.target),
            (5.0, Some(AT_MOST_MIN)),
            "a timer masked five minutes ago wasn't read as off for five"
        );
        assert_eq!(
            masked.behind,
            [
                "call-under-load.timer is masked, so no hour of his apps is measured until it \
                 runs again: systemctl --user unmask call-under-load.timer && systemctl --user \
                 start call-under-load.timer"
            ],
            "a masked timer's line didn't say to unmask it and then start it"
        );
    }

    // A timer off since before the account's systemd started has no
    // time it stopped at: the longest stop there is. It is counted from
    // when that systemd started, and its line says the count is the
    // least it can be.
    #[test]
    fn a_timer_off_since_before_systemd_started_is_counted_from_its_start_at_the_least() {
        let stopped = timer(&shown("loaded", "inactive", ""), STARTED, NOW)
            .expect("a stopped timer has a line");
        assert_eq!(
            (stopped.now, stopped.behind),
            (
                120.0,
                vec![
                    "call-under-load.timer is stopped, and has been since before the account's \
                     systemd started (these minutes are the least), so no hour of his apps is \
                     measured until it runs again: systemctl --user start call-under-load.timer"
                        .to_owned()
                ]
            ),
            "a timer stopped with no stop time wasn't counted from when systemd started"
        );
        for stopped in ["", "n/a"] {
            let read = timer(&shown("masked", "inactive", stopped), STARTED, NOW);
            let line = read.expect("a masked timer has a line");
            assert_eq!(
                (line.says.as_str(), line.now, line.target),
                (
                    "his apps' test call's timer off, minutes",
                    120.0,
                    Some(AT_MOST_MIN)
                ),
                "a timer off since {stopped:?} wasn't counted from when systemd started"
            );
            assert_eq!(
                line.behind,
                [
                    "call-under-load.timer is masked, and has been since before the account's \
                     systemd started (these minutes are the least), so no hour of his apps is \
                     measured until it runs again: systemctl --user unmask \
                     call-under-load.timer && systemctl --user start call-under-load.timer"
                ],
                "its line didn't say the minutes are the least it has been off"
            );
        }
    }

    #[test]
    fn a_timer_off_since_no_time_systemd_holds_is_unjudged_and_one_not_there_has_no_line() {
        let ahead = "UserspaceTimestamp=@1796680060\n";
        // A stop stamped ahead of the clock is one systemd holds: it
        // isn't counted from that systemd's start, as one unheld is.
        let unheld = [
            ("", ""),
            ("@1796680060", ""),
            ("@1796680060", STARTED),
            ("n/a", ahead),
        ];
        for (stopped, started) in unheld {
            let read = timer(&shown("masked", "inactive", stopped), started, NOW);
            let line = read.expect("a masked timer has a line");
            assert_eq!(
                (line.says.as_str(), line.target),
                (
                    "his apps' test call's timer, masked since a time systemd doesn't hold",
                    None
                ),
                "a timer off since {stopped:?}, systemd started at {started:?}, was judged by a \
                 time nobody holds"
            );
        }
        assert_eq!(
            timer(&shown("not-found", "inactive", ""), STARTED, NOW),
            None,
            "a machine with no such timer was given a line for it"
        );
        assert_eq!(
            timer("", STARTED, NOW),
            None,
            "an answer with nothing in it was read as a timer"
        );
    }
}
