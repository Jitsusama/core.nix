//! The heartbeat while a pass works, and the wait for the next. A pass
//! wrote no status until it ended, and the loop woke for a beat by a
//! tick of its own phase, so beats came up to a minute apart and a pass
//! of much over a minute read as a watch that stopped to the readers
//! that give it two minutes of silence: the shell, and the agents'
//! daemon (its keeper's word of 15 December). The status last written
//! is said again as a pass begins and as a step of it ends half a
//! minute after the last; the pass's own once it has written; and the
//! loop wakes half a minute after the last.

use super::beats::{until_beat, until_next};
use super::first_pass_tests::mark;
use super::rent_tests::{Quiet, config_at, file_written};
use super::{
    Beat, FAILING, HEARTBEAT, Lapse, Mark, Refresh, Steps, Told, beat, ended, ended_by, pass,
    wait_for,
};
use crate::config::Config;
use crate::history::History;
use crate::interface::Hub;
use crate::status::{Status, Writer, held};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const NOW: f64 = 1_791_988_200.0; // 2026-10-14T14:30:00Z

/// Where the status is written under `dir`.
fn status_under(dir: &Path) -> PathBuf {
    dir.join("runtime").join("status.json")
}

/// The heartbeat of the status written under `dir` and what it says
/// while open, none where no status is there.
fn said(dir: &Path) -> Option<(f64, String)> {
    status_under(dir).exists().then(|| {
        let status = file_written(dir, "status.json");
        let open = status["open"]["value"].as_str().unwrap_or_default();
        (
            status["heartbeat"].as_f64().unwrap_or_default(),
            open.to_owned(),
        )
    })
}

/// The status written under `dir`, taken away so the next answer is
/// the next saying's alone.
fn taken(dir: &Path) -> Option<(f64, String)> {
    let heard = said(dir);
    if heard.is_some() {
        std::fs::remove_file(status_under(dir)).expect("the status is taken away");
    }
    heard
}

/// Whether `stamp` is the wall's clock from `before` to now: a beat's
/// stamp, and a pass's, is read as the status is written.
fn stamped_since(stamp: f64, before: f64) -> bool {
    before <= stamp && stamp <= crate::time::now()
}

// The status last written is a hold's, stamped at the first second,
// so one said again reads «on hold» under a later heartbeat. A step
// that ends 29 seconds after the last beat says nothing and one that
// ends at 30 does; the next is counted from that beat, not from the
// pass's beginning.
#[test]
fn a_step_that_ends_half_a_minute_after_the_last_beat_says_the_status_again() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let (began, before) = (Instant::now(), crate::time::now());
    let mut steps = Steps::begun_at(mark(began, 0, 0));
    steps.holds(status_under(dir.path()), &held(1.0), began);
    let mut heard = |name: &'static str, secs: u64| {
        let _ = steps.ended_at(name, mark(began, secs, 0));
        said(dir.path())
    };
    assert_eq!(
        heard("logs", 29),
        None,
        "a step that ended within half a minute of the last beat said the status again"
    );
    let first = heard("picture", 30)
        .expect("a step that ended half a minute after the last beat said no status");
    assert!(
        stamped_since(first.0, before) && first.1 == "on hold",
        "what a step said wasn't the status last written under the wall's clock: {first:?}"
    );
    std::fs::remove_file(status_under(dir.path())).expect("the status is taken away");
    assert_eq!(
        heard("detect", 59),
        None,
        "a beat was counted from the pass's beginning, not from the beat before it"
    );
    assert!(
        heard("findings", 60).is_some(),
        "a step that ended half a minute after a step's own beat said no status"
    );
}

// A pass says the watch runs as it begins, whenever the last beat
// was: one begun 29 seconds after it, with a first step of a minute
// and a half, was two minutes of silence otherwise. With no status
// written yet there is none to say, and once no pass has worked for
// as long as the heartbeat goes on, the watch is let read as stopped,
// as between passes.
#[test]
fn a_pass_says_the_watch_runs_as_it_begins_unless_none_has_worked_for_long() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let config = config_at(dir.path(), Value::Null);
    let (now, before) = (Instant::now(), crate::time::now());
    assert!(
        Beat::begun(&config, None, now).is_none() && said(dir.path()).is_none(),
        "a pass with no status written before it said one as it began"
    );
    // Said again five minutes after its pass worked: it is the pass
    // that worked the heartbeat's end is counted from, not the saying.
    let last = (held(1.0), now + Duration::from_secs(300), now);
    assert!(
        Beat::begun(&config, Some(&last), now + FAILING).is_none() && said(dir.path()).is_none(),
        "a pass begun when none had worked for as long as the heartbeat goes on said \
         the watch runs"
    );
    let within = now + FAILING.saturating_sub(Duration::from_secs(1));
    let beat = Beat::begun(&config, Some(&last), within)
        .expect("a pass begun a second short of that held no status to say again");
    let written = said(dir.path()).expect("a pass said no status as it began");
    assert!(
        stamped_since(written.0, before) && written.1 == "on hold",
        "a pass didn't say the status last written under the wall's clock as it began: \
         {written:?}"
    );
    assert!(
        beat.at == within && beat.worked == now,
        "a pass that began didn't count its next beat from then, or the heartbeat's end \
         from when a pass worked"
    );
}

// A pass begins 31 seconds short of when the heartbeat ends, eleven
// minutes after the last pass that worked, and says the watch runs. A
// step that ends a second short of that end says it again; one that
// ends past it says nothing, however long since the last beat: held to
// the half minute alone, a long pass went on vouching for the figures
// of the pass before for as long as it ran, past the end a reader
// counts on. Once the pass has written its own status, that is a pass
// that worked, and a step half a minute on says it.
//
// The step that ends past the heartbeat's end hands back the journal's
// line, with the step and how long since a pass worked, and no step
// after it does until the pass writes. The write ends that silence
// and the count of another begins: a step eleven minutes past the
// write hands back a line again, once, in the words of a pass that
// wrote. No step that says the status hands back a line. What the
// pass says of the silence after its write is a case of its own
// below.
#[test]
fn a_step_says_no_status_once_no_pass_has_worked_for_as_long_as_the_heartbeat_goes_on() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let config = config_at(dir.path(), Value::Null);
    let worked = Instant::now();
    // Said again by the loop five minutes after its pass worked.
    let last = (held(1.0), worked + Duration::from_secs(300), worked);
    let began = worked + FAILING.saturating_sub(Duration::from_secs(31));
    let lapse = Lapse::since(worked);
    let mut steps = Steps::begun_beating(&config, Some(&last), mark(began, 0, 0), lapse);
    assert!(
        taken(dir.path()).is_some(),
        "a pass begun short of the heartbeat's end said no status as it began"
    );
    let told = steps.ended_at("logs", mark(began, 30, 0));
    assert!(
        taken(dir.path()).is_some() && told.is_none(),
        "a step that ended a second short of the heartbeat's end said no status, or \
         told the journal the status is no longer said: {told:?}"
    );
    let told = steps.ended_at("picture", mark(began, 61, 0));
    assert_eq!(
        taken(dir.path()),
        None,
        "a step said the old status again once no pass had worked for as long as the \
         heartbeat goes on"
    );
    assert_eq!(
        told.as_deref(),
        Some(
            "a pass is at work, its picture step just ended, but no pass has worked for 11 \
             minutes, so no status is said until one writes it and the watch reads as \
             stopped meanwhile"
        ),
        "the first step to end past the heartbeat's end didn't hand the journal its line"
    );
    assert_eq!(
        steps.ended_at("detect", mark(began, 200, 0)),
        None,
        "a pass told the journal twice of one silence"
    );
    // The pass writes as long after it began as the heartbeat goes on:
    // counted from its beginning, its own status went unsaid.
    steps.holds(status_under(dir.path()), &held(2.0), began + FAILING);
    let told = steps.ended_at("findings", mark(began, FAILING.as_secs() + 30, 0));
    assert!(
        taken(dir.path()).is_some() && told.is_none(),
        "a step half a minute after the pass wrote its own status didn't say it again, \
         or told the journal: {told:?}"
    );
}

// A pass that told the journal before its write tells it once more of
// the silence after: a write ends one silence and begins the count of
// another. Asked of the beat, which the write lays anew, the second
// line said none had written (round 000500, F4, F13); held to once a
// pass, there was no second line, and the journal's last word was
// that a write would end the silence (round 000503, F3, F14, F18).
// This was the tail of a case named for something else (round 000506,
// F8).
#[test]
fn a_pass_that_told_before_its_write_tells_once_more_of_the_silence_after() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let config = config_at(dir.path(), Value::Null);
    let worked = Instant::now();
    let last = (held(1.0), worked, worked);
    let began = worked + FAILING;
    let lapse = Lapse::since(worked);
    let mut steps = Steps::begun_beating(&config, Some(&last), mark(began, 0, 0), lapse);
    assert!(
        steps.ended_at("logs", mark(began, 1, 0)).is_some(),
        "a pass begun past the heartbeat's end didn't tell the journal before its write"
    );
    steps.holds(
        status_under(dir.path()),
        &held(2.0),
        began + Duration::from_secs(60),
    );
    let late = 60 + FAILING.as_secs();
    assert_eq!(
        [
            steps
                .ended_at("notices", mark(began, late - 1, 0))
                .as_deref(),
            steps.ended_at("notices", mark(began, late, 0)).as_deref(),
            steps
                .ended_at("report", mark(began, late + 300, 0))
                .as_deref()
        ],
        [
            None,
            Some(
                "a pass is at work, its notices step just ended, 11 minutes after it wrote \
                 its status, so the status isn't said again until the pass ends and the \
                 watch reads as stopped meanwhile"
            ),
            None
        ],
        "a pass that told the journal before its write told it of the silence after a \
         second short of eleven minutes past the write, or not at them, or twice"
    );
}

// A start's own steps tell the journal of no silence, however long
// they take and though one of them writes: no pass is at work then,
// and the start's line says what it took. The wait for the lock is
// ten minutes at most and a history brought to a new shape takes
// minutes more, so a start's step can end past the eleven minutes.
// The case that held this of a pass with none before it went when
// such a pass began to count, and nothing held it of a start (round
// 000506, F5).
#[test]
fn a_starts_own_steps_tell_the_journal_of_no_silence() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let began = Instant::now();
    let mut start = Steps::begun_at(mark(began, 0, 0));
    let long = 2 * FAILING.as_secs();
    let turn = start.ended_at("turn", mark(began, long, 0));
    start.holds(status_under(dir.path()), &held(1.0), began + 2 * FAILING);
    let walk = start.ended_at("walk", mark(began, 2 * long, 0));
    assert_eq!(
        [turn, walk],
        [None, None],
        "a start's step that ended past the eleven minutes told the journal a pass \
         was at work, before the start wrote or after"
    );
}

// After a start the silence is counted from the daemon's beginning
// or, where it held for a newer watch's history, from when the hold
// last said its status: a hold says one each heartbeat for as long as
// it lasts. Counted from the beginning, the first pass after a hold
// of three hours told the journal no status had been said for 180
// minutes, a status having been said half a minute before (round
// 000506, F1, F13). The loop's own use of this is read, not run.
#[test]
fn a_start_that_held_counts_its_silence_from_when_the_hold_last_said_its_status() {
    let began = Instant::now();
    let held_until = began + Duration::from_secs(10_800);
    let told = |mut lapse: Lapse, from: Instant, secs: u64| {
        lapse
            .line("logs", from + Duration::from_secs(secs))
            .map(|line| line.contains("in the 11 minutes since the watch"))
    };
    let short = FAILING.as_secs() - 1;
    let after = |held| Lapse::after_start(began, held);
    assert_eq!(
        [
            told(after(Some(held_until)), held_until, short),
            told(after(Some(held_until)), held_until, short + 1),
            told(after(None), began, short),
            told(after(None), began, short + 1),
        ],
        [None, Some(true), None, Some(true)],
        "a start that held didn't count its silence from when the hold last said its \
         status, or one that didn't from the daemon's beginning"
    );
}

// The line says what its count began at. After a start or a hold no
// pass has worked since, for hours or ever, and the line said «no
// pass has worked for 11 minutes» of both: the count is of the status
// last said, the words were of the last pass that worked. A pass
// that wrote and then failed hands on what it was lent, its
// beginning with it (round 000510, F3, F8, F13).
#[test]
fn a_silence_counted_from_a_start_or_a_hold_says_so() {
    let began = Instant::now();
    let held = began + FAILING;
    let said = |mut lapse: Lapse, from: Instant| lapse.line("logs", from + FAILING);
    let line = |why: &str| {
        Some(format!(
            "a pass is at work, its logs step just ended, {why}, so no status is said \
             until one writes it and the watch reads as stopped meanwhile"
        ))
    };
    let mut wrote = Lapse::after_start(began, None);
    wrote.wrote(began + Duration::from_secs(1));
    assert_eq!(
        [
            said(Lapse::after_start(began, None), began),
            said(Lapse::after_start(began, Some(held)), held),
            said(wrote.failed(Lapse::after_start(began, None)), began),
            said(Lapse::since(began), began),
        ],
        [
            line("and none has worked in the 11 minutes since the watch began"),
            line(
                "and none has worked in the 11 minutes since the watch last said it was \
                 on hold for a newer watch's history"
            ),
            line("and none has worked in the 11 minutes since the watch began"),
            line("but no pass has worked for 11 minutes"),
        ],
        "a silence counted from the watch's beginning, or from the last status a \
         hold said, was said as one counted from a pass that worked, or one \
         counted from a pass that worked wasn't"
    );
}

// A pass that begins once no pass has worked for as long as the
// heartbeat goes on holds no status to say, and is the pass a reader
// of the journal most needs word of: the one after a slow pass that
// failed, at work while the shell reads the watch as stopped and the
// unit's last line is the failure's. Its first step to end hands the
// journal its line, and none after: told through the beat, which such
// a pass doesn't hold, it told nothing (round 000500, F2, F8, F14).
//
// A pass with none before it that worked counts from the daemon's
// beginning: a step a second short of eleven minutes after it hands
// back nothing, and the next the line. Counted from nothing, every
// pass after a start was silent until one had worked, the pass after
// a slow first one that failed among them (round 000503, F1, F15),
// and no step short of the eleven minutes was asked for a line where
// no status was owed (F7).
#[test]
fn a_pass_begun_past_the_heartbeats_end_tells_the_journal_as_its_first_step_ends() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let config = config_at(dir.path(), Value::Null);
    let worked = Instant::now();
    let last = (held(1.0), worked, worked);
    let began = worked + FAILING + Duration::from_secs(60);
    let lapse = Lapse::since(worked);
    let mut steps = Steps::begun_beating(&config, Some(&last), mark(began, 0, 0), lapse);
    assert!(
        steps.beat.is_none() && said(dir.path()).is_none(),
        "a pass begun past the heartbeat's end held a status to say, or said one"
    );
    assert_eq!(
        [
            steps.ended_at("logs", mark(began, 65, 0)).as_deref(),
            steps.ended_at("picture", mark(began, 400, 0)).as_deref()
        ],
        [
            Some(
                "a pass is at work, its logs step just ended, but no pass has worked for 13 \
                 minutes, so no status is said until one writes it and the watch reads as \
                 stopped meanwhile"
            ),
            None
        ],
        "a pass begun past the heartbeat's end didn't tell the journal as its first \
         step ended, or told it again"
    );
    let started = worked;
    let began = started + Duration::from_secs(60);
    let mut first = Steps::begun_beating(&config, None, mark(began, 0, 0), Lapse::since(started));
    let short = FAILING.as_secs() - 61;
    assert_eq!(
        [
            first.ended_at("logs", mark(began, short, 0)).as_deref(),
            first
                .ended_at("picture", mark(began, short + 1, 0))
                .as_deref(),
            first
                .ended_at("detect", mark(began, short + 300, 0))
                .as_deref()
        ],
        [
            None,
            Some(
                "a pass is at work, its picture step just ended, but no pass has worked for \
                 11 minutes, so no status is said until one writes it and the watch reads \
                 as stopped meanwhile"
            ),
            None
        ],
        "a pass with none before it that worked told the journal a second short of \
         eleven minutes after the daemon began, or not at them, or twice"
    );
}

/// What the first step of a pass begun at `began` tells the journal,
/// a second in, the pass then ending as `came` a second after that:
/// as the loop begins and ends one, by the case's own clock.
fn pass_told(
    config: &Config,
    kept: &mut Option<(Status, Instant, Instant)>,
    lapse: &mut Lapse,
    began: Instant,
    came: Result<Status, String>,
) -> Option<String> {
    let mut steps = Steps::begun_beating(config, kept.as_ref(), mark(began, 0, 0), *lapse);
    let told = steps.ended_at("logs", mark(began, 1, 0));
    let _ = ended_by(came, &mut steps, kept, &mut None, lapse, || {
        mark(began, 2, 0)
    });
    told
}

// A silence is told once, by whichever pass first ends a step past
// the eleven minutes, and by none after it until a pass works: the
// loop hands what the last pass made of the silence to the next.
// Kept by each pass, every pass that failed past the eleven minutes
// told the journal again, a line a pass, 30 to 300 seconds apart, for
// as long as an outage lasted, where the code before said none (round
// 000503, F4, F17). A pass that works begins the count anew, from
// the end of its clearing: a pass that begins two seconds short of
// eleven minutes after that tells nothing, and the next silence is
// told as eleven minutes, not as the twenty-five since the case
// began. The clearing ended by the wall's clock, moments after the
// case began, so the count read the same begun anew or only untold,
// with a second of the wall's clock to spare (round 000506, F2, F4,
// F11, F14).
#[test]
fn a_silence_one_pass_told_is_told_by_no_later_pass_until_one_works() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let config = config_at(dir.path(), Value::Null);
    let worked = Instant::now();
    let mut kept = Some((held(1.0), worked, worked));
    let mut lapse = Lapse::since(worked);
    let past = |secs: u64| worked + FAILING + Duration::from_secs(secs);
    // The pass that works clears two seconds after it begins.
    let cleared = past(182);
    let failed = || Err("a case's failure".to_owned());
    let mut told = |began: Instant, came: Result<Status, String>| {
        pass_told(&config, &mut kept, &mut lapse, began, came)
    };
    assert_eq!(
        [
            told(past(60), failed()).as_deref(),
            told(past(120), failed()).as_deref(),
            told(past(180), Ok(held(2.0))).as_deref(),
            told(
                cleared + FAILING.saturating_sub(Duration::from_secs(3)),
                failed()
            )
            .as_deref(),
            told(cleared + FAILING, failed()).as_deref()
        ],
        [
            Some(
                "a pass is at work, its logs step just ended, but no pass has worked for 12 \
                 minutes, so no status is said until one writes it and the watch reads as \
                 stopped meanwhile"
            ),
            None,
            None,
            None,
            Some(
                "a pass is at work, its logs step just ended, but no pass has worked for 11 \
                 minutes, so no status is said until one writes it and the watch reads as \
                 stopped meanwhile"
            )
        ],
        "a silence wasn't told by the first pass past the eleven minutes, or was told \
         again by a pass after it before one worked, or a pass short of eleven minutes \
         after one that worked told one, or the silence after a pass that worked \
         wasn't told as counted from its clearing"
    );
}

// A pass that fails after its write hands on what it was lent, not
// what it made: its write is no pass's that worked, so the next pass
// counts from the last that did and says so as a pass yet to write.
// No step after a write can fail today; handed on as made, the next
// pass counted from that write and said, of itself, that it wrote
// (round 000506, F3, F12, F15).
#[test]
fn a_pass_that_fails_after_its_write_hands_on_the_silence_it_was_lent() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let config = config_at(dir.path(), Value::Null);
    let worked = Instant::now();
    let mut kept = Some((held(1.0), worked, worked));
    let mut lapse = Lapse::since(worked);
    let began = worked + Duration::from_secs(300);
    let mut steps = Steps::begun_beating(&config, kept.as_ref(), mark(began, 0, 0), lapse);
    steps.holds(
        status_under(dir.path()),
        &held(2.0),
        began + Duration::from_secs(60),
    );
    let failure: Result<Status, String> = Err("a case's failure".to_owned());
    let _ = ended(failure, &mut steps, &mut kept, &mut None, &mut lapse);
    let next = worked + FAILING;
    assert_eq!(
        pass_told(&config, &mut kept, &mut lapse, next, Ok(held(3.0))).as_deref(),
        Some(
            "a pass is at work, its logs step just ended, but no pass has worked for 11 \
             minutes, so no status is said until one writes it and the watch reads as \
             stopped meanwhile"
        ),
        "the pass after one that failed after its write didn't count from the last \
         pass that worked, or said it had written"
    );
}

// A pass slow after its own write, as under a notice the desktop
// holds, says its own status until eleven minutes after the write
// and none from there. Its steps after the write are the write's
// own, the notices and the report, the clearing's end telling no
// line (round 000506, F7). The
// first step to end then or later hands the journal a line that says the
// pass wrote, and when: said in the words of a pass yet to write, it
// sent its reader looking for a write that had happened.
//
// The pass begins five minutes after the last worked and writes four
// minutes in, as the loop's passes do, so the eleven minutes the line
// says are the write's alone: twenty from the pass before, fifteen
// from this one's beginning. A step two seconds short of them says
// the status and no line; one a second short says neither, the
// status being said a second before, and so is asked for a line and
// hands back none (round 000503, F7, F8).
#[test]
fn a_pass_slow_after_its_write_tells_the_journal_it_wrote_and_when() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let config = config_at(dir.path(), Value::Null);
    let worked = Instant::now();
    let last = (held(1.0), worked, worked);
    let began = worked + Duration::from_secs(300);
    let lapse = Lapse::since(worked);
    let mut steps = Steps::begun_beating(&config, Some(&last), mark(began, 0, 0), lapse);
    steps.holds(
        status_under(dir.path()),
        &held(2.0),
        began + Duration::from_secs(240),
    );
    let _ = taken(dir.path());
    let end = 240 + FAILING.as_secs();
    let mut heard = |name: &'static str, secs: u64| {
        let told = steps.ended_at(name, mark(began, secs, 0));
        (told, taken(dir.path()).is_some())
    };
    let line = "a pass is at work, its report step just ended, 11 minutes after it wrote \
                its status, so the status isn't said again until the pass ends and the \
                watch reads as stopped meanwhile";
    assert_eq!(
        [
            heard("written", end - 2),
            heard("notices", end - 1),
            heard("report", end),
        ],
        [(None, true), (None, false), (Some(line.to_owned()), false),],
        "a pass slow after its write didn't say its status two seconds short of the \
         heartbeat's end, or told the journal a second short of it, or not as a step \
         ended at it, or not that it wrote and when, or said a status then"
    );
}

// The loop's own beat, between passes, is stamped by the wall's clock
// as it is said, as a pass's is: stamped by the clock read at the
// loop's top, before its reads of the history, it lagged by however
// long those took, or by a sleep that fell between (round 000500, F3,
// F10, F12, F19). The beat takes no clock now, which is what holds
// that; this holds only that it reads the wall's and says the status
// it was handed (round 000503, F10).
#[test]
fn the_loops_own_beat_is_stamped_by_the_walls_clock_as_it_is_said() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let config = config_at(dir.path(), Value::Null);
    let (mut status, before) = (held(1.0), crate::time::now());
    beat(&config, &mut status);
    let heard = said(dir.path()).expect("the loop's beat said no status");
    assert!(
        stamped_since(heard.0, before) && heard.1 == "on hold",
        "the loop's beat wasn't the status it held under the wall's clock: {heard:?}"
    );
}

// The loop begins a pass with the status it last wrote: the pass says
// it at once and counts its steps' beats from its own beginning.
#[test]
fn a_pass_the_loop_begins_says_the_status_then_and_as_its_steps_end() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let config = config_at(dir.path(), Value::Null);
    let now = Instant::now();
    let last = (held(1.0), now, now);
    let mut steps = Steps::begun_beating(&config, Some(&last), mark(now, 0, 0), Lapse::since(now));
    assert!(
        taken(dir.path()).is_some(),
        "a pass the loop began said no status as it began"
    );
    let began = steps.began.at;
    let told = steps.ended_at("logs", mark(began, 29, 0));
    assert_eq!(
        (taken(dir.path()), told),
        (None, None),
        "a step within half a minute of the pass's beginning said the status again, or \
         told the journal of a silence"
    );
    let told = steps.ended_at("picture", mark(began, 30, 0));
    assert!(
        taken(dir.path()).is_some() && told.is_none(),
        "a step half a minute after the pass's beginning said no status, or told the \
         journal of a silence"
    );
}

// The pass's steps hold a hold's status as the one last written, and
// the pass reads its figures as of a clock months before the wall's.
// The status it writes is stamped by the wall's clock as it is
// written, as every beat is, not by the clock the pass was handed:
// stamped as the pass began, or by that plus how long the pass had
// run awake, a pass a sleep or a slow read fell inside stepped the
// heartbeat back past the beats said inside it, and read to the shell
// as silent on arrival. The pass here runs inside a few milliseconds,
// so this holds the stamp to the wall's clock and not to the moment
// of the write. A step that ends half a minute after the
// write says the pass's own status again: the one from before it,
// said then, took the figures back to the pass before. The steps
// begin long after the write, so a write counted as the pass's
// beginning leaves that step owing nothing (round 000500, F9).
#[test]
fn a_pass_that_has_written_says_its_own_status_again_stamped_as_it_wrote() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let config = config_at(dir.path(), Value::Null);
    let (mut writer, mut desk, hub) = (Writer::new(), Quiet, Hub::new(0));
    let told = Told {
        writer: &mut writer,
        desk: &mut desk,
        hub: &hub,
    };
    let (began, before) = (Instant::now() + FAILING, crate::time::now());
    let mut steps = Steps::begun_at(mark(began, 0, 0));
    steps.holds(status_under(dir.path()), &held(1.0), began);
    let mut kept = crate::picture::Kept::default();
    let shown = pass(
        &History::memory(),
        &config,
        told,
        &mut kept,
        NOW,
        &mut steps,
    )
    .expect("the pass ends");
    let written = taken(dir.path()).expect("the pass wrote no status");
    assert!(
        stamped_since(written.0, before)
            && (shown.heartbeat - written.0).abs() < 0.001
            && written.1 != "on hold",
        "a pass's status wasn't its own, stamped by the wall's clock as it was written \
         (the pass read its figures as of {NOW}): {written:?}, kept as {}",
        shown.heartbeat
    );
    let wrote = crate::time::now();
    let _ = steps.ended_at("cleared", mark(Instant::now(), 31, 0));
    let again = said(dir.path())
        .expect("a step that ended half a minute after the pass wrote said no status");
    assert!(
        again.1 == written.1 && stamped_since(again.0, wrote),
        "what that step said wasn't the pass's own status under the wall's clock: \
         {again:?} after {written:?}"
    );
}

// A pass that worked keeps its status with when it was last said, the
// write or a beat after it, so the next beat between passes comes half
// a minute after that: counted from the end of the clearing, a pass
// whose last steps took most of half a minute left most of a minute
// between two beats. The pass is kept as having worked when its
// clearing ended, which is where the loop counts the heartbeat's end
// from. With nothing said inside the pass, the next beat counts from
// the clearing's end too
// (`a_cleared_pass_lets_go_of_the_last_status_inside_its_step`).
#[test]
fn a_pass_that_ends_counts_its_next_beat_from_when_its_status_was_last_said() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let began = Instant::now();
    let last_said = began + Duration::from_secs(5);
    let mut steps = Steps::begun_at(mark(began, 0, 0));
    steps.holds(status_under(dir.path()), &held(1.0), last_said);
    let mut kept = None;
    steps.cleared(&mut kept, (), Mark::now);
    let ((), said_at, worked_at) = kept.expect("the pass's status wasn't kept");
    assert!(
        said_at == last_said && worked_at >= steps.last.at && worked_at != said_at,
        "a pass that ended didn't keep when its status was last said, or kept it as \
         having worked before its clearing ended"
    );
}

// A pass that fails said the status as it began and as its steps
// ended, and the loop counts its next beat from the last of those:
// left at the loop's own last beat, the loop said the status again a
// tenth of a second after the pass, sooner than the half minute. When
// a pass last worked stays as it was.
#[test]
fn a_pass_that_fails_counts_the_next_beat_from_the_last_it_said() {
    let began = Instant::now();
    let last_said = began + Duration::from_secs(40);
    let mut steps = Steps::begun_at(mark(began, 0, 0));
    steps.holds(PathBuf::new(), &held(1.0), last_said);
    let mut kept = Some(((), began, began));
    let start = ended(
        Err("a case's failure".into()),
        &mut steps,
        &mut kept,
        &mut None,
        &mut Lapse::since(began),
    );
    assert!(
        start.is_none() && kept == Some(((), last_said, began)),
        "a pass that failed didn't hand back when it last said the status, or moved \
         when a pass last worked"
    );
}

// The time left to a beat counts down from when the status was last
// said and stops at nothing, and the loop's wait ends with it: capped
// at half a minute from when the wait began, the wake came up to half
// a minute late. Once no pass has worked for as long as the heartbeat
// goes on, none is owed, and the wait is a whole half minute, not the
// least there is: asked as nothing left, the loop spun.
#[test]
fn the_loop_wakes_for_a_beat_half_a_minute_after_the_last() {
    let secs = Duration::from_secs;
    let left = |said: u64| until_beat(secs(said), secs(said));
    assert_eq!(
        [left(0), left(20), left(30), left(45)],
        [secs(30), secs(10), secs(0), secs(0)],
        "the time left to a beat didn't count down from when the status was last said"
    );
    assert_eq!(
        [
            until_beat(secs(700), FAILING.saturating_sub(secs(1))),
            until_beat(secs(700), FAILING)
        ],
        [secs(0), HEARTBEAT],
        "a beat wasn't owed while a pass worked within as long as the heartbeat goes \
         on, or was once none had"
    );
    // What the loop asks of the status it last wrote: a whole half
    // minute with none written yet, the time left from when it was
    // said, and a whole half minute once the pass that wrote it worked
    // as long ago as the heartbeat goes on, though it was said since.
    let now = Instant::now();
    let said_since = ((), now + FAILING.saturating_sub(secs(5)), now);
    assert_eq!(
        [
            until_next::<()>(None, now),
            until_next(Some(&((), now, now)), now + secs(20)),
            until_next(Some(&said_since), now + FAILING)
        ],
        [HEARTBEAT, secs(10), HEARTBEAT],
        "the loop didn't ask the time left to a beat of the status it last wrote"
    );
    let refresh = Refresh {
        waiting: Vec::new(),
        owed: Vec::new(),
        until: Instant::now(),
    };
    let wait = |beat: Duration| wait_for(&[], &refresh, false, Instant::now(), secs(0), beat);
    assert_eq!(
        [wait(secs(30)), wait(secs(10)), wait(secs(0))],
        [secs(30), secs(10), Duration::from_millis(100)],
        "the loop's wait didn't end as a beat falls due"
    );
}
