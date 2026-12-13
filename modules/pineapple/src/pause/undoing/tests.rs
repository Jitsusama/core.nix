//! Cases over an undo's waits and what it minds unwritten.

use std::time::Duration;

use serde_json::{Value, json};

use super::{NO_MYCELIUM, NO_MYCELIUM_THERE, UNWRITTEN, UNWRITTEN_BESIDE};
use super::{
    Plan, RETRY_MOST_MS, RETRY_MS, Reached, Took, UNTIL_NOTED, UNTIL_REACHED, Unmarked, beyond,
    no_record, strike, undo, wait, waits,
};
use crate::pause::{Runs, System};

mod minded;

/// A mycelium that reaches no machine, and how often it was asked.
struct Nowhere(usize);

impl Runs for Nowhere {
    fn run(&mut self, _: &std::path::Path, _: &[String]) -> Result<String, String> {
        self.0 += 1;
        Err("mycelium: unreached: no link reaches room now (exit status: 69)".to_owned())
    }
}

#[test]
fn a_machines_steps_wait_as_out_of_reach_only_where_each_of_them_is() {
    let far = "couldn't reach it to resume there: no link".to_owned();
    let near = "couldn't resume there: refused".to_owned();
    assert_eq!(
        (
            waits(std::slice::from_ref(&far), false),
            waits(&[far, near], false),
            waits(&[], false)
        ),
        (Some(UNTIL_REACHED), None, None),
        "a machine with a step that answered beside one out of reach is tried \
         each minute, as any step is, and one with no step left waits on nothing"
    );
}

#[test]
fn a_wait_noted_is_read_between_a_minute_and_an_hour_and_grows_at_a_try_once_it_ran_out() {
    let noted = |wait: u64, due: u64| json!({"retry_wait": wait, "retry_at": due});
    assert_eq!(
        [
            wait(&noted(0, 5), true, 5),
            wait(&noted(0, 5), true, 4),
            wait(&noted(120 * RETRY_MS, 5), true, 4),
            wait(&noted(2 * RETRY_MS, 5), true, 5),
            wait(&noted(2 * RETRY_MS, 5), true, 4),
            wait(&noted(2 * RETRY_MS, 5), false, 5),
            wait(&json!({"retry_wait": 2 * RETRY_MS}), true, 5),
            wait(&json!({"retry_at": 5}), true, 5),
        ],
        [
            RETRY_MS,
            RETRY_MS,
            RETRY_MOST_MS,
            4 * RETRY_MS,
            2 * RETRY_MS,
            RETRY_MS,
            2 * RETRY_MS,
            RETRY_MS
        ],
        "a wait noted as nothing is a minute, grown or not, and one past the hour \
         an hour; a wait doubles at a try begun once it ran out and stays at one \
         begun sooner, or where no try is noted as due; with anything else left, \
         or no wait noted, it is the minute"
    );
}

#[test]
fn an_undo_whose_record_cant_be_written_is_tried_each_minute_and_its_wait_starts_over() {
    let state = std::env::temp_dir().join(format!("pineapple-undoing-far-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&state);
    std::fs::create_dir_all(state.join("stops")).expect("a folder for the stop");
    let resumed = json!({"id": "stop-all-1", "resumed": {"at": 5, "by": "joel"}});
    std::fs::write(state.join("stops/stop-all-1.json"), resumed.to_string())
        .expect("the stop, resumed");
    // A file where the pause's folder would be takes no record.
    std::fs::write(state.join("paused"), "").expect("a file in the folder's place");
    let plan = Plan {
        mycelium: Some("/mycelium".into()),
        ..Plan::default()
    };
    // Its wait has grown to eight minutes and run out, so the copy
    // an undo can't write names a try sixteen minutes off.
    let record = json!({"id": "stop-all-1", "undone": null, "sent": 1,
    "retry_wait": 8 * RETRY_MS, "retry_at": 5, "machines": [
        {"machine": "room", "realm": null, "asked": true},
    ]});
    let mut runs = Nowhere(0);
    let mut minded = Unmarked::default();

    let mut said = Vec::new();
    let tries: Vec<(bool, usize)> = [0, 1, 2, 3]
        .into_iter()
        .flat_map(|minutes| [minutes * RETRY_MS + 5, minutes * RETRY_MS + 6])
        .skip(1)
        .map(|at| {
            let mut paused = record.clone();
            let tried = minded.undo(&plan, &state, &mut paused, "here", at, &mut runs);
            said.extend(
                tried
                    .iter()
                    .map(|tried| crate::pause::said("resuming", &tried.took, None)),
            );
            (tried.is_some(), runs.0)
        })
        .collect();

    assert_eq!(
        tries,
        [
            (true, 1),
            (false, 1),
            (true, 2),
            (false, 2),
            (true, 3),
            (false, 3),
            (true, 4)
        ],
        "an undo that left only a room out of reach, and couldn't be written, is \
         tried again each minute, the writing being a step left here, though the \
         record it couldn't write names a try sixteen minutes off"
    );
    let unwritten = said.first().expect("a line for the first try");
    assert!(
        said.iter().all(|line| line == unwritten)
            && unwritten.contains("; here couldn't write down what was undone: ")
            && unwritten.contains(", tried again each minute; room couldn't reach it to")
            && unwritten.ends_with(UNTIL_REACHED),
        "and each try's line says so of the writing, as is true: {said:?}"
    );
    std::fs::remove_file(state.join("paused")).expect("the folder's place is freed");
    let mut paused = record.clone();
    let written = minded.undo(
        &plan,
        &state,
        &mut paused,
        "here",
        4 * RETRY_MS + 6,
        &mut runs,
    );
    assert_eq!(
        (
            written.map(|tried| tried.took[0].failed.clone()),
            &paused["retry_wait"]
        ),
        (Some(Vec::new()), &json!(RETRY_MS)),
        "once the record can be written the room's wait starts at the minute, \
         though tries came each minute while it couldn't"
    );
    let _ = std::fs::remove_dir_all(&state);
}

#[test]
fn a_taking_names_its_stop_where_nothing_is_asked_of_any_machine() {
    let state = std::env::temp_dir().join(format!("pineapple-undoing-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&state);
    // Neither path runs a program, so nothing is given long to.
    let mut runs = System {
        limit: Duration::ZERO,
    };
    let plan = Plan::default();
    let mut paused = json!({"id": "stop-all-1", "undone": 5});
    let marking = Unmarked::default().undo(&plan, &state, &mut paused, "here", 6, &mut runs);
    let marked: Vec<(&str, &str)> = marking
        .iter()
        .flat_map(|tried| &tried.took)
        .map(|one| (one.machine.as_str(), one.stop.as_str()))
        .collect();
    assert!(
        marking.as_ref().is_some_and(|tried| !tried.recordless),
        "a try with only its writing left, of an undo nothing here minds, read no \
         record, so it says of none that no resume asked it, though nothing is \
         under its stop's name here"
    );
    let at = Reached {
        machine: "mac".to_owned(),
        realm: Some("work".to_owned()),
        asked: true,
    };
    let said = json!({"id": "stop-all-2"});
    let unreached = beyond::elsewhere(&plan, &mut runs, &at, &said, "stop", 1, 1);
    assert_eq!(
        (marked, unreached),
        (
            vec![("here", "stop-all-1")],
            Took {
                machine: "mac".to_owned(),
                failed: vec!["this machine names no mycelium to reach it".to_owned()],
                recorded: false,
                reached: false,
                realm: Some("work".to_owned()),
                stop: "stop-all-2".to_owned(),
            }
        ),
        "an undo with only its writing left, and a machine a plan with no mycelium \
         can't reach, are each taken for the stop they were of, by its id, as every \
         other taking is"
    );
    let _ = std::fs::remove_dir_all(&state);
}

/// What a case leaves in the place of a stop's record, given by its
/// path, where a resumed one stands.
type Leaves = fn(&std::path::Path);

#[test]
fn a_try_is_recordless_only_where_what_is_under_its_stops_name_was_read_and_is_none_of_it() {
    let rows: [(&str, Leaves, bool); 8] = [
        ("resumed", |_| (), false),
        (
            "nameless",
            |file| write(file, r#"{"resumed": {"at": 5, "by": "joel"}}"#),
            false,
        ),
        (
            "standing",
            |file| write(file, r#"{"id": "stop-all-1"}"#),
            false,
        ),
        (
            "barred",
            |file| std::fs::create_dir(file).expect("a folder in its place"),
            false,
        ),
        ("gone", |_| (), true),
        (
            "torn",
            |file| write(file, r#"{"id": "stop-all-1", "resu"#),
            true,
        ),
        ("no-object", |file| write(file, "[]"), true),
        (
            "anothers",
            |file| write(file, r#"{"id": "stop-all-9", "resumed": {"at": 5}}"#),
            true,
        ),
    ];
    for (name, leaves, recordless) in rows {
        let state = resumed(&format!("recordless-{name}"));
        let file = state.join("stops/stop-all-1.json");
        if name != "resumed" {
            std::fs::remove_file(&file).expect("the resumed record is taken away");
        }
        leaves(&file);
        let mut paused = json!({"id": "stop-all-1", "undone": null});
        let (plan, mut runs) = (Plan::default(), Nowhere(0));
        let tried = Unmarked::default().undo(&plan, &state, &mut paused, "here", 6, &mut runs);
        assert_eq!(
            (
                tried.map(|tried| tried.recordless),
                no_record(&state, "stop-all-1")
            ),
            (Some(recordless), recordless),
            "{name}: a try says no resume asked it where what is under its stop's name \
             was read and is no record of that stop, gone, torn, JSON that is no object \
             or another stop's, and not where the stop's own record reads, resumed or \
             standing, by the id it gives or its file's name, nor where what is there \
             couldn't be read, which may be a resume; and a try that only writes an \
             undo down weighs what is there the same"
        );
        let _ = std::fs::remove_dir_all(&state);
    }
}

#[test]
fn an_undo_no_resume_asked_is_one_at_each_try_of_its_writing_while_no_record_reads() {
    // Whether the stop's record is back, resumed, before the second
    // try, whether it is gone again before the third, and whether
    // each try then says no resume asked the undo.
    let rows = [
        (false, false, [true, true, true]),
        (true, false, [true, false, false]),
        (true, true, [true, false, false]),
    ];
    for (back, again, unasked) in rows {
        let state = resumed(&format!("recordless-unwritten-{back}-{again}"));
        let stop = state.join("stops/stop-all-1.json");
        let kept = std::fs::read_to_string(&stop).expect("the stop, resumed");
        std::fs::remove_file(&stop).expect("the record is taken away");
        // A file where the pause's folder would be takes no record.
        write(&state.join("paused"), "");
        let record = json!({"id": "stop-all-1", "undone": null});
        let (plan, mut runs) = (Plan::default(), Nowhere(0));
        let mut minded = Unmarked::default();
        let mut said = Vec::new();
        for nth in 0..3 {
            if nth == 1 && back {
                write(&stop, &kept);
            }
            if nth == 2 {
                std::fs::remove_file(state.join("paused")).expect("the folder's place is freed");
            }
            if nth == 2 && again {
                std::fs::remove_file(&stop).expect("the record is taken away again");
            }
            let (mut paused, at) = (record.clone(), 6 + nth * RETRY_MS);
            let one = minded.undo(&plan, &state, &mut paused, "here", at, &mut runs);
            said.push(one.map(|tried| (tried.recordless, tried.took[0].failed.len())));
        }
        assert_eq!(
            said,
            [
                Some((unasked[0], 1)),
                Some((unasked[1], 1)),
                Some((unasked[2], 0))
            ],
            "back {back}, gone again {again}: an undo no resume asked, whole but for \
             its writing, is that undo at the try a minute on that only writes it \
             down, and at the one that does, so each says no resume asked it; not \
             once the stop's record reads there again, resumed, of which that would \
             no longer be so, nor after, though the record goes again: a resume \
             was read of it"
        );
        let _ = std::fs::remove_dir_all(&state);
    }
}

#[test]
fn an_undo_a_resume_asked_is_one_still_though_its_record_goes_before_a_later_try() {
    let state = resumed("recordless-asked");
    let stop = state.join("stops/stop-all-1.json");
    let (plan, mut runs) = (Plan::default(), Nowhere(0));
    // The pause's record as the last write left it. Each try after
    // the first is by a daemon that minds nothing, as one started
    // since, so what it knows of the tries before is in that record.
    let kept = || -> Value {
        let kept = std::fs::read_to_string(state.join("paused/stop-all-1.json"));
        serde_json::from_str(&kept.expect("the pause is kept")).expect("and reads")
    };
    let look = |at: u64, runs: &mut Nowhere| {
        let mut paused = kept();
        let one = Unmarked::default().undo(&plan, &state, &mut paused, "here", at, runs);
        one.map(|tried| (tried.recordless, tried.took[0].failed.len()))
    };
    // A resume typed, whose undo leaves here the thaw of what the
    // stop froze, nothing answering.
    let mut paused = json!({"id": "stop-all-1", "undone": null, "froze": ["work-1.scope"]});
    let typed = undo(&plan, &state, &mut paused, "here", 6, &mut runs);
    std::fs::remove_file(&stop).expect("the record is taken away");
    let lost = look(6 + RETRY_MS, &mut runs);
    // Read standing again by a try, the folder not listing it, which
    // strikes the resume noted as a look that found it standing does.
    write(&stop, r#"{"id": "stop-all-1"}"#);
    let stood = look(6 + 2 * RETRY_MS, &mut runs);
    std::fs::remove_file(&stop).expect("and taken away again");
    let unasked = look(6 + 3 * RETRY_MS, &mut runs);
    let still = look(6 + 4 * RETRY_MS, &mut runs);
    assert_eq!(
        (typed[0].failed.len(), lost, stood, unasked, still),
        (
            1,
            Some((false, 1)),
            Some((false, 2)),
            Some((true, 1)),
            Some((true, 1))
        ),
        "an undo a resume asked, typed, a thaw left here, is asked by it still at a \
         daemon's try after its stop's record went, which says of none that no \
         resume was read; a try that reads the stop standing is asked by no \
         resume and strikes the one noted, so the try after, which reads no \
         record, says so, and the one after that, the thaw left still: a try no \
         resume asked notes none"
    );
    let _ = std::fs::remove_dir_all(&state);
}

#[test]
fn a_resume_read_that_couldnt_be_noted_is_minded_with_the_undo_left_unwritten() {
    let state = resumed("recordless-note-unwritten");
    // A file where the pause's folder would be takes no record.
    write(&state.join("paused"), "");
    let record = json!({"id": "stop-all-1", "undone": null, "froze": ["work-1.scope"]});
    let (plan, mut runs) = (Plan::default(), Nowhere(0));
    let mut tried = |minded: &mut Unmarked, at: u64| {
        let mut paused = record.clone();
        let one = minded.undo(&plan, &state, &mut paused, "here", at, &mut runs);
        one.map(|tried| tried.recordless)
    };
    let mut minded = Unmarked::default();
    let read = tried(&mut minded, 6);
    std::fs::remove_file(state.join("stops/stop-all-1.json")).expect("the record is taken away");
    let minding = tried(&mut minded, 6 + RETRY_MS);
    let fresh = tried(&mut Unmarked::default(), 6 + RETRY_MS);
    assert_eq!(
        (read, minding, fresh),
        (Some(false), Some(false), Some(true)),
        "a try that read its stop resumed and left a thaw, its record unwritten, \
         is minded with what it would have written, the resume read among it: \
         the daemon's next try, the stop's record gone, is that resume's still, \
         where one that minds nothing and reads the record as it was says no \
         resume was read"
    );
    let _ = std::fs::remove_dir_all(&state);
}

#[test]
fn a_resume_read_is_struck_of_a_stop_found_standing_though_the_strike_cant_be_written() {
    let state = resumed("rested-read");
    let stop = state.join("stops/stop-all-1.json");
    let noted = json!({"id": "stop-all-1", "undone": null, "resume_read": true});
    let (plan, mut runs) = (Plan::default(), Nowhere(0));
    write(&stop, r#"{"id": "stop-all-1"}"#);
    let mut minded = Unmarked::default();
    let mut written = noted.clone();
    minded.rested(&state, &mut written, 6);
    let kept = std::fs::read_to_string(state.join("paused/stop-all-1.json"));
    let kept: Value = serde_json::from_str(&kept.expect("the pause is kept")).expect("and reads");
    assert!(
        written["resume_read"].is_null() && kept == written,
        "a stop found standing has the resume read of it struck from its pause's \
         record, which is written so: {written} {kept}"
    );
    // A file where the pause's folder would be takes no record.
    std::fs::remove_dir_all(state.join("paused")).expect("the pause's folder goes");
    write(&state.join("paused"), "");
    let mut unwritten = noted.clone();
    minded.rested(&state, &mut unwritten, 6);
    std::fs::remove_file(&stop).expect("the stop's record is taken away");
    let mut tried = |minded: &mut Unmarked| {
        let mut paused = noted.clone();
        let one = minded.undo(&plan, &state, &mut paused, "here", 7, &mut runs);
        one.map(|tried| tried.recordless)
    };
    let minding = tried(&mut minded);
    let fresh = tried(&mut Unmarked::default());
    assert_eq!(
        (unwritten["resume_read"].is_null(), minding, fresh),
        (true, Some(true), Some(false)),
        "a strike that couldn't be written is minded while the record reads as it \
         did, so the undo of that stop, its record gone since, says no resume was \
         read, and waits out no minute for a try that never was; only a daemon \
         that minds nothing, started since, takes the record's word that one was"
    );
    let _ = std::fs::remove_dir_all(&state);
}

#[test]
fn a_look_held_back_notes_a_resume_only_of_a_stop_that_reads_resumed() {
    // What is under the stop's name, none where nothing is, and
    // whether a resume is noted of it.
    let rows = [
        (
            "resumed",
            Some(r#"{"id": "stop-all-1", "resumed": {"at": 5}}"#),
            true,
        ),
        ("nameless", Some(r#"{"resumed": {"at": 5}}"#), true),
        ("standing", Some(r#"{"id": "stop-all-1"}"#), false),
        ("torn", Some(r#"{"id": "stop-all-1", "resu"#), false),
        (
            "anothers",
            Some(r#"{"id": "stop-all-9", "resumed": {"at": 5}}"#),
            false,
        ),
        ("gone", None, false),
    ];
    for (name, left, noted) in rows {
        let state = resumed(&format!("noted-{name}"));
        let file = state.join("stops/stop-all-1.json");
        std::fs::remove_file(&file).expect("the resumed record is taken away");
        if let Some(left) = left {
            write(&file, left);
        }
        let paused = json!({"id": "stop-all-1", "undone": null});
        Unmarked::default().resume_noted(&state, &paused);
        let kept = std::fs::read_to_string(state.join("paused/stop-all-1.json")).ok();
        let kept: Option<Value> = kept.map(|kept| serde_json::from_str(&kept).expect("it reads"));
        let mut want = paused.clone();
        want["resume_read"] = json!(true);
        assert_eq!(
            kept,
            noted.then_some(want),
            "{name}: a look that undoes nothing of a stop yet writes that it read \
             the stop resumed only where it did, by its id or its file's name: of \
             one standing, torn, another's or gone no resume was read, and nothing \
             is written"
        );
        let _ = std::fs::remove_dir_all(&state);
    }
    let state = resumed("noted-already");
    let paused = json!({"id": "stop-all-1", "undone": null, "resume_read": true});
    Unmarked::default().resume_noted(&state, &paused);
    assert!(
        !state.join("paused").exists(),
        "a pause that notes a resume read already is written at no look after"
    );
    let _ = std::fs::remove_dir_all(&state);
}

#[test]
fn a_resume_a_held_look_read_is_noted_in_what_is_minded_of_its_pause() {
    let read = json!({"id": "stop-all-1", "undone": null});
    let (plan, mut runs) = (Plan::default(), Nowhere(0));
    // Whether the undo of the pause `read`, its stop's record gone
    // since, is one no resume asked.
    let mut unasked = |minded: &mut Unmarked, state: &std::path::Path, read: &Value| {
        std::fs::remove_file(state.join("stops/stop-all-1.json")).expect("the stop's record goes");
        let one = minded.undo(&plan, state, &mut read.clone(), "here", 7, &mut runs);
        one.map(|tried| tried.recordless)
    };
    // A file where the pause's folder would be takes no record.
    let state = resumed("noted-unwritten");
    write(&state.join("paused"), "");
    let mut minded = Unmarked::default();
    minded.resume_noted(&state, &read);
    let unwritten = unasked(&mut minded, &state, &read);
    let _ = std::fs::remove_dir_all(&state);
    // The stop found standing, its pause noting a resume read whose
    // strike can't be written, and then resumed under another's hold.
    let state = resumed("noted-beside-a-strike");
    write(&state.join("paused"), "");
    let noted = json!({"id": "stop-all-1", "undone": null, "resume_read": true});
    let mut minded = Unmarked::default();
    minded.rested(&state, &mut noted.clone(), 6);
    minded.resume_noted(&state, &noted);
    let struck = unasked(&mut minded, &state, &noted);
    let _ = std::fs::remove_dir_all(&state);
    assert_eq!(
        (unwritten, struck),
        (Some(false), Some(false)),
        "a resume a held look read is minded where its note can't be written, and \
         noted in a strike minded of the pause over the note that strike left on \
         disk: the undo after, the stop's record gone, is that resume's"
    );
    // An undo whole, its mark alone unwritten, and the folder open
    // to write again at the held look.
    let state = resumed("noted-beside-an-undo");
    write(&state.join("paused"), "");
    let mut minded = Unmarked::default();
    let whole = minded.undo(&plan, &state, &mut read.clone(), "here", 6, &mut runs);
    std::fs::remove_file(state.join("paused")).expect("the folder's place is cleared");
    minded.resume_noted(&state, &read);
    let again = minded.undo(&plan, &state, &mut read.clone(), "here", 7, &mut runs);
    assert!(
        whole.is_some() && !state.join("paused").exists() && again.is_none(),
        "a held look writes no note over the record of a pause undone whole and \
         unmarked, so what is minded of it stands and its minute is waited still"
    );
    // The record written since by another hand, as a resume typed.
    let since = json!({"id": "stop-all-1", "undone": null, "froze": ["a.service"]});
    minded.resume_noted(&state, &since);
    assert!(
        state.join("paused/stop-all-1.json").exists(),
        "what is minded of a record that reads otherwise since stands for it no \
         longer, so the note of that one is written"
    );
    let _ = std::fs::remove_dir_all(&state);
}

/// Writes `text` in a record's place at `file`.
fn write(file: &std::path::Path, text: &str) {
    std::fs::write(file, text).expect("what the case leaves in the record's place");
}

/// A state folder for the case `name`, with a stop resumed in it.
fn resumed(name: &str) -> std::path::PathBuf {
    let state =
        std::env::temp_dir().join(format!("pineapple-undoing-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&state);
    std::fs::create_dir_all(state.join("stops")).expect("a folder for the stop");
    let resumed = json!({"id": "stop-all-1", "resumed": {"at": 5, "by": "joel"}});
    std::fs::write(state.join("stops/stop-all-1.json"), resumed.to_string())
        .expect("the stop, resumed");
    state
}

#[test]
fn a_typed_undo_that_cant_be_written_beside_a_try_far_off_says_no_look_tries_before_it() {
    let state = resumed("noted");
    // A file where the pause's folder would be takes no record.
    std::fs::write(state.join("paused"), "").expect("a file in the folder's place");
    let plan = Plan {
        mycelium: Some("/mycelium".into()),
        ..Plan::default()
    };
    let hour = 60 * RETRY_MS;
    // At 6, a try at a minute and 7 is the first more than a minute
    // off, and one at a minute and 6 the last that isn't.
    let dues = [Some(5 + hour), Some(RETRY_MS + 7), Some(RETRY_MS + 6), None];
    let lines: Vec<String> = dues
        .into_iter()
        .map(|due| {
            let mut paused = json!({"id": "stop-all-1", "undone": null, "sent": 1,
            "retry_wait": hour, "retry_at": due, "machines": [
                {"machine": "room", "realm": null, "asked": true},
            ]});
            let took = undo(&plan, &state, &mut paused, "here", 6, &mut Nowhere(0));
            crate::pause::said("resuming", &took, None)
        })
        .collect();
    let noted = ", and no look tries again until the try its record notes";
    for line in &lines[..2] {
        assert!(
            line.contains(
                "; here couldn't write down what was undone, beside a try its record notes: "
            ) && line.contains(&format!(
                "{noted}; room couldn't reach it to resume there: "
            )) && line.ends_with(noted)
                && !line.contains("tried again each minute"),
            "the daemon minds nothing of a resume typed, so with its record left naming \
             a try more than a minute off no look tries before that, and the line says \
             so of the writing and of the room, neither tried each minute: {line}"
        );
    }
    for line in &lines[2..] {
        assert!(
            line.contains("; here couldn't write down what was undone: ")
                && line.contains(", tried again each minute; room couldn't reach it to")
                && !line.contains(UNTIL_NOTED),
            "with the try its record notes a minute off at most, or none, the \
             writing is tried again each minute as it says: {line}"
        );
    }
    let _ = std::fs::remove_dir_all(&state);
}

#[test]
fn a_stop_standing_again_has_a_far_try_struck_once_and_a_near_one_left() {
    let state = resumed("rested");
    let read = |state: &std::path::Path| -> Option<serde_json::Value> {
        let kept = std::fs::read_to_string(state.join("paused/stop-all-1.json")).ok()?;
        serde_json::from_str(&kept).ok()
    };
    let unwaited = json!({"id": "stop-all-1", "undone": null, "retry_at": RETRY_MS + 7});
    let mut alone = unwaited.clone();
    strike(&state, &mut alone, 6);
    let bare = json!({"id": "stop-all-1", "undone": null,
        "retry_at": null, "retry_wait": null});
    assert_eq!(
        (&alone, read(&state).as_ref()),
        (&bare, Some(&bare)),
        "a try more than a minute off is struck where no wait is noted beside it, as \
         another build or a clock stepped back leaves one"
    );
    std::fs::remove_dir_all(state.join("paused")).expect("the pause's folder goes");
    let none = json!({"id": "stop-all-1", "undone": null, "retry_at": null});
    let near = json!({"id": "stop-all-1", "undone": null, "retry_at": RETRY_MS + 6});
    for mut nothing in [none, near] {
        let before = nothing.clone();
        strike(&state, &mut nothing, 6);
        assert_eq!(
            (nothing, state.join("paused").exists()),
            (before, false),
            "with no wait noted and no try more than a minute off there is nothing \
             to strike, so a look at a standing stop writes nothing"
        );
    }
    let far = json!({"id": "stop-all-1", "undone": null,
        "retry_at": RETRY_MS + 7, "retry_wait": 4 * RETRY_MS});
    // A file where the pause's folder would be takes no record.
    std::fs::write(state.join("paused"), "").expect("a file in the folder's place");
    let struck = json!({"id": "stop-all-1", "undone": null,
        "retry_at": null, "retry_wait": null});
    let mut unwritten = far.clone();
    strike(&state, &mut unwritten, 6);
    assert_eq!(
        unwritten, struck,
        "a strike that can't be written is made of the record in hand all the same, \
         so nothing the look writes after puts the try back"
    );
    std::fs::remove_file(state.join("paused")).expect("the folder's place is freed");
    let mut again = far;
    strike(&state, &mut again, 6);
    assert_eq!(
        (&again, read(&state).as_ref()),
        (&struck, Some(&struck)),
        "the next look reads the record as it was and strikes again, and once that \
         can be written a try more than a minute off is gone with its wait"
    );
    let mut within = json!({"id": "stop-all-1", "undone": null,
        "retry_at": RETRY_MS + 6, "retry_wait": 4 * RETRY_MS});
    strike(&state, &mut within, 6);
    let left = json!({"id": "stop-all-1", "undone": null,
        "retry_at": RETRY_MS + 6, "retry_wait": null});
    assert_eq!(
        (&within, read(&state).as_ref()),
        (&left, Some(&left)),
        "a try within the minute is left, so a record read whole and torn by turns \
         is undone a minute apart at most, and only its wait is struck"
    );
    let _ = std::fs::remove_dir_all(&state);
}

#[test]
fn a_try_one_stops_record_notes_is_said_of_that_stops_steps_alone() {
    let step = |what: &str| format!("couldn't {what}: read-only");
    let took = |stop: &str, machine: &str, failed: Vec<String>| Took {
        machine: machine.to_owned(),
        failed,
        recorded: false,
        reached: true,
        realm: None,
        stop: stop.to_owned(),
    };
    // Two stops' undos told as one, as a resume typed tells them:
    // the first's record notes a try far off, the second's none.
    let line = crate::pause::said(
        "resuming",
        &[
            took("stop-all-1", "here", vec![step(UNWRITTEN_BESIDE)]),
            took("stop-all-1", "room", vec![step("reach it to resume there")]),
            took("stop-all-1", "mac", vec![NO_MYCELIUM_THERE.to_owned()]),
            took(
                "stop-all-2",
                "here",
                vec![step("thaw work-1.scope"), step(UNWRITTEN)],
            ),
            took("stop-all-2", "room", vec![step("reach it to resume there")]),
        ],
        None,
    );
    assert_eq!(
        line,
        "resuming nothing fully; here couldn't write down what was undone, beside a try \
         its record notes: read-only, and no look tries again until the try its record \
         notes; room couldn't reach it to resume there: read-only, and no look tries \
         again until the try its record notes; mac this machine names no mycelium to \
         reach it, and no try finds one until the plan it reads names one that is \
         there: a resume typed here reads the plan anew, the daemon only as it starts; \
         here couldn't thaw work-1.scope: \
         read-only, couldn't write down what was undone: read-only, tried again each \
         minute; room couldn't reach it to resume there: read-only, tried again each \
         minute, or, once only machines out of reach are left, after twice as long each \
         time, an hour at most",
        "each stop's record notes its own try, so the wait one notes is said of its \
         own steps, a machine out of reach among them, though not in place of what a \
         machine waits on beyond any try, and the other stop's are tried as the look \
         after tries them"
    );
}

#[test]
fn a_start_left_beside_a_try_its_stops_record_notes_is_not_said_tried_each_minute() {
    let step = |what: &str| format!("couldn't {what}: read-only");
    let here = |stop: &str| Took {
        machine: "here".to_owned(),
        failed: vec![NO_MYCELIUM.to_owned(), step(UNWRITTEN_BESIDE)],
        recorded: false,
        reached: true,
        realm: None,
        stop: stop.to_owned(),
    };
    // A record another hand left, which names starts beside a try far
    // off, undone under a plan that names no mycelium: twice, so the
    // plan is said whole once and pointed back to after.
    let line = crate::pause::said("resuming", &[here("stop-all-1"), here("stop-all-2")], None);
    assert_eq!(
        line,
        "resuming nothing fully; here this machine names no mycelium to let agents \
         start, couldn't write down what was undone, beside a try its record notes: \
         read-only, and no look tries again until the try its record notes, nor does a \
         try find a mycelium until the plan it reads names one that is there: a resume \
         typed here reads the plan anew, the daemon only as it starts; here this machine \
         names no mycelium to let agents start, couldn't write down what was undone, \
         beside a try its record notes: read-only, and no look tries again until the try \
         its record notes, nor does a try find a mycelium until such a plan is read",
        "no look takes up a step of a stop before the try its record notes, so a step \
         beside one left for want of a mycelium is said to wait for that try, never as \
         tried each minute"
    );
    assert!(
        line.contains(UNTIL_NOTED),
        "and it is said by the words the noted try is said by wherever it holds"
    );
}
