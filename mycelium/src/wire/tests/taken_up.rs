//! The hyphae a node took up from workers, as the socket reads the
//! ask and the answer and writes each back. Each is said here as the
//! JSON on the socket, so these cases read the socket's words and no
//! type of this build's: what reads the answer is a program that
//! draws a list of hyphae, in another language.

use serde_json::{Value, json};

use crate::wire::{Request, Response};

/// A hypha a worker began, as a node says it.
const TERNS: &str = "QEST-20261216-TERNS4";

/// What a node answers of one hypha tern began: with its ledger's
/// last move and the session that names it where `whole`, and with
/// neither where not.
fn answered(whole: bool) -> Value {
    let mut taken = json!({"began_on": "tern", "taken_up": "2026-12-16T18:55:00Z"});
    if whole {
        taken["last_write"] = json!("2026-12-16T19:30:00Z");
        taken["named_by"] = json!(["7WRKR1"]);
    }
    json!({"TakenUp": {"made": "2026-12-16T21:00:00Z", "quests": {TERNS: taken}}})
}

/// `said` as this build reads an answer and writes it back.
fn written_back(said: Value) -> Result<Value, String> {
    let read = serde_json::from_value::<Response>(said).map_err(|error| error.to_string());
    read.map(|read| serde_json::to_value(&read).expect("the answer writes"))
}

#[test]
fn the_ask_and_its_answer_are_read_as_said_and_written_back_the_same() {
    let asked = json!({"TakenUp": {}});
    let read = serde_json::from_value::<Request>(asked.clone()).map_err(|error| error.to_string());
    let written = read.map(|read| serde_json::to_value(&read).expect("the ask writes"));
    assert_eq!(
        written,
        Ok(asked),
        "the ask isn't read and written as asked"
    );
    assert_eq!(
        written_back(answered(true)),
        Ok(answered(true)),
        "the answer isn't read and written as said"
    );
}

// A later node may say more of the answer and of each hypha: a word
// this build knows none of is passed over, never a reason to read
// nothing.
#[test]
fn a_word_a_later_node_says_beside_is_passed_over() {
    let mut more = answered(true);
    more["TakenUp"]["sum"] = json!(1);
    more["TakenUp"]["quests"][TERNS]["ended"] = json!(true);
    assert_eq!(
        written_back(more),
        Ok(answered(true)),
        "an answer that says a word more isn't read as the words this build knows"
    );
}

// A node that says less of a hypha than this build writes is still
// read: a hypha with no word of who names it is named by nobody, and
// one with no word of its ledger has none. What this build writes of
// such a hypha keeps both keys, so a reader of the line finds each
// key of each hypha whatever the node knew.
#[test]
fn a_hypha_said_with_neither_its_ledger_nor_who_names_it_reads_as_having_none() {
    let mut kept = answered(false);
    kept["TakenUp"]["quests"][TERNS]["last_write"] = Value::Null;
    kept["TakenUp"]["quests"][TERNS]["named_by"] = json!([]);
    assert_eq!(
        written_back(answered(false)),
        Ok(kept),
        "a hypha said with no ledger and no session isn't read as having none"
    );
}
