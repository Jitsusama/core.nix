//! A session of this machine's as a worker machine's node judges a
//! line against it ([`super`]): what it goes by, the groups it says
//! it is in, and whether it runs or parked.

use serde_json::Value;

use crate::record::{Session, State};

/// A session of this machine's, as a line is judged against it.
pub(super) struct SessionJudged {
    pub(super) session: String,
    pub(super) addresses: Vec<String>,
    pub(super) groups: Vec<String>,
    /// Whether its process runs, in a turn or waiting for one.
    pub(super) runs: bool,
    /// Whether its last word was that it parked, not that it ended.
    pub(super) parked: bool,
    /// Its session, what it goes by and the groups it says it is
    /// in, which a line is judged against once: a session that
    /// takes up another address or group is judged again.
    pub(super) key: String,
}

/// What `session` goes by: each address its presence lists, and the
/// one the node reads as its own.
fn goes_by(session: &Session) -> Vec<String> {
    let said = &session.presence;
    let listed = said.get("addresses").unwrap_or(&Value::Null);
    let mut addresses = crate::forage::judged_by(&session.id, listed);
    if !addresses.contains(&session.address) {
        addresses.push(session.address.clone());
    }
    addresses
}

/// Whether `session`'s last word was that it parked, not that it
/// ended.
fn parked(session: &Session) -> bool {
    let said = &session.presence;
    said.get("state").and_then(Value::as_str) == Some("parked")
        && said.get("ended").is_none_or(Value::is_null)
}

impl SessionJudged {
    pub(super) fn of(session: &Session) -> Self {
        let addresses = goes_by(session);
        let groups: Vec<String> = (session.presence.get("groups"))
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|group| group.as_str().map(str::to_owned))
            .collect();
        let key = [session.id.as_str(), &addresses.join(","), &groups.join(",")].join(" ");
        Self {
            key,
            session: session.id.clone(),
            addresses,
            groups,
            runs: matches!(session.state, State::Busy | State::Idle),
            parked: parked(session),
        }
    }

    pub(super) fn goes_by(&self, address: &str) -> bool {
        (self.addresses.iter()).any(|own| own.eq_ignore_ascii_case(address))
    }
}

/// The sessions of `machine` among `sessions`, each as a line is
/// judged against it. Who a presence says leads its session is read
/// by nothing here.
pub(super) fn read<'a>(
    sessions: impl Iterator<Item = &'a Session>,
    machine: &str,
) -> Vec<SessionJudged> {
    sessions
        .filter(|session| session.machine == machine)
        .map(SessionJudged::of)
        .collect()
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use serde_json::{Value, json};

    use super::SessionJudged;
    use crate::node::worker::tests::presence;
    use crate::store::Presence;

    /// Session 05f6 of skiff as a session, its presence saying `said`.
    fn judged(said: Value) -> SessionJudged {
        let presence = Presence {
            session: "05f6".to_owned(),
            body: Arc::new(said),
            elsewhere: None,
            lives: true,
            unreachable_since: None,
        };
        SessionJudged::of(&crate::mesh::session(&presence, "skiff").expect("a session"))
    }

    // A seat goes by what its presence is judged by, as its node's
    // gate holds it (`forage::judged_by`): the first it lists and of
    // the rest those it lists last, 64 in all. Until 11 December
    // 2026 it went by the first 64, so a line for the newest of one
    // that listed more was judged against no seat.
    #[test]
    fn a_session_that_lists_more_than_are_kept_goes_by_its_first_and_its_newest() {
        let mut said = presence("05f6", "3WRKR5");
        let older = (1..=70).map(|nth| format!("PAST{nth:02}"));
        let listed: Vec<String> = std::iter::once("3WRKR5".to_owned()).chain(older).collect();
        said["addresses"] = json!(listed);

        let session = judged(said);

        for name in ["3wrkr5", "PAST08", "PAST70"] {
            assert!(session.goes_by(name), "it goes by {name}");
        }
        assert!(
            !session.goes_by("PAST07"),
            "and not by its oldest past the 64"
        );
    }

    // Who a presence says leads its session is no part of what a
    // line is judged against: the session's key is the same with
    // that word and without it.
    #[test]
    fn a_sessions_key_says_nothing_of_who_its_presence_says_leads_it() {
        let mut said = presence("05f6", "3WRKR5");
        let plain = judged(said.clone()).key;
        said["orchestratedBy"] = json!("7WRKR1");
        assert_eq!(
            judged(said).key,
            plain,
            "a leader named is kept in no session's key"
        );
    }
}
