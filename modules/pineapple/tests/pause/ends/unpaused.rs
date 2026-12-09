//! What a stop paused here whose record a look can't read: no look
//! holds for its stop or undoes it, which the journal and a typed
//! resume's line say, until a look reads it and undoes it whole.

use std::fs;

use pineapple::pause::{self, Tending};

use super::super::{FROZEN, asked_with, machine, plan, resumed, running, scratch};
use super::told;

#[test]
fn a_pause_whose_record_is_torn_is_told_and_left_as_it_is_until_a_look_reads_it() {
    let state = scratch("ends-unpaused");
    let mut here = machine();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    let record = state.join("paused/stop-all-1.json");
    let whole = fs::read_to_string(&record).expect("what the stop paused reads");
    fs::write(&record, &whole[..whole.len() / 2]).expect("the record is torn");
    // Another that names no stop, first by a name that breaks a line.
    let nameless = state.join("paused/a\nb.json");
    fs::write(&nameless, "{}").expect("a record naming no stop is written");
    let first = format!(
        "{}/a b.json: it names no stop",
        state.join("paused").display()
    );
    let warned = format!(
        "<4>couldn't read what a stop paused here ({first}, and 1 more); no look holds \
         for that stop or undoes what it paused until it reads, "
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
    assert_eq!(
        (
            told(&mut tending, &plan(), &state, 4, &mut here),
            asked_with(&here, " thaw "),
            pause::settle(&plan(), &state, "here", 5, &mut here).expect("settles"),
        ),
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
    fs::write(&record, whole).expect("the torn one is put back whole");
    let read = told(&mut tending, &plan(), &state, 6, &mut here);
    assert_eq!(
        (
            asked_with(&here, " thaw "),
            read,
            pause::typed::after(&state).1.unpaused
        ),
        (
            vec![format!("systemctl --user thaw -- {FROZEN}")],
            vec![
                "no record of what a stop paused here is left unread".to_owned(),
                "resuming every session on here and mac".to_owned()
            ],
            None
        ),
        "the look that reads it says each reads and undoes what its stop froze"
    );
    let _ = fs::remove_dir_all(&state);
}
