//! What a finished pass says: its line on standard error, whether it reads
//! as failing, and the line for a system daemon that couldn't be asked.
//! Apart from `pass`'s scenarios, which run a pass over a fake disk, so
//! neither file passes 800 lines.

use disk_guard::band::Band;
use disk_guard::daemon::LastPass;
use disk_guard::giving_way::{Way, Writer};
use disk_guard::pace::Paced;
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
        measured: None,
        space: None,
        freed,
        unmeasured: 0,
        settles: 0,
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
        ..Spent::default()
    }
}

/// A pass of `seconds` whose pacer rested `rested` of them in one rest
/// after two thousand unlinks, on a disk it never probed.
fn resting(seconds: f64, rested: f64) -> Spent {
    let paced = Paced {
        rested,
        rests: 1,
        unlinks: 2000,
        ..Paced::default()
    };
    Spent { seconds, paced }
}

/// What the line of a pass that so rested says of its one rest.
const ONE_REST: &str = " in 1 rest over 2000 unlinks";

// On 11 December a healthy laptop's pass took one install in 568 seconds
// and was stopped as it settled: its line said it freed nothing in 568
// seconds, which read as nine minutes of deleting that came to nothing.
#[test]
fn a_pass_says_where_its_seconds_went_and_what_it_took_unmeasured() {
    let mut report = report(0, vec![Outcome::Reclaimed]);
    report.unmeasured = 681_914_368;
    report.settles = 3;
    report.settled = 61.26;
    let line = told(&report, &resting(568.04, 480.0), "2026-12-11 16:55:03");
    assert_eq!(
        line,
        Some(format!(
            "disk-guard: at 2026-12-11 16:55:03 a pass while filling took 1 of the 1 it \
             tried, freeing 0 B in 568.0 s: 480.0 s resting{ONE_REST}, 61.3 s settling 3 \
             times, and 650.3 MiB as listed taken and never measured"
        ))
    );
}

// The status keeps a pass's last word, and a notice and `disk-guard
// status` read what it took and never measured from there.
#[test]
fn the_status_keeps_what_a_pass_freed_and_what_it_never_measured_apart() {
    let mut report = report(3 << 20, vec![Outcome::Reclaimed]);
    report.unmeasured = GIB;
    let last = LastPass::of(
        &report,
        7.0,
        PathBuf::from("/home"),
        "stopped".to_owned(),
        None,
    );
    assert_eq!(
        (last.freed, last.unmeasured, last.band, last.at),
        (3 << 20, GIB, report.band, 7.0),
        "the status kept other than what a pass freed and what it never measured"
    );
    assert_eq!(
        (last.end.as_str(), last.path.clone()),
        ("stopped", PathBuf::from("/home"))
    );
    // A stop of the guard's own says no giving way, by either key: the
    // bar reads a kind as a pass that gave way.
    let said = serde_json::to_value(&last).unwrap();
    assert_eq!(
        (said.get("gave_way"), said.get("way")),
        (None, None),
        "the status said a giving way of a pass that gave way to nothing: {said}"
    );
    let call = Way::Call(PathBuf::from("/run/user/1000/calls-heard"));
    let said = serde_json::to_value(last.clone().gave_way(Some(&call))).unwrap();
    assert_eq!(
        (said["gave_way"].as_str(), said["way"].as_str()),
        (
            Some("the writers' hold /run/user/1000/calls-heard keeps"),
            Some("call")
        ),
        "the status of a pass that gave way to a call: {said}"
    );
    // A writer's name is another process's to choose, and `disk-guard
    // status` prints this key as it stands: quoted and escaped, as a
    // line of the guard's says one, it stays on its line.
    let thaw = Way::Thaw {
        path: PathBuf::from("/home"),
        writer: Writer {
            name: "it's\na".to_owned(),
            unit: "app.scope".to_owned(),
        },
    };
    let said = serde_json::to_value(last.gave_way(Some(&thaw))).unwrap();
    assert_eq!(
        (said["gave_way"].as_str(), said["way"].as_str()),
        (
            Some(
                "the thaw of \"it\\'s\\na\" (app.scope), frozen for /home, which has room \
                 again"
            ),
            Some("thaw")
        ),
        "the status of a pass that gave way to a thaw said its writer's name as written: {said}"
    );
}

// On 13 December an upkeep's line said «1142.5 s resting, 28.0 s
// settling once», and a pace could not be judged from it: nothing said
// how many rests, over how many unlinks, how long strain lengthened
// them, or how the disk felt meanwhile.
#[test]
fn a_pass_s_line_says_what_its_pacer_did_while_it_rested() {
    let mut report = report(0, vec![Outcome::Reclaimed]);
    report.settles = 1;
    report.settled = 28.0;
    let paced = |rests, synced| Paced {
        rested: 1142.5,
        strained: 2.5,
        rests,
        unlinks: 76_112,
        synced,
    };
    let ends = |paced| {
        let spent = Spent {
            seconds: 1251.8,
            paced,
        };
        let line = told(&report, &spent, "then").unwrap();
        line.split_once(" in 1251.8 s: ")
            .map(|(_, end)| end.to_owned())
    };
    assert_eq!(
        [
            ends(paced(38, Some((0.0042, 0.35)))),
            ends(paced(38, None)),
            ends(Paced {
                unlinks: 512,
                ..Paced::default()
            }),
        ],
        [
            Some(
                "1142.5 s resting in 38 rests over 76112 unlinks (2.5 s of it waiting out \
                 strain, a sync taking 4.2 ms at the middle and 350.0 ms at worst), 28.0 s \
                 settling once"
                    .to_owned()
            ),
            Some(
                "1142.5 s resting in 38 rests over 76112 unlinks, 28.0 s settling once".to_owned()
            ),
            Some("0.0 s resting in 0 rests over 512 unlinks, 28.0 s settling once".to_owned()),
        ],
        "a pass that probed the disk, one that didn't and one that never rested said \
         otherwise of their pacers"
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
    report.settles = 1;
    report.settled = 0.5;
    let ends = |rested| {
        let line = told(&report, &resting(2.0, rested), "then").unwrap();
        line.split_once(" in 2.0 s").map(|(_, end)| end.to_owned())
    };
    assert_eq!(
        [ends(0.25), ends(0.5)],
        [
            Some(", and 1.0 GiB as listed taken and never measured".to_owned()),
            Some(format!(
                ": 0.5 s resting{ONE_REST}, 0.5 s settling once, and 1.0 GiB as listed taken \
                 and never measured"
            )),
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
    let line = told(&report, &resting(700.0, 600.0), "then").unwrap();
    let rest =
        format!(": 600.0 s resting{ONE_REST}, and 1.0 GiB as listed taken and never measured");
    assert_eq!(
        line.split_once(" in 700.0 s").map(|(_, end)| end),
        Some(rest.as_str()),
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

// A routine pass measures once for many batches, so one stopped before
// that has taken much and measured nothing: by reading, a producers'
// pass on a filling disk that took 300 folders, had one delete refused
// and was stopped by a switch would have left an error line saying it
// freed nothing beside its own line of hundreds of MiB taken.
#[test]
fn a_filling_pass_that_took_without_measuring_isnt_said_to_have_freed_nothing() {
    let refusal = || vec![Outcome::Reclaimed, Outcome::Failed("refused".to_string())];
    let mut stopped = report(0, refusal());
    stopped.unmeasured = GIB / 2;
    assert_eq!(
        failing(&stopped),
        None,
        "a pass that took 512 MiB and never measured it read as one that took nothing"
    );
    let late = || {
        vec![
            Outcome::Reclaimed,
            Outcome::Failed("nix ran past 600s".to_string()),
        ]
    };
    let mut unmeasured = report(0, late());
    unmeasured.unmeasured = GIB / 2;
    let told = failing(&unmeasured).expect("a delete timing out is failing");
    assert_eq!(
        failed_line(&told, &unmeasured, "2026-12-13 15:40:00"),
        "disk-guard: error: at 2026-12-13 15:40:00 a pass while filling took 512.0 MiB as \
         listed and measured none of it: 1 of the 2 it tried failed, one timing out; the \
         last: nix ran past 600s"
    );
    let mut partly = report(3 * GIB, late());
    partly.unmeasured = GIB / 2;
    let told = failing(&partly).expect("a delete timing out is failing");
    assert_eq!(
        failed_line(&told, &partly, "2026-12-13 15:40:00"),
        "disk-guard: error: at 2026-12-13 15:40:00 a pass while filling freed only 3.0 GiB, \
         with 512.0 MiB more as listed taken and never measured: 1 of the 2 it tried failed, \
         one timing out; the last: nix ran past 600s"
    );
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
