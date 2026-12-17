//! What the beats couldn't measure of a disk, as the journal is told
//! of it: by the step that writes next, since no beat tells.

use crate::daemon::{CALM, tick};
use crate::unmeasured::Does::{self, Beats, Goes, Leaves, Steps, Unwritten};
use crate::unmeasured::{all_said_through, held, measures_said, said_through};
use crate::weighed::{said_of_failed, stepped_as_its_pass_closes};
use disk_guard::clock::Tick;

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
        // A minute on from the first step that could end an outage
        // left open, which reads after the one that tells.
        Steps(40.0, 10),
        Steps(105.0, 10),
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
// finds its folder gone holds no outage of it to say. The line of
// what the beats missed says the disk went, and no other does.
#[test]
fn what_the_beats_missed_of_a_disk_watched_no_longer_is_said_as_it_goes() {
    let name = "beats_told::what_the_beats_missed_of_a_disk_watched_no_longer_is_said_as_it_goes";
    let does = [Steps(0.0, 10), Beats(0), Goes, Steps(5.0, 10)];
    let Some(all) = all_said_through(name, &does) else {
        return;
    };
    let said = measures_said(&all);
    let goings = all
        .lines()
        .filter(|line| line.contains(" watched no longer"));
    let (lasted, gone) = ("1 beat went unread, at ", ", and it is watched no longer");
    assert!(
        said.len() == 1 && said[0].0 && said[0].1.starts_with(lasted) && said[0].1.ends_with(gone),
        "a beat that couldn't measure a disk watched no longer by the next step wasn't \
         said once, as a warning, with that the disk is watched no longer: {said:?}"
    );
    assert_eq!(
        goings.count(),
        1,
        "its going was said in a second line: {all}"
    );
}

// A disk another answers in the place of leaves the watch as one
// whose folder went does, but its place is watched still, by the
// other: said to hold no folder of the guard's, a place the status
// goes on showing read as one left unguarded, and nothing said that
// a disk is watched there.
#[test]
fn a_disk_another_answers_in_the_place_of_is_said_to_give_way_to_it() {
    let name = "beats_told::a_disk_another_answers_in_the_place_of_is_said_to_give_way_to_it";
    let does = [Steps(0.0, 10), Leaves, Steps(5.0, 10), Steps(10.0, 10)];
    let Some(all) = all_said_through(name, &does) else {
        return;
    };
    let told = |words: &str| all.lines().filter(|line| line.contains(words)).count();
    let gave = " is watched no longer: another disk answers there now, and is watched in \
                its place";
    assert_eq!(
        (
            told(" watched no longer"),
            told(gave),
            told(" again: a folder")
        ),
        (1, 1, 0),
        "a disk another took the place of, with nothing of it failing, wasn't said \
         once to be watched no longer with another watched in its place, or its place \
         was said to be watched again: {all}"
    );
}

// A pass that runs for hours ends with the beats' word standing.
// Dated by the steps alone, the outage is said to begin where the
// next step's own measure fails: `disk-guard status` says the disk
// unmeasured for two hours and the journal that it has just begun.
// The line counts the measures that failed through the pass's step,
// the pass's own among them, and the next step's joins without one.
#[test]
fn beats_failing_as_a_pass_ends_begin_the_outage_the_next_steps_go_on_in() {
    let case = "beats_told::beats_failing_as_a_pass_ends_begin_the_outage_the_next_steps_go_on_in";
    let (home, mut guard, _, failed) = stepped_as_its_pass_closes(false, None);
    let (wall, monotonic) = (tick().wall + 5.0, tick().monotonic + 5.0);
    let next = Tick {
        wall,
        monotonic,
        ..tick()
    };
    guard.step(&next, &CALM).unwrap();
    // A step that read would add no line either.
    assert!(
        held(&home.status()).1.is_some(),
        "the step after the pass measured its disk, so it went on in no outage: {}",
        home.status()
    );
    let Some((said, counted)) = said_of_failed(case, failed) else {
        return;
    };
    let began = format!("it is held as last measured, {counted}");
    assert!(
        said.len() == 1 && said[0].0 && said[0].1.starts_with(&began),
        "a disk no beat could measure as its pass ended wasn't said once as the pass's \
         step wrote, as an outage begun at the beats' first failure that counts each \
         measure that failed through that step, {counted:?}, or the next step's own \
         failed measure said it as beginning: {said:?}"
    );
}

// The beats' word is news to the journal alone: a step whose status
// says nothing new writes none, and tells it all the same.
#[test]
fn what_the_beats_missed_is_said_by_a_step_that_writes_no_status() {
    let name = "beats_told::what_the_beats_missed_is_said_by_a_step_that_writes_no_status";
    let does = [
        Steps(0.0, 10),
        Steps(5.0, 10),
        Beats(0),
        Beats(10),
        Unwritten(10.0, 10),
    ];
    let Some(said) = said_through(name, &does) else {
        return;
    };
    assert!(
        said.len() == 1 && said[0].0 && said[0].1.contains(", and it measures again since "),
        "a beat that couldn't measure a disk, and one that could, weren't said as a \
         warning by a step that found nothing new to write in its status: {said:?}"
    );
}

// A device that fails its measures and then loses its folder goes
// with its outage open. The beats that failed since the last write
// are that outage's: said by the step's write, one going read as two.
#[test]
fn a_disk_that_goes_unmeasured_counts_what_its_beats_missed_in_its_going() {
    let name = "beats_told::a_disk_that_goes_unmeasured_counts_what_its_beats_missed_in_its_going";
    let does = [
        Steps(0.0, 10),
        Steps(5.0, 0),
        Beats(0),
        Goes,
        Steps(10.0, 10),
    ];
    let Some(gone) = goings(name, &does) else {
        return;
    };
    let counted = ", with failures still open: unmeasured still, 1 step and 1 beat went unread, ";
    assert!(
        gone.len() == 1 && gone[0].contains(counted),
        "a disk that went with its measure failing wasn't said to go in one line, with \
         the beat that failed since the last write counted in its outage: {gone:?}"
    );
}

/// The lines a guard's process says of a disk watched no longer as
/// it does each of `does` in the case `named`. None in the process
/// that does them.
fn goings(named: &str, does: &[Does]) -> Option<Vec<String>> {
    let gone = |line: &&str| line.contains(" watched no longer");
    let said = all_said_through(named, does)?;
    Some(said.lines().filter(gone).map(str::to_owned).collect())
}

/// Whether `gone` is one line that says its disk went as `how`, with
/// a step and a beat that failed counted in its outage.
fn went_as(gone: &[String], how: &str) -> bool {
    went_with(gone, how, "1 step and 1 beat")
}

/// Whether `gone` is one line that says its disk went as `how`, with
/// the measures that failed in its outage `counted` so.
fn went_with(gone: &[String], how: &str, counted: &str) -> bool {
    let said = format!(", with failures still open: {how}, {counted} went unread, ");
    gone.len() == 1 && gone[0].contains(&said)
}

// A beat that reads with none failing since the step's last write
// is in no record of what the beats missed, and the status says its
// disk measured: a going that asked that record alone said a disk
// the beats had read since its step's failure as unmeasured still.
#[test]
fn a_disk_a_beat_measured_after_a_step_couldnt_goes_as_measuring() {
    let name = "beats_told::a_disk_a_beat_measured_after_a_step_couldnt_goes_as_measuring";
    let does = [
        Steps(0.0, 10),
        Steps(5.0, 0),
        Beats(10),
        Goes,
        Steps(10.0, 10),
    ];
    let Some(gone) = goings(name, &does) else {
        return;
    };
    assert!(
        went_with(&gone, "measuring it", "1 step"),
        "a disk a beat measured after its step couldn't, with no beat failing since, \
         wasn't said to go measuring, with its step counted: {gone:?}"
    );
}

// The beats' row keeps the measure that read its room through a
// beat that fails after: read as the last heard of the disk, a beat
// that failed after one that read left it going as measuring.
#[test]
fn a_disk_a_beat_couldnt_measure_after_one_could_goes_unmeasured_still() {
    let name = "beats_told::a_disk_a_beat_couldnt_measure_after_one_could_goes_unmeasured_still";
    let does = [
        Steps(0.0, 10),
        Steps(5.0, 0),
        Beats(10),
        Beats(0),
        Goes,
        Steps(10.0, 10),
    ];
    let Some(gone) = goings(name, &does) else {
        return;
    };
    assert!(
        went_as(&gone, "unmeasured still"),
        "a disk a beat couldn't measure after one that could, both since its step \
         couldn't, wasn't said to go unmeasured still, with its step and its beat \
         counted: {gone:?}"
    );
}

/// A lookup that answers each path as the disk after its own: what
/// every place says once the disk a guard watched there has left it
/// and the folder left behind is the disk's beneath.
pub(crate) fn elsewhere() -> disk_guard::pool::Lookup {
    std::sync::Arc::new(|path| disk_guard::pool::pool(path).map(|disk| disk.wrapping_add(1)))
}

// The beats measure a place, and a place its disk has left answers
// as the disk beneath: heeded as the gone disk's, a beat's read there
// had a disk that failed and was unmounted go as measuring.
#[test]
fn a_disk_that_left_its_place_goes_unmeasured_still_whatever_a_beat_reads_there() {
    let name = "beats_told::\
                a_disk_that_left_its_place_goes_unmeasured_still_whatever_a_beat_reads_there";
    let does = [
        Steps(0.0, 10),
        Steps(5.0, 0),
        Leaves,
        Beats(10),
        Steps(10.0, 10),
    ];
    let Some(gone) = goings(name, &does) else {
        return;
    };
    assert!(
        went_with(&gone, "unmeasured still", "1 step"),
        "a disk whose step couldn't measure it, gone from its place before a beat read \
         what answers there, wasn't said to go unmeasured still, with its step \
         counted: {gone:?}"
    );
}

// The beats' record of what they missed is a word of the place as
// their row is: a read it holds, of the folder left behind, made
// after a beat of the disk itself failed, had the disk go as
// measuring where no step's failure stood, its own last measure
// having failed.
#[test]
fn a_disk_gone_from_its_place_goes_unmeasured_still_whatever_the_beats_record_says() {
    let name = "beats_told::\
                a_disk_gone_from_its_place_goes_unmeasured_still_whatever_the_beats_record_says";
    let does = [
        Steps(0.0, 10),
        Steps(5.0, 0),
        Steps(10.0, 10),
        Beats(0),
        Leaves,
        Beats(10),
        Steps(15.0, 10),
    ];
    let Some(gone) = goings(name, &does) else {
        return;
    };
    assert!(
        went_as(&gone, "unmeasured still"),
        "a disk whose last measure, a beat's, failed, gone from its place before a \
         beat read what answers there, wasn't said to go unmeasured still, with its \
         step and its beat counted: {gone:?}"
    );
}

// A step's write joins what the beats missed to its disk's outage,
// with whether the status goes on saying the disk unmeasured: joined
// as beats whose last read, a disk whose beat and whose step after
// it both failed went as measuring.
#[test]
fn a_disk_a_step_couldnt_measure_after_a_beat_couldnt_goes_unmeasured_still() {
    let name =
        "beats_told::a_disk_a_step_couldnt_measure_after_a_beat_couldnt_goes_unmeasured_still";
    let does = [
        Steps(0.0, 10),
        Beats(0),
        Steps(5.0, 0),
        Goes,
        Steps(10.0, 10),
    ];
    let Some(gone) = goings(name, &does) else {
        return;
    };
    assert!(
        went_as(&gone, "unmeasured still"),
        "a disk whose beat and whose step after it couldn't measure it wasn't said to \
         go unmeasured still, with its step and its beat counted: {gone:?}"
    );
}

// A going says what was last heard of its disk, and this one's last
// word is the beat's, which failed: a join that let a step's read
// outlive a beat's later failure said it as measuring. The case of
// a step that measured after a beat couldn't is the one a join that
// forgot every read fails.
#[test]
fn a_disk_a_beat_couldnt_measure_after_a_step_could_goes_unmeasured_still() {
    let name = "beats_told::a_disk_a_beat_couldnt_measure_after_a_step_could_goes_unmeasured_still";
    let does = [
        Steps(0.0, 10),
        Steps(5.0, 0),
        Steps(10.0, 10),
        Beats(0),
        Goes,
        Steps(15.0, 10),
    ];
    let Some(gone) = goings(name, &does) else {
        return;
    };
    assert!(
        went_as(&gone, "unmeasured still"),
        "a disk whose last measure, a beat's, failed wasn't said to go unmeasured \
         still, with its step and its beat counted: {gone:?}"
    );
}

// A beat that reads after the last that failed is the last heard
// of its disk, and its going says so in one line, with its step and
// its beat counted. The row the beats keep says that read here; the
// crate's case of a disk whose last beat read holds the record's own
// word of it, where no row says it.
#[test]
fn a_disk_a_beat_measured_after_one_couldnt_goes_as_measuring() {
    let name = "beats_told::a_disk_a_beat_measured_after_one_couldnt_goes_as_measuring";
    let does = [
        Steps(0.0, 10),
        Steps(5.0, 0),
        Beats(0),
        Beats(10),
        Goes,
        Steps(10.0, 10),
    ];
    let Some(gone) = goings(name, &does) else {
        return;
    };
    assert!(
        went_as(&gone, "measuring it"),
        "a disk a beat measured after one that couldn't wasn't said to go measuring, \
         with its step and its beat counted: {gone:?}"
    );
}

// A step that measures a disk tells what its beats missed as it
// writes, and they join the outage its own failure opened: joined
// as the last heard, the step's read was forgotten by its own write.
#[test]
fn a_disk_a_step_measured_after_a_beat_couldnt_goes_as_measuring() {
    let name = "beats_told::a_disk_a_step_measured_after_a_beat_couldnt_goes_as_measuring";
    let does = [
        Steps(0.0, 10),
        Steps(5.0, 0),
        Beats(0),
        Steps(10.0, 10),
        Goes,
        Steps(15.0, 10),
    ];
    let Some(gone) = goings(name, &does) else {
        return;
    };
    assert!(
        went_as(&gone, "measuring it"),
        "a disk a step measured after a beat couldn't wasn't said to go measuring, \
         with its step and its beat counted: {gone:?}"
    );
}

// The line a day on is the one a reader who missed the first finds:
// counting the steps alone, it left out the beats its date is from.
#[test]
fn a_beat_that_failed_is_counted_in_the_line_a_day_on() {
    let name = "beats_told::a_beat_that_failed_is_counted_in_the_line_a_day_on";
    let does = [Steps(0.0, 10), Beats(0), Steps(5.0, 0), Steps(86_410.0, 0)];
    let Some(said) = said_through(name, &does) else {
        return;
    };
    let on = "it is held as last measured, 2 steps and 1 beat unmeasured since ";
    assert!(
        said.len() == 2
            && said[0] == (true, "it is held as last measured".to_owned())
            && said[1].0
            && said[1].1.starts_with(on),
        "a beat and two steps that couldn't measure a disk weren't said as the outage \
         began and once more a day on, with the beat counted beside the steps: {said:?}"
    );
}
