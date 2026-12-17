//! A step's word and the beats' on whether a disk measures, weighed
//! by the order of the guard's measures: what a step writes as its
//! pass ends, and after a beat read or failed since its own measure.

use crate::daemon::{CALM, Home, tick, wall};
use crate::giving_way_steps::{resting, room};
use crate::surveying::after;
use crate::unmeasured::{held, measures_said, watching};
use disk_guard::clock::Tick;
use disk_guard::daemon::Guard;
use std::fs;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::thread;

/// Set in the process whose lines a case reads, to the case's name.
const SAYING: &str = "DISK_GUARD_TEST_WEIGHED_SAYS";

/// What that process says before how many of its measures failed.
const FAILED: &str = "measures the case failed: ";

/// What the process of the case `name` said of its disk's measures
/// as it ran again, and how a line of them counts that process's
/// failed measures, each a beat that went unread. None in that
/// process itself, which says its `failed` for this to read: a beat
/// of a pass's own pacer, due ten seconds in, fails a measure more
/// in one run than in another.
pub(crate) fn said_of_failed(name: &str, failed: impl std::fmt::Display) -> Option<(Said, String)> {
    if std::env::var(SAYING).is_ok_and(|asked| asked == name) {
        disk_guard::tell(&mut std::io::stderr(), format_args!("{FAILED}{failed}"));
        return None;
    }
    let said = crate::said_in(name, SAYING, name);
    let failed = said.lines().find_map(|line| line.strip_prefix(FAILED));
    let counted = match failed.expect("the case's process says how many measures it failed") {
        "1" => "1 beat went unread, at ".to_owned(),
        failed => format!("{failed} beats went unread, the first at "),
    };
    Some((measures_said(&said), counted))
}

/// Each line a process said of a measure: whether it warns, and
/// what follows the failure's own words.
pub(crate) type Said = Vec<(bool, String)>;

/// A beat for a measure to run, as one comes in the midst of a pass,
/// and whether the disk fails its measures, as it does while that
/// beat is made, and one was asked of it meanwhile; with how many
/// measures of the disk failed, and whether the beat is made no
/// longer, the pass's measure after it having been asked.
#[derive(Default)]
struct Within {
    beat: Mutex<Option<Box<dyn FnMut() + Send>>>,
    failing: AtomicBool,
    asked: AtomicBool,
    failed: AtomicU64,
    spent: AtomicBool,
}

impl Within {
    /// Whether a measure asked now fails, as the beat's own does.
    fn fails(&self) -> bool {
        let failing = self.failing.load(Ordering::Relaxed);
        self.asked.fetch_or(failing, Ordering::Relaxed);
        failing
    }

    /// Makes the beat, which can't measure the disk, and answers
    /// whether it asked a measure: one made within another beat's
    /// measure finds that measure out, and asks none.
    fn beats(&self) -> bool {
        let beat = self.beat.lock().unwrap().take();
        let mut beat = beat.expect("a beat to make: none is made within itself or once spent");
        self.asked.store(false, Ordering::Relaxed);
        self.failing.store(true, Ordering::Relaxed);
        beat();
        self.failing.store(false, Ordering::Relaxed);
        *self.beat.lock().unwrap() = Some(beat);
        self.asked.load(Ordering::Relaxed)
    }

    /// A measure that fails, counted.
    fn failed(&self) -> std::io::Result<disk_guard::band::Space> {
        self.failed.fetch_add(1, Ordering::Relaxed);
        Err(std::io::Error::other("no room read"))
    }
}

/// The status a step writes whose pass cleared a cold entry from a
/// nearly full disk, where a beat couldn't measure the disk in the
/// midst of the pass, once the entry went, and the pass's measure
/// right after that beat found `closing` MiB free, or failed too;
/// with since when the status that beat wrote said the disk
/// unmeasured. The step's own measure finds 10 MiB free and the
/// pass's first 12. Where `early`, a beat couldn't measure the disk
/// just before that one, and a second couldn't once the entry went
/// and that first beat was made, with since when the early beat's
/// status said the disk unmeasured before the other. A beat of
/// the pass's own pacer that comes first once the entry went, as
/// one is due ten seconds into a pass, can't measure the disk
/// either: a beat made within it finds its measure out and asks
/// none, and is made again within the pass's measure.
fn beaten_as_its_pass_closes(early: bool, closing: Option<u64>) -> (serde_json::Value, Since) {
    let (home, _, since, _) = stepped_as_its_pass_closes(early, closing);
    (home.status(), since)
}

/// Since when a status said its disk unmeasured as each of two
/// beats had written it.
type Since = [Option<f64>; 2];

/// The home and the guard of `beaten_as_its_pass_closes`, as its
/// step ends, with since when the status said the disk unmeasured
/// after the early beat and after the first once the entry went,
/// and how many measures failed through the step. Every measure
/// the guard makes after fails where the pass's last did, and
/// makes no beat.
pub(crate) fn stepped_as_its_pass_closes(
    early: bool,
    closing: Option<u64>,
) -> (Home, Guard, Since, u64) {
    let home = Home::new();
    let out = home.cold_scratch("one").join("out");
    let mut guard = home.guard(resting(&home));
    let (within, made) = (Arc::new(Within::default()), AtomicU64::new(0));
    let (beats, since) = (Arc::clone(&within), Arc::new(Mutex::new([None; 2])));
    let (found, written) = (Arc::clone(&since), home.root.join("status.json"));
    // Since when the status a beat just wrote says the disk unmeasured.
    let said = move || {
        let status = fs::read_to_string(&written).unwrap();
        held(&serde_json::from_str(&status).unwrap()).1
    };
    guard.measure_with(Arc::new(move |_| {
        let closes = || closing.map_or_else(|| beats.failed(), |free| Ok(room(free)));
        if beats.fails() {
            return beats.failed();
        }
        if out.exists() {
            let nth = made.fetch_add(1, Ordering::Relaxed);
            if early && nth == 1 {
                assert!(
                    beats.beats(),
                    "the beat before the pass's first measure asked no measure of the \
                     disk, so the outage holds one failure and not the two of the case"
                );
                found.lock().unwrap()[0] = said();
            }
            return Ok(room(if nth == 0 { 10 } else { 12 }));
        }
        // What each beat's status said stays as that beat wrote it:
        // read again at every later measure, it was whatever the
        // status said at the guard's last.
        if beats.spent.load(Ordering::Relaxed) {
            return closes();
        }
        if !beats.beats() {
            return beats.failed();
        }
        found.lock().unwrap()[1] = said();
        if early {
            assert!(
                beats.beats(),
                "the second beat once the entry went asked no measure of the disk, so \
                 one failure follows the pass's read and not the two of the case"
            );
        }
        beats.beat.lock().unwrap().take();
        beats.spent.store(true, Ordering::Relaxed);
        closes()
    }));
    *within.beat.lock().unwrap() = Some(guard.beating());
    guard.step(&tick(), &CALM).unwrap();
    let since = *since.lock().unwrap();
    (home, guard, since, within.failed.load(Ordering::Relaxed))
}

// A step writes again as its pass ends, hours after it measured: by
// then what the beats found is the newer word, and written as the
// step held it, a disk no beat could measure was said measured. The
// room a pass read is as new as the measure that read it and not as
// the pass's end: a pass that ends on a measure that fails holds a
// room from before the beats' failure, which stands, with the room
// the pass read last: the beats' status was told that room as it
// was read, so the two hold one room and the case tells none apart.
#[test]
fn a_pass_that_ends_on_a_measure_that_fails_keeps_the_beats_word_over_its_own_room() {
    let (status, [_, beaten]) = beaten_as_its_pass_closes(false, None);
    let (free, since, why) = held(&status);
    assert_eq!(
        (
            status["last"]["end"]
                .as_str()
                .map(|end| end.starts_with("failed")),
            free,
            since.is_some() && since == beaten,
            why.as_deref()
        ),
        (Some(true), Some(room(12).free), true, Some("no room read")),
        "a pass that read its disk, and ended on a measure that failed after a beat's \
         did, didn't leave the disk unmeasured since the beat said so, {beaten:?}, \
         with the room the pass read last: {status}"
    );
    // The row is said whole as the room it holds, and the machine's
    // sentence after it.
    let (disk, total) = (&status["filesystems"][0], room(12).total);
    let says = "can't be measured; it was nearly full, with 12.0 MiB free when last measured.";
    let ends = |said: &serde_json::Value| said.as_str().is_some_and(|said| said.ends_with(says));
    assert_eq!(
        (
            disk["size"].as_u64(),
            disk["used"].as_u64(),
            ends(&disk["says"]),
            ends(&status["says"])
        ),
        (Some(total), Some(total - room(12).free), true, true),
        "a row that took a beat's word over its own isn't said with the size and the \
         used of the room it holds, or the disk's sentence or the machine's says \
         another room: {status}"
    );
}

// A measure of the pass's own that reads after a beat couldn't is the
// newer word: kept under the beat's failure, a disk the pass had just
// measured was said unmeasured until the next beat.
#[test]
fn a_pass_whose_measure_reads_after_a_beat_couldnt_says_the_disk_measured() {
    let (status, _) = beaten_as_its_pass_closes(false, Some(60));
    let disk = &status["filesystems"][0];
    assert_eq!(
        (
            status["last"]["end"].as_str(),
            disk["band"].as_str(),
            held(&status)
        ),
        (
            Some("reached"),
            Some("healthy"),
            (Some(room(60).free), None, None)
        ),
        "a pass whose measure read after a beat couldn't measure its disk left the \
         disk said unmeasured, or not with the room that measure read: {status}"
    );
}

// What stands to be told is worked out from the band written. A step
// that can't measure takes the fuller room a beat read since its own
// last measure, and the notice of a nearly full disk with it: worked
// out before, from the step's healthy band, none was said.
#[test]
fn a_step_that_takes_a_beats_fuller_room_says_the_notice_of_it() {
    let (home, start) = (Home::new(), wall());
    let (mut guard, free) = watching(&home);
    free.store(60, Ordering::Relaxed);
    guard.step(&after(start, 0.0), &CALM).unwrap();
    free.store(10, Ordering::Relaxed);
    guard.beating()();
    free.store(0, Ordering::Relaxed);
    guard.step(&after(start, 5.0), &CALM).unwrap();
    let status = home.status();
    let body = status["notice"]["body"].as_str();
    let why = Some("no room read".to_owned());
    let disk = &status["filesystems"][0];
    assert_eq!(
        (
            held(&status),
            disk["band"].as_str(),
            disk["used"].as_u64(),
            body.is_some_and(|body| body.contains("10.0 MiB"))
        ),
        (
            (Some(room(10).free), Some(start + 5.0), why),
            Some("nearly-full"),
            Some(room(10).total - room(10).free),
            true
        ),
        "a step that couldn't measure a disk didn't take the room, what is used and the \
         band a beat read since its own measure, or said no notice of a nearly full \
         disk: {status}"
    );
}

// A step that fails after a beat read begins an outage of its own:
// dated by the step's first failure, from before that read, it was
// said to have lasted through a measure that read, beside the room
// from before both.
#[test]
fn a_step_that_fails_after_a_beat_read_dates_its_outage_from_that_failure() {
    let (home, start) = (Home::new(), wall());
    let (mut guard, free) = watching(&home);
    guard.step(&after(start, 0.0), &CALM).unwrap();
    free.store(0, Ordering::Relaxed);
    guard.step(&after(start, 5.0), &CALM).unwrap();
    free.store(12, Ordering::Relaxed);
    guard.beating()();
    free.store(0, Ordering::Relaxed);
    let again = start + 7200.0;
    guard.step(&after(again, 0.0), &CALM).unwrap();
    let first = held(&home.status());
    guard.step(&after(again, 5.0), &CALM).unwrap();
    let why = Some("no room read".to_owned());
    let anew = (Some(room(12).free), Some(again), why);
    assert_eq!(
        (first, held(&home.status())),
        (anew.clone(), anew),
        "a step that failed after a beat read didn't say the disk unmeasured since \
         that failure, with the room the beat read, or the step after moved either: {}",
        home.status()
    );
}

// A pass's own measure is told to the beats' status as it ends, as
// a beat's is. Its read between beats that couldn't measure ends the
// outage the first began, so the disk is unmeasured since the first
// to fail after it: untold, the beats held one outage through the
// read, and the step that read between dated the next from their
// last failure. The journal's outage is the step's own and spans
// that read: it counts the early beat with those after, where the
// status dates the disk from the first after. The count is what
// this case holds of the journal: its date is said to the second,
// and these beats are less than one apart, so that the date
// outlasts a read is the crate's case of what the beats missed.
#[test]
fn a_pass_that_read_between_beats_that_couldnt_dates_the_outage_from_the_first_after() {
    let name = "weighed::\
                a_pass_that_read_between_beats_that_couldnt_dates_the_outage_from_the_first_after";
    let (home, _, [early, after], failed) = stepped_as_its_pass_closes(true, None);
    let status = home.status();
    let (free, since, why) = held(&status);
    assert_eq!(
        (
            free,
            since.is_some() && since == after && since != early,
            why.as_deref()
        ),
        (Some(room(12).free), true, Some("no room read")),
        "a disk a beat couldn't measure before its pass read it, and two after, isn't \
         said unmeasured since the first of those two, as that beat's status said it, \
         {after:?}, and not since the early beat's {early:?}, with the room the pass \
         read: {status}"
    );
    let Some((said, counted)) = said_of_failed(name, failed) else {
        return;
    };
    assert!(
        said.len() == 1 && said[0].0 && said[0].1.contains(&counted),
        "the journal wasn't told once, as a warning, of one outage that counts the \
         beat before the pass's read with those after it, each measure that failed, \
         {counted:?}: {said:?}"
    );
}

// A pass's measure that fails is a word as a beat's is. The step
// that ends on it writes the disk unmeasured with no beat having
// said so: written from the pass's last read, it was said measured
// until the step after. It is counted with the beats the journal is
// told of: uncounted, the status said a disk unmeasured that the
// journal held no line of. The disk is unmeasured from the first
// measure to fail, the pass's own, and no earlier, as its last read
// or the step's beginning are: held from below alone, since the
// pass and its pacer ask on threads of their own and which stamped
// first is nothing a case can say. A beat of the pass's pacer, due ten
// seconds in, fails its measure too and says the disk unmeasured
// whatever the pass told: the journal's count is held to the
// measures that failed, and the case in the crate holds the telling.
#[test]
fn a_pass_whose_measure_fails_with_no_beat_since_says_the_disk_unmeasured() {
    let name = "weighed::a_pass_whose_measure_fails_with_no_beat_since_says_the_disk_unmeasured";
    let (home, before) = (Home::new(), wall());
    let out = home.cold_scratch("one").join("out");
    let mut guard = home.guard(resting(&home));
    let (made, failed) = (AtomicU64::new(0), Arc::new(Mutex::new(Vec::new())));
    let asked = Arc::clone(&failed);
    guard.measure_with(Arc::new(move |_| {
        if !out.exists() {
            asked.lock().unwrap().push(wall());
            return Err(std::io::Error::other("no room read"));
        }
        let nth = made.fetch_add(1, Ordering::Relaxed);
        Ok(room(if nth == 0 { 10 } else { 12 }))
    }));
    // The step's clock is two hours behind the wall's, as it is
    // once the machine has slept through that much of a step: a
    // pass tells the status by the wall, as a beat does.
    let behind = Tick {
        wall: before - 7200.0,
        ..tick()
    };
    guard.step(&behind, &CALM).unwrap();
    let status = home.status();
    let (free, since, why) = held(&status);
    let failed = failed.lock().unwrap().clone();
    let first = failed.first().copied();
    let from = |since: f64| first.is_some_and(|first| first <= since) && since <= wall();
    assert_eq!(
        (free, since.is_some_and(from), why.as_deref()),
        (Some(room(12).free), true, Some("no room read")),
        "a pass whose last measure failed, with no beat since its last read, left the \
         disk said measured, or not since its first measure to fail by the wall's \
         clock, asked at {first:?}, or not with the room the pass read last: {status}"
    );
    let Some((said, counted)) = said_of_failed(name, failed.len()) else {
        return;
    };
    assert!(
        said.len() == 1 && said[0].0 && said[0].1.contains(&counted),
        "a pass's measure that failed with no beat since wasn't told to the journal \
         once, as a warning, counted with what the beats missed, {counted:?}: {said:?}"
    );
}

// A beat asks a disk with the status let go: the heartbeat's thread
// is held by a disk that won't answer, and the pass's own pacer
// beats on the step's, writes the status as it stands and measures
// nothing, the second saying which disk is out. Only the first
// measure is held, so one a beat made beside it is counted and
// waited for by none. The heartbeat's beat stamps the status as it
// writes, once its measure has answered: stamped as it began, its
// write put the status's heartbeat back behind the pacer's. A beat
// that held the status through its measure is the one thing no
// assert here says, since behind it the pacer's never returns: the
// case in the crate that tries the status within each measure
// fails for it. The lines' order is this case's own, which makes
// each beat in turn, and proves nothing of two that race.
#[test]
fn a_pacers_beat_made_while_the_heartbeat_is_out_writes_and_measures_nothing() {
    let name = "weighed::a_pacers_beat_made_while_the_heartbeat_is_out_writes_and_measures_nothing";
    let home = Home::new();
    let (mut guard, _) = watching(&home);
    guard.step(&tick(), &CALM).unwrap();
    let measures = Arc::new(AtomicU64::new(0));
    let (asked, asks) = mpsc::channel();
    let (answer, answers) = mpsc::channel();
    let (made, answers) = (Arc::clone(&measures), Mutex::new(answers));
    guard.measure_with(Arc::new(move |_| {
        if made.fetch_add(1, Ordering::Relaxed) == 0 {
            asked.send(()).unwrap();
            answers.lock().unwrap().recv().unwrap();
        }
        Ok(room(12))
    }));
    let (heartbeat, mut pacers) = (guard.beats(), guard.beating());
    let heartbeat = thread::spawn(heartbeat);
    asks.recv().unwrap();
    let (written, stamped) = (
        home.root.join("status.json"),
        home.status()["heartbeat"].as_f64(),
    );
    fs::remove_file(&written).unwrap();
    pacers();
    pacers();
    let paced = written.exists().then(|| home.status());
    let wrote = paced.as_ref().map(|status| {
        let heartbeat = status["heartbeat"].as_f64();
        (held(status).0, heartbeat != stamped)
    });
    let within = (measures.load(Ordering::Relaxed), wrote);
    answer.send(()).unwrap();
    heartbeat.join().unwrap();
    let status = home.status();
    let paced = paced.and_then(|status| status["heartbeat"].as_f64());
    let answered = (
        measures.load(Ordering::Relaxed),
        held(&status).0,
        status["heartbeat"].as_f64() >= paced,
    );
    pacers();
    assert_eq!(
        (within, answered, measures.load(Ordering::Relaxed)),
        (
            (1, Some((Some(room(10).free), true))),
            (1, Some(room(12).free), true),
            2
        ),
        "a beat made while another's measure was out measured the disk too, or wrote no \
         status with the room last read and a heartbeat of its own; or the answer \
         wasn't taken once it came, or was written with a heartbeat from before the \
         pacer's, or the beat after it measured nothing"
    );
    if std::env::var(SAYING).is_ok_and(|asked| asked == name) {
        return;
    }
    let said = crate::said_in(name, SAYING, name);
    let said: Vec<_> = (said.lines())
        .filter(|line| line.contains(" answered a measure ") || line.contains(" its measure "))
        .collect();
    let warns = disk_guard::WARNING_LEVEL;
    assert!(
        said.len() == 2
            && said[0].starts_with(&format!("{warns}disk-guard: "))
            && said[0].contains(" hasn't answered a measure for ")
            && said[1].starts_with("disk-guard: ")
            && said[1].contains(" answered its measure after "),
        "two beats made while another's measure was out didn't say once, as a warning, \
         that the disk hadn't answered, with one line after as it did: {said:?}"
    );
}
