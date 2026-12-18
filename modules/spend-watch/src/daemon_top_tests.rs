//! A pass, whole, as the launcher meets it on the socket: the top of AI
//! Spend split where the account rents, and a session's turns priced
//! by what the pass learned.

use super::rent_tests::{Quiet, config_at};
use super::{Steps, Told, armed, pass};
use crate::history::History;
use crate::interface::Hub;
use crate::logs::{Cost, Event, Kind, Tokens, Turn};
use crate::status::Writer;
use serde_json::{Value, json};
use std::io::{BufRead, BufReader};
use std::sync::Arc;

const NOW: f64 = 1_791_988_200.0; // 2026-10-14T14:30:00Z
const SESSION: &str = "01a1271f-aaaa";

/// One line asked of `hub` on a connection of its own, and its answer.
fn heard(hub: &Arc<Hub>, line: &str) -> Value {
    let (ours, theirs) = std::os::unix::net::UnixStream::pair().expect("a pair of sockets");
    let reading = BufReader::new(theirs.try_clone().expect("a reading half"));
    let (hub, line) = (Arc::clone(hub), line.to_owned());
    std::thread::spawn(move || hub.serve(&line, reading, theirs));
    let mut answer = String::new();
    BufReader::new(ours)
        .read_line(&mut answer)
        .expect("an answer");
    serde_json::from_str(&answer).expect("a line of JSON")
}

/// A config that rents one machine at two dollars an hour, sampled a
/// quarter of an hour apart, under `dir`.
fn renting(dir: &std::path::Path) -> crate::config::Config {
    let samples = dir.join("samples.jsonl");
    let listed = |at: &str| {
        json!({"at": at, "machines": [
            {"name": "rent-a", "state": "RUNNING", "shape": "big", "disks": []},
        ]})
        .to_string()
    };
    let lines = [
        listed("2026-10-14T14:05:00Z"),
        listed("2026-10-14T14:20:00Z"),
    ];
    std::fs::write(&samples, lines.join("\n") + "\n").expect("the samples are written");
    config_at(dir, json!({"samples": samples, "shapes": {"big": 2.0}}))
}

/// The session's one turn today, of ten dollars at list.
fn turn() -> Turn {
    Turn {
        session: SESSION.into(),
        at: NOW - 600.0,
        model: "opus".into(),
        provider: "p".into(),
        kind: Kind::Agent,
        tokens: Tokens::default(),
        cost: Cost {
            total: 10.0,
            ..Cost::default()
        },
        quest: None,
        budget: None,
        gap: None,
        rebuilt: 0.0,
        rebuilt_cost: 0.0,
        cause: None,
    }
}

// One machine rented at two dollars an hour, sampled a quarter of an
// hour apart, and one session's turn of ten dollars today: the pass
// that reads them serves today's row as the model calls, the machines'
// fifty cents as a floor and the two summed, in that order, and from
// then the socket answers the session's turns, priced at list since
// nothing ever billed.
#[test]
fn a_pass_serves_the_top_split_and_prices_a_session_s_turns() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let config = renting(dir.path());
    let history = History::open(&config.history()).expect("a history");
    history
        .add_event(&Event::Turn(turn()))
        .expect("the turn is kept");
    // The hub as a running watch arms it, so the ask is answered by
    // what `run` hands it and not by this case's own hand.
    let (wake, _inbox) = std::sync::mpsc::channel();
    let hub = armed(&config, wake).expect("a hub");
    let asked = format!(r#"{{"id":1,"ask":"turns","session":"{SESSION}"}}"#);
    assert_eq!(
        heard(&hub, &asked)["error"]["code"],
        "not-answering",
        "a session's turns were priced before any pass"
    );
    let (mut writer, mut desk) = (Writer::new(), Quiet);
    let told = Told {
        writer: &mut writer,
        desk: &mut desk,
        hub: &hub,
    };
    let mut kept = crate::picture::Kept::default();
    pass(&history, &config, told, &mut kept, NOW, &mut Steps::begun()).expect("the pass ends");
    let rows = heard(
        &hub,
        r#"{"id":2,"ask":"list","kind":"row","place":"spend"}"#,
    );
    let mut top: Vec<&Value> = rows["records"]
        .as_array()
        .expect("a list of records")
        .iter()
        .map(|record| &record["row"])
        .filter(|row| row.get("parent").is_none())
        .collect();
    top.sort_by_key(|row| row["order"].as_i64());
    let said: Vec<(&Value, &Value, &Value)> = top
        .iter()
        .take(3)
        .map(|row| (&row["key"], &row["name"], &row["side"]))
        .collect();
    assert_eq!(
        said,
        [
            (
                &json!("row:spend:period:today"),
                &json!("Model Calls"),
                &json!([{"said": "$10 today"}])
            ),
            (
                &json!("row:spend:rent"),
                &json!("Machines"),
                &json!([{"said": "about $0.50+ today"}, {"said": "about $0.50+ this month"}])
            ),
            (
                &json!("row:spend:all-told"),
                &json!("All Told"),
                &json!([{"said": "about $11+ today"}])
            ),
        ],
        "a pass over rent didn't serve the top of AI Spend as its three rows of today"
    );
    assert_eq!(
        top[1]["drawer"]["facts"],
        json!([{"name": "rent-a", "said": "about $0.50+"}])
    );
    let turns = heard(&hub, &asked);
    assert_eq!(turns["turns"][0]["dollars"], 10.0);
    assert_eq!(turns["turns"][0]["estimated"], false);
    assert_eq!(turns["over"]["count"], 1);
    let written = std::fs::read_to_string(dir.path().join("runtime/collection.json"))
        .expect("the collection is written");
    let budgets = std::fs::read_to_string(dir.path().join("runtime/budgets.json"))
        .expect("the budgets are written");
    for (name, text) in [("collection.json", written), ("budgets.json", budgets)] {
        let whole: Value = serde_json::from_str(&text).expect("the file is JSON");
        assert_eq!(whole.get("turns"), None, "{name} holds a session's turns");
    }
}
