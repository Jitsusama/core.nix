//! A machine's own id: said by a run's script, and kept in the run's
//! note beside its log's hash, for a pass made again here
//! (`elsewhere/again.rs`).

use super::*;

/// The note of the one run `said` and `PASSED` bring back, and whether
/// its pass was counted.
fn note_of(scratch: &str, said: &str) -> (bool, String) {
    let state = Scratch::named(scratch);
    let plan = plan_under(&state, 24);
    let back = Some((said, "4 passed\n", PASSED));
    let (sent, _) = sent_in(&state, &plan, &Counts::new(), back);
    let note = fs::read_to_string(note(&state.root, COMMIT, CHECK)).expect("the run's note");
    (sent == Sent::Passed, note)
}

#[test]
fn the_script_says_the_id_the_machine_keeps() {
    let state = Scratch::named("elsewhere-id-said");
    let plan = plan_under(&state, 24);
    let script = script(&plan, Some("one"), &asked()).expect("a script");
    let (_, said, _) = run_of(&state, &script, DRV, 0);
    assert!(
        said.contains("id id-of-one\n"),
        "the script didn't say the id /etc/machine-id keeps: {said}"
    );
}

#[test]
fn a_pass_that_comes_back_keeps_its_log_and_its_machines_id() {
    let (counted, note) = note_of("elsewhere-id-kept", &said_with(None));
    assert!(
        counted && note.ends_with(&format!("log {HASH}\nid id-of-one\nmachine machine-one\n")),
        "the note doesn't end in the log's hash, the machine's id and its name: {note}"
    );
}

#[test]
fn a_machines_id_that_isnt_one_plain_word_is_kept_as_none() {
    let (counted, note) = note_of("elsewhere-id-none", &said_with(Some(("id", "two words"))));
    assert!(
        counted && note.contains("\nid -\n"),
        "an id of two words wasn't kept as none, or its pass wasn't counted: {note}"
    );
}
