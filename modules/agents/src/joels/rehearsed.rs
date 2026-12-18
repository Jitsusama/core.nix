//! Whether what a session asks is a rehearsal's: asked by a session
//! started to prove the road an ask takes to the person, so that it
//! runs that road at home, the keep, the answer, the owing and the
//! giving, and reaches no list of his. Only timing kept such an ask
//! off his list before: one stood there 58 seconds.
//!
//! Two words say it, and neither alone. The node's row of the session
//! says it beside its presence, from the book of the session's own
//! machine, where it was written at the start and by nothing since;
//! and the harness writes it on each want, only where its node said
//! its session was started so. A session's asks are a rehearsal's
//! only where the row says the word, each thing it asks him says it
//! too, and each is a question or a run that ended blocked: a
//! rehearsal asks for no yes, since a yes lets something be done.
//!
//! Anything else that says the word is a disagreement, and all its
//! session asks is his as any want is: the row says it and a want
//! doesn't, a want says it and the row doesn't, or both say it of a
//! thing no rehearsal may ask. A disagreement shows his row and
//! loses no request, and the journal says it once (wants/rehearsed.rs).
//!
//! A session is judged whole. What is his reads the one want a
//! presence leads with, its row's standing, its drawer and each count,
//! so a session split between the two would hide what it asks him
//! beside a lead that is a rehearsal's.

use serde_json::Value;

use crate::session::is_set;

/// The word, as the node's row of a session says it beside its
/// presence and as the harness writes it on a want: true, or left
/// out. One spelling for both, ruled with the node's and the
/// harness's.
pub const WORD: &str = "rehearsal";

/// The kinds of want a rehearsal may ask: a question, and a run that
/// ended blocked.
const KINDS: [&str; 2] = ["question", "blocked"];

/// How a session's asks stand by the word.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rehearsed {
    /// Nothing says the word, or it asks nothing: his, as ever.
    No,
    /// Both words say it of everything it asks him: none of it is his.
    Marked,
    /// The words disagree, and how: all of it is his.
    Faulted(Fault),
}

/// How the two words disagree.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    /// Its row says the word and a thing it asks doesn't.
    WantSilent,
    /// A thing it asks says the word and its row doesn't.
    RowSilent,
    /// Both say it of a thing no rehearsal may ask.
    Kind,
}

impl Fault {
    /// The fault in the journal's words.
    #[must_use]
    pub const fn said(self) -> &'static str {
        match self {
            Self::WantSilent => "its start says so and a want of its own does not",
            Self::RowSilent => "a want of its own says so and its start does not",
            Self::Kind => "its start and its want say so of what no rehearsal may ask",
        }
    }
}

/// Whether the node's `row` of a session says it was started as a
/// rehearsal: only the word set true, beside its presence.
#[must_use]
pub fn row_says(row: &Value) -> bool {
    row[WORD] == true
}

/// How the asks of the session the node's `row` is of stand: by its
/// row's word and what its presence asks (`judged`).
#[must_use]
pub fn of(row: &Value) -> Rehearsed {
    judged(row_says(row), row.get("presence"))
}

/// How the asks of a session stand, its row saying the word or not
/// (`started`): each thing its `presence` asks him is weighed, the
/// want it leads with and each it lists beside that as put to him
/// (`forPerson`), an action and a secret's ask among them, which no
/// rehearsal may ask. What it lists for its orchestrator, or only
/// wants word of, is none of his either way and is not weighed. A
/// session that leads with no want asks him nothing.
#[must_use]
pub fn judged(started: bool, presence: Option<&Value>) -> Rehearsed {
    let Some(presence) = presence else {
        return Rehearsed::No;
    };
    let Some(lead) = presence.get("wants").filter(|wants| is_set(wants)) else {
        return Rehearsed::No;
    };
    let listed = presence.get("wanting").and_then(Value::as_array);
    let beside = listed.into_iter().flatten();
    let his = beside.filter(|wants| wants["forPerson"] == true);
    let fault = std::iter::once(lead)
        .chain(his)
        .find_map(|wants| fault(started, wants));
    match fault {
        Some(fault) => Rehearsed::Faulted(fault),
        None if started => Rehearsed::Marked,
        None => Rehearsed::No,
    }
}

/// How one thing a session asks disagrees with its row, or none where
/// it doesn't: both silent, or both saying the word of a kind a
/// rehearsal may ask.
fn fault(started: bool, wants: &Value) -> Option<Fault> {
    let says = wants[WORD] == true;
    let kind = wants["kind"].as_str().unwrap_or("");
    match (started, says) {
        (false, false) => None,
        (true, false) => Some(Fault::WantSilent),
        (false, true) => Some(Fault::RowSilent),
        (true, true) => (!KINDS.contains(&kind)).then_some(Fault::Kind),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn question(marked: bool) -> Value {
        let mut wants = json!({"kind": "question", "said": "which tide?",
            "since": "2026-12-18T12:00:00.000Z", "forPerson": true});
        if marked {
            wants[WORD] = json!(true);
        }
        wants
    }

    #[test]
    fn asks_are_a_rehearsals_only_where_the_row_and_each_want_say_so() {
        let leading = |wants: Value| json!({"addresses": ["SKIFF"], "wants": wants});
        assert_eq!(
            judged(true, Some(&leading(question(true)))),
            Rehearsed::Marked,
            "the row's word and the want's, of a question"
        );
        let mut stuck = question(true);
        stuck["kind"] = json!("blocked");
        assert_eq!(
            judged(true, Some(&leading(stuck))),
            Rehearsed::Marked,
            "and of a run that ended blocked"
        );
        assert_eq!(
            judged(false, Some(&leading(question(false)))),
            Rehearsed::No,
            "neither word: his as ever"
        );
        assert_eq!(
            judged(true, Some(&leading(question(false)))),
            Rehearsed::Faulted(Fault::WantSilent),
            "the row's word alone is a disagreement"
        );
        assert_eq!(
            judged(false, Some(&leading(question(true)))),
            Rehearsed::Faulted(Fault::RowSilent),
            "the want's word alone is a disagreement"
        );
        let mut truthy = question(false);
        truthy[WORD] = json!("true");
        assert_eq!(
            judged(true, Some(&leading(truthy))),
            Rehearsed::Faulted(Fault::WantSilent),
            "only the word set true says it, never a text that reads so"
        );
    }

    #[test]
    fn no_rehearsal_asks_for_a_yes_a_secret_or_an_action() {
        for kind in ["approval", "secret-ask", "action", "", "Question"] {
            let mut wants = question(true);
            wants["kind"] = json!(kind);
            let presence = json!({"addresses": ["SKIFF"], "wants": wants});
            assert_eq!(
                judged(true, Some(&presence)),
                Rehearsed::Faulted(Fault::Kind),
                "both words on a want of kind {kind:?} are a disagreement, served as any want"
            );
        }
    }

    #[test]
    fn a_session_is_judged_whole_by_each_thing_it_asks_him() {
        let presence = |beside: Value| {
            json!({"addresses": ["SKIFF"], "wants": question(true),
                "wanting": [question(true), beside]})
        };
        let mut stuck = question(true);
        stuck["kind"] = json!("blocked");
        assert_eq!(
            judged(true, Some(&presence(stuck.clone()))),
            Rehearsed::Marked,
            "each thing beside the first says the word too"
        );
        assert_eq!(
            judged(true, Some(&presence(question(false)))),
            Rehearsed::Faulted(Fault::WantSilent),
            "one thing beside the first that doesn't makes all of it his"
        );
        let mut yes = question(true);
        yes["kind"] = json!("approval");
        assert_eq!(
            judged(true, Some(&presence(yes))),
            Rehearsed::Faulted(Fault::Kind),
            "as does a yes asked beside a rehearsal's question"
        );
        let mut theirs = question(false);
        theirs["forPerson"] = json!(false);
        assert_eq!(
            judged(true, Some(&presence(theirs))),
            Rehearsed::Marked,
            "what it lists for its orchestrator is none of his and is not weighed"
        );
        let mut beside = question(true);
        beside["forPerson"] = json!(true);
        let unmarked = json!({"addresses": ["SKIFF"], "wants": question(false),
            "wanting": [beside]});
        assert_eq!(
            judged(false, Some(&unmarked)),
            Rehearsed::Faulted(Fault::RowSilent),
            "a thing beside the first that says the word alone is a disagreement too"
        );
    }

    #[test]
    fn a_session_that_asks_nothing_is_no_rehearsal_and_no_fault() {
        assert_eq!(judged(true, None), Rehearsed::No, "no presence");
        for wants in [json!(null), json!(false), json!("")] {
            let presence = json!({"addresses": ["SKIFF"], "wants": wants,
                "wanting": [question(false)]});
            assert_eq!(
                judged(true, Some(&presence)),
                Rehearsed::No,
                "one that leads with no want asks him nothing, whatever its row says"
            );
        }
    }

    #[test]
    fn the_row_says_the_word_only_set_true_beside_its_presence() {
        assert!(
            row_says(&json!({"rehearsal": true, "presence": {}})),
            "the word set true beside the presence isn't read as said"
        );
        for row in [
            json!({"presence": {"rehearsal": true}}),
            json!({"rehearsal": "true"}),
            json!({"rehearsal": 1}),
            json!({"rehearsal": false}),
            json!({}),
        ] {
            assert!(
                !row_says(&row),
                "{row} says no rehearsal: never the session's own presence, nor a word not true"
            );
        }
    }

    #[test]
    fn a_row_is_judged_by_its_own_word_and_its_presence() {
        let row = |word: bool, presence: Value| json!({"rehearsal": word, "presence": presence});
        let asking = json!({"addresses": ["SKIFF"], "wants": question(true)});
        assert_eq!(of(&row(true, asking.clone())), Rehearsed::Marked);
        assert_eq!(
            of(&row(false, asking)),
            Rehearsed::Faulted(Fault::RowSilent),
            "the word is read beside the presence"
        );
    }

    #[test]
    fn each_fault_is_said_in_words_of_its_own() {
        let said = [Fault::WantSilent, Fault::RowSilent, Fault::Kind].map(Fault::said);
        assert_eq!(
            said,
            [
                "its start says so and a want of its own does not",
                "a want of its own says so and its start does not",
                "its start and its want say so of what no rehearsal may ask",
            ],
            "the journal's words for each disagreement"
        );
    }
}
