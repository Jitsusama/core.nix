//! What systemd says of a failed unit, and which failed units are runs
//! systemd-run started, whose starter reads their end rather than cadence.

use super::Failed;
use crate::holders::{red, started_by_systemd_run};

/// What the unit watch asks systemd of a failed unit, before its name.
pub const SHOW: [&str; 7] = [
    "--user",
    "show",
    "--timestamp=unix",
    "-p",
    "StateChangeTimestamp",
    "-p",
    "Transient,Description,Result,TriggeredBy",
];

/// From what `systemctl show` says of `unit`: when it last changed state,
/// which for one failed is when it failed, and whether systemd-run started
/// it. A run needs systemd's word that it's transient, made over the bus
/// as systemd-run makes it, since a unit file may say any description.
/// Each key is read only when it's said once, so a description can't
/// carry a second.
pub fn shown_from(unit: &str, said: &str) -> (Option<i64>, bool) {
    let value = |key: &str| once(said, key);
    let since =
        value("StateChangeTimestamp").and_then(|at| at.trim().strip_prefix('@')?.parse().ok());
    let run = value("Transient") == Some("yes")
        && value("Description").is_some_and(|d| started_by_systemd_run(unit, d));
    (since, run)
}

/// The timer `said` names among what starts the unit, as `systemctl show`
/// says it, each unit's name after a space: the first, when it names one.
/// A socket or a path that starts it is no timer: neither starts it again
/// by the clock.
pub fn timer_from(said: &str) -> Option<String> {
    once(said, "TriggeredBy")?
        .split_whitespace()
        .find(|starter| kind(starter) == Some("timer"))
        .map(str::to_owned)
}

/// Whether `unit` is a scope systemd failed with a result of `resources`:
/// it couldn't set the scope up, most often since its processes were
/// gone before it could take them in, though a failed attach says the
/// same. A second 1Password did the first at 05:56 on 29 November, seeing
/// one already running and closing, so the watch said its scope had
/// failed and stayed down while 1Password ran. Either way a scope never
/// restarts, so there's nothing in one to stay down. An app that crashed
/// as it started counts among the day's crashes the readings hold to
/// their bar, and the day's judge names it only once a day ends, and
/// only when it didn't crash in the week before, not within a tick
/// (#7545's round, F1, F3, F8, F10, F14).
pub fn emptied(unit: &str, said: &str) -> bool {
    scope(unit) && once(said, "Result") == Some("resources")
}

/// Whether `unit` is a scope, by the kind systemd names it with.
fn scope(unit: &str) -> bool {
    kind(unit) == Some("scope")
}

/// The kind systemd names `unit` with, after its name's last dot.
fn kind(unit: &str) -> Option<&str> {
    unit.rsplit_once('.').map(|(_, kind)| kind)
}

/// The lines of `listed`, as `systemctl --failed` says them, a unit first
/// on each, but for scopes `show` says were [`emptied`], so the day's
/// readings don't count as down what the unit watch leaves out (#7545's
/// round, F4, F12, F15). `show` is asked only of scopes, and gives what
/// `systemctl show -p Result` says of one.
pub fn still_down(listed: &str, show: impl Fn(&str) -> String) -> String {
    listed
        .lines()
        .filter(|line| {
            let unit = line.split_whitespace().next().unwrap_or_default();
            !(scope(unit) && emptied(unit, &show(unit)))
        })
        .flat_map(|line| [line, "\n"])
        .collect()
}

/// The units `listed` says failed, as `systemctl list-units --failed`
/// says them, a unit first on each line, each read from what `show` says
/// of it as [`shown_from`] reads it, but for scopes it says were
/// [`emptied`], which never become a unit down (#7545's round, F7, F16).
pub fn failed_from(listed: &str, show: impl Fn(&str) -> String) -> Vec<Failed> {
    listed
        .lines()
        .filter_map(|line| line.split_whitespace().next())
        .filter_map(|unit| {
            let shown = show(unit);
            if emptied(unit, &shown) {
                return None;
            }
            let (since, run) = shown_from(unit, &shown);
            Some(Failed {
                unit: unit.to_owned(),
                since,
                run,
                timer: timer_from(&shown),
            })
        })
        .collect()
}

/// The value `said` gives `key`, only when it gives it once.
fn once<'a>(said: &'a str, key: &str) -> Option<&'a str> {
    let mut values = said
        .lines()
        .filter_map(|line| line.strip_prefix(key)?.strip_prefix('='));
    let first = values.next();
    first.filter(|_| values.next().is_none())
}

/// Leaves out of `failed` each run systemd-run started that nobody
/// `held`: whoever started it reads its end, and a session that named it
/// for itself, or holds it by an owner line (a `failed:` line as much
/// as a `unit:` one, since its owner asked to hear its failures), is
/// told as for any unit, but for a red run, which has to fail.
pub fn leave_runs(failed: &mut Vec<Failed>, held: impl Fn(&str) -> bool) {
    failed.retain(|f| !f.run || (held(&f.unit) && !red(&f.unit)));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// systemd says only what's asked, so a key the watch reads but
    /// doesn't ask for reads as never said (#7545's round, F2, F6).
    #[test]
    fn the_watch_asks_systemd_for_every_key_it_reads() {
        let asked: Vec<&str> = SHOW
            .windows(2)
            .filter(|pair| pair[0] == "-p")
            .flat_map(|pair| pair[1].split(','))
            .collect();
        let read = [
            "StateChangeTimestamp",
            "Transient",
            "Description",
            "Result",
            "TriggeredBy",
        ];
        for key in read {
            assert!(
                asked.contains(&key),
                "the watch reads {key} but doesn't ask systemd for it: {asked:?}"
            );
        }
    }

    #[test]
    fn the_day_counts_down_every_failed_unit_but_an_emptied_scope() {
        let listed = "camera.service loaded failed failed Camera\n\
                      app-a-1.scope loaded failed failed A\n\
                      app-b-2.scope loaded failed failed B\n";
        let asked = std::cell::RefCell::new(Vec::new());
        let show = |unit: &str| {
            asked.borrow_mut().push(unit.to_owned());
            if unit == "app-a-1.scope" {
                "Result=resources".to_owned()
            } else {
                "Result=oom-kill".to_owned()
            }
        };
        assert_eq!(
            still_down(listed, show),
            "camera.service loaded failed failed Camera\n\
             app-b-2.scope loaded failed failed B\n",
            "the day counted an emptied scope as down, or lost a unit still down"
        );
        assert_eq!(
            *asked.borrow(),
            ["app-a-1.scope", "app-b-2.scope"],
            "systemd was asked of a unit that isn't a scope, or not of each scope"
        );
    }

    #[test]
    fn systemd_says_when_a_unit_failed_and_whether_systemd_run_started_it() {
        let at = "StateChangeTimestamp=@1795031296";
        let run = "Description=[systemd-run] /bin/bash -c \"a=b\"";
        let shown = |lines: &[&str]| shown_from("q16-rc47-build.service", &lines.join("\n"));
        assert_eq!(
            shown(&["Transient=yes", at, run]),
            (Some(1_795_031_296), true),
            "a transient run systemd-run described wasn't read as one, or lost when it failed"
        );
        assert_eq!(
            shown(&[run, "Transient=yes", at]),
            (Some(1_795_031_296), true),
            "the order systemd says its keys in mattered"
        );
        for (lines, why) in [
            (
                vec!["Transient=no", at, run],
                "a unit file saying systemd-run's description",
            ),
            (vec![at, run], "a unit systemd didn't say was transient"),
            (
                vec!["Transient=yes", at, "Description=Camera"],
                "a run that says what it's for",
            ),
        ] {
            assert_eq!(
                shown(&lines),
                (Some(1_795_031_296), false),
                "{why} was a run"
            );
        }
        assert_eq!(
            shown(&["Transient=yes", "StateChangeTimestamp=", run, at]),
            (None, true),
            "a moment said twice, one of them maybe in a description, was believed"
        );
        assert_eq!(shown(&[]), (None, false), "nothing said was a run");
    }

    #[test]
    fn a_scope_emptied_before_it_started_is_no_failure_but_any_other_is() {
        let scope = "app-com.onepassword.OnePassword-1425038.scope";
        let said = |result: &str| format!("Transient=yes\nResult={result}\nDescription=1Password");
        assert!(
            emptied(scope, &said("resources")),
            "a scope whose processes were gone before it started was told as down"
        );
        for (unit, shown, why) in [
            (scope, said("oom-kill"), "a scope the kernel killed"),
            (
                "camera.service",
                said("resources"),
                "a service out of resources",
            ),
            // A socket or a mount out of resources failed to bind or mount
            // and stays down, so only a scope's kind leaves it out, not any
            // kind but a service's (#7545's round, F9).
            (
                "camera.socket",
                said("resources"),
                "a socket that couldn't bind",
            ),
            (
                "x.scope.service",
                said("resources"),
                "a service named as though a scope",
            ),
            (
                scope,
                "Result=resources\nResult=success".to_owned(),
                "a result said twice",
            ),
            (scope, String::new(), "a scope systemd said nothing of"),
        ] {
            assert!(!emptied(unit, &shown), "{why} was left out as emptied");
        }
    }

    #[test]
    fn the_watch_leaves_an_emptied_scope_out_of_the_failed_units_and_reads_the_rest() {
        let listed = "camera.service loaded failed failed Camera\n\
                      app-a-1.scope loaded failed failed A\n\
                      app-b-2.scope loaded failed failed B\n";
        let show = |unit: &str| {
            let result = if unit == "app-a-1.scope" {
                "resources"
            } else {
                "oom-kill"
            };
            format!("StateChangeTimestamp=@50\nResult={result}")
        };
        let failed = |unit: &str| Failed {
            unit: unit.into(),
            since: Some(50),
            run: false,
            timer: None,
        };
        assert_eq!(
            failed_from(listed, show),
            [failed("camera.service"), failed("app-b-2.scope")],
            "the watch told an emptied scope as down, or lost a unit still down or when it \
             failed"
        );
    }

    /// merge-asks.service's two lines as the main machine's systemd said
    /// them on 13 December, and what it says of a unit nothing starts.
    #[test]
    fn the_timer_that_starts_a_failed_unit_is_read_from_what_systemd_says_starts_it() {
        let listed = "merge-asks.service loaded failed failed Merge asks\n\
                      camera.service loaded failed failed Camera\n";
        let show = |unit: &str| {
            if unit == "merge-asks.service" {
                "TriggeredBy=merge-asks.timer\nStateChangeTimestamp=@1797181387".to_owned()
            } else {
                "TriggeredBy=\nStateChangeTimestamp=@50".to_owned()
            }
        };
        let timers: Vec<Option<String>> = failed_from(listed, show)
            .into_iter()
            .map(|f| f.timer)
            .collect();
        assert_eq!(
            timers,
            [Some("merge-asks.timer".to_owned()), None],
            "a failed unit lost the timer that starts it, or one nothing starts gained one"
        );
        for (said, timer, why) in [
            (
                "TriggeredBy=camera.socket camera.timer",
                Some("camera.timer"),
                "a timer said after a socket",
            ),
            ("TriggeredBy=camera.socket", None, "a socket alone"),
            (
                "TriggeredBy=camera.timers",
                None,
                "a name only like a timer's",
            ),
            ("Result=success", None, "nothing said of what starts it"),
            (
                "TriggeredBy=a.timer\nTriggeredBy=b.timer",
                None,
                "what starts it said twice",
            ),
        ] {
            assert_eq!(timer_from(said).as_deref(), timer, "{why} was misread");
        }
    }

    #[test]
    fn a_run_systemd_run_started_is_left_out_unless_someone_holds_it() {
        let failed = |unit: &str, run: bool| Failed {
            unit: unit.into(),
            since: Some(50),
            run,
            timer: None,
        };
        let mut read = vec![
            failed("q16-rc47-build.service", true),
            failed("y2ybts-race-timers-2044.service", true),
            failed("y2ybts-first-red2-1236.service", true),
            failed("camera.service", false),
            failed("red-light.service", false),
        ];
        leave_runs(&mut read, |unit| unit.starts_with("y2ybts-"));
        let units: Vec<&str> = read.iter().map(|f| f.unit.as_str()).collect();
        assert_eq!(
            units,
            [
                "y2ybts-race-timers-2044.service",
                "camera.service",
                "red-light.service"
            ],
            "a run nobody holds, or a red run, stayed, or one its session holds, or a \
             service, was left out"
        );
    }
}
