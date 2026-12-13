//! What a finished pass says: its line on standard error, whether it reads
//! as failing, and the line for a system daemon that couldn't be asked.
//! Apart from `pass`'s scenarios, which run a pass over a fake disk, so
//! neither file passes 800 lines.

use disk_guard::band::Band;
use disk_guard::pass::{
    Acted, End, Failing, Outcome, Report, Spent, failed_line, failing, told, unheard_line,
    unpaid_line,
};
use std::path::PathBuf;

const GIB: u64 = 1 << 30;

/// A finished pass's report, with what came of each path it tried: one
/// that settled no batch, as one whose tries all failed does.
fn report(freed: u64, outcomes: Vec<Outcome>) -> Report {
    Report {
        end: End::Reached,
        band: Band::Filling,
        freed,
        unmeasured: 0,
        batches: 0,
        settled: 0.0,
        due: 0,
        unmeasured_for: None,
        actions: outcomes
            .into_iter()
            .enumerate()
            .map(|(number, outcome)| Acted {
                path: PathBuf::from(format!("/tmp/taken-{number}")),
                kind: "temp",
                outcome,
            })
            .collect(),
    }
}

#[test]
fn a_pass_that_took_something_says_when_how_many_and_how_much_it_freed() {
    let report = report(
        8 * GIB + GIB / 4,
        vec![
            Outcome::Reclaimed,
            Outcome::Kept("in use".to_string()),
            Outcome::Reclaimed,
            Outcome::Failed("refused".to_string()),
        ],
    );
    assert_eq!(
        told(&report, &took(12.34), "2026-11-09 10:33:05").as_deref(),
        Some(
            "disk-guard: at 2026-11-09 10:33:05 a pass while filling took 2 of the 3 it \
             tried, freeing 8.2 GiB in 12.3 s"
        )
    );
}

/// A pass that took `seconds` and rested none of them.
fn took(seconds: f64) -> Spent {
    Spent {
        seconds,
        rested: 0.0,
    }
}

// On 11 December a healthy laptop's pass took one install in 568 seconds
// and was stopped as it settled: its line said it freed nothing in 568
// seconds, which read as nine minutes of deleting that came to nothing.
#[test]
fn a_pass_says_where_its_seconds_went_and_what_it_took_unmeasured() {
    let mut report = report(0, vec![Outcome::Reclaimed]);
    report.unmeasured = 681_914_368;
    report.batches = 3;
    report.settled = 61.26;
    let spent = Spent {
        seconds: 568.04,
        rested: 480.0,
    };
    assert_eq!(
        told(&report, &spent, "2026-12-11 16:55:03").as_deref(),
        Some(
            "disk-guard: at 2026-12-11 16:55:03 a pass while filling took 1 of the 1 it \
             tried, freeing 0 B in 568.0 s: 480.0 s resting, 61.3 s settling 3 times, and \
             650.3 MiB as listed taken and never measured"
        )
    );
}

#[test]
fn a_pass_whose_tries_all_failed_says_so_too() {
    let report = report(0, vec![Outcome::Failed("refused".to_string())]);
    assert_eq!(
        told(&report, &took(0.5), "2026-11-09 10:33:05").as_deref(),
        Some(
            "disk-guard: at 2026-11-09 10:33:05 a pass while filling took 0 of the 1 it \
             tried, freeing 0 B in 0.5 s"
        )
    );
}

// A nearly full disk passes every few minutes and its pacer never
// rests: under a second of rest and settling the line says neither, as
// the pass's row does, and from a second it says both, one batch as
// one. What it took and never measured is said either way.
#[test]
fn a_pass_in_a_hurry_says_nothing_of_rest_and_settling_under_a_second() {
    let mut report = report(0, vec![Outcome::Reclaimed]);
    report.unmeasured = GIB;
    report.batches = 1;
    report.settled = 0.5;
    let spent = |rested| Spent {
        seconds: 2.0,
        rested,
    };
    let ends = |rested| {
        let line = told(&report, &spent(rested), "then").unwrap();
        line.split_once(" in 2.0 s").map(|(_, end)| end.to_owned())
    };
    assert_eq!(
        [ends(0.25), ends(0.5)],
        [
            Some(", and 1.0 GiB as listed taken and never measured".to_owned()),
            Some(
                ": 0.5 s resting, 0.5 s settling once, and 1.0 GiB as listed taken and never \
                 measured"
                    .to_owned()
            ),
        ],
        "a pass's line said other than nothing of 0.75 s resting and settling, and both of 1 s"
    );
}

// A routine pass measures once in a gigabyte, so one stopped before
// that rested and never settled: its line says the rest alone, where
// "0.0 s settling 0 times" would read as a measure made.
#[test]
fn a_pass_that_never_settled_says_its_rest_alone() {
    let mut report = report(0, vec![Outcome::Reclaimed]);
    report.unmeasured = GIB;
    let spent = Spent {
        seconds: 700.0,
        rested: 600.0,
    };
    let line = told(&report, &spent, "then").unwrap();
    assert_eq!(
        line.split_once(" in 700.0 s").map(|(_, end)| end),
        Some(": 600.0 s resting, and 1.0 GiB as listed taken and never measured"),
        "a pass that rested and never settled said other than its rest"
    );
}

// A pass its length cut keeps that end though its closing measure
// fails, so only its line can say why what it took went unmeasured.
#[test]
fn a_pass_that_kept_its_end_says_why_it_never_measured() {
    let mut report = report(0, vec![Outcome::Reclaimed]);
    report.unmeasured = GIB;
    report.unmeasured_for = Some("settling what went: the disk said no".to_owned());
    let line = told(&report, &took(0.5), "then").unwrap();
    assert!(
        line.ends_with(
            ", and 1.0 GiB as listed taken and never measured: settling what went: the \
             disk said no"
        ),
        "a pass that couldn't measure said nothing of why: {line}"
    );
}

#[test]
fn a_pass_that_only_judged_says_nothing() {
    let kept = report(0, vec![Outcome::Kept("in use".to_string())]);
    assert_eq!(told(&kept, &took(3.0), "2026-11-09 10:33:05"), None);
    assert_eq!(
        told(&report(0, Vec::new()), &took(3.0), "2026-11-09 10:33:05"),
        None
    );
}

// On 11 November a laptop's system guard spent 90 minutes with every
// delete of the store's garbage refused, each pass saying only that it
// took 0 of the 6 it tried, and its notice that nothing was left to clear.
#[test]
fn a_filling_pass_that_freed_nothing_for_its_failures_is_an_error() {
    let refused = "warning: unable to download 'https://cache.example/x.narinfo'\n\
                   retrying in 250 ms\n\
                   error: unable to download 'https://cache.example/x.narinfo': \
                   Could not resolve hostname\n";
    let report = report(
        0,
        vec![
            Outcome::Failed(refused.to_string()),
            Outcome::Kept("in use".to_string()),
            Outcome::Failed(refused.to_string()),
        ],
    );
    let failing = failing(&report).expect("a filling pass that freed nothing is failing");
    assert_eq!(
        failing,
        Failing {
            tried: 2,
            failed: 2,
            timed_out: false,
            last: "error: unable to download 'https://cache.example/x.narinfo': Could not \
                   resolve hostname"
                .to_string(),
        }
    );
    assert_eq!(
        failed_line(&failing, &report, "2026-11-11 15:40:00"),
        "disk-guard: error: at 2026-11-11 15:40:00 a pass while filling freed nothing: 2 of \
         the 2 it tried failed; the last: error: unable to download \
         'https://cache.example/x.narinfo': Could not resolve hostname"
    );
}

#[test]
fn a_timeout_is_an_error_even_when_the_rest_freed_something() {
    let report = report(
        3 * GIB,
        vec![
            Outcome::Reclaimed,
            Outcome::Failed("nix ran past 600s".to_string()),
        ],
    );
    let failing = failing(&report).expect("a delete timing out is failing");
    assert!(failing.timed_out, "{failing:?}");
    assert_eq!(
        failed_line(&failing, &report, "2026-11-11 15:40:00"),
        "disk-guard: error: at 2026-11-11 15:40:00 a pass while filling freed only 3.0 GiB: 1 \
         of the 2 it tried failed, one timing out; the last: nix ran past 600s"
    );
}

#[test]
fn a_system_daemon_that_couldnt_be_asked_is_said_with_why() {
    assert_eq!(
        unheard_line(
            Some("Resource temporarily unavailable"),
            "2026-11-14 14:18:48"
        ),
        "disk-guard: at 2026-11-14 14:18:48 the system daemon couldn't be asked about the \
         processes this account can't read (Resource temporarily unavailable), so what they \
         might use was kept"
    );
    assert_eq!(
        unheard_line(None, "2026-11-14 14:18:48"),
        "disk-guard: at 2026-11-14 14:18:48 the system daemon couldn't be asked about the \
         processes this account can't read, so what they might use was kept"
    );
}

#[test]
fn a_rest_for_too_little_says_what_was_taken_how_long_the_next_waits_and_why() {
    assert_eq!(
        unpaid_line(140 << 20, 230.5, 922.0, "2026-12-04 19:43:24"),
        "disk-guard: at 2026-12-04 19:43:24 a pass's deletes while nearly full took only \
         140.0 MiB of garbage as listed, the last in 230.5 s, under the 1.0 GiB that pays for \
         one, so the next waits at least 922 s: Nix's garbage frees too little to delete back \
         to back"
    );
}

#[test]
fn what_freed_something_failed_at_nothing_or_ran_while_healthy_isnt_an_error() {
    let partly = report(
        GIB,
        vec![Outcome::Reclaimed, Outcome::Failed("refused".to_string())],
    );
    assert_eq!(failing(&partly), None, "a pass that freed something");
    let kept = report(0, vec![Outcome::Kept("in use".to_string())]);
    assert_eq!(failing(&kept), None, "a pass that only judged");
    let mut healthy = report(0, vec![Outcome::Failed("nix ran past 600s".to_string())]);
    healthy.band = Band::Healthy;
    assert_eq!(failing(&healthy), None, "upkeep on a healthy disk");
}

// On 14 November two switches each rooted paths a pass had listed as
// garbage, and each left an error line though the guard lists again.
#[test]
fn a_batch_gone_stale_since_the_listing_isnt_an_error() {
    let stale = || Outcome::Failed(disk_guard::garbage::gave_up());
    let switched = report(0, vec![Outcome::Kept("in use".to_string()), stale()]);
    assert_eq!(
        failing(&switched),
        None,
        "a stale batch read as a failing guard"
    );
    let both = report(0, vec![stale(), Outcome::Failed("refused".to_string())]);
    let failing = failing(&both).expect("a refusal beside a stale batch is still failing");
    assert_eq!(
        (failing.failed, failing.last.as_str()),
        (1, "refused"),
        "a stale batch was counted among the failures"
    );
}
