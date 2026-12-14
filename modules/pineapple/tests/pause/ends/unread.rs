//! A stop whose own record a look couldn't read: taken neither for
//! standing nor for resumed, so nothing it paused is undone and
//! nothing started since is held for it, until a look reads it; and
//! what the journal is told of that, and of its end. A record that is
//! gone, torn or no text was read, and stands for no stop as it did.

use std::any::Any;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use pineapple::pause::{self, Plan, Tending, Took};

use super::super::standing::tended;
use super::super::{FORKS, Machine, asked_with, json, machine, plan, resumed, running, scratch};
use super::{FROZEN_AGAIN, told};

mod long;
mod owed;
mod unlisted;

/// What is said once each stop's own record reads.
const READ_AGAIN: &str = "no stop's own record is left unread";

/// What is said once each record of what a stop paused reads.
const PAUSE_READ: &str = "no record of what a stop paused here is left unread";

/// Where the record of the stop each case says is kept, under its state.
const RECORD: &str = "stops/stop-all-1.json";

/// A record, or its folder, shut to reading until this is dropped,
/// which gives it its mode back, so a case that panics leaves nothing
/// a later run can't clear away.
pub(super) struct Shut(PathBuf, u32);

impl Shut {
    /// Shuts what is at `path` under `state`, a record to everything
    /// and a folder to listing; none where it reads all the same, as
    /// for root, so a case has nothing to show, and says so.
    pub(super) fn of(state: &Path, path: &str) -> Option<Shut> {
        let at = state.join(path);
        let was = fs::metadata(&at)
            .expect("what is shut")
            .permissions()
            .mode()
            & 0o7777;
        let shut = Shut(at, was);
        let mode = if shut.0.is_dir() { 0o300 } else { 0o000 };
        fs::set_permissions(&shut.0, fs::Permissions::from_mode(mode)).expect("its mode");
        let reads = if shut.0.is_dir() {
            fs::read_dir(&shut.0).is_ok()
        } else {
            fs::read(&shut.0).is_ok()
        };
        if reads {
            eprintln!(
                "what is shut to reading reads here, as for root, so this case shows nothing"
            );
            return None;
        }
        Some(shut)
    }
}

impl Drop for Shut {
    fn drop(&mut self) {
        let _ = fs::set_permissions(&self.0, fs::Permissions::from_mode(self.1));
    }
}

/// A folder in the place of the record at `path` under `state` until
/// this is dropped, which puts the record back as it was. What is
/// there then can't be read by anyone, root among them, and is no
/// record gone, torn or without text: an error of a kind the look
/// takes for the machine failing to read.
pub(super) struct Swapped {
    at: PathBuf,
    record: Vec<u8>,
}

impl Swapped {
    pub(super) fn of(state: &Path, path: &str) -> Swapped {
        let at = state.join(path);
        let record = fs::read(&at).expect("the record there");
        fs::remove_file(&at).expect("the record taken away");
        fs::create_dir(&at).expect("a folder in its place");
        Swapped { at, record }
    }
}

impl Drop for Swapped {
    fn drop(&mut self) {
        let _ = fs::remove_dir(&self.at);
        let _ = fs::write(&self.at, &self.record);
    }
}

/// Each way a case leaves the record of its stop unread: by name, what
/// is shut or swapped, and what the look says it couldn't do.
const WAYS: [(&str, &str, &str); 3] = [
    (
        "unread-record",
        RECORD,
        "couldn't read the record of the stop stop-all-1, stops/stop-all-1.json in \
         pineapple's state folder: Permission denied",
    ),
    (
        "unread-folder",
        "stops",
        "couldn't list the folder the record of the stop stop-all-1 is kept in, as \
         stops/stop-all-1.json in pineapple's state folder: Permission denied",
    ),
    (
        "unread-swapped",
        "a folder in its place",
        "couldn't read the record of the stop stop-all-1, stops/stop-all-1.json in \
         pineapple's state folder: ",
    ),
];

/// What ends the wait on a record a look couldn't read, as its
/// warning says it: a look that reads it, or finds it taken away.
const UNTIL_READ: &str = "until a look reads it, or finds it taken away as one that will \
                          never read has to be, which undoes it here unless another \
                          stop with something read as kept of what it pauses here stands or is \
                          unread; once it is taken away, a machine named for this stop in the \
                          daemon's note of what it gave, kept under carried/ in \
                          pineapple's state folder, or in mind where the journal said \
                          that took no write, is given its end from here, and what the \
                          stop holds on any other machine holds on until its record \
                          there is resumed, or dropped where the machine's own node \
                          keeps its stops, and any starts the stop itself refused there \
                          are let go";

/// What ends the wait on a folder a look couldn't list, where a record
/// taken away is never found gone.
const UNTIL_LISTED: &str = "until a look lists the folder, which taking the record away \
                            meanwhile doesn't bring about, though a machine named for \
                            this stop in the daemon's note of what it gave is given its \
                            end all the same where the daemon can tell the record is gone";

/// What the machines the stop reached are said to need where nothing
/// here is a record of the stop to ask them with.
const HOLDS_ON: &str = "the stop's record here is gone or is none of its own, so nothing \
                        here can ask a resume there: what the stop holds there holds on \
                        until its record is back here, resumed, which asks one there and \
                        ends this telling; resuming it there, or dropping it from here by \
                        mycelium [--realm REALM] stops drop -- MACHINE ID, \
                        where its node keeps it, and letting go any starts the stop \
                        refused there as mycelium starts resume does for their realm, \
                        ends the hold there, not this telling";

/// Leaves the record of the stop under `state` unread, in the `way`
/// [`WAYS`] names, until what this answers is dropped; none where a
/// mode shuts nothing, as for root.
fn unread(state: &Path, way: &str) -> Option<Box<dyn Any>> {
    if way == "a folder in its place" {
        return Some(Box::new(Swapped::of(state, RECORD)));
    }
    Shut::of(state, way).map(|shut| Box::new(shut) as Box<dyn Any>)
}

/// What the journal is told of a look at `at` by a daemon that minds
/// `tending` from look to look, as the one that serves does: which
/// records it told as unread among it, so the end of one is said by
/// the look that reads it and by none before.
pub(super) fn minded(
    tending: &mut Tending,
    state: &Path,
    at: u64,
    here: &mut Machine,
) -> Vec<String> {
    let _held = FORKS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    tending.tend(&plan(), state, "here", at, here)
}

/// A stop on everything said at 1 under a fresh `name`, on a machine
/// where one more unit of agents' work has started since.
pub(super) fn stopped(name: &str) -> (PathBuf, Machine) {
    let state = scratch(name);
    let mut here = machine();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    here.units.push(running("work-9-9.scope", "jobs.slice"));
    (state, here)
}

#[test]
fn a_look_that_cant_read_a_stops_record_neither_holds_nor_undoes_what_it_paused() {
    for (name, way, couldnt) in WAYS {
        let (state, mut here) = stopped(name);
        let Some(shut) = unread(&state, way) else {
            let _ = fs::remove_dir_all(&state);
            continue;
        };
        let looked = tended(&plan(), &state, 2, &mut here);
        let whys: Vec<&str> = looked.unheld.iter().map(|one| one.why.as_str()).collect();
        let until = if way == "stops" {
            UNTIL_LISTED
        } else {
            UNTIL_READ
        };
        assert!(
            looked.took.is_empty()
                && here.asked.is_empty()
                && looked.stood.is_empty()
                && looked.unread == ["stop-all-1"]
                && looked.left_unread
                && whys.len() == 1
                && whys[0].starts_with(couldnt)
                && whys[0].ends_with(&format!(
                    "; whether it stands is not known, so what it paused is left as it \
                     is: nothing agents start meanwhile is paused for it, and nothing a \
                     stop paused is undone, {until}; meanwhile a pineapple \
                     resume typed here, whatever it names, undoes what this stop paused \
                     on this machine unless another stands, and ends no stop it can't \
                     read: one that then reads as standing holds again until resumed"
                ))
                && looked.unheld[0].what == "stop's record",
            "{name}: a look that can't read a stop's own record asks nothing of systemd \
             or mycelium, so it neither undoes what the stop paused nor holds what \
             started since, and says which it couldn't read, the record or its \
             folder's listing, and what ends the wait for that one, as what it \
             couldn't hold: {:?} {:?} {:?}",
            looked.took,
            here.asked,
            looked.unheld
        );
        drop(shut);
        let looked = tended(&plan(), &state, 4, &mut here);
        assert!(
            looked.took.is_empty()
                && looked.unheld.is_empty()
                && !looked.left_unread
                && looked.froze == ["work-9-9.scope"],
            "{name}: the look that reads it finds the stop standing and holds what \
             started since: {looked:?}"
        );
        resumed(&state, 5);
        let shut = unread(&state, way).expect("unread as before");
        let looked = tended(&plan(), &state, 6, &mut here);
        assert!(
            looked.took.is_empty() && here.asked.is_empty() && looked.unheld.len() == 1,
            "{name}: nor is a stop since resumed undone by a look that can't read that \
             it was: {looked:?} {:?}",
            here.asked
        );
        drop(shut);
        let looked = tended(&plan(), &state, 8, &mut here);
        assert!(
            looked.took.len() == 1
                && looked.recordless.is_empty()
                && !asked_with(&here, "thaw").is_empty(),
            "{name}: the look that reads it resumed undoes what it paused, as that \
             resume asked: {looked:?}"
        );
        let _ = fs::remove_dir_all(&state);
    }
}

/// What leaves a stop's record, given by its path, no record of one.
type Spoils = fn(&Path);

#[test]
fn a_stops_record_gone_torn_or_anothers_is_undone_here_and_asks_no_machine_it_reached() {
    let spoils: [(&str, Spoils); 8] = [
        ("unread-no-folder", |record| {
            let stops = record.parent().expect("the folder stops are kept in");
            fs::remove_dir_all(stops).expect("the folder taken away");
        }),
        ("unread-dangling", |record| {
            fs::remove_file(record).expect("the record taken away");
            std::os::unix::fs::symlink("nowhere", record).expect("a link to nothing");
        }),
        ("unread-gone", |record| {
            fs::remove_file(record).expect("the record taken away");
        }),
        ("unread-torn", |record| {
            fs::write(record, "{\"id\": \"stop-all-1\", \"resu").expect("a record torn");
        }),
        ("unread-no-text", |record| {
            fs::write(record, [0xff, 0xfe, 0x00]).expect("a record of no text");
        }),
        ("unread-no-object", |record| {
            fs::write(record, "[]").expect("JSON that is no record");
        }),
        ("unread-anothers", |record| {
            fs::write(record, r#"{"id": "stop-all-9"}"#).expect("another stop's record");
        }),
        ("unread-anothers-resumed", |record| {
            let anothers = r#"{"id": "stop-all-9", "resumed": {"at": 1, "by": "joel"}}"#;
            fs::write(record, anothers).expect("another stop's record, resumed");
        }),
    ];
    // A stop that reached no other machine: nothing but what is in its
    // own record's place could fail its undo.
    let alone = Plan {
        machines: Vec::new(),
        mycelium: None,
        ..plan()
    };
    for (name, spoil) in spoils {
        let (state, mut here) = stopped(name);
        spoil(&state.join(RECORD));
        here.asked.clear();
        let looked = tended(&plan(), &state, 2, &mut here);
        assert!(
            looked.took.len() == 1
                && looked.recordless == ["stop-all-1"]
                && looked.unheld.is_empty()
                && looked.stood.is_empty()
                && !asked_with(&here, "thaw").is_empty(),
            "{name}: a record that isn't there, whose folder isn't, whose bytes are \
             no record, or that is another stop's, was read: nothing under the \
             stop's name stands for it, so what it paused is undone, and the look \
             says of that stop that no resume asked it: {looked:?} {:?}",
            here.asked
        );
        let paused = json(&state.join("paused/stop-all-1.json"));
        let there = |one: &Took| one.machine == "mac" && one.failed == [HOLDS_ON];
        assert!(
            asked_with(&here, "machine=mac").is_empty()
                && looked.took[0].1.iter().any(there)
                && paused["undone"].is_null(),
            "{name}: the Mac it reached is asked nothing, since nothing here is a \
             record of the stop to resume it with, another stop's least of all, \
             resumed or not, and is said to hold on until resumed there: {looked:?} \
             {paused} {:?}",
            here.asked
        );
        let _ = fs::remove_dir_all(&state);

        let (state, mut here) = (scratch(&format!("{name}-alone")), machine());
        pause::stop(&alone, &state, "stop-all-1", "here", 1, &mut here).expect("stops");
        spoil(&state.join(RECORD));
        let looked = tended(&alone, &state, 2, &mut here);
        let paused = json(&state.join("paused/stop-all-1.json"));
        let after = tended(&alone, &state, 3 + 60_000, &mut here);
        assert!(
            looked.took.len() == 1
                && looked.took[0].1.iter().all(|one| one.failed.is_empty())
                && paused["undone"] == 2
                && after.took.is_empty(),
            "{name}: and that undo is whole where the stop reached this machine \
             alone: what is in the record's place is no step left to take, so the \
             pause is marked undone and no look tries it again, the minute a try \
             would wait gone by: {looked:?} {paused} {after:?}"
        );
        let _ = fs::remove_dir_all(&state);
    }
}

#[test]
fn a_stop_that_reads_is_held_beside_one_whose_record_cant_be_read() {
    let state = scratch("unread-beside");
    let mut here = machine();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    pause::stop(&plan(), &state, "stop-all-2", "here", 3, &mut here).expect("stops again");
    here.units.push(running("work-9-9.scope", "jobs.slice"));
    let swapped = Swapped::of(&state, "stops/stop-all-2.json");
    let looked = tended(&plan(), &state, 4, &mut here);
    let whats: Vec<&str> = looked.unheld.iter().map(|one| one.what.as_str()).collect();
    assert!(
        looked.froze == ["work-9-9.scope"]
            && looked.stood == ["stop-all-1"]
            && looked.unread == ["stop-all-2"]
            && whats == ["stop's record"]
            && looked.took.is_empty(),
        "a stop whose record reads is held as it stands, what started since frozen \
         for it, at a look that can't read another's: nothing is paused for that one \
         alone, which is the one thing told: {looked:?}"
    );
    drop(swapped);
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn an_older_stops_undo_waits_while_a_newer_stops_record_cant_be_read() {
    let state = scratch("unread-newer");
    let mut here = machine();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    resumed(&state, 2);
    here.refusing = Some("mycelium starts resume");
    pause::settle(&plan(), &state, "here", 2, &mut here).expect("settles");
    here.refusing = None;
    here.starts_stopped = true;
    pause::stop(&plan(), &state, "stop-all-2", "here", 3, &mut here).expect("stops again");
    let swapped = Swapped::of(&state, "stops/stop-all-2.json");
    let looked = tended(&plan(), &state, 2 + 60_000, &mut here);
    assert!(
        here.asked.is_empty() && looked.took.is_empty() && looked.unread == ["stop-all-2"],
        "the older stop's undo, owed its try by then, would let go what the newer \
         holds if that stands, which a look that can't read it doesn't know: it asks \
         nothing: {:?} {looked:?}",
        here.asked
    );
    drop(swapped);
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_stop_undone_holds_no_other_stops_undo_back_though_its_record_cant_be_read() {
    let state = scratch("unread-undone");
    let mut here = machine();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    resumed(&state, 2);
    pause::settle(&plan(), &state, "here", 2, &mut here).expect("settles");
    pause::stop(&plan(), &state, "stop-all-2", "here", 3, &mut here).expect("stops again");
    resumed(&state, 4);
    let swapped = Swapped::of(&state, RECORD);
    let looked = tended(&plan(), &state, 5, &mut here);
    let undone: Vec<&str> = looked.took.iter().map(|one| one.0.as_str()).collect();
    assert!(
        undone == ["stop-all-2"] && looked.unheld.is_empty() && looked.stood.is_empty(),
        "a stop whose pause is undone holds nothing, whatever its record would say, \
         so one that can't be read is no reason to hold back the undo of another, \
         and nothing is told of it: {looked:?}"
    );
    drop(swapped);
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn joels_resume_undoes_what_an_unread_stop_paused_and_ends_no_stop_it_cant_read() {
    let (state, mut here) = stopped("unread-resumed");
    let swapped = Swapped::of(&state, RECORD);
    here.asked.clear();
    let took = pause::settle(&plan(), &state, "here", 2, &mut here).expect("settles");
    let unasked = |one: &pause::Took| one.failed == ["its stop's record here can't be read"];
    assert!(
        took[0].failed.len() == 1
            && took[0].failed[0].starts_with(UNREAD_HERE)
            && !asked_with(&here, "thaw").is_empty()
            && took.len() > 1
            && took[1..].iter().all(unasked),
        "a resume Joel asks for undoes what the stop paused on this machine whether \
         or not its record reads, as it did, says that the record couldn't be read, \
         and says of each machine the stop reached that it can't be asked without \
         that record: {took:?} {:?}",
        here.asked
    );
    let looked = tended(&plan(), &state, 2 + 60_000, &mut here);
    assert!(
        here.asked.is_empty()
            && looked.took.is_empty()
            && looked.unheld.len() == 1
            && looked.unread == ["stop-all-1"],
        "and a look after, the record unread still and the rest of that undo owed \
         its try, takes none of it back and asks nothing: the machines the stop \
         reached wait for the record with it: {looked:?} {:?}",
        here.asked
    );
    drop(swapped);
    let looked = tended(&plan(), &state, 4 + 60_000, &mut here);
    assert!(
        looked.stood == ["stop-all-1"]
            && looked.took.is_empty()
            && looked.unheld.is_empty()
            && ["work-1-2.scope", "work-9-9.scope"].iter().all(|unit| {
                let asked = asked_with(&here, "systemctl --user freeze");
                looked.froze.iter().any(|froze| froze == unit)
                    && asked.iter().any(|asked| asked.contains(unit))
            }),
        "but the resume ended no stop it couldn't read, as the look's warning says: \
         the look that reads the record finds it standing and holds agents' work \
         again, what the resume thawed and what started since, until it is \
         resumed: {looked:?} {:?}",
        here.asked
    );
    let _ = fs::remove_dir_all(&state);
}

/// What a resume says this machine couldn't do where the stop's own
/// record can't be read here.
const UNREAD_HERE: &str =
    "couldn't read its stop's record, which holds again if it reads as standing: ";

#[test]
fn joels_resume_marks_no_pause_undone_whose_stops_record_cant_be_read_or_stands() {
    // A stop that reached no other machine: nothing but its own record
    // is left to fail its undo.
    let alone = Plan {
        machines: Vec::new(),
        mycelium: None,
        ..plan()
    };
    let ways = [
        ("unread-alone-record", RECORD, UNREAD_HERE),
        (
            "unread-alone-folder",
            "stops",
            "its stop's record wasn't listed and reads as standing, so it holds again once \
             listed",
        ),
        ("unread-alone-swapped", "a folder in its place", UNREAD_HERE),
    ];
    for (name, way, said) in ways {
        let state = scratch(name);
        let mut here = machine();
        pause::stop(&alone, &state, "stop-all-1", "here", 1, &mut here).expect("stops");
        let Some(shut) = unread(&state, way) else {
            let _ = fs::remove_dir_all(&state);
            continue;
        };
        here.asked.clear();
        let took = pause::settle(&alone, &state, "here", 2, &mut here).expect("settles");
        assert!(
            took.len() == 1
                && took[0].failed.len() == 1
                && took[0].failed[0].starts_with(said)
                && !asked_with(&here, "thaw").is_empty(),
            "{name}: a resume Joel asks for, of a stop that reached this machine alone, \
             undoes what it paused here and says its record couldn't be read, or \
             stands unlisted: that undo isn't whole: {took:?} {:?}",
            here.asked
        );
        drop(shut);
        let looked = tended(&alone, &state, 2 + 60_000, &mut here);
        assert!(
            looked.stood == ["stop-all-1"]
                && looked.took.is_empty()
                && looked.froze.iter().any(|unit| unit == "work-1-2.scope"),
            "{name}: so its pause wasn't marked undone, which no look would hold again: \
             the look that reads the record finds the stop standing and freezes \
             agents' work again, as the warning says it will: {looked:?}"
        );
        let _ = fs::remove_dir_all(&state);
    }
}

#[test]
fn a_record_left_unread_isnt_said_to_read_by_a_look_that_cant_read_its_pause_either() {
    let (state, mut here) = stopped("unread-pause-too");
    let mut tending = Tending::default();
    let swapped = Swapped::of(&state, RECORD);
    let warned = minded(&mut tending, &state, 2, &mut here);
    assert!(
        warned.len() == 1 && warned[0].starts_with("<4>couldn't read the record of the stop "),
        "the record unread is told: {warned:?}"
    );
    let pause_too = Swapped::of(&state, "paused/stop-all-1.json");
    let neither = minded(&mut tending, &state, 4, &mut here);
    assert!(
        neither.len() == 1 && neither[0].starts_with("<4>couldn't read what a stop paused here ("),
        "a look that can't read what the stop paused either comes to no stop at all: \
         it says that record went unread, and doesn't say the stop's record reads, \
         since its read of the stops left it unread: {neither:?}"
    );
    drop(pause_too);
    let paused = minded(&mut tending, &state, 5, &mut here);
    assert_eq!(
        paused,
        [PAUSE_READ],
        "the look that reads what the stop paused says so, though the stop's own \
         record is unread still, which it says no more than once in the hour"
    );
    drop(swapped);
    let read = minded(&mut tending, &state, 6, &mut here);
    assert!(
        read.iter().any(|line| line == READ_AGAIN) && !read.iter().any(|line| line == PAUSE_READ),
        "and the look that reads the stop's record says so of it alone: {read:?}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_record_told_unread_and_then_taken_away_is_undone_here_and_its_end_said() {
    let (state, mut here) = stopped("unread-taken-away");
    let mut tending = Tending::default();
    let swapped = Swapped::of(&state, RECORD);
    let warned = minded(&mut tending, &state, 2, &mut here);
    assert!(
        warned.len() == 1 && warned[0].contains(UNTIL_READ),
        "the record unread is told, with what ends the wait: {warned:?}"
    );
    fs::remove_dir(state.join(RECORD)).expect("what is in the record's place taken away");
    here.asked.clear();
    let read = minded(&mut tending, &state, 4, &mut here);
    let mac = format!(
        "resuming every session on here; mac (for stop-all-1) {HOLDS_ON}; told again hourly"
    );
    let held_on: Vec<&String> = read.iter().filter(|line| line.contains(&mac)).collect();
    assert!(
        !asked_with(&here, "thaw").is_empty()
            && asked_with(&here, "machine=mac").is_empty()
            && held_on.len() == 1
            && read.iter().any(|line| line == READ_AGAIN),
        "the look that finds it taken away, as the warning said, undoes the stop on \
         this machine, asks the Mac nothing, says what the Mac holds on for without \
         a minute's try that asks it nothing, and says no record is left unread: \
         {read:?} {:?}",
        here.asked
    );
    drop(swapped);
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_record_taken_away_in_a_folder_that_wont_list_is_found_gone_only_once_it_lists() {
    let (state, mut here) = stopped("unread-folder-taken-away");
    let mut tending = Tending::default();
    let Some(shut) = Shut::of(&state, "stops") else {
        let _ = fs::remove_dir_all(&state);
        return;
    };
    let warned = minded(&mut tending, &state, 2, &mut here);
    fs::remove_file(state.join(RECORD)).expect("a folder shut to listing lets its record go");
    here.asked.clear();
    let still = minded(&mut tending, &state, 4, &mut here);
    assert!(
        warned.len() == 1
            && warned[0].contains(UNTIL_LISTED)
            && !still.iter().any(|line| line == READ_AGAIN)
            && asked_with(&here, "thaw").is_empty(),
        "a record taken away while its folder won't list isn't found gone, as the \
         warning says: the look after it undoes nothing and says no record reads: \
         {warned:?} {still:?} {:?}",
        here.asked
    );
    drop(shut);
    let read = minded(&mut tending, &state, 6, &mut here);
    assert!(
        !asked_with(&here, "thaw").is_empty() && read.iter().any(|line| line == READ_AGAIN),
        "the look that lists the folder finds the record gone and undoes the stop \
         here: {read:?} {:?}",
        here.asked
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn the_machines_no_record_could_ask_are_said_once_together_and_last() {
    let took = |machine: &str, failed: &[&str], realm: Option<&str>, stop: &str| Took {
        machine: machine.to_owned(),
        failed: failed.iter().map(|why| (*why).to_owned()).collect(),
        recorded: machine == "here",
        reached: true,
        realm: realm.map(str::to_owned),
        stop: stop.to_owned(),
    };
    let said = pause::said(
        "resuming",
        &[
            took("here", &[], None, "one"),
            took("mac", &[HOLDS_ON], None, "one"),
            took(
                "mini",
                &["its stop's record here can't be read"],
                None,
                "one",
            ),
            took("studio", &[HOLDS_ON], Some("work"), "one"),
            took("mac", &[HOLDS_ON], None, "two\n<3>forged"),
            took("studio", &[HOLDS_ON], Some("home\r"), "two\n<3>forged"),
            took("studio", &[HOLDS_ON], Some("work"), "three"),
            took("mac", &[HOLDS_ON], None, "three"),
            took("mac", &[HOLDS_ON], None, "one"),
            took("air\tbook", &[HOLDS_ON], None, "one"),
            took("air book", &[HOLDS_ON], None, "three"),
        ],
        None,
    );
    assert_eq!(
        said,
        format!(
            "resuming every session on here; mini its stop's record here can't be read, \
             and no look tries again until that record reads as resumed; mac (for one, \
             two <3>forged, three), studio (in work, for one, three), studio (in (not \
             to the letter) 'home', for two <3>forged), (not to the letter) 'air book' \
             (for one) and 'air book' (for three) {HOLDS_ON}"
        ),
        "what ends the wait of machines nothing here can ask is said once for them \
         all, after each other machine's own line, so a stop given to many leaves \
         none of them unnamed; each is named once, with each stop that reached it \
         with no record, by its id and once, since it is that stop's record that is \
         owed back; an id or a realm can't break the line, and a realm or a \
         machine the line shows other than as it is is marked and in quotes; a \
         realm is bound to its own machine's name; and two machines whose names \
         would read alike are two still, each with its own stop, the one not \
         shown to the letter marked apart from the one that is"
    );
}

#[test]
fn a_record_told_unread_is_said_to_read_though_an_undone_stops_record_never_does() {
    let state = scratch("unread-beside-undone");
    let mut here = machine();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    resumed(&state, 2);
    pause::settle(&plan(), &state, "here", 2, &mut here).expect("settles");
    pause::stop(&plan(), &state, "stop-all-2", "here", 3, &mut here).expect("stops again");
    let never = Swapped::of(&state, RECORD);
    let mut tending = Tending::default();
    let untold = minded(&mut tending, &state, 4, &mut here);
    let swapped = Swapped::of(&state, "stops/stop-all-2.json");
    let warned = minded(&mut tending, &state, 6, &mut here);
    assert!(
        !untold.iter().any(|line| line.contains("couldn't read"))
            && warned.len() == 1
            && warned[0].starts_with("<4>couldn't read the record of the stop stop-all-2, "),
        "nothing is told of an undone stop's record that can't be read, and the \
         standing stop's is told when it can't be: {untold:?} {warned:?}"
    );
    drop(swapped);
    let read = minded(&mut tending, &state, 8, &mut here);
    assert!(
        read.iter().any(|line| line == READ_AGAIN),
        "the look that reads the record it told of says so, though the undone \
         stop's, of which nothing was told, is unread still: {read:?}"
    );
    drop(never);
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_look_that_cant_read_a_stops_record_is_told_once_and_says_nothing_else_has_ended() {
    for (name, way, couldnt) in WAYS {
        let (state, mut here) = stopped(&format!("{name}-told"));
        let mut tending = Tending::default();
        here.stuck.push("work-9-9.scope");
        let unfrozen = told(&mut tending, &plan(), &state, 2, &mut here);
        assert!(
            unfrozen.len() == 1 && unfrozen[0].starts_with("<4>couldn't freeze work-9-9.scope: "),
            "{name}: work that won't freeze is told: {unfrozen:?}"
        );
        here.stuck.clear();
        let Some(shut) = unread(&state, way) else {
            let _ = fs::remove_dir_all(&state);
            continue;
        };
        let warned = told(&mut tending, &plan(), &state, 4, &mut here);
        assert!(
            warned.len() == 1 && warned[0].starts_with(&format!("<4>{couldnt}")),
            "{name}: a look that couldn't read the stop's record says so, as a \
             warning, and not that no work is left unfrozen, which it didn't look \
             at: {warned:?}"
        );
        assert_eq!(
            told(&mut tending, &plan(), &state, 6, &mut here),
            Vec::<String>::new(),
            "{name}: the look after, which can't read it either, says nothing again \
             within the hour"
        );
        drop(shut);
        assert_eq!(
            told(&mut tending, &plan(), &state, 8, &mut here),
            [READ_AGAIN, FROZEN_AGAIN],
            "{name}: the look that reads it and holds the stop says both ended"
        );
        let _ = fs::remove_dir_all(&state);
    }
}

#[test]
fn a_stop_resumed_while_its_record_is_unread_has_that_end_said_and_its_lines_counted() {
    let (state, mut here) = stopped("unread-resumed-told");
    let mut tending = Tending::default();
    let swapped = Swapped::of(&state, RECORD);
    let first = told(&mut tending, &plan(), &state, 2, &mut here);
    assert!(
        first.len() == 1 && first[0].ends_with("line 1 of at most 4 in the last hour"),
        "the record unread is told, as the hour's first line: {first:?}"
    );
    drop(swapped);
    resumed(&state, 3);
    // Its undo fails, so it is left to be tried again in a minute:
    // until then a look that reads the record finds no stop standing.
    here.refusing = Some("mycelium starts resume");
    let read = told(&mut tending, &plan(), &state, 4, &mut here);
    here.refusing = None;
    assert!(
        read.iter().any(|line| line == READ_AGAIN),
        "the look that reads the record says so, though it finds the stop resumed \
         and none standing: {read:?}"
    );
    let swapped = Swapped::of(&state, RECORD);
    let second = told(&mut tending, &plan(), &state, 6, &mut here);
    assert!(
        second.len() == 1 && second[0].ends_with("line 2 of at most 4 in the last hour"),
        "unread again, with the stop's undo still owed, it is told as the hour's \
         second line, not afresh as its first: {second:?}"
    );
    drop(swapped);
    let _ = fs::remove_dir_all(&state);
}
