//! What a typed resume reads and says of what a stop paused here that
//! couldn't be read: nothing undoes it, so it is named and counted as
//! left.

use std::fs;

use super::super::{Beside, Typed, after, line, unfound_under};
use super::{state, took, typed};

#[test]
fn what_a_stop_paused_that_gives_no_record_is_named_first_by_its_path_with_why() {
    let state = state("unpaused");
    let paused = state.join("paused");
    fs::create_dir_all(paused.join("d.json")).expect("a folder in a record's place");
    for (file, text) in [
        ("a.json", r#"{"id":"stop-all-1","undone":true}"#),
        ("b.json", r#"{"id":"stop-all-2","froze":["#),
        ("c.json", r#"{"froze":["work-1-2.scope"]}"#),
        // One being written, and what is no record by its name.
        ("e.new", r#"{"id":"#),
        ("notes", "kept by hand"),
    ] {
        fs::write(paused.join(file), text).expect("what is kept there is written");
    }
    let named = |file: &str, why: &str| format!("{}: {why}", paused.join(file).display());
    let read = || after(&state).1.unpaused.unwrap_or_default();
    assert!(
        read().starts_with(&named("b.json", "it holds no record: ")),
        "a record torn short is the first by name that gives none: {:?}",
        read()
    );
    fs::remove_file(paused.join("b.json")).expect("the torn one is taken away");
    assert_eq!(
        read(),
        named("c.json", "it names no stop"),
        "then one that reads whole and names no stop, which no undo could be \
         weighed against"
    );
    fs::remove_file(paused.join("c.json")).expect("the nameless one is taken away");
    assert_eq!(
        read(),
        named("d.json", "Is a directory (os error 21)"),
        "then one the machine couldn't read"
    );
    fs::remove_dir(paused.join("d.json")).expect("the folder is taken away");
    assert_eq!(
        after(&state),
        (None, Beside::default()),
        "with each record of a pause read, none is named, whatever else is kept \
         in that folder"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_resume_that_found_no_stop_says_first_what_a_stop_paused_here_that_couldnt_be_read() {
    let state = state("unpaused-unfound");
    let kept = || "the resume is kept".to_owned();
    assert_eq!(
        [
            unfound_under(&state, None, kept()),
            unfound_under(&state, Some("a.json: torn"), kept())
        ],
        [
            "the resume is kept",
            "a stop that couldn't be read here may stand (a.json: torn); the resume is kept"
        ],
        "with each pause read it says what it ever did"
    );
    let paused = state.join("paused");
    fs::create_dir_all(&paused).expect("the pauses' folder");
    fs::write(paused.join("stop-all-1.json"), "{}").expect("a record naming no stop");
    let left = format!(
        "what a stop paused here couldn't be read ({}: it names no stop), so what it \
         froze, stopped or refused here may stay so until it reads",
        paused.join("stop-all-1.json").display()
    );
    assert_eq!(
        [
            unfound_under(&state, None, kept()),
            unfound_under(&state, Some("a.json: torn"), kept())
        ],
        [
            format!("{left}; the resume is kept"),
            format!(
                "{left}; a stop that couldn't be read here may stand (a.json: torn); the \
                 resume is kept"
            )
        ],
        "a resume that ended and undid nothing, as one typed once its stop was \
         resumed some other way, names the pause nothing undoes ahead of the rest"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_resume_beside_a_pause_that_couldnt_be_read_says_what_may_stay_and_who_carries_on() {
    let ids = ["stop-all-1".to_owned()];
    let whole = [took("here", &[])];
    let unpaused = Beside {
        unpaused: Some("/state/paused/stop\nall-2.json: it names no stop".to_owned()),
        ..Beside::default()
    };
    let said = line(&Typed {
        beside: &unpaused,
        ..typed(&ids, &whole, &[])
    });
    assert_eq!(
        said,
        "resumed stop-all-1; resuming every session on here; what a stop paused here \
         couldn't be read (/state/paused/stop all-2.json: it names no stop), so what \
         it froze, stopped or refused here may stay so until it reads; other agents \
         carry on within a minute\n",
        "the record is named on the one line with why, and only the agents nothing \
         was left of are said to carry on"
    );
    let stood = line(&Typed {
        beside: &unpaused,
        stands: Some("stop-all-3"),
        ..typed(&ids, &whole, &[])
    });
    assert!(
        stood.contains("; what a stop paused here couldn't be read (/state/paused/stop ")
            && stood.ends_with(
                "; stop-all-3 still stands, so agents stay stopped at least until it is \
                 resumed too\n"
            ),
        "it is named under a stop that stands too, whose close is kept: {stood:?}"
    );
}
