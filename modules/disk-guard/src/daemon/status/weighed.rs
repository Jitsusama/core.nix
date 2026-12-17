//! The cases of how a step's word of a disk and the beats' are
//! weighed, which build a row's moments by hand.

use super::FilesystemStatus;
use crate::band::Band;
use crate::daemon::tests::at;
use crate::daemon::unmeasured::{Aside, Moment, Unmeasured};
use std::path::PathBuf;

/// A status row whose room, `free` of a thousand, was read by the
/// measure at `read`, unmeasured since the first and last at the
/// second of the two measures `failed` gives.
pub(super) fn row(free: u64, read: u32, failed: Option<(u32, u32)>) -> FilesystemStatus {
    let unmeasured = failed.map(|(began, last)| Unmeasured {
        since: f64::from(began),
        why: format!("failed at {last}"),
        aside: None,
        began: at(began),
        last: at(last),
    });
    FilesystemStatus {
        path: PathBuf::from("/"),
        band: Band::Healthy,
        free,
        total: 1000,
        size: 1000,
        used: 1000 - free,
        forecast: None,
        fill_per_hour: None,
        full_at: None,
        nix_floor: None,
        floor_at: None,
        says: String::new(),
        exhausted: false,
        waiting: false,
        held: false,
        unmeasured,
        read: at(read),
    }
}

// A step's write and the beats' are weighed by the order of the
// measures that read each one's room and of those that failed, and
// the newer word stands. Weighed by when the step began, a pass's
// own last measure gave way to an older beat's failure, and a step's
// old failure was written over a beat's newer read.
#[test]
fn a_steps_word_and_a_beats_are_weighed_by_the_order_of_their_measures() {
    let weighed = |mut mine: FilesystemStatus, beat: FilesystemStatus| {
        let news = mine.heeds(&beat, 100.0, None);
        let said = mine.unmeasured.map(|said| (said.since, said.why));
        (mine.free, said, news)
    };
    let why = |last: u32| format!("failed at {last}");
    let failing = || row(400, 50, Some((60, 90)));
    assert_eq!(
        [
            // A pass's last measure, read after a beat's failure.
            weighed(row(500, 95, None), failing()),
            // A step's read in the midst of the beats' outage.
            weighed(row(500, 70, None), failing()),
            // A step's read from before the beats' own.
            weighed(row(500, 40, None), failing()),
            // A beat's read after the step failed.
            weighed(row(500, 5, Some((10, 40))), row(400, 50, None)),
            // And a pass's own read after that beat's.
            weighed(row(500, 95, Some((10, 40))), row(400, 50, None)),
            // A step's failure after a beat read since its outage began.
            weighed(row(500, 5, Some((10, 70))), row(400, 50, None)),
            // An outage both found, with no read between.
            weighed(row(500, 5, Some((30, 70))), row(400, 5, Some((20, 60)))),
            // One a beat read in the midst of, and found again after.
            weighed(row(500, 5, Some((10, 70))), row(400, 50, Some((55, 80)))),
            // Both measured: a beat's read after the step's, and before.
            weighed(row(500, 5, None), row(400, 50, None)),
            weighed(row(500, 60, None), row(400, 50, None)),
            // An outage the step found first, with no read between.
            weighed(row(500, 5, Some((20, 60))), row(400, 5, Some((30, 70)))),
            // A step's read from before the beats' outage began.
            weighed(row(500, 55, None), failing()),
            // A step's failure between a beat's read and its next failure.
            weighed(row(500, 5, Some((10, 70))), row(400, 50, Some((75, 80)))),
            // A step's failures from before a beat's read, the beats' after.
            weighed(row(500, 5, Some((10, 40))), row(400, 50, Some((60, 90)))),
            // An outage the step found first, its last failure before theirs.
            weighed(row(500, 5, Some((20, 60))), row(400, 5, Some((70, 80)))),
        ],
        [
            (500, None, true),
            (500, Some((90.0, why(90))), false),
            (400, Some((60.0, why(90))), false),
            (400, None, false),
            (500, None, false),
            (400, Some((70.0, why(70))), true),
            (500, Some((20.0, why(70))), false),
            (400, Some((55.0, why(80))), false),
            (400, None, false),
            (500, None, false),
            (500, Some((20.0, why(70))), false),
            (500, Some((60.0, why(90))), false),
            (400, Some((70.0, why(80))), false),
            (400, Some((60.0, why(90))), false),
            (500, Some((20.0, why(80))), false),
        ],
        "a step's word and a beat's aren't weighed by the order of the measures that \
         read each row's room and of those that failed: its free room, since when and \
         why it is unmeasured, and whether the two differ on that"
    );
}

// A step writes more than once, as a pass begins and ends and at
// its own end, each time its own row anew against what the write
// before left the beats: what the first weighed, the second keeps.
// A read in the midst of the beats' outage moves where the outage
// began past that read, or every write after a later failure dates
// it later still; and a row that takes the beats' later failure
// keeps its place, or the write after puts the older reason back.
#[test]
fn a_steps_second_write_keeps_what_its_first_weighed() {
    let twice = |mine: fn() -> FilesystemStatus, beat: FilesystemStatus, later: Option<u32>| {
        let mut written = mine();
        written.heeds(&beat, 100.0, None);
        // A beat that fails again between the two writes.
        if let (Some(later), Some(said)) = (later, written.unmeasured.as_mut()) {
            said.last = at(later);
        }
        let mut again = mine();
        again.heeds(&written, 100.0, None);
        again.unmeasured.map(|said| (said.since, said.why))
    };
    let why = |last: u32| format!("failed at {last}");
    assert_eq!(
        [
            twice(
                || row(500, 70, None),
                row(400, 50, Some((60, 90))),
                Some(95)
            ),
            twice(
                || row(500, 5, Some((20, 60))),
                row(400, 5, Some((30, 70))),
                None
            ),
        ],
        [Some((90.0, why(90))), Some((20.0, why(70)))],
        "a step's second write dates an outage its read came in the midst of later \
         than its first did, after a beat that failed again; or says an older reason \
         than the beats' later failure its first write took"
    );
}

/// A fill of `fill` an hour set aside at the wall's `made`, with
/// its next band `next` seconds on where given.
fn aside(fill: f64, made: f64, next: Option<f64>) -> Aside {
    Aside {
        fill_per_hour: Some(fill),
        next_at: next.map(|next| made + next),
        full_at: None,
        floor_at: Some(900.0),
        made,
    }
}

// A step whose read ended the outage the beats found first begins
// the next with what its own measure said of how the disk fills, as
// of that measure: the beats' own was set aside before a measure
// that read, and counted from the write the next band came later
// by as long as the read is old. Its two hours run from the failure
// that begins the next.
#[test]
fn a_read_in_the_midst_of_the_beats_outage_sets_its_own_fill_aside() {
    let mut mine = row(500, 70, None);
    (mine.fill_per_hour, mine.floor_at) = (Some(36.0), Some(900.0));
    mine.forecast = Some(300.0);
    let mut beat = row(400, 50, Some((60, 90)));
    beat.unmeasured.as_mut().unwrap().aside = Some(aside(12.0, 60.0, None));
    mine.heeds(&beat, 100.0, None);
    assert_eq!(
        (
            mine.unmeasured.and_then(|said| said.aside),
            mine.fill_per_hour,
            mine.floor_at
        ),
        (
            Some(Aside {
                made: 90.0,
                ..aside(36.0, 70.0, Some(300.0))
            }),
            None,
            None
        ),
        "a row whose read ended the beats' first outage keeps the fill they set aside \
         before it, or sets its own aside as of another moment than its read or for \
         two hours from another than the failure after it, or says a fill of a disk \
         it holds unmeasured"
    );
}

// What a step set aside is of the room it read. A row that takes
// the room a beat read since keeps it only of the same disk, and
// its next band only where the beat read it into the same: kept
// whole, the next beat to read said the fill of a disk of another
// size answering there, or the time to a band the disk is in.
#[test]
fn a_steps_fill_set_aside_is_kept_of_the_disk_and_the_band_a_beat_read_since() {
    let kept = |total: u64, band: Band| {
        let mut mine = row(500, 5, Some((60, 70)));
        mine.unmeasured.as_mut().unwrap().aside = Some(aside(36.0, 5.0, Some(300.0)));
        let mut beat = row(400, 50, None);
        (beat.total, beat.band) = (total, band);
        mine.heeds(&beat, 100.0, None);
        mine.unmeasured.and_then(|said| said.aside)
    };
    assert_eq!(
        [
            kept(1000, Band::Healthy),
            kept(1000, Band::Filling),
            kept(2000, Band::Healthy)
        ],
        [
            Some(aside(36.0, 5.0, Some(300.0))),
            Some(aside(36.0, 5.0, None)),
            None
        ],
        "a row that took a beat's newer room didn't keep what its step set aside of \
         the same disk in the same band, or kept the time to its next band of one \
         read into another, or anything of a disk of another size"
    );
}

// A beat's read between two of a step's failures ends the first's
// outage, and the row is dated from the last. What the step set
// aside is dated with it where the beats' row says a fill still:
// left at the first failure, a disk the status said unmeasured for
// seconds lost its fill as one unmeasured for two hours, through
// the pass after. A fill the beats dropped as too old stays as old
// as it was: dated anew, the next beat to read said it again.
#[test]
fn a_steps_fill_set_aside_is_dated_with_the_outage_a_beats_read_began_anew() {
    let dated = |read: u32, fill: Option<f64>| {
        let mut mine = row(500, 5, Some((10, 70)));
        mine.unmeasured.as_mut().unwrap().aside = Some(aside(36.0, 10.0, Some(300.0)));
        let mut beat = row(400, read, None);
        beat.fill_per_hour = fill;
        mine.heeds(&beat, 100.0, None);
        let said = mine.unmeasured.unwrap();
        (said.since, said.aside.map(|aside| aside.made))
    };
    assert_eq!(
        [dated(50, Some(36.0)), dated(8, Some(36.0)), dated(50, None)],
        [(70.0, Some(70.0)), (10.0, Some(10.0)), (70.0, Some(10.0))],
        "a fill a step set aside wasn't dated from the failure its row is, the last \
         after a beat's read between the two; or one no beat read between was dated \
         anew; or one the beats' row says no longer was"
    );
}

// A fill set aside is said again of a disk unmeasured no longer
// than a fill is taken over, counted from the first failure of
// whoever set it aside: a row that never failed says its fill
// through a pass of any length, and one unmeasured for longer has
// nothing said of how it fills now.
#[test]
fn a_fill_set_aside_is_said_for_two_hours_from_the_failure_that_set_it_aside() {
    let said = |made: f64| {
        let mut row = row(500, 5, Some((60, 70)));
        row.unmeasured.as_mut().unwrap().aside = Some(aside(36.0, made, None));
        let room = crate::band::Space {
            total: 1000,
            free: 500,
            btrfs: None,
        };
        let read = Moment {
            wall: 7250.0,
            ..at(100)
        };
        row.measured(&room, &crate::config::Bands::default(), read, None);
        row.fill_per_hour
    };
    assert_eq!(
        [said(50.0), said(49.0)],
        [Some(36.0), None],
        "a fill set aside two hours before the measure that read isn't said again, \
         or one set aside a second earlier is"
    );
}

/// A disk at `/one` that filled by a byte a second to 400 free of
/// its thousand, its room read at the wall's `read`.
fn filling(read: f64) -> crate::daemon::Watched {
    let room = crate::band::Space {
        total: 1000,
        free: 400,
        btrfs: None,
    };
    let mut disk = crate::daemon::tests::watched_at("/one", Band::Healthy, Some(room));
    disk.fill.observe(0.0, 1000);
    disk.fill.observe(600.0, 400);
    disk.read = Moment {
        wall: read,
        ..at(1)
    };
    disk
}

// A row's times are counted from the measure that read its room,
// and its sentence says them from then: a pass's own last read of
// its disk comes long after its step began. Counted from the
// step's beginning the disk was said full a pass's length early,
// and with the sentence alone left there it filled that much later
// than the row's own `full_at`.
#[test]
fn a_row_says_when_it_fills_from_the_measure_that_read_its_room() {
    let home = tempfile::tempdir().unwrap();
    let mut guard = crate::daemon::tests::watching(home.path());
    let mut written = |read: f64| {
        guard.watched.insert(1, filling(read));
        // Said of the guard's own home, as its status is: with
        // none, the words differ by where the case runs.
        let home = guard.home.clone();
        let status = guard.status(100.0);
        let row = status.filesystems[0].clone();
        let (mut again, mut whole) = (row.clone(), status.clone());
        again.heeds(&row, 100.0, home.as_deref());
        // What a step writes is its status with the beats' word
        // taken, the machine's sentence said anew there.
        whole.heeds(&status, 100.0, home.as_deref());
        (
            row.full_at,
            [row.says, again.says],
            [status.says, whole.says],
        )
    };
    let (began, left) = (written(100.0), written(4000.0));
    let (words, whole) = (&began.1[0], &began.2[0]);
    assert_eq!(
        (began.0, left.0, &left.1, &left.2),
        (
            Some(500.0),
            Some(4400.0),
            &[words.clone(), words.clone()],
            &[whole.clone(), whole.clone()]
        ),
        "a row read at the step's beginning isn't said full as long after it as its \
         fill says, or one a pass read later isn't said full as long after that, in \
         the same words, at its write and at the next, and in the machine's sentence \
         before and after the beats' word is taken"
    );
}

// A row read before its step began is told from the step's
// beginning, the later of the two, as where a step that couldn't
// measure takes the room a beat read before it: told from the read,
// the disk was said to fill as far off as it was then.
#[test]
fn a_row_read_before_its_step_began_is_told_from_the_steps_beginning() {
    let mut row = row(500, 40, None);
    row.full_at = Some(500.0);
    assert_eq!(
        (row.written(100.0).full_in, row.written(10.0).full_in),
        (Some(400.0), Some(460.0)),
        "a row read before the step that writes it began isn't told from that step's \
         beginning, or one read after it began isn't told from its read"
    );
}

// A step sets its fill aside as of the measure that read its room,
// and the two hours it is said again for run from the first of its
// measures to fail since: run from the read, one step that failed
// after a pass of two hours left the disk no fill through the pass
// after it, and from the last failure, steps that failed for a day
// kept it.
#[test]
fn a_step_sets_its_fill_aside_as_of_its_read_for_two_hours_from_its_first_failure() {
    let home = tempfile::tempdir().unwrap();
    let mut guard = crate::daemon::tests::watching(home.path());
    let mut disk = filling(4000.0);
    for wall in [9000.0, 9500.0] {
        let tick = crate::clock::Tick {
            wall,
            monotonic: wall,
            suspended: 0.0,
            boot: String::new(),
        };
        disk.measured(&tick, Err(std::io::Error::other("no room read")));
    }
    guard.watched.insert(1, disk);
    let row = guard.status(9500.0).filesystems.remove(0);
    let aside = row.unmeasured.and_then(|said| said.aside);
    assert_eq!(
        aside.map(|aside| (aside.made, aside.full_at, aside.next_at)),
        Some((9000.0, Some(4400.0), Some(4400.0))),
        "a step that couldn't measure a disk twice didn't set its fill aside for two \
         hours from the first of the two, or as of another moment than its last read"
    );
}

// A beat that read after the step's measure failed says how the disk
// fills, and the step that takes its word takes that too, whichever
// of the two read the room last: left as the failed step blanked it,
// a disk written as measured had no fill and no forecast until the
// step after. A forecast made for another band than the row's is
// left out.
#[test]
fn a_row_that_takes_a_beats_read_over_its_own_failure_takes_how_it_fills() {
    let filled = |read: u32, band: Band| {
        let mut mine = row(500, read, Some((10, 40)));
        let mut beat = row(400, 50, None);
        (beat.band, beat.forecast, beat.fill_per_hour) = (band, Some(700.0), Some(36.0));
        (beat.full_at, beat.floor_at) = (Some(800.0), Some(900.0));
        mine.heeds(&beat, 100.0, None);
        let fills = (mine.forecast, mine.fill_per_hour);
        (
            mine.free,
            mine.unmeasured,
            fills,
            mine.full_at,
            mine.floor_at,
        )
    };
    let said = |free: u64, forecast: Option<f64>| {
        let fills = (forecast, Some(36.0));
        (free, None, fills, Some(800.0), Some(900.0))
    };
    assert_eq!(
        [
            // The beat's read is the last, and then the pass's own.
            filled(5, Band::Healthy),
            filled(95, Band::Healthy),
            // And where the beat read another band.
            filled(5, Band::NearlyFull),
            filled(95, Band::NearlyFull),
        ],
        [
            said(400, Some(700.0)),
            said(500, Some(700.0)),
            said(400, Some(700.0)),
            said(500, None),
        ],
        "a row that failed before a beat read doesn't say the disk measured with the \
         room read last and the fill and the times to full and to Nix's floor the beat \
         said, with its forecast where both stand in one band"
    );
}

// Where both measured, a beat's newer read moves the room alone. How
// the disk fills stays what the step worked out from its own measure:
// a beat only counts the last write's forecast down, and a forecast
// made for another band than the one taken no longer holds.
#[test]
fn a_row_that_takes_a_beats_newer_room_keeps_how_its_own_measure_said_it_fills() {
    let took = |band: Band| {
        let (mut mine, mut beat) = (row(500, 5, None), row(400, 50, None));
        (mine.forecast, mine.fill_per_hour) = (Some(700.0), Some(36.0));
        (beat.band, beat.forecast, beat.fill_per_hour) = (band, Some(650.0), Some(12.0));
        mine.heeds(&beat, 100.0, None);
        (mine.free, mine.band, mine.forecast, mine.fill_per_hour)
    };
    assert_eq!(
        [took(Band::Healthy), took(Band::NearlyFull)],
        [
            (400, Band::Healthy, Some(700.0), Some(36.0)),
            (400, Band::NearlyFull, None, Some(36.0)),
        ],
        "a measured row that took a beat's newer room didn't keep the fill its own \
         measure worked out, or kept a forecast made for another band"
    );
}

// No clock is weighed: a step's is its tick's and a beat's the
// wall's, and either may be set back between two measures. A read
// made later stands over one whose clock said a later time.
#[test]
fn a_clock_set_back_between_two_measures_misorders_nothing() {
    let set_back = |read: u32| Moment {
        wall: f64::from(1000 - read),
        ..at(read)
    };
    let took = |stepped: u32, beaten: u32| {
        let (mut mine, mut beat) = (row(500, stepped, None), row(400, beaten, None));
        (mine.read, beat.read) = (set_back(stepped), set_back(beaten));
        mine.heeds(&beat, 100.0, None);
        mine.free
    };
    assert_eq!(
        [took(5, 50), took(60, 50)],
        [400, 500],
        "a row didn't take the room a beat read after its own, or took one read \
         before it, where the clock was set back between the two measures"
    );
}

// Nor does a clock date an outage both found: it is as old as the
// first to find it by the order of the measures, whatever time a
// clock set back since gave the other's.
#[test]
fn a_clock_set_back_between_two_failures_dates_an_outage_by_the_first_to_find_it() {
    let since = |mut row: FilesystemStatus, wall: f64| {
        if let Some(said) = row.unmeasured.as_mut() {
            said.since = wall;
        }
        row
    };
    let dated = |mut mine: FilesystemStatus, beat: FilesystemStatus| {
        mine.heeds(&beat, 100.0, None);
        mine.unmeasured.map(|said| said.since)
    };
    let (first, second) = (Some((20, 60)), Some((30, 70)));
    assert_eq!(
        [
            dated(row(500, 5, second), since(row(400, 5, first), 900.0)),
            dated(since(row(500, 5, first), 900.0), row(400, 5, second)),
        ],
        [Some(900.0), Some(900.0)],
        "an outage a step and the beats both found isn't dated by the one whose \
         measure failed first, where its clock said a later time than the other's"
    );
}

// A row that takes a beat's worse band says no longer that its last
// pass found nothing left: that pass ran in the milder band. Nor
// does it say its passes wait for the writers' hold, which a nearly
// full disk doesn't. One that takes a band no worse says both still.
#[test]
fn a_row_that_takes_a_beats_worse_band_no_longer_says_its_pass_found_nothing_left() {
    let took = |band: Band| {
        let mut mine = row(500, 5, None);
        (mine.exhausted, mine.held, mine.waiting) = (true, true, true);
        let mut beat = row(40, 50, None);
        beat.band = band;
        mine.heeds(&beat, 100.0, None);
        (mine.band, mine.free, mine.exhausted, mine.waiting)
    };
    assert_eq!(
        [took(Band::CriticallyFull), took(Band::Healthy)],
        [
            (Band::CriticallyFull, 40, false, false),
            (Band::Healthy, 40, true, true)
        ],
        "a row didn't take the band and the room a beat read after its own, or says \
         still that a pass found nothing left or waits for a hold in a worse band, or \
         no longer in its own"
    );
    // And the other way: nearly full, no pass waits for the hold.
    let mut mine = row(500, 5, None);
    (mine.band, mine.held) = (Band::NearlyFull, true);
    mine.heeds(&row(400, 50, None), 100.0, None);
    assert!(
        mine.waiting,
        "a held row that took a beat's milder band, healthy after nearly full, doesn't \
         say its passes wait for the hold"
    );
}
