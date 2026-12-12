//! Cells that no word picks alone: two sessions each named as the
//! other's id ends, and cells named alike but for their case, which a
//! session that says its own address can make of any other. What is
//! said of them names each, says that no word picks one, and says who
//! is told.

use super::*;

// Two sessions each named as the other's id ends: every word either
// goes by is the other's too. No call asks for one, so the refusal
// says so and who is told, never the person by default.
#[test]
fn where_no_word_picks_any_of_several_no_call_is_named_and_who_is_told_is() {
    let mycelium = harbour_with(vec![
        ending_in("AAAA0001", 5, "bbbb0002"),
        ending_in("BBBB0002", 6, "aaaa0001"),
    ]);

    // Each is said in the order it was found: by its name, then by
    // the end of its id.
    for (asked, either) in [
        ("AAAA0001", "AAAA0001 or BBBB0002"),
        ("bbbb0002", "BBBB0002 or AAAA0001"),
    ] {
        assert_eq!(
            named(&mycelium, asked),
            Err(format!(
                "{asked} could be {either}, and no word picks one of them alone. It isn't the \
                 person's to mend: a session that meets this tells its orchestrator, as a \
                 finding"
            )),
            "a word that asks for neither alone is said to"
        );
    }
}
