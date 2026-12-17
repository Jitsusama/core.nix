//! Whether a session on another machine reads a hypha as it would
//! where it is held: the ask and its answer, each as the socket
//! writes it and reads it back.

use serde_json::json;

use crate::wire::{ReadsAs, ReadsAsHere, Request};

// A node from before this ask reads the line by its keys, and one
// after it may read more: the session is a key only where one is
// said, and the line read back is the ask it was written from.
#[test]
fn the_ask_is_written_with_a_session_only_where_one_is_said() {
    let of = |session: Option<&str>| {
        Request::ReadsAsHere(ReadsAsHere {
            machine: "tern".to_owned(),
            held: "7e60a735".to_owned(),
            session: session.map(str::to_owned),
        })
    };
    let bare = json!({"ReadsAsHere": {"machine": "tern", "held": "7e60a735"}});
    let mut with = bare.clone();
    with["ReadsAsHere"]["session"] = json!("s-oar1");

    for (asked, line) in [(of(None), bare), (of(Some("s-oar1")), with)] {
        let written = serde_json::to_value(&asked).expect("an ask is JSON");
        assert_eq!(written, line, "the line as it is written");
        let read = serde_json::from_value::<Request>(line).expect("the line reads back");
        assert_eq!(read, asked, "and the ask it reads back as");
    }
}

// A conversation a pi host runs is in no hold, so its node says the
// session alone: the line bears no hold at all, and is the ask it
// reads back as.
#[test]
fn the_ask_of_a_session_in_no_hold_is_written_with_no_hold() {
    let asked = Request::ReadsAsHere(ReadsAsHere {
        machine: "tern".to_owned(),
        held: String::new(),
        session: Some("s-oar1".to_owned()),
    });
    let line = json!({"ReadsAsHere": {"machine": "tern", "session": "s-oar1"}});

    let written = serde_json::to_value(&asked).expect("an ask is JSON");
    let read = serde_json::from_value::<Request>(line.clone()).map_err(|error| error.to_string());

    assert_eq!(written, line, "the line as it is written");
    assert_eq!(read, Ok(asked), "and the ask it reads back as");
}

// A word the reader can't weigh may be what the asker rests on,
// so the ask is refused whole, and the refusal names the word.
#[test]
fn an_ask_that_says_a_word_not_known_here_is_refused_naming_it() {
    let asked = json!({"machine": "tern", "held": "7e60a735", "below": "2c456223"});

    let read = serde_json::from_value::<ReadsAsHere>(asked).map_err(|error| error.to_string());

    let Err(refused) = read else {
        panic!("wanted the ask refused for a word this reader does not know")
    };
    assert!(
        refused.contains("`below`"),
        "wanted the refusal to name the word, `below`: {refused}"
    );
}

// What refuses travels as words the link says letter for letter,
// so the answer's line is held too.
#[test]
fn the_answer_is_written_as_yes_or_as_no_with_its_reason() {
    let no = ReadsAs::No("that hold was started strict".to_owned());

    let yes = serde_json::to_value(ReadsAs::Yes).expect("an answer is JSON");
    let refused = serde_json::to_value(&no).expect("an answer is JSON");

    assert_eq!(yes, json!("Yes"), "a yes is the word alone");
    assert_eq!(
        refused,
        json!({"No": "that hold was started strict"}),
        "a no carries its reason as it stands"
    );
}
