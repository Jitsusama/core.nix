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
use super::{Beat, FAILING, HEARTBEAT, Refresh, Steps, Told, beat, ended, pass, wait_for};
use crate::history::History;
use crate::interface::Hub;
use crate::status::{Writer, held};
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
        steps.ended_at(name, mark(began, secs, 0));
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
// after it does, the write and eleven minutes past it included: asked
// of the beat, which the write lays anew, a pass slow after its write
// told the journal twice, the second time that none had written (round
// 000500, F4, F13). No step that says the status hands back a line.
#[test]
fn a_step_says_no_status_once_no_pass_has_worked_for_as_long_as_the_heartbeat_goes_on() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let config = config_at(dir.path(), Value::Null);
    let worked = Instant::now();
    // Said again by the loop five minutes after its pass worked.
    let last = (held(1.0), worked + Duration::from_secs(300), worked);
    let began = worked + FAILING.saturating_sub(Duration::from_secs(31));
    let mut steps = Steps::begun_beating(&config, Some(&last), mark(began, 0, 0));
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
             minutes, so the status isn't said again until one writes it and the watch \
             reads as stopped meanwhile"
        ),
        "the first step to end past the heartbeat's end didn't hand the journal its line"
    );
    assert_eq!(
        steps.ended_at("detect", mark(began, 200, 0)),
        None,
        "a pass told the journal twice that it says no status"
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
    assert_eq!(
        steps.ended_at("cleared", mark(began, 2 * FAILING.as_secs() + 30, 0)),
        None,
        "a pass that told the journal before its write told it again after, as slow \
         after the write as the heartbeat goes on"
    );
}

// A pass that begins once no pass has worked for as long as the
// heartbeat goes on holds no status to say, and is the pass a reader
// of the journal most needs word of: the one after a slow pass that
// failed, at work while the shell reads the watch as stopped and the
// unit's last line is the failure's. Its first step to end hands the
// journal its line, and none after: told through the beat, which such
// a pass doesn't hold, it told nothing (round 000500, F2, F8, F14). A
// start, or a first pass, has no pass before it to count from and
// tells nothing.
#[test]
fn a_pass_begun_past_the_heartbeats_end_tells_the_journal_as_its_first_step_ends() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let config = config_at(dir.path(), Value::Null);
    let worked = Instant::now();
    let last = (held(1.0), worked, worked);
    let began = worked + FAILING + Duration::from_secs(60);
    let mut steps = Steps::begun_beating(&config, Some(&last), mark(began, 0, 0));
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
                 minutes, so the status isn't said again until one writes it and the watch \
                 reads as stopped meanwhile"
            ),
            None
        ],
        "a pass begun past the heartbeat's end didn't tell the journal as its first \
         step ended, or told it again"
    );
    let mut first = Steps::begun_beating(&config, None, mark(began, 0, 0));
    assert_eq!(
        first.ended_at("logs", mark(began, 2 * FAILING.as_secs(), 0)),
        None,
        "a pass with none before it told the journal that none had worked for long"
    );
}

// A pass slow after its own write, as under a notice the desktop holds
// or a clearing that faults its picture back from swap, says its own
// status until eleven minutes after the write and none from there. The
// first step to end then or later hands the journal a line that says the
// pass wrote, and when: said in the words of a pass yet to write, it
// sent its reader looking for a write that had happened.
#[test]
fn a_pass_slow_after_its_write_tells_the_journal_it_wrote_and_when() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let began = Instant::now();
    let mut steps = Steps::begun_at(mark(began, 0, 0));
    let wrote = began + Duration::from_secs(10);
    steps.holds(status_under(dir.path()), &held(1.0), wrote);
    let short = FAILING.as_secs() + 9;
    assert_eq!(
        [
            steps.ended_at("notices", mark(began, short, 0)).as_deref(),
            steps
                .ended_at("report", mark(began, short + 1, 0))
                .as_deref(),
            steps
                .ended_at("cleared", mark(began, short + 600, 0))
                .as_deref()
        ],
        [
            None,
            Some(
                "a pass is at work, its report step just ended, 11 minutes after it wrote \
                 its status, so the status isn't said again until the pass ends and the \
                 watch reads as stopped meanwhile"
            ),
            None
        ],
        "a pass slow after its write told the journal a second short of the heartbeat's \
         end, or not as a step ended at it, or not that it wrote, or twice"
    );
}

// The loop's own beat, between passes, is stamped by the wall's clock
// as it is said, as a pass's is: stamped by the clock read at the
// loop's top, before its reads of the history, it lagged by however
// long those took, or by a sleep that fell between (round 000500, F3,
// F10, F12, F19).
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
    let mut steps = Steps::begun_beating(&config, Some(&(held(1.0), now, now)), mark(now, 0, 0));
    assert!(
        taken(dir.path()).is_some(),
        "a pass the loop began said no status as it began"
    );
    let began = steps.began.at;
    steps.ended_at("logs", mark(began, 29, 0));
    assert_eq!(
        taken(dir.path()),
        None,
        "a step within half a minute of the pass's beginning said the status again"
    );
    steps.ended_at("picture", mark(began, 30, 0));
    assert!(
        taken(dir.path()).is_some(),
        "a step half a minute after the pass's beginning said no status"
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
    steps.ended_at("cleared", mark(Instant::now(), 31, 0));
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
    steps.cleared(&mut kept, ());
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
