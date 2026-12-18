//! What the daemon serves, record by record, in the launcher's one form
//! for every daemon's rows (Y2YBTS's ready-rows.md): one kind, `row`, each
//! record keyed `row:quests:<id>` with the row's fields under `row`,
//! placed by a spaced `order` the shell never sorts, and how many are
//! open a record of its own kind, `summary`, read by its key. What only
//! Quests reads, what its acts and facts need, is under the row's `held`.
//! Each making is held against the last by ready-rows' `Kept`, so a
//! change sends only the records that read differently and the keys gone:
//! a list the harness writes again, every quest told anew, sends nothing.
//! Only the open quests' rows are served: an ended one's is made beside
//! them, kept for a search to find and answer with (search.rs), so the
//! shell holds 230 of Joel's 1,237 quests rather than all of them, whose
//! rows were 1.6 MB that every collection of its heap walked (2026-11-13).

use std::collections::{BTreeMap, BTreeSet};

use daemon_serve::watch::Held;
use ready_rows::time::{self, Form};
use serde_json::{Value, json};

use crate::holder::Holder;
use crate::order;
use crate::quest::{self, Quest};
use crate::stands::{self, Mission};
use crate::words::Words;

/// The launcher's place the rows are in.
pub const PLACE: &str = "quests";
/// The key of the record saying how many quests are open and driving.
pub const SUMMARY: &str = "summary:quests";

/// What every row is made from: the quests open and ended, by the node's
/// key, the session holding each, the folder at home and Quests' words.
/// Never the clock: a day is sent as its moment, for the shell to word.
pub struct Inputs<'a> {
    pub open: &'a Held,
    pub ended: &'a Held,
    pub holders: &'a BTreeMap<String, Holder>,
    pub home: &'a str,
    pub words: &'a Words,
}

/// Every quest once, the open one where a quest is in both lists, as it
/// ends or reopens, until both are written.
fn every<'a>(inputs: &Inputs<'a>) -> Vec<Quest<'a>> {
    let mut seen = BTreeSet::new();
    inputs
        .open
        .records()
        .chain(inputs.ended.records())
        .map(|(_, record)| Quest(record))
        .filter(|quest| seen.insert(quest.id()))
        .collect()
}

/// A quest's row in the launcher's form, not yet given its `order`.
fn row(
    quest: Quest,
    holder: Option<&Holder>,
    named: &BTreeMap<&str, &str>,
    inputs: &Inputs,
) -> Value {
    let open = quest.open();
    let touched = quest::moment(quest.updated());
    let said = |words: &str| (!words.is_empty()).then(|| json!({ "said": words }));
    // Its kind and priority are said in the hypha tool's words, as the
    // vocabulary gives them; what the row holds keeps the record's own.
    let kind_said = inputs.words.word("kind", quest.kind());
    let kind = (quest.kind() != "quest")
        .then_some(kind_said)
        .and_then(said);
    // An open quest says its priority; one ended, the day it was last
    // touched, as the shell's calendar says it; and one open that no
    // session works on, that and the day it last moved, in place of a
    // priority nobody holds it to.
    let unworked = quest.unworked().filter(|_| open).and_then(|unworked| {
        let key = if unworked.written {
            "unworked-written"
        } else {
            "unworked-taken"
        };
        let ms = quest::moment(unworked.moved)?;
        Some(time::said(ms, Form::Day, &inputs.words.fill(key, &[])))
    });
    let when = if open {
        unworked.or_else(|| said(inputs.words.word("priority", quest.priority())))
    } else {
        touched.map(|ms| time::at(ms, Form::Day))
    };
    let address = holder.and_then(|holder| said(holder.address.as_str()));
    // Where it stands, as the session holding it says, and what it is
    // for: that session's word of its mission before the record's own,
    // which is all one no session is on has. Only an open one stands
    // anywhere; one ended reads its summary, as it did.
    let standing = holder.filter(|_| open);
    let stood = standing.map(|holder| &holder.stands);
    let own = Mission::of(quest.0).filter(|_| open);
    let mission = stood
        .and_then(|stood| stood.mission.as_ref())
        .or(own.as_ref());
    let held_up =
        standing.and_then(|holder| stands::side(&holder.stands, holder.parked, inputs.words));
    let side: Vec<Value> = [kind, when, held_up, address]
        .into_iter()
        .flatten()
        .collect();
    let parent = named
        .get(quest.parent())
        .map(|name| json!({"id": quest.parent(), "name": name}));
    let session = holder.map(|holder| json!({"address": holder.address, "parked": holder.parked}));
    let held = json!({
        "id": quest.id(), "kind": quest.kind(), "status": quest.status(),
        "priority": quest.priority(), "updated": quest.updated(), "touched": touched,
        "folder": quest.folder(inputs.home), "open": open,
        "also": format!("{} {} {kind_said}", quest.id(), quest.kind()),
        "session": session, "parent": parent,
        "stands": stands::held(mission, stood),
    });
    json!({
        "key": format!("row:{PLACE}:{}", quest.id()), "thing": format!("quest:{}", quest.id()),
        "place": PLACE, "kind": "quest", "name": quest.name(), "glyph": quest.glyph(),
        "hue": "program", "side": side, "note": quest.id(),
        "reads": stands::reads(mission, stood, quest.summary(), inputs.words),
        "unfinished": open, "held": held,
    })
}

/// How many are open and how many of those drive, or that none is. One
/// no session works on is open still and drives nothing.
fn summary(quests: &[Quest], words: &Words) -> String {
    let open = quests.iter().filter(|quest| quest.open()).count();
    let driving = quests
        .iter()
        .filter(|quest| quest.open() && quest.priority() == "driving")
        .filter(|quest| quest.unworked().is_none())
        .count();
    match (open, driving) {
        (0, _) => words.fill("empty", &[]),
        (open, 0) => words.fill("open", &[("open", &open.to_string())]),
        (open, driving) => words.fill(
            "driving",
            &[
                ("open", &open.to_string()),
                ("driving", &driving.to_string()),
            ],
        ),
    }
}

/// One making: the rows served, the open quests', and those of the ended
/// ones, each in Quests' order, and the summary's words.
#[derive(Debug, Default)]
pub struct Made {
    pub open: Vec<Value>,
    pub ended: Vec<Value>,
    pub said: String,
}

/// Every row in Quests' order, open before ended, and the summary's words.
pub fn made(inputs: &Inputs) -> Made {
    let quests = every(inputs);
    let named: BTreeMap<&str, &str> = quests
        .iter()
        .map(|quest| (quest.id(), quest.name()))
        .collect();
    let (open, ended) = order::sorted(&quests)
        .into_iter()
        .map(|quest| row(quest, inputs.holders.get(quest.id()), &named, inputs))
        .partition(|row| row["unfinished"] == true);
    Made {
        open,
        ended,
        said: summary(&quests, inputs.words),
    }
}

/// One quest's row made alone, as [`made`] makes it and without its
/// `order`, for a making in which only its holder moved: `parent` is the
/// quest its record names as its parent, where there is one.
pub fn row_alone(quest: Quest, parent: Option<Quest>, inputs: &Inputs) -> Value {
    let named: BTreeMap<&str, &str> = parent
        .map(|parent| (parent.id(), parent.name()))
        .into_iter()
        .collect();
    row(quest, inputs.holders.get(quest.id()), &named, inputs)
}

/// The record saying how many quests are open, served beside the rows.
pub fn summary_record(said: &str) -> Value {
    json!({"key": SUMMARY, "kind": "summary", "summary": {"place": PLACE, "said": said}})
}

#[cfg(test)]
mod tests {
    use ready_rows::kept::Kept;

    use super::*;
    use crate::holder;

    fn listed(records: &[Value]) -> Held {
        let mut held = Held::default();
        held.took(&json!({"records": records}));
        held
    }

    fn quest(id: &str, fields: &Value) -> Value {
        let mut record = json!({"key": format!("quest:{id}"), "kind": "quest", "heard": 1,
            "id": id, "title": format!("Title {id}"), "quest.kind": "quest"});
        if let (Some(record), Some(fields)) = (record.as_object_mut(), fields.as_object()) {
            record.extend(fields.clone());
        }
        record
    }

    /// Every row made, open before ended, and the summary's words.
    fn making(open: &[Value], ended: &[Value], sessions: &[Value]) -> (Vec<Value>, String) {
        let made = made_of(open, ended, sessions);
        let rows = made.open.into_iter().chain(made.ended).collect();
        (rows, made.said)
    }

    fn made_of(open: &[Value], ended: &[Value], sessions: &[Value]) -> Made {
        let (open, ended) = (listed(open), listed(ended));
        let holders = holder::holders(sessions.iter());
        // The launcher's own words, so a case reads as Quests says it.
        let words = Words::from_vocabulary(include_str!("../../quickshell/launcher/words.json"))
            .expect("core's vocabulary reads");
        made(&Inputs {
            open: &open,
            ended: &ended,
            holders: &holders,
            home: "/home/joel",
            words: &words,
        })
    }

    #[test]
    fn a_row_says_its_kind_priority_and_session() {
        let open = [
            quest(
                "A",
                &json!({"status": "active", "priority": "driving", "rank": 1}),
            ),
            quest(
                "B",
                &json!({"quest.kind": "subquest", "parent": "A", "status": "active",
                "priority": "queued", "start": "/w"}),
            ),
        ];
        let sessions = [json!({"key": "session:S", "standing": "parked",
            "presence": {"addresses": ["S"], "owns": ["B"]}})];
        let (rows, said) = making(&open, &[], &sessions);
        assert_eq!(said, "2 open, 1 apical");
        let b = &rows[1];
        assert_eq!(b["key"], "row:quests:B");
        assert_eq!(b["thing"], "quest:B");
        assert_eq!(
            b["side"],
            json!([{"said": "ramus"}, {"said": "primordial"}])
        );
        assert_eq!(b["held"]["kind"], "subquest", "held as the record keeps it");
        assert_eq!(
            b["held"]["also"], "B subquest ramus",
            "found by either word"
        );
        assert_eq!(b["held"]["parent"], json!({"id": "A", "name": "Title A"}));
        assert_eq!(b["held"]["folder"], "/w");
        assert_eq!(
            rows[0]["held"]["folder"], "/home/joel",
            "home where none is said"
        );
        assert_eq!(
            b["held"]["session"],
            Value::Null,
            "a session only owning a hypha's id holds none"
        );
    }

    #[test]
    fn one_ended_says_its_day_and_one_loaded_its_session() {
        let open = [quest(
            "QEST-A",
            &json!({"status": "active", "priority": "bench"}),
        )];
        let ended = [quest(
            "QEST-E",
            &json!({"kind": "ended-quest", "status": "concluded", "updated": "2025-01-05"}),
        )];
        let sessions = [json!({"key": "session:S", "standing": "running",
            "presence": {"addresses": ["S"], "owns": ["QEST-A"], "quest": "QEST-A"}})];
        let (rows, said) = making(&open, &ended, &sessions);
        assert_eq!(said, "1 open");
        assert_eq!(
            rows[0]["side"],
            json!([{"said": "sclerotial"}, {"said": "S"}])
        );
        assert_eq!(
            rows[0]["held"]["session"],
            json!({"address": "S", "parked": false})
        );
        assert_eq!(
            rows[1]["side"],
            json!([{"at": 20_093 * 86_400_000_i64 + 43_200_000, "as": "day"}]),
            "its day as a moment, for the shell to word by its own calendar"
        );
        assert_eq!(rows[1]["held"]["touched"], rows[1]["side"][0]["at"]);
        assert_eq!(rows[1]["glyph"], "done");
        assert_eq!(rows[1]["unfinished"], false);
    }

    #[test]
    fn an_open_row_says_what_it_is_for_and_where_its_session_says_it_stands() {
        let mission = |purpose: &str| json!({"purpose": purpose, "end": {"when": "it reads"}});
        let open = [
            quest(
                "HELD",
                &json!({"status": "active", "priority": "driving", "summary": "A BRIEF.",
                    "mission": mission("The record's word")}),
            ),
            quest(
                "ALONE",
                &json!({"status": "active", "priority": "active", "summary": "A BRIEF.",
                    "mission": mission("Nobody is on it")}),
            ),
            quest(
                "BARE",
                &json!({"status": "active", "priority": "queued", "summary": "Its summary."}),
            ),
        ];
        let ended = [quest(
            "DONE",
            &json!({"status": "concluded", "summary": "What it was.",
                "mission": mission("Over")}),
        )];
        let sessions = [
            json!({"key": "session:S", "standing": "parked",
                "mission": mission("Its session's word"),
                "presence": {"addresses": ["S"], "quest": "HELD",
                    "strip": {"now": {"text": "Building the row", "at": "2026-12-18T05:00:00Z"},
                        "waitingOn": {"text": "the gate", "at": "2026-12-18T05:10:00Z"}}}}),
            json!({"key": "session:D", "standing": "parked",
                "presence": {"addresses": ["D"], "quest": "DONE",
                    "strip": {"now": {"text": "Closing", "at": "2026-12-18T05:00:00Z"}}}}),
        ];
        let (rows, _) = making(&open, &ended, &sessions);
        let waited = quest::moment("2026-12-18T05:10:00Z");
        assert_eq!(
            rows[0]["reads"], "Its session's word. Waiting on: the gate. Now: Building the row.",
            "its session's mission before its record's, then its strip"
        );
        assert_eq!(
            rows[0]["side"],
            json!([{"said": "apical"},
                {"at": waited, "as": "ago", "said": "waiting {time}"}, {"said": "S"}]),
            "that it waits, and since when, before who holds it"
        );
        assert_eq!(rows[0]["held"]["stands"]["doneWhen"], "it reads");
        assert_eq!(
            rows[0]["held"]["stands"]["waiting"],
            json!({"text": "the gate", "at": waited})
        );
        assert_eq!(
            rows[1]["reads"], "Nobody is on it.",
            "one no session is on still says what it is for"
        );
        assert_eq!(rows[1]["side"], json!([{"said": "vegetative"}]));
        assert_eq!(rows[1]["held"]["stands"]["now"], Value::Null);
        assert_eq!(
            rows[2]["reads"], "Its summary.",
            "one stating none, as before"
        );
        assert_eq!(rows[3]["key"], "row:quests:DONE");
        assert_eq!(
            rows[3]["reads"], "What it was.",
            "one ended stands nowhere, whatever a session still says"
        );
        assert_eq!(
            rows[3]["side"].as_array().map(Vec::len),
            Some(1),
            "its session alone"
        );
        assert_eq!(rows[3]["held"]["stands"]["purpose"], Value::Null);
    }

    #[test]
    fn one_no_session_works_on_says_so_and_when_it_last_moved_and_never_counts_as_driving() {
        let open = [
            quest(
                "WRITTEN",
                &json!({"status": "active", "priority": "driving", "rank": 1,
                    "leftBehind": {"on": "kestrel", "written": "2026-12-02T09:00:00Z",
                        "takenUp": "2026-12-01T09:00:00Z"}}),
            ),
            quest(
                "TAKEN",
                &json!({"quest.kind": "subquest", "status": "active", "priority": "driving",
                    "leftBehind": {"on": "kestrel", "takenUp": "2026-12-01T09:00:00Z"}}),
            ),
            quest(
                "DRIVEN",
                &json!({"status": "active", "priority": "driving"}),
            ),
        ];
        let (rows, said) = making(&open, &[], &[]);
        assert_eq!(said, "3 open, 1 apical", "still open, no longer apical");
        let keys: Vec<&Value> = rows.iter().map(|row| &row["key"]).collect();
        assert_eq!(
            keys,
            [
                "row:quests:DRIVEN",
                "row:quests:WRITTEN",
                "row:quests:TAKEN"
            ]
        );
        let day = 86_400_000_i64;
        assert_eq!(
            rows[1]["side"],
            json!([{"at": 20_789 * day + 9 * 3_600_000, "as": "day",
                "said": "no session on it · last written {time}"}]),
            "in place of its priority, its day for the shell to word"
        );
        assert_eq!(
            rows[2]["side"],
            json!([{"said": "ramus"}, {"at": 20_788 * day + 9 * 3_600_000, "as": "day",
                "said": "no session on it · taken up {time}"}]),
            "when it was taken up, where nothing says when it was last written"
        );
        assert_eq!(rows[1]["held"]["priority"], "driving", "its own stands");
    }

    #[test]
    fn a_quest_in_both_lists_is_the_open_one() {
        let open = [quest("A", &json!({"status": "active"}))];
        let ended = [quest("A", &json!({"status": "concluded"}))];
        let (rows, _) = making(&open, &ended, &[]);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["unfinished"], true);
        assert_eq!(making(&[], &[], &[]).1, "empty");
    }

    #[test]
    fn only_the_open_quests_are_served_and_the_ended_made_beside_them() {
        let open = [
            quest("A", &json!({"status": "active"})),
            quest("C", &json!({"status": "concluded"})),
        ];
        let ended = [quest("E", &json!({"status": "retired"}))];
        let made = made_of(&open, &ended, &[]);
        let keys =
            |rows: &[Value]| -> Vec<Value> { rows.iter().map(|row| row["key"].clone()).collect() };
        assert_eq!(
            keys(&made.open),
            [json!("row:quests:A")],
            "the open alone served"
        );
        assert_eq!(
            keys(&made.ended),
            [json!("row:quests:C"), json!("row:quests:E")],
            "one ended while the open list still holds it is made beside them too"
        );
        assert_eq!(made.said, "1 open");
    }

    #[test]
    fn only_what_reads_differently_is_sent_again() {
        let mut served = Kept::default();
        let mut take =
            |(rows, said): (Vec<Value>, String)| served.take(rows, vec![summary_record(&said)]);
        let open = [
            quest("A", &json!({"status": "active"})),
            quest("B", &json!({"status": "active"})),
        ];
        assert_eq!(take(making(&open, &[], &[])).changed.len(), 3);
        let mut again = open.clone();
        again[0]["heard"] = json!(2);
        assert!(
            take(making(&again, &[], &[])).is_empty(),
            "a list written again, only when heard moved, sends nothing"
        );
        let moved = take(making(&open[1..], &[], &[]));
        let keys: Vec<_> = moved.changed.iter().map(|one| one["key"].clone()).collect();
        assert_eq!(keys, [json!(SUMMARY)], "B keeps its order");
        assert_eq!(moved.gone, ["row:quests:A"]);
        let b = served.get("row:quests:B").expect("B is served");
        assert_eq!(b["row"]["order"], 2048);
    }
}
