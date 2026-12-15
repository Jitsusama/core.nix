//! What a pass gives way to: another disk grown short of room, the
//! thaw of a writer whose disk has room again, and a writers' hold
//! begun since, at each look of a rest as before each thing the pass
//! takes.

use crate::host::empty_scan;
use crate::pace::FakeClock;
use disk_guard::band::{Band, Space, Thresholds};
use disk_guard::config::Pacing;
use disk_guard::giving_way::{Elsewhere, GivingWay, Way, Writer, beside};
use disk_guard::host::Reclaim;
use disk_guard::pace::Pacer;
use disk_guard::pass::Reclaimer;
use disk_guard::units::Span;
use disk_guard::writers::Frozen;
use std::cell::{Cell, RefCell};
use std::io;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;

/// Bands a filesystem enters at 300, 160 and 50 bytes free.
pub(crate) const BANDS: Thresholds = Thresholds {
    filling: 300,
    nearly_full: 160,
    critically_full: 50,
    target: 400,
    margin: 0,
};

/// A filesystem's space that reads `band` by [`BANDS`].
pub(crate) fn space(band: Band) -> Space {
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
        frozen: frozen.then(writer),
        also: Vec::new(),
    }
}

/// The writer frozen for the other disk, by its name and its unit.
fn writer() -> Writer {
    Writer {
        name: "writer".to_owned(),
        unit: "app.scope".to_owned(),
    }
}

fn short() -> Way {
    Way::Short(PathBuf::from(OTHER))
}

fn thaw() -> Way {
    Way::Thaw {
        path: PathBuf::from(OTHER),
        writer: writer(),
    }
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
    assert_eq!(
        way(Band::Filling, other(Band::Healthy, false), Band::Filling),
        None,
        "a pass gave way to a disk grown only as short of room as its own"
    );
}

// A writer frozen for a disk is thawed as a step begins once the disk
// reads short of nearly full, and a pass that can wait held that step.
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
    // The step tried that thaw before the pass, and it didn't land: a
    // pass that gave way to it again would end at every step it kept failing.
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
// It names itself, and its name is kept as it chose it, since a line
// and a notice each quote it their own way: on the line of a pass that
// gives way to its thaw, one that holds a line break stays on the line.
#[test]
fn a_disk_is_known_as_one_a_writer_stands_frozen_for_by_where_it_is_mounted() {
    let frozen = Frozen {
        unit: "app.scope".to_owned(),
        pid: 7,
        start: 1,
        name: "writer\n<3>disk-guard:".to_owned(),
        path: PathBuf::from("/builds"),
        at: 0.0,
        unrecorded: false,
    };
    let named = Writer {
        name: frozen.name.clone(),
        unit: frozen.unit.clone(),
    };
    let watched = ["/", "/builds"].map(|path| (PathBuf::from(path), BANDS, Band::NearlyFull));
    let said: Vec<_> = beside(watched, &[frozen])
        .into_iter()
        .map(|other| (other.path, other.band, other.frozen))
        .collect();
    assert_eq!(
        said,
        [
            (PathBuf::from("/"), Band::NearlyFull, None),
            (
                PathBuf::from("/builds"),
                Band::NearlyFull,
                Some(named.clone())
            )
        ],
        "a writer frozen for one disk was read as frozen for another, or for none, or not \
         by the name it chose"
    );
    let thaw = Way::Thaw {
        path: PathBuf::from("/builds"),
        writer: named,
    };
    assert_eq!(
        thaw.said(),
        "this pass gives way to the thaw of \"writer\\n<3>disk-guard:\" (app.scope), frozen \
         for /builds, which has room again",
        "a writer's name was said on a pass's line as it named itself"
    );
}

#[test]
fn a_pass_says_what_it_gives_way_to() {
    assert_eq!(
        short().said(),
        "this pass gives way to /other grown short of room",
        "the line of a pass that gave way to a disk grown short"
    );
    assert_eq!(
        thaw().said(),
        "this pass gives way to the thaw of \"writer\" (app.scope), frozen for /other, which \
         has room again",
        "the line of a pass that gave way to a thaw"
    );
    let hold = mark();
    assert_eq!(
        hold.said(),
        "this pass gives way to the writers' hold /run/holds/build keeps",
        "the line of a pass that gave way to a writers' hold"
    );
    // Its row in the journal names the same, after how the pass ended.
    assert_eq!(
        [short().to(), hold.to()],
        [
            "/other grown short of room",
            "the writers' hold /run/holds/build keeps"
        ],
        "what a pass's row names as what it gave way to"
    );
    assert_eq!(
        short().hurries(),
        "this pass rests no more, for /other grown short of room",
        "the line of a pass that finishes and rests no more"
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

/// A clock a case moves, and what reads it for a `GivingWay`.
fn clock() -> (Rc<Cell<f64>>, Box<dyn Fn() -> f64>) {
    let at = Rc::new(Cell::new(0.0));
    let read = Rc::clone(&at);
    (at, Box::new(move || read.get()))
}

// A pass can take thousands of small things, and asks before each: the
// other disks are measured for that ask at most every five seconds,
// and again once five have passed, or a pass that never rests would
// look once and never again.
#[test]
fn the_ask_before_each_thing_measures_the_other_disks_every_five_seconds() {
    let measured = Rc::new(Cell::new(0));
    let counted = Rc::clone(&measured);
    let (at, read) = clock();
    let giving = GivingWay::new(Band::NearlyFull, vec![other(Band::Healthy, false)])
        .timed_by(read)
        .measured_by(Box::new(move |_| {
            counted.set(counted.get() + 1);
            Ok(space(if counted.get() > 2 {
                Band::CriticallyFull
            } else {
                Band::Healthy
            }))
        }));
    assert_eq!(giving.glances(), None, "the first ask");
    assert_eq!(measured.get(), 1, "the first ask before a thing measured");
    at.set(4.0);
    assert_eq!(giving.glances(), None, "an ask four seconds on");
    assert_eq!(measured.get(), 1, "an ask four seconds on measured again");
    at.set(6.0);
    assert_eq!(giving.glances(), None, "an ask six seconds on");
    assert_eq!(measured.get(), 2, "an ask six seconds on didn't measure");
    at.set(10.0);
    assert_eq!(giving.glances(), None, "an ask four seconds after the last");
    at.set(11.5);
    assert_eq!(
        giving.glances(),
        Some(short()),
        "an ask five seconds after the last measure didn't find the disk fallen"
    );
}

/// Another filesystem at `path`, healthy as a pass began.
fn at(path: &str, frozen: bool, began: Band) -> Elsewhere {
    Elsewhere {
        path: PathBuf::from(path),
        ..other(began, frozen)
    }
}

// A guard watches more than two disks: each is looked at, one that
// can't be read ends no look, and the first that asks for way, in the
// order they are given, is the one said.
#[test]
fn every_other_disk_is_looked_at_and_the_first_that_asks_for_way_is_said() {
    let beside = || {
        vec![
            at("/gone", false, Band::Healthy),
            at("/roomy", false, Band::Healthy),
            at("/thawing", true, Band::NearlyFull),
            at("/short", false, Band::Healthy),
        ]
    };
    let read = |path: &Path| match path.to_str() {
        Some("/gone") => Err(io::Error::other("gone")),
        Some("/short") => Ok(space(Band::Filling)),
        _ => Ok(space(Band::Healthy)),
    };
    let found = GivingWay::new(Band::Healthy, beside())
        .measured_by(Box::new(read))
        .looks();
    assert_eq!(
        found,
        Some(Way::Thaw {
            path: PathBuf::from("/thawing"),
            writer: writer(),
        }),
        "a look stopped at a disk it couldn't read, or said a later disk first"
    );
    let mut later = beside();
    later.remove(2);
    let found = GivingWay::new(Band::Healthy, later)
        .measured_by(Box::new(read))
        .looks();
    assert_eq!(
        found,
        Some(Way::Short(PathBuf::from("/short"))),
        "a look read only the first of the other disks"
    );
}

// A writer taken with no record is thawed only once every disk it
// has a file open on has room. Given way to as the one disk its
// record names eased, a pass ended for a thaw its step then refused,
// once for each disk. A disk that can't be measured, or that nothing
// has measured and so isn't beside the pass, is one its step holds
// the writer for.
#[test]
fn a_pass_gives_way_to_a_thaw_once_each_disk_its_writer_waits_on_has_room() {
    let found = |also: &[&str], waited: io::Result<Band>| {
        let named = Elsewhere {
            also: also.iter().map(PathBuf::from).collect(),
            ..at("/thawing", true, Band::NearlyFull)
        };
        let beside = vec![named, at("/waited", false, Band::NearlyFull)];
        let read = move |path: &Path| match (path.to_str(), &waited) {
            (Some("/waited"), Ok(band)) => Ok(space(*band)),
            (Some("/waited"), Err(_)) => Err(io::Error::other("unread")),
            _ => Ok(space(Band::Healthy)),
        };
        GivingWay::new(Band::Healthy, beside)
            .measured_by(Box::new(read))
            .looks()
    };
    let thaws = Some(Way::Thaw {
        path: PathBuf::from("/thawing"),
        writer: writer(),
    });
    assert_eq!(
        [
            found(&["/waited"], Ok(Band::NearlyFull)),
            found(&["/waited"], Err(io::Error::other("unread"))),
            found(&["/unmeasured"], Ok(Band::Healthy)),
            found(&["/waited"], Ok(Band::Filling)),
            found(&[], Ok(Band::NearlyFull)),
        ],
        [None, None, None, thaws.clone(), thaws],
        "a pass gave way to the thaw of a writer that waits on a disk nearly full \
         still, one that wouldn't measure or one nothing has measured; or gave none \
         once the disk it waits on had room, or for a writer that waits on no other"
    );
}

// What nothing stands in for: the machine's own measure of a folder's
// filesystem, by bands every disk is short by and bands none is.
#[test]
fn the_other_disks_are_measured_as_the_machine_measures_them() {
    let dir = tempfile::tempdir().unwrap();
    let beside = |filling| {
        vec![Elsewhere {
            path: dir.path().to_owned(),
            thresholds: Thresholds {
                filling,
                target: filling,
                nearly_full: 0,
                critically_full: 0,
                margin: 0,
            },
            band: Band::Healthy,
            frozen: None,
            also: Vec::new(),
        }]
    };
    assert_eq!(
        GivingWay::new(Band::Healthy, beside(u64::MAX)).looks(),
        Some(Way::Short(dir.path().to_owned())),
        "a disk short by its bands, measured as the machine does, was given no way"
    );
    assert_eq!(
        GivingWay::new(Band::Healthy, beside(0)).looks(),
        None,
        "a disk with room by its bands, measured as the machine does, was given way"
    );
}

/// What says a hold stands, by the file named, once `stands` says so,
/// counting each look in `looked`.
fn held(stands: &Rc<Cell<bool>>, looked: &Rc<Cell<u32>>) -> Box<dyn Fn() -> Option<Way>> {
    let (stands, looked) = (Rc::clone(stands), Rc::clone(looked));
    Box::new(move || {
        looked.set(looked.get() + 1);
        stands.get().then(mark)
    })
}

/// A mark's hold, by the mark's file.
fn mark() -> Way {
    Way::Mark(PathBuf::from("/run/holds/build"))
}

// The bar words a giving way itself, in a few words of its own, from
// the kind alone: the guard's phrase is as long as a sentence and, for
// a thaw, holds a name its writer chose. A mark's hold and a call's
// are worded alike in the guard's lines and apart there.
#[test]
fn a_way_says_its_kind_in_a_word_and_a_call_apart_from_a_mark() {
    let call = Way::Call(PathBuf::from("/run/user/1000/calls-heard"));
    let kinds = [short(), thaw(), mark(), call.clone()].map(|way| way.kind());
    assert_eq!(
        serde_json::to_value(kinds).unwrap(),
        serde_json::json!(["short", "thaw", "mark", "call"]),
        "the word a status says each kind of giving way by"
    );
    assert_eq!(
        [mark().to(), call.to()],
        [
            "the writers' hold /run/holds/build keeps",
            "the writers' hold /run/user/1000/calls-heard keeps"
        ],
        "a call's hold and a mark's were named unlike in a pass's line"
    );
}

// A step heeds a writers' hold as it begins and nothing looks while a
// pass runs, so a hold begun since found the pass still at work. A pass
// a hold keeps from starting looks for one at each look of a rest and
// before each thing it takes, however lately it measured the disks.
#[test]
fn a_pass_a_hold_keeps_off_gives_way_to_a_hold_begun_since() {
    let (stands, looked) = (Rc::new(Cell::new(false)), Rc::new(Cell::new(0)));
    let giving = GivingWay::new(Band::Healthy, vec![other(Band::Healthy, false)])
        .measured_by(Box::new(|_| Ok(space(Band::Healthy))))
        .heeding(held(&stands, &looked));
    assert_eq!(giving.looks(), None, "a pass gave way with no hold begun");
    assert_eq!(giving.glances(), None, "an ask gave way with no hold begun");
    assert_eq!(
        looked.get(),
        2,
        "an ask just after a look, which measures no disk, looked for no hold"
    );
    assert_eq!(
        giving.ends_for(),
        None,
        "a pass found a way with none there"
    );
    stands.set(true);
    let hold = mark();
    assert_eq!(
        giving.glances(),
        Some(hold.clone()),
        "an ask before a thing didn't find the hold begun since"
    );
    stands.set(false);
    assert_eq!(
        giving.looks(),
        Some(hold.clone()),
        "a hold found didn't stand"
    );
    assert_eq!(
        giving.ends_for(),
        Some(hold),
        "what a pass found wasn't kept"
    );
    assert_eq!(
        looked.get(),
        3,
        "a pass that had found its way looked again"
    );
}

#[test]
fn a_pass_no_hold_keeps_off_looks_for_none_and_another_disk_is_said_first() {
    let unheeding = GivingWay::new(Band::NearlyFull, Vec::new());
    assert_eq!(unheeding.looks(), None, "a pass handed no hold found one");
    let (stands, looked) = (Rc::new(Cell::new(true)), Rc::new(Cell::new(0)));
    let giving = GivingWay::new(Band::Healthy, vec![other(Band::Healthy, false)])
        .measured_by(Box::new(|_| Ok(space(Band::Filling))))
        .heeding(held(&stands, &looked));
    assert_eq!(
        giving.looks(),
        Some(short()),
        "a hold was said before a disk grown short"
    );
    assert_eq!(
        looked.get(),
        0,
        "a pass with a disk to give way to looked on"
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
    paced(&clock, during, giving, first)
}

/// How long a pass in `during` that gives way as `giving` says rests
/// over twenty unlinks on `clock`, in seconds, and whether it then
/// ends before its next thing.
fn paced(clock: &FakeClock, during: Band, giving: GivingWay, first: First) -> (f64, bool) {
    let pacer = pacer(clock);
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

// A hold begun in a rest ends it at the next look, as a disk grown
// short does: the pass's reading and writing is what the hold is for.
#[test]
fn a_rest_ends_for_a_hold_begun_in_it_and_the_pass_before_its_next_thing() {
    let clock = FakeClock::default();
    let at = clock.clone();
    let giving = GivingWay::new(Band::Healthy, Vec::new())
        .heeding(Box::new(move || (at.at() >= 7.0).then(mark)));
    let (rested, stops) = paced(&clock, Band::Healthy, giving, First::Pacer);
    crate::assert_exactly(rested, 7.0);
    assert!(stops, "a pass whose rest ended for a hold went on");
}

// A clear somebody asked for is spent by its pass however that ends,
// so a pass for one finishes: what it finds ends its rests, since
// something waits on it, and never the pass.
#[test]
fn a_pass_that_finishes_rests_no_more_and_goes_on() {
    let clock = FakeClock::default();
    let at = clock.clone();
    let giving = GivingWay::new(Band::Healthy, vec![other(Band::Healthy, false)])
        .measured_by(Box::new(move |_| {
            Ok(space(if at.at() >= 7.0 {
                Band::Filling
            } else {
                Band::Healthy
            }))
        }))
        .finishing();
    let (rested, stops) = paced(&clock, Band::Healthy, giving, First::Pacer);
    crate::assert_exactly(rested, 7.0);
    assert!(!stops, "a pass that finishes ended for another disk");
}

#[test]
fn a_pass_beside_disks_that_keep_their_room_rests_its_rests_and_goes_on() {
    let beside = other(Band::Healthy, false);
    let (rested, stops) = rested(Band::Healthy, beside, Band::Healthy, First::Pacer);
    // Twenty unlinks are ten batches of two, and a rest after each.
    crate::assert_exactly(rested, 300.0);
    assert!(!stops, "a pass beside a disk with room gave way");
}

// A pass asks before each thing it takes, thousands of times: one
// that ends for what it finds says so as it ends, and one that
// finishes never ends for it and says once that it rests no more.
#[test]
fn a_pass_that_asks_ends_for_what_it_finds_or_says_once_that_it_rests_no_more() {
    let beside_a_short_disk = || {
        GivingWay::new(Band::Healthy, vec![other(Band::Healthy, false)])
            .measured_by(Box::new(|_| Ok(space(Band::Filling))))
    };
    assert_eq!(
        GivingWay::new(Band::Healthy, Vec::new()).asked(),
        (false, None),
        "a pass that found nothing ended, or said it had"
    );
    assert_eq!(
        beside_a_short_disk().asked(),
        (true, Some(short().said())),
        "a pass nobody asked for by name went on, or didn't say what it ended for"
    );
    let finishes = beside_a_short_disk().finishing();
    assert_eq!(
        finishes.asked(),
        (false, Some(short().hurries())),
        "a pass that finishes ended, or never said that it rests no more"
    );
    assert_eq!(
        finishes.asked(),
        (false, None),
        "a pass that finishes ended, or said again that it rests no more"
    );
    // What a stop then cuts is no pass that gave way, though it found
    // the disk short: its row counts among the passes cut so.
    assert_eq!(
        (finishes.looks(), finishes.ends_for()),
        (Some(short()), None),
        "a pass that finishes lost what it found, or is told as ending for it"
    );
}
