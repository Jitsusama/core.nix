//! What a stop paused here whose record a look can't read, or whose
//! folder it can't list: no look holds for its stop or undoes it,
//! which the journal and a typed resume's line say, until a look
//! reads it and undoes it whole, or finds the record taken away,
//! which undoes nothing.

use std::fs;
use std::path::PathBuf;

use pineapple::pause::{self, Tending};

use super::super::{FROZEN, Machine, asked_with, machine, plan, resumed, running, scratch};
use super::told;
use super::unread::Shut;

/// What is said once each record of a pause reads.
const READ_AGAIN: &str = "no record of what a stop paused here is left unread";

/// What the warning of a record unread says past what it names.
const UNTIL_READ: &str = "); no look holds for that stop or undoes what it paused, or keeps \
    afresh what a stop said here pauses with none kept, until it \
    reads, so what it froze, stopped or refused here may stay so once its stop is resumed; \
    it is read again at each look, and a file that will never read ends this once it is \
    taken away, which undoes nothing, and has the next look keep afresh, and hold by, what \
    a stop said here that stands pauses with none kept; told again hourly while it fails \
    the same way, line";

/// A state folder `name` whose one stop on everything froze agents'
/// work, and the record of what it paused, torn short.
fn torn(name: &str) -> (PathBuf, Machine, PathBuf, String) {
    let state = scratch(name);
    let mut here = machine();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    let record = state.join("paused/stop-all-1.json");
    let whole = fs::read_to_string(&record).expect("what the stop paused reads");
    fs::write(&record, &whole[..whole.len() / 2]).expect("the record is torn");
    (state, here, record, whole)
}

#[test]
fn a_pause_whose_record_is_torn_is_told_and_left_as_it_is_until_a_look_reads_it() {
    let (state, mut here, record, whole) = torn("ends-unpaused");
    // Another that names no stop, first by a name that breaks a line.
    let nameless = state.join("paused/a\nb.json");
    fs::write(&nameless, "{}").expect("a record naming no stop is written");
    let first = format!(
        "{}/a b.json: it names no stop",
        state.join("paused").display()
    );
    let warned = format!(
        "<4>couldn't read what a stop paused here ({first}, and 1 more); no look holds \
         for that stop or undoes what it paused, or keeps afresh what a stop said here \
         pauses with none kept, until it reads, "
    );
    let mut tending = Tending::default();
    here.units.push(running("work-9-9.scope", "jobs.slice"));
    let stood = told(&mut tending, &plan(), &state, 2, &mut here);
    assert!(
        stood.len() == 1 && stood[0].starts_with(&warned),
        "the look says in one line which record it couldn't read first, made \
         plain, with why, and how many more: {stood:?}"
    );
    assert_eq!(
        asked_with(&here, " freeze "),
        Vec::<String>::new(),
        "and holds nothing for its stop: work started since isn't frozen"
    );
    resumed(&state, 3);
    let quiet = told(&mut tending, &plan(), &state, 4, &mut here);
    let undone = pause::settle(&plan(), &state, "here", 5, &mut here).expect("settles");
    assert_eq!(
        (quiet, undone, asked_with(&here, " thaw ")),
        (Vec::new(), Vec::new(), Vec::new()),
        "with its stop resumed no look undoes what it paused, nor does a typed \
         resume, and the look says it no more than once in the hour"
    );
    assert_eq!(
        pause::typed::after(&state).1.unpaused,
        Some(format!("{}: it names no stop", nameless.display())),
        "a resume typed meanwhile is given the first of them to name"
    );
    fs::remove_file(&nameless).expect("the nameless record is taken away");
    let one = told(&mut tending, &plan(), &state, 6, &mut here);
    let named = format!(
        "<4>couldn't read what a stop paused here ({}: it holds no record: ",
        record.display()
    );
    assert!(
        one.len() == 1
            && one[0].starts_with(&named)
            && !one[0].contains(" more)")
            && one[0].ends_with(&format!("{UNTIL_READ} 2 of at most 4 in the last hour")),
        "one record left unread is named alone, in other words than before and so \
         told again, with what ends it and that taking it away undoes nothing: {one:?}"
    );
    fs::write(&record, whole).expect("the torn one is put back whole");
    let read = told(&mut tending, &plan(), &state, 8, &mut here);
    assert_eq!(
        (
            asked_with(&here, " thaw "),
            read,
            pause::typed::after(&state).1.unpaused
        ),
        (
            vec![format!("systemctl --user thaw -- {FROZEN}")],
            vec![
                READ_AGAIN.to_owned(),
                "resuming every session on here and mac".to_owned()
            ],
            None
        ),
        "the look that reads it says each reads and undoes what its stop froze"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_pause_unread_that_is_taken_away_is_said_to_be_over_and_nothing_of_it_is_undone() {
    let (state, mut here, record, _) = torn("ends-unpaused-gone");
    let mut tending = Tending::default();
    let warned = told(&mut tending, &plan(), &state, 2, &mut here);
    resumed(&state, 3);
    fs::remove_file(&record).expect("the torn record is taken away");
    let over = told(&mut tending, &plan(), &state, 4, &mut here);
    let undone = pause::settle(&plan(), &state, "here", 5, &mut here).expect("settles");
    let thawed = asked_with(&here, " thaw ");
    let after = told(&mut tending, &plan(), &state, 6, &mut here);
    assert_eq!(
        (warned.len(), over, undone, thawed, after),
        (
            1,
            vec![READ_AGAIN.to_owned()],
            Vec::new(),
            Vec::new(),
            Vec::new()
        ),
        "the look that finds a record that never read taken away says none is \
         left unread, once, and thaws nothing, as the warning said: what its stop \
         froze stays frozen, for a typed resume too"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_folder_of_pauses_that_wont_list_is_told_as_the_folder_until_a_look_lists_it() {
    let state = scratch("ends-unpaused-folder");
    let mut here = machine();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    let Some(shut) = Shut::of(&state, "paused") else {
        let _ = fs::remove_dir_all(&state);
        return;
    };
    let folder = format!(
        "{}: Permission denied (os error 13)",
        state.join("paused").display()
    );
    let mut tending = Tending::default();
    here.units.push(running("work-9-9.scope", "jobs.slice"));
    let unlisted = told(&mut tending, &plan(), &state, 2, &mut here);
    let warned = format!(
        "<4>couldn't list what stops paused here ({folder}); no look holds for any stop \
         whose record there it didn't come to, or undoes what that stop paused, or \
         keeps afresh what a stop said here pauses with none kept, until \
         the folder lists whole, "
    );
    assert!(
        unlisted.len() == 1
            && unlisted[0].starts_with(&warned)
            && unlisted[0].contains(", and taking a file away from it is no way out; told again")
            && asked_with(&here, " freeze ").is_empty(),
        "a look whose lock opens in a folder shut to listing says the folder went \
         unlisted, in words of any stop's record and not of a file to take away, \
         and holds nothing for the stop that stands: {unlisted:?}"
    );
    assert_eq!(
        pause::typed::after(&state).1.unpaused,
        Some(folder),
        "a resume typed meanwhile is given the folder to name"
    );
    drop(shut);
    let listed = told(&mut tending, &plan(), &state, 4, &mut here);
    assert!(
        listed.iter().any(|line| line == READ_AGAIN)
            && asked_with(&here, " freeze ")
                .iter()
                .any(|ask| ask.contains("work-9-9.scope")),
        "the look that lists it says none is left unread and holds again for the \
         stop: {listed:?} {:?}",
        here.asked
    );
    let _ = fs::remove_dir_all(&state);
}
