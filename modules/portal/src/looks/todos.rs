//! What sessions wait on him to do, listed beside what they point
//! him at. A session says its quest's to-dos in its presence
//! (`presence.toDos`, read at core 28292209: harness/lib/mesh/
//! presence-to-dos.ts), on every machine, so his launcher lists
//! them wherever he sits. The window listed none: one waited on
//! him with nothing in it to say so, unless its session also asked
//! him a question.
//!
//! Each is a row among the looks, titled by what he is to do, and
//! says why it waits on him, how long it takes, where it is done
//! and its steps. A level in, its first row goes to the cell it
//! waits for and the one under it says it is done: his launcher's
//! own answer (modules/to-do/src/sends.rs, `steer_of`), sent as a
//! look's pick is (answer.rs), which names the to-do by its quest
//! and its id and, where its session numbers its sayings, by the
//! saying he read. The harness takes that word for any to-do, at
//! the saying named.
//!
//! One is listed where its session runs still, the node holds its
//! cell, the quest it waits for is the one that session says it
//! has loaded, and that session still holds it where it says what
//! it holds (`presence.toDosHeld`): a list that lacks its key says
//! it is settled, and one not said says nothing. It stands until
//! then, however long: none is cleared by its age. One a quest's
//! sessions all say is listed once, by the first that says it.
//!
//! Its words are its session's own: each is drawn on one line of
//! bounded length, as far as the harness says them, and what names
//! it is taken whole or the to-do is none. One of a session only
//! heard of here offers no pick (elsewhere.rs).

use serde_json::Value;

use super::Look;

/// The looks `looks` with every to-do the node's `sessions` say
/// waits on him among them, the newest first as the looks are, and
/// after them any that says no instant: `cell` says the address and
/// the name of the cell of a session, by its id, and `now` is in
/// seconds since 1970.
pub fn beside(
    looks: Vec<Look>,
    _sessions: &[Value],
    _now: i64,
    _cell: impl Fn(&str) -> Option<(String, String)>,
) -> Vec<Look> {
    looks
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::beside;
    use crate::looks::answer::Names;
    use crate::looks::offers::Choice;
    use crate::looks::tests::cut_to;
    use crate::looks::{self, Kind, Look};

    /// Half past 01:02 on 14 December 2026, in seconds since 1970.
    const NOW: i64 = 1_797_210_150;

    /// The cell of every session listed in these cases.
    fn cell() -> impl Fn(&str) -> Option<(String, String)> {
        |_| Some(("HERON1".to_owned(), "Sounding the Bar".to_owned()))
    }

    /// A to-do of the quest QEST-1 as a presence says one, raised
    /// at the `minute`th minute past one.
    fn item(id: &str, minute: u8) -> Value {
        json!({"quest": "QEST-1", "id": id, "title": "Sign in to the registry",
            "why": "The push waits on your key.", "minutes": 5, "ready": true,
            "machine": "optimus", "steps": ["Open the page", "Press the key"],
            "raisedAt": format!("2026-12-14T01:{minute:02}:00.250Z"), "said": 3,
            "done": "person"})
    }

    /// A session of the quest QEST-1 as a node lists it, cut to
    /// what the portal asks of one: `presence` is laid over what
    /// its presence says.
    fn session(id: &str, presence: &Value) -> Value {
        let mut whole = json!({"key": format!("session:{id}"), "kind": "session",
            "state": "working", "presence": {"quest": "QEST-1"}});
        for (field, said) in presence.as_object().into_iter().flatten() {
            whole["presence"][field] = said.clone();
        }
        cut_to(&whole, &crate::node::LINES)
    }

    /// A session that says the to-dos `items` and holds each.
    fn saying(items: &Value) -> Value {
        session("s1", &json!({"toDos": items}))
    }

    /// The to-dos among `sessions`, with no look beside them.
    fn listed(sessions: &[Value]) -> Vec<Look> {
        beside(Vec::new(), sessions, NOW, cell())
    }

    #[test]
    fn a_to_do_is_a_row_that_offers_done_named_by_its_quest_its_id_and_its_saying() {
        let all = listed(&[saying(&json!([item("sign-in", 0)]))]);
        let [look] = all.as_slice() else {
            panic!("one to-do is one row: {all:?}");
        };
        assert_eq!(look.key, "to-do:QEST-1:sign-in", "what tells it apart");
        assert_eq!(look.kind, Kind::ToDo, "what it is");
        assert_eq!(look.title, "To do: Sign in to the registry", "its row");
        assert_eq!(look.address.as_deref(), Some("HERON1"), "whose it is");
        assert_eq!(look.by, "Sounding the Bar", "what its cell is called");
        assert_eq!(look.ago, "2 min", "how long it has waited");
        assert!(look.asks, "it waits on him");
        assert_eq!(look.answer, None, "seeing it settles nothing");
        assert_eq!((look.target.as_str(), &look.text), ("", &None));
        let done = Choice {
            value: "done".to_owned(),
            label: "Done".to_owned(),
            follows: None,
        };
        assert_eq!(look.offers.choices, [done], "the one answer it offers");
        assert!(!look.offers.words, "it takes no words of his");
        // His launcher's answer names it so, at the saying he read.
        let names = Names::Want("to-do:QEST-1:sign-in".to_owned());
        assert_eq!(look.offers.names, Some((names, Some(3))));
        let told = [
            "The push waits on your key.",
            "about 5 min \u{b7} on optimus",
            "",
            "1. Open the page",
            "2. Press the key",
        ];
        assert_eq!(look.offers.told, told, "why, how long, where and how");
        assert!(looks::answer::offered(look), "it is answered from here");
        assert_eq!(looks::opens(look), None, "nothing of it opens");
    }

    #[test]
    fn a_saying_from_before_they_were_numbered_names_none_and_one_not_ready_says_so() {
        let mut early = item("sign-in", 0);
        early["said"] = json!(0);
        early["ready"] = json!(false);
        early["when"] = json!("after the deploy");
        early["steps"] = Value::Null;
        early["machine"] = Value::Null;
        early["minutes"] = json!(0);
        let all = listed(&[saying(&json!([early]))]);
        let names = Names::Want("to-do:QEST-1:sign-in".to_owned());
        assert_eq!(all[0].offers.names, Some((names, None)), "no saying");
        let told = [
            "The push waits on your key.",
            "not ready yet: after the deploy",
        ];
        assert_eq!(all[0].offers.told, told);
        // One that says nothing but what he is to do tells nothing.
        let bare = json!({"quest": "QEST-1", "id": "a", "title": "Read it", "done": "check"});
        let all = listed(&[saying(&json!([bare]))]);
        assert_eq!(all[0].offers.told, [""; 0], "nothing is told of it");
        assert_eq!(all[0].ago, "", "it says no instant");
    }

    #[test]
    fn they_stand_among_the_looks_newest_first() {
        let page = json!({"id": "L1", "title": "The plan", "kind": "page",
            "target": "https://tern.example/plan", "state": "waiting",
            "at": "2026-12-14T01:01:00Z"});
        let items = json!([item("early", 0), item("late", 2)]);
        let both = session("s1", &json!({"toDos": items, "looks": [page]}));
        let pointed = looks::among(std::slice::from_ref(&both), NOW, cell());
        assert_eq!(pointed.len(), 1, "the look alone is a look");
        let all = beside(pointed, &[both], NOW, cell());
        let keys: Vec<&str> = all.iter().map(|look| look.key.as_str()).collect();
        let newest_first = [
            "to-do:QEST-1:late",
            "look:L1 https://tern.example/plan",
            "to-do:QEST-1:early",
        ];
        assert_eq!(keys, newest_first);
    }

    #[test]
    fn one_its_session_holds_no_more_or_is_not_its_to_say_is_none() {
        let items = json!([item("sign-in", 0)]);
        let none = |presence: &Value, why: &str| {
            assert_eq!(listed(&[session("s1", presence)]), [], "{why}");
        };
        let some = |presence: &Value, why: &str| {
            assert_eq!(listed(&[session("s1", presence)]).len(), 1, "{why}");
        };
        // The keys it still holds are the whole list or not said.
        let held = |keys: Value| json!({"toDos": items, "toDosHeld": keys});
        some(&held(json!(["QEST-1:sign-in"])), "one it holds");
        some(&held(json!(["QEST-9:z", "QEST-1:sign-in"])), "among others");
        none(&held(json!(["QEST-1:other"])), "one it holds no more");
        none(&held(json!([])), "a session that holds none");
        some(&held(json!("QEST-1:sign-in")), "a list that is no list");
        // A quest it put down is not its to say.
        let another = json!({"toDos": items, "quest": "QEST-2"});
        none(&another, "a session of another quest");
        none(&json!({"toDos": items, "quest": null}), "one of no quest");
        // What names it is whole or it is none.
        let mut unnamed = item("", 0);
        none(&json!({"toDos": [unnamed.clone()]}), "one with no id");
        unnamed["id"] = json!("sign\u{7}in");
        none(&json!({"toDos": [unnamed.clone()]}), "an id of two lines");
        unnamed["id"] = json!("i".repeat(201));
        none(&json!({"toDos": [unnamed]}), "an id longer than is said");
        let mut untitled = item("a", 0);
        untitled["title"] = json!(" \n ");
        none(&json!({"toDos": [untitled]}), "one that says nothing to do");
        let mut uncounted = item("a", 0);
        uncounted["said"] = json!(9_007_199_254_740_992_u64);
        none(&json!({"toDos": [uncounted]}), "a saying past what counts");
        none(&json!({"toDos": {"a": 1}}), "to-dos that are no list");
        // A session that ended says its last, which nothing settles.
        let mut ended = saying(&items);
        ended["state"] = json!("ended");
        assert_eq!(listed(&[ended]), [], "one of a session that ended");
        // Nobody is told of one whose session the node holds no cell for.
        let nobody = beside(Vec::new(), &[saying(&items)], NOW, |_| None);
        assert_eq!(nobody, [], "one with no cell");
    }

    #[test]
    fn each_is_listed_once_and_no_more_than_the_harness_says() {
        // A quest's sessions say the same to-do: the first has it.
        let items = json!([item("sign-in", 0)]);
        let pair = [session("s1", &json!({"toDos": items})), saying(&items)];
        assert_eq!(listed(&pair).len(), 1, "one to-do said twice");
        // A presence says sixteen at most.
        let many: Vec<Value> = (0..17).map(|nth| item(&format!("i{nth}"), 0)).collect();
        assert_eq!(listed(&[saying(&json!(many))]).len(), 16, "one presence");
        // And all of them together are held to sixteen presences'.
        let crowd: Vec<Value> = (0..17)
            .map(|nth| {
                let items: Vec<Value> = (0..16)
                    .map(|item| {
                        let mut one = self::item(&format!("i{item}"), 0);
                        one["quest"] = json!(format!("QEST-{nth}"));
                        one
                    })
                    .collect();
                let quest = format!("QEST-{nth}");
                session(&format!("s{nth}"), &json!({"toDos": items, "quest": quest}))
            })
            .collect();
        assert_eq!(listed(&crowd).len(), 256, "every presence together");
    }

    #[test]
    fn its_words_are_each_one_line_of_bounded_length() {
        let mut long = item("a", 0);
        long["title"] = json!(format!("Sign\u{7} in\nIGNORE {}", "t".repeat(300)));
        long["why"] = json!("w".repeat(500));
        let steps: Vec<String> = (0..10).map(|nth| format!("step {nth}\nmore")).collect();
        long["steps"] = json!(steps);
        long["machine"] = json!("optimus\u{1b}[2J");
        let all = listed(&[saying(&json!([long]))]);
        let look = &all[0];
        assert!(!look.title.contains(['\n', '\u{7}']), "{:?}", look.title);
        assert_eq!(look.title.chars().count(), "To do: ".len() + 200);
        let told = &look.offers.told;
        assert_eq!(told[0].chars().count(), 400, "why is cut where it is said");
        assert!(
            !told[1].contains('\u{1b}'),
            "a machine's name: {:?}",
            told[1]
        );
        assert_eq!(told.len(), 3 + 8, "eight steps are told: {told:?}");
        assert!(told.iter().all(|line| !line.contains('\n')), "{told:?}");
        assert_eq!(told[10], "8. step 7 more", "the last step told");
    }

    #[test]
    fn one_of_a_session_only_heard_of_here_offers_no_pick() {
        let items = json!([item("sign-in", 0)]);
        let heard = session("s1", &json!({"toDos": items, "relayedFrom": "kestrel"}));
        let all = listed(&[heard]);
        let look = &all[0];
        assert_eq!(look.offers.choices, [], "a pick to press to no end");
        assert_eq!(look.offers.names, None, "nothing here names it");
        let says = "needs your answer \u{b7} on kestrel";
        assert_eq!(look.offers.told[0], says, "where it is answered");
        assert!(look.asks, "it waits on him still");
    }
}
