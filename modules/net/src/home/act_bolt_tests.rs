//! The tests of who may draw a lock's bolt on the socket: the person's
//! own program alone, while anyone may throw it.

use super::*;
use who_asked::{Caller, Refused};

/// A bolt asked to stand `to`.
fn bolt(to: &str) -> Value {
    json!({"ask": ASK, "do": "set", "device": "mac:02:00:00:00:00:0a", "control": "bolt", "to": to})
}

/// An asker a session's command started, as the ostioles' reading tells.
fn a_sessions() -> Asker {
    Asker {
        caller: Some(Caller {
            process: 4_000_000,
            program: None,
        }),
        refused: Some(Refused::ASessionS {
            asked: 4_000_000,
            mark: "PI_BASH_CALL",
            carrier: 4_000_000,
        }),
    }
}

/// The person's own program, as the launcher is.
fn the_persons() -> Asker {
    Asker {
        caller: Some(Caller {
            process: 4_000_001,
            program: None,
        }),
        refused: None,
    }
}

#[test]
fn an_unlock_a_sessions_command_asks_is_refused_as_not_the_persons() {
    let (code, said) =
        unasked_unlock(&bolt("unlocked"), &a_sessions()).expect("a session's unlock is refused");
    assert_eq!(
        code,
        who_asked::NOT_THE_PERSONS,
        "refused by the reading's code"
    );
    assert!(said.contains("opens the door"), "saying why: {said}");
}

#[test]
fn an_unlock_no_process_is_named_for_is_refused() {
    let unnamed = Asker {
        caller: None,
        refused: Some(Refused::Unnamed),
    };
    assert!(
        unasked_unlock(&bolt("unlocked"), &unnamed).is_some(),
        "an asker the kernel names nobody for is refused"
    );
}

#[test]
fn the_persons_own_unlock_and_anyones_lock_go_on_to_the_act() {
    assert_eq!(
        unasked_unlock(&bolt("unlocked"), &the_persons()),
        None,
        "the launcher's unlock goes on"
    );
    assert_eq!(
        unasked_unlock(&bolt("locked"), &a_sessions()),
        None,
        "a session may still lock the door"
    );
}
