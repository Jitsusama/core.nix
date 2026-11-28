//! Each thing's key in the daemon's records, which the page's record map
//! holds each thing by: a key two things share is one record, the later
//! dropping the earlier, so a healthy machine could hide a failing one.

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use crate::homes::Homes;
    use crate::parts::machines;
    use crate::record::System;

    /// What `mycelium machines` answers for machines whose names read alike
    /// once plain, or that have none, and for a builder of each kind.
    fn realm() -> Value {
        json!({"Ok": {
            "Machines": [
                {"name": "kite", "state": "ready"},
                {"name": "kite\u{200b}", "state": "unreachable"},
                {"state": "ready"},
                {"name": "", "state": "unreachable"},
                {"name": "unnamed", "state": "ready"},
            ],
            "Builders": [
                {"name": "kite", "state": "answering"},
                {"state": "not answering"},
            ],
        }})
    }

    /// The system those machines make, each with its own sessions.
    fn system() -> System {
        let health = json!({"sessions": {
            "kite": {"busy": 1, "idle": 0, "ended": 0},
            "kite\u{200b}": {"busy": 4, "idle": 0, "ended": 0},
        }});
        System {
            machine: "kite".to_owned(),
            read_at: "2026-11-28T12:00:00Z".to_owned(),
            parts: vec![machines(&Ok(realm()), &Ok(health), None, None, None)],
        }
    }

    /// The record `key` names among `records`.
    fn record<'a>(records: &'a [Value], key: &str) -> &'a Value {
        records
            .iter()
            .find(|record| record["key"] == key)
            .unwrap_or_else(|| {
                let keys: Vec<&Value> = records.iter().map(|record| &record["key"]).collect();
                panic!("no record is keyed {key}, only {keys:?}")
            })
    }

    #[test]
    fn every_machine_and_builder_keeps_a_record_of_its_own() {
        let records = system().records();
        let mut keys: Vec<&str> = records[2..]
            .iter()
            .filter_map(|record| record["key"].as_str())
            .collect();
        assert_eq!(
            records[1]["things"],
            json!(keys),
            "the part names its things by the keys their own records carry"
        );
        keys.sort_unstable();
        assert_eq!(
            keys,
            [
                "builder:#1",
                "builder:kite",
                "machine:#1",
                "machine:#2",
                "machine:kite",
                "machine:kite%E2%80%8B",
                "machine:unnamed",
            ],
            "each thing is keyed by the node's own name, encoded as an address carries it, \
             and one the node gave none by its place among those, so no two share a key"
        );
        let hidden = record(&records, "machine:kite%E2%80%8B");
        assert_eq!(
            (&hidden["name"], &hidden["health"]),
            (&json!("kite"), &json!("bad")),
            "the machine out of reach is still shown plainly, and still bad"
        );
        assert_eq!(
            record(&records, "machine:kite")["health"],
            "good",
            "the machine in reach keeps its own record beside it"
        );
    }

    #[test]
    fn a_machine_is_asked_for_by_the_node_s_own_name() {
        let system = system();
        let asked = |name: &str| system.machine(name).map(|said| said["key"].clone());
        assert_eq!(
            asked("kite\u{200b}"),
            Some(json!("machine:kite%E2%80%8B")),
            "a machine is found by the name the node gave it, hidden characters and all"
        );
        assert_eq!(
            asked("kite"),
            Some(json!("machine:kite")),
            "the plain name finds the machine the node named so, not one shown alike"
        );
        assert_eq!(
            asked("unnamed"),
            Some(json!("machine:unnamed")),
            "a machine the node named unnamed is found, not one it gave no name"
        );
        assert_eq!(
            asked(""),
            None,
            "no name finds a machine the node named none"
        );
    }

    #[test]
    fn a_machine_s_sessions_are_found_by_the_node_s_own_name() {
        let records = system().records();
        let busy = |key: &str| record(&records, key)["ties"]["cells"]["busy"].clone();
        assert_eq!(
            (busy("machine:kite"), busy("machine:kite%E2%80%8B")),
            (json!(1), json!(4)),
            "each machine shown as kite carries the sessions the node keys by its own name"
        );
    }

    #[test]
    fn a_machine_s_home_is_addressed_by_the_node_s_own_name_and_a_nameless_one_none() {
        let mut system = system();
        let rows = json!({"sites": [
            {"path": "system/", "homes": [{"kind": "machine", "address": "#machine={name}"}]},
        ]});
        Homes::from_sites(&rows, |_| None).place(&mut system);
        let records = system.records();
        let address = |key: &str| record(&records, key)["address"].clone();
        assert_eq!(
            [
                address("machine:kite"),
                address("machine:kite%E2%80%8B"),
                address("machine:unnamed"),
            ],
            [
                json!("system/#machine=kite"),
                json!("system/#machine=kite%E2%80%8B"),
                json!("system/#machine=unnamed"),
            ],
            "a home's address names the machine as the node does, so it leads to that one"
        );
        assert_eq!(
            (address("machine:#1"), address("machine:#2")),
            (Value::Null, Value::Null),
            "a machine the node gave no name has no home's address, which would name none"
        );
    }
}
