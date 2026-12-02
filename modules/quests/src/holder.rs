//! The session that has each quest loaded, from the node's sessions
//! (mycelium's `session` kind), as the launcher's `Quests.qml` found it in
//! `Sessions.qml`'s running and parked: the quest its presence says it has
//! loaded, its questInfo's id before its older `quest`; one running stands
//! before one parked, and of those alike, this machine's before another's,
//! then the one that changed last. Never one of its `owns`, which also
//! names its folder, its repositories and its groups (85PKB2, 2026-12-01).

use std::collections::BTreeMap;

use serde_json::Value;

/// A session holding a quest: its address, and whether it's parked, its
/// memory given back until it's woken.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Holder {
    pub address: String,
    pub parked: bool,
}

/// A session's record's quest, address and how it stands, where it runs
/// or is parked and has a quest loaded.
fn held(record: &Value) -> Option<(String, Holder, bool, i64)> {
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
    };
    Some((quest.to_owned(), holder, here, changed))
}

/// Each quest's holder, by its id, from every session the node holds.
pub fn holders<'a>(sessions: impl Iterator<Item = &'a Value>) -> BTreeMap<String, Holder> {
    let mut all: Vec<_> = sessions.filter_map(held).collect();
    all.sort_by(|(_, a, a_here, a_changed), (_, b, b_here, b_changed)| {
        a.parked
            .cmp(&b.parked)
            .then_with(|| b_here.cmp(a_here))
            .then_with(|| b_changed.cmp(a_changed))
            .then_with(|| a.address.cmp(&b.address))
    });
    let mut by = BTreeMap::new();
    for (quest, holder, _, _) in all {
        by.entry(quest).or_insert(holder);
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
                parked: false
            }
        );
        assert!(by["QEST-B"].parked, "one parked still holds its quest");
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
        assert_eq!(by["F0BKO3"].address, "S", "a bare quest is held");
        assert!(
            !by.contains_key("QEST-20261025-85PKB2"),
            "a quest only owned isn't held"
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
