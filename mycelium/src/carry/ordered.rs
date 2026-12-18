//! The carry a node tells a session to make of itself, under the
//! session's own name and never as the person: the steer act
//! `ordered-carry`, which nothing that trusts the person's own `carry`
//! trusts, and the act a session asks it with. Each such carry is kept
//! as a line, so the person sees who asked it and why.
//!
//! Which hypha a session is of is read here from the hyphae's records
//! the node serves, each naming the sessions attached to it: the one
//! record that holds the session, never what a session says of itself,
//! a presence's word or `PI_QUEST`'s.

use serde_json::Value;

pub(in crate::carry) mod keeps;
pub mod lands;
pub use keeps::keep;

/// The steer act a node tells a session to carry itself with.
pub const ACT: &str = "ordered-carry";

/// The steer act a session asks its own carry with. The node takes it
/// only from the session it carries, and puts it in that session's inbox
/// as an [`ACT`] stamped with the session's own address, so it arrives
/// as carried by itself, never by the person or another session.
pub const ITSELF: &str = "self-carry";

/// A session, as the node's record and the kernel tell it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Known<'a> {
    /// Its own id, as its presence and the quests' records name it.
    pub session: &'a str,
    /// The address it goes by.
    pub address: &'a str,
}

/// The id of the one quest whose record, among `quests`, holds `session`.
///
/// # Errors
///
/// When none does, or more than one.
pub fn quest_of(session: Known, quests: &[Value]) -> Result<String, String> {
    holding(session, quests).map(|quest| id_of(quest).unwrap_or_default().to_owned())
}

/// Whether any quest's record among `quests` holds the session `session`.
#[must_use]
pub fn holds(session: &str, quests: &[Value]) -> bool {
    quests.iter().any(|quest| attaches(quest, session))
}

/// Whether quest `quest`'s record is the one among `quests` that holds
/// the session `session`, and no other's does: the proof a node's
/// ordered steer asks of a parked session ([`quest_of`]), which a session
/// two records hold, or another quest's, never gives.
#[must_use]
pub fn held_only_by(session: &str, quest: &str, quests: &[Value]) -> bool {
    let holding: Vec<&Value> = quests
        .iter()
        .filter(|record| attaches(record, session))
        .collect();
    matches!(holding.as_slice(), [one] if id_of(one) == Some(quest))
}

/// Whether `quest`'s record says it is open: neither concluded nor
/// retired, as an index of quests can list one that ended a while.
#[must_use]
pub fn open(quest: &Value) -> bool {
    !matches!(
        quest.get("status").and_then(Value::as_str),
        Some("concluded" | "retired")
    )
}

/// The id of `quest`, as its record names it.
#[must_use]
pub fn id(quest: &Value) -> &str {
    id_of(quest).unwrap_or_default()
}

/// Whether `quest`'s record attaches the session `session`.
#[must_use]
pub fn attached(quest: &Value, session: &str) -> bool {
    attaches(quest, session)
}

/// The one quest's record among `quests` that holds `session`.
fn holding<'a>(session: Known, quests: &'a [Value]) -> Result<&'a Value, String> {
    let holding: Vec<&Value> = quests
        .iter()
        .filter(|quest| attaches(quest, session.session))
        .collect();
    match holding.as_slice() {
        [one] => Ok(*one),
        [] => Err(format!(
            "no hypha's record holds {}'s session, so who orchestrates it can't be told",
            session.address
        )),
        many => {
            let ids: Vec<&str> = many.iter().filter_map(|quest| id_of(quest)).collect();
            Err(format!(
                "{}'s session is held by {}, so who orchestrates it can't be told",
                session.address,
                ids.join(" and ")
            ))
        }
    }
}

/// Whether `quest`'s record attaches the session `session`.
fn attaches(quest: &Value, session: &str) -> bool {
    quest
        .get("sessions")
        .and_then(Value::as_array)
        .is_some_and(|sessions| sessions.iter().any(|one| one.as_str() == Some(session)))
}

/// A quest's id, as its record names it.
fn id_of(quest: &Value) -> Option<&str> {
    quest.get("id").and_then(Value::as_str)
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::{Known, keep};

    /// The quests' records of a realm where WCJQSG orchestrates MYCELI,
    /// MYCELI holds HARBOR, and WM4KSZ stands alone above THREAD, each
    /// with the sessions attached to it.
    fn quests() -> Vec<Value> {
        vec![
            json!({"id": "QEST-20261007-WCJQSG", "address": "WCJQSG", "orchestrator": null,
                   "sessions": ["s-steward"]}),
            json!({"id": "QEST-20261013-MYCELI", "address": "MYCELI", "orchestrator": "WCJQSG",
                   "parent": "QEST-20261007-WCJQSG", "sessions": ["s-owner"]}),
            json!({"id": "QEST-20261108-OSPHT4", "address": "OSPHT4", "orchestrator": "WCJQSG",
                   "parent": "QEST-20261007-WCJQSG", "sessions": ["s-weigh"]}),
            json!({"id": "QEST-20261115-HARBOR", "address": "HARBOR", "orchestrator": "WCJQSG",
                   "parent": "QEST-20261013-MYCELI", "sessions": ["s-harbour"]}),
            json!({"id": "QEST-20261109-WM4KSZ", "address": "WM4KSZ", "orchestrator": null,
                   "sessions": ["s-basin"]}),
            json!({"id": "QEST-20261109-THREAD", "address": "THREAD", "orchestrator": "WM4KSZ",
                   "parent": "QEST-20261109-WM4KSZ", "sessions": ["s-threads"]}),
        ]
    }

    fn known<'a>(session: &'a str, address: &'a str) -> Known<'a> {
        Known { session, address }
    }

    #[test]
    fn a_quest_an_index_lists_as_ended_is_not_open() {
        for (status, is_open) in [
            (json!("active"), true),
            (json!("paused"), true),
            (json!(null), true),
            (json!("concluded"), false),
            (json!("retired"), false),
        ] {
            assert_eq!(
                super::open(&json!({"id": "QEST-1-HARBOR", "status": status})),
                is_open,
                "a quest whose status is {status}"
            );
        }
    }

    #[test]
    fn each_carry_ordered_is_kept_as_a_line() {
        let dir = tempfile::tempdir().expect("a folder");
        let file = dir.path().join("state").join("carries.jsonl");
        let first = json!({"by": "WCJQSG", "address": "HARBOR", "why": "its camera"});
        let second = json!({"by": "WM4KSZ", "address": "THREAD", "why": "the Mac"});
        keep(&file, &first).expect("kept");
        keep(&file, &second).expect("kept");
        let lines: Vec<Value> = std::fs::read_to_string(&file)
            .expect("read")
            .lines()
            .map(|line| serde_json::from_str(line).expect("JSON"))
            .collect();
        assert_eq!(lines, [first, second], "each whole, in order");
    }

    #[test]
    fn a_carry_kept_after_a_torn_line_starts_a_line_of_its_own() {
        let dir = tempfile::tempdir().expect("a folder");
        let file = dir.path().join("carries.jsonl");
        std::fs::write(&file, b"{\"session\": \"s-\xc3").expect("torn");
        let line = json!({"by": "WCJQSG", "address": "HARBOR", "why": "its camera"});
        keep(&file, &line).expect("kept");
        let bytes = std::fs::read(&file).expect("read");
        let last = bytes
            .split(|byte| *byte == b'\n')
            .rfind(|one| !one.is_empty())
            .expect("a line");
        assert_eq!(
            serde_json::from_slice::<Value>(last).ok(),
            Some(line),
            "the torn line is left as it was, and the carry is whole after it"
        );
    }

    // A lead's order of 9 December 2026: the record took whatever
    // mode its maker's mask left it, so who else could read it, or
    // write it, hung on how the node was started.
    #[test]
    fn a_record_of_carries_is_made_for_its_own_account_alone() {
        use std::os::unix::fs::PermissionsExt as _;
        let dir = tempfile::tempdir().expect("a folder");
        let file = dir.path().join("state").join("carries.jsonl");
        let line = json!({"by": "WCJQSG", "address": "HARBOR", "why": "its camera"});
        keep(&file, &line).expect("kept");
        let mode = std::fs::metadata(&file).expect("it stands").permissions();
        assert_eq!(
            mode.mode() & 0o777,
            0o600,
            "its own account's to read and write, and no other's"
        );
    }

    // And one made before then, which others may read, is shut to
    // them as it is written again.
    #[test]
    fn a_record_of_carries_others_may_read_is_shut_to_them_as_it_is_written_again() {
        use std::os::unix::fs::PermissionsExt as _;
        let dir = tempfile::tempdir().expect("a folder");
        let file = dir.path().join("carries.jsonl");
        let first = json!({"by": "WCJQSG", "address": "HARBOR", "why": "its camera"});
        std::fs::write(&file, format!("{first}\n")).expect("a line kept before");
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644)).expect("its mode");
        let second = json!({"by": "WM4KSZ", "address": "THREAD", "why": "the Mac"});
        keep(&file, &second).expect("kept");
        let mode = std::fs::metadata(&file).expect("it stands").permissions();
        assert_eq!(mode.mode() & 0o777, 0o600, "it is shut to others");
        let lines = std::fs::read_to_string(&file).expect("read");
        assert_eq!(lines, format!("{first}\n{second}\n"), "and keeps each line");
    }

    // One another account could write stays as it stands: shut, a
    // look would believe what was written into it while it stood
    // open, which it refuses while the file shows it could be.
    #[test]
    fn a_record_of_carries_another_could_write_is_left_as_it_stands() {
        use std::os::unix::fs::PermissionsExt as _;
        let dir = tempfile::tempdir().expect("a folder");
        let file = dir.path().join("carries.jsonl");
        let first = json!({"by": "WCJQSG", "address": "HARBOR", "why": "its camera"});
        std::fs::write(&file, format!("{first}\n")).expect("a line kept before");
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o664)).expect("its mode");
        let second = json!({"by": "WM4KSZ", "address": "THREAD", "why": "the Mac"});
        keep(&file, &second).expect("kept");
        let mode = std::fs::metadata(&file).expect("it stands").permissions();
        assert_eq!(mode.mode() & 0o777, 0o664, "its mode is as it was");
        let lines = std::fs::read_to_string(&file).expect("read");
        assert_eq!(
            lines,
            format!("{first}\n{second}\n"),
            "and the line is kept"
        );
    }

    // A session works on the one hypha whose record holds it: held
    // by none, or by two, it is no one hypha's.
    #[test]
    fn a_session_is_of_the_one_hypha_whose_record_holds_it() {
        assert_eq!(
            super::quest_of(known("s-harbour", "HARBOR"), &quests()),
            Ok("QEST-20261115-HARBOR".to_owned()),
            "HARBOR's record alone holds its session"
        );
        assert!(
            super::quest_of(known("s-stray", "STRAY1"), &quests()).is_err(),
            "a session no record holds is of no hypha"
        );
        let mut twice = quests();
        twice[5]["sessions"] = json!(["s-threads", "s-harbour"]);
        assert!(
            super::quest_of(known("s-harbour", "HARBOR"), &twice).is_err(),
            "nor is one two records hold"
        );
    }
}
