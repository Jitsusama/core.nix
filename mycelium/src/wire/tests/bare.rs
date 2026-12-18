//! What a bare start says on the wire. Every start is written over
//! one, so no writer weighs a word it leaves to it: these hold each
//! of those words to saying nothing.

use serde_json::json;

use crate::placement::Work;
use crate::wire::Start;

/// Work that asks nothing of where it is placed.
fn anywhere() -> Work {
    Work {
        needs: Vec::new(),
        prefers: Vec::new(),
        tolerates: Vec::new(),
        may_wait: false,
        lasts: None,
        fence: None,
    }
}

// KP0L6A's term (f8cfedd9): with every start written over a bare
// one, a word whose unsaid value moved would move in every
// start at once and no writer would be made to look. A bare start
// writes its work and its command and no other key, so each word
// left to it is one the wire leaves out; `strict` is the word where
// a default that moved would loosen a fence.
#[test]
fn a_bare_start_writes_its_work_and_its_command_and_no_other_word() {
    let bare = Start::bare(anywhere(), vec!["pi".to_owned()]);
    let written = serde_json::to_value(&bare).expect("a start writes");
    assert_eq!(
        written,
        json!({
            "work": {"needs": [], "prefers": [], "tolerates": [], "may_wait": false},
            "command": ["pi"],
        }),
        "a bare start says where it may run and what it runs, and nothing more"
    );
    assert!(
        !bare.strict,
        "a bare start is not strict of itself: who writes over it says so"
    );
}

// The other way round: a line that says only its work and its
// command reads as the bare start of them, so what a node from
// before a word sends is what a writer here gets by leaving the word
// to `bare`.
#[test]
fn a_line_that_says_only_work_and_command_reads_as_the_bare_start_of_them() {
    let read: Start = serde_json::from_str(r#"{"work":{},"command":["pi"]}"#)
        .expect("a start that says no more reads");
    assert_eq!(
        read,
        Start::bare(anywhere(), vec!["pi".to_owned()]),
        "each word a line leaves out reads as a bare start says it"
    );
}
