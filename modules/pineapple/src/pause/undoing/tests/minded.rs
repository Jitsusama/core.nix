//! What stands in a record's place for the try a look waits for, and
//! for whether an undo that only writes was one no resume asked.

use std::path::Path;

use serde_json::{Value, json};

use super::super::{Plan, RETRY_MS, Unmarked};
use super::{Nowhere, resumed, write};

#[test]
fn a_try_struck_unwritten_is_waited_out_by_no_try_after_the_strike() {
    let state = resumed("due-struck");
    // A file where the pause's folder would be takes no record.
    write(&state.join("paused"), "");
    let (plan, mut runs) = (Plan::default(), Nowhere(0));
    let far = json!({"id": "stop-all-1", "undone": null, "resume_read": true,
        "retry_at": 60 * RETRY_MS, "retry_wait": 30 * RETRY_MS});
    let mut minded = Unmarked::default();
    minded.rested(&state, &mut far.clone(), 6);
    let struck = (Unmarked::default().due(&far, 7), minded.due(&far, 7));
    let mut tried = |minded: &mut Unmarked, at: u64| {
        let one = minded.undo(&plan, &state, &mut far.clone(), "here", at, &mut runs);
        one.map(|tried| tried.recordless)
    };
    let first = tried(&mut minded, 7);
    let after = [minded.due(&far, 8), minded.due(&far, 7 + RETRY_MS)];
    let later = [tried(&mut minded, 8), tried(&mut minded, 7 + RETRY_MS)];
    let third = minded.due(&far, 8 + RETRY_MS);
    assert_eq!(
        (struck, first, after, later, third),
        (
            (false, true),
            Some(false),
            [true; 2],
            [None, Some(false)],
            true
        ),
        "a daemon that minds nothing waits for the try the record names; one that \
         minds a strike of it tries at the next look, and where that try's record \
         can't be written either, the try struck is waited out by none after it, \
         nor after a second try left unwritten in turn: only each undo's own \
         minute is; and each try is the resume's that its stop reads, the \
         strike making none of them one no resume asked"
    );
    // An undo minded over the record alone waits the try it names.
    let near = json!({"id": "stop-all-1", "undone": null, "retry_at": 5});
    let mut own = Unmarked::default();
    let _ = own.undo(&plan, &state, &mut near.clone(), "here", 7, &mut runs);
    assert_eq!(
        (own.due(&near, 4), own.due(&near, 5)),
        (false, true),
        "an undo minded where nothing was struck waits the try its record names, \
         as under a clock stepped back behind it"
    );
    let _ = std::fs::remove_dir_all(&state);
}

#[test]
fn a_note_minded_alone_waits_the_try_it_names_and_is_written_once_it_can_be() {
    let state = resumed("due-noted");
    let folder = state.join("paused");
    // A file where the pause's folder would be takes no record.
    write(&folder, "");
    // A strike that leaves beside it a try within the minute.
    let near = json!({"id": "stop-all-1", "undone": null, "resume_read": true,
        "retry_at": 6 + RETRY_MS});
    let mut struck = Unmarked::default();
    struck.rested(&state, &mut near.clone(), 6);
    // A resume read by a look that tries nothing, over a try noted.
    let waits = json!({"id": "stop-all-1", "undone": null, "retry_at": 5});
    let mut noted = Unmarked::default();
    noted.resume_noted(&state, &waits);
    assert_eq!(
        (
            [struck.due(&near, 7), struck.due(&near, 6 + RETRY_MS)],
            [noted.due(&waits, 4), noted.due(&waits, 5)]
        ),
        ([false, true], [false, true]),
        "a strike minded that left a try within the minute, and a resume noted \
         that couldn't be written, each wait the try the note names still"
    );
    // The folder takes a record again, and the stop's record goes.
    std::fs::remove_file(&folder).expect("the folder's place is freed");
    std::fs::remove_file(state.join("stops/stop-all-1.json")).expect("the stop's record goes");
    let record = folder.join("stop-all-1.json");
    let kept = || {
        let text = std::fs::read_to_string(&record).ok()?;
        serde_json::from_str::<Value>(&text).ok()
    };
    noted.resume_noted(&state, &waits);
    let written = kept();
    std::fs::remove_file(&record).expect("the record written goes");
    // The look after reads the record as it was written.
    let mut whole = waits.clone();
    whole["resume_read"] = json!(true);
    noted.resume_noted(&state, &whole);
    let after = kept();
    // And nothing is held of the record as it read before.
    noted.resume_noted(&state, &waits);
    assert_eq!(
        (written, after, kept()),
        (Some(whole), None, None),
        "a note minded alone is written by the next look that tries nothing and \
         can write, from what is minded, its stop's record read no more: the \
         look after, which reads the record as written, writes nothing, as none \
         does of a record that notes a resume already; and the note is minded \
         no longer, so what is minded doesn't grow by it, which a look handed \
         the record as it read before shows by writing nothing either"
    );
    let _ = std::fs::remove_dir_all(&state);
}

#[test]
fn a_note_over_a_strike_minded_keeps_the_strike_and_reads_the_stop_itself() {
    // The stop found standing, its pause noting a resume read and a
    // try an hour off, where the strike of them can't be written.
    let far = json!({"id": "stop-all-1", "undone": null, "resume_read": true,
        "retry_at": 60 * RETRY_MS, "retry_wait": 30 * RETRY_MS});
    let struck = |name: &str| {
        let state = resumed(name);
        write(&state.join("paused"), "");
        let mut minded = Unmarked::default();
        minded.rested(&state, &mut far.clone(), 6);
        (state, minded)
    };
    // Its record gone by the look that tries nothing.
    let (state, mut minded) = struck("struck-unread");
    std::fs::remove_file(state.join(STOP)).expect("the stop's record goes");
    minded.resume_noted(&state, &far);
    let still = minded.due(&far, 7);
    let (plan, mut runs) = (Plan::default(), Nowhere(0));
    let tried = minded.undo(&plan, &state, &mut far.clone(), "here", 7, &mut runs);
    let unread = tried.map(|tried| tried.recordless);
    let _ = std::fs::remove_dir_all(&state);
    // Resumed by that look, the folder taking a record again.
    let (state, mut minded) = struck("struck-noted");
    std::fs::remove_file(state.join("paused")).expect("the folder's place is freed");
    minded.resume_noted(&state, &far);
    let kept = std::fs::read_to_string(state.join("paused/stop-all-1.json"));
    let kept = kept
        .ok()
        .and_then(|kept| serde_json::from_str::<Value>(&kept).ok());
    let _ = std::fs::remove_dir_all(&state);
    let noted = json!({"id": "stop-all-1", "undone": null, "resume_read": true,
        "retry_at": null, "retry_wait": null});
    assert_eq!(
        (still, unread, kept),
        (true, Some(true), Some(noted)),
        "a look that tries nothing reads the stop itself over a strike minded, \
         not the note that strike left on disk: its record gone, nothing is \
         noted and the strike stands, so the undo is due at the next look and \
         says no resume was read; resumed, the note is written over the strike, \
         which it keeps, so the record kept names no try an hour off for a \
         daemon after to wait out"
    );
}

/// Where a case's stop is kept, under its state folder.
const STOP: &str = "stops/stop-all-1.json";

/// The record of what the stop of a case paused, as each look reads it.
fn pause() -> Value {
    json!({"id": "stop-all-1", "undone": null})
}

/// What a case does between two tries: with the daemon's minding,
/// the state folder, and the stop's record as it read, resumed.
type Between = fn(&mut Unmarked, &Path, &str);

/// Whether the whole undo of a stop whose record is gone, its mark
/// unwritten, and the try a minute on that only writes, are each one
/// no resume asked, with `between` done between the two.
fn unasked(name: &str, between: Between) -> (Option<bool>, Option<bool>) {
    let state = resumed(name);
    let stop = state.join(STOP);
    let kept = std::fs::read_to_string(&stop).expect("the stop, resumed");
    std::fs::remove_file(&stop).expect("the stop's record goes");
    write(&state.join("paused"), "");
    let (plan, mut runs) = (Plan::default(), Nowhere(0));
    let mut minded = Unmarked::default();
    let mut tried = |minded: &mut Unmarked, at: u64| {
        let one = minded.undo(&plan, &state, &mut pause(), "here", at, &mut runs);
        one.map(|tried| tried.recordless)
    };
    let whole = tried(&mut minded, 6);
    between(&mut minded, &state, &kept);
    let writing = tried(&mut minded, 6 + RETRY_MS);
    let _ = std::fs::remove_dir_all(&state);
    (whole, writing)
}

#[test]
fn an_undo_whole_and_unasked_is_a_resumes_writing_only_once_a_resume_was_read() {
    let rows: [(&str, Between, bool); 5] = [
        ("never", |_, _, _| (), true),
        (
            "barred",
            |_, state, _| std::fs::create_dir(state.join(STOP)).expect("a folder in its place"),
            true,
        ),
        (
            "standing",
            |_, state, _| write(&state.join(STOP), r#"{"id": "stop-all-1"}"#),
            true,
        ),
        (
            "held",
            |minded, state, kept| {
                write(&state.join(STOP), kept);
                minded.resume_noted(state, &pause());
                std::fs::remove_file(state.join(STOP)).expect("the stop's record goes again");
            },
            false,
        ),
        (
            "waited",
            |minded, state, kept| {
                write(&state.join(STOP), kept);
                let (plan, mut runs) = (Plan::default(), Nowhere(0));
                let tried = minded.undo(&plan, state, &mut pause(), "here", 7, &mut runs);
                assert!(
                    tried.is_none(),
                    "a look within the undo's minute tries nothing"
                );
                std::fs::remove_file(state.join(STOP)).expect("the stop's record goes again");
            },
            false,
        ),
    ];
    for (name, between, still) in rows {
        assert_eq!(
            unasked(&format!("writing-{name}"), between),
            (Some(true), Some(still)),
            "{name}: an undo no resume asked, whole and unmarked, is said so again by \
             the try that only writes until a resume of its stop is read: not by one \
             that finds nothing under the stop's name, what can't be read there, or \
             the stop standing; a look between that tried nothing, another stop \
             holding it back or the undo's minute waiting, and read the stop \
             resumed put a note in what is minded, which makes that try the \
             resume's though the record is gone again"
        );
    }
}
