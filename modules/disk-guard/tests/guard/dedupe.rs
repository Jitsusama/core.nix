//! Linking the store's identical files together: what Nix says it freed,
//! when a run is due, and a run confined to a scope of its own.

use crate::garbage::script;
use disk_guard::config::Config;
use disk_guard::dedupe::{Deduped, due, freed, optimise};
use disk_guard::hours::Hours;
use disk_guard::units::Span;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

const DAY: f64 = 86400.0;
const GIB: u64 = 1 << 30;

#[test]
fn nix_says_what_linking_freed() {
    let said = "warning: something\n1.5 GiB freed by hard-linking 1234 files\n";
    assert_eq!(freed(said), Some(3 * GIB / 2));
    assert_eq!(freed("0.0 KiB freed by hard-linking 0 files\n"), Some(0));
    assert_eq!(
        freed("812.3 MiB freed by hard-linking 9 files"),
        Some(851_758_285)
    );
    assert_eq!(freed("error: interrupted by the user\n"), None);
}

#[test]
fn a_run_is_due_weekly_or_monthly_after_one_that_freed_little() {
    let now = 100.0 * DAY;
    let every = Span::parse("7d").ok();
    let total = 1000 * GIB;
    let ran = |days_ago: f64, freed: u64| Deduped {
        at: now - days_ago * DAY,
        freed,
    };
    assert!(due(None, now, every, total), "never run");
    assert!(
        !due(Some(&ran(6.0, 50 * GIB)), now, every, total),
        "within the week"
    );
    assert!(
        due(Some(&ran(8.0, 50 * GIB)), now, every, total),
        "over a week on"
    );
    assert!(
        !due(Some(&ran(8.0, 9 * GIB)), now, every, total),
        "under 1% of the filesystem waits a month"
    );
    assert!(
        due(Some(&ran(31.0, 9 * GIB)), now, every, total),
        "over a month on, freeing little"
    );
}

// A Mac's guard links no file of its store: nothing confines a run
// there, and while one went on 17 December every program from outside
// the system waited minutes to start. Its `every` is null, which is due
// at no time, whether a run finished once or none ever did; a machine
// that names none keeps its week.
#[test]
fn a_store_whose_guard_names_no_span_is_never_linked() {
    let dedupe = |named: &str| {
        let config = format!(
            r#"{{"version": 1, "scope": "system", "boot": "/var/empty",
                "dedupe": {named}, "sources": {{}}}}"#
        );
        Config::parse(&config).unwrap().system.unwrap().dedupe
    };
    assert_eq!(dedupe("{}").every, Span::parse("7d").ok(), "a week unsaid");
    let never = dedupe(r#"{"every": null}"#).every;
    assert_eq!(never, None);
    let (now, total) = (100.0 * DAY, 1000 * GIB);
    let ran = Deduped {
        at: 0.0,
        freed: 50 * GIB,
    };
    assert!(!due(None, now, never, total), "never run");
    assert!(
        !due(Some(&ran), now, never, total),
        "run a hundred days ago"
    );
}

// What a night's measure of the holders asks of its hours: how long
// ago they began, so a walk made before then rests no place, and their
// name for the line that says why it begins.
#[test]
fn hours_say_how_long_ago_they_began_and_read_as_they_were_named() {
    let night = Hours::parse("01:30-07:00").unwrap();
    assert_eq!(night.held_for(90), Some(0), "at 01:30, as they begin");
    assert_eq!(night.held_for(419), Some(329), "at 06:59");
    assert_eq!(
        (night.held_for(89), night.held_for(420)),
        (None, None),
        "outside them, at 01:29 and 07:00"
    );
    let late = Hours::parse("23:00-06:00").unwrap();
    assert_eq!(
        (
            late.held_for(23 * 60 + 30),
            late.held_for(0),
            late.held_for(359)
        ),
        (Some(30), Some(60), Some(419)),
        "past midnight, at 23:30, 00:00 and 05:59"
    );
    assert_eq!(late.held_for(12 * 60), None, "at noon");
    for named in ["01:30-07:00", "23:00-06:00", "00:05-00:00"] {
        let said = Hours::parse(named).unwrap().to_string();
        assert_eq!(said, named, "hours don't read as they were named");
    }
    // Local time is the test's own, so hours named around the minute
    // the clock gives hold it whatever the zone: within them the
    // seconds are the minutes' and the wall time's own past its minute.
    let wall = 1_796_900_017.5;
    let minute = disk_guard::clock::minute_of_day(wall).expect("a time the C library places");
    let (from, to) = ((minute + 1435) % 1440, (minute + 5) % 1440);
    let around = format!(
        "{:02}:{:02}-{:02}:{:02}",
        from / 60,
        from % 60,
        to / 60,
        to % 60
    );
    assert_eq!(
        Hours::parse(&around).unwrap().held_for_at(wall),
        Some(337.5),
        "the seconds since {around} began, five minutes before minute {minute}"
    );
}

/// The minute of the day a clock shows at each wall time, one that
/// is set back an hour at the wall second `set_back` of its day, or
/// never: before then it shows the wall time's own minute.
fn shown(set_back: Option<f64>) -> impl Fn(f64) -> Option<u32> {
    move |wall: f64| {
        let back = set_back.is_some_and(|set_back| wall >= set_back);
        let local = (wall - if back { 3600.0 } else { 0.0 }).rem_euclid(86_400.0);
        (0..1440).find(|minute| local < f64::from(minute + 1) * 60.0)
    }
}

// The night the clocks are set back, 01:30 comes twice. By the minute
// alone the hours began again at the second, and what runs once in
// them, as the measure of what holds the disks does, ran twice.
#[test]
fn hours_the_clocks_are_set_back_in_began_when_they_first_did() {
    let night = Hours::parse("01:30-07:00").unwrap();
    let at = |hour: f64, minute: f64| hour * 3600.0 + minute * 60.0 + 7.5;
    let held = |set_back: Option<f64>, wall: f64| night.held_for_by(wall, &shown(set_back));
    assert_eq!(
        held(None, at(1.0, 40.0)),
        Some(607.5),
        "ten minutes in, on a night the clocks stay as they are"
    );
    // Set back at 02:00 to 01:00: the wall's 02:10 shows 01:10, its
    // 02:40 shows 01:40 again.
    let two = Some(at(2.0, 0.0) - 7.5);
    assert_eq!(
        (
            held(two, at(1.0, 40.0)),
            held(two, at(2.0, 10.0)),
            held(two, at(2.0, 40.0)),
            held(two, at(4.0, 0.0))
        ),
        (Some(607.5), None, Some(4207.5), Some(9007.5)),
        "at 01:40, at the 01:10 after it, at 01:40 again and at 03:00 after, set back at 02:00"
    );
    // Set back at 03:00 to 02:00, within the hours: they never seem
    // to end, and are an hour longer than the minute says.
    let three = Some(at(3.0, 0.0) - 7.5);
    assert_eq!(
        (held(three, at(2.0, 50.0)), held(three, at(3.0, 10.0))),
        (Some(4807.5), Some(6007.5)),
        "at 02:50 and, twenty minutes on, at 02:10 again, set back at 03:00"
    );
    // Hours that leave half an hour of the day free: the hour before
    // they begin is the end of the day before's, and no setting back.
    let most = Hours::parse("02:00-01:30").unwrap();
    assert_eq!(
        most.held_for_by(at(2.0, 10.0), &shown(None)),
        Some(607.5),
        "ten minutes into hours that take all the day but half an hour"
    );
}

#[test]
fn a_run_keeps_to_its_hours_of_the_night_or_any_named() {
    let night = Hours::parse("01:30-07:00").unwrap();
    assert!(!night.hold(89), "01:29");
    assert!(night.hold(90), "01:30");
    assert!(night.hold(419), "06:59");
    assert!(!night.hold(420), "07:00 ends them");
    assert!(
        !night.hold(20 * 60 + 6),
        "20:06, when one began on 11 November"
    );
    let late = Hours::parse("23:00-06:00").unwrap();
    assert!(
        late.hold(23 * 60 + 30) && late.hold(0) && late.hold(5 * 60 + 59),
        "23:30, midnight and 05:59 fall within 23:00-06:00"
    );
    assert!(
        !late.hold(6 * 60) && !late.hold(12 * 60),
        "past midnight and back"
    );
    for bad in [
        "1:30-07:00",
        "01:30",
        "24:00-07:00",
        "01:60-07:00",
        "07:00-07:00",
    ] {
        assert!(Hours::parse(bad).is_err(), "{bad} is refused");
    }
    let config =
        Config::parse(r#"{"version": 1, "scope": "system", "boot": "/boot", "sources": {}}"#)
            .unwrap();
    assert_eq!(
        config.system.unwrap().dedupe.hours,
        Some(night),
        "the night unless told"
    );
    let any = Config::parse(
        r#"{"version": 1, "scope": "system", "boot": "/boot",
            "dedupe": {"hours": null}, "sources": {}}"#,
    );
    assert_eq!(any.unwrap().system.unwrap().dedupe.hours, None);
    let wrong = Config::parse(
        r#"{"version": 1, "scope": "system", "boot": "/boot",
            "dedupe": {"hours": "night"}, "sources": {}}"#,
    );
    let refused = wrong.unwrap_err();
    assert!(refused.contains("HH:MM"), "{refused}");
}

/// A `systemd-run` that notes what it was asked and runs the command after
/// `--`, as its scope does, and a `nix-store` whose body is `optimise`.
fn fakes(dir: &Path, optimise: &str) -> (PathBuf, PathBuf) {
    let log = dir.join("log");
    let run = dir.join("systemd-run");
    script(
        &run,
        &format!(
            "[ \"$1\" = --scope ] || exit 9\n\
             echo \"$*\" > {}\n\
             while [ \"$1\" != -- ]; do shift; done; shift\n\
             exec \"$@\"\n",
            log.display()
        ),
    );
    script(
        &dir.join("nix-store"),
        &format!("[ \"$*\" = --optimise ] || exit 9\n{optimise}"),
    );
    (run, dir.join("nix"))
}

#[test]
#[cfg(target_os = "linux")]
fn a_run_is_confined_to_a_scope_of_its_own() {
    let dir = tempfile::tempdir().unwrap();
    let policy = dir.path().join("policy");
    let (run, nix) = fakes(
        dir.path(),
        &format!(
            "cut -d' ' -f41 /proc/$$/stat > {}\n\
             echo '2.0 GiB freed by hard-linking 7 files' >&2\n",
            policy.display()
        ),
    );
    let stop = AtomicBool::new(false);
    assert_eq!(optimise(Some(&run), &nix, &stop), Ok(Some(2 * GIB)));
    let idle = libc::SCHED_IDLE.to_string();
    assert_eq!(
        std::fs::read_to_string(&policy).unwrap().trim(),
        idle,
        "at idle priority"
    );
    let asked = std::fs::read_to_string(dir.path().join("log")).unwrap();
    assert_eq!(
        asked.trim(),
        format!(
            "--scope --quiet --collect --description=disk-guard: linking the Nix store's \
             identical files -p MemoryHigh=1G -p MemoryMax=2G -p CPUWeight=idle \
             -p IOWeight=1 -- {}/nix-store --optimise",
            dir.path().display()
        )
    );
}

#[test]
fn a_stopped_run_frees_nothing_it_knows_of() {
    let dir = tempfile::tempdir().unwrap();
    // A run that would take 15 minutes, so a stop that ended it is told
    // from one that didn't by minutes, not seconds: on 11 November a 10 s
    // bound failed on a Mac building at a load average of 66.
    let (run, nix) = fakes(dir.path(), "sleep 900 & wait\n");
    let stop = AtomicBool::new(false);
    // Held short of the fifteen minutes the run takes, which one the stop
    // didn't end runs out.
    let started = test_pace::Timed::start().short_of(Duration::from_mins(15));
    let stopped = std::thread::scope(|scope| {
        scope.spawn(|| {
            std::thread::sleep(Duration::from_millis(200));
            stop.store(true, Ordering::Relaxed);
        });
        optimise(Some(&run), &nix, &stop)
    });
    assert_eq!(stopped, Ok(None));
    assert!(
        started.within(Duration::from_mins(5)),
        "a stopped run went on: it {}",
        started.said(Duration::from_mins(5))
    );
}

#[test]
fn a_failed_run_says_why() {
    let dir = tempfile::tempdir().unwrap();
    let (run, nix) = fakes(dir.path(), "echo 'error: database is locked' >&2; exit 1\n");
    let stop = AtomicBool::new(false);
    let failed = optimise(Some(&run), &nix, &stop).unwrap_err();
    assert!(failed.contains("database is locked"), "{failed}");
    // A nix.conf line Nix refuses may hold a token, so it's left out here
    // as from the guard's other Nix commands, and the help line after it
    // passed over.
    let (run, nix) = fakes(
        dir.path(),
        "echo \"error: illegal configuration line 'access-tokens x=SECRET' in \
         '/etc/nix/nix.conf'\" >&2\n\
         echo \"Try 'nix-store --help' for more information.\" >&2; exit 1\n",
    );
    let failed = optimise(Some(&run), &nix, &stop).unwrap_err();
    assert!(
        !failed.contains("SECRET") && failed.contains("<22 bytes left out>"),
        "a refused nix.conf line was told, or Nix's refusal passed over: {failed}"
    );
}

#[test]
fn a_run_with_nothing_to_confine_it_runs_alone() {
    // As on a Mac, which has no scopes.
    let dir = tempfile::tempdir().unwrap();
    let (_, nix) = fakes(
        dir.path(),
        "echo '1.0 GiB freed by hard-linking 3 files' >&2\n",
    );
    let stop = AtomicBool::new(false);
    assert_eq!(optimise(None, &nix, &stop), Ok(Some(GIB)));
    assert!(!dir.path().join("log").exists(), "systemd-run wasn't asked");
}
