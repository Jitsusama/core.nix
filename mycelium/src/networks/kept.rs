//! The node's answers read for only what the networks make of them.
//!
//! A session record is about 4 KB, almost all of it what the networks
//! never read: its landings twice over, its owner, its tokens by kind. At
//! ten thousand cells the node's answer is about 40 MB, and parsed whole
//! it held over 500 MB before a line was drawn. So each answer is read as
//! it streams in, every field the model doesn't read skipped unparsed,
//! and only what it does read is ever held.

use std::collections::BTreeMap;
use std::fmt;
use std::io;

use serde::de::{self, DeserializeSeed, IgnoredAny, MapAccess, SeqAccess, Visitor};
use serde_json::{Map, Value};

/// What of a JSON value is kept: all of it, or only the fields named,
/// each kept as it says. An array keeps each of its values so.
pub(crate) enum Kept {
    /// All of it.
    Whole,
    /// Only these fields, each kept as it says.
    Only(&'static [(&'static str, Kept)]),
}

use Kept::{Only, Whole};

/// What the networks read of a network of ties' record, as
/// `woven::read` does. A team's record has `bridges` too, a list for
/// each repository its sessions share with others of every team sharing
/// it, so these are kept for this ask alone rather than in [`RECORD`],
/// which every team is read and asked for by.
pub(super) const WOVEN: Kept = Only(&[("bridges", Whole), ("cells", Whole), ("name", Whole)]);

/// [`RECORD`]'s fields, and `more` after them, so a [`Kept`] that keeps
/// all a record's fields and others never names them twice.
macro_rules! record_fields {
    ($($more:expr),* $(,)?) => {
        &[
    ("address", Whole),
    ("asked_by", Whole),
    ("counts", Whole),
    ("doing", Whole),
    ("events", Whole),
    ("fed", Whole),
    ("glyph", Whole),
    ("groups", Whole),
    ("here", Whole),
    ("id", Whole),
    ("jobs", Whole),
    ("joined", Whole),
    ("key", Whole),
    ("lead", Whole),
    ("lent", Whole),
    ("lines", Whole),
    ("machine", Whole),
    ("made_by", Whole),
    ("mission", Whole),
    ("model_name", Whole),
    ("name", Whole),
    ("orchestrated_by", Whole),
    ("presence", PRESENCE),
    ("quest", Whole),
    ("rehearsal", Whole),
    ("room", Only(&[("pressure", Only(&[("cpu", Whole)]))])),
    ("said", Whole),
    ("sensed_by", Whole),
    ("since", Whole),
    ("source", Whole),
    ("standing", Whole),
    ("started_by", Whole),
    ("state", Whole),
    ("step", Whole),
    ("swarm", Whole),
    ("systems", Whole),
    ("title", Whole),
    ("unjoined_since", Whole),
    ("wanted", Whole),
    ("wants", Whole),
    ("within", Whole),
    ("working_on", Whole),
            $($more),*
        ]
    };
}

/// What the networks read of a record: a team's, a session's, a
/// machine's or a receptor's fields, as `Mycelium::of`,
/// `Mycelium::sensing` and the swarm's names read them.
pub(super) const RECORD: Kept = Only(record_fields!());

/// What any of the networks' asks keeps of a record, as [`RECORD`] and
/// [`WOVEN`] do, for a record read before its answer's `id` says which
/// ask it answers: so it is never held whole, and is kept as its own ask
/// says once the id comes.
pub(super) const EARLY: Kept = Only(record_fields!(("bridges", Whole), ("cells", Whole)));

/// How an answer's records are kept: as their ask's, by its number, and
/// as `early` while which ask they answer isn't yet known, which keeps
/// all any ask does.
#[derive(Clone, Copy)]
pub(super) struct Keeping {
    /// What the ask numbered so keeps.
    pub by_ask: fn(u64) -> &'static Kept,
    /// What every ask keeps, together.
    pub early: &'static Kept,
}

/// What the networks read of a session's presence.
pub(crate) const PRESENCE: Kept = Only(&[
    ("addresses", Whole),
    ("cwd", Whole),
    ("ended", Whole),
    ("footer", Whole),
    ("paused", Whole),
    ("pausedBy", Whole),
    ("questInfo", Only(&[("short", Whole), ("title", Whole)])),
    ("repo", Whole),
    ("shares", Whole),
    ("state", Whole),
    ("subjects", Whole),
    ("trees", Whole),
    ("unreachableSince", Whole),
    (
        "usage",
        Only(&[
            ("context", Whole),
            ("pi.cost.usd", Only(&[("today", Whole)])),
            (
                "turns",
                Only(&[("last", Only(&[("at", Whole)])), ("today", Whole)]),
            ),
        ]),
    ),
]);

/// The paths of every field `kept` keeps whole, its keys joined by dots,
/// as a list asks a node for only those fields.
pub(super) fn paths(kept: &Kept) -> Vec<String> {
    match kept {
        Whole => Vec::new(),
        Only(fields) => fields
            .iter()
            .flat_map(|(key, under)| match under {
                Whole => vec![(*key).to_owned()],
                Only(_) => paths(under)
                    .into_iter()
                    .map(|path| format!("{key}.{path}"))
                    .collect(),
            })
            .collect(),
    }
}

/// The answers to the asks numbered from one to `many`, read from
/// `reading` as the node sends them: which ask each answers and why it was
/// refused, with each record it lists handed to `each` with its ask's
/// number as it is read, kept as `keeping` says for that ask. So an
/// answer's records are never all held unless `each` holds them, and a
/// reader making one small thing of each record holds only those. A
/// record sent before its answer's `id`, which a node never does since it
/// writes its fields in their names' order, is read as every ask keeps it
/// until the id says how its own does. Any other line, such as the
/// hello's, is read and let go.
///
/// # Errors
///
/// When the node hangs up first, or sends what isn't JSON, or a read
/// takes longer than the socket allows.
pub(super) fn answered(
    mut reading: impl io::BufRead,
    many: u64,
    keeping: Keeping,
    mut each: impl FnMut(u64, Value),
) -> io::Result<BTreeMap<u64, Value>> {
    let mut answers = BTreeMap::new();
    // A node answers a line each, and a line read whole parses several
    // times faster than serde_json reading the socket a byte at a time.
    let mut line = Vec::new();
    while (1..=many).any(|id| !answers.contains_key(&id)) {
        line.clear();
        if reading.read_until(b'\n', &mut line)? == 0 {
            return Err(io::Error::other("the node hung up before it answered"));
        }
        if line.trim_ascii().is_empty() {
            continue;
        }
        let answering = Answer {
            many,
            keeping,
            each: &mut each,
        };
        let mut json = serde_json::Deserializer::from_slice(&line);
        let answer = answering.deserialize(&mut json)?;
        json.end()?;
        if let Some(id) = answer["id"].as_u64().filter(|id| (1..=many).contains(id)) {
            answers.insert(id, answer);
        }
    }
    Ok(answers)
}

/// `value` kept as `kept` says, as if it had been read so: each field
/// kept looked up, rather than every field walked, since a presence is
/// mostly what isn't.
pub(crate) fn pruned(value: &Value, kept: &Kept) -> Value {
    match (kept, value) {
        (Only(fields), Value::Object(object)) => Value::Object(
            fields
                .iter()
                .filter_map(|(name, inner)| {
                    let each = object.get(*name)?;
                    Some(((*name).to_owned(), pruned(each, inner)))
                })
                .collect(),
        ),
        (Only(_), Value::Array(each)) => {
            Value::Array(each.iter().map(|one| pruned(one, kept)).collect())
        }
        (Whole | Only(_), _) => value.clone(),
    }
}

/// An answer read for which ask it answers and why it was refused, each
/// record it lists handed to `each` as it is read.
struct Answer<'a, F> {
    many: u64,
    keeping: Keeping,
    each: &'a mut F,
}

impl<'de, F: FnMut(u64, Value)> DeserializeSeed<'de> for Answer<'_, F> {
    type Value = Value;

    fn deserialize<D: de::Deserializer<'de>>(self, deserializer: D) -> Result<Value, D::Error> {
        deserializer.deserialize_map(self)
    }
}

impl<'de, F: FnMut(u64, Value)> Visitor<'de> for Answer<'_, F> {
    type Value = Value;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("an answer")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Value, A::Error> {
        let mut answer = Map::new();
        // A node sends an answer's `id` before its records, but records
        // come before it are held until it does, rather than lost.
        let mut early = Vec::new();
        let many = self.many;
        let asked = |answer: &Map<String, Value>| {
            answer
                .get("id")
                .and_then(Value::as_u64)
                .filter(|id| (1..=many).contains(id))
        };
        while let Some(key) = map.next_key::<String>()? {
            match key.as_str() {
                "id" | "error" => {
                    let value = map.next_value::<Value>()?;
                    answer.insert(key, value);
                }
                "records" => map.next_value_seed(Records {
                    id: asked(&answer),
                    keeping: self.keeping,
                    each: &mut *self.each,
                    early: &mut early,
                })?,
                _ => map.next_value::<IgnoredAny>().map(|_| ())?,
            }
        }
        if let Some(id) = asked(&answer) {
            for record in early {
                (self.each)(id, pruned(&record, (self.keeping.by_ask)(id)));
            }
        }
        Ok(Value::Object(answer))
    }
}

/// An answer's records, each handed to `each` as answering ask `id`, kept
/// as `keeping` says for it, or held in `early` as every ask keeps it
/// while which ask it answers isn't yet known.
struct Records<'a, F> {
    id: Option<u64>,
    keeping: Keeping,
    each: &'a mut F,
    early: &'a mut Vec<Value>,
}

impl<'de, F: FnMut(u64, Value)> DeserializeSeed<'de> for Records<'_, F> {
    type Value = ();

    fn deserialize<D: de::Deserializer<'de>>(self, deserializer: D) -> Result<(), D::Error> {
        deserializer.deserialize_any(self)
    }
}

impl<'de, F: FnMut(u64, Value)> Visitor<'de> for Records<'_, F> {
    type Value = ();

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("a list of records")
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<(), A::Error> {
        let kept = self.id.map_or(self.keeping.early, self.keeping.by_ask);
        while let Some(record) = seq.next_element_seed(Pruned(kept))? {
            match self.id {
                Some(id) => (self.each)(id, record),
                None => self.early.push(record),
            }
        }
        Ok(())
    }

    fn visit_unit<E>(self) -> Result<(), E> {
        Ok(())
    }
}

/// A JSON value read as a [`Kept`] says.
struct Pruned(&'static Kept);

impl<'de> DeserializeSeed<'de> for Pruned {
    type Value = Value;

    fn deserialize<D: de::Deserializer<'de>>(self, deserializer: D) -> Result<Value, D::Error> {
        match self.0 {
            Whole => crate::heard::word(deserializer),
            Only(fields) => Fields(fields).deserialize(deserializer),
        }
    }
}

/// A JSON value read for only these fields of each object in it.
#[derive(Clone, Copy)]
struct Fields(&'static [(&'static str, Kept)]);

impl<'de> DeserializeSeed<'de> for Fields {
    type Value = Value;

    fn deserialize<D: de::Deserializer<'de>>(self, deserializer: D) -> Result<Value, D::Error> {
        deserializer.deserialize_any(self)
    }
}

impl<'de> Visitor<'de> for Fields {
    type Value = Value;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("a JSON value")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Value, A::Error> {
        let mut kept = Map::new();
        while let Some(key) = map.next_key::<String>()? {
            match self.0.iter().find(|(name, _)| *name == key) {
                Some((_, inner)) => {
                    let value = map.next_value_seed(Pruned(inner))?;
                    kept.insert(key, value);
                }
                None => {
                    map.next_value::<IgnoredAny>()?;
                }
            }
        }
        Ok(Value::Object(kept))
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Value, A::Error> {
        let mut each = Vec::with_capacity(seq.size_hint().unwrap_or_default());
        while let Some(value) = seq.next_element_seed(self)? {
            each.push(value);
        }
        Ok(Value::Array(each))
    }

    fn visit_unit<E>(self) -> Result<Value, E> {
        Ok(Value::Null)
    }

    fn visit_none<E>(self) -> Result<Value, E> {
        Ok(Value::Null)
    }

    fn visit_bool<E>(self, value: bool) -> Result<Value, E> {
        Ok(Value::Bool(value))
    }

    fn visit_i64<E>(self, value: i64) -> Result<Value, E> {
        Ok(Value::from(value))
    }

    fn visit_u64<E>(self, value: u64) -> Result<Value, E> {
        Ok(Value::from(value))
    }

    fn visit_f64<E>(self, value: f64) -> Result<Value, E> {
        Ok(Value::from(value))
    }

    fn visit_str<E>(self, value: &str) -> Result<Value, E> {
        Ok(Value::from(value))
    }

    fn visit_string<E>(self, value: String) -> Result<Value, E> {
        Ok(Value::String(value))
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::{EARLY, Keeping, RECORD, answered, paths, pruned};
    use crate::networks::Mycelium;

    /// The record of a session at REEF01 as a node says it, whole,
    /// with `mission` as its mission.
    fn saying(mission: &Value) -> Value {
        json!({
            "key": "session:REEF01",
            "id": "01a1d045-d581-7000-8000-000000000000",
            "address": "REEF01",
            "title": "Reef",
            "state": "busy",
            "machine": "skiff",
            "groups": [],
            "landings": [{"ref": "world#1", "what": "A landing"}],
            "mission": mission,
        })
    }

    /// What the cell of the session at REEF01 says as its mission,
    /// where it says one, made of `record` as the networks keep it and
    /// said as a line of `mycelium networks -o json` says it.
    fn said_by_its_cell(record: &Value) -> Option<Value> {
        let kept = pruned(record, &RECORD);
        assert_eq!(
            kept.get("landings"),
            None,
            "what no network reads is let go"
        );
        let mycelium = Mycelium::of("work", &[], &[kept], &[]);
        let line = (mycelium.lines().into_iter())
            .find(|line| line["kind"] == "cell" && line["name"] == "REEF01")
            .expect("the session's cell has a line");
        line.get("mission").cloned()
    }

    // The networks pass a session's mission beside what it is
    // doing, whole as its node
    // judged it. A record is read for only the fields named here, so
    // one not named would reach no cell the command makes.
    #[test]
    fn a_records_mission_is_kept_whole_and_its_cell_says_it_as_judged() {
        let mission = json!({
            "purpose": "Carry the oars to the harbour",
            "end": {"standing": "keeper"},
            "by": "starter",
            "at": "2026-12-12T15:56:00.000Z",
            "changes": 2,
        });
        assert!(
            paths(&RECORD).contains(&"mission".to_owned()),
            "a node is asked for a record's mission by name, whole"
        );
        assert_eq!(
            pruned(&saying(&mission), &RECORD).get("mission"),
            Some(&mission),
            "a record's mission is kept whole"
        );
        assert_eq!(
            said_by_its_cell(&saying(&mission)),
            Some(mission.clone()),
            "and its cell says it whole, as it was judged"
        );
        let changed = |key: &str, said: Value| {
            let mut other = mission.clone();
            other[key] = said;
            other
        };
        for other in [
            changed("end", json!({"standing": "steward"})),
            changed("end", json!({"when": "dusk", "standing": "lead"})),
            changed("purpose", json!("a".repeat(241))),
            changed("at", json!("2026-12-12T15:56:00Z")),
            changed("changes", json!(-1)),
            changed("owner", json!("REEF01")),
            json!("Carry the oars to the harbour"),
            Value::Null,
        ] {
            assert_eq!(
                said_by_its_cell(&saying(&other)),
                None,
                "a record saying {other} makes a cell that says no mission"
            );
        }
    }

    // A rehearsal's want is left out of what its cell stands as only
    // where the session's row says it is a rehearsal too. A record
    // is read for only the fields named here, so a row's word not
    // named would reach no cell and every rehearsal's want would
    // show.
    #[test]
    fn a_records_word_that_its_session_is_a_rehearsal_is_kept() {
        const WORD: &str = "rehearsal";
        let mut record = saying(&Value::Null);
        record[WORD] = json!(true);
        assert!(
            paths(&RECORD).contains(&WORD.to_owned()),
            "a node is asked for a record's word of a rehearsal by name"
        );
        let kept = pruned(&record, &RECORD);
        assert_eq!(
            kept.get(WORD),
            Some(&json!(true)),
            "the word is kept as its node said it: {kept}"
        );
    }

    // A field kept whole is a word a session or another node said.
    // The library's own reader took a map of its one name as the text
    // under it, read again, so a title read as what that text spelled
    // and one whose text was no word cost the networks the whole
    // answer, as a number past any counted did. Each is read as it
    // was written, and one past reading is no word.
    #[test]
    fn a_word_kept_whole_is_read_as_written_and_one_past_reading_costs_no_answer() {
        let its_own = "$serde_json::private::RawValue";
        let sent = format!(
            "{{\"id\":1,\"records\":[{{\"address\":\"REEF01\",\
             \"title\":{{\"{its_own}\":\"\\\"Reef\\\"\"}},\
             \"doing\":{{\"{its_own}\":\"no word at all\"}},\"step\":1e999}}]}}\n"
        );
        let keeping = Keeping {
            by_ask: |_| &RECORD,
            early: &EARLY,
        };
        let mut records = Vec::new();
        let answers = answered(sent.as_bytes(), 1, keeping, |id, record| {
            records.push((id, record));
        });
        let answers = answers.unwrap_or_else(|why| panic!("{sent} is read as an answer: {why}"));
        assert_eq!(answers[&1]["id"], 1, "the ask it answers");
        assert_eq!(
            records,
            [(
                1,
                json!({
                    "address": "REEF01",
                    "title": { its_own: "\"Reef\"" },
                    "doing": { its_own: "no word at all" },
                    "step": null,
                })
            )],
            "each word of the record as the networks keep it"
        );
    }
}
