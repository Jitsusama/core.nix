//! The talks Joel has had with a session, folded from the node's `talk`
//! records as the harness writes their lines: his words, the last stage
//! each reached (delivered, reading, replying, replied, not delivered),
//! the reply, and what came of it. A cell's row and drawer say one still
//! on its way (`cell_row.rs`), and what a cell answered him is read from
//! the same lines (`answered.rs`).

use std::collections::HashMap;

use serde_json::Value;

use crate::receipts;

/// One talk folded from its lines, as the harness's talk.ts writes them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Talk {
    pub id: String,
    /// When it was delivered, as its line says it, so the newest sorts last
    /// as text.
    pub at: String,
    /// What Joel said.
    pub words: String,
    /// The last stage it reached.
    pub stage: String,
    /// What it's read after, while it's reading.
    pub after: String,
    pub reply: String,
    /// Why it wasn't delivered.
    pub why: String,
    /// What came of it.
    pub came: String,
}

/// One talk record's lines folded into what its rows say.
pub fn folded(record: &Value) -> Talk {
    let mut talk = Talk {
        id: text(&record["id"]),
        ..Talk::default()
    };
    for line in record["lines"].as_array().into_iter().flatten() {
        let stage = line["stage"].as_str().unwrap_or("");
        match stage {
            "delivered" => {
                if line["at"].is_string() {
                    talk.at = text(&line["at"]);
                }
                said_alone(line["text"].as_str().unwrap_or("")).clone_into(&mut talk.words);
            }
            "reading" => talk.after = text(&line["after"]),
            "replying" | "replied" => {
                if line["text"].is_string() {
                    talk.reply = text(&line["text"]);
                }
            }
            "failed" => talk.why = text(&line["why"]),
            // What came of it is said beside how it went, never as it.
            "came" => {
                talk.came = text(&line["what"]);
                continue;
            }
            _ => {}
        }
        if !stage.is_empty() {
            stage.clone_into(&mut talk.stage);
        }
    }
    talk
}

/// Each session's talks that said something, by its address in capitals,
/// the newest first. An answer's record is none of them, by its id,
/// whatever text its lines carry (`receipts`).
pub fn by_address<'a>(records: impl Iterator<Item = &'a Value>) -> HashMap<String, Vec<Talk>> {
    let mut by: HashMap<String, Vec<Talk>> = HashMap::new();
    for record in records {
        let talk = folded(record);
        if talk.words.is_empty() || receipts::is_answers(&talk.id) {
            continue;
        }
        by.entry(text(&record["address"]).to_uppercase())
            .or_default()
            .push(talk);
    }
    for talks in by.values_mut() {
        talks.sort_by(|a, b| b.at.cmp(&a.at));
    }
    by
}

/// The heading Super+S's line puts what goes with Joel's words under, after
/// a blank line (TalkLine.js's ATTACHED): a word of the protocol between the
/// line and the void, so it's matched as written.
const ATTACHED: &str = "\n\nAttached:";

/// What Joel said in a delivered line, without what the line attached to
/// it: the window, tab or copy it went with is the void's to read, never
/// his words, which a talk's name, You Said and You Asked show.
pub fn said_alone(delivered: &str) -> &str {
    delivered
        .split_once(ATTACHED)
        .map_or(delivered, |(said, _)| said)
        .trim_end()
}

fn text(value: &Value) -> String {
    value.as_str().unwrap_or("").to_owned()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn record(address: &str, id: &str, lines: &Value) -> Value {
        json!({"address": address, "id": id, "lines": lines})
    }

    #[test]
    fn a_talk_is_folded_from_its_lines_as_the_harness_writes_them() {
        let talk = folded(&record(
            "light",
            "t1",
            &json!([
                {"at": "2026-10-26T04:00:00Z", "stage": "delivered", "text": "keep watch"},
                {"stage": "reading", "after": "a turn"},
                {"stage": "replying", "text": "Watch"},
                {"at": "2026-10-26T04:00:05Z", "stage": "replied", "text": "Watching."},
                {"stage": "came", "what": "a lamp lit"},
                {"stage": "a stage to come"}
            ]),
        ));
        assert_eq!(
            talk,
            Talk {
                id: "t1".into(),
                at: "2026-10-26T04:00:00Z".into(),
                words: "keep watch".into(),
                stage: "a stage to come".into(),
                after: "a turn".into(),
                reply: "Watching.".into(),
                why: String::new(),
                came: "a lamp lit".into(),
            },
            "each line in turn, what came beside how it went"
        );
    }

    #[test]
    fn what_joel_said_is_his_words_without_what_the_line_attached() {
        let talk = folded(&record(
            "light",
            "t1",
            &json!([{"stage": "delivered",
                "text": "keep watch\n\nAttached:\n- window: kitty: ~/src\n- clipboard: lamp"}]),
        ));
        assert_eq!(
            talk.words, "keep watch",
            "only what he said, never the window it went with"
        );
    }

    #[test]
    fn each_sessions_talks_are_its_newest_first_and_only_those_that_said_something() {
        let said = |at: &str| json!([{"at": at, "stage": "delivered", "text": "words"}]);
        let records = [
            record("light", "old", &said("2026-10-26T01:00:00Z")),
            record("LIGHT", "new", &said("2026-10-26T02:00:00Z")),
            record(
                "light",
                "empty",
                &json!([{"stage": "delivered", "text": ""}]),
            ),
            record("reef", "r", &said("2026-10-26T03:00:00Z")),
            // An answer's record, were its lines ever to carry text, is still no talk.
            record("light", "answer-7-1", &said("2026-10-26T04:00:00Z")),
            record("skiff", "answer-7-2", &said("2026-10-26T05:00:00Z")),
        ];
        let by = by_address(records.iter());
        assert!(
            !by.contains_key("SKIFF"),
            "a session with an answer's record alone has no talks: {:?}",
            by.keys().collect::<Vec<_>>()
        );
        let ids = |address: &str| -> Vec<String> {
            by[address].iter().map(|talk| talk.id.clone()).collect()
        };
        assert_eq!(
            ids("LIGHT"),
            ["new", "old"],
            "by address in capitals, newest first"
        );
        assert_eq!(ids("REEF"), ["r"], "each session its own");
    }
}
