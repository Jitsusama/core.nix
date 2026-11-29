//! Each thing's key in the daemon's records, which the page's record map
//! holds each thing by: a key two things share is one record, the later
//! dropping the earlier, so a healthy machine could hide a failing one.
//!
//! A thing is keyed by its kind and the name its node gave it, as it was
//! given, so two whose names differ only by hidden or escape characters,
//! which a reader is shown alike, are kept apart: `machine:kite` and
//! `machine:kite%E2%80%8B`. The name is encoded as an address carries it
//! (homes.rs), so a key stays visible ASCII whatever the node wrote. A thing
//! the node gave no name is keyed by its place among those of its kind that
//! have none, in the node's order, `machine:#1`, so one the node named
//! "unnamed" keeps `machine:unnamed`. A name the node gives twice is keyed
//! by its showing from the second on, `machine:kite#2`. No encoded name
//! holds a `#`, so no name can make another thing's key. A machine is asked
//! for by the node's own name or by its key past its kind (`asked`), so
//! each of two given one name can be asked for.

use std::collections::HashMap;

use crate::homes::encoded;
use crate::record::Thing;

/// The key of a thing of `kind` the node named `own`, as `System::machine`
/// asks for one; none for no name, since a thing the node named none is
/// known only by its place.
pub fn of(kind: &str, own: &str) -> Option<String> {
    (!own.is_empty()).then(|| format!("{kind}:{}", encoded(own)))
}

/// The keys a thing of `kind` asked for as `name` may hold, in the order
/// they are tried: the key of the name the node gave it, then `name` as its
/// key past its kind, `kite#2` or `#1`, so one given a name another was
/// given first, or given none, can be asked for too. The node's own name
/// comes first, so a machine it named `kite#2` is still found by it.
pub fn asked(kind: &str, name: &str) -> impl Iterator<Item = String> {
    let key = (!name.is_empty()).then(|| format!("{kind}:{name}"));
    of(kind, name).into_iter().chain(key)
}

/// The name `thing` is asked for by, as `asked` finds it and a home's
/// address names it: the node's own where it keys the thing, else its key
/// past its kind, `kite#2` for the second given a name; none for one the
/// node gave none, which is known only by its place.
pub fn name(thing: &Thing) -> Option<String> {
    let own = thing.own.as_deref()?;
    if of(thing.kind, own).as_deref() == Some(thing.key.as_str()) {
        return Some(own.to_owned());
    }
    let past = thing.key.strip_prefix(thing.kind)?.strip_prefix(':')?;
    Some(past.to_owned())
}

/// Whether `thing` is the machine `here` names, the one the system was read
/// on, by its key: a second given its name, or one given none, is not.
pub fn here(thing: &Thing, here: &str) -> bool {
    of("machine", here).as_deref() == Some(thing.key.as_str())
}

/// Gives each of `things` a key no other of them holds. They are taken in
/// the node's order rather than one that changes as they stand, so a key
/// follows a thing rather than its health.
pub fn keyed<'a>(things: impl IntoIterator<Item = &'a mut Thing>) {
    let mut seen: HashMap<String, usize> = HashMap::new();
    let mut nameless: HashMap<&str, usize> = HashMap::new();
    for thing in things {
        let Some(key) = thing.own.as_deref().and_then(|own| of(thing.kind, own)) else {
            let place = nameless.entry(thing.kind).or_default();
            *place += 1;
            thing.key = format!("{}:#{place}", thing.kind);
            continue;
        };
        let showing = seen.entry(key.clone()).or_default();
        *showing += 1;
        thing.key = match *showing {
            1 => key,
            showing => format!("{key}#{showing}"),
        };
    }
}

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
    /// The system a node makes that names two machines kite, read on the
    /// first, which it says first.
    fn twice() -> System {
        let realm = json!({"Ok": {"Machines": [
            {"name": "kite", "state": "ready"},
            {"name": "kite", "state": "unreachable"},
        ]}});
        System {
            machine: "kite".to_owned(),
            read_at: "2026-11-28T12:00:00Z".to_owned(),
            parts: vec![machines(&Ok(realm), &Err(String::new()), None, None, None)],
        }
    }

    #[test]
    fn a_machine_is_asked_for_by_its_key_as_well_as_the_node_s_own_name() {
        let twice = twice();
        let asked = |name: &str| twice.machine(name).map(|said| said["key"].clone());
        assert_eq!(
            asked("kite#2"),
            Some(json!("machine:kite#2")),
            "the second machine given a name is found by its key, not taken for the first"
        );
        assert_eq!(
            asked("kite"),
            Some(json!("machine:kite")),
            "the name the node gave twice still finds the first it gave it"
        );
        assert_eq!(
            system().machine("#2").map(|said| said["key"].clone()),
            Some(json!("machine:#2")),
            "a machine the node gave no name is found by its key, its place"
        );
    }

    #[test]
    fn a_machine_given_a_name_twice_has_a_home_of_its_own() {
        let mut system = twice();
        let rows = json!({"sites": [
            {"path": "system/", "homes": [{"kind": "machine", "address": "#machine={name}"}]},
        ]});
        Homes::from_sites(&rows, |_| None).place(&mut system);
        let records = system.records();
        let address = |key: &str| record(&records, key)["address"].clone();
        assert_eq!(
            (address("machine:kite"), address("machine:kite#2")),
            (
                json!("system/#machine=kite"),
                json!("system/#machine=kite%232")
            ),
            "the second machine given a name is addressed by its key, so its home leads to it"
        );
    }
}
