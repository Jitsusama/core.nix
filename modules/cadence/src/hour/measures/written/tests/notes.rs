//! The cases of who the mesh's notes say wrote a change, which a slow
//! change falls to where its merge's trailer names no writer.

use super::*;

#[test]
fn a_writer_is_who_a_lander_says_or_who_merged_it_unless_that_one_merges_for_others() {
    let gated = mesh("GATE01", "core.nix#11", None, true);
    let said = mesh("GATE01", "core.nix#12", Some("none"), false);
    let whose = "WRITER2 landed core.nix#12. For the person: none.";
    let own = mesh("WRITER3", "core.nix#13", None, true);
    let ahead = "WRITER4 landed core.nix#14. For the person: A page.";
    let notes = [
        note(0, "GATE01", &gated),
        note(1, "GATE01", &said),
        note(2, "GATE01", whose),
        note(3, "WRITER3", &own),
        note(4, "WRITER4", ahead),
    ];
    assert_eq!(
        to_see::writers::written(notes, i64::MIN).by,
        wrote(&[
            ("core.nix#12", "WRITER2"),
            ("core.nix#13", "WRITER3"),
            ("core.nix#14", "WRITER4"),
        ]),
        "a gate was said to have written a change it named no writer of, or a writer \
         its gate said, one that merged its own, or one that landed by its own words \
         wasn't"
    );
    let unsaid = [notes[0], notes[1], notes[3]];
    assert_eq!(
        to_see::writers::written(unsaid, i64::MIN).by,
        wrote(&[
            ("core.nix#11", "GATE01"),
            ("core.nix#12", "GATE01"),
            ("core.nix#13", "WRITER3"),
        ]),
        "a session that never said a change it merged was another's wasn't taken to \
         have written what the mesh says it merged"
    );
    assert_eq!(
        to_see::writers::written(notes, TEN + 3 * MINUTE).by,
        wrote(&[("core.nix#13", "WRITER3"), ("core.nix#14", "WRITER4")]),
        "a change landed before the span was said a writer of"
    );
}

// A gate that says, in its own name, what a merge of its gave him
// says no writer by it: the line is the remedy for a landing left
// unsaid, and named the gate the writer of a change it never wrote
// (round 000522, F1, F7, F14, F20).
#[test]
fn a_gate_that_names_itself_of_a_change_it_merged_says_no_writer() {
    let wide = mesh("GATE01", "core.nix#11", None, true);
    let slow = mesh("GATE01", "core.nix#12", None, true);
    let whose = "WRITER2 landed core.nix#12. For the person: none.";
    let its_own = "GATE01 landed core.nix#11. For the person: none.";
    let notes = [
        note(0, "GATE01", &wide),
        note(1, "GATE01", &slow),
        note(2, "GATE01", whose),
        note(3, "GATE01", its_own),
    ];
    assert_eq!(
        to_see::writers::written(notes, i64::MIN).by,
        wrote(&[("core.nix#12", "WRITER2")]),
        "a gate that said what its own merge gave him was taken to have written it"
    );
    // A session that merges only its own is its writer by the same
    // line, as it is with no line at all.
    let own = mesh("WRITER3", "core.nix#13", None, true);
    let said = "WRITER3 landed core.nix#13. For the person: A page.";
    let later = mesh("WRITER3", "core.nix#15", None, false);
    let notes = [
        note(0, "WRITER3", &own),
        note(1, "WRITER3", said),
        note(2, "WRITER3", &later),
    ];
    assert_eq!(
        to_see::writers::written(notes, i64::MIN).by,
        wrote(&[("core.nix#13", "WRITER3"), ("core.nix#15", "WRITER3")]),
        "a session that named itself of its own merge was taken to merge for others"
    );
}

// A session merges for others by its own word alone: a note another
// session sent ahead of the merge named the writer, and made the
// merger a gate for every change it merged itself in the days read
// (round 000522, F2, F15).
#[test]
fn a_merger_is_a_gate_only_by_its_own_word_of_anothers_change() {
    let ahead = "WRITER1 landed core.nix#11. For the person: A page.";
    let wide = mesh("MERGER1", "core.nix#11", None, true);
    let slow = mesh("MERGER1", "core.nix#12", None, true);
    let notes = [
        note(0, "WRITER1", ahead),
        note(1, "MERGER1", &wide),
        note(2, "MERGER1", &slow),
    ];
    assert_eq!(
        to_see::writers::written(notes, i64::MIN).by,
        wrote(&[("core.nix#11", "WRITER1"), ("core.nix#12", "MERGER1")]),
        "a writer's own word ahead of a merge made its merger one that merges for \
         others, and left what it merged itself with no writer"
    );
}

// A note signed as the mesh's, of a change already merged, joins no
// one to those who landed it: by one, any session could then say in
// a second note whose the change was, and be believed (round
// 000522, F16).
#[test]
fn a_second_note_signed_as_the_meshs_lets_no_session_name_a_writer() {
    let merged = mesh("WRITER1", "core.nix#11", None, true);
    let signed = mesh("STRANGE1", "core.nix#11", None, false);
    let named = "VICTIM1 landed core.nix#11. For the person: none.";
    let notes = [
        note(0, "WRITER1", &merged),
        note(1, "STRANGE1", &signed),
        note(2, "STRANGE1", named),
    ];
    assert_eq!(
        to_see::writers::written(notes, i64::MIN).by,
        wrote(&[("core.nix#11", "WRITER1")]),
        "a session that signed a second note as the mesh's named a change's writer"
    );
}

// A gate is one by any word of it in the notes read, not only by
// one inside the span asked of: its word of another's change the
// day before still leaves a bare merge of today's with no writer.
#[test]
fn a_gates_word_before_the_span_still_makes_it_a_gate_inside_it() {
    let before = mesh("GATE01", "core.nix#11", None, true);
    let whose = "WRITER1 landed core.nix#11. For the person: none.";
    let bare = mesh("GATE01", "core.nix#12", None, true);
    let notes = [
        note(0, "GATE01", &before),
        note(1, "GATE01", whose),
        note(30, "GATE01", &bare),
    ];
    assert_eq!(
        to_see::writers::written(notes, TEN + 10 * MINUTE).by,
        wrote(&[]),
        "a gate's word before the span didn't keep it a gate inside the span"
    );
}

// The journal names the sessions taken to merge for others and how
// many changes that leaves with no writer, where a stray word made
// a writer a gate for the days read and nothing said so (round
// 000522, F22); it says nothing where there's no gate.
#[test]
fn the_journal_names_the_gates_and_counts_the_changes_left_with_no_writer() {
    let wide = mesh("GATE01", "core.nix#11", None, true);
    let slow = mesh("GATE01", "core.nix#12", None, true);
    let third = mesh("GATE01", "core.nix#13", None, true);
    let whose = "WRITER2 landed core.nix#12. For the person: none.";
    let own = mesh("WRITER3", "core.nix#14", None, true);
    let notes = [
        note(0, "GATE01", &wide),
        note(1, "GATE01", &slow),
        note(2, "GATE01", whose),
        note(3, "GATE01", &third),
        note(4, "WRITER3", &own),
    ];
    let written = to_see::writers::written(notes, i64::MIN);
    assert_eq!(
        (written.gates.as_slice(), written.unsaid),
        (["GATE01".to_owned()].as_slice(), 2),
        "a gate wasn't named once, or the changes it merged and said no writer of \
         weren't counted"
    );
    assert_eq!(
        written.journal().as_deref(),
        Some(
            "cadence: taken to merge for others, by their own word of a change they \
             merged: GATE01; changes they merged that nothing says the writer of, left \
             to their folders' owners: 2"
        ),
        "the journal didn't name the gate and count what it left with no writer"
    );
    assert_eq!(
        to_see::writers::written([notes[4]], i64::MIN).journal(),
        None,
        "the journal spoke of gates where no session merges for others"
    );
}
