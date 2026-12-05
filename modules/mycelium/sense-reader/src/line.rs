//! The lines a host's program is given and gives back, and what a round
//! keeps of them.
//!
//! A program reads a JSON line a unit, `{"unit": PATH, "fields": {...}}`:
//! each wanted unit of its host, and each unit an earlier program of the
//! host said something of, with what was said. It writes a line a change,
//! `{"unit": PATH, "fields": {...}, "ends": false}`: what the change
//! holds now, whole for the fields the program owns. A unit it won't
//! read whole is `{"unit": PATH, "refused": WHY}`, which stays here.
//!
//! What the programs of one host said of a unit is handed to mycelium as
//! one line, a later program's field over an earlier one's. Whether a
//! change has ended is the program's to say, never made up here, and
//! where the line says the change's `state` it is left out: mycelium
//! reads it from the state, and refuses a line whose two disagree.

use std::collections::BTreeMap;

use serde_json::{Map, Value, json};

use crate::unit::Unit;

/// The longest line a program may say, well past a change's fields: 20
/// failed checks' names run to a few kilobytes.
pub const LONGEST: usize = 64 * 1024;

/// The most of a refusal's reason that is said on, in bytes.
const LONGEST_REASON: usize = 100;

/// What one line of a program's output says.
#[derive(Debug, Clone, PartialEq)]
pub enum Line {
    /// What a change holds now.
    Holds {
        unit: Unit,
        fields: Map<String, Value>,
        ends: Option<bool>,
    },
    /// A unit the program won't read, and why, in plain letters.
    Refused { unit: Unit, why: String },
}

impl Line {
    /// What `line` says, or none where it isn't a program's line: not one
    /// JSON object, naming no unit, or holding fields that aren't an
    /// object or an `ends` that isn't true or false.
    pub fn parse(line: &str) -> Option<Self> {
        if line.len() > LONGEST {
            return None;
        }
        let Value::Object(mut said) = serde_json::from_str(line).ok()? else {
            return None;
        };
        let unit = Unit::parse(said.get("unit")?.as_str()?)?;
        if let Some(why) = said.get("refused") {
            let why = plain(why.as_str()?);
            return Some(Self::Refused { unit, why });
        }
        let ends = match said.get("ends") {
            None => None,
            Some(Value::Bool(ends)) => Some(*ends),
            Some(_) => return None,
        };
        let Some(Value::Object(fields)) = said.remove("fields") else {
            return None;
        };
        Some(Self::Holds { unit, fields, ends })
    }
}

/// `why` as it may be said in the journal: its letters, digits, spaces
/// and plain marks alone, cut short, since a program's reason may quote
/// what its host said.
fn plain(why: &str) -> String {
    why.chars()
        .filter(|each| each.is_ascii_alphanumeric() || matches!(each, ' ' | '.' | ',' | '\'' | '-'))
        .take(LONGEST_REASON)
        .collect()
}

/// What the programs of one host have said so far of each unit.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Read {
    held: BTreeMap<Unit, Held>,
}

/// What is held of one unit.
#[derive(Debug, Default, Clone, PartialEq)]
struct Held {
    fields: Map<String, Value>,
    ends: Option<bool>,
}

impl Read {
    /// Keeps what a program said of `unit` over what an earlier one did:
    /// each field it names, and whether the change ended where it says.
    pub fn take(&mut self, unit: Unit, fields: Map<String, Value>, ends: Option<bool>) {
        let held = self.held.entry(unit).or_default();
        held.fields.extend(fields);
        held.ends = ends.or(held.ends);
    }

    /// What the next program of the host reads: each of `wanted` with
    /// what was said of it, then each unit beneath one that an earlier
    /// program said something of, a line each.
    pub fn asks(&self, wanted: &[Unit]) -> String {
        let empty = Map::new();
        let asked = wanted.iter().map(|unit| {
            let fields = self.held.get(unit).map_or(&empty, |held| &held.fields);
            (unit, fields)
        });
        let said = self
            .held
            .iter()
            .filter(|(unit, _)| !wanted.contains(unit))
            .map(|(unit, held)| (unit, &held.fields));
        lines(
            asked
                .chain(said)
                .map(|(unit, fields)| json!({"unit": unit.as_str(), "fields": fields})),
        )
    }

    /// The lines for a node whose cells want `wanted`: each unit said
    /// something of that one of those holds, a line each.
    pub fn found(&self, wanted: &[Unit]) -> String {
        let held = self
            .held
            .iter()
            .filter(|(unit, _)| wanted.iter().any(|wanted| wanted.holds(unit)));
        lines(held.map(|(unit, held)| {
            let mut line = json!({"unit": unit.as_str(), "fields": held.fields});
            if let Some(ends) = held.ends
                && !held.fields.contains_key("state")
            {
                line["ends"] = Value::Bool(ends);
            }
            line
        }))
    }

    /// Everything `other` holds, kept beside this.
    pub fn extend(&mut self, other: Self) {
        for (unit, held) in other.held {
            self.take(unit, held.fields, held.ends);
        }
    }
}

/// Each of `values` as JSON on a line of its own.
fn lines(values: impl Iterator<Item = Value>) -> String {
    values.fold(String::new(), |mut all, value| {
        all.push_str(&value.to_string());
        all.push('\n');
        all
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unit(said: &str) -> Unit {
        Unit::parse(said).unwrap_or_else(|| panic!("{said} is a unit"))
    }

    fn fields(said: &Value) -> Map<String, Value> {
        said.as_object().expect("an object").clone()
    }

    const TERN: &str = "changes/git.example/jsama/tern";

    #[test]
    fn a_program_s_line_says_what_a_change_holds_or_what_it_refuses() {
        let holds = Line::parse(
            r#"{"unit": "changes/git.example/jsama/tern/12",
                "fields": {"checks": "failing", "failing": 2}, "ends": false}"#,
        );
        assert_eq!(
            holds,
            Some(Line::Holds {
                unit: unit("changes/git.example/jsama/tern/12"),
                fields: fields(&json!({"checks": "failing", "failing": 2})),
                ends: Some(false),
            })
        );
        let refused = Line::parse(
            r#"{"unit": "changes/git.example/jsama",
                "refused": "too many beneath it\u001b[31m <b>"}"#,
        );
        assert_eq!(
            refused,
            Some(Line::Refused {
                unit: unit("changes/git.example/jsama"),
                why: "too many beneath it31m b".to_owned(),
            })
        );
    }

    #[test]
    fn what_is_no_line_of_a_program_is_none() {
        let long = format!(
            r#"{{"unit": "{TERN}/12", "fields": {{"failed": ["{}"]}}}}"#,
            "a".repeat(LONGEST)
        );
        for line in [
            "",
            "moved 1, same 0",
            "[]",
            r#"{"fields": {}}"#,
            r#"{"unit": "changes", "fields": {}}"#,
            r#"{"unit": "changes/git.example/jsama/tern/12"}"#,
            r#"{"unit": "changes/git.example/jsama/tern/12", "fields": []}"#,
            r#"{"unit": "changes/git.example/jsama/tern/12", "fields": {}, "ends": "no"}"#,
            r#"{"unit": "changes/git.example/jsama/tern/12", "refused": 3}"#,
            long.as_str(),
        ] {
            assert_eq!(Line::parse(line), None, "{line}");
        }
    }

    #[test]
    fn a_later_program_s_field_is_kept_over_an_earlier_one_s() {
        let twelve = unit("changes/git.example/jsama/tern/12");
        let mut read = Read::default();
        read.take(
            twelve.clone(),
            fields(&json!({"checks": "failing", "failed": ["lint"], "advice": "none"})),
            None,
        );
        read.take(twelve, fields(&json!({"advice": "findings"})), None);
        assert_eq!(
            read.found(&[unit(TERN)]),
            format!(
                "{}\n",
                json!({"unit": "changes/git.example/jsama/tern/12",
                       "fields": {"advice": "findings", "checks": "failing", "failed": ["lint"]}})
            )
        );
    }

    #[test]
    fn whether_a_change_ended_is_said_only_as_a_program_said_it_and_never_beside_its_state() {
        let mut read = Read::default();
        read.take(
            unit("changes/git.example/jsama/tern/1"),
            fields(&json!({"head": "abc1234"})),
            None,
        );
        read.take(
            unit("changes/git.example/jsama/tern/2"),
            fields(&json!({"head": "abc1234"})),
            Some(true),
        );
        read.take(
            unit("changes/git.example/jsama/tern/3"),
            fields(&json!({"state": "merged"})),
            Some(true),
        );
        let said: Vec<Value> = read
            .found(&[unit(TERN)])
            .lines()
            .map(|line| serde_json::from_str(line).expect("a JSON line"))
            .collect();
        assert_eq!(
            said,
            [
                json!({"unit": "changes/git.example/jsama/tern/1", "fields": {"head": "abc1234"}}),
                json!({"unit": "changes/git.example/jsama/tern/2", "fields": {"head": "abc1234"},
                       "ends": true}),
                json!({"unit": "changes/git.example/jsama/tern/3", "fields": {"state": "merged"}}),
            ]
        );
    }

    #[test]
    fn a_node_is_handed_only_what_its_own_cells_want() {
        let mut read = Read::default();
        for said in [
            "changes/git.example/jsama/tern/12",
            "changes/git.example/jsama/skiff/3",
        ] {
            read.take(unit(said), fields(&json!({"state": "open"})), None);
        }
        let found = read.found(&[unit("changes/git.example/jsama/skiff")]);
        assert_eq!(
            found,
            format!(
                "{}\n",
                json!({"unit": "changes/git.example/jsama/skiff/3", "fields": {"state": "open"}})
            )
        );
        assert_eq!(
            read.found(&[]),
            "",
            "a node wanting nothing is handed nothing"
        );
    }

    #[test]
    fn the_next_program_reads_each_wanted_unit_and_what_the_earlier_ones_said() {
        let wanted = [unit("changes/git.example/jsama/skiff/3"), unit(TERN)];
        let mut read = Read::default();
        assert_eq!(
            read.asks(&wanted),
            format!(
                "{}\n{}\n",
                json!({"unit": "changes/git.example/jsama/skiff/3", "fields": {}}),
                json!({"unit": TERN, "fields": {}}),
            ),
            "the first program reads the wanted units alone"
        );
        read.take(wanted[0].clone(), fields(&json!({"state": "open"})), None);
        read.take(
            unit("changes/git.example/jsama/tern/12"),
            fields(&json!({"state": "open"})),
            Some(false),
        );
        assert_eq!(
            read.asks(&wanted),
            format!(
                "{}\n{}\n{}\n",
                json!({"unit": "changes/git.example/jsama/skiff/3", "fields": {"state": "open"}}),
                json!({"unit": TERN, "fields": {}}),
                json!({"unit": "changes/git.example/jsama/tern/12", "fields": {"state": "open"}}),
            ),
        );
    }
}
