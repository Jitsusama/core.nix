//! What a pass gives way to: another disk grown short of room, and the
//! thaw of a writer whose disk has room again, at each look of a rest
//! as before each thing the pass takes.

use crate::host::empty_scan;
use crate::pace::FakeClock;
use disk_guard::band::{Band, Space, Thresholds};
use disk_guard::config::Pacing;
use disk_guard::giving_way::{Elsewhere, GivingWay, Way, beside};
use disk_guard::host::Reclaim;
use disk_guard::pace::Pacer;
use disk_guard::pass::Reclaimer;
use disk_guard::units::Span;
use disk_guard::writers::Frozen;
use std::cell::{Cell, RefCell};
use std::io;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

/// Bands a filesystem enters at 300, 160 and 50 bytes free.
const BANDS: Thresholds = Thresholds {
    filling: 300,
    nearly_full: 160,
    critically_full: 50,
    target: 400,
    margin: 0,
};

/// A filesystem's space that reads `band` by [`BANDS`].
fn space(band: Band) -> Space {
    let free = match band {
        Band::Healthy => 500,
        Band::Filling => 200,
        Band::NearlyFull => 100,
        Band::CriticallyFull => 10,
    };
    Space {
        total: 1000,
        free,
        btrfs: None,
    }
}

const OTHER: &str = "/other";

/// Another filesystem that read `began` as a pass began, a writer
/// `frozen` for it or not.
fn other(began: Band, frozen: bool) -> Elsewhere {
    Elsewhere {
        path: PathBuf::from(OTHER),
        thresholds: BANDS,
        band: began,
        frozen,
    }
}

fn short() -> Way {
    Way::Short(PathBuf::from(OTHER))
}

fn thaw() -> Way {
    Way::Thaw(PathBuf::from(OTHER))
}

/// What a pass in `during` gives way to beside a filesystem that was as
/// `began` says and reads `now`.
fn way(during: Band, began: Elsewhere, now: Band) -> Option<Way> {
    GivingWay::new(during, vec![began])
        .measured_by(Box::new(move |_| Ok(space(now))))
        .looks()
}

#[test]
fn a_pass_gives_way_to_a_disk_grown_shorter_of_room_than_its_own() {
    assert_eq!(
        way(
            Band::Filling,
            other(Band::Healthy, false),
            Band::CriticallyFull
        ),
        Some(short()),
        "a pass on a filling disk went on while another fell critically full"
    );
    assert_eq!(
        way(Band::Healthy, other(Band::Healthy, false), Band::Filling),
        Some(short()),
        "upkeep on a healthy disk went on while another left healthy"
    );
    // A pass that never rests asks only before each thing it takes.
    let unrested = GivingWay::new(Band::NearlyFull, vec![other(Band::Filling, false)])
        .measured_by(Box::new(|_| Ok(space(Band::CriticallyFull))));
    assert_eq!(
        unrested.glances(),
        Some(short()),
        "a pass on a nearly full disk went on while another fell critically full"
    );
}

#[test]
fn a_pass_keeps_on_while_no_other_disk_is_worse_than_it_was_or_than_its_own() {
    assert_eq!(
        way(Band::Filling, other(Band::Healthy, false), Band::Healthy),
        None,
        "a pass gave way to a disk with room"
    );
    assert_eq!(
        way(Band::Healthy, other(Band::Filling, false), Band::Filling),
        None,
        "a pass gave way to a disk no worse than when it began"
    );
    assert_eq!(
        way(
            Band::CriticallyFull,
            other(Band::Healthy, false),
            Band::NearlyFull
        ),
        None,
        "a pass on a critically full disk gave way to one less short of room"
    );
}

// A writer frozen for a disk is thawed at a step's end once the disk
// reads short of nearly full, and a pass that can wait held that end.
#[test]
fn a_pass_that_can_wait_gives_way_to_the_thaw_of_a_writer_whose_disk_has_room_again() {
    assert_eq!(
        way(Band::Healthy, other(Band::NearlyFull, true), Band::Filling),
        Some(thaw()),
        "upkeep went on while a frozen writer's disk had room again"
    );
    assert_eq!(
        way(
            Band::Filling,
            other(Band::CriticallyFull, true),
            Band::Healthy
        ),
        Some(thaw()),
        "a pass on a filling disk went on while a frozen writer's disk had room again"
    );
}

#[test]
fn a_pass_keeps_on_where_no_thaw_waits_on_it() {
    assert_eq!(
        way(Band::Healthy, other(Band::NearlyFull, false), Band::Healthy),
        None,
        "a pass gave way to the thaw of a disk no writer is frozen for"
    );
    assert_eq!(
        way(
            Band::Healthy,
            other(Band::CriticallyFull, true),
            Band::NearlyFull
        ),
        None,
        "a pass gave way to a thaw the disk has no room for yet"
    );
    // The step before the pass tried that thaw, and it didn't land: a
    // pass that gave way to it would end at every step it kept failing.
    assert_eq!(
        way(Band::Healthy, other(Band::Filling, true), Band::Healthy),
        None,
        "a pass gave way to a thaw that had its room before the pass began"
    );
    // A disk nearly full can't wait, and a thaw elsewhere is no pass.
    assert_eq!(
        way(
            Band::NearlyFull,
            other(Band::NearlyFull, true),
            Band::Healthy
        ),
        None,
        "a pass on a nearly full disk gave way to a thaw"
    );
}

// A writer is kept frozen with the filesystem it filled, by where
// that's mounted, which is how a pass elsewhere knows whose thaw waits.
#[test]
fn a_disk_is_known_as_one_a_writer_stands_frozen_for_by_where_it_is_mounted() {
    let frozen = Frozen {
        unit: "app.scope".to_owned(),
        pid: 7,
        start: 1,
        name: "writer".to_owned(),
        path: PathBuf::from("/builds"),
        at: 0.0,
    };
    let watched = ["/", "/builds"].map(|path| (PathBuf::from(path), BANDS, Band::NearlyFull));
    let said: Vec<_> = beside(watched, &[frozen])
        .into_iter()
        .map(|other| (other.path, other.band, other.frozen))
        .collect();
    assert_eq!(
        said,
        [
            (PathBuf::from("/"), Band::NearlyFull, false),
            (PathBuf::from("/builds"), Band::NearlyFull, true)
        ],
        "a writer frozen for one disk was read as frozen for another, or for none"
    );
}

#[test]
fn a_pass_says_what_it_gives_way_to() {
    assert_eq!(
        short().said(),
        "/other grew short of room, so this pass gives way to it",
        "the line of a pass that gave way to a disk grown short"
    );
    assert_eq!(
        thaw().said(),
        "/other has room again for the writer frozen there, so this pass gives way to its thaw",
        "the line of a pass that gave way to a thaw"
    );
}

#[test]
fn a_disk_nobody_can_measure_is_given_no_way() {
    let unread = GivingWay::new(Band::Healthy, vec![other(Band::Healthy, true)])
        .measured_by(Box::new(|_| Err(io::Error::other("gone"))));
    assert_eq!(
        unread.looks(),
        None,
        "a pass gave way to a disk it couldn't read"
    );
    assert_eq!(
        unread.glances(),
        None,
        "a pass about to take a thing gave way to a disk it couldn't read"
    );
}

// Found once, it stands: the pacer that found it hurries, and the pass
// must still end before its next thing though the disk reads well again.
#[test]
fn what_a_pass_gives_way_to_stands_for_the_rest_of_it() {
    let now = Rc::new(Cell::new(Band::Filling));
    let measured = Rc::new(Cell::new(0));
    let (reads, counted) = (Rc::clone(&now), Rc::clone(&measured));
    let giving = GivingWay::new(Band::Healthy, vec![other(Band::Healthy, false)]).measured_by(
        Box::new(move |_| {
            counted.set(counted.get() + 1);
            Ok(space(reads.get()))
        }),
    );
    assert_eq!(giving.looks(), Some(short()), "a disk left healthy");
    now.set(Band::Healthy);
    assert_eq!(giving.looks(), Some(short()), "a look after the disk eased");
    assert_eq!(
        giving.glances(),
        Some(short()),
        "the ask before the next thing"
    );
    assert_eq!(measured.get(), 1, "what was found was measured for again");
}

/// A pacer on `clock` resting thirty seconds after each two unlinks,
/// with nothing of its own to end a rest for.
fn pacer(clock: &FakeClock) -> Rc<RefCell<Pacer>> {
    let pacing = Pacing {
        files: 2,
        rest: Span(Duration::from_secs(30)),
    };
    let clock = Box::new(clock.clone());
    let pacer = Pacer::paced(pacing, clock, None, Box::new(|| ()), Box::new(|| false));
    Rc::new(RefCell::new(pacer))
}

/// Which of its pacer and what it gives way to a pass is given first.
#[derive(Clone, Copy)]
enum First {
    Pacer,
    Way,
}

/// How long a pass beside `began` rests over twenty unlinks, in
/// seconds, when that filesystem reads `turned` from seven seconds
/// into the first rest, and whether the pass then ends before its next
/// thing.
fn rested(during: Band, began: Elsewhere, turned: Band, first: First) -> (f64, bool) {
    let clock = FakeClock::default();
    let (at, before) = (clock.clone(), began.band);
    let giving = GivingWay::new(during, vec![began]).measured_by(Box::new(move |_| {
        Ok(space(if at.at() >= 7.0 { turned } else { before }))
    }));
    let pacer = pacer(&clock);
    let proc = tempfile::tempdir().unwrap();
    let mut scan = empty_scan(proc.path());
    let reclaim = Reclaim::new(&[], &mut scan).during(during);
    let reclaim = match first {
        First::Pacer => reclaim.paced(Rc::clone(&pacer)).giving_way(giving),
        First::Way => reclaim.giving_way(giving).paced(Rc::clone(&pacer)),
    };
    for _ in 0..20 {
        pacer.borrow_mut().unlinked();
    }
    let rested = pacer.borrow().so_far().rested;
    (rested, reclaim.stopping())
}

// On 13 December an upkeep rested 1142 of its 1252 seconds on a healthy
// disk, and a guard holds more than one: the pass another of them was
// due waited for each of those seconds. The rest ends at the look that
// finds the other disk short, none follows it, and the pass ends
// before its next thing, so the step after passes there.
#[test]
fn a_rest_ends_for_a_second_disk_and_the_pass_before_its_next_thing() {
    for first in [First::Pacer, First::Way] {
        let beside = other(Band::Healthy, false);
        let (rested, stops) = rested(Band::Healthy, beside, Band::Filling, first);
        crate::assert_exactly(rested, 7.0);
        assert!(stops, "a pass whose rest ended for another disk went on");
    }
}

#[test]
fn a_rest_ends_for_a_thaw_and_the_pass_before_its_next_thing() {
    let beside = other(Band::NearlyFull, true);
    let (rested, stops) = rested(Band::Healthy, beside, Band::Filling, First::Pacer);
    crate::assert_exactly(rested, 7.0);
    assert!(stops, "a pass whose rest ended for a thaw went on");
}

#[test]
fn a_pass_beside_disks_that_keep_their_room_rests_its_rests_and_goes_on() {
    let beside = other(Band::Healthy, false);
    let (rested, stops) = rested(Band::Healthy, beside, Band::Healthy, First::Pacer);
    // Twenty unlinks are ten batches of two, and a rest after each.
    crate::assert_exactly(rested, 300.0);
    assert!(!stops, "a pass beside a disk with room gave way");
}
