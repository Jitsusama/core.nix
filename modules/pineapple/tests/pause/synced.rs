//! A stop's record written whose folder couldn't be synced: a record
//! written all the same, at the stop and at a look, where an ask of
//! agents' starts tells it as its own thing, and it is said over once
//! a look that asks them syncs it.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use pineapple::pause::{self, Plan, Runs, Tended, Tending};

use super::reach::joining;
use super::{FORKS, Machine, json, machine, plan, running, scratch};

/// What no ask begins with, so nothing shuts or opens the folder at it.
const NEVER: &str = "never";

/// The fake machine, with the pause folder shut to reading from the
/// first ask that begins `from` until one that begins `until`: written
/// into and searched all the same, so a record takes its place, but not
/// opened, as its sync needs. A look lists the folder before its first
/// ask, so it still finds its stops. Where a case sets `ends`, the
/// folder is given that mode at `until` and not opened again.
struct Unsynced {
    machine: Machine,
    folder: PathBuf,
    from: &'static str,
    until: &'static str,
    over: bool,
    /// The mode the folder is given as the shutting ends.
    ends: u32,
}

impl Runs for Unsynced {
    fn run(&mut self, program: &Path, args: &[String]) -> Result<String, String> {
        let asked = args.join(" ");
        if asked.starts_with(self.until) {
            self.over = true;
            open(&self.folder, self.ends);
        } else if !self.over && asked.starts_with(self.from) {
            open(&self.folder, 0o300);
        }
        self.machine.run(program, args)
    }
}

/// Opens `folder` to its owner as `mode` says.
fn open(folder: &Path, mode: u32) {
    fs::set_permissions(folder, fs::Permissions::from_mode(mode)).expect("the folder's mode");
}

/// Opens a folder to its owner again as it goes, so a case that panics
/// under a shut one leaves nothing a later run can't clear away.
pub(super) struct Reopens(pub(super) PathBuf);

impl Drop for Reopens {
    fn drop(&mut self) {
        let _ = fs::set_permissions(&self.0, fs::Permissions::from_mode(0o700));
    }
}

/// The pause folder made under `state`; none where one shut to reading
/// opens all the same, as for root, so a case has nothing to show, and
/// says so as the carrier's shut folder does (held.rs).
fn shuts(state: &Path) -> Option<PathBuf> {
    let folder = state.join("paused");
    fs::create_dir_all(&folder).expect("the pause folder");
    open(&folder, 0o300);
    let opens = fs::File::open(&folder).is_ok();
    open(&folder, 0o700);
    if opens {
        eprintln!("an unreadable folder opens here, as for root, so this case shows nothing");
        let _ = fs::remove_dir_all(state);
        return None;
    }
    Some(folder)
}

impl Unsynced {
    /// A stop of `realms` at 1 under `state`, whose realm `late` takes
    /// a hold from then on; none where a folder can't be shut.
    fn stopped(realms: &Plan, state: &Path) -> Option<Unsynced> {
        let mut here = Unsynced {
            machine: machine(),
            folder: shuts(state)?,
            from: NEVER,
            until: NEVER,
            over: false,
            ends: 0o700,
        };
        pause::stop(realms, state, "stop-all-1", "here", 1, &mut here.machine).expect("stops");
        here.machine.late_takes = true;
        Some(here)
    }

    /// Tends at `at` with the folder shut `from` an ask `until` another,
    /// and opens it after, as the next look needs to list it, however
    /// the tend ends.
    fn tended(
        &mut self,
        realms: &Plan,
        state: &Path,
        at: u64,
        (from, until): (&'static str, &'static str),
    ) -> Tended {
        (self.from, self.until, self.over) = (from, until, false);
        let _reopens = Reopens(self.folder.clone());
        let _held = FORKS
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        pause::tend(realms, state, "here", at, self).expect("tends")
    }
}

/// The folder shut through a whole look, and through none of one.
const SHUT: (&str, &str) = ("", NEVER);
const OPEN: (&str, &str) = (NEVER, NEVER);

/// What each thing a tend couldn't hold is told as being of.
fn whats(tended: &Tended) -> Vec<&str> {
    tended.unheld.iter().map(|one| one.what.as_str()).collect()
}

#[test]
fn a_record_in_place_whose_folder_cant_be_synced_is_a_record_written() {
    let state = scratch("folder-unsynced");
    let mut here = machine();
    let Some(folder) = shuts(&state) else {
        return;
    };
    open(&folder, 0o300);
    let stopped = pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here);
    open(&folder, 0o700);
    let record = json(&folder.join("stop-all-1.json"));
    assert!(
        stopped.is_ok()
            && record["froze"]
                .as_array()
                .is_some_and(|all| !all.is_empty()),
        "the record took its place, so the stop isn't said to have failed for a sync \
         that only keeps it through a power loss: {:?} {record}",
        stopped.as_ref().err()
    );
    let unsynced: Vec<String> = stopped
        .into_iter()
        .flat_map(|took| took.into_iter().take(1))
        .flat_map(|here| here.failed)
        .filter(|step| step.starts_with("couldn't sync"))
        .collect();
    assert_eq!(
        unsynced,
        [
            "couldn't sync the folder of what it pauses, so it may not last: Permission \
          denied (os error 13)"
        ],
        "and its answer says the one sync that failed, of the folder shut to it, as a \
         step this machine couldn't take, with none said of the stop's own record, \
         whose folder is open"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_record_whose_folder_cant_be_synced_at_a_look_is_told_once_and_is_the_record() {
    let state = scratch("sync-told");
    let realms = joining(&["late"]);
    let Some(mut here) = Unsynced::stopped(&realms, &state) else {
        return;
    };
    let look = here.tended(&realms, &state, 60_001, SHUT);
    let record = json(&state.join("paused/stop-all-1.json"));
    assert_eq!(
        (whats(&look), look.asked_starts, look.refused.as_slice()),
        (vec!["record's sync"], true, ["late".to_owned()].as_slice()),
        "an ask none of whose three writes could sync the folder tells it as one \
         thing, and the look goes on to refuse the starts it found open: {look:?}"
    );
    let why = &look.unheld[0].why;
    assert!(
        why.starts_with("couldn't sync the folder a stop's record is kept in: ")
            && why.ends_with(
                "; the record is in place, but a power loss may leave an earlier one, or \
                 none: with none no look would hold agents' timers, work or starts after \
                 it, and either way the starts of any realm still refused then that what \
                 is left doesn't name would stay refused past a resume; it is synced \
                 again each time the record is written"
            ),
        "it says what a failed sync leaves, and when it is synced again: {why}"
    );
    assert_eq!(
        (&record["starts_asked"], &record["starts"]),
        (&serde_json::json!(60_001), &serde_json::json!(["late"])),
        "and the record in place is the one the look wrote: {record}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn only_an_ask_whose_last_record_in_place_was_left_unsynced_tells_it() {
    let state = scratch("sync-each-write");
    let realms = joining(&["late"]);
    let Some(mut here) = Unsynced::stopped(&realms, &state) else {
        return;
    };
    let told = vec!["record's sync"];
    for (which, at, shut, tells) in [
        (
            "that starts are asked",
            60_001,
            ("", "starts list"),
            Vec::new(),
        ),
        (
            "the realm found open",
            120_002,
            ("starts list", "starts stop"),
            Vec::new(),
        ),
        ("the realm refused", 180_003, ("starts stop", NEVER), told),
    ] {
        // Let go in between, so each ask finds the realm open again.
        here.machine.held.clear();
        let look = here.tended(&realms, &state, at, shut);
        assert_eq!(
            (whats(&look), look.refused.as_slice()),
            (tells, ["late".to_owned()].as_slice()),
            "the write noting {which} alone couldn't be synced, and that is told only \
             where no write after it synced the folder, which keeps each record before \
             it too: {look:?} {:?}",
            here.machine.asked
        );
    }
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_record_left_unsynced_is_told_though_the_write_after_it_failed() {
    let state = scratch("sync-then-unwritten");
    let realms = joining(&["late"]);
    let Some(mut here) = Unsynced::stopped(&realms, &state) else {
        return;
    };
    // Shut to reading as the realm found open is noted, and to writing
    // as the realm refused is.
    here.ends = 0o500;
    let look = here.tended(&realms, &state, 60_001, ("starts list", "starts stop"));
    let record = json(&state.join("paused/stop-all-1.json"));
    assert_eq!(
        (whats(&look), &record["starts"]),
        (
            vec!["record", "record's sync"],
            &serde_json::json!(["late"])
        ),
        "the record in place is the one whose folder couldn't be synced, so a write \
         after it that failed leaves that told beside its own failure: {look:?}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn work_noted_at_a_look_whose_folder_cant_be_synced_is_frozen_and_nothing_told() {
    let state = scratch("sync-work-noted");
    let realms = joining(&["late"]);
    let Some(mut here) = Unsynced::stopped(&realms, &state) else {
        return;
    };
    here.tended(&realms, &state, 60_001, OPEN);
    here.machine
        .units
        .push(running("work-9-9.scope", "jobs-work-unranked.slice"));
    let look = here.tended(&realms, &state, 60_003, SHUT);
    let record = json(&state.join("paused/stop-all-1.json"));
    let noted = |unit: &serde_json::Value| unit == "work-9-9.scope";
    assert!(
        look.unheld.is_empty()
            && look.froze == ["work-9-9.scope"]
            && !look.asked_starts
            && record["froze"]
                .as_array()
                .is_some_and(|all| all.iter().any(noted)),
        "work started since is written down and frozen at a look between two asks, and \
         nothing is told of the sync that failed after, as nothing noted there outlasts \
         a power loss: {look:?} {record}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_sync_that_failed_is_said_over_once_a_look_that_asks_starts_syncs_the_folder() {
    let state = scratch("sync-over");
    let realms = joining(&["late"]);
    let Some(mut here) = Unsynced::stopped(&realms, &state) else {
        return;
    };
    let mut tending = Tending::default();
    let mut told = |here: &mut Unsynced, at: u64, shut| {
        let look = here.tended(&realms, &state, at, shut);
        let lines = tending.lines(&look, at);
        let of_sync = |line: &String| line.contains("sync");
        (
            whats(&look).join(", "),
            lines.into_iter().filter(of_sync).collect::<Vec<_>>(),
        )
    };
    let (failing, first) = told(&mut here, 60_001, SHUT);
    assert!(
        failing == "record's sync"
            && first.len() == 1
            && first[0].starts_with("<4>couldn't sync the folder a stop's record is kept in: ")
            && first[0].ends_with("line 1 of at most 4 in the last hour"),
        "a sync that failed is journalled as a warning, rationed as any that lasts: {first:?}"
    );
    assert_eq!(
        told(&mut here, 60_003, OPEN),
        (String::new(), Vec::new()),
        "a look between two asks writes nothing, so it says nothing of the folder's sync"
    );
    assert_eq!(
        told(&mut here, 120_002, SHUT),
        ("record's sync".to_owned(), Vec::new()),
        "an ask whose one write couldn't be synced either fails it still, the same words \
         held back and no end said"
    );
    assert_eq!(
        told(&mut here, 180_003, OPEN),
        (
            String::new(),
            vec!["the folder a stop's record is kept in is synced again".to_owned()]
        ),
        "and it is said over at the first look that asks agents' starts and syncs it"
    );
    let _ = fs::remove_dir_all(&state);
}
