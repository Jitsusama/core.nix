//! The tests of who may draw a lock's bolt on the socket: the person's
//! own program alone, beside the daemon rather than in a fence, while
//! anyone may throw it.

use std::path::Path;

use super::*;
use crate::home::fence::tests::fenced_processes;
use who_asked::{Caller, PROCESSES, Refused};

/// The kernel's own process folder, in which this test stands beside
/// itself.
fn kernels() -> &'static Path {
    Path::new(PROCESSES)
}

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

/// The person's own program, as the launcher is: this test's own
/// process, which stands where it does.
fn the_persons() -> Asker {
    Asker {
        caller: Some(Caller {
            process: std::process::id(),
            program: None,
        }),
        refused: None,
    }
}

#[test]
fn an_unlock_a_sessions_command_asks_is_refused_as_not_the_persons() {
    let (code, said) = unasked_unlock(&bolt("unlocked"), &a_sessions(), kernels())
        .expect("a session's unlock is refused");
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
        unasked_unlock(&bolt("unlocked"), &unnamed, kernels()).is_some(),
        "an asker the kernel names nobody for is refused"
    );
}

#[test]
fn the_persons_own_unlock_and_anyones_lock_go_on_to_the_act() {
    assert_eq!(
        unasked_unlock(&bolt("unlocked"), &the_persons(), kernels()),
        None,
        "the launcher's unlock goes on"
    );
    assert_eq!(
        unasked_unlock(&bolt("locked"), &a_sessions(), kernels()),
        None,
        "a session may still lock the door"
    );
}

#[test]
fn an_unlock_from_inside_a_fence_is_refused_though_it_carries_no_sessions_name() {
    let at = fenced_processes("unlock", "mnt:[1]", &[(7, "mnt:[1]"), (8, "mnt:[2]")]);
    let unnamed_by = |process| Asker {
        caller: Some(Caller {
            process,
            program: None,
        }),
        refused: None,
    };
    let (code, _) = unasked_unlock(&bolt("unlocked"), &unnamed_by(8), &at)
        .expect("an unlock from another mount namespace is refused");
    assert_eq!(
        code,
        who_asked::NOT_THE_PERSONS,
        "refused as not the person's"
    );
    assert_eq!(
        unasked_unlock(&bolt("unlocked"), &unnamed_by(7), &at),
        None,
        "an unlock from beside the daemon goes on"
    );
    assert_eq!(
        unasked_unlock(&bolt("locked"), &unnamed_by(8), &at),
        None,
        "a fenced asker may still lock the door"
    );
    std::fs::remove_dir_all(&at).ok();
}
