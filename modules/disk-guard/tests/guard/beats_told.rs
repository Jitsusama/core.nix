//! What the beats couldn't measure of a disk, as the journal is told
//! of it: by the step that writes next, since no beat tells.

use crate::daemon::{CALM, tick};
use crate::unmeasured::Does::{Beats, Goes, Steps};
use crate::unmeasured::{measures_said, said_through};
use crate::weighed::stepped_as_its_pass_closes;
use disk_guard::clock::Tick;

/// Set where the case of a pass runs again to say its lines.
const SAYING: &str = "DISK_GUARD_TEST_BEATS_TOLD_SAYS";

// Through a pass only the beats measure, and a beat tells the status
// alone: untold by the step after, a disk that fails its measures
// for part of a pass leaves no line of it or of why.
#[test]
fn an_outage_the_beats_saw_come_and_go_is_said_whole_by_the_next_step() {
    let name = "beats_told::an_outage_the_beats_saw_come_and_go_is_said_whole_by_the_next_step";
    let does = [
        Steps(0.0, 10),
        Beats(0),
        Beats(0),
        Beats(10),
        Steps(5.0, 10),
        Steps(40.0, 10),
        Steps(75.0, 10),
    ];
    let Some(said) = said_through(name, &does) else {
        return;
    };
    let (lasted, again) = (
        "2 beats went unread, the first at ",
        ", and it measures again since ",
    );
    assert!(
        said.len() == 1 && said[0].0 && said[0].1.starts_with(lasted) && said[0].1.contains(again),
        "two beats that couldn't measure a disk, and one that could, weren't said once by \
         the step after, as a warning with their count, their first and that it measures \
         again; or the steps that read on said an outage ended: {said:?}"
    );
}

// A step that fails after a beat did says the outage as it begins,
// and the beat's failure is that outage's: dated from the step, it
// is said younger than the status says the disk unmeasured.
#[test]
fn a_beat_that_failed_before_a_step_did_is_counted_in_the_steps_outage() {
    let name = "beats_told::a_beat_that_failed_before_a_step_did_is_counted_in_the_steps_outage";
    let does = [
        Steps(0.0, 10),
        Beats(0),
        Steps(5.0, 0),
        Steps(10.0, 10),
        Steps(40.0, 10),
        Steps(75.0, 10),
    ];
    let Some(said) = said_through(name, &does) else {
        return;
    };
    let again = " measures again: 1 step and 1 beat went unread, the first at ";
    assert!(
        said.len() == 2
            && said[0] == (true, "it is held as last measured".to_owned())
            && !said[1].0
            && said[1].1.contains(again),
        "a beat and then a step that couldn't measure a disk weren't said once as the \
         outage began and once, with both counted, when the disk had measured on for a \
         minute: {said:?}"
    );
}

// A device that goes fails its beats first, and the step that then
// finds its folder gone holds no outage of it to say.
#[test]
fn what_the_beats_missed_of_a_disk_watched_no_longer_is_said_as_it_goes() {
    let name = "beats_told::what_the_beats_missed_of_a_disk_watched_no_longer_is_said_as_it_goes";
    let does = [Steps(0.0, 10), Beats(0), Goes, Steps(5.0, 10)];
    let Some(said) = said_through(name, &does) else {
        return;
    };
    let (lasted, gone) = ("1 beat went unread, at ", ", and it is watched no longer");
    assert!(
        said.len() == 1 && said[0].0 && said[0].1.starts_with(lasted) && said[0].1.ends_with(gone),
        "a beat that couldn't measure a disk watched no longer by the next step wasn't \
         said once, as a warning, with that the disk is watched no longer: {said:?}"
    );
}

// A pass that runs for hours ends with the beats' word standing.
// Dated by the steps alone, the outage is said to begin where the
// next step's own measure fails: `disk-guard status` says the disk
// unmeasured for two hours and the journal that it has just begun.
#[test]
fn beats_failing_as_a_pass_ends_begin_the_outage_the_next_steps_go_on_in() {
    if std::env::var(SAYING).is_ok() {
        let (_home, mut guard, _) = stepped_as_its_pass_closes(false, None);
        let (wall, monotonic) = (tick().wall + 5.0, tick().monotonic + 5.0);
        let next = Tick {
            wall,
            monotonic,
            ..tick()
        };
        guard.step(&next, &CALM).unwrap();
        return;
    }
    let case = "beats_told::beats_failing_as_a_pass_ends_begin_the_outage_the_next_steps_go_on_in";
    let said = measures_said(&crate::said_in(case, SAYING, "1"));
    let (held, lasted) = ("it is held as last measured, ", " went unread, ");
    let counted = |told: &str| told.contains(" beat went unread, at ") || told.contains(" beats ");
    assert!(
        said.len() == 1
            && said[0].0
            && said[0].1.starts_with(held)
            && said[0].1.contains(lasted)
            && counted(&said[0].1),
        "a disk no beat could measure as its pass ended wasn't said once as the pass's \
         step wrote, as an outage begun at the beats' first failure, or the next step's \
         own failed measure said it as beginning: {said:?}"
    );
}
