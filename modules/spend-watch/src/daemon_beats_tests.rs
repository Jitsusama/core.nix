//! The heartbeat while a pass works, and the wait for the next. A pass
//! wrote no status until it ended, and the loop woke for a beat by a
//! tick of its own phase, so beats came up to a minute apart and a pass
//! of much over a minute read as a watch that stopped to the readers
//! that give it two minutes of silence: the shell, and the agents'
//! daemon (its keeper's word of 15 December). The status last written
//! is said again as a pass begins and as a step of it ends half a
//! minute after the last; the pass's own once it has written; and the
//! loop wakes half a minute after the last.

use super::first_pass_tests::mark;
use super::rent_tests::{Quiet, config_at, file_written};
use super::{Beat, FAILING, HEARTBEAT, Refresh, Steps, Told, pass, until_beat, wait_for};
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

// The status last written is a hold's, stamped at the first second,
// so one said again reads «on hold» under a later heartbeat. A step
// that ends 29 seconds after the last beat says nothing and one that
// ends at 30 does; the next is counted from that beat, not from the
// pass's beginning.
#[test]
fn a_step_that_ends_half_a_minute_after_the_last_beat_says_the_status_again() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let began = Instant::now();
    let mut steps = Steps::begun_at(mark(began, 0, 0));
    steps.beats(status_under(dir.path()), &held(1.0), began);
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
        first.0 > 1.0 && first.1 == "on hold",
        "what a step said wasn't the status last written under a new heartbeat: {first:?}"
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
    let now = Instant::now();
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
        written.0 > 1.0 && written.1 == "on hold" && beat.at == within,
        "a pass didn't say the status last written under a new heartbeat as it began, \
         or didn't count its next beat from then: {written:?}"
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
#[test]
fn a_step_says_no_status_once_no_pass_has_worked_for_as_long_as_the_heartbeat_goes_on() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let config = config_at(dir.path(), Value::Null);
    let worked = Instant::now();
    let last = (held(1.0), worked, worked);
    let began = worked + FAILING.saturating_sub(Duration::from_secs(31));
    let mut steps = Steps::begun_at(mark(began, 0, 0));
    steps.beat = Beat::begun(&config, Some(&last), began);
    let taken = |dir: &Path| {
        let heard = said(dir);
        if heard.is_some() {
            std::fs::remove_file(status_under(dir)).expect("the status is taken away");
        }
        heard
    };
    assert!(
        taken(dir.path()).is_some(),
        "a pass begun short of the heartbeat's end said no status as it began"
    );
    steps.ended_at("logs", mark(began, 30, 0));
    assert!(
        taken(dir.path()).is_some(),
        "a step that ended a second short of the heartbeat's end said no status"
    );
    steps.ended_at("picture", mark(began, 61, 0));
    assert_eq!(
        taken(dir.path()),
        None,
        "a step said the old status again once no pass had worked for as long as the \
         heartbeat goes on"
    );
    steps.beats(
        status_under(dir.path()),
        &held(2.0),
        began + Duration::from_secs(62),
    );
    steps.ended_at("findings", mark(began, 92, 0));
    assert!(
        taken(dir.path()).is_some(),
        "a step half a minute after the pass wrote its own status didn't say it again"
    );
}

// The pass's steps hold a hold's status as the one last written and
// began five seconds ago. The status the pass writes is stamped as it
// is written, not as the pass began: stamped at its beginning, a long
// pass's status stepped the heartbeat back past the beats said inside
// it, and read to the shell as silent on arrival once the pass took
// over two minutes. A step that ends half a minute after the write
// says the pass's own status again: the one from before it, said
// then, took the figures back to the pass before.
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
    let began = Instant::now()
        .checked_sub(Duration::from_secs(5))
        .expect("the machine has run five seconds");
    let mut steps = Steps::begun_at(mark(began, 0, 0));
    steps.beats(status_under(dir.path()), &held(1.0), Instant::now());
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
    let written = said(dir.path()).expect("the pass wrote no status");
    assert!(
        written.0 >= NOW + 5.0 && shown.heartbeat >= NOW + 5.0 && written.1 != "on hold",
        "a pass's status wasn't its own, stamped as it was written, five seconds and \
         more after the pass began at {NOW}: {written:?}, kept as {}",
        shown.heartbeat
    );
    steps.ended_at("cleared", mark(Instant::now(), 31, 0));
    let again = said(dir.path()).expect("the status was taken away");
    assert!(
        again.1 == written.1 && again.0 > written.0,
        "a step that ended half a minute after the pass wrote didn't say the pass's own \
         status again under a new heartbeat: {again:?} after {written:?}"
    );
}

// A pass that worked keeps its status with when it was last said, the
// write or a beat after it, so the next beat between passes comes half
// a minute after that: counted from the end of the clearing, a pass
// whose last steps took most of half a minute left most of a minute
// between two beats. With nothing said inside the pass, it counts
// from the clearing's end as before
// (`a_cleared_pass_lets_go_of_the_last_status_inside_its_step`).
#[test]
fn a_pass_that_ends_counts_its_next_beat_from_when_its_status_was_last_said() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let began = Instant::now();
    let last_said = began + Duration::from_secs(5);
    let mut steps = Steps::begun_at(mark(began, 0, 0));
    steps.beats(status_under(dir.path()), &held(1.0), last_said);
    let mut kept = None;
    steps.cleared(&mut kept, ());
    let ((), said_at, worked_at) = kept.expect("the pass's status wasn't kept");
    assert!(
        said_at == last_said && worked_at >= began,
        "a pass that ended didn't keep when its status was last said, or when it worked"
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
