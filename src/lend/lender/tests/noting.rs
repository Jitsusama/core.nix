//! The reasons a lender notes of the machines it hands nothing: what
//! ends one noted twice in the same words.

use super::*;

// The lender's words promise a reason noted again in the same words
// is ended by what was said of it last, and no test noted one reason
// twice with two marks: kept as first noted, a look would end a
// reason said since to be one no look sees, or leave one it ends.
#[test]
fn a_reason_noted_again_in_the_same_words_is_ended_by_what_was_said_last() {
    let lender = Lender::handed(false, false);
    let why = "a reason said twice";
    assert!(lender.notes_anew("tern", why, EndedBy::AKeyHad));
    assert!(!lender.notes_anew("tern", why, EndedBy::ALook));
    lender.notes_none_a_look_sees("tern");
    assert!(
        lender.notes_anew("tern", why, EndedBy::ALook),
        "said last as one a look ends, a look forgot it"
    );
    assert!(!lender.notes_anew("tern", why, EndedBy::AKeyHad));
    lender.notes_none_a_look_sees("tern");
    assert!(
        !lender.notes_anew("tern", why, EndedBy::AKeyHad),
        "said last as one a key had ends, a look left it"
    );
}
