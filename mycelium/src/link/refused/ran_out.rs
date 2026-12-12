//! What a way in's error output is read as where it says the account
//! this machine logs in by has run out on the far machine.

use super::*;

/// What `lines`, a way in's error output, are read as, as a log
/// would print it.
async fn read(lines: &str) -> String {
    let said = turned_away(lines.as_bytes(), "link to wren".to_owned()).await;
    format!("{said:?}")
}

// SSH passes on the far machine's own line, whole, then says who
// closed. It is neither a key refused, which is dialled no more, nor
// a machine only out of reach, which is dialled every ten minutes.
#[tokio::test]
async fn an_account_run_out_is_read_as_that_and_as_no_refusal() {
    let ran_out = "Your account has expired; please contact your system administrator.";
    let closed = "Connection closed by UNKNOWN port 65535";
    assert_eq!(
        read(&format!("{ran_out}\n{closed}\n")).await,
        format!("Some(RanOut({ran_out:?}))"),
        "the line that says so is kept"
    );
    assert_eq!(
        read(&format!("wren says: {ran_out}\n{closed}\n")).await,
        "None",
        "a line that only quotes it says nothing"
    );
    let denied = "tern@wren: Permission denied (publickey).";
    assert_eq!(
        read(&format!("{ran_out}\n{denied}\n")).await,
        format!("Some(TurnedAway({denied:?}))"),
        "a refusal beside it wins, as the one a person must act on"
    );
    let stopped = "mycelium-stopped: wren is TERMINATED";
    assert_eq!(
        read(&format!("{ran_out}\n{stopped}\n")).await,
        format!("Some(Stopped({stopped:?}))"),
        "and so does its provider's word that it is stopped"
    );
}

// Council 000020 (F3): a hold is said by the far end's own program,
// so where one is said the login went through, and a line beside it
// that says the account ran out is no word of the login's. Read as
// run out, the hold went unkept and its machine read as out of reach.
#[tokio::test]
async fn a_hold_beside_words_of_an_account_run_out_is_read_as_the_hold() {
    let ran_out = "Your account has expired; please contact your system administrator.";
    let held = "mycelium: wren holds skiff off until 2026-12-09T09:00:00Z (mycelium hold-off)";
    assert_eq!(
        read(&format!("{ran_out}\n{held}\n")).await,
        format!("Some(HeldOff({held:?}))"),
        "the hold wins, said after it"
    );
    assert_eq!(
        read(&format!("{held}\n{ran_out}\n")).await,
        format!("Some(HeldOff({held:?}))"),
        "and said before it"
    );
}

// A machine its provider says is gone can't be started again,
// whatever its last login said.
#[tokio::test]
async fn a_machine_gone_beside_words_of_an_account_run_out_is_read_as_gone() {
    let ran_out = "Your account has expired; please contact your system administrator.";
    let gone = "mycelium-gone: wren no longer exists";
    assert_eq!(
        read(&format!("{ran_out}\n{gone}\n")).await,
        format!("Some(Gone({gone:?}))"),
        "its provider's word that it is gone wins"
    );
}
