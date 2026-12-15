//! The cases of what a guard decides from what it was handed, which
//! need no guard: when an ask ends waiting, when upkeep comes again,
//! how long a failed read or a revived path waits, and what each
//! decision aims its pass at.

use super::deletes::ends_waiting;
use super::nix_garbage::min_free_again;
use super::passes::pressed;
use super::revived::{GaveUp, held_at, judged, revived_hold};
use super::surveying::{heeds, upkept_after};
use super::{Band, Decision, Goal, LastPass, Walked, Watched, Why, aim};
use crate::band::Space;
use crate::collected::Deletes;
use crate::config::Bands;
use crate::decide::Fill;
use crate::pass::End;
use crate::units::Size;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

#[test]
fn only_an_ask_whose_resting_garbage_its_pass_took_none_of_ends_waiting() {
    // An account reads any answer but waiting as its garbage taken, and
    // the guard's own passes go on past garbage the rest keeps; past a
    // rest only for little, an account's goes on too.
    let rested = Deletes {
        rested: true,
        ..Deletes::default()
    };
    let little = Deletes {
        little: true,
        ..rested
    };
    let short = [
        End::Exhausted,
        End::Stalled,
        End::Stopped,
        End::Unfinished,
        End::Waiting,
        End::Failed("nix failed".to_owned()),
    ];
    let none: [String; 0] = [];
    let some = ["/nix/store/a".to_owned()];
    let unrested = Deletes::default();
    let ask = Why::Collect;
    let (rested, unrested, little) = ((rested, None), (unrested, None), (little, None));
    for end in &short {
        assert!(ends_waiting(end, ask, rested, &none), "{end:?}");
        assert!(!ends_waiting(end, ask, rested, &some), "took: {end:?}");
        assert!(!ends_waiting(end, ask, unrested, &none), "kept: {end:?}");
        assert!(!ends_waiting(end, ask, little, &none), "little: {end:?}");
        for why in [Why::Reach, Why::Garbage] {
            assert!(!ends_waiting(end, why, rested, &none), "{why:?}: {end:?}");
        }
    }
    let reached = ends_waiting(&End::Reached, ask, rested, &none);
    assert!(!reached, "an ask that reached its room waits");
    // What a pass gave way to ends, as a rest does, and its asker reads
    // any answer but waiting as its garbage taken.
    let gave_way = (unrested.0, Some(Band::Filling));
    assert!(
        ends_waiting(&End::Stopped, ask, gave_way, &none),
        "an ask whose pass gave way and took none was answered as taken"
    );
    assert!(
        !ends_waiting(&End::Stopped, ask, gave_way, &some),
        "an ask whose pass took some before it gave way waits"
    );
    assert!(
        !ends_waiting(&End::Stopped, Why::Garbage, gave_way, &none),
        "the guard's own pass that gave way was answered as an ask is"
    );
    // Nearly full no hold keeps an ask waiting, and its asker's own
    // files are what the disk needs: one that gave way there, as to
    // another disk worse off, isn't made to wait either.
    let pressed = (unrested.0, Some(Band::NearlyFull));
    assert!(
        !ends_waiting(&End::Stopped, ask, pressed, &none),
        "an ask nearly full whose pass gave way was kept from its own files"
    );
}

#[test]
fn any_upkeep_of_a_step_that_kept_unvouched_brings_the_retry_once() {
    // Two disks' upkeep passes in one step, as a user guard watching a
    // home pool and a build image makes, the later one keeping what
    // only the unheard system daemon could vouch for.
    let (wall, retry) = (100_000.0, 79_000.0);
    let judged = |kept: [bool; 2], before: bool| {
        kept.iter()
            .fold(None, |upkept: Option<(f64, bool)>, &kept| {
                upkept_after(upkept.map(|(at, _)| at), (wall, retry), before, kept).or(upkept)
            })
    };
    assert_eq!(
        judged([false, true], false),
        Some((retry, true)),
        "a later disk's unvouched keep was lost to an earlier disk that kept nothing"
    );
    assert_eq!(
        judged([true, false], false),
        Some((retry, true)),
        "a later disk that kept nothing took back the retry an earlier one set"
    );
    assert_eq!(
        judged([false, true], true),
        Some((wall, false)),
        "a retry that kept unvouched again was retried"
    );
}

#[test]
fn a_disk_worse_than_filling_or_forecast_to_be_goes_past_a_survey_s_spacing() {
    let cases = [
        (Decision::Reach(Band::NearlyFull), Band::Filling),
        (Decision::Reach(Band::CriticallyFull), Band::NearlyFull),
        (Decision::Reach(Band::NearlyFull), Band::NearlyFull),
        (Decision::Reach(Band::Filling), Band::Filling),
        (Decision::Reach(Band::Filling), Band::Healthy),
        (Decision::Upkeep, Band::Healthy),
    ];
    let went: Vec<bool> = cases
        .iter()
        .map(|&(decision, band)| pressed(decision, band))
        .collect();
    assert_eq!(
        went,
        [true, true, true, false, false, false],
        "a pass went past a survey's spacing other than for a disk worse than filling \
         or forecast to be"
    );
}

#[test]
fn a_failing_min_free_read_waits_twice_as_long_each_time_up_to_an_hour() {
    let waits: Vec<f64> = (1..=7).map(min_free_again).collect();
    assert_eq!(
        waits,
        [300.0, 600.0, 1200.0, 2400.0, 3600.0, 3600.0, 3600.0],
        "failures in a row waited other than 5, 10, 20 and 40 minutes, then hourly"
    );
}

#[test]
fn a_path_nix_keeps_calling_alive_is_held_twice_as_long_each_time_up_to_four_hours() {
    let holds = [0, 1, 2, 3, 4, 5, u32::MAX].map(revived_hold);
    assert_eq!(
        holds,
        [900.0, 1800.0, 3600.0, 7200.0, 14400.0, 14400.0, 14400.0],
        "refusals after the first held other than 15, 30 and 60 minutes, two hours, then four"
    );
}

#[test]
fn a_given_up_alive_batch_waits_a_first_hold_then_leaves_out_what_it_met_by_name() {
    let met = ["a", "b", "c", "d"].map(str::to_owned);
    let mark = GaveUp::again(None, (100.0, 110.0), &met);
    let held = |revived: &BTreeMap<String, (f64, u32)>, now: f64, met_out: bool| {
        let held = held_at(revived, Some(&mark), now, met_out).into_iter();
        held.cloned().collect::<Vec<_>>()
    };
    // Four met in a give-up's step from 100 s to 110 s, their holds set
    // back to the first by a root leaving, beside one it never tried,
    // due since before the step, one refused at 600 s, and one an
    // ordinary batch of that step met, which the give-up didn't.
    let four = met.clone().map(|path| (path, (109.0, 0)));
    let others = [("e", -1000.0), ("f", 600.0), ("g", 105.0)];
    let others = others.map(|(path, at)| (path.to_owned(), (at, 0)));
    let revived: BTreeMap<_, _> = four.into_iter().chain(others).collect();
    let every = ["a", "b", "c", "d", "e", "f", "g"];
    let in_step = held(&revived, 100.0, true);
    assert_eq!(in_step, every, "tried in the give-up's own step");
    assert_eq!(held(&revived, 1009.0, true), every, "tried in a first hold");
    let own = ["a", "b", "c", "d", "f"];
    let named = held(&revived, 1450.0, true);
    assert_eq!(named, own, "the four met, or one in its own hold, tried");
    let later = held(&revived, 9000.0, true);
    assert_eq!(later, met, "the four met offered before a try judged them");
    let alone = held(&revived, 1450.0, false);
    assert_eq!(alone, ["f"], "held past own holds with no rest to offer");
    let set_back = held(&revived, 50.0, true);
    let ahead = ["a", "b", "c", "d", "f", "g"];
    assert_eq!(set_back, ahead, "held past their own holds before the step");
    // A give-up after keeps those before, so eight live paths can't swap
    // in fours ahead of a dead one.
    let after = GaveUp::again(Some(mark.clone()), (2000.0, 2010.0), &["h".to_owned()]);
    let kept: Vec<&String> = after.met.iter().collect();
    assert_eq!(kept, ["a", "b", "c", "d", "h"], "forgot an earlier give-up");
    let timed = (after.began, after.ended);
    assert_eq!(timed, (2000.0, 2010.0), "timed by an earlier give-up");
}

#[test]
fn a_give_ups_names_end_only_with_a_try_that_judged_the_batch() {
    use crate::pass::{HELD_BY_RUNNING, Outcome, REFUSED_BY_SYSTEM};
    let kept = |why: &str| judged(&Outcome::Kept(why.to_owned()));
    assert!(judged(&Outcome::Reclaimed), "a take kept the names");
    assert!(kept(HELD_BY_RUNNING), "one running programs hold kept them");
    assert!(kept(REFUSED_BY_SYSTEM), "one the system refuses kept them");
    let failed = Outcome::Failed("nix store delete timed out".to_owned());
    assert!(judged(&failed), "a delete that failed kept them");
    let gave_up = Outcome::Failed(crate::garbage::gave_up());
    assert!(!judged(&gave_up), "a give-up ended them");
    // Each of these is kept before a delete runs, so the rest of the
    // batch wasn't reached and the names must stay.
    let unreached = [
        "Nix's deletes rest, each reading all its links",
        "another process is writing Nix's database",
        "its listing was found stale this pass",
        crate::host::STOPPED,
    ];
    for why in unreached {
        assert!(!kept(why), "a try put off by {why:?} ended them");
    }
}

fn walked(seconds: f64) -> Walked {
    Walked {
        seconds,
        read: Some(4096),
    }
}

// Pins which why and goal each decision gives its pass. Which survey a
// garbage pass beside another disk's is handed is chosen in `passes`,
// which needs two watched disks in one step, so this doesn't cover it.
#[test]
fn each_decision_aims_its_pass_with_its_why_and_the_survey_it_was_given() {
    let garbage = aim(Decision::Collect, None);
    assert_eq!(
        (garbage.goal, garbage.why, garbage.surveyed),
        (Goal::Upkeep, Why::Garbage, None)
    );
    let beside = aim(Decision::Collect, Some(walked(1.5)));
    assert_eq!(
        (beside.why, beside.surveyed),
        (Why::Garbage, Some(walked(1.5)))
    );
    let reach = aim(Decision::Reach(Band::Filling), Some(walked(2.0)));
    assert_eq!(
        (reach.goal, reach.why, reach.surveyed),
        (Goal::Reach, Why::Reach, Some(walked(2.0)))
    );
    assert_eq!(reach.band, Band::Filling);
    let upkeep = aim(Decision::Upkeep, Some(walked(3.0)));
    assert_eq!(
        (upkeep.why, upkeep.surveyed),
        (Why::Upkeep, Some(walked(3.0)))
    );
}

// A pass a hold would have kept from starting gives way to one begun
// since, so each is judged as its own gate judges it. Judged by the
// worse of its aim and its disk, a reach a forecast aimed at nearly
// full on a filling disk went on under a hold begun since, where one
// that stood kept it from starting.
#[test]
fn a_pass_heeds_a_hold_begun_since_where_one_that_stood_kept_it_from_starting() {
    use Band::{CriticallyFull, Filling, Healthy, NearlyFull};
    let every = [
        Why::Reach,
        Why::Upkeep,
        Why::Garbage,
        Why::Producers,
        Why::Ended,
        Why::Collect,
        Why::Clear,
    ];
    let bands = [Healthy, Filling, NearlyFull, CriticallyFull];
    for (aimed, measured) in bands
        .into_iter()
        .flat_map(|aimed| bands.map(|on| (aimed, on)))
    {
        let heeding: Vec<Why> = (every.into_iter())
            .filter(|&why| heeds(why, aimed, measured))
            .collect();
        let by_the_disk = [Why::Reach, Why::Upkeep, Why::Garbage];
        let mut gated: Vec<Why> = Vec::new();
        gated.extend(by_the_disk.iter().filter(|_| measured < NearlyFull));
        gated.extend([Why::Producers, Why::Ended]);
        gated.extend((aimed < NearlyFull).then_some(Why::Collect));
        assert_eq!(
            heeding, gated,
            "the passes that heed a hold begun since, aimed at {aimed:?} on a disk measured \
             {measured:?}, aren't the ones a hold that stood keeps from starting"
        );
    }
}

/// The disk at `path` as a step measured it in `band` with `space`,
/// with no pass ended on it since.
fn watched_at(path: &str, band: Band, space: Option<Space>) -> Watched {
    Watched {
        path: PathBuf::from(path),
        band,
        fill: Fill::default(),
        space,
        rest: None,
        backing: None,
        reach: None,
        measured_since: true,
        left: None,
        read: super::Moment::default(),
        unmeasured: super::unmeasured::Failing::default(),
        under: BTreeSet::new(),
        lookups: super::outage::Outage::default(),
    }
}

/// A pass that ended on `/` with nothing left to take.
fn ended_on_root() -> LastPass {
    LastPass {
        at: 0.0,
        path: PathBuf::from("/"),
        band: Band::Filling,
        end: "exhausted".to_owned(),
        freed: 0,
        unmeasured: 0,
        failing: None,
        gave_way: None,
        measured: None,
    }
}

// A step measures every disk it watches and a pass ends on one of
// them: what the pass's own measures found stands until a step
// measures that disk again, whatever it has measured of the others
// since.
#[test]
fn a_pass_is_measured_again_only_by_a_measure_of_its_own_disk() {
    let room = Space {
        total: 100,
        free: 50,
        btrfs: None,
    };
    let watching_as = |measured: [bool; 2], space: Option<Space>| {
        let disk = |(path, measured_since)| Watched {
            measured_since,
            ..watched_at(path, Band::Healthy, space)
        };
        (1..)
            .zip([("/", measured[0]), ("/other", measured[1])].map(disk))
            .collect::<BTreeMap<u64, Watched>>()
    };
    let watching = |measured| watching_as(measured, Some(room));
    let last = ended_on_root();
    let again = [[false, true], [true, false], [false, false], [true, true]]
        .map(|measured| last.remeasured(&watching(measured)));
    assert_eq!(
        again,
        [false, true, false, true],
        "a pass on / was taken as measured again, or not, by whether a step measured \
         /other since a pass ended on that"
    );
    // A disk watched anew has no measure yet, and one a step measured
    // since the pass stays measured through a step that couldn't.
    assert_eq!(
        [[false, false], [true, false]]
            .map(|measured| last.remeasured(&watching_as(measured, None))),
        [false, true],
        "a pass on / was taken as measured again by a disk watched anew, or as not by one \
         a later step couldn't measure"
    );
    // A disk watched no longer is looked at: nothing more is told of
    // it, whatever else is watched and whether a step measured that.
    let other_alone = |measured: bool| {
        let mut watched = watching([false, measured]);
        watched.retain(|_, disk| disk.path.as_os_str() != "/");
        watched
    };
    assert_eq!(
        [BTreeMap::new(), other_alone(false), other_alone(true)]
            .map(|watched| last.remeasured(&watched)),
        [true, true, true],
        "a pass on a disk watched no longer still stood by its own measure, with nothing \
         watched, or with /other watched, measured since or not"
    );
}

// What a pass leaves is beside what the step measured, never in its
// place: the passes after it in the step are judged, rested and give
// way by the step's one measure. It is left on the pass's own disk
// alone, in a band that leaves the one before only past the margin,
// and the next step to measure the disk moves from it once.
#[test]
fn a_pass_leaves_its_last_measure_beside_the_steps_on_its_own_disk_alone() {
    let bands = Bands {
        filling: Size::Percent(30.0),
        nearly_full: Size::Percent(16.0),
        critically_full: Size::Percent(5.0),
        target: Size::Percent(40.0),
    };
    let room = |free| Space {
        total: 1000,
        free,
        btrfs: None,
    };
    let short = |path| watched_at(path, Band::CriticallyFull, Some(room(40)));
    let mut watched: BTreeMap<u64, Watched> = (1..).zip(["/", "/", "/other"].map(short)).collect();
    let last = ended_on_root();
    let left = |watched: &BTreeMap<u64, Watched>| {
        let left = |disk: &Watched| disk.left.map(|(space, band)| (space.free, band));
        watched.values().map(left).collect::<Vec<_>>()
    };
    last.leaves_its_disk(&mut watched, &bands, None);
    let since: Vec<_> = watched.values().map(|disk| disk.measured_since).collect();
    assert_eq!(
        (left(&watched), since),
        (vec![None; 3], vec![false, false, true]),
        "a pass that measured nothing left a measure, or a step is taken to have measured \
         its disk since, or not to have measured another"
    );
    // Ten of a thousand is the margin: fifty-five free is past the
    // start of critically full and short of leaving it.
    last.leaves_its_disk(&mut watched, &bands, Some((room(55), at(7))));
    let within = Some((55, Band::CriticallyFull));
    assert_eq!(
        (left(&watched), watched[&1].left_eased()),
        (vec![within, within, None], false),
        "a last measure inside the margin left its disk out of critically full, or was \
         left on another disk, or not on each entry of its own"
    );
    last.leaves_its_disk(&mut watched, &bands, Some((room(65), at(8))));
    // A later pass of the step moves from what the earlier left: from
    // the step's critically full, fifty-five free is inside the margin.
    last.leaves_its_disk(&mut watched, &bands, Some((room(55), at(9))));
    let eased = Some((55, Band::NearlyFull));
    let stepped = |disk: &Watched| (disk.band, disk.space.map(|space| space.free));
    assert_eq!(
        (
            left(&watched),
            watched[&1].left_eased(),
            stepped(&watched[&1])
        ),
        (
            vec![eased, eased, None],
            true,
            (Band::CriticallyFull, Some(40))
        ),
        "a pass after one that eased the disk didn't move from the band that one left, or \
         what the step measured was written over"
    );
    let read: Vec<_> = watched.values().map(|disk| disk.read.turn).collect();
    assert_eq!(
        read,
        [9, 9, 0],
        "the last measure a pass made isn't kept as the one that read its disk's room, \
         on its own disk alone"
    );
    let told = |disk: &Watched| disk.as_left().map(|(space, band)| (space.free, band));
    let first = watched.get_mut(&1).unwrap();
    let said = told(first);
    // A step that can't measure it has no room to say, and keeps
    // what the pass left for the freeze and the next to measure.
    let (stepped, failed) = (first.space, std::io::Error::other("no room read"));
    let now = crate::clock::Tick {
        wall: 0.0,
        monotonic: 0.0,
        suspended: 0.0,
        boot: String::new(),
    };
    first.measured(&now, Err(failed));
    let unmeasured = (told(first), first.left_eased());
    first.space = stepped;
    let moved = [first.spend_left(), first.spend_left()];
    assert_eq!(
        (said, unmeasured, moved, told(first)),
        (
            eased,
            (None, true),
            [Band::NearlyFull, Band::NearlyFull],
            Some((40, Band::NearlyFull))
        ),
        "the status isn't told the disk as its pass left it, or a disk no step can \
         measure is told with a room or loses what its pass left, or doesn't take the \
         band that pass left for the step's own, which the next measure moves from"
    );
    first.space = None;
    assert_eq!(
        told(first),
        None,
        "a disk nothing measured is told with a room"
    );
}

/// The measure made `turn`th, a second of the wall's a turn.
fn at(turn: u32) -> super::Moment {
    super::Moment {
        turn: u64::from(turn),
        wall: f64::from(turn),
    }
}

/// A status row whose room, `free` of a thousand, was read by the
/// measure at `read`, unmeasured since the first and last at the
/// second of the two measures `failed` gives.
fn row(free: u64, read: u32, failed: Option<(u32, u32)>) -> super::FilesystemStatus {
    let unmeasured = failed.map(|(began, last)| super::Unmeasured {
        since: f64::from(began),
        why: format!("failed at {last}"),
        aside: None,
        began: at(began),
        last: at(last),
    });
    super::FilesystemStatus {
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
    let weighed = |mut mine: super::FilesystemStatus, beat: super::FilesystemStatus| {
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
        ],
        "a step's word and a beat's aren't weighed by the order of the measures that \
         read each row's room and of those that failed: its free room, since when and \
         why it is unmeasured, and whether the two differ on that"
    );
}

// A step whose read ended the outage the beats found first begins
// the next with what its own measure said of how the disk fills: the
// beats' own was set aside before a measure that read.
#[test]
fn a_read_in_the_midst_of_the_beats_outage_sets_its_own_fill_aside() {
    use super::unmeasured::Aside;
    let aside = |fill: f64| Aside {
        fill_per_hour: Some(fill),
        next_at: None,
        full_at: None,
        floor_at: Some(900.0),
    };
    let mut mine = row(500, 70, None);
    (mine.fill_per_hour, mine.floor_at) = (Some(36.0), Some(900.0));
    let mut beat = row(400, 50, Some((60, 90)));
    beat.unmeasured.as_mut().unwrap().aside = Some(aside(12.0));
    mine.heeds(&beat, 100.0, None);
    assert_eq!(
        (
            mine.unmeasured.and_then(|said| said.aside),
            mine.fill_per_hour,
            mine.floor_at
        ),
        (Some(aside(36.0)), None, None),
        "a row whose read ended the beats' first outage keeps the fill they set aside \
         before it, or says a fill of a disk it holds unmeasured"
    );
}

// A beat that read after the step's measure failed says how the disk
// fills, and the step that takes its word takes that too: left as
// the failed step blanked it, a disk written as measured had no
// fill and no forecast until the step after.
#[test]
fn a_row_that_takes_a_beats_read_over_its_own_failure_takes_how_it_fills() {
    let mut mine = row(500, 5, Some((10, 40)));
    let mut beat = row(400, 50, None);
    (beat.forecast, beat.fill_per_hour) = (Some(700.0), Some(36.0));
    (beat.full_at, beat.floor_at) = (Some(800.0), Some(900.0));
    mine.heeds(&beat, 100.0, None);
    let fills = (mine.forecast, mine.fill_per_hour);
    assert_eq!(
        (mine.unmeasured, fills, mine.full_at, mine.floor_at),
        (None, (Some(700.0), Some(36.0)), Some(800.0), Some(900.0)),
        "a row that failed before a beat read doesn't say the disk measured with the \
         forecast, the fill and the times to full and to Nix's floor the beat said"
    );
}

// No clock is weighed: a step's is its tick's and a beat's the
// wall's, and either may be set back between two measures. A read
// made later stands over one whose clock said a later time.
#[test]
fn a_clock_set_back_between_two_measures_misorders_nothing() {
    let set_back = |read: u32| super::Moment {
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

// A row that takes a beat's worse band says no longer that its last
// pass found nothing left: that pass ran in the milder band. One
// that takes a band no worse says it still.
#[test]
fn a_row_that_takes_a_beats_worse_band_no_longer_says_its_pass_found_nothing_left() {
    let took = |band: Band| {
        let mut mine = row(500, 5, None);
        mine.exhausted = true;
        let mut beat = row(40, 50, None);
        beat.band = band;
        mine.heeds(&beat, 100.0, None);
        (mine.band, mine.free, mine.exhausted)
    };
    assert_eq!(
        [took(Band::CriticallyFull), took(Band::Healthy)],
        [(Band::CriticallyFull, 40, false), (Band::Healthy, 40, true)],
        "a row didn't take the band and the room a beat read after its own, or says \
         still that a pass found nothing left in a worse band, or no longer in its own"
    );
}

// A pass's last measure may find its disk worse than the step did,
// and a step that can't measure the disk takes that band as it takes
// a better one: taken only where it eased, a disk left critically
// full stayed nearly full to every reader until a measure read.
#[test]
fn a_step_that_cant_measure_a_disk_takes_the_band_its_pass_left_worse_too() {
    let room = |free| Space {
        total: 1000,
        free,
        btrfs: None,
    };
    let mut disk = watched_at("/", Band::NearlyFull, Some(room(100)));
    disk.left = Some((room(40), Band::CriticallyFull));
    let now = crate::clock::Tick {
        wall: 0.0,
        monotonic: 0.0,
        suspended: 0.0,
        boot: String::new(),
    };
    disk.measured(&now, Err(std::io::Error::other("no room read")));
    assert_eq!(
        (disk.band, disk.known_band(), disk.space),
        (Band::CriticallyFull, Some(Band::CriticallyFull), None),
        "a step that couldn't measure a disk its pass left critically full didn't take \
         that band for its own, or kept a room"
    );
}

// A writer found frozen with no record is held for the fullest disk
// it writes on. A disk nothing has measured starts as healthy, which
// stands for no measure: ranked by that it lost to a roomy disk
// beside it, and the writer was thawed at once, onto a disk that may
// be full. Ranked over every band it won from a disk known short of
// room, and the writer was thawed onto that one when it read roomy.
#[cfg(target_os = "linux")]
#[test]
fn a_writer_taken_as_frozen_is_held_for_a_disk_nothing_has_measured_over_a_roomy_one() {
    use std::path::Path;
    // This process holds a file open on each of two filesystems.
    let mine = std::process::id();
    let open = (
        tempfile::NamedTempFile::new().unwrap(),
        std::fs::File::open("/proc/self/stat").unwrap(),
    );
    let device = |path: &Path| crate::pool::pool(path).unwrap();
    let (measured, unmeasured) = (device(open.0.path()), device(Path::new("/proc/self/stat")));
    let room = Space {
        total: 1000,
        free: 200,
        btrfs: None,
    };
    let sample = crate::writers::Sample {
        pid: mine,
        start: 0,
        parent: 0,
        uid: 0,
        name: "dd".to_owned(),
        written: 0,
        cgroup: None,
    };
    let held_for = |known: Band, other: Option<Space>| {
        let watched = BTreeMap::from([
            (measured, watched_at("/measured", known, Some(room))),
            (unmeasured, watched_at("/other", Band::Healthy, other)),
        ]);
        let unit = "disk-guard-freeze-1.scope".to_owned();
        super::runaways::taken_as_frozen(Path::new("/proc"), &watched, unit, &sample, 0.0).path
    };
    let beside = [
        Band::CriticallyFull,
        Band::NearlyFull,
        Band::Filling,
        Band::Healthy,
    ];
    let held = (
        beside.map(|known| held_for(known, None)),
        held_for(Band::Filling, Some(room)),
    );
    drop(open);
    let (known, unknown) = (PathBuf::from("/measured"), PathBuf::from("/other"));
    assert_eq!(
        held,
        (
            [known.clone(), known.clone(), unknown.clone(), unknown],
            known
        ),
        "a writer with files open on two disks isn't held for the one known short of \
         room over the one nothing has measured, or for that one over a roomy one, or \
         isn't held for the fuller of two that were measured"
    );
}
