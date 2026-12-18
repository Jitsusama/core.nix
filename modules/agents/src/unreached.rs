//! The person's answer to an ask whose session the node can't tell
//! now: kept and owed, never handed back to him as a refusal.
//!
//! An answer to a session that is heard is steered at it through the
//! node (wants.rs's `answer_by`). Where the node refuses to hand the
//! steer on, its session can't be told at this instant: its machine
//! is out of reach, which the node's interface says under a code of
//! its own, no session goes by its address, or it runs on two
//! machines while it moves (mycelium's `steered_to`). None of that is
//! wrong with the answer, and the press may have landed in the seconds
//! before the daemon heard the node's word that the machine went. So
//! the daemon keeps it as it keeps one to a session nothing hears
//! (wants/kept.rs): it answers `kept`, the ask leaves what is served,
//! and the keep hands the answer to the node again until the node
//! takes it, or says of a later handing what ends the keep ([`gave`]).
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
//! reports. One the node never answered says that it may have gone,
//! since the keep takes it as gone and hands it no more ([`gave`]).
//!
//! Not so an answer to a session this machine only hears of
//! (wants/relayed.rs). Its pick goes by the node's interface, where
//! a pick handed nowhere is `unreached` whatever stood in its way,
//! and `refused` is the sentence of the node that was to pass it on,
//! saying where he answers instead. So only `unreached` keeps such a
//! pick ([`why_from_afar`]), and `refused` is said to him as it
//! came, at the press and where a pick kept is handed again
//! ([`gave_afar`]): told «kept» of a pick another machine's node had
//! turned back, he waited on an answer that was going nowhere.

use std::sync::mpsc;

use serde_json::{Value, json};

use crate::address::asked_by;
use crate::by_page;
use crate::sources::Heard;
use crate::wants::Wants;
use crate::wants::kept::{Gave, quoted, said_why};
use crate::wants::relayed;

/// The code a steer the node understood and wouldn't hand on is
/// refused under, by the node's interface and by the daemon speaking
/// for the node's own socket.
const REFUSED: &str = "refused";

/// The code the node's interface refuses a steer under where it
/// handed it nowhere for its session's machine being out of reach. A
/// node from before it had the code says `REFUSED` for that too.
const UNREACHED: &str = "unreached";

/// Why the node wouldn't hand on the answer `answered` is the
/// daemon's answer to; none where the node took it, was never asked,
/// never answered, or refused it under another code.
#[must_use]
pub fn why(answered: &Value) -> Option<&str> {
    let error = answered.get("error")?;
    let code = &error["code"];
    (code == REFUSED || code == UNREACHED).then(|| error["message"].as_str().unwrap_or(""))
}

/// [`why`] of an answer to a session this machine only hears of:
/// only where the node handed it nowhere, under the interface's code
/// for that. Its `refused` is another node's sentence, and final.
#[must_use]
pub fn why_from_afar(answered: &Value) -> Option<&str> {
    let error = answered.get("error")?;
    (error["code"] == UNREACHED).then(|| error["message"].as_str().unwrap_or(""))
}

/// [`gave`] of an answer kept for a session this machine only hears
/// of: refused under the interface's code for a refusal, it is let
/// go at that first one, in the node's sentence, since under that
/// code nothing of reach is in doubt.
#[must_use]
pub fn gave_afar(answered: &Value) -> Gave {
    let error = &answered["error"];
    if error["code"] == REFUSED {
        return Gave::Refused(error["message"].as_str().unwrap_or("").to_owned());
    }
    gave(answered)
}

/// How handing the node an answer kept went, as the node `answered`
/// the steer, which is what becomes of its keep (wants/kept.rs's
/// `given`). The node took it, or was sent it and fell silent, so it
/// may have: it is handed no more. Its machine is out of reach, or no
/// node was asked: missed, and owed however long. The node couldn't
/// read the steer, which no later handing mends: refused, and let go.
/// Refused under any other code, or none, nothing says whether its
/// session is in reach: unhanded, which the keep weighs against the
/// node's listing.
#[must_use]
pub fn gave(answered: &Value) -> Gave {
    let Some(error) = answered.get("error") else {
        return Gave::Took;
    };
    let why = error["message"].as_str().unwrap_or("").to_owned();
    match error["code"].as_str() {
        Some("unanswered") => Gave::Took,
        Some(UNREACHED | "unsteered") => Gave::Missed(why),
        Some("not-a-steer") => Gave::Refused(why),
        _ => Gave::Unhanded(why),
    }
}

/// The journal's line of the answer `asked` that didn't go, as
/// `answered` says it didn't: whom it was to, by an address of an
/// address's shape alone, the code it was refused under and why,
/// each another's text and so on the one line (`quoted`). One sent
/// and never answered is said to may have gone. None of one that
/// went. It says nothing of what he answered.
#[must_use]
pub fn line(asked: &Value, answered: &Value) -> Option<String> {
    let error = answered.get("error")?;
    let to = asked_by("answer", &asked["address"])
        .unwrap_or_else(|_| "a name that is no address".to_owned());
    let code = quoted(error["code"].as_str().unwrap_or("no code"));
    let went = if code == "unanswered" {
        "was sent and never answered, so it may have gone"
    } else {
        "didn't go"
    };
    let why = said_why(error["message"].as_str().unwrap_or(""));
    Some(format!(
        "agents: the person's answer to {to} {went} ({code}): {why}"
    ))
}

/// `answered`, the daemon's answer to the answer `asked`, said in the
/// journal where it says that answer didn't go ([`line`]).
#[must_use]
pub fn said(asked: &Value, answered: Value) -> Value {
    if let Some(line) = line(asked, &answered) {
        crate::rehearsal::say(&line);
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
///
/// Where the node took it, the loop is told which want of which
/// session he answered (`Heard::WantTaken`), so the keep says that
/// want's leaving as answered and not as its session's taking back
/// (wants/kept/left.rs), and under which talk, so what its session
/// then says of that talk marks the want (wants/kept/turned.rs).
/// Only the node's taking tells it, never a send alone: one the
/// node never answered may have gone, which is no word that it did.
///
/// An answer to a session this machine only hears of is kept only
/// where the node handed it nowhere ([`why_from_afar`]), and the
/// journal says which of the node's answers its press met
/// (wants/relayed.rs's `met`).
#[must_use]
pub fn kept(
    wants: &Wants,
    asked: &Value,
    answered: Value,
    (now, surface): (u128, Option<&str>),
    told: &mpsc::Sender<Heard>,
) -> Value {
    let afar = wants.relayed_from(asked);
    let for_reach = match &afar {
        Some(_) => why_from_afar(&answered),
        None => why(&answered),
    };
    let held = for_reach.and_then(|why| Some((why.to_owned(), wants.answer_told(asked, now)?)));
    let met = |answered: &Value| {
        if let (Some(on), Ok(to)) = (&afar, asked_by("answer", &asked["address"])) {
            crate::rehearsal::say(&relayed::met(&to, on, answered));
        }
    };
    let Some((why, (address, mut answer))) = held else {
        met(&answered);
        let took = answered.get("error").is_none();
        let told_of = took.then(|| wants.answer_told(asked, now)).flatten();
        if let Some((address, answer)) = told_of
            && let Some(want) = answer["want"].as_str()
        {
            // The talk it named, where its shell named one: what its
            // session says of that talk is said of this want.
            let talk = crate::receipts::id_of(&asked["talk"]).ok().flatten();
            let talk = talk.map(str::to_owned);
            let taken = Heard::WantTaken(address, want.to_owned(), talk, answer.clone());
            let _ = told.send(taken.as_weighed());
        }
        return said(asked, answered);
    };
    answer["unreached"] = json!(why);
    let at = i64::try_from(now).unwrap_or(0);
    let answer = by_page::kept_as(answer, surface);
    let _ = told.send(Heard::KeptAnswer(address.clone(), answer, at).as_weighed());
    let kept = json!({"kept": address});
    met(&kept);
    kept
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
        assert_eq!(
            why(&refused("unreached", out)),
            Some(out),
            "a steer the node says it handed nowhere, its machine out of reach, wasn't \
             read as refused for reach"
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

    /// Of a pick for a session this machine only hears of, only the
    /// node's word that it handed the pick nowhere says reach: its
    /// `refused` is the sentence of the node that was to pass the
    /// pick on, which is final. So that one keeps no pick at the
    /// press, and ends the keep of one handed again at once, where a
    /// session linked from here is given a run of refusals first.
    #[test]
    fn only_a_pick_handed_nowhere_is_kept_for_a_session_only_heard_of() {
        let back = "SKIFF asks an approval, and osprey passes a yes on from no other machine: \
                    approve on kestrel";
        let out = "kestrel is out of reach, so SKIFF can't be told now";
        assert_eq!(
            (
                why_from_afar(&refused("refused", back)),
                why_from_afar(&refused("unreached", out)),
                why_from_afar(&json!({"steered": {"machine": "kestrel"}})),
            ),
            (None, Some(out), None),
            "what keeps a pick for a session only heard of, as (another node's refusal, \
             one handed nowhere, one taken)"
        );
        assert_eq!(
            [
                gave_afar(&refused("refused", back)),
                gave_afar(&refused("unreached", out)),
                gave_afar(&json!({"steered": {"machine": "kestrel"}})),
                gave_afar(&refused("unanswered", out)),
            ],
            [
                Gave::Refused(back.to_owned()),
                Gave::Missed(out.to_owned()),
                Gave::Took,
                Gave::Took,
            ],
            "how a pick kept for a session only heard of went as it was handed again, as \
             (refused by another node, handed nowhere, taken, never answered)"
        );
    }

    /// What the node says of an answer kept, handed it again, is what
    /// becomes of the keep: a machine out of reach and a node never
    /// asked leave it owed without end, a steer the node can't read
    /// ends it, and a refusal that says nothing of reach, under
    /// `refused` or a code this daemon doesn't know, is weighed
    /// against the listing (`wants/kept/let_go.rs`).
    #[test]
    fn what_the_node_says_of_an_answer_handed_again_is_how_its_keep_goes_on() {
        let out = "skiff is out of reach, so SKIFF can't be told now";
        let why = || out.to_owned();
        for (answered, went, what) in [
            (
                json!({"steered": {"machine": "skiff"}}),
                Gave::Took,
                "taken",
            ),
            (
                refused("unanswered", out),
                Gave::Took,
                "sent and never answered",
            ),
            (
                refused("unreached", out),
                Gave::Missed(why()),
                "out of reach",
            ),
            (
                refused("unsteered", out),
                Gave::Missed(why()),
                "no node asked",
            ),
            (
                refused("not-a-steer", out),
                Gave::Refused(why()),
                "no steer",
            ),
            (refused("refused", out), Gave::Unhanded(why()), "refused"),
            (
                refused("unknown-ask", out),
                Gave::Unhanded(why()),
                "a code unknown",
            ),
            (
                json!({"error": {}}),
                Gave::Unhanded(String::new()),
                "no code",
            ),
        ] {
            assert_eq!(gave(&answered), went, "an answer handed again, {what}");
        }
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

    /// What refused it is another's text, the node's or a shell's:
    /// the line stays one line, and a why that says nothing is said
    /// to.
    #[test]
    fn what_an_answer_was_refused_for_stays_on_the_one_line() {
        let asked = json!({"ask": "answer", "address": "skiff"});
        assert_eq!(
            line(
                &asked,
                &refused("not-a\nsteer", "no \"such\"\nagents: forged")
            ),
            Some(
                "agents: the person's answer to SKIFF didn't go (not-a steer): no 'such' \
                 agents: forged"
                    .to_owned()
            ),
            "the line of an answer refused took a line's end or a quote from its refusal"
        );
        assert_eq!(
            line(&asked, &refused("refused", "")),
            Some(
                "agents: the person's answer to SKIFF didn't go (refused): no reason was given"
                    .to_owned()
            ),
            "a refusal that says no why wasn't said to say none"
        );
    }

    /// One the node was sent and never answered may have gone
    /// (`gave` reads it as taken), so the line doesn't say it didn't.
    #[test]
    fn an_answer_the_node_never_answered_is_said_to_may_have_gone() {
        let asked = json!({"ask": "answer", "address": "skiff"});
        assert_eq!(
            line(&asked, &refused("unanswered", "the node fell silent")),
            Some(
                "agents: the person's answer to SKIFF was sent and never answered, so it may \
                 have gone (unanswered): the node fell silent"
                    .to_owned()
            ),
            "an answer that may have gone was said not to have"
        );
    }

    /// The node refuses for reach an answer to an ask the daemon
    /// holds no more: nothing is left to keep it for, so the loop is
    /// told of none and he is answered the refusal itself.
    #[test]
    fn a_refusal_for_reach_of_an_ask_held_no_more_is_kept_nowhere() {
        let (told, heard) = mpsc::channel();
        let asked = json!({"ask": "answer", "address": "skiff", "value": "yes"});
        let answered = refused("refused", "skiff is out of reach");
        let said = kept(
            &Wants::default(),
            &asked,
            answered.clone(),
            (0, None),
            &told,
        );
        assert_eq!(
            said, answered,
            "he wasn't answered the node's refusal as it was"
        );
        assert!(
            heard.try_recv().is_err(),
            "the loop was told to keep an answer to an ask nothing holds"
        );
    }

    /// The node took a steer: the loop is told which want of which
    /// session he answered, so the keep says that want's leaving as
    /// answered and not as its session's taking back. Only the node's
    /// taking tells it: one never answered may have gone, and one
    /// refused went nowhere.
    #[test]
    fn only_a_steer_the_node_took_tells_the_loop_which_want_he_answered() {
        let want = json!({"kind": crate::wants::KIND, "address": "SKIFF",
            "answers": {"want": "which"}});
        let wants = Wants::default();
        let _ = wants.hold([&want].into_iter(), 0);
        let asked = json!({"ask": "answer", "address": "SKIFF", "value": "this", "keyed": true,
            "talk": "answer-7-1"});
        let told_of = |answered: Value| {
            let (told, heard) = mpsc::channel();
            let _ = kept(&wants, &asked, answered, (0, None), &told);
            let taken = heard.try_iter().filter_map(|said| match said {
                Heard::WantTaken(address, want, talk, _) => Some((address, want, talk)),
                _ => None,
            });
            taken.collect::<Vec<_>>()
        };
        let talk = Some("answer-7-1".to_owned());
        assert_eq!(
            told_of(json!({"steered": "SKIFF"})),
            [("SKIFF".to_owned(), "which".to_owned(), talk)],
            "the loop wasn't told, once, which want the node took his answer to, and \
             under which talk"
        );
        for code in [
            "unanswered",
            "refused",
            "unreached",
            "not-a-steer",
            "unsteered",
            "not-an-ask",
        ] {
            assert_eq!(
                told_of(refused(code, "why")),
                [],
                "an answer refused as {code} was told as one the node took"
            );
        }
        let unheld = json!({"ask": "answer", "address": "BUOY", "value": "this", "keyed": true});
        let (told, heard) = mpsc::channel();
        let _ = kept(
            &wants,
            &unheld,
            json!({"steered": "BUOY"}),
            (0, None),
            &told,
        );
        assert!(
            heard.try_recv().is_err(),
            "an answer to an ask nothing holds was told as one the node took"
        );
    }
}
