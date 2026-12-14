//! Agents' Carried row, after the networks: each session an orchestrator
//! carried to another machine in the last day, newest first, so Joel sees
//! every carry made in his name's stead and how it stands (ISXEG8's fourth
//! condition, 26dbc61f). Each is made from the node's `carry` record,
//! which judges its state from what the node sees itself, never from what
//! a session or its orchestrator says (mycelium's PROTOCOL.md).
//!
//! A carry's row is its session's title, else its quest's, how it stands
//! and when it was ordered at its right, and where it went and who carried
//! it, and why, as its note. The node keeps the day; the row holds no
//! clock of its own, only the time it was ordered, which the shell words.
//! A carry asks nothing of Joel, so it stands here alone, never in For
//! You (Joel, 2026-11-23 21:52, of five rows reading "A Session on Its
//! Way" there: "how does it provide me with anything useful?").

use std::cmp::Reverse;
use std::collections::HashMap;
use std::hash::BuildHasher;

use serde_json::{Value, json};

use crate::clock;
use crate::networks;
use crate::row::Words;
use crate::top::PLACE;

/// The states a carry's record says, in the order its row's group counts
/// them: the word its record says, the words its row says it in, the words
/// a count of them is said in, how long it keeps its place on a row short
/// of room, and its hue.
const STATES: [(&str, &str, &str, u8, &str); 6] = [
    ("refused", "refused", "refusedCount", 5, "alert"),
    ("stuck", "stuck", "stuckCount", 5, "alert"),
    ("ordered", "ordered", "underWayCount", 4, ""),
    ("carrying", "carrying", "underWayCount", 4, ""),
    ("arrived", "arrived", "arrivedCount", 3, ""),
    ("back", "back", "backCount", 2, ""),
];

fn key_of(id: &str) -> String {
    format!("row:{PLACE}:{id}")
}

fn text<'a>(record: &'a Value, field: &str) -> &'a str {
    record[field].as_str().unwrap_or("")
}

/// Where a carry's state stands among `STATES`, or none for a word the
/// launcher doesn't know yet.
fn state_of(
    record: &Value,
) -> Option<&'static (&'static str, &'static str, &'static str, u8, &'static str)> {
    STATES.iter().find(|(word, ..)| record["state"] == *word)
}

/// Whether `record` stands in a state these words know, and so is
/// counted by `group_side`.
pub fn worded(record: &Value) -> bool {
    state_of(record).is_some()
}

/// A side item saying `said`, kept `keep`, in `hue` where it has one.
fn item(said: &str, keep: u8, hue: &str) -> Value {
    if hue.is_empty() {
        json!({"said": said, "keep": keep})
    } else {
        json!({"said": said, "keep": keep, "hue": hue})
    }
}

/// What the group's row says at its right: how many stand each way, in
/// `STATES`' order, so the refused come before the stuck whichever is
/// newer, and those ordered and on their way as one. The place Carried
/// says the same as its headline (`carried_place.rs`).
pub fn group_side(carries: &[&Value], words: &Words) -> Vec<Value> {
    let said = &words.carried;
    let mut counted: Vec<(&str, u8, &str, usize)> = Vec::new();
    for (word, _, count, keep, hue) in &STATES {
        let many = carries.iter().filter(|one| one["state"] == *word).count();
        if many == 0 {
            continue;
        }
        match counted.iter_mut().find(|(each, ..)| each == count) {
            Some(found) => found.3 += many,
            None => counted.push((count, *keep, hue, many)),
        }
    }
    counted
        .iter()
        .map(|(count, keep, hue, many)| {
            let words = if *many == 1 {
                format!("{count}One")
            } else {
                (*count).to_owned()
            };
            item(
                &said.fill(&words, &[("count", &many.to_string())]),
                *keep,
                hue,
            )
        })
        .collect()
}

/// The name a session's row goes by in `rows`, by its address.
fn named(rows: &HashMap<String, &Value>, address: &str) -> Option<String> {
    let row = rows.get(&address.to_lowercase())?;
    row["name"].as_str().map(str::to_owned)
}

/// What a carry's row goes by: its session's title while the tree serves
/// a row for it, else its quest's title, as the node's quest records give
/// it, since a session between machines has no row anywhere and one
/// carried away runs under another id; only a quest the records don't
/// hold is said in words, on its way or ended.
fn name_of<S: BuildHasher>(
    record: &Value,
    rows: &HashMap<String, &Value>,
    titles: &HashMap<&str, &str, S>,
    words: &Words,
) -> String {
    named(rows, text(record, "address")).unwrap_or_else(|| unnamed(record, titles, words))
}

/// What a carry goes by where no row names its session: its quest's
/// title in `titles`, by quest id, else in words, on its way or ended.
pub fn unnamed<S: BuildHasher>(
    record: &Value,
    titles: &HashMap<&str, &str, S>,
    words: &Words,
) -> String {
    if let Some(title) = titles
        .get(text(record, "quest"))
        .filter(|one| !one.is_empty())
    {
        return (*title).to_owned();
    }
    // One stuck on its way hasn't ended either.
    let gone = if matches!(
        state_of(record),
        Some((_, _, "underWayCount" | "stuckCount", ..))
    ) {
        "travelling"
    } else {
        "ended"
    };
    words.carried.word(gone).to_owned()
}

/// What a carry's row notes: where it went, by whom and why, or why it
/// was refused or is stuck. `by` is who carried it as a row names them,
/// or none where no row does. A cell stuck on its carry notes the same
/// (`cell_row.rs`), so the one fact is said in the same words in both
/// places.
pub fn noted(record: &Value, by: Option<String>, words: &Words) -> String {
    let said = &words.carried;
    // A carry Joel asked himself says so, as the node judged who asked.
    let by = if text(record, "by") == "person" {
        said.word("you").to_owned()
    } else {
        by.unwrap_or_else(|| said.word("someone").to_owned())
    };
    let to = text(record, "to");
    let (lead, why) = match record["state"].as_str() {
        Some("refused") => (
            said.fill("refusedTo", &[("machine", to)]),
            text(record, "refused"),
        ),
        // The node says why it judges one stuck, as it says a refusal's.
        Some("stuck") => (
            said.fill("to", &[("machine", to), ("by", &by)]),
            text(record, "stuck"),
        ),
        _ => (
            said.fill("to", &[("machine", to), ("by", &by)]),
            text(record, "why"),
        ),
    };
    if why.is_empty() {
        lead
    } else {
        said.fill("note", &[("lead", &lead), ("why", why)])
    }
}

/// A carry's row under `parent`: its session's or quest's title, how it
/// stands and when it was ordered, and where it went, by whom and why, or
/// why it was refused or is stuck.
fn carry<S: BuildHasher>(
    record: &Value,
    parent: &str,
    rows: &HashMap<String, &Value>,
    titles: &HashMap<&str, &str, S>,
    words: &Words,
) -> Value {
    let id = text(record, "key").trim_start_matches("carry:");
    let name = name_of(record, rows, titles, words);
    let by = named(rows, text(record, "by"));
    let mut row = listed(record, PLACE, &name, by, words);
    row["key"] = json!(key_of(&format!("carried:{id}")));
    row["parent"] = json!(parent);
    row["depth"] = json!(1);
    row
}

/// A carry's row in `place`, under nothing, keyed by its session and
/// when it was ordered: `name` what it goes by, how it stands and when
/// it was ordered at its right, and where it went, by whom (`by`, as a
/// row names them) and why as its note, with its Carry Back where it
/// has arrived.
pub fn listed(record: &Value, place: &str, name: &str, by: Option<String>, words: &Words) -> Value {
    let said = &words.carried;
    let id = text(record, "key").trim_start_matches("carry:");
    let to = text(record, "to");
    let mut side: Vec<Value> = state_of(record)
        .map(|(_, word, _, keep, hue)| vec![item(said.word(word), *keep, hue)])
        .unwrap_or_default();
    // When it was ordered, worded by the shell as any time that came is.
    if let Some(at) = clock::ms_of(&record["at"]) {
        side.push(json!({"at": at, "as": "came", "keep": 1}));
    }
    let note = noted(record, by, words);
    json!({
        "key": format!("row:{place}:{id}"), "thing": format!("carry:{id}"),
        "place": place, "kind": "carry", "name": name, "glyph": "agent",
        "hue": "program", "depth": 0, "side": side, "note": note, "acts": back(record),
        "held": {"address": text(record, "address"), "state": text(record, "state"),
            "from": text(record, "from"), "to": to, "quest": text(record, "quest"),
            "at": text(record, "at"), "by": text(record, "by")},
    })
}

/// What a carry's Return does: one that has arrived is carried back to
/// where it came from, asked of the node itself in its own shape, since
/// only the person's own login may carry a quest and the node tells that
/// by who asks (mycelium's PROTOCOL.md). The shell asks it, never this
/// daemon, which would ask in its own name. One still on its way, refused
/// or back offers nothing.
fn back(record: &Value) -> Value {
    let (quest, from) = (text(record, "quest"), text(record, "from"));
    if record["state"] != "arrived" || quest.is_empty() || from.is_empty() {
        return json!([]);
    }
    json!([{"key": "verb:carry:back", "ask": {"ask": "carry", "quest": quest, "to": from}}])
}

/// Every row of the Carried row, it first, from the node's `carry`
/// records, newest first, each session named as the tree served it in
/// `top`, else by its quest's title in `titles`, by quest id; none while
/// the node keeps no carry.
pub fn rows<S: BuildHasher>(
    records: &[&Value],
    top: &[Value],
    titles: &HashMap<&str, &str, S>,
    words: &Words,
) -> Vec<Value> {
    if records.is_empty() {
        return Vec::new();
    }
    let mut newest: Vec<&Value> = records.to_vec();
    newest.sort_by_key(|record| Reverse(text(record, "at")));
    let parent = key_of("carried");
    let sessions = networks::sessions(top);
    let mut all = vec![json!({
        "key": parent, "place": PLACE, "kind": "carried",
        "name": words.names.word("carried"), "glyph": "elsewhere", "hue": "program",
        "depth": 0, "side": group_side(&newest, words), "note": "",
        "acts": [{"key": "verb:more", "step": "rows"}],
    })];
    all.extend(
        newest
            .iter()
            .map(|record| carry(record, &parent, &sessions, titles, words)),
    );
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words() -> Words {
        Words::from_vocabulary(crate::said::LAUNCHERS).expect("the launcher's words read")
    }

    /// A carry record as the node serves it: `address`'s session, carried
    /// from skiff to tern by KELP01 at `at`, standing `state`.
    fn record(address: &str, at: &str, state: &str) -> Value {
        let session = format!("s-{}", address.to_lowercase());
        json!({
            "key": format!("carry:{session}:{at}"), "kind": "carry", "at": at,
            "by": "KELP01", "session": session, "address": address,
            "quest": "QEST-20261115-HARBOR", "from": "skiff", "to": "tern",
            "why": "it needs the camera", "state": state,
        })
    }

    /// A session's row as the tree serves it at the top level.
    fn session(address: &str, name: &str, kind: &str) -> Value {
        json!({
            "key": key_of(address), "thing": format!("agent:{address}"), "place": PLACE,
            "kind": kind, "name": name, "glyph": "agent", "hue": "program", "depth": 0,
            "side": [], "note": "", "acts": [], "held": {"address": address},
        })
    }

    fn top() -> Vec<Value> {
        vec![
            session("KELP01", "Kelp Beds", "orchestration"),
            session("HARBOR", "Chart the Harbour", "session"),
        ]
    }

    /// The rows `records` make beside `top()`, the node's quest records
    /// holding no title for any.
    fn listed(records: &[&Value]) -> Vec<Value> {
        rows(records, &top(), &HashMap::new(), &words())
    }

    fn said(row: &Value) -> Vec<&str> {
        row["side"]
            .as_array()
            .map(|items| {
                items
                    .iter()
                    .filter_map(|one| one["said"].as_str())
                    .collect()
            })
            .unwrap_or_default()
    }

    #[test]
    fn no_carry_makes_no_row() {
        assert_eq!(listed(&[]), Vec::<Value>::new());
    }

    #[test]
    fn a_carry_is_its_sessions_title_where_it_went_by_whom_and_why() {
        let arrived = record("HARBOR", "2026-11-16T01:00:00Z", "arrived");
        let made = listed(&[&arrived]);
        let keys: Vec<&str> = made.iter().filter_map(|row| row["key"].as_str()).collect();
        assert_eq!(
            keys,
            [
                "row:agents-top:carried",
                "row:agents-top:carried:s-harbor:2026-11-16T01:00:00Z"
            ],
            "the group, then the carry under it"
        );
        assert_eq!(made[0]["name"], "Carried");
        assert_eq!(made[0]["depth"], 0);
        assert_eq!(said(&made[0]), ["1 arrived"]);
        let carry = &made[1];
        assert_eq!(carry["parent"], "row:agents-top:carried");
        assert_eq!(
            (&carry["depth"], &carry["place"]),
            (&json!(1), &json!("agents-top")),
            "a step under the group, in the old place still"
        );
        assert_eq!(
            carry["name"], "Chart the Harbour",
            "its session's title, never its id"
        );
        assert_eq!(said(carry), ["arrived"]);
        assert_eq!(
            carry["note"], "carried to tern by Kelp Beds \u{b7} it needs the camera",
            "where it went, by its orchestrator's name, and why"
        );
    }

    #[test]
    fn carries_come_newest_first_and_the_group_counts_each_way_refused_first() {
        let records = [
            record("HARBOR", "2026-11-16T01:00:00Z", "arrived"),
            record("TIDES1", "2026-11-16T03:00:00Z", "carrying"),
            record("REEFS1", "2026-11-16T02:00:00Z", "ordered"),
            record("SHOAL1", "2026-11-16T00:30:00Z", "arrived"),
            {
                let mut refused = record("KELPIE", "2026-11-16T00:10:00Z", "refused");
                refused["refused"] = json!("it holds a lease");
                refused
            },
        ];
        let made = listed(&records.iter().collect::<Vec<_>>());
        let addresses: Vec<&str> = made[1..]
            .iter()
            .filter_map(|row| row["held"]["address"].as_str())
            .collect();
        assert_eq!(
            addresses,
            ["TIDES1", "REEFS1", "HARBOR", "SHOAL1", "KELPIE"],
            "newest first"
        );
        assert_eq!(
            said(&made[0]),
            ["1 refused", "2 on their way", "2 arrived"],
            "the refused first, ordered and carrying as one"
        );
        assert_eq!(
            made[0]["side"][0]["hue"], "alert",
            "a refusal is said in alert"
        );
    }

    #[test]
    fn a_refusal_says_why_and_a_session_gone_from_the_tree_is_named_in_words() {
        let mut refused = record("GONE01", "2026-11-16T01:00:00Z", "refused");
        refused["refused"] = json!("it holds a lease");
        refused["by"] = json!("NOBODY");
        let made = listed(&[&refused]);
        let carry = &made[1];
        assert_eq!(
            carry["name"], "A Session That Ended",
            "no id where its row is gone"
        );
        assert_eq!(said(carry), ["refused"]);
        assert_eq!(carry["side"][0]["hue"], "alert");
        assert_eq!(
            carry["note"],
            "refused to go to tern \u{b7} it holds a lease"
        );
        let mut ordered = record("GONE01", "2026-11-16T01:00:00Z", "ordered");
        ordered["by"] = json!("NOBODY");
        ordered["why"] = json!("");
        let made = listed(&[&ordered]);
        assert_eq!(
            made[1]["note"], "carried to tern by an orchestrator",
            "and no why, none said"
        );
        assert_eq!(said(&made[1]), ["about to go"]);
    }

    #[test]
    fn a_carry_joel_made_himself_says_he_carried_it() {
        let mut his = record("HARBOR", "2026-11-16T01:00:00Z", "ordered");
        his["by"] = json!("person");
        his["why"] = json!(null);
        let made = listed(&[&his]);
        assert_eq!(
            made[1]["note"], "carried to tern by you",
            "by him, as the node judged who asked, and with no why"
        );
        assert_eq!(
            made[1]["held"]["by"], "person",
            "kept on the row as the node judged it, though no shell reads it now"
        );
    }

    #[test]
    fn a_state_the_launcher_does_not_know_yet_still_shows_the_carry() {
        let later = record("HARBOR", "2026-11-16T01:00:00Z", "paused");
        let made = listed(&[&later]);
        assert_eq!(made.len(), 2, "the carry is listed");
        assert_eq!(
            said(&made[1]),
            Vec::<&str>::new(),
            "saying no state it can't word"
        );
    }

    #[test]
    fn an_arrived_carry_is_carried_back_in_one_ask_of_the_node_and_no_other_is() {
        let arrived = record("HARBOR", "2026-11-16T01:00:00Z", "arrived");
        let made = listed(&[&arrived]);
        assert_eq!(
            made[1]["acts"],
            json!([{"key": "verb:carry:back",
                "ask": {"ask": "carry", "quest": "QEST-20261115-HARBOR", "to": "skiff"}}]),
            "back to where it came from, asked of the node as it stands"
        );
        assert_eq!(made[1]["held"]["quest"], "QEST-20261115-HARBOR");
        assert_eq!(
            made[1]["held"]["at"], "2026-11-16T01:00:00Z",
            "when it was made, as the node said it"
        );
        for state in ["ordered", "carrying", "refused", "back", "paused"] {
            let other = record("HARBOR", "2026-11-16T01:00:00Z", state);
            let made = listed(&[&other]);
            assert_eq!(made[1]["acts"], json!([]), "{state} offers nothing");
        }
        let mut questless = arrived.clone();
        questless["quest"] = json!("");
        let made = listed(&[&questless]);
        assert_eq!(made[1]["acts"], json!([]), "nor one naming no quest");
    }

    #[test]
    fn a_carried_session_is_named_as_its_network_cell_is() {
        // The same address map the networks' cells are named from.
        let tree = top();
        let rows = networks::sessions(&tree);
        assert_eq!(named(&rows, "harbor").as_deref(), Some("Chart the Harbour"));
    }

    #[test]
    fn a_session_on_its_way_with_no_row_yet_is_said_to_travel_not_to_have_ended() {
        // Between leaving one machine and starting on the other, a carried
        // session has no row anywhere, yet it hasn't ended.
        for state in ["ordered", "carrying"] {
            let under_way = record("AFLOAT", "2026-11-16T01:00:00Z", state);
            let made = listed(&[&under_way]);
            assert_eq!(made[1]["name"], "A Session on Its Way", "{state}");
        }
        for state in ["arrived", "refused", "back"] {
            let settled = record("AFLOAT", "2026-11-16T01:00:00Z", state);
            let made = listed(&[&settled]);
            assert_eq!(made[1]["name"], "A Session That Ended", "{state}");
        }
    }

    /// One of the carries the node kept on 2026-11-23, as it served it but
    /// for its machines, named as `record`'s are: 48UZ44's session went to
    /// tern and runs there under another id, so no row the tree serves is
    /// its.
    fn tonights() -> Value {
        json!({
            "key": "carry:01a1f76d-2cf5-76c4-8c06-586103bb54df:2026-11-23T22:23:55.92938461Z",
            "kind": "carry", "at": "2026-11-23T22:23:55.92938461Z", "by": "M6HZ8T",
            "session": "01a1f76d-2cf5-76c4-8c06-586103bb54df", "address": "48UZ44",
            "quest": "QEST-20261120-48UZ44", "from": "skiff", "to": "tern",
            "why": "spreading load off skiff", "state": "carrying",
        })
    }

    #[test]
    fn a_carry_whose_session_has_no_row_goes_by_its_quests_title() {
        // Joel's For You read "A Session on Its Way" for five of these on
        // 2026-11-23, naming nothing he could tell apart.
        let carried = tonights();
        let titles = HashMap::from([("QEST-20261120-48UZ44", "Spikes 6 and 7")]);
        let made = rows(&[&carried], &top(), &titles, &words());
        assert_eq!(made[1]["name"], "Spikes 6 and 7", "its quest's title");
        assert_eq!(
            made[1]["note"], "carried to tern by an orchestrator \u{b7} spreading load off skiff",
            "where it went, and why"
        );
        let live = record("HARBOR", "2026-11-16T01:00:00Z", "arrived");
        let titles = HashMap::from([("QEST-20261115-HARBOR", "The Harbour Quest")]);
        let made = rows(&[&live], &top(), &titles, &words());
        assert_eq!(
            made[1]["name"], "Chart the Harbour",
            "a session the tree serves still goes by its own title"
        );
    }

    #[test]
    fn a_carry_says_when_it_was_ordered_beside_how_it_stands() {
        let made = listed(&[&tonights()]);
        assert_eq!(
            made[1]["side"],
            json!([{"said": "on its way", "keep": 4},
                {"at": 1_795_472_635_929_i64, "as": "came", "keep": 1}]),
            "its state, then the time it was ordered, for the shell to word"
        );
        for at in ["", "yesterday"] {
            let mut timeless = tonights();
            timeless["at"] = json!(at);
            assert_eq!(
                listed(&[&timeless])[1]["side"],
                json!([{"said": "on its way", "keep": 4}]),
                "and no time where the node gave none it can read: {at:?}"
            );
        }
    }

    #[test]
    fn a_quest_whose_title_is_empty_goes_by_words_and_a_settled_one_by_its_title() {
        let titles = HashMap::from([("QEST-20261120-48UZ44", "")]);
        let made = rows(&[&tonights()], &[], &titles, &words());
        assert_eq!(
            made[1]["name"], "A Session on Its Way",
            "an empty title names nothing"
        );
        let mut arrived = tonights();
        arrived["state"] = json!("arrived");
        let titles = HashMap::from([("QEST-20261120-48UZ44", "Spikes 6 and 7")]);
        let made = rows(&[&arrived], &[], &titles, &words());
        assert_eq!(
            made[1]["name"], "Spikes 6 and 7",
            "an arrived carry runs elsewhere under another id too"
        );
    }

    #[test]
    fn a_stuck_carry_with_no_reason_says_where_it_went_and_the_refused_count_first() {
        let mut stuck = tonights();
        stuck["state"] = json!("stuck");
        let made = listed(&[&stuck]);
        assert_eq!(
            made[1]["note"], "carried to tern by an orchestrator",
            "the orchestrator's why is not the node's reason"
        );
        let refused = record("HARBOR", "2026-11-16T01:00:00Z", "refused");
        let made = listed(&[&stuck, &refused]);
        assert_eq!(
            said(&made[0]),
            ["1 refused", "1 stuck"],
            "refused first, though the stuck one is newer"
        );
    }

    #[test]
    fn a_stuck_carry_says_so_in_alert_with_the_nodes_reason() {
        let mut stuck = tonights();
        stuck["state"] = json!("stuck");
        stuck["stuck"] = json!("not seen running on tern 30 minutes after it was ordered");
        let made = listed(&[&stuck]);
        assert_eq!(said(&made[1]), ["stuck"]);
        assert_eq!(made[1]["side"][0]["hue"], "alert");
        assert_eq!(
            made[1]["note"],
            "carried to tern by an orchestrator \u{b7} not seen running on tern 30 minutes \
             after it was ordered"
        );
        assert_eq!(said(&made[0]), ["1 stuck"], "the group counts it apart");
        assert_eq!(made[0]["side"][0]["hue"], "alert");
        assert_eq!(
            made[1]["name"], "A Session on Its Way",
            "not one that ended"
        );
    }
}
