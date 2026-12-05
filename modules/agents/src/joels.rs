//! What of a session's is truly Joel's: who has something he can do now
//! (`JoelCan`), and whether the one want its presence leads with is his to
//! answer (`asks_joel`), which the row and how a session stands read
//! through `Session::asks`, and the want records read bare. Ported from the shell's
//! Waiting.js, whose cases these tests carry; apart from session.rs since
//! the rule changes with the kinds of want, not with a session's record.

use std::collections::HashSet;

use serde_json::Value;

use crate::session::is_set;

/// Who has something Joel can do now, by every name a session's presence
/// might give them: a quest, or a session's own address (Waiting.standing).
#[derive(Debug, Default)]
pub struct JoelCan(pub HashSet<String>);

impl JoelCan {
    pub fn contains(&self, name: &str) -> bool {
        self.0.contains(name)
    }

    /// Who has something Joel can do now, from the to-do daemon's
    /// records (modules/to-do), which judge each to-do `now`, `later` or
    /// `done`: each one now names its quest, the address the harness
    /// keeps its file by (the quest's id's last part), and its owner's.
    pub fn from_to_dos<'a>(records: impl IntoIterator<Item = &'a Value>) -> Self {
        let mut names = HashSet::new();
        for record in records {
            if record.get("state").and_then(Value::as_str) != Some("now") {
                continue;
            }
            let said = |field| record.pointer(field).and_then(Value::as_str);
            if let Some(quest) = said("/item/quest").filter(|quest| !quest.is_empty()) {
                names.insert(quest.to_owned());
                names.insert(quest.rsplit('-').next().unwrap_or(quest).to_uppercase());
            }
            if let Some(owner) = said("/item/owner/address") {
                names.insert(owner.to_owned());
            }
        }
        Self(names)
    }
}

/// The kind of want a secret ask is, as the harness says it and mycelium's
/// node reads it. A miss falls to the kinds that are Joel's, and the want
/// would be served whole, the item it names and the command it's for drawn
/// in Needs You, a shared screen included. So a check holds this line, the
/// shell's and the locked node's to one spelling (checks.nix).
const SECRET_ASK: &str = "secret-ask";

/// Whether a session's want is truly on Joel (the shell's Waiting.asksJoel). A yes it
/// waits for, or a run stuck without him, only his keys answer. An action
/// stands only while its quest, or the session itself, has something he
/// can do now (`joel_can`), since a presence mirrors every item it keeps,
/// ready or not. A question from a session another orchestrates is put
/// to its orchestrator, who brings Joel what's his. A secret a session
/// asks for is never his as a want: the ask itself is put to him where his
/// yes releases it, a session here's as one of For You's things to do
/// (modules/secret-asks' Asks.qml) and one on another machine's by a node
/// given a command for it (mycelium's `--secret-asks-with`, which this
/// tree passes to no node yet). Its want beside that would ask him twice,
/// with no answer here that releases anything; where neither is set up,
/// the session's drawer alone says what it waits for. The harness keeps
/// the kind out of the one want a presence leads with; were one to lead
/// with it, what else the session asks would wait unseen behind it.
pub fn asks_joel(presence: Option<&Value>, joel_can: &JoelCan) -> bool {
    let Some(presence) = presence else {
        return false;
    };
    let Some(wants) = presence.get("wants").filter(|wants| is_set(wants)) else {
        return false;
    };
    let names = |field| {
        presence
            .get(field)
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
    };
    match wants.get("kind").and_then(Value::as_str) {
        Some("action") => names("owns")
            .chain(names("addresses"))
            .any(|name| joel_can.contains(name)),
        Some("question") => {
            let orchestrator = presence
                .get("orchestratedBy")
                .and_then(Value::as_str)
                .unwrap_or("");
            orchestrator.is_empty() || names("addresses").any(|address| address == orchestrator)
        }
        Some(SECRET_ASK) => false,
        _ => true,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn can(names: &[&str]) -> JoelCan {
        JoelCan(names.iter().map(|name| (*name).to_owned()).collect())
    }

    #[test]
    fn an_action_is_joels_only_while_he_can_do_it_now() {
        let presence = json!({"wants": {"kind": "action"}, "owns": ["QEST-A"], "addresses": ["P"]});
        assert!(
            asks_joel(Some(&presence), &can(&["QEST-A"])),
            "its quest has his item"
        );
        assert!(
            asks_joel(Some(&presence), &can(&["P"])),
            "the session itself has"
        );
        assert!(
            !asks_joel(Some(&presence), &can(&["QEST-B"])),
            "another's isn't his"
        );
    }

    #[test]
    fn joel_can_act_for_each_to_do_now_by_its_quest_and_owner() {
        let records = [
            json!({"state": "now", "item": {"quest": "QEST-20261106-reef01"}}),
            json!({"state": "now", "item": {"quest": "slack", "owner": {"address": "P"}}}),
            json!({"state": "later", "item": {"quest": "QEST-B"}}),
            json!({"kind": "look", "state": "waiting"}),
        ];
        let can = JoelCan::from_to_dos(&records);
        for name in ["QEST-20261106-reef01", "REEF01", "slack", "SLACK", "P"] {
            assert!(can.contains(name), "{name} has something now");
        }
        assert!(!can.contains("QEST-B"), "one for later isn't now");
    }

    #[test]
    fn a_question_is_joels_only_from_one_none_orchestrates() {
        let asked = |orchestrator: Value| {
            let presence = json!({"wants": {"kind": "question"}, "addresses": ["P"],
                "orchestratedBy": orchestrator});
            asks_joel(Some(&presence), &can(&[]))
        };
        assert!(asked(Value::Null), "an orchestrator's own");
        assert!(asked(json!("P")), "one orchestrating itself");
        assert!(!asked(json!("O")), "put to its orchestrator");
    }

    #[test]
    fn a_yes_or_a_stuck_run_is_always_joels_and_no_want_never() {
        let yes = json!({"wants": {"kind": "approval"}, "orchestratedBy": "O"});
        assert!(asks_joel(Some(&yes), &can(&[])), "a yes is always Joel's");
        let stuck = json!({"wants": {"kind": "blocked"}, "orchestratedBy": "O"});
        assert!(asks_joel(Some(&stuck), &can(&[])), "as is a run stuck");
        assert!(
            !asks_joel(Some(&json!({"wants": null})), &can(&[])),
            "no want asks nothing"
        );
        assert!(!asks_joel(None, &can(&["P"])), "no record asks nothing");
    }

    #[test]
    fn a_secret_asked_for_is_never_joels_here_whoever_asks_it() {
        // The want as mycelium's node reads it (src/node/secret_asks.rs).
        let wants = json!({"kind": "secret-ask", "id": "secret-ask@2026-12-04T21:00:00Z",
            "since": "2026-12-04T21:00:00Z", "said": "a secret for gh",
            "asked": r#"{"kind":"secret-ask","item":"op://v/i/f","argv":["gh"]}"#});
        let own = json!({"wants": wants, "addresses": ["P"], "owns": ["QEST-A"]});
        assert!(
            !asks_joel(Some(&own), &can(&["P", "QEST-A"])),
            "an orchestrator's own, with something he can do now, still isn't asked here"
        );
        let led = json!({"wants": wants, "addresses": ["P"], "orchestratedBy": "O"});
        assert!(
            !asks_joel(Some(&led), &can(&["P"])),
            "nor is one another leads, with something of its own he can do now"
        );
        let unknown = json!({"wants": {"kind": "secret_ask"}, "addresses": ["P"]});
        assert!(
            asks_joel(Some(&unknown), &can(&[])),
            "a kind named nowhere here, this one misspelt, is still his"
        );
    }
}
