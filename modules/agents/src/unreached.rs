//! The person's answer to an ask whose session the node can't tell
//! now: kept and owed, never handed back to him as a refusal.
//!
//! An answer to a session that is heard is steered at it through the
//! node (wants.rs's `answer_by`). Where the node refuses to hand the
//! steer on, its session can't be told at this instant: its machine
//! is out of reach, no session goes by its address, or it runs on two
//! machines while it moves (mycelium's `steered_to`). None of that is
//! wrong with the answer, and the press may have landed in the seconds
//! before the daemon heard the node's word that the machine went. So
//! the daemon keeps it as it keeps one to a session nothing hears
//! (wants/kept.rs): it answers `kept`, the ask leaves what is served,
//! and the keep hands the answer to the node again until the node
//! takes it.
//!
//! What the daemon itself refuses an answer for (wants.rs's
//! `answer_of`, and what the answer bids, wants/bid.rs) says what is
//! wrong with the answer and stays a refusal; so does a steer the node
//! couldn't read, under the interface's code for one, and an answer
//! the node never answered, which may have gone. On the launcher's
//! road the node's own socket gives a refusal no code (acts.rs's
//! `pressed`), so there every refusal of an answer is taken as one
//! for reach: the daemon makes the steer itself, and what the node
//! said of it is kept in the journal's line.
//!
//! Each answer that didn't go says a line in the journal, so what he
//! was refused is counted from the daemon and not from a shell's
//! reports.

use std::sync::mpsc;

use serde_json::{Value, json};

use crate::address::asked_by;
use crate::by_page;
use crate::sources::Heard;
use crate::wants::Wants;

/// The code a steer the node understood and wouldn't hand on is
/// refused under, by the node's interface and by the daemon speaking
/// for the node's own socket.
const REFUSED: &str = "refused";

/// Why the node wouldn't hand on the answer `answered` is the
/// daemon's answer to; none where the node took it, was never asked,
/// never answered, or refused it under another code.
#[must_use]
pub fn why(answered: &Value) -> Option<&str> {
    let error = answered.get("error")?;
    (error["code"] == REFUSED).then(|| error["message"].as_str().unwrap_or(""))
}

/// The journal's line of the answer `asked` that didn't go, as
/// `answered` says it didn't: whom it was to, by an address of an
/// address's shape alone, the code it was refused under and why. None
/// of one that went. It says nothing of what he answered.
#[must_use]
pub fn line(asked: &Value, answered: &Value) -> Option<String> {
    let error = answered.get("error")?;
    let to = asked_by("answer", &asked["address"])
        .unwrap_or_else(|_| "a name that is no address".to_owned());
    Some(format!(
        "agents: the person's answer to {to} didn't go ({}): {}",
        error["code"].as_str().unwrap_or("no code"),
        error["message"].as_str().unwrap_or("")
    ))
}

/// `answered`, the daemon's answer to the answer `asked`, said in the
/// journal where it says that answer didn't go ([`line`]).
#[must_use]
pub fn said(asked: &Value, answered: Value) -> Value {
    if let Some(line) = line(asked, &answered) {
        eprintln!("{line}");
    }
    answered
}

/// What the daemon answers the answer `asked`, steered through the
/// node and answered `answered`, at `now` on `surface`: `kept`, with
/// its session's address, where the node wouldn't hand it on
/// ([`why`]) and `wants` still holds the ask it answers, the loop
/// `told` to keep it with the node's why beside it (`unreached`,
/// which wants/kept.rs reads and keeps nowhere); else `answered`
/// itself, said in the journal where it didn't go ([`said`]).
#[must_use]
pub fn kept(
    wants: &Wants,
    asked: &Value,
    answered: Value,
    (now, surface): (u128, Option<&str>),
    told: &mpsc::Sender<Heard>,
) -> Value {
    let held =
        why(&answered).and_then(|why| Some((why.to_owned(), wants.answer_told(asked, now)?)));
    let Some((why, (address, mut answer))) = held else {
        return said(asked, answered);
    };
    answer["unreached"] = json!(why);
    let at = i64::try_from(now).unwrap_or(0);
    let answer = by_page::kept_as(answer, surface);
    let _ = told.send(Heard::KeptAnswer(address.clone(), answer, at));
    json!({"kept": address})
}

#[cfg(test)]
mod tests {
    use super::*;

    fn refused(code: &str, why: &str) -> Value {
        json!({"error": {"code": code, "message": why}})
    }

    #[test]
    fn only_the_nodes_refusal_to_hand_a_steer_on_is_one_for_reach() {
        let out = "skiff is out of reach, so SKIFF can't be told now";
        assert_eq!(
            why(&refused("refused", out)),
            Some(out),
            "the node's refusal to hand a steer on wasn't read as one for reach"
        );
        for (code, what) in [
            ("not-an-ask", "one the daemon refused for what it says"),
            ("not-a-steer", "a steer the node couldn't read"),
            ("unanswered", "one the node never answered"),
            ("unsteered", "one no node was asked"),
        ] {
            assert_eq!(
                why(&refused(code, out)),
                None,
                "{what} was read as refused for reach"
            );
        }
        assert_eq!(
            why(&json!({"steered": {"machine": "skiff"}})),
            None,
            "an answer the node took was read as refused"
        );
    }

    #[test]
    fn an_answer_that_didnt_go_says_whom_it_was_to_and_why_and_nothing_he_said() {
        let asked = json!({"ask": "answer", "address": "skiff", "other": "the neap tide"});
        assert_eq!(
            line(
                &asked,
                &refused("not-an-ask", "SKIFF asks something else now")
            ),
            Some(
                "agents: the person's answer to SKIFF didn't go (not-an-ask): SKIFF asks \
                 something else now"
                    .to_owned()
            ),
            "the line of an answer refused isn't its address, its code and its why alone"
        );
        let unnamed = json!({"ask": "answer", "address": "the neap tide"});
        let said = line(&unnamed, &refused("not-an-ask", "no")).unwrap_or_default();
        assert!(
            said.starts_with("agents: the person's answer to a name that is no address didn't"),
            "a name out of an address's shape was said in the journal: {said}"
        );
        assert_eq!(
            line(&asked, &json!({"kept": "SKIFF"})),
            None,
            "an answer kept was said not to have gone"
        );
    }
}
