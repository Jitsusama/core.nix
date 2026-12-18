//! The seam with the shell, held from the daemon's side: the rows of
//! every place for one made-up realm (`contract/places.json`), which a
//! case here makes from that realm's records (`contract/realm.json`) and
//! a case of the shell's draws, so the two can't drift. Built only for
//! the cases: this reads the two files and says where a place as made
//! differs from the place as written.

use std::collections::BTreeMap;
use std::time::Instant;

use serde_json::{Value, json};

use crate::delivered::Kept;
use crate::desk::Desk;
use crate::heads::{Headline, Stands};
use crate::inputs::Inputs;
use crate::ready::{Ready, Watched};
use crate::realm::Realm;
use crate::row::Words;
use crate::starts_stopped::Stood;
use crate::uses::{self, Answer, Listed};

/// The rows of every place, as the shell draws them.
const PLACES: &str = include_str!("../contract/places.json");

/// The records of the realm those rows are of.
const REALM: &str = include_str!("../contract/realm.json");

/// How many records that differ a failure says, and how many places of
/// each.
const SAID_MOST: usize = 12;
const PLACES_MOST: usize = 6;

/// The realm's records, by the kind of each.
pub fn realm() -> Value {
    serde_json::from_str(REALM).expect("the contract's realm reads")
}

/// The moment the contract's rows are made at, in milliseconds.
pub fn now_ms() -> i64 {
    realm()["now"].as_i64().expect("the realm says its moment")
}

/// Lays beside the collection `inputs` hold a status whose heartbeat
/// is of the contract's moment, so that spend-watch vouches for it. The
/// status says the watch last read every log when the realm's `spend`
/// says so (`logsReadAt`), which is taken out of the collection: the
/// realm's record says there what the watch's status does, and the
/// watch's own collection holds no such key.
pub fn vouching(inputs: &mut Inputs) {
    let spend = inputs.spend.as_mut().and_then(Value::as_object_mut);
    let read = spend.and_then(|spend| spend.remove("logsReadAt"));
    vouching_read(inputs, read.unwrap_or(Value::Null));
}

/// Says in `realm` when the watch's status says it last read every
/// log, as `vouching` then lays it: a case's word for the status, not
/// for the collection, which holds no such key.
pub fn status_read(realm: &mut Value, stamp: Value) {
    realm["spend"]["logsReadAt"] = stamp;
}

/// The same, the status saying `read` as when its watch last read
/// every log (`logsReadAt`), where that is anything at all.
pub fn vouching_read(inputs: &mut Inputs, read: Value) {
    let (heard, now) = (std::time::Instant::now(), now_ms());
    inputs.spend_watch.collected(inputs.spend.clone());
    let mut beat = json!({"heartbeat": now / 1000});
    if !read.is_null() {
        beat["logsReadAt"] = read;
    }
    inputs.spend_watch.beat(Some(&beat), true, (heard, now));
    inputs.spend_watch.show(&mut inputs.spend, heard);
}

/// An id as pi makes a session's, begun at `ms` since 1970: a UUID of
/// version 7, which opens with that instant.
pub fn id_begun(ms: i64) -> String {
    let hex = format!("{ms:012x}");
    format!("{}-{}-7000-8000-000000000000", &hex[..8], &hex[8..])
}

/// Gives the session `key` of `realm` a new id begun at `ms`, as a cell
/// whose address an earlier id held, the watch's books naming the new
/// id as they named the old; the id is returned.
pub fn resumed(realm: &mut Value, key: &str, ms: i64) -> String {
    let id = id_begun(ms);
    realm["session"][key]["presence"]["session"] = json!(id);
    for book in ["sessionsOver", "sessions", "sessionsToday"] {
        if let Some(said) = realm["spend"][book].get(key).cloned() {
            realm["spend"][book][&id] = said;
        }
    }
    id
}

/// Lays in `realm`'s collection the watch's book by quest, which says it
/// names the month's spenders and names `quests`, each a quest's whole
/// id with what it says that quest spent over each span.
pub fn by_quest(realm: &mut Value, quests: &[(&str, Value)]) {
    realm["spend"]["questsOver"] = json!({});
    realm["spend"]["questsOverNames"] = json!("month");
    for (quest, said) in quests {
        realm["spend"]["questsOver"][*quest] = said.clone();
    }
}

/// The realm's records of `kind` as the node serves them, each keyed
/// `<kind>:<id>`.
fn records(realm: &Value, kind: &str) -> Value {
    let records: Vec<Value> = realm[kind]
        .as_object()
        .into_iter()
        .flatten()
        .map(|(id, record)| {
            let mut record = record.clone();
            record["key"] = json!(format!("{kind}:{id}"));
            record
        })
        .collect();
    json!({ "records": records })
}

/// What every source says of the contract's realm, with the launcher's
/// words.
pub fn inputs() -> Inputs {
    inputs_of(&realm())
}

/// What every source says of the contract's realm once `change` has
/// been made to its records: the contract's, but for what a case says
/// otherwise.
pub fn inputs_but(change: impl FnOnce(&mut Value)) -> Inputs {
    let mut realm = realm();
    change(&mut realm);
    inputs_of(&realm)
}

/// What every source says of the contract's realm with what each of
/// the node's answers says the session `id` uses changed by `said`.
pub fn inputs_using(id: &str, said: impl Fn(&mut Value)) -> Inputs {
    inputs_but(|realm| {
        let answers = realm["uses"].as_array_mut().into_iter().flatten();
        for answer in answers {
            if let Some(uses) = answer.get_mut(id) {
                said(uses);
            }
        }
    })
}

/// What every source says of the contract's realm with `record` set
/// on the session `id`, and its reading dropped from the node's
/// answers from the one at `from` on.
pub fn inputs_unlisted(id: &str, record: &Value, from: usize) -> Inputs {
    inputs_but(|realm| {
        for (key, value) in record.as_object().into_iter().flatten() {
            realm["session"][id][key] = value.clone();
        }
        let answers = realm["uses"].as_array_mut().into_iter().flatten();
        for answer in answers.skip(from) {
            answer.as_object_mut().expect("an answer").remove(id);
        }
    })
}

/// What every source says of `realm`, with the launcher's words.
fn inputs_of(realm: &Value) -> Inputs {
    let mut inputs = Inputs {
        words: Words::from_vocabulary(crate::said::LAUNCHERS).expect("the launcher's words read"),
        map: realm["map"].as_str().map(str::to_owned),
        boot: realm["boot"].as_str().unwrap_or("").to_owned(),
        restore: realm.get("restore").cloned(),
        spend: realm.get("spend").cloned(),
        budgets: realm.get("budgets").cloned(),
        missions: realm
            .get("missions")
            .cloned()
            .map(Kept::saying)
            .unwrap_or_default(),
        // Heard at the moment the contract's rows are made at.
        heard_at: realm["now"].as_i64().unwrap_or(0),
        ..Inputs::default()
    };
    inputs.landings.took(&records(realm, "landing"));
    inputs.sessions.took(&records(realm, "session"));
    inputs.answered.sessions = true;
    inputs.jobs.took(&records(realm, "job"));
    inputs.networks.took(&records(realm, "network"));
    inputs.networks_read = true;
    inputs.talks.took(&records(realm, "talk"));
    inputs.carries.took(&records(realm, "carry"));
    inputs.answered.carries = true;
    inputs.stood = realm.get("starts").map(|starts| Stood {
        stopped: starts["stopped"] == true,
        newest: Vec::new(),
    });
    // The machines as the node says them, and what the agents' slice
    // would take of another machine, which no node carries yet.
    let held =
        |kind: &str| serde_json::from_value(realm[kind].clone()).expect("the realm's holds read");
    let measured = &mut inputs.measured;
    measured.machines.took(&records(realm, "machine"));
    let machines = measured.machines.records().map(|(_, machine)| machine);
    measured.far_slices.hear(machines);
    let receptors = measured.receptors.get_or_insert_default();
    receptors.took(&records(realm, "receptor"));
    // Cadence's headlines as its watch serves them while Health shows,
    // each standing through the second its reading says, and open
    // work's count as its file holds it.
    let headline = |place: &str| {
        let stands = Stands::by(realm["cadence"]["read"].get(place));
        let served = realm["cadence"].get(place).cloned()?;
        Some(Headline {
            head: served,
            stands,
        })
    };
    measured.spec = headline("spec");
    measured.asked = headline("asked");
    measured.open_work = realm.get("open_work").cloned();
    measured.uses = uses(realm);
    measured.told_slices = held("slice");
    measured.busy_shares =
        serde_json::from_value(realm["busy"].clone()).expect("the realm's busy shares read");
    // What the spend watch answered of one cell's turns, as held once
    // the launcher has shown their place: the realm's `turns`, a cell's
    // address, pi's id for its session and the watch's answer whole.
    if let Some(turns) = realm.get("turns") {
        let named = |field: &str| turns[field].as_str().expect("the realm's turns name it");
        let answer = &turns["answer"];
        (inputs.turns).holding(named("address"), named("session"), answer);
    }
    inputs
}

/// What the nodes said the sessions of `realm` use: its `uses`, each
/// answer in turn as a node says a session's, the earlier first, heard
/// now. What the realm says of a cell elsewhere is what an answer
/// brought from its machine's node says, though no case asks one.
pub fn uses(realm: &Value) -> uses::Told {
    let mut told = uses::Told::default();
    for answer in realm["uses"].as_array().into_iter().flatten() {
        let said = answer.as_object().into_iter().flatten();
        // A session an answer names with null is one the node listed
        // and said nothing of.
        let said = said.map(|(id, said)| (id.clone(), Listed::of(&json!({ "uses": said }))));
        told.hear(Answer {
            machine: String::new(),
            heard: Instant::now(),
            said: Some(said.collect()),
            refused: None,
            failed: None,
        });
    }
    told
}

/// The contract's realm's name.
pub fn named() -> String {
    realm()["realm"].as_str().unwrap_or("").to_owned()
}

/// What the desk knows of the contract's realm.
pub fn desk() -> Desk {
    serde_json::from_value(realm()["desk"].clone()).expect("the realm's desk reads")
}

/// The records of `place` and those `keys` name, as the contract writes
/// them, by key.
fn written(place: &str, keys: &[&str]) -> BTreeMap<String, Value> {
    let all: Vec<Value> = serde_json::from_str(PLACES).expect("the contract's places read");
    let rows = format!("row:{place}:");
    let head = format!("head:{place}");
    all.into_iter()
        .filter_map(|record| {
            let key = record["key"].as_str()?.to_owned();
            (key.starts_with(&rows) || key == head || keys.contains(&key.as_str()))
                .then_some((key, record))
        })
        .collect()
}

/// The records of `place` and those `keys` name, as the daemon makes
/// them of the contract's realm, by key.
pub fn made(place: &str, keys: &[&str]) -> BTreeMap<String, Value> {
    made_of(&inputs(), place, keys)
}

/// The same, of the realm as `inputs` say it: the contract's, but for
/// what a case changed of it.
pub fn made_of(inputs: &Inputs, place: &str, keys: &[&str]) -> BTreeMap<String, Value> {
    made_at(inputs, place, keys, now_ms())
}

/// The same, made at the moment `now`: the realm's own, but for a case
/// of what changes by the clock alone.
pub fn made_at(inputs: &Inputs, place: &str, keys: &[&str], now: i64) -> BTreeMap<String, Value> {
    let (desk, named) = (desk(), named());
    let mut watched = Watched::default();
    watched.add(place.to_owned());
    for key in keys {
        watched.add((*key).to_owned());
    }
    let moved = inputs.knowing(u128::try_from(now).unwrap_or(0), |known| {
        let realm = Realm::of(inputs, known, now).at(&desk).named(&named);
        Ready::default().take(&realm, &watched)
    });
    moved
        .changed
        .into_iter()
        .filter_map(|record| Some((record["key"].as_str()?.to_owned(), record)))
        .collect()
}

/// Every graph's values under `record`, with the key each was found by.
fn graphed<'a>(record: &'a Value, found: &mut Vec<&'a Value>) {
    match record {
        Value::Object(fields) => {
            for (name, held) in fields {
                if name == "graph" {
                    found.extend(held["values"].as_array().into_iter().flatten());
                }
                graphed(held, found);
            }
        }
        Value::Array(items) => items.iter().for_each(|item| graphed(item, found)),
        _ => {}
    }
}

/// Fails unless what the contract writes of `place` is what a shell can
/// draw, which no row brought to the file from what the daemon makes
/// holds by being the same: a graph's values are shares, none under
/// nothing or over one, a part has its mark, and no two rows share a
/// place in the order.
fn sound(place: &str, written: &BTreeMap<String, Value>) {
    let mut orders = BTreeMap::new();
    for (key, record) in written {
        let mut values = Vec::new();
        graphed(record, &mut values);
        let shares = values.iter().all(|value| {
            value
                .as_f64()
                .is_some_and(|share| (0.0..=1.0).contains(&share))
        });
        assert!(shares, "{key} draws a graph of values that aren't shares");
        let part = record["row"]["kind"] == "part";
        assert!(
            !part
                || record["row"]["glyph"]
                    .as_str()
                    .is_some_and(|mark| !mark.is_empty()),
            "{key} is a part with no mark"
        );
        if let Some(order) = record["row"]["order"].as_i64() {
            let before = orders.insert(order, key);
            assert_eq!(before, None, "{key} shares its order in {place}");
        }
    }
    let paged = ["cell/", "network/", "machine/"]
        .iter()
        .any(|page| place.starts_with(page));
    if paged {
        marks_caused(written.values().map(|record| &record["row"]));
    }
}

/// Fails unless each part and figure among `rows` that says the unread
/// mark says what it waits on in a fact of its drawer under the row's
/// own name, opens that by an act and copies no mark: the rule of a
/// cell's, a network's and a machine's page. It is asked of the rows
/// the contract writes and, by each page's own cases, of the rows made
/// of a watch on hold, a silent node and the like, which no written
/// page holds.
pub(crate) fn marks_caused<'a>(rows: impl IntoIterator<Item = &'a Value>) {
    let marks = |said: &Value| said.as_str().is_some_and(|said| said.contains('\u{2026}'));
    for row in rows {
        if row["kind"] != "part" && row["kind"] != "figure" {
            continue;
        }
        let key = &row["key"];
        let acts = || row["acts"].as_array().into_iter().flatten();
        assert!(
            !acts().any(|act| act["copy"] == "\u{2026}"),
            "{key} copies the unread mark"
        );
        let side = row["side"].as_array().into_iter().flatten();
        if !side.into_iter().any(|item| marks(&item["said"])) {
            continue;
        }
        let facts = row["drawer"]["facts"].as_array().into_iter().flatten();
        let why = facts.into_iter().find(|fact| fact["name"] == row["name"]);
        let why = why.and_then(|fact| fact["said"].as_str());
        assert!(
            why.is_some_and(|why| !why.is_empty() && !why.contains('\u{2026}')),
            "{key} says the unread mark with no cause under its own name in its drawer"
        );
        assert!(
            acts().any(|act| act["step"] == "drawer"),
            "{key} says the unread mark, and no act of its opens why"
        );
    }
}

/// The same of the whole page at `place` as made of `inputs`.
pub(crate) fn page_caused(inputs: &Inputs, place: &str) {
    let page = made_of(inputs, place, &[]);
    marks_caused(page.values().map(|record| &record["row"]));
}

/// Fails, saying which records differ and how, unless the daemon makes
/// `place` and the records `keys` name exactly as the contract writes
/// them, and what it writes is sound.
pub fn holds(place: &str, keys: &[&str]) {
    let written = written(place, keys);
    let made = made(place, keys);
    assert!(
        !written.is_empty(),
        "the contract writes no record of {place}"
    );
    let order = |records: &BTreeMap<String, Value>| -> Vec<String> {
        let mut rows: Vec<(i64, String)> = records
            .values()
            .filter_map(|record| {
                Some((
                    record["row"]["order"].as_i64()?,
                    record["key"].as_str()?.to_owned(),
                ))
            })
            .collect();
        rows.sort();
        rows.into_iter().map(|(_, key)| key).collect()
    };
    let differing: Vec<&String> = written
        .keys()
        .chain(made.keys().filter(|key| !written.contains_key(*key)))
        .filter(|key| made.get(*key) != written.get(*key))
        .collect();
    let none = Value::Null;
    let said: Vec<String> = differing
        .iter()
        .take(SAID_MOST)
        .map(|key| {
            let mut places = Vec::new();
            differs(
                "",
                made.get(*key).unwrap_or(&none),
                written.get(*key).unwrap_or(&none),
                &mut places,
            );
            places.truncate(PLACES_MOST);
            format!("{key}\n  {}", places.join("\n  "))
        })
        .collect();
    // Each record as made, a line each, so a row ruled to change is
    // brought to the contract's file from what the daemon makes.
    let whole: Vec<String> = differing
        .iter()
        .filter_map(|key| made.get(*key))
        .map(Value::to_string)
        .collect();
    assert!(
        differing.is_empty(),
        "{place} is made other than the contract writes it, in {} records:\n{}\n\
         as made:\n{}",
        differing.len(),
        said.join("\n"),
        whole.join("\n")
    );
    sound(place, &written);
    // Held last, so a place that differs says how before it says its
    // order does or that it's unsound.
    assert_eq!(
        order(&made),
        order(&written),
        "the rows of {place}, in the order shown"
    );
}

/// Adds to `places` each place `made` and `written` differ at, by its
/// path from `at`, with what each holds there.
fn differs(at: &str, made: &Value, written: &Value, places: &mut Vec<String>) {
    match (made, written) {
        (Value::Object(made), Value::Object(written)) => {
            let keys: std::collections::BTreeSet<&String> =
                made.keys().chain(written.keys()).collect();
            for key in keys {
                let (one, other) = (made.get(key), written.get(key));
                differs(
                    &format!("{at}/{key}"),
                    one.unwrap_or(&Value::Null),
                    other.unwrap_or(&Value::Null),
                    places,
                );
            }
        }
        (Value::Array(made), Value::Array(written)) if made.len() == written.len() => {
            for (index, (one, other)) in made.iter().zip(written).enumerate() {
                differs(&format!("{at}/{index}"), one, other, places);
            }
        }
        _ if made != written => places.push(format!("{at}: made {made}, written {written}")),
        _ => {}
    }
}
