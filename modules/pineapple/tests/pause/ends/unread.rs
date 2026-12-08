//! A stop whose own record a look couldn't read: taken neither for
//! standing nor for resumed, so nothing it paused is undone and
//! nothing started since is held, until a look reads it; and what the
//! journal is told of that, and of its end. A record that is gone, or
//! isn't one, was read, and stands for no stop as it did.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use pineapple::pause::{self, Tending};

use super::super::standing::tended;
use super::super::{Machine, asked_with, machine, plan, resumed, running, scratch};
use super::{FROZEN_AGAIN, told};

/// What is said once each stop's own record reads.
const READ_AGAIN: &str = "no stop's own record is left unread";

/// A record, or its folder, shut to reading until this is dropped, so
/// a case that panics leaves nothing a later run can't clear away.
struct Shut(PathBuf);

impl Shut {
    /// Shuts what is at `path` under `state`, a record to everything
    /// and a folder to listing; none where it reads all the same, as
    /// for root, so a case has nothing to show, and says so.
    fn of(state: &Path, path: &str) -> Option<Shut> {
        let shut = Shut(state.join(path));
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
        let _ = fs::set_permissions(&self.0, fs::Permissions::from_mode(0o700));
    }
}

/// A stop on everything said at 1 under a fresh `name`, on a machine
/// where one more unit of agents' work has started since.
fn stopped(name: &str) -> (PathBuf, Machine) {
    let state = scratch(name);
    let mut here = machine();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    here.units.push(running("work-9-9.scope", "jobs.slice"));
    (state, here)
}

#[test]
fn a_look_that_cant_read_a_stops_record_neither_holds_nor_undoes_what_it_paused() {
    for (name, path) in [
        ("unread-record", "stops/stop-all-1.json"),
        ("unread-folder", "stops"),
    ] {
        let (state, mut here) = stopped(name);
        let Some(shut) = Shut::of(&state, path) else {
            let _ = fs::remove_dir_all(&state);
            return;
        };
        let looked = tended(&plan(), &state, 2, &mut here);
        let whys: Vec<&str> = looked.unheld.iter().map(|one| one.why.as_str()).collect();
        assert!(
            looked.took.is_empty()
                && here.asked.is_empty()
                && looked.stood == ["stop-all-1"]
                && whys.len() == 1
                && whys[0].starts_with(
                    "couldn't read the record of the stop stop-all-1: Permission denied"
                )
                && whys[0].ends_with(
                    "; whether it stands is not known, so what it paused is left as it \
                     is: nothing agents start meanwhile is paused, and nothing a stop \
                     paused is undone, until a look reads it; pineapple resume all \
                     undoes what it paused on this machine all the same"
                )
                && looked.unheld[0].what == "stop's record",
            "{name}: a look that can't read a stop's own record asks nothing of systemd \
             or mycelium, so it neither undoes what the stop paused nor holds what \
             started since, and says so as what it couldn't hold: {:?} {:?} {:?}",
            looked.took,
            here.asked,
            looked.unheld
        );
        drop(shut);
        let looked = tended(&plan(), &state, 4, &mut here);
        assert!(
            looked.took.is_empty()
                && looked.unheld.is_empty()
                && looked.froze == ["work-9-9.scope"],
            "{name}: the look that reads it finds the stop standing and holds what \
             started since: {looked:?}"
        );
        resumed(&state, 5);
        let shut = Shut::of(&state, path).expect("shut as before");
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
            looked.took.len() == 1 && !asked_with(&here, "thaw").is_empty(),
            "{name}: the look that reads it resumed undoes what it paused: {looked:?}"
        );
        let _ = fs::remove_dir_all(&state);
    }
}

/// What leaves a stop's record, given by its path, no record of one.
type Spoils = fn(&Path);

#[test]
fn a_stops_record_gone_or_torn_was_read_and_is_undone_as_one_resumed() {
    let spoils: [(&str, Spoils); 5] = [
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
    ];
    for (name, spoil) in spoils {
        let (state, mut here) = stopped(name);
        spoil(&state.join("stops/stop-all-1.json"));
        let looked = tended(&plan(), &state, 2, &mut here);
        assert!(
            looked.took.len() == 1
                && looked.unheld.is_empty()
                && looked.stood.is_empty()
                && !asked_with(&here, "thaw").is_empty(),
            "{name}: a record that isn't there, whose folder isn't, or that is there \
             and isn't a record, was read: it stands for no stop, so what it paused \
             is undone, as before: \
             {looked:?} {:?}",
            here.asked
        );
        let _ = fs::remove_dir_all(&state);
    }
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
    let Some(shut) = Shut::of(&state, "stops/stop-all-2.json") else {
        let _ = fs::remove_dir_all(&state);
        return;
    };
    let looked = tended(&plan(), &state, 2 + 60_000, &mut here);
    assert!(
        here.asked.is_empty() && looked.took.is_empty() && looked.stood == ["stop-all-2"],
        "the older stop's undo, owed its try by then, would let go what the newer \
         holds if that stands, which a look that can't read it doesn't know: it asks \
         nothing: {:?} {looked:?}",
        here.asked
    );
    drop(shut);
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
    let Some(shut) = Shut::of(&state, "stops/stop-all-1.json") else {
        let _ = fs::remove_dir_all(&state);
        return;
    };
    let looked = tended(&plan(), &state, 5, &mut here);
    let undone: Vec<&str> = looked.took.iter().map(|one| one.0.as_str()).collect();
    assert!(
        undone == ["stop-all-2"] && looked.unheld.is_empty() && looked.stood.is_empty(),
        "a stop whose pause is undone holds nothing, whatever its record would say, \
         so one that can't be read is no reason to hold back the undo of another, \
         and nothing is told of it: {looked:?}"
    );
    drop(shut);
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn joels_resume_undoes_what_a_stop_paused_though_its_record_cant_be_read() {
    let (state, mut here) = stopped("unread-resumed");
    let Some(shut) = Shut::of(&state, "stops/stop-all-1.json") else {
        let _ = fs::remove_dir_all(&state);
        return;
    };
    here.asked.clear();
    let took = pause::settle(&plan(), &state, "here", 2, &mut here).expect("settles");
    let unasked = |one: &pause::Took| one.failed == ["its stop's record here can't be read"];
    assert!(
        took[0].failed.is_empty()
            && !asked_with(&here, "thaw").is_empty()
            && took.len() > 1
            && took[1..].iter().all(unasked),
        "a resume Joel asks for undoes what the stop paused on this machine whether \
         or not its record reads, as it did, and says of each machine the stop \
         reached that it can't be asked without that record: {took:?} {:?}",
        here.asked
    );
    let looked = tended(&plan(), &state, 2 + 60_000, &mut here);
    assert!(
        here.asked.is_empty()
            && looked.took.is_empty()
            && looked.unheld.len() == 1
            && looked.stood == ["stop-all-1"],
        "and a look after, the record unread still and the rest of that undo owed \
         its try, takes none of it back and asks nothing: the machines the stop \
         reached wait for the record with it: {looked:?} {:?}",
        here.asked
    );
    drop(shut);
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_look_that_cant_read_a_stops_record_is_told_once_and_says_nothing_else_has_ended() {
    let (state, mut here) = stopped("unread-told");
    let mut tending = Tending::default();
    here.stuck.push("work-9-9.scope");
    let unfrozen = told(&mut tending, &plan(), &state, 2, &mut here);
    assert!(
        unfrozen.len() == 1 && unfrozen[0].starts_with("<4>couldn't freeze work-9-9.scope: "),
        "work that won't freeze is told: {unfrozen:?}"
    );
    here.stuck.clear();
    let Some(shut) = Shut::of(&state, "stops/stop-all-1.json") else {
        let _ = fs::remove_dir_all(&state);
        return;
    };
    let unread = told(&mut tending, &plan(), &state, 4, &mut here);
    assert!(
        unread.len() == 1
            && unread[0].starts_with("<4>couldn't read the record of the stop stop-all-1: "),
        "a look that couldn't read the stop's record says so, as a warning, and not \
         that no work is left unfrozen, which it didn't look at: {unread:?}"
    );
    assert_eq!(
        told(&mut tending, &plan(), &state, 6, &mut here),
        Vec::<String>::new(),
        "the look after, which can't read it either, says nothing again within the hour"
    );
    drop(shut);
    assert_eq!(
        told(&mut tending, &plan(), &state, 8, &mut here),
        [READ_AGAIN, FROZEN_AGAIN],
        "the look that reads it and holds the stop says both ended"
    );
    let _ = fs::remove_dir_all(&state);
}
