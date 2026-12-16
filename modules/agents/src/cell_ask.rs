//! A cell's ask said whole: since when it has asked, the parts it says
//! apart, and that a line of his has reached it.
//!
//! A session puts a question to its person as a line, and its harness
//! says three things beside it in its want. `firstSince`: when it first
//! asked, where his own line ended a question and it asked the same
//! again; a row aged from the asking again read minutes old on a
//! question he had left for hours. `parts`: what led to the question,
//! the options, the one it would choose and what it holds up, each one
//! line; the cell's drawer said its line and none of them, so he opened
//! the session to read what he was choosing between. `writtenTo`: when
//! a line of his own reached the session, until its reply settles the
//! ask; the cell still read as needing him while it worked on what he
//! had just said.
//!
//! Each is read by the one function For You's record of a want is made
//! with (`wants.rs`), so a cell's row and his pile never read a want two
//! ways. What the shell alone knows, an answer of his put and not yet
//! taken, is not read here: a cell he answered from the launcher counts
//! as needing him until its session says his line came.

use serde_json::{Value, json};

use crate::realm::{Cell, Realm};
use crate::said::Said;
use crate::session::{Session, is_set};
use crate::standing::Standing;
use crate::{clock, joels, wants};

/// The parts an ask says apart, in the order a drawer says them, each
/// with the thing its fact is named by.
const PARTS: [(&str, &str); 4] = [
    ("ledTo", "ask-led-to"),
    ("options", "ask-options"),
    ("recommended", "ask-choice"),
    ("holdsUp", "ask-holds-up"),
];

/// The thing a drawer's fact of what a cell needs him for is named by.
const ASKS: &str = "wants";

/// What the session wants, where its presence says a want.
fn wanted(session: Session<'_>) -> Option<&Value> {
    session
        .presence()?
        .get("wants")
        .filter(|wants| is_set(wants))
}

/// Since when the session has asked what it asks, in milliseconds:
/// when it first asked where it says it asks the same again
/// (`wants::first_since`), else when this asking began. None where it
/// says neither.
#[must_use]
pub fn since(session: Session) -> Option<i64> {
    let wants = wanted(session)?;
    let first = wants::first_since(wants).map(|first| json!(first));
    let first = first.as_ref().and_then(clock::ms_of);
    first.or_else(|| wants.get("since").and_then(clock::ms_of))
}

/// Whether a line of his own has reached the session about what it
/// asks and its reply hasn't settled the ask yet (`wants::written_to`):
/// the ask waits on the session then, not on him.
#[must_use]
pub fn written_to(session: Session) -> bool {
    wanted(session).is_some_and(|wants| wants::written_to(wants).is_some())
}

/// What the row of a cell he has written to notes: that he wrote and
/// when, a moment the shell words, never one ahead of the realm's. None
/// for a cell he hasn't written to, and none for one that ended or is
/// out of reach, whose want is from before.
#[must_use]
pub fn note(realm: &Realm, cell: &Cell) -> Option<Vec<Value>> {
    if matches!(cell.stands, Standing::Ended | Standing::Unreachable) {
        return None;
    }
    let came = json!(wants::written_to(wanted(cell.session)?)?);
    let at = clock::ms_of(&came)?.min(realm.now_ms);
    let said = realm.inputs.words.cells.word("writtenTo");
    Some(vec![json!({"said": said, "at": at, "as": "moment"})])
}

/// Lays the parts the session's ask says apart in the drawer `drawn`,
/// a cell's as the mycelium's places say one: each a fact of its own
/// words, straight after what the cell needs him for, and first where
/// the drawer says no such fact. A part the ask doesn't say has no
/// fact. An ask for a secret says none here, as it says no line.
pub fn laid(drawn: &mut Value, session: Session, names: &Said) {
    let asked = wanted(session).filter(|wants| !joels::asks_a_secret(wants));
    let Some(parts) = asked.and_then(wants::parts::parts) else {
        return;
    };
    let said = PARTS.iter().filter_map(|(part, named)| {
        let said = parts[part].as_str()?;
        Some(json!({"name": names.word(named), "said": said, "words": true}))
    });
    if let Some(facts) = drawn["facts"].as_array_mut() {
        let asks = names.word(ASKS);
        let asks = facts.iter().position(|fact| fact["name"] == asks);
        let after = asks.map_or(0, |at| at + 1);
        facts.splice(after..after, said);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contract;

    /// The contract's realm, the want of its cell REEF01 changed: it
    /// asks him a question since 11:29, half an hour before noon.
    fn asking(change: impl FnOnce(&mut Value)) -> crate::inputs::Inputs {
        contract::inputs_but(|realm| change(&mut realm["session"]["s-reef01"]["presence"]["wants"]))
    }

    /// What `inputs` make of REEF01: its page's Standing row, its row
    /// on the page of the cell it talks with, and its drawer.
    fn made(inputs: &crate::inputs::Inputs) -> [Value; 3] {
        let drawer = "drawer:cell:REEF01";
        let page = contract::made_of(inputs, "cell/REEF01", &[drawer]);
        let beside = contract::made_of(inputs, "cell/TIDE01", &[]);
        [
            page["row:cell/REEF01:standing"]["row"].clone(),
            beside["row:cell/TIDE01:cell:REEF01"]["row"].clone(),
            page[drawer]["drawer"].clone(),
        ]
    }

    /// The moment `text` says, in milliseconds.
    fn ms(text: &str) -> i64 {
        clock::ms_of(&json!(text)).expect("a time")
    }

    /// Since when a row's side says it has stood as it does.
    fn lasted(row: &Value) -> Option<i64> {
        let side = row["side"].as_array()?;
        let lasted = side.iter().find(|item| item["as"] == "lasted")?;
        lasted["at"].as_i64()
    }

    #[test]
    fn an_ask_asked_again_ages_from_when_it_was_first_asked_on_every_row() {
        let (began, first) = ("2026-12-14T11:29:00.000Z", "2026-12-14T08:05:00.000Z");
        let ages = |inputs: &crate::inputs::Inputs| {
            let [standing, row, _] = made(inputs);
            (lasted(&standing), lasted(&row))
        };
        assert_eq!(
            ages(&asking(|wants| wants["firstSince"] = json!(first))),
            (Some(ms(first)), Some(ms(first))),
            "its page's Standing row and its row beside another cell, both from the first asking"
        );
        let plain = [
            contract::inputs(),
            asking(|wants| wants["firstSince"] = json!("2026-12-14T11:40:00.000Z")),
            asking(|wants| wants["firstSince"] = json!("this morning")),
            asking(|wants| {
                wants["firstSince"] = json!(first);
                wants["kind"] = json!("approval");
            }),
        ];
        for inputs in &plain {
            assert_eq!(
                ages(inputs),
                (Some(ms(began)), Some(ms(began))),
                "none said, one later than this asking, words that are no time, and one on a \
                 want that is no question each age from this asking"
            );
        }
    }

    /// The names of a drawer's facts.
    fn names(drawer: &Value) -> Vec<String> {
        let facts = drawer["facts"].as_array();
        let name = |fact: &Value| fact["name"].as_str().unwrap_or_default().to_owned();
        facts.into_iter().flatten().map(name).collect()
    }

    #[test]
    fn a_drawer_says_each_part_of_an_ask_on_its_own_line_after_what_it_asks() {
        let parts = json!({"ledTo": "The gauge reads a foot over the almanac.",
            "options": "Tonight: lands on the ebb. Tomorrow: waits a tide.",
            "recommended": "Tonight.", "holdsUp": "The neap tides' table."});
        let [_, _, whole] = made(&asking(|wants| wants["parts"] = parts.clone()));
        assert_eq!(
            whole["facts"].as_array().map(|facts| &facts[..5]),
            Some(
                &[
                    json!({"name": "Needs You For",
                        "said": "land the survey tonight, or wait for the tide"}),
                    json!({"name": "Led to It", "said": parts["ledTo"], "words": true}),
                    json!({"name": "Options", "said": parts["options"], "words": true}),
                    json!({"name": "Its Choice", "said": parts["recommended"], "words": true}),
                    json!({"name": "Holds Up", "said": parts["holdsUp"], "words": true}),
                ][..]
            ),
            "the four in the order a session says them, each its own words"
        );
        let [_, _, plain] = made(&contract::inputs());
        let [_, _, some] = made(&asking(|wants| {
            wants["parts"] = json!({"holdsUp": "The table.", "ledTo": 4, "options": " "});
        }));
        let [_, _, secret] = made(&asking(|wants| {
            wants["parts"] = parts.clone();
            wants["kind"] = json!("secret-ask");
        }));
        let after = |drawer: &Value| names(drawer).get(1).cloned();
        assert_eq!(
            (after(&some), after(&plain), after(&secret)),
            (Some("Holds Up".to_owned()), after(&plain), after(&plain)),
            "only a part that says something has a fact; an ask that says none, and one for a \
             secret, have the drawer they had"
        );
        assert!(
            !names(&plain).iter().any(|name| name.starts_with("Led")),
            "the contract's own ask says no part: {:?}",
            names(&plain)
        );
    }

    #[test]
    fn where_a_drawer_says_nothing_he_is_needed_for_the_parts_lead_its_facts() {
        let inputs = contract::inputs();
        let names = &inputs.words.names;
        let mut record = contract::realm()["session"]["s-reef01"].clone();
        record["presence"]["wants"]["parts"] = json!({"recommended": "Tonight."});
        let choice = json!({"name": "Its Choice", "said": "Tonight.", "words": true});
        let doing = json!({"name": "Doing", "said": "thinking"});
        let mut drawn = json!({"facts": [doing]});
        laid(&mut drawn, Session(&record), names);
        assert_eq!(
            drawn,
            json!({"facts": [choice, doing]}),
            "ahead of what else it says, with no fact of what it needs him for to follow"
        );
    }

    #[test]
    fn a_cell_he_has_written_to_needs_him_no_longer_and_its_rows_say_he_wrote() {
        let came = "2026-12-14T11:50:00.000Z";
        let written = asking(|wants| wants["writtenTo"] = json!(came));
        let [standing, row, _] = made(&written);
        let note = json!([{"said": "written to {time} \u{b7} waiting for its reply",
            "at": ms(came), "as": "moment"}]);
        assert_eq!(
            (&standing["note"], &row["note"]),
            (&note, &note),
            "its page's Standing row and its row beside another cell note when his line came"
        );
        let stands = |row: &Value| row["side"][0]["said"].clone();
        assert_eq!(
            (stands(&standing), stands(&row)),
            (json!("quiet"), json!("quiet")),
            "it waits on its own reply, so it stands as a cell that asks nothing"
        );
        let cells = |inputs: &crate::inputs::Inputs| {
            let top = contract::made_of(inputs, "mycelium", &[]);
            top["row:mycelium:cells"]["row"]["side"][0]["said"].clone()
        };
        assert_eq!(
            (cells(&contract::inputs()), cells(&written)),
            (json!("2 need you"), json!("1 needs you")),
            "and the mycelium counts one fewer that needs him"
        );
        let stuck = contract::inputs_but(|realm| {
            let presence = &mut realm["session"]["s-reef01"]["presence"];
            presence["wants"]["writtenTo"] = json!(came);
            presence["waits"] = json!([{"job": "j7", "label": "cargo test",
                "until": "2026-12-14T11:53:00.000Z"}]);
        });
        let [_, row, _] = made(&stuck);
        assert_eq!(
            row["note"][0],
            json!({"said": "past its time"}),
            "what holds a stuck cell is noted ahead of his line to it"
        );
    }

    #[test]
    fn only_a_question_that_says_a_time_he_wrote_at_is_taken_as_written_to() {
        let needs = |inputs: &crate::inputs::Inputs| {
            let [standing, row, _] = made(inputs);
            let asks = json!([{"said": "land the survey tonight, or wait for the tide"}]);
            (
                standing["side"][0]["said"] == "needs you" && standing.get("note").is_none(),
                row["note"] == asks,
            )
        };
        let unwritten = [
            contract::inputs(),
            asking(|wants| wants["writtenTo"] = json!("just now")),
            asking(|wants| wants["writtenTo"] = json!(true)),
            asking(|wants| {
                wants["writtenTo"] = json!("2026-12-14T11:50:00.000Z");
                wants["kind"] = json!("approval");
            }),
        ];
        for inputs in &unwritten {
            assert_eq!(
                needs(inputs),
                (true, true),
                "none said, words that are no time, no text, and a want that is no question \
                 each still need him, their rows noting what they ask"
            );
        }
        let ahead = asking(|wants| wants["writtenTo"] = json!("2026-12-14T12:30:00.000Z"));
        let [standing, _, _] = made(&ahead);
        assert_eq!(
            standing["note"][0]["at"],
            json!(contract::now_ms()),
            "a line said to have come ahead of the clock is noted at the realm's moment"
        );
    }

    #[test]
    fn a_cell_out_of_reach_or_ended_notes_no_line_of_his() {
        let gone = contract::inputs_but(|realm| {
            for id in ["s-dory01", "s-oldc01"] {
                realm["session"][id]["presence"]["wants"] = json!({"kind": "question",
                    "said": "which way?", "since": "2026-12-14T09:00:00.000Z",
                    "writtenTo": "2026-12-14T09:30:00.000Z"});
            }
        });
        for address in ["DORY01", "OLDC01"] {
            let place = format!("cell/{address}");
            let page = contract::made_of(&gone, &place, &[]);
            let standing = &page[&format!("row:{place}:standing")]["row"];
            assert_eq!(
                standing.get("note"),
                None,
                "{address}'s want is from before, so its page says nothing of his line"
            );
        }
    }
}
