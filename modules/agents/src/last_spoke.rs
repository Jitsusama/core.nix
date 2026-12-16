//! When Joel last wrote in a cell, said on its drawer as Last Spoke.
//!
//! A session's harness keeps the moment of his last own line in its
//! presence as `spoken_at`: moved only as he writes, kept through a
//! reload, a park and a move to another machine, and absent where he
//! never wrote. A harness of before it says no such key either, and
//! the two can't be told apart, so a cell that says none has no such
//! fact: "never" would be said of cells he spoke to an hour ago.
//!
//! The drawer's glance is read top down to recognise a cell: what it
//! needs him for or is doing, then when he last spoke to it, then what
//! it waits on, landed and spent. So the fact goes ahead of the first
//! of those later places among the glance's facts. Where an ask at
//! length took the glance, those places lead the fold and the fact
//! leads them there, so what it needs him for still stands alone over
//! its ask. That is known by a place in the fold that folds no other
//! way; one asking at length that says none of the three has the fact
//! in its glance, a second line over an ask that has room for it.

use serde_json::{Value, json};

use crate::clock;
use crate::said::Said;
use crate::session::Session;

/// The thing the fact is named by, among the launcher's names.
const NAMED: &str = "last-spoke";

/// The places of a drawer that come after it, by the things they are
/// named by.
const LATER: [&str; 6] = [
    "waits-on",
    "last-landing",
    "last-turn",
    "spent",
    "context",
    "machine",
];

/// Those of them that are in a drawer's fold only where an ask at
/// length took its glance: a last turn, a landing it recorded and its
/// machine are folded at rest too.
const GAVE_WAY: [&str; 3] = ["waits-on", "spent", "context"];

/// When he last wrote in `session`, in milliseconds since 1970, as its
/// presence says it. None where it says no moment, or one ahead of the
/// clock: a presence is a file its session writes, and a time to come
/// is no time he spoke.
#[must_use]
pub fn at(session: Session, now_ms: i64) -> Option<i64> {
    let said = session.presence()?.get("spoken_at")?;
    clock::ms_of(said).filter(|at| *at <= now_ms)
}

/// Lays the fact that he last spoke at `at` in the drawer `drawn`, a
/// cell's as the mycelium's places say one: ahead of the first later
/// place among its facts, or among its fold where its glance gave way,
/// and last where none stands there. The shell words the moment, as it
/// does every clock.
pub fn laid(drawn: &mut Value, names: &Said, at: i64) {
    let fact = json!({"name": names.word(NAMED), "said": "{time}", "at": at, "as": "moment"});
    let first = |part: &Value, among: &[&str]| {
        let later = |fact: &Value| among.iter().any(|id| fact["name"] == names.word(id));
        part.as_array()?.iter().position(later)
    };
    let gave_way = first(&drawn["nerd"], &GAVE_WAY).is_some();
    let part = if gave_way { "nerd" } else { "facts" };
    let before = first(&drawn[part], &LATER);
    if let Some(facts) = drawn[part].as_array_mut() {
        facts.insert(before.unwrap_or(facts.len()), fact);
    } else {
        drawn[part] = json!([fact]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contract;

    /// The names of the facts of the drawer of the cell at `address`
    /// as `inputs` make it, and its fact of when he last spoke.
    fn drawn(inputs: &crate::inputs::Inputs, address: &str) -> (Vec<String>, Value) {
        let key = format!("drawer:cell:{address}");
        let place = format!("cell/{address}");
        let made = contract::made_of(inputs, &place, &[key.as_str()]);
        let facts = made[&key]["drawer"]["facts"].as_array().expect("its facts");
        let name = |fact: &Value| fact["name"].as_str().unwrap_or_default().to_owned();
        let spoke = facts.iter().find(|fact| fact["name"] == "Last Spoke");
        (
            facts.iter().map(name).collect(),
            spoke.cloned().unwrap_or_default(),
        )
    }

    /// The contract's realm, the session `id` saying he last spoke at
    /// `said`.
    fn spoken(id: &str, said: Value) -> crate::inputs::Inputs {
        contract::inputs_but(|realm| realm["session"][id]["presence"]["spoken_at"] = said)
    }

    #[test]
    fn when_he_last_spoke_stands_under_what_a_cell_is_doing_as_a_moment() {
        let at = contract::now_ms() - 20 * 60_000;
        let (names, fact) = drawn(&spoken("s-tide01", json!(clock::text_of(at))), "TIDE01");
        assert_eq!(
            (names, fact),
            (
                ["Doing", "Last Spoke", "Spent Today", "Context", "Machine"]
                    .map(str::to_owned)
                    .to_vec(),
                json!({"name": "Last Spoke", "said": "{time}", "at": at, "as": "moment"})
            ),
            "a harness's text of twenty minutes ago, said as a moment the shell words"
        );
        let (answered, _) = drawn(&spoken("s-kelp01", json!(at)), "KELP01");
        assert_eq!(
            answered,
            [
                "You Asked",
                "Its Answer",
                "Last Spoke",
                "Spent Today",
                "Context",
                "Machine"
            ],
            "a talk with it still leads; a count of milliseconds is read as text is"
        );
    }

    #[test]
    fn a_cell_that_says_no_moment_he_spoke_or_one_to_come_has_no_such_fact() {
        let now = contract::now_ms();
        // The contract's own cell says a moment, which is taken out here.
        let silent = contract::inputs_but(|realm| {
            let presence = realm["session"]["s-tide01"]["presence"].as_object_mut();
            presence.expect("its presence").remove("spoken_at");
        });
        let unsaid = [
            silent,
            spoken("s-tide01", json!("yesterday")),
            spoken("s-tide01", Value::Null),
            spoken("s-tide01", json!(now + 1)),
        ];
        let base = ["Doing", "Spent Today", "Context", "Machine"];
        assert_eq!(
            unsaid.map(|inputs| drawn(&inputs, "TIDE01").0),
            [base; 4].map(|names| names.map(str::to_owned).to_vec()),
            "none said, words that are no time, nothing, and a moment ahead of the clock"
        );
        let (names, _) = drawn(&spoken("s-tide01", json!(now)), "TIDE01");
        assert_eq!(
            names.get(1).map(String::as_str),
            Some("Last Spoke"),
            "this very moment is no time to come"
        );
    }

    /// A fact of that name, as a drawer says one.
    fn said(name: &str) -> Value {
        json!({"name": name, "said": "a word"})
    }

    /// The fact that he last spoke at the seventh millisecond.
    fn spoke() -> Value {
        json!({"name": "Last Spoke", "said": "{time}", "at": 7, "as": "moment"})
    }

    #[test]
    fn in_a_glance_it_goes_ahead_of_each_later_place_and_last_where_none_stands() {
        let inputs = contract::inputs();
        let names = &inputs.words.names;
        let doing = said("Doing");
        // What a drawer folds at rest, which says nothing of its glance.
        let fold = json!([said("Last Turn"), said("Last Landing"), said("Machine")]);
        let later = [
            "Waiting On",
            "Last Landing",
            "Last Turn",
            "Spent Today",
            "Context",
            "Machine",
        ];
        for later in later {
            let mut drawn = json!({"facts": [doing, said(later), said("Host")], "nerd": fold});
            laid(&mut drawn, names, 7);
            assert_eq!(
                drawn,
                json!({"facts": [doing, spoke(), said(later), said("Host")], "nerd": fold}),
                "ahead of {later} in the glance, the fold as it was"
            );
        }
        let mut bare = json!({"facts": [doing], "nerd": fold});
        laid(&mut bare, names, 7);
        let mut empty = json!({"title": "Tide Tables"});
        laid(&mut empty, names, 7);
        assert_eq!(
            (bare, empty),
            (
                json!({"facts": [doing, spoke()], "nerd": fold}),
                json!({"title": "Tide Tables", "facts": [spoke()]})
            ),
            "last of a glance no later place stands in; alone where a drawer says no fact"
        );
    }

    #[test]
    fn where_an_ask_took_the_glance_it_leads_the_places_that_gave_way_in_the_fold() {
        let inputs = contract::inputs();
        let names = &inputs.words.names;
        let (asks, talk, machine) = (said("Needs You For"), said("You Asked"), said("Machine"));
        for gave in ["Waiting On", "Spent Today", "Context"] {
            let mut drawn = json!({"facts": [asks], "nerd": [talk, said(gave), machine]});
            laid(&mut drawn, names, 7);
            assert_eq!(
                drawn,
                json!({"facts": [asks], "nerd": [talk, spoke(), said(gave), machine]}),
                "{gave} is folded only by giving way, so the fact leads it there"
            );
        }
        let (doing, landed, context) = (said("Doing"), said("Last Landing"), said("Context"));
        let mut wordless = json!({"facts": [], "nerd": [talk, doing, landed, context]});
        laid(&mut wordless, names, 7);
        assert_eq!(
            wordless,
            json!({"facts": [], "nerd": [talk, doing, spoke(), landed, context]}),
            "where the first place gave way too it still follows what the cell is doing"
        );
    }
}
