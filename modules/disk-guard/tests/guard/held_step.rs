//! A step held at its own measure of a disk: what the heartbeat's
//! thread does with the status meanwhile, and what the guard says
//! of the disk that holds it.

use crate::daemon::{CALM, Home, wall};
use crate::giving_way_steps::{resting, room};
use crate::surveying::after;
use crate::unmeasured::{held, watching};
use disk_guard::daemon::{Guard, Places};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, mpsc};

/// Set in the process whose lines a case reads, to the case's name.
const SAYING: &str = "DISK_GUARD_TEST_HELD_STEP_SAYS";

type Beat = Box<dyn FnMut() + Send>;

/// How many measures were made by the end of the heartbeat's two
/// beats within the step's own, and the heartbeat the status file
/// said then.
type Within = Arc<Mutex<Option<(u64, Option<f64>)>>>;

/// The heartbeat the status file at `written` says, none where
/// there is no file.
fn heartbeat_of(written: &Path) -> Option<f64> {
    let said = fs::read_to_string(written).ok()?;
    let said: serde_json::Value = serde_json::from_str(&said).ok()?;
    said["heartbeat"].as_f64()
}

/// Has the next measure `guard` makes stay out for two beats of the
/// heartbeat's thread, each made within it: the one order of the
/// two threads in which the step is out at each beat, made on one
/// thread so that no clock decides it.
fn held_for_two_beats(home: &Home, guard: &mut Guard) -> Within {
    let beats: Arc<Mutex<Option<Beat>>> = Arc::default();
    let (made, within) = (Arc::new(AtomicU64::new(0)), Within::default());
    let (out, found, written) = (
        Arc::clone(&beats),
        Arc::clone(&within),
        home.root.join("status.json"),
    );
    guard.measure_with(Arc::new(move |_| {
        made.fetch_add(1, Ordering::Relaxed);
        let beat = out.lock().unwrap().take();
        if let Some(mut beat) = beat {
            beat();
            beat();
            let by_then = (made.load(Ordering::Relaxed), heartbeat_of(&written));
            *found.lock().unwrap() = Some(by_then);
        }
        Ok(room(12))
    }));
    *beats.lock().unwrap() = Some(guard.beats());
    within
}

/// Steps the guard of `case`, its module named, through a measure
/// two heartbeats long, and asserts the status file went unstamped
/// within it and the disk was named once. A guard that `stepped`
/// before has a status of its own; one that hadn't finds the one
/// the last guard left.
fn held_at_a_step(case: &str, stepped: bool) {
    let (home, start) = (Home::new(), wall());
    let (mut guard, _) = watching(&home);
    let written = home.root.join("status.json");
    if stepped {
        guard.step(&after(start, 0.0), &CALM).unwrap();
    } else {
        fs::write(&written, r#"{"heartbeat": 1.0, "filesystems": []}"#).unwrap();
    }
    let stamped = heartbeat_of(&written);
    let within = held_for_two_beats(&home, &mut guard);
    guard.step(&after(start, 5.0), &CALM).unwrap();
    let within = within.lock().unwrap().take();
    let status = home.status();
    let after_it = (
        held(&status).0,
        status["heartbeat"].as_f64() > stamped && stamped.is_some(),
    );
    assert_eq!(
        (within, after_it),
        (Some((1, stamped)), (Some(room(12).free), true)),
        "the heartbeat's thread stamped the status while the step was out on its own \
         measure, or measured the disk the step was out on; or the step that was \
         held wrote no status of its own with what it read: {status}"
    );
    if std::env::var(SAYING).is_ok_and(|asked| asked == case) {
        return;
    }
    let said = crate::said_in(case, SAYING, case);
    let said: Vec<_> = (said.lines())
        .filter(|line| line.contains(" answered a measure ") || line.contains(" its measure "))
        .collect();
    let warns = disk_guard::WARNING_LEVEL;
    let disk = status["filesystems"][0]["path"]
        .as_str()
        .unwrap_or_default();
    let waits = "; until it does the guard's steps wait on it, and its status goes unstamped";
    assert!(
        said.len() == 2
            && said[0].starts_with(&format!(
                "{warns}disk-guard: {disk} hasn't answered a measure for "
            ))
            && said[0].ends_with(waits)
            && said[1].starts_with(&format!("disk-guard: {disk} answered its measure after ")),
        "two heartbeats made while the step was out on its own measure didn't say \
         once, as a warning, that {disk} hadn't answered and what waits on it, with \
         one line after as it did: {said:?}"
    );
}

// A guard with no pass at work measures each disk itself at every
// step, and waits there for one that won't answer. That measure
// was held as out by nothing: the heartbeat's thread asked the disk
// too and went out after it, or stamped the status all the while,
// and no line said which disk held the guard. The step's own is
// out as a pacer's beat is: the status goes unstamped until the
// desktop calls the guard silent, and the second heartbeat to find
// it so names the disk.
#[test]
fn an_idle_guard_held_at_its_measure_goes_unstamped_and_names_the_disk() {
    let name = "held_step::an_idle_guard_held_at_its_measure_goes_unstamped_and_names_the_disk";
    held_at_a_step(name, true);
}

// A pass measures its own disk as it works, and waits there as a
// step does at its start. Held as out by nothing, a pass a silent
// disk kept at its measure was stamped as at work by the
// heartbeat's thread for as long as the disk was silent.
#[test]
fn a_pass_held_at_a_measure_of_its_disk_goes_unstamped() {
    let home = Home::new();
    let out = home.cold_scratch("one").join("out");
    let mut guard = home.guard(resting(&home));
    let beats: Arc<Mutex<Option<Beat>>> = Arc::default();
    let stamps = Arc::new(Mutex::new(Vec::new()));
    let (within, found, written) = (
        Arc::clone(&beats),
        Arc::clone(&stamps),
        home.root.join("status.json"),
    );
    guard.measure_with(Arc::new(move |_| {
        if out.exists() {
            return Ok(room(10));
        }
        // Once the entry went, each measure of the pass's is out
        // for a heartbeat, which is made within none of its own.
        let beat = within.lock().unwrap().take();
        if let Some(mut beat) = beat {
            let before = heartbeat_of(&written);
            beat();
            let unstamped = before.is_some() && heartbeat_of(&written) == before;
            found.lock().unwrap().push(unstamped);
            *within.lock().unwrap() = Some(beat);
        }
        Ok(room(60))
    }));
    *beats.lock().unwrap() = Some(guard.beats());
    guard.step(&after(wall(), 0.0), &CALM).unwrap();
    let stamps = stamps.lock().unwrap().clone();
    let status = home.status();
    assert!(
        !stamps.is_empty() && stamps.iter().all(|unstamped| *unstamped),
        "a pass made no measure of its disk once its entry went, or the heartbeat's \
         thread stamped the status while one was out, true where it didn't: \
         {stamps:?}, of {status}"
    );
    assert_eq!(
        (status["last"]["end"].as_str(), held(&status).0),
        (Some("reached"), Some(room(60).free)),
        "a pass held at its measures for a heartbeat each didn't end as it would \
         have, with the room it read: {status}"
    );
}

// Until a guard has a status of its own the heartbeat's thread
// stamps the one the last guard left, and finds out only the disks
// a status says. A first step held at its measure was so stamped
// as at work for as long as its disk was silent, and its disk, in
// no status yet, was never named.
#[test]
fn a_first_step_held_at_its_measure_stamps_nothing_and_names_the_disk() {
    let name = "held_step::a_first_step_held_at_its_measure_stamps_nothing_and_names_the_disk";
    held_at_a_step(name, false);
}

/// The thread a case makes the heartbeat's beat on, by its name.
const BEATS: &str = "held-step-heartbeat";

/// What a thread's first line says it does, of the disks it went
/// on to measure.
type First<'a> = &'a dyn Fn(&[PathBuf]) -> String;

/// Has the step's own thread go out behind the heartbeat's, as
/// `goes` has `guard` do it, and asserts what the process of the
/// case `name` said of it. The heartbeat's beat is made on a
/// thread of its own and held at its first measure until `goes`
/// is over, by words passed between the two: no clock orders
/// them. `first` says what the thread's first line says it does,
/// of the disks its thread went on to measure: a step looks up
/// which disk its first folder lies on before it measures any,
/// and a pacer's beat only measures.
fn followed_out(
    (name, first): (&str, First),
    home: &Home,
    mut guard: Guard,
    goes: impl FnOnce(&mut Guard),
) {
    let (went_out, went) = mpsc::channel();
    let (answers, answered) = mpsc::channel::<()>();
    let (out, until) = (Mutex::new(went_out.clone()), Mutex::new(answered));
    let silent: Arc<Mutex<Option<PathBuf>>> = Arc::default();
    let stepped: Arc<Mutex<Vec<PathBuf>>> = Arc::default();
    let (asked, measured) = (Arc::clone(&silent), Arc::clone(&stepped));
    guard.measure_with(Arc::new(move |path| {
        if std::thread::current().name() == Some(BEATS) {
            // Held until the step is over, and at no measure after.
            asked.lock().unwrap().get_or_insert_with(|| path.to_owned());
            out.lock().unwrap().send(true).unwrap();
            until.lock().unwrap().recv().ok();
        } else {
            measured.lock().unwrap().push(path.to_owned());
        }
        Ok(room(12))
    }));
    let mut beat = guard.beats();
    let beating = std::thread::Builder::new()
        .name(BEATS.to_owned())
        .spawn(move || {
            // For a beat that made no measure, or unwound before
            // one, so the case fails and doesn't wait for good.
            let _ended = Ended(went_out);
            beat();
        })
        .unwrap();
    let out_first = went.recv().unwrap();
    goes(&mut guard);
    answers.send(()).unwrap();
    drop(answers);
    beating.join().unwrap();
    let status = home.status();
    assert_eq!(
        (out_first, held(&status).0),
        (true, Some(room(12).free)),
        "the heartbeat's beat measured no disk; or the step's thread that followed \
         it out, or the beat once it was answered, wrote no status with what was \
         read: {status}"
    );
    if std::env::var(SAYING).is_ok_and(|asked| asked == name) {
        return;
    }
    let said = crate::said_in(name, SAYING, name);
    let said: Vec<_> = (said.lines())
        .filter(|line| line.contains(" hasn't answered ") || line.contains(" measure "))
        .filter(|line| !line.contains(" the measure of what holds "))
        .collect();
    let silent = silent.lock().unwrap().clone().unwrap_or_default();
    let disk = silent.display();
    let first = first(&stepped.lock().unwrap());
    // Which of its lines the step's thread says is by how long the
    // heartbeat's measure had been out, which is the machine's to
    // say: each opens on the disk that thread waits on, and ends
    // on what follows if it won't answer. What is the code's to
    // say is the pairing: the measure's answer is said after a
    // warning, and after no plain line; what the thread asks
    // first, which its first line says; and that a level says a
    // lookup or a measure once of the silent disk and once
    // beside it, four lines at the most of each, however many
    // folders and disks the thread asks; it writes into no state
    // here, which is said as a third kind.
    let plain = format!("disk-guard: the heartbeat's measure of {disk} is out as the step ");
    let warns = format!(
        "{}disk-guard: {disk} hasn't answered the heartbeat's measure for ",
        disk_guard::WARNING_LEVEL
    );
    let follows = |line: &&str| {
        (line.starts_with(&plain) || line.starts_with(&warns))
            && line.ends_with("the guard does nothing, and its status goes unstamped")
    };
    let answers = format!("disk-guard: {disk} answered its measure after ");
    let followed = said.iter().take_while(|line| follows(line)).count();
    let warned = said.iter().any(|line| line.starts_with(&warns));
    // What a line says the step asks, but for which folder or disk
    // and how long the measure was out: at which level, a lookup
    // or a measure, and of the silent disk or beside it.
    let asks = |line: &&str| {
        let (_, asks) = line.split_once(" the step ")?;
        let onto = [" on it: ", " itself: ", " it too: "];
        let onto = onto.iter().any(|onto| asks.contains(onto));
        Some((line.starts_with(&warns), asks.contains("looks up "), onto))
    };
    let asked: BTreeSet<_> = said[..followed].iter().map(asks).collect();
    assert!(
        said.first().is_some_and(|line| line.contains(&first))
            && followed > 0
            && asked.len() == followed
            && said.len() == followed + usize::from(warned)
            && said[followed..]
                .iter()
                .all(|line| line.starts_with(&answers)),
        "a thread of the step's that went out behind the heartbeat's, held at its \
         measure of {disk}, didn't say that the heartbeat's measure of the disk was \
         out and what the step asks, a lookup and a measure once each at a level \
         of the disk and once beside it, and first that it {}, with that \
         measure's answer said after a warning and after \
         nothing else: {said:?}",
        first.trim()
    );
}

/// Has the first lookup of `failing` that `guard` makes stay out
/// for two beats of the heartbeat's thread and then fail as stale,
/// every other answered as the machine does, and answers where
/// each path looked up is noted.
fn failing_after_two_beats(guard: &mut Guard, failing: &Path) -> Arc<Mutex<Vec<PathBuf>>> {
    ending_after_two_beats(guard, failing, || std::io::Error::other("stale"))
}

/// Has the first lookup of `ending` that `guard` makes stay out
/// for two beats of the heartbeat's thread and then end as
/// `ends` says, every other answered as the machine does, and
/// answers where each path looked up is noted. A lookup ends
/// here on an error alone: one that ends as not found is read
/// by the guard as no folder there.
fn ending_after_two_beats(
    guard: &mut Guard,
    ending: &Path,
    ends: fn() -> std::io::Error,
) -> Arc<Mutex<Vec<PathBuf>>> {
    let beats: Arc<Mutex<Option<Beat>>> = Arc::default();
    let asked: Arc<Mutex<Vec<PathBuf>>> = Arc::default();
    let (out, looks, ending) = (Arc::clone(&beats), Arc::clone(&asked), ending.to_owned());
    guard.lookup_with(Arc::new(move |path| {
        looks.lock().unwrap().push(path.to_owned());
        if path != ending {
            return disk_guard::pool::pool(path);
        }
        let beat = out.lock().unwrap().take();
        if let Some(mut beat) = beat {
            beat();
            beat();
        }
        Err(ends())
    }));
    *beats.lock().unwrap() = Some(guard.beats());
    asked
}

/// Whether the lines a guard `said` of the lookup of `asked`, out
/// for two beats and then failed, are two and no more: a warning
/// that it hasn't answered and one that it failed as stale, each
/// opening with that very name.
fn said_out_and_failed(said: &str, asked: &Path) -> bool {
    said_out_and_ended(said, asked, ("failed its lookup after ", ": stale"))
}

/// Whether the lines a guard `said` of the lookup of `asked`, out
/// for two beats, are two and no more: a warning that it hasn't
/// answered and a warning of how it `ended` and with `what`,
/// each opening with that very name.
fn said_out_and_ended(said: &str, asked: &Path, (ended, what): (&str, &str)) -> bool {
    let opens = format!(
        "{}disk-guard: {} ",
        disk_guard::WARNING_LEVEL,
        asked.display()
    );
    let said: Vec<_> = said
        .lines()
        .filter(|line| line.contains(" lookup "))
        .collect();
    said.len() == 2
        && said[0].starts_with(&format!("{opens}hasn't answered a lookup for "))
        && said[1].starts_with(&format!("{opens}{ended}"))
        && said[1].ends_with(what)
}

/// `text` with each made-up home under `base` named «HOME»: a case
/// run again in a child makes homes of other names, so what it says
/// of one is compared by what follows the home's own name.
fn homes_named(text: &str, base: &Path) -> String {
    let opens = format!("{}/.tmp", base.display());
    let (mut named, mut rest) = (String::new(), text);
    while let Some(at) = rest.find(&opens) {
        named.push_str(&rest[..at]);
        named.push_str("HOME");
        rest =
            rest[at + opens.len()..].trim_start_matches(|made: char| made.is_ascii_alphanumeric());
    }
    named + rest
}

// A look above a disk first watched that fails, said out before
// it did, is said as failed and of the directory asked, and ends
// the walk: said as answered, a mount that came back with an
// error read as one that had answered, and said of the folder,
// as a folder that had just been looked up. The disk is named by
// the last directory that answered, and said so by that name and
// the one that failed: named by the folder in the line, it
// pointed at a place the status doesn't show.
#[test]
fn a_look_above_a_disk_first_watched_that_fails_is_said_as_failed() {
    let name = "held_step::a_look_above_a_disk_first_watched_that_fails_is_said_as_failed";
    let (home, start) = (Home::new(), wall());
    let (mut guard, _) = watching(&home);
    let above = fs::canonicalize(&home.root).unwrap();
    let failing = above.parent().unwrap().to_owned();
    let asked = failing_after_two_beats(&mut guard, &failing);
    guard.step(&after(start, 0.0), &CALM).unwrap();
    let status = home.status();
    let named = status["filesystems"][0]["path"].as_str().map(PathBuf::from);
    let asked = asked.lock().unwrap().clone();
    let past = failing
        .parent()
        .is_some_and(|past| asked.iter().any(|look| look == past));
    assert_eq!(
        (named, past, asked.contains(&failing)),
        (Some(above.clone()), false, true),
        "a disk whose second directory above failed its lookup wasn't named by the \
         first, or the walk asked on past the failure, or never asked it: {asked:?}"
    );
    if std::env::var(SAYING).is_ok_and(|asked| asked == name) {
        return;
    }
    let said = crate::said_in(name, SAYING, name);
    let homed = homes_named(&said, &failing);
    let below: Vec<_> = homed
        .lines()
        .filter(|line| line.contains(" names its disk, "))
        .collect();
    let line = format!(
        "{}disk-guard: HOME names its disk, whose mount may lie above it: {} couldn't be \
         looked up: stale",
        disk_guard::WARNING_LEVEL,
        failing.display()
    );
    assert_eq!(
        below,
        [line.as_str()],
        "a disk named below its mount, a look above its folder having failed, \
         wasn't said once as named by the last directory that answered, with the \
         directory that failed and why: {said}"
    );
    assert!(
        said_out_and_failed(&said, &failing),
        "a directory above a disk first watched, found out by two heartbeats and \
         then failing, wasn't warned of once as out and once as having failed its \
         lookup, with why, each naming that directory: {said}"
    );
}

/// What the guard of the case named `name` says, each made-up
/// home named «HOME», of a lookup of its one folder that two
/// heartbeats find out and that then finds no folder there: at
/// the watch after one that `found` the folder, or at its first.
/// Nothing where the case runs again to say its lines.
fn said_of_a_folder_found_gone(name: &str, found: bool) -> Option<String> {
    let (home, start) = (Home::new(), wall());
    let (mut guard, _) = watching(&home);
    let folder = home.root.join("scratch");
    let gone = || std::io::Error::from(std::io::ErrorKind::NotFound);
    if found {
        guard.step(&after(start, 0.0), &CALM).unwrap();
    }
    let asked = ending_after_two_beats(&mut guard, &folder, gone);
    guard.step(&after(start, 5.0), &CALM).unwrap();
    let asked = asked.lock().unwrap().clone();
    assert!(
        asked.contains(&folder),
        "the folder the guard watches wasn't looked up through its lookup: {asked:?}"
    );
    if std::env::var(SAYING).is_ok_and(|asked| asked == name) {
        return None;
    }
    // The case run again makes a home of another name.
    let said = crate::said_in(name, SAYING, name);
    Some(homes_named(&said, home.root.parent().unwrap()))
}

// A folder the guard found at its last watch whose lookup, found
// out by two heartbeats, ends on no folder there is warned of as
// a folder no longer, and not said to have answered: where no
// other folder of the guard's lies on its disk, that disk is
// watched no longer from that step, so said as answered the
// journal's last word read as a folder that was back.
#[test]
fn a_watched_folder_found_gone_after_two_beats_out_is_said_gone_not_answered() {
    let name =
        "held_step::a_watched_folder_found_gone_after_two_beats_out_is_said_gone_not_answered";
    let Some(said) = said_of_a_folder_found_gone(name, true) else {
        return;
    };
    let ended = ("is a folder no longer: its lookup found none after ", " s");
    assert!(
        said_out_and_ended(&said, Path::new("HOME/scratch"), ended),
        "a folder the guard watches, found out by two heartbeats and then found \
         gone, wasn't warned of once as out and once as a folder no longer, each \
         naming that folder: {said}"
    );
}

// A folder the guard has found at no watch didn't go: a source
// names folders many a machine has none of, and a look for one,
// found out by two heartbeats on a disk that stalls, answers as
// any look does. Warned of as a folder no longer, each stall
// said of each such folder that it went, and nothing had.
#[test]
fn a_folder_found_at_no_watch_whose_look_finds_none_is_said_as_answered() {
    let name = "held_step::a_folder_found_at_no_watch_whose_look_finds_none_is_said_as_answered";
    let Some(said) = said_of_a_folder_found_gone(name, false) else {
        return;
    };
    let looks: Vec<_> = said
        .lines()
        .filter(|line| line.contains(" lookup "))
        .collect();
    let answered = "disk-guard: HOME/scratch answered its lookup after ";
    assert!(
        looks.len() == 2 && looks[1].starts_with(answered),
        "a folder the guard had found at no watch, its look found out by two \
         heartbeats and then finding none, wasn't said once as out and once, \
         plainly, as having answered: {said}"
    );
}

// What the machine's guard answers a heartbeat is looked up
// through the step's one door, as the step's other looks are: a
// path it says it collects on whose lookup doesn't answer is said
// out by its own name, and one that fails is said as failed.
// Looked up past that door, a path that didn't answer held the
// step there with nothing said. The guard is stepped until the
// path is asked for, so the heartbeat's own wait for an answer
// decides nothing.
#[test]
fn a_path_the_machine_s_guard_collects_on_is_looked_up_held_as_out() {
    let name = "held_step::a_path_the_machine_s_guard_collects_on_is_looked_up_held_as_out";
    let (home, start) = (Home::new(), wall());
    fs::create_dir_all(home.root.join("scratch")).unwrap();
    let sockets = crate::daemon::socket_dir();
    let socket = sockets.path().join("system.socket");
    let collected = home.root.join("collected");
    let _answering = crate::daemon::fake_system_collecting_on(&socket, vec![collected.clone()]);
    let places = Places {
        system: Some(socket),
        ..home.places()
    };
    let mut guard = Guard::new(crate::unpaced(resting(&home)), &places).unwrap();
    guard.measure_with(Arc::new(|_| Ok(room(10))));
    let asked = failing_after_two_beats(&mut guard, &collected);
    let looked = || asked.lock().unwrap().contains(&collected);
    let mut steps = 0.0;
    let wait = "the path the stand-in answers it collects on to be looked up through \
                the guard's lookup";
    crate::waiting::until(wait, || {
        guard.step(&after(start, steps), &CALM).unwrap();
        steps += 5.0;
        looked()
    });
    if std::env::var(SAYING).is_ok_and(|asked| asked == name) {
        return;
    }
    // The case run again makes a home of another name.
    let said = homes_named(
        &crate::said_in(name, SAYING, name),
        home.root.parent().unwrap(),
    );
    assert!(
        said_out_and_failed(&said, Path::new("HOME/collected")),
        "a path the machine's guard answered a heartbeat it collects on, found out \
         by two heartbeats and then failing, wasn't warned of once as out and once \
         as having failed its lookup, with why, each naming that path: {said}"
    );
}

// The image a disk first watched lives in, and the place its
// folder's links lead to, are each looked up by their own names
// through the step's one door: one that doesn't answer is said
// out by its own name, and one that fails is said as failed, and
// then for what it leaves: an image that backs nothing the guard
// counts, and a disk named by its folder. Asked as the folder, a
// folder that had answered was said out; and unsaid, the disk's
// passes freed a disk the guard never weighed, or a disk began
// under a name below its mount, with nothing to tell why.
#[test]
fn an_image_and_where_links_lead_are_said_by_name_and_for_what_failing_leaves() {
    let name = "held_step::\
                an_image_and_where_links_lead_are_said_by_name_and_for_what_failing_leaves";
    let (imaged, linked, start) = (Home::new(), Home::new(), wall());
    let image = imaged.root.join("builds.img");
    let (mut guard, _) = watching(&imaged);
    let file = image.clone();
    guard.image_with(Arc::new(move |_| Some(file.clone())));
    let asked = failing_after_two_beats(&mut guard, &image);
    guard.step(&after(start, 0.0), &CALM).unwrap();
    let image_asked = asked
        .lock()
        .unwrap()
        .iter()
        .filter(|look| **look == image)
        .count();
    let (scratch, led) = (linked.root.join("scratch"), linked.root.join("led"));
    fs::create_dir_all(&led).unwrap();
    std::os::unix::fs::symlink(&led, &scratch).unwrap();
    let (mut guard, _) = watching(&linked);
    let asked = failing_after_two_beats(&mut guard, &led);
    guard.step(&after(start, 0.0), &CALM).unwrap();
    let status = linked.status();
    let named = status["filesystems"][0]["path"].as_str().map(PathBuf::from);
    let asked = asked.lock().unwrap().clone();
    let above = led
        .ancestors()
        .skip(1)
        .any(|above| asked.iter().any(|look| look == above));
    assert_eq!(
        (image_asked, named, asked.contains(&led), above),
        (1, Some(scratch.clone()), true, false),
        "a disk's image wasn't looked up once by its own name; or a disk whose \
         folder's links lead to a place that failed its lookup wasn't named by its \
         folder, or that place wasn't asked, or a directory above it was: {asked:?}"
    );
    if std::env::var(SAYING).is_ok_and(|asked| asked == name) {
        return;
    }
    let said = homes_named(
        &crate::said_in(name, SAYING, name),
        linked.root.parent().unwrap(),
    );
    let warns = disk_guard::WARNING_LEVEL;
    let left = [
        format!(
            "{warns}disk-guard: the image \"HOME/builds.img\" that the disk of HOME/scratch \
             lives in couldn't be looked up, so for as long as that disk is watched what \
             it frees is counted for it alone: stale"
        ),
        format!(
            "{warns}disk-guard: HOME/scratch names its disk, whose mount may lie above it: \
             HOME/led couldn't be looked up: stale"
        ),
    ];
    let (image, led) = (Path::new("HOME/builds.img"), Path::new("HOME/led"));
    let of = |path: &Path| {
        let path = path.display().to_string();
        let lines: Vec<_> = said.lines().filter(|line| line.contains(&path)).collect();
        lines.join("\n")
    };
    assert_eq!(
        left.each_ref()
            .map(|line| said.lines().filter(|said| said == line).count()),
        [1, 1],
        "an image that couldn't be looked up, or a place a folder's links lead to \
         that couldn't, wasn't said once for what it leaves: {said}"
    );
    let lookups = said
        .lines()
        .filter(|line| line.contains(" lookup "))
        .count();
    assert!(
        lookups == 4
            && said_out_and_failed(&of(image), image)
            && said_out_and_failed(&of(led), led),
        "an image, or a place a folder's links lead to, found out by two heartbeats \
         and then failing, wasn't warned of once as out and once as having failed \
         its lookup, each by its own name: {said}"
    );
}

// The step gives up no measure, so where the heartbeat's thread is
// first to a disk that won't answer the step goes out on it after,
// and no beat is left to count the disk out: the guard went silent
// with no line of which disk. The step says so as it goes.
#[test]
fn a_step_that_follows_the_heartbeat_out_names_the_disk_as_it_goes() {
    let name = "held_step::a_step_that_follows_the_heartbeat_out_names_the_disk_as_it_goes";
    let (home, start) = (Home::new(), wall());
    let (mut guard, _) = watching(&home);
    guard.step(&after(start, 0.0), &CALM).unwrap();
    followed_out(
        (name, &|_| " looks up ".to_owned()),
        &home,
        guard,
        |guard| {
            guard.step(&after(start, 5.0), &CALM).unwrap();
        },
    );
}

// A pacer's beat is made on the step's own thread, and goes out on
// each disk the heartbeat's thread isn't out on. Behind that thread
// with no line, on a disk beside the one it waits on, it left no
// beat to name either, as a step did.
#[test]
fn a_pacers_beat_that_follows_the_heartbeat_out_names_the_disk_as_it_goes() {
    use disk_guard::config::Source;
    let name = "held_step::a_pacers_beat_that_follows_the_heartbeat_out_names_the_disk_as_it_goes";
    let (first, second) = crate::surveying::two_disks();
    let (home, beside) = (Home::within(first), second.path().join("scratch"));
    // A source's folder that is there on each, so both are watched.
    fs::create_dir_all(home.root.join("scratch")).unwrap();
    fs::create_dir_all(&beside).unwrap();
    let mut config = resting(&home);
    let scratch = Source::Scratch {
        path: beside,
        healthy: None,
    };
    config.sources.insert("beside".to_owned(), scratch);
    let mut guard = Guard::new(config, &home.places()).unwrap();
    guard.measure_with(Arc::new(|_| Ok(room(50))));
    guard.step(&after(wall(), 0.0), &CALM).unwrap();
    // The beat asks no disk the heartbeat's thread is out on, so
    // the first it measures is the one beside it.
    let beside = |asked: &[PathBuf]| {
        let first = asked.first().map(|first| first.display().to_string());
        format!(" measures {}: ", first.unwrap_or_default())
    };
    followed_out((name, &beside), &home, guard, |guard| guard.beating()());
}

/// Says, as the heartbeat's thread ends however it ends, that it
/// is at no measure.
struct Ended(mpsc::Sender<bool>);

impl Drop for Ended {
    fn drop(&mut self) {
        self.0.send(false).ok();
    }
}
