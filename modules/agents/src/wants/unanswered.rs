//! The mark a session leaves where an approval's panel went
//! unanswered: it asks nothing new, so nothing rings for it.
//!
//! A session whose panel stands ten minutes with no answer takes the
//! panel back and says a want in its place, an approval under the
//! panel's own start that offers nothing, so that its session stays
//! on his list: calls that need a yes are refused there until he is
//! seen. Served as any approval, it rang: the panel's ask had rung
//! ten minutes before, and the mark, which says no count, is known
//! here under another name than the panel's, so the shell took it
//! for an ask come anew (counted once, 2026-12-18: one panel, taken
//! back after its ten minutes, came to the shell's bell a second
//! time). Its session says so itself (`unanswered`, the harness's
//! lib/mesh/want.ts), and the bell is told here, where every want's
//! ring is judged, so it holds whether or not the shell heard the
//! panel the mark stands for.

use serde_json::Value;

/// Whether `wants` is such a mark: an approval that says its panel
/// went unanswered, plainly as `true`, and says no ask at all.
///
/// Beside an ask the word is not read, as its session reads it: an
/// approval that offers a choice, or takes his own words, is the ask
/// it is whatever it says of itself, and rings. Nor is it read where
/// an `ask` is said that offers nothing here, which is no harness's
/// writing: a presence is another program's, and what is read here
/// silences a bell, so anything short of the mark as the harness
/// writes it rings as it did. On any other kind the word says
/// nothing.
pub(super) fn marks(wants: &Value) -> bool {
    wants["kind"] == "approval" && wants["unanswered"] == true && wants["ask"].is_null()
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::super::{JoelCan, PutOff, Session, asks, records};

    const SINCE: &str = "2026-12-18T10:45:05.790Z";

    /// The mark as a presence says it, with `more` said beside it.
    fn mark(more: &Value) -> Value {
        let mut wants = json!({"id": format!("approval@{SINCE}"), "kind": "approval",
            "since": SINCE, "unanswered": true,
            "said": "A panel here went unanswered, so calls that need a yes are refused \
                until you are seen here"});
        for (field, value) in more.as_object().into_iter().flatten() {
            wants[field] = value.clone();
        }
        wants
    }

    fn served(wants: &Value) -> Value {
        asks("SKIFF", wants, (&PutOff::default(), 0))
    }

    /// The mark rings for nothing. All else served of it is what an
    /// older harness's mark is served as, which says no such word and
    /// rings as any approval, so his list shows it as it did.
    #[test]
    fn a_panels_mark_rings_for_nothing_and_is_served_as_it_was() {
        let marked = served(&mark(&json!({})));
        let mut older = served(&mark(&json!({"unanswered": null})));
        assert_eq!(
            (&marked["rings"], &older["rings"]),
            (&json!(false), &json!(true)),
            "whether the mark rings, and the mark of a harness that says no such word"
        );
        older["rings"] = json!(false);
        assert_eq!(
            marked, older,
            "all that is served of the mark but its ring is as it was"
        );
    }

    /// A session that leads with the mark, or says it beside what it
    /// leads with, keeps its place among what needs him: the mark is
    /// served there, silent, and a question beside it rings still.
    #[test]
    fn a_session_marked_stays_on_his_list() {
        let question = json!({"id": "question@2026-12-18T10:50:00.000Z", "kind": "question",
            "said": "which tide?", "since": "2026-12-18T10:50:00.000Z", "forPerson": true});
        let mut beside = mark(&json!({}));
        beside["forPerson"] = json!(true);
        let sessions = [
            json!({"standing": "running", "presence": {"addresses": ["SKIFF"],
                "wants": mark(&json!({}))}}),
            json!({"standing": "running", "presence": {"addresses": ["KELP"],
                "wants": question, "wanting": [question, beside]}}),
        ];
        let sessions: Vec<Session> = sessions.iter().map(Session).collect();
        let wants = records(&sessions, &JoelCan::default(), (&PutOff::default(), 0));
        let listed: Vec<Value> = wants
            .iter()
            .map(|one| {
                let also = &one["also"][0];
                json!([
                    one["address"],
                    one["wants"],
                    one["rings"],
                    also["wants"],
                    also["rings"]
                ])
            })
            .collect();
        assert_eq!(
            listed,
            [
                json!(["SKIFF", "approval", false, null, null]),
                json!(["KELP", "question", true, "approval", false]),
            ],
            "each session's address, what it leads with and whether that rings, and the \
             same of what it says beside it"
        );
    }

    /// Only the mark as its session writes it is silent: the word
    /// beside an ask of any shape, said any way but plainly, or on
    /// another kind, leaves a want ringing as it did.
    #[test]
    fn only_an_approval_that_says_no_ask_is_read_as_a_mark() {
        let choice = json!({"choices": [{"value": "allow", "label": "Allow"}], "raised": 2});
        for (more, why) in [
            (json!({"ask": choice}), "it offers a choice"),
            (
                json!({"ask": {"choices": [], "allowOther": true}}),
                "it takes his own words",
            ),
            (
                json!({"ask": {"choices": []}}),
                "it says an ask of no choice",
            ),
            (json!({"ask": {}}), "it says an ask of nothing"),
            (json!({"unanswered": "true"}), "it says the word as text"),
            (json!({"unanswered": 1}), "it says the word as a count"),
            (
                json!({"unanswered": false}),
                "it says it did not go unanswered",
            ),
            (json!({"kind": "question"}), "it is a question"),
        ] {
            assert_eq!(
                served(&mark(&more))["rings"],
                json!(true),
                "whether it rings where {why}"
            );
        }
        assert_eq!(
            served(&mark(&json!({"kind": "blocked"})))["rings"],
            json!(false),
            "whether a run that ended blocked rings, which it never did"
        );
    }
}
