//! The cases of the status the beats keep (`src/daemon/status/beaten.rs`),
//! apart from it so neither passes 800 lines.

use super::super::super::wall_now;
use super::super::stepped::{of_two_disks, room};
use super::super::weighed::row;
use super::{Asked, Asking, Beaten, By, Moment, Out, takes};
use crate::band::Space;
use crate::config::Bands;
use crate::daemon::tests::at;
use crate::daemon::unmeasured::Missing;
use crate::units::Size;
use std::io;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant};

/// The longest a case waits for a thread to say itself done with
/// what it was out on. Met only by one that says nothing before it
/// has the status, so such a case fails and doesn't wait for good.
pub(super) const SAID_WITHIN: Duration = Duration::from_secs(30);

// A measure of the heartbeat's thread that has answered is out no
// longer, though its thread still waits for the status to take the
// answer in: a step that holds the status through its own write,
// and takes it again first, says nothing of the disk as it goes
// out, and a pacer's beat measures it. Found out until its thread
// had the status, the step warned of a disk that had answered,
// for as long as its own write had taken, and the pacer's beat
// left the disk unmeasured. The case holds the status as that
// step does, with the thread's measure of its second disk held
// until it is told to answer, the first measured and taken before
// it: while it is out a step warns of it, and from its answering,
// which the thread says with no status had, none does. Each
// measure says its own: said by one word for the thread, the
// second was answered as it went out. A pacer's beat is out
// until its answer is taken: it is the step's own thread, which
// the heartbeat's waits on for as long as it is listed.
#[test]
fn a_heartbeats_measure_answered_is_out_no_longer_while_its_thread_waits_for_the_status() {
    let (_home, mut guard) = of_two_disks();
    let (one, two) = (Path::new("/one"), Path::new("/two"));
    let ((reached, within), (release, until)) = (mpsc::channel(), mpsc::channel());
    let both = Mutex::new((reached, until));
    guard.measure_with(Arc::new(move |path| {
        if path == two {
            let (reached, until) = &*both.lock().unwrap();
            reached.send(()).unwrap();
            until.recv().unwrap();
        }
        Ok(room(60))
    }));
    let beat = guard.beating_by(Arc::clone(&guard.measure), By::Heartbeat);
    let measures = |held: &Beaten| {
        let out = |out: &Out| out.by == By::Heartbeat && out.is_out();
        held.out.iter().any(out)
    };
    // The channels' ends are the scope's own, let go as it ends
    // however it does, so a measure held is never left waiting for
    // a case that unwound.
    let guard = &guard;
    let (measuring, pacer, beside, of_it) = std::thread::scope(move |scope| {
        scope.spawn(beat);
        (within.recv_timeout(SAID_WITHIN))
            .expect("the heartbeat's beat reached no measure of its second disk");
        let later = wall_now() + 3.0;
        let mut held = guard.beaten.lock().unwrap();
        let warned = held.steps((one, Asking::Room), later);
        let silent = "hasn't answered the heartbeat's measure";
        let measuring = warned.is_some_and(|warned| warned.contains(silent));
        held.returned(one, By::Step);
        release.send(()).unwrap();
        let began = Instant::now();
        while measures(&held) {
            assert!(
                began.elapsed() < SAID_WITHIN,
                "the heartbeat's thread, its measure answered while a step held the \
                 status, didn't say so before it had the status"
            );
            std::thread::yield_now();
        }
        let pacer = held.asks(later, By::Step).0;
        let beside = held.begun(one, later, By::Step);
        (measuring, pacer, beside, held.begun(two, later, By::Step))
    });
    let pacers = Asked::by_beat(&guard.beaten, two, By::Step).map(|out| out.answered());
    let held = guard.beaten.lock().unwrap();
    let listed = held.out.iter().any(|out| out.by == By::Heartbeat);
    let stepped = pacers.is_some() && held.out.iter().all(Out::is_out);
    assert_eq!(
        (measuring, pacer, beside, of_it, listed, stepped),
        (
            true,
            vec![one.to_owned(), two.to_owned()],
            (true, None),
            (true, None),
            false,
            true
        ),
        "a step that went out while the heartbeat's measure of a disk was out didn't \
         warn of it; or a pacer's beat left out the disk, its measure answered and \
         the thread only waiting for the status; or a step that went out beside that \
         disk, or on it, three seconds on said something of the measure or made \
         none; or the measure, its answer taken, was listed as out still; or a \
         pacer's beat, its measure answered, was out no longer with its answer \
         untaken"
    );
}

// One disk that won't answer keeps no beat from the others, nor
// the status from a step: a beat measures every disk the status
// says but one a measure is out on, each with the status let
// go, goes out on no disk another went out on, and measures
// that disk again once its measure has returned. Held through a
// measure, the status is found held here, where a step would
// wait behind it for as long as the disk doesn't answer.
#[test]
fn a_beat_measures_each_disk_no_measure_is_out_on_with_the_status_let_go() {
    let (_home, mut guard) = of_two_disks();
    let beaten = Arc::clone(&guard.beaten);
    let asked = Arc::new(Mutex::new(Vec::new()));
    let (held, asks) = (Arc::clone(&beaten), Arc::clone(&asked));
    guard.measure_with(Arc::new(move |path| {
        let let_go = held.try_lock().is_ok();
        asks.lock().unwrap().push((path.to_owned(), let_go));
        Ok(room(60))
    }));
    let read = || {
        let status = beaten.lock().unwrap().status.clone().unwrap();
        let rooms: Vec<_> = status.filesystems.iter().map(|row| row.free).collect();
        (std::mem::take(&mut *asked.lock().unwrap()), rooms)
    };
    let out = Path::new("/one");
    let (asked_by, pacer) = (By::Heartbeat, By::Step);
    let began = [asked_by, pacer].map(|by| beaten.lock().unwrap().begins(out, 0.0, by));
    let mut beat = guard.beating();
    beat();
    let within = read();
    beaten.lock().unwrap().returned(out, asked_by);
    beat();
    let (one, two) = (PathBuf::from("/one"), PathBuf::from("/two"));
    assert_eq!(
        (began, within, read()),
        (
            [true, false],
            (vec![(two.clone(), true)], vec![50, 60]),
            (vec![(one, true), (two, true)], vec![60, 60]),
        ),
        "a beat went out on a disk another is out on, or didn't measure the other \
         disk the status says, or held the status through a measure, or didn't \
         measure the disk again once its measure had returned"
    );
}

// A beat lists its disks at once and goes out on each in turn,
// so another's measure may go out on one in between: asked all
// the same, one silent disk held both threads, and the first to
// answer took the other's place among those out. Each thread's
// beat, with the other's gone out on the second disk since. The
// heartbeat's is held as out by hand: its thread goes out on
// none while the step is out, and a case's one way into a beat
// is its measure, which the step is out at.
#[test]
fn a_beat_leaves_a_disk_anothers_measure_went_out_on_since_it_asked() {
    type GoesOut = fn(&mut Beaten);
    let goes_out: [(By, GoesOut); 2] = [
        (By::Step, |held| {
            let two = Out::asked(Path::new("/two"), 0.0, By::Heartbeat);
            held.out.push(two);
        }),
        (By::Heartbeat, |held| {
            held.begins(Path::new("/two"), 0.0, By::Step);
        }),
    ];
    for (by, others) in goes_out {
        let (_home, mut guard) = of_two_disks();
        let beaten = Arc::clone(&guard.beaten);
        let asked = Arc::new(Mutex::new(Vec::new()));
        let (held, asks) = (Arc::clone(&beaten), Arc::clone(&asked));
        guard.measure_with(Arc::new(move |path| {
            asks.lock().unwrap().push(path.to_owned());
            others(&mut held.lock().unwrap());
            Ok(room(60))
        }));
        match by {
            By::Step => guard.beating()(),
            By::Heartbeat => guard.beats()(),
        }
        let mut beaten = beaten.lock().unwrap();
        let status = beaten.status.clone().unwrap();
        let rooms: Vec<_> = status.filesystems.iter().map(|row| row.free).collect();
        let out = !beaten.begins(Path::new("/two"), 1.0, by);
        assert_eq!(
            (std::mem::take(&mut *asked.lock().unwrap()), rooms, out),
            (vec![PathBuf::from("/one")], vec![60, 50], true),
            "a beat made by {by:?} measured a disk the other went out on once it \
             had asked, or didn't measure the one before it, or held the other's \
             disk as out no longer"
        );
    }
}

// Each asking of a step is out by itself, and a beat names one
// at the second to find it so. A step whose folders took
// seconds each to look up was found out at every beat on
// another: it reached its status at none, and no line named a
// folder. Beats that find the step out, its thread reaching
// neither its status nor a beat of a pass between them, are
// named as a run, at the second and then two such beats
// on, then four, with what the step is out on then and how
// many of its last beats found it so. An asking
// named only so isn't said to have answered, which read as
// the run over; one out still at the beat after is named as
// itself, and answers as any. A named run's end is said by
// the beat that finds the step's thread reached its status,
// though the step is out on the next asking. One that finds
// the step in says nothing and is counted among the beats.
#[test]
fn a_step_found_out_at_beats_that_reached_no_status_between_is_named_as_a_run() {
    let (_home, guard) = of_two_disks();
    let beaten = || guard.beaten.lock().unwrap();
    let found = |now: f64| beaten().asks(now, By::Heartbeat).1;
    let mut said = Vec::new();
    for beat in 0..8_u32 {
        let (folder, now) = (PathBuf::from(format!("/{beat}")), f64::from(beat) * 30.0);
        beaten().steps((&folder, Asking::Place), now);
        let mut found = found(now + 9.0);
        let out = beaten().returned(&folder, By::Step).unwrap();
        found.extend(out.answered(now + 10.0, None));
        said.push(found);
    }
    drop(Beaten::stepped(&guard.beaten));
    // One asking out through a run is named as itself, at the
    // second beat to find it, and the run's lines leave it be.
    let held = Path::new("/held");
    beaten().steps((held, Asking::Place), 240.0);
    let mut alone = [249.0, 279.0, 309.0, 339.0].map(found);
    let itself = alone[1].pop();
    beaten().returned(held, By::Step).unwrap();
    drop(Beaten::stepped(&guard.beaten));
    said.extend(alone);
    // A run named with an asking that is out still at the
    // beat after; then a beat with the step in, two that find
    // it out, and one that finds its status reached.
    let (eighth, ninth) = (Path::new("/8"), Path::new("/9"));
    beaten().steps((eighth, Asking::Place), 360.0);
    said.push(found(369.0));
    beaten().returned(eighth, By::Step).unwrap();
    beaten().steps((ninth, Asking::Place), 390.0);
    said.push(found(399.0));
    let mut still = found(429.0);
    let out = beaten().returned(ninth, By::Step).unwrap();
    let named = [
        (itself, "/held hasn't answered a lookup"),
        (still.pop(), "/9 hasn't answered a lookup"),
        (out.answered(440.0, None), "/9 answered its lookup"),
    ]
    .map(|(said, of)| said.is_some_and(|said| said.contains(of)));
    said.extend([still, found(459.0)]);
    for (folder, now) in [("/10", 480.0), ("/11", 510.0)] {
        beaten().steps((Path::new(folder), Asking::Place), now);
        said.push(found(now + 9.0));
        beaten().returned(Path::new(folder), By::Step).unwrap();
    }
    drop(Beaten::stepped(&guard.beaten));
    said.push(found(549.0));
    let warns = crate::WARNING_LEVEL;
    let run = |(out, beats): (u32, u32), over: &str, folder: &str| {
        vec![format!(
            "{warns}disk-guard: the heartbeat's thread found the step out at {out} of \
             its last {beats} beats, the step's thread having reached neither its \
             status nor a beat of a pass for at least {over}: it is out now on a \
             lookup of {folder}, for 9 s"
        )]
    };
    let ended = |lasted: &str| {
        vec![format!(
            "disk-guard: the heartbeat's thread finds the step's thread reached its \
             status or a beat of a pass again, {lasted} after it first found the \
             step out"
        )]
    };
    let quiet = Vec::new;
    let (second, fourth) = (run((2, 2), "30 s", "/1"), run((4, 4), "1 m 30 s", "/3"));
    let running = [second, quiet(), fourth, quiet(), quiet(), quiet()];
    let alone = [ended("4 m"), quiet(), quiet(), quiet()];
    let after = run((4, 5), "2 m", "/10");
    let last = [run((2, 2), "30 s", "/9"), quiet(), quiet(), after, quiet()];
    let expected = [
        &[quiet()][..],
        &running[..],
        &[run((8, 8), "3 m 30 s", "/7")][..],
        &alone[..],
        &[quiet()][..],
        &last[..],
        &[ended("3 m")][..],
    ];
    assert_eq!(
        (said, named),
        (expected.concat(), [true; 3]),
        "a step found out at beat after beat, on another folder at each and its \
         status reached at none, wasn't named as a run at the second, the fourth \
         and the eighth alone, with what it was out on then; or a folder was said \
         to have answered; or the run's end wasn't said, once, by a beat that found \
         the status reached, with the step out again or in; or a beat that found \
         the step in said a thing, or the first to find it out after wasn't named \
         as four of the run's five; or one asking out through four beats wasn't \
         named as itself at the second, or was named as a run too, or had the end \
         of a run said after it; \
         or an asking a run named, out still at the beat after, wasn't named as \
         itself, or wasn't said to have answered"
    );
}

// The heartbeat's thread stamps the status so that a guard at
// work reads as one. With the step's own thread out on a measure
// the guard clears nothing: stamped all the while, a guard one
// silent disk held for a day read as at work, where the desktop
// called it silent while that measure held the status. It
// measures no disk then, where a pacer's beat measures the
// disks the heartbeat's thread isn't out on all the same; and
// each once with nothing out, where a place won't say which
// disk it is on as well: the case's places are on no disk,
// which it holds itself to.
#[test]
fn the_heartbeats_thread_writes_nothing_while_the_steps_own_is_out_on_a_measure() {
    let (home, mut guard) = of_two_disks();
    let asked = Arc::new(Mutex::new(Vec::new()));
    let asks = Arc::clone(&asked);
    guard.measure_with(Arc::new(move |path| {
        asks.lock().unwrap().push(path.to_owned());
        Ok(room(60))
    }));
    let (written, out) = (home.path().join("status.json"), Path::new("/one"));
    let (mut beat, mut pacers) = (guard.beats(), guard.beating());
    let mut within = Vec::new();
    for by in [By::Step, By::Heartbeat] {
        guard.beaten.lock().unwrap().begins(out, 0.0, by);
        // Each thread's beat, made while the other's is out.
        match by {
            By::Step => beat(),
            By::Heartbeat => pacers(),
        }
        within.push((
            std::mem::take(&mut *asked.lock().unwrap()),
            written.exists(),
        ));
        guard.beaten.lock().unwrap().returned(out, by);
    }
    beat();
    let (one, two) = (PathBuf::from("/one"), PathBuf::from("/two"));
    let unsaid = crate::pool::pool(&two).is_err();
    assert_eq!(
        (within, std::mem::take(&mut *asked.lock().unwrap()), unsaid),
        (
            vec![(vec![], false), (vec![two.clone()], true)],
            vec![one, two],
            true
        ),
        "the heartbeat's thread wrote a status, or measured a disk, while the \
         step's own was out on a measure; or a pacer's beat wrote none while the \
         heartbeat's was, or measured the disk that was out or not the other; or \
         a beat with nothing out measured a disk more than once or not at all; \
         or the case's place says which disk it is on, and so proves nothing of \
         one that won't"
    );
}

// A pass's pacer beats on the step's own thread, so a measure
// its beat is out on is the step's: held as any beat's, the
// heartbeat's thread went on stamping the status of a guard
// that one silent disk kept from every step.
#[test]
fn a_pacers_beat_out_on_a_measure_is_the_steps_own_thread_out() {
    type Beat = Box<dyn FnMut() + Send>;
    let (home, mut guard) = of_two_disks();
    let heartbeat: Arc<Mutex<Option<Beat>>> = Arc::default();
    let (within, wrote) = (Arc::clone(&heartbeat), Arc::new(Mutex::new(None)));
    let (written, found) = (home.path().join("status.json"), Arc::clone(&wrote));
    guard.measure_with(Arc::new(move |_| {
        let beat = within.lock().unwrap().take();
        if let Some(mut beat) = beat {
            beat();
            *found.lock().unwrap() = Some(written.exists());
        }
        Ok(room(60))
    }));
    *heartbeat.lock().unwrap() = Some(guard.beats());
    guard.beating()();
    let after = home.path().join("status.json").exists();
    assert_eq!(
        (*wrote.lock().unwrap(), after),
        (Some(false), true),
        "the heartbeat's thread wrote a status while a pacer's beat was out on a \
         measure, or made no beat there; or the pacer's beat wrote none once its \
         measures had answered"
    );
}

// A forecast is a span from the status's last stamp, and a
// measure is taken as of its own moment: uncounted down to it, a
// forecast a failed measure set aside was said again late by as
// long as lay between the stamp and the failure, and counted
// down twice over from the stamp to the read. One said out that
// comes back failed is said to have failed.
#[test]
fn a_measure_is_taken_with_each_forecast_counted_down_to_it() {
    let (_home, guard) = of_two_disks();
    let mut beaten = guard.beaten.lock().unwrap();
    let status = beaten.status.as_mut().unwrap();
    status.heartbeat = 1000.0;
    for disk in &mut status.filesystems {
        disk.forecast = Some(60.0);
    }
    let (judged, one) = (
        (&guard.config.bands, None),
        (Path::new("/one"), By::Heartbeat),
    );
    let short = Err(io::Error::other("short"));
    beaten.begins(one.0, 1000.0, one.1);
    for found in [1010.0, 1020.0] {
        beaten.asks(found, By::Step);
    }
    let failed = beaten.answered(one, (&short, Moment::now(1030.0)), judged);
    beaten.answered(one, (&Ok(room(50)), Moment::now(1035.0)), judged);
    let status = beaten.status.as_mut().unwrap();
    status.beats(1040.0);
    let warns = crate::WARNING_LEVEL;
    let forecasts: Vec<_> = (status.filesystems.iter().map(|disk| disk.forecast)).collect();
    assert_eq!(
        (forecasts, failed),
        (
            vec![Some(20.0), Some(20.0)],
            Some(format!(
                "{warns}disk-guard: /one failed its measure after 30 s: short"
            ))
        ),
        "a forecast of a minute, set aside half a minute on by a measure that \
         failed and said again by one that read, isn't twenty seconds forty on, \
         or the other disk's, which no measure touched, isn't; or a measure \
         said out that came back failed isn't said to have"
    );
}

// A pass's own measure is told to the row of its disk alone,
// and of a disk the status says no row of to nothing: told to
// another's row, a pass's failure said a disk unmeasured that
// measured, and kept for the journal with no row, it was
// counted of a disk the status never said.
#[test]
fn a_passes_measure_is_told_to_its_disks_row_and_of_a_disk_with_no_row_to_nothing() {
    let (_home, guard) = of_two_disks();
    let short = Err(io::Error::other("short"));
    let told = |path: &str| {
        let (found, judged) = ((&short, Moment::now(10.0)), (&guard.config.bands, None));
        Beaten::told_by_pass(&guard.beaten, Path::new(path), found, judged);
        let beaten = guard.beaten.lock().unwrap();
        let rows = &beaten.status.as_ref().unwrap().filesystems;
        let unmeasured: Vec<_> = (rows.iter().map(|row| row.unmeasured.is_some())).collect();
        (unmeasured, beaten.missed != Missing::default())
    };
    assert_eq!(
        [told("/three"), told("/two")],
        [(vec![false, false], false), (vec![false, true], true)],
        "a pass's measure that failed was told to a row of a disk the status says \
         none of, or kept for the journal; or one of the second disk wasn't told \
         to its row alone and kept for the step's write to tell"
    );
}

// A measure that unwinds returns no answer to take: left held
// as out, its disk was measured by no beat after it for as long
// as the guard ran. The heartbeat's unwinds here and a pass's
// pacer's is the beat after: a thread heeds only the other's
// measures, so its own next beat shows nothing of one left out.
#[test]
fn a_disk_whose_measure_unwound_is_measured_by_the_beat_after() {
    let (_home, mut guard) = of_two_disks();
    let asked = Arc::new(AtomicU32::new(0));
    let asks = Arc::clone(&asked);
    guard.measure_with(Arc::new(move |_| {
        let nth = asks.fetch_add(1, Ordering::Relaxed);
        assert!(
            nth > 0,
            "the first measure unwinds, as the case means it to"
        );
        Ok(room(60))
    }));
    let mut beat = guard.beats();
    let unwound = catch_unwind(AssertUnwindSafe(&mut beat)).is_err();
    guard.beating()();
    assert_eq!(
        (unwound, asked.load(Ordering::Relaxed)),
        (true, 3),
        "the first measure didn't unwind, or the beat after it didn't measure both \
         disks, the one whose measure unwound among them"
    );
}

// Asked with the status let go, a beat's answer can reach the
// status after a pass's own measure was told or a step wrote:
// taken all the same, a failure from before that read said the
// disk unmeasured, and a read from before a failure said it
// measured, each counted or ending what the beats missed.
#[test]
fn an_answer_that_finds_a_newer_word_of_its_disk_says_nothing() {
    let bands = Bands {
        filling: Size::Percent(30.0),
        nearly_full: Size::Percent(16.0),
        critically_full: Size::Percent(5.0),
        target: Size::Percent(40.0),
    };
    let taken = |failed: Option<(u32, u32)>, reads: bool, turn: u32| {
        let room = Space {
            total: 1000,
            free: 400,
            btrfs: None,
        };
        let found = reads
            .then_some(room)
            .ok_or_else(|| io::Error::other("short"));
        let (mut missing, mut disk) = (Missing::default(), row(500, 50, failed));
        takes(&mut missing, &mut disk, (&found, at(turn)), (&bands, None));
        let counted = missing != Missing::default();
        (disk.free, disk.unmeasured.is_some(), counted)
    };
    assert_eq!(
        [
            // A failure and a read from before the row's own read.
            taken(None, false, 40),
            taken(None, true, 40),
            // A read from before the row's last failure.
            taken(Some((55, 60)), true, 58),
            // And each made after the row's word, which stands.
            taken(None, false, 70),
            taken(Some((55, 60)), true, 70),
        ],
        [
            (500, false, false),
            (500, false, false),
            (500, true, false),
            (500, true, true),
            (400, false, false),
        ],
        "a measure's answer wasn't left unsaid where the row holds a newer read or \
         failure, or wasn't taken where it is the newer: the room, whether the disk \
         is unmeasured, and whether a failure is kept for the journal"
    );
}
