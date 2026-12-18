//! How long an armed node's start or stop of a machine took, in
//! cases: which steps a start's line holds and what each is timed
//! from, when its line is whole, what it says of a start that never
//! came ready, and that an asking keeps the line in the node's
//! timings.

use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use jiff::Timestamp;
use serde_json::json;
use tokio::time::Instant;

use super::acts::{osprey, outside, skiff_beside_osprey, skiff_that_made_osprey};
use super::empties::looks;
use crate::facts;
use crate::node::stops_starts::acts::Acting;
use crate::node::stops_starts::starts::{By, Started};
use crate::node::stops_starts::timed::{READY_WITHIN, Stands, TAKEN_WITHIN, Timed};
use crate::store::Store as _;
use crate::timings::tests::took;
use crate::timings::{self, Act, Record};

/// Osprey as it says itself now, booted at `boot`, its room lacking
/// `lacks`, where it says what it lacks, its node holding `holds`
/// sessions and its queue `running` runs.
fn says(boot: &str, lacks: Option<&[&str]>, (holds, running): (u32, u32)) -> facts::Machine {
    let mut said = osprey(Some(holds), running, 0);
    said.booted = Some(facts::Booted {
        at: boot.to_owned(),
        received: None,
        sent: None,
    });
    let room = said.room.as_mut().expect("its room");
    room.lacks = lacks.map(|lacks| lacks.iter().map(|&one| one.to_owned()).collect());
    said
}

/// The boot osprey said before it was stopped, and the one it says
/// once started.
const BEFORE: &str = "2026-12-17T01:00:00Z";
const AFTER: &str = "2026-12-17T02:52:43Z";

/// `secs` seconds.
fn secs(secs: u64) -> Duration {
    Duration::from_secs(secs)
}

/// Every line kept in the timings of `dir`.
fn timed_in(dir: &Path) -> Vec<Record> {
    let Ok(days) = fs::read_dir(dir.join(timings::FOLDER)) else {
        return Vec::new();
    };
    (days.flatten())
        .flat_map(|day| {
            let kept = fs::read_to_string(day.path()).expect("its day is read");
            kept.lines().map(str::to_owned).collect::<Vec<_>>()
        })
        .map(|line| serde_json::from_str(&line).expect("a line"))
        .collect()
}

/// `skiff`, keeping its timings in `dir`.
fn timing_in(
    mut skiff: crate::node::Shared<crate::store::memory::Memory>,
    dir: &Path,
) -> crate::node::Shared<crate::store::memory::Memory> {
    skiff.timings = Arc::new(timings::Log::at(dir.join(timings::FOLDER)));
    skiff
}

// A start's line holds each step from its asking on, timed from
// the step before: its provider's call returning, the node first
// holding the machine's record said now of a boot it hadn't
// before, that record's room lacking nothing, and its first
// session. The record it said before it was stopped, and one that
// lacks a thing still, finish no step.
#[test]
fn a_start_is_timed_step_by_step_from_its_asking_to_its_first_session() {
    let began = Instant::now();
    let said = Timestamp::now();
    let before = says(BEFORE, Some(&[]), (0, 0));
    let mut timed = Timed::asked(Some(&before), began);
    timed.provider(began + secs(29));
    assert_eq!(
        timed.hears(None, (began + secs(30), said)),
        Stands::Watched,
        "nothing is held of it yet"
    );
    assert_eq!(
        timed.hears(Some(&before), (began + secs(31), said)),
        Stands::Watched,
        "the boot it said before is not this start's"
    );
    let lacking = says(AFTER, Some(&["atoll", "github"]), (0, 0));
    assert_eq!(
        timed.hears(Some(&lacking), (began + secs(54), said)),
        Stands::Watched,
        "it is heard, and lacks two things"
    );
    let ready = says(AFTER, Some(&[]), (0, 0));
    assert_eq!(
        timed.hears(Some(&ready), (began + secs(60), said)),
        Stands::Watched,
        "it is ready, and took no work yet"
    );
    let held = says(AFTER, Some(&[]), (1, 0));
    assert_eq!(
        timed.hears(Some(&held), (began + secs(100), said)),
        Stands::Whole,
        "its line is whole at its first session"
    );
    let at: Timestamp = "2026-12-17T02:54:00Z".parse().expect("a time");
    let line = timed.record(("osprey", "skiff"), None, at);
    assert_eq!(
        line,
        Record {
            at: "2026-12-17T02:54:00Z".to_owned(),
            act: Act::Start,
            subject: "osprey".to_owned(),
            from: "skiff".to_owned(),
            to: Some("osprey".to_owned()),
            failed: None,
            ms: 100_000,
            steps: vec![
                took("provider", 29_000),
                took("heard", 25_000),
                took("ready", 6_000),
                took("session", 40_000),
            ],
        }
    );
    assert_eq!(
        serde_json::to_value(&line).expect("a line")["act"],
        json!("start"),
        "the act is kept by its name"
    );
}

// A run is a machine's first work as a session is, and a machine
// that took neither is kept ten minutes after it was ready with the
// steps it reached: a step that didn't happen is left out.
#[test]
fn a_start_is_whole_at_its_first_run_or_ten_minutes_after_it_was_ready() {
    let began = Instant::now();
    let said = Timestamp::now();
    let mut ran = Timed::asked(None, began);
    ran.provider(began + secs(20));
    let ready = says(AFTER, Some(&[]), (0, 0));
    assert_eq!(
        ran.hears(Some(&ready), (began + secs(50), said)),
        Stands::Watched
    );
    let running = says(AFTER, Some(&[]), (0, 2));
    assert_eq!(
        ran.hears(Some(&running), (began + secs(58), said)),
        Stands::Whole,
        "its line is whole at its first run"
    );
    let line = ran.record(("osprey", "skiff"), None, said);
    assert_eq!(
        line.steps,
        vec![
            took("provider", 20_000),
            took("heard", 30_000),
            took("ready", 0),
            took("run", 8_000),
        ]
    );
    let mut idle = Timed::asked(None, began);
    idle.provider(began + secs(20));
    assert_eq!(
        idle.hears(Some(&ready), (began + secs(50), said)),
        Stands::Watched
    );
    let short = began + secs(50) + TAKEN_WITHIN - secs(1);
    assert_eq!(
        idle.hears(Some(&ready), (short, said)),
        Stands::Watched,
        "it is watched for its first work inside ten minutes"
    );
    assert_eq!(
        idle.hears(Some(&ready), (began + secs(50) + TAKEN_WITHIN, said)),
        Stands::Whole,
        "and kept ten minutes on"
    );
    let line = idle.record(("osprey", "skiff"), None, said);
    assert_eq!(line.ms, 50_000, "whole to the last step it reached");
    assert_eq!(
        line.steps,
        vec![
            took("provider", 20_000),
            took("heard", 30_000),
            took("ready", 0)
        ],
        "no step that didn't happen"
    );
}

// A start whose machine isn't ready twenty minutes after its asking,
// and took no run, is kept failed at the step it never reached: heard
// where the node held no record of it said now, ready where its room
// lacked a thing still or said nothing of what it lacks.
#[test]
fn a_start_never_ready_is_kept_failed_at_the_step_it_never_reached() {
    let began = Instant::now();
    let said = Timestamp::now();
    let mut unheard = Timed::asked(None, began);
    unheard.provider(began + secs(20));
    assert_eq!(
        unheard.hears(None, (began + READY_WITHIN - secs(1), said)),
        Stands::Watched,
        "it is watched inside twenty minutes"
    );
    assert_eq!(
        unheard.hears(None, (began + READY_WITHIN, said)),
        Stands::Short("heard"),
        "it was never heard"
    );
    let line = unheard.record(("osprey", "skiff"), Some("heard"), said);
    assert_eq!(line.failed.as_deref(), Some("heard"));
    assert_eq!(line.steps, vec![took("provider", 20_000)]);
    for lacks in [Some(&["tool-gateway"][..]), None] {
        let mut lacking = Timed::asked(None, began);
        lacking.provider(began + secs(20));
        let one = says(AFTER, lacks, (0, 0));
        assert_eq!(
            lacking.hears(Some(&one), (began + secs(45), said)),
            Stands::Watched
        );
        assert_eq!(
            lacking.hears(Some(&one), (began + READY_WITHIN, said)),
            Stands::Short("ready"),
            "it never came to lack nothing, saying it lacks {lacks:?}"
        );
        let line = lacking.record(("osprey", "skiff"), Some("ready"), said);
        assert_eq!(
            line.steps,
            vec![took("provider", 20_000), took("heard", 25_000)],
            "the step it never reached is no step of its line"
        );
    }
}

// A run is kept off a machine by nothing a session there would lack,
// so a run a machine takes while it lacks a thing, or says nothing of
// what it lacks, is its first work: its start's line is whole at that
// run, with no step for the readiness it never came to. A session it
// holds while it lacks a thing ends no line.
#[test]
fn a_run_a_machine_takes_while_it_lacks_a_thing_ends_its_starts_line() {
    let began = Instant::now();
    let said = Timestamp::now();
    for lacks in [Some(&["tool-gateway"][..]), None] {
        let mut timed = Timed::asked(None, began);
        timed.provider(began + secs(20));
        let held = says(AFTER, lacks, (1, 0));
        assert_eq!(
            timed.hears(Some(&held), (began + secs(45), said)),
            Stands::Watched,
            "a session it holds, saying it lacks {lacks:?}, is no first work"
        );
        let running = says(AFTER, lacks, (1, 1));
        assert_eq!(
            timed.hears(Some(&running), (began + secs(52), said)),
            Stands::Whole,
            "its line is whole at its first run, saying it lacks {lacks:?}"
        );
        let line = timed.record(("osprey", "skiff"), None, said);
        assert_eq!(line.failed, None, "it failed at no step");
        assert_eq!(line.ms, 52_000, "whole to its first run");
        assert_eq!(
            line.steps,
            vec![
                took("provider", 20_000),
                took("heard", 25_000),
                took("run", 7_000),
            ],
            "no step for the readiness it never came to"
        );
    }
}

/// One asking to start osprey, made whole for `skiff` as a look
/// begins it, its line kept in `folder`.
async fn asked_started(skiff: &crate::node::Shared<crate::store::memory::Memory>, folder: &Path) {
    let (asking, started) = (Acting::default(), Started::default());
    assert!(asking.begin("osprey", Instant::now()), "its asking begins");
    let asked_of = ("osprey".to_owned(), Some(outside()), By::Look);
    (skiff.clone())
        .asks_start(asked_of, (asking, started), folder.to_owned())
        .await;
}

// An asking to start that its provider answers begins a watch of
// the machine, which keeps the start's line in the node's timings
// once the machine says itself of another boot, lacks nothing and
// holds a session: nothing is kept before.
#[tokio::test]
async fn an_asking_to_start_keeps_how_long_it_took_once_the_machine_took_a_session() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let before = says(BEFORE, Some(&[]), (0, 0));
    let skiff = timing_in(
        skiff_beside_osprey(dir.path(), &before, "exit 0"),
        dir.path(),
    );
    asked_started(&skiff, &looks(dir.path())).await;
    assert_eq!(
        timed_in(dir.path()),
        Vec::new(),
        "no line while it is watched"
    );
    let held = says(AFTER, Some(&[]), (1, 0));
    skiff.store.put_machine(&held).expect("osprey says itself");
    // The watch looks again each second and keeps the line at the
    // look that holds the session. A line never kept fails the case
    // after a minute, rather than spinning for good: the minute gives
    // up on a watch that hangs and judges no step's time.
    let given_up = Instant::now() + secs(60);
    let line = loop {
        if let Some(line) = timed_in(dir.path()).pop() {
            break line;
        }
        assert!(Instant::now() < given_up, "its start's line is kept");
        tokio::time::sleep(Duration::from_millis(50)).await;
    };
    assert_eq!(line.act, Act::Start);
    assert_eq!(
        (
            line.subject.as_str(),
            line.from.as_str(),
            line.to.as_deref()
        ),
        ("osprey", "skiff", Some("osprey"))
    );
    assert_eq!(line.failed, None);
    let steps: Vec<&str> = line.steps.iter().map(|took| took.step.as_str()).collect();
    assert_eq!(steps, ["provider", "heard", "ready", "session"]);
    assert_eq!(
        line.ms,
        line.steps.iter().map(|took| took.ms).sum::<u64>(),
        "whole from its asking to its first session"
    );
    assert_eq!(timed_in(dir.path()).len(), 1, "one line and no other");
}

// An asking to start that its provider refuses keeps its line at
// once, failed at its provider, and watches nothing.
#[tokio::test]
async fn an_asking_to_start_its_provider_refuses_is_kept_failed_at_its_provider() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let before = says(BEFORE, Some(&[]), (0, 0));
    let skiff = timing_in(
        skiff_beside_osprey(dir.path(), &before, "exit 1"),
        dir.path(),
    );
    asked_started(&skiff, &looks(dir.path())).await;
    let lines = timed_in(dir.path());
    assert_eq!(lines.len(), 1, "one line: {lines:?}");
    assert_eq!(lines[0].act, Act::Start);
    assert_eq!(lines[0].subject, "osprey");
    assert_eq!(lines[0].failed.as_deref(), Some("provider"));
    let steps: Vec<&str> = (lines[0].steps.iter())
        .map(|took| took.step.as_str())
        .collect();
    assert_eq!(steps, ["provider"]);
}

// An asking to stop keeps how long its provider's call took as a
// line of the node's timings, failed at its provider where the
// provider refused; a machine kept up, whose provider was asked
// nothing, keeps none.
#[tokio::test]
async fn an_asking_to_stop_keeps_how_long_its_provider_took() {
    for (ends, failed) in [("exit 0", None), ("exit 1", Some("provider"))] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = timing_in(
            skiff_that_made_osprey(dir.path(), &osprey(Some(0), 0, 0), ends),
            dir.path(),
        );
        let _ = skiff.stop_held_nothing("osprey", None).await;
        let lines = timed_in(dir.path());
        assert_eq!(lines.len(), 1, "one line where it ends {ends}: {lines:?}");
        assert_eq!(lines[0].act, Act::Stop);
        assert_eq!(
            serde_json::to_value(&lines[0]).expect("a line")["act"],
            json!("stop"),
            "the act is kept by its name"
        );
        assert_eq!(
            (lines[0].subject.as_str(), lines[0].from.as_str()),
            ("osprey", "skiff")
        );
        assert_eq!(lines[0].to.as_deref(), Some("osprey"));
        assert_eq!(lines[0].failed.as_deref(), failed);
        assert_eq!(lines[0].steps, vec![took("provider", lines[0].ms)]);
    }
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = timing_in(
        skiff_that_made_osprey(dir.path(), &osprey(Some(1), 0, 0), "exit 0"),
        dir.path(),
    );
    let _ = skiff.stop_held_nothing("osprey", None).await;
    assert_eq!(
        timed_in(dir.path()),
        Vec::new(),
        "a machine kept up is no stop to time"
    );
}
