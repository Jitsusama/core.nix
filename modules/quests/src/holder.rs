//! The session that has each quest loaded, from the node's sessions
//! (mycelium's `session` kind), as the launcher's `Quests.qml` found it in
//! `Sessions.qml`'s running and parked: the quest its presence says it has
//! loaded, its questInfo's id before its older `quest`; one running stands
//! before one parked, and of those alike, this machine's before another's,
//! then the one that changed last. Never one of its `owns`, which also
//! names its folder, its repositories and its groups (85PKB2, 2026-12-01).
//! With it goes where that session says the quest stands (stands.rs), so
//! a holder that says otherwise is one that moved, and its row is owed.

use std::collections::BTreeMap;

use serde_json::Value;

use crate::stands::Stands;

/// A session holding a quest: its address, whether it's parked, its
/// memory given back until it's woken, and where it says the quest
/// stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Holder {
    pub address: String,
    pub parked: bool,
    pub stands: Stands,
}

/// What a session holds, as its record says: the quest it has loaded,
/// itself as that quest's holder, and what places it among the sessions
/// holding the same quest, whether it's on this machine and when it last
/// changed. It's all the rows read of a session, so a session said again
/// that holds as it held moves no row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Holding {
    quest: String,
    holder: Holder,
    here: bool,
    changed: i64,
}

/// What a session's record says it holds, where it runs or is parked and
/// has a quest loaded.
pub fn holding(record: &Value) -> Option<Holding> {
    let parked = match record.get("standing").and_then(Value::as_str) {
        Some("running") => false,
        Some("parked") => true,
        _ => return None,
    };
    let presence = record.get("presence")?;
    let quest = presence
        .pointer("/questInfo/id")
        .and_then(Value::as_str)
        .or_else(|| presence.get("quest")?.as_str())
        .filter(|quest| !quest.is_empty())?;
    let address = presence.get("addresses")?.get(0)?.as_str()?;
    let here = record.get("here").and_then(Value::as_bool).unwrap_or(true);
    let changed = record.get("changed").and_then(Value::as_i64).unwrap_or(0);
    let holder = Holder {
        address: address.to_owned(),
        parked,
        stands: Stands::of(record),
    };
    Some(Holding {
        quest: quest.to_owned(),
        holder,
        here,
        changed,
    })
}

/// Each quest's holder, by its id, from every session the node holds.
pub fn holders<'a>(sessions: impl Iterator<Item = &'a Value>) -> BTreeMap<String, Holder> {
    let all: Vec<Holding> = sessions.filter_map(holding).collect();
    of(all.iter())
}

/// Each quest's holder, by its id, from what every session holds.
pub fn of<'a>(holdings: impl Iterator<Item = &'a Holding>) -> BTreeMap<String, Holder> {
    let mut all: Vec<&Holding> = holdings.collect();
    all.sort_by(|a, b| {
        a.holder
            .parked
            .cmp(&b.holder.parked)
            .then_with(|| b.here.cmp(&a.here))
            .then_with(|| b.changed.cmp(&a.changed))
            .then_with(|| a.holder.address.cmp(&b.holder.address))
    });
    let mut by = BTreeMap::new();
    for one in all {
        by.entry(one.quest.clone())
            .or_insert_with(|| one.holder.clone());
    }
    by
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn session(address: &str, standing: &str, quest: &str, changed: i64) -> Value {
        json!({"key": format!("session:{address}"), "standing": standing, "changed": changed,
            "presence": {"addresses": [address], "owns": ["mesh"], "quest": quest}})
    }

    #[test]
    fn one_running_holds_its_quest_before_one_parked() {
        let sessions = [
            session("P", "parked", "QEST-A", 9),
            session("R", "running", "QEST-A", 1),
            session("S", "parked", "QEST-B", 1),
            session("C", "closed", "QEST-C", 1),
            session("N", "running", "", 1),
        ];
        let by = holders(sessions.iter());
        assert_eq!(by.len(), 2, "only running and parked sessions hold");
        assert_eq!(
            by["QEST-A"],
            Holder {
                address: "R".into(),
                parked: false,
                stands: Stands::default()
            }
        );
        assert!(by["QEST-B"].parked, "one parked still holds its hypha");
    }

    #[test]
    fn of_two_running_the_one_changed_last_holds_it() {
        let sessions = [
            session("OLD", "running", "QEST-A", 1),
            session("NEW", "running", "QEST-A", 5),
        ];
        assert_eq!(holders(sessions.iter())["QEST-A"].address, "NEW");
    }

    #[test]
    fn a_session_holds_the_quest_it_has_loaded_bare_or_whole_not_one_it_owns() {
        let mut scratch = session("S", "running", "F0BKO3", 9);
        // Started in another quest's scratch folder, it owns that folder's
        // name, but the quest it has loaded is its own.
        scratch["presence"]["owns"] = json!(["QEST-20261025-85PKB2"]);
        let mut info = session("I", "running", "QEST-20261001-OLDOLD", 1);
        info["presence"]["questInfo"] = json!({"id": "QEST-20261201-NEWNEW"});
        let by = holders([scratch, info].iter());
        assert_eq!(by["F0BKO3"].address, "S", "a bare hypha is held");
        assert!(
            !by.contains_key("QEST-20261025-85PKB2"),
            "a hypha only owned isn't held"
        );
        assert_eq!(
            by["QEST-20261201-NEWNEW"].address, "I",
            "its questInfo's quest, before an older one it names"
        );
        assert!(
            !by.contains_key("QEST-20261001-OLDOLD"),
            "the older isn't held"
        );
    }
}
