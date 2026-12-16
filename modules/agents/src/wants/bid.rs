//! A choice that bids: one answer a session offers Joel may say what
//! picking it bids of a post in his name on a change (`bid`, a
//! `change` and a `mode`, with the mark of the `showing` its row
//! shows him where it names one). His pick of such a choice is his
//! say on that post, and the node is what keeps a say of his, proved, so the
//! node is asked to keep it before the answer goes to the session. A
//! session told he chose to post, with no bidding kept, would find
//! nothing at its node to post by, and the choice would have done
//! nothing he could see.
//!
//! So the order is the bid, then the answer, and an answer goes only
//! where the node said it keeps the bidding. Anything else, a refusal,
//! a node that can't be reached or one that falls silent, sends no
//! answer: the ask stands, and its row says why. A bidding kept whose
//! answer then fails to go is kept all the same, and his next pick
//! bids it again, which the node takes as the same say.
//!
//! The node keeps a bidding only of a surface it proves asks it
//! (mycelium's node/bidding.rs), and proves this daemon for the
//! surfaces that ask through it, so the bid names the surface his key
//! pressed it on, as a steer does (peered.rs), and one no key of his
//! pressed is refused here, never asked.

use std::path::Path;
use std::time::Duration;

use serde_json::{Value, json};

use crate::sprout::{self, Unanswered};

/// How long the node is given to say whether it keeps a bidding, as
/// it is given for a steer (acts.rs).
const PATIENCE: Duration = Duration::from_secs(5);

/// What he did to bid, as the node keeps it: he pressed a row.
const BY: &str = "press";

/// The most letters a change is named in, as the node holds one
/// (mycelium's record/bidding.rs).
const CHANGE_MOST: usize = 300;

/// What a choice may bid here: that the post goes, or that it
/// doesn't. The node knows a third, held for one more press of his,
/// which no choice of a row bids.
const MODES: [&str; 2] = ["post", "decline"];

/// The letters a showing is marked in, as the node keeps one and the
/// harness writes one (its lib/mesh/biddings.ts): sixty-four of
/// lower-case hex.
const MARK_LETTERS: usize = 64;

/// The code an answer not sent for its bid is refused under.
const UNBID: &str = "unbid";

/// What a choice bids, as its record serves it: none where it bids
/// nothing, the change and the mode where it says both as the node
/// would keep them, with the mark of the showing its row shows where
/// it names one, and `false` where it says a bid that can't be read,
/// which a pick of it is refused for ([`picked`]). A showing named
/// in any shape but a mark's leaves the whole bid unread: served
/// without it, his pick would bid on a showing nobody held it to.
pub(super) fn served(choice: &Value) -> Option<Value> {
    let bid = choice.get("bid").filter(|bid| !bid.is_null())?;
    let change = bid["change"].as_str().filter(|change| {
        *change == change.trim()
            && (1..=CHANGE_MOST).contains(&change.chars().count())
            && !change.chars().any(char::is_control)
    });
    let mode = bid["mode"].as_str().filter(|mode| MODES.contains(mode));
    let showing = bid.get("showing");
    let marked = showing.is_none_or(|showing| showing.as_str().is_some_and(marks));
    Some(match (change, mode, marked) {
        (Some(change), Some(mode), true) => {
            let mut served = json!({"change": change, "mode": mode});
            if let Some(showing) = showing {
                served["showing"] = showing.clone();
            }
            served
        }
        _ => json!(false),
    })
}

/// Whether `text` is the mark of a showing.
fn marks(text: &str) -> bool {
    text.len() == MARK_LETTERS
        && text
            .bytes()
            .all(|letter| matches!(letter, b'0'..=b'9' | b'a'..=b'f'))
}

/// What the choice an answer picks bids, among those `offered` (a
/// record's `answers`): none where the answer picks no choice or its
/// choice bids nothing, and the refusal where its bid can't be read,
/// or isn't the one the answer says its row showed him (`shown`, the
/// answer's `bid`).
///
/// A want is found by its id and its raising, which are its
/// session's own words, so a session could show him one change and,
/// keeping both and the choice's value, say another before his key
/// lands. What he read is what he bids, so the shell says back the
/// change and the mode its row said, and a record that bids anything
/// else by then is refused (the security desk, 2026-12-16). The same
/// holds of the showing: a session could keep the change and the
/// mode and show him another post, so the shell says back the mark
/// its row said too, or none, and a record that names another, or
/// one where his row said none, is refused as well.
pub(super) fn picked(
    offered: &Value,
    value: &Value,
    shown: &Value,
) -> Option<Result<Value, Value>> {
    let choice = offered["choices"]
        .as_array()?
        .iter()
        .find(|one| value.is_string() && one["value"] == *value)?;
    Some(match choice.get("bid")? {
        bid @ Value::Object(_)
            if shown.is_object()
                && ["change", "mode", "showing"]
                    .iter()
                    .all(|said| bid[said] == shown[said]) =>
        {
            Ok(bid.clone())
        }
        Value::Object(_) => Err(refused(
            "that answer bids on a change, and not as its row showed him",
        )),
        _ => Err(refused(
            "that answer bids on a change in words that can't be read here",
        )),
    })
}

/// The refusal an answer isn't sent for, where the choice it picks
/// bids (`bid`, as [`picked`] gives it) and the node at `node` doesn't
/// say it keeps that as pressed on `surface`; none where it picks
/// nothing that bids, and where the bidding is kept.
pub(super) fn unkept(
    bid: Option<Result<Value, Value>>,
    node: Option<&Path>,
    surface: Option<&str>,
) -> Option<Value> {
    bid?.and_then(|bid| kept(node, &bid, surface)).err()
}

/// Asks the node at `node` to keep `bid` as pressed on `surface`,
/// with the mark of its showing where it names one, so the bidding
/// says which showing his key was pressed on: nothing where it says
/// it keeps the bidding, else the refusal the answer isn't sent for,
/// in words the row says.
fn kept(node: Option<&Path>, bid: &Value, surface: Option<&str>) -> Result<(), Value> {
    let Some(surface) = surface else {
        return Err(refused(
            "that answer bids on a change, which only a key of Joel's own bids",
        ));
    };
    let Some(node) = node else {
        return Err(refused("this machine runs no node to keep what it bids"));
    };
    let mut ask = json!({"Bid": {"change": bid["change"], "mode": bid["mode"],
        "by": BY, "surface": surface}});
    if let Some(showing) = bid.get("showing") {
        ask["Bid"]["showing"] = showing.clone();
    }
    match sprout::asked(node, &ask, PATIENCE) {
        Ok(reply) => match (&reply["Ok"]["Bidding"], &reply["Err"]) {
            (Value::Object(_), _) => Ok(()),
            (_, Value::String(why)) => Err(refused(why)),
            _ => Err(refused(sprout::refusal_of(&reply).map_or(
                "the node's answer to what it bids couldn't be read",
                |(_, why)| why,
            ))),
        },
        Err(Unanswered::Unreached(why)) => Err(refused(&format!(
            "the node couldn't be reached to keep what it bids: {why}"
        ))),
        Err(Unanswered::Silent) => {
            Err(refused("the node didn't say whether it keeps what it bids"))
        }
    }
}

/// An answer not sent, and `why`, as the row says it.
fn refused(why: &str) -> Value {
    json!({"error": {"code": UNBID, "message": format!("{why}, so no answer was sent")}})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_choice_serves_what_it_bids_only_as_the_node_would_keep_it() {
        let bids = |bid: Value| served(&json!({"value": "post", "bid": bid}));
        assert_eq!(
            bids(json!({"change": "o/r#7", "mode": "post", "more": 1})),
            Some(json!({"change": "o/r#7", "mode": "post"})),
            "a bid whole wasn't served by its change and mode alone"
        );
        assert_eq!(
            (served(&json!({"value": "post"})), bids(Value::Null)),
            (None, None),
            "a choice that bids nothing was served a bid"
        );
        let long = "c".repeat(CHANGE_MOST + 1);
        for (unread, what) in [
            (
                json!({"change": "o/r#7", "mode": "show"}),
                "a mode no row bids",
            ),
            (json!({"change": "o/r#7"}), "no mode"),
            (json!({"change": "", "mode": "post"}), "no change"),
            (json!({"change": " o/r#7", "mode": "post"}), "a blank ahead"),
            (json!({"change": "o/r\n#7", "mode": "post"}), "a line's end"),
            (json!({"change": long, "mode": "post"}), "a change too long"),
            (
                json!({"change": 7, "mode": "post"}),
                "a change that's no text",
            ),
            (json!("post"), "a bid that's no object"),
        ] {
            assert_eq!(
                bids(unread),
                Some(json!(false)),
                "a bid with {what} wasn't served as one that can't be read"
            );
        }
        let most = "c".repeat(CHANGE_MOST);
        assert_eq!(
            bids(json!({"change": most, "mode": "decline"})),
            Some(json!({"change": most, "mode": "decline"})),
            "a change of the most letters the node holds wasn't served"
        );
    }

    #[test]
    fn a_choice_serves_the_showing_it_names_only_as_a_mark_the_node_would_keep() {
        let mark = "0123456789abcdef".repeat(4);
        let bids = |showing: Value| {
            served(&json!({"value": "post",
                "bid": {"change": "o/r#7", "mode": "post", "showing": showing}}))
        };
        assert_eq!(
            bids(json!(mark)),
            Some(json!({"change": "o/r#7", "mode": "post", "showing": mark})),
            "a bid naming its showing by a mark wasn't served with that mark"
        );
        for (unread, what) in [
            (json!(&mark[1..]), "a letter short"),
            (json!(format!("{mark}0")), "a letter long"),
            (json!(mark.to_uppercase()), "in capitals"),
            (json!(format!("g{}", &mark[1..])), "no hex"),
            (json!(7), "no text"),
            (Value::Null, "null"),
        ] {
            assert_eq!(
                bids(unread),
                Some(json!(false)),
                "a bid whose showing is {what} wasn't served as one that can't be read"
            );
        }
    }
}
