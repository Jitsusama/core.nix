//! What of this machine's sessions a worker reads, so a worker's link
//! sends only that.
//!
//! A node once sent every one of its sessions whole to each machine it
//! made, as each changed: on 29 Nov 2026 a machine of 149 sessions did so
//! to 36 workers over one home uplink, 5.2 Mbit/s of it. Two cuts make
//! that less, both on the sending end, so a worker of any build takes
//! them:
//!
//! - No worker runs the person's launcher, so what only its lists read
//!   ([`LAUNCHER`]) goes to none, and a change of those alone sends
//!   nothing.
//! - A worker's sessions work with a few of this machine's: the hub that
//!   started them, and the cells of their own quest and those above and
//!   below it. So a session goes whole, but for the launcher's fields,
//!   only where one of the worker's sessions shares a quest with it, by a
//!   quest group of one at or under the other's, or by the quest itself,
//!   or names it as what orchestrates, stewards or started it. Every
//!   other goes as a stub of who it is ([`STUB`]): what mesh routing,
//!   need routing, carries, placement and wakes read of it, so the
//!   worker's sessions still find it, stop it and are placed by it, and
//!   the stub changes only when one of those does.
//!
//! Both cut bandwidth, not what a worker may know: a worker says its own
//! sessions' groups, so it can make any session wanted.
//!
//! Messages go the same way: to a worker only those one of its sessions
//! hears, sent to its home or a group it is in or under, and the answers
//! to what its sessions said ([`Interest::hears`]). One it doesn't hear
//! yet goes once its sessions come to hear it.

use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::sync::Arc;

use serde_json::Value;

use crate::store::Reading;

/// The fields only the person's launcher reads, which go to no worker.
pub const LAUNCHER: [&str; 9] = [
    "trees",
    "usage",
    "hosted",
    "landings",
    "shares",
    "questInfo",
    "repo",
    "paused",
    "cwd",
];

/// The fields a stub keeps: what mesh routing (`addresses`, `groups`,
/// `stops`), need routing (`worksOn`, and `subjects`, which the node's
/// hubs are made of), carries (`driven`), placement (`fence`) and wakes
/// (`wake`) read, and what tells who a session is, its quest and whether
/// it is there. What else the node's records read of it (`doing`,
/// `step`, `events`) goes only where it is wanted. `owner`, the process
/// facts the receiving store drops, goes in neither.
pub const STUB: [&str; 21] = [
    "session",
    "machine",
    "addresses",
    "groups",
    "stops",
    "worksOn",
    "subjects",
    "driven",
    "fence",
    "wake",
    "state",
    "busy",
    "since",
    "at",
    "title",
    "quest",
    "owns",
    "wants",
    "orchestratedBy",
    "stewardedBy",
    "signsSince",
];

/// The fields of a worker's session naming a cell it works for, by its
/// address.
const NAMING: [&str; 3] = ["orchestratedBy", "stewardedBy", "startedByAs"];

/// The quests a worker's sessions work in, as their groups and quests
/// say, and who they are on the mesh.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Interest {
    /// Each quest group a worker's session is in, as `#quest/...`.
    groups: BTreeSet<String>,
    /// Each quest a worker's session works on, by its id.
    quests: BTreeSet<String>,
    /// Each group a worker's session is in, lowercased.
    joined: BTreeSet<String>,
    /// Each address a worker's session goes by, uppercased.
    addresses: BTreeSet<String>,
    /// Each cell a worker's session names as what orchestrates, stewards
    /// or started it, by its address uppercased.
    named: BTreeSet<String>,
}

impl Interest {
    /// What the sessions of `worker` in `reading` work in.
    #[must_use]
    pub fn of(reading: &Reading, worker: &str) -> Self {
        let mut interest = Self::default();
        for presence in &reading.presences {
            if presence.elsewhere.as_deref() != Some(worker) {
                continue;
            }
            interest.groups.extend(quest_groups(&presence.body));
            interest
                .quests
                .extend(presence.body["quest"].as_str().map(str::to_owned));
            interest
                .joined
                .extend(strings(&presence.body["groups"]).map(str::to_ascii_lowercase));
            interest
                .addresses
                .extend(strings(&presence.body["addresses"]).map(str::to_ascii_uppercase));
            interest.named.extend(
                NAMING
                    .iter()
                    .filter_map(|field| presence.body[*field].as_str())
                    .map(str::to_ascii_uppercase),
            );
        }
        interest
    }

    /// Whether a worker's session hears the mesh message `body`, as
    /// `earlier` finds what it answers: one sent to a session's home or
    /// to a group it is in or under, as the harness reaches a listener,
    /// or answering what a session said. A target of no shape the mesh
    /// knows, or a message naming none, goes, since this end can't say.
    #[must_use]
    pub fn hears(&self, body: &Value, earlier: impl Fn(&str) -> Option<Value>) -> bool {
        let Some(to) = body["to"].as_array() else {
            return true;
        };
        let heard = to.iter().any(|target| {
            let Some(target) = target.as_str() else {
                return true;
            };
            if let Some(home) = target.strip_prefix('@') {
                self.addresses.contains(&home.to_ascii_uppercase())
            } else if target.starts_with('#') {
                let target = target.to_ascii_lowercase();
                self.joined.iter().any(|own| within(own, &target))
            } else {
                true
            }
        });
        heard
            || body["re"]
                .as_str()
                .and_then(earlier)
                .and_then(|answered| answered["from"].as_str().map(str::to_ascii_uppercase))
                .is_some_and(|from| self.addresses.contains(&from))
    }

    /// Whether a worker reads the session saying `body` whole.
    #[must_use]
    pub fn wants(&self, body: &Value) -> bool {
        body["quest"]
            .as_str()
            .is_some_and(|quest| self.quests.contains(quest))
            || strings(&body["addresses"])
                .any(|address| self.named.contains(&address.to_ascii_uppercase()))
            || quest_groups(body).any(|group| {
                self.groups
                    .iter()
                    .any(|theirs| within(&group, theirs) || within(theirs, &group))
            })
    }
}

/// The strings in `list`, if it is an array.
fn strings(list: &Value) -> impl Iterator<Item = &str> {
    list.as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
}

/// The quest groups `body` says its session is in.
fn quest_groups(body: &Value) -> impl Iterator<Item = String> + '_ {
    strings(&body["groups"])
        .map(str::to_ascii_lowercase)
        .filter(|group| group.starts_with("#quest/"))
}

/// Whether quest group `inner` is `outer` or under it.
fn within(inner: &str, outer: &str) -> bool {
    inner
        .strip_prefix(outer)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

/// `body` as a worker reads it: but for the [`LAUNCHER`]'s fields where
/// it is `wanted`, and else cut to its [`STUB`] fields.
#[must_use]
pub fn cut(body: &Value, wanted: bool) -> Value {
    let Some(fields) = body.as_object() else {
        return body.clone();
    };
    Value::Object(
        fields
            .iter()
            .filter(|(name, _)| {
                if wanted {
                    !LAUNCHER.contains(&name.as_str())
                } else {
                    STUB.contains(&name.as_str())
                }
            })
            .map(|(name, value)| (name.clone(), value.clone()))
            .collect(),
    )
}

/// What was last cut of each session's body for a worker, so a body
/// unchanged gives the same cut, known by pointer as the link's pacing
/// knows a body, and a body changed only in what is cut away gives the
/// cut before it.
#[derive(Debug, Default)]
pub struct Cuts {
    /// Each session's body, whether it was wanted, and what was cut of it.
    cut: BTreeMap<String, (Arc<Value>, bool, Arc<Value>)>,
}

impl Cuts {
    /// What a worker reads of `session`'s `body`, whole where `wanted`.
    pub fn of(&mut self, session: &str, body: &Arc<Value>, wanted: bool) -> Arc<Value> {
        if let Some((last, was, kept)) = self.cut.get(session)
            && Arc::ptr_eq(last, body)
            && *was == wanted
        {
            return Arc::clone(kept);
        }
        let now = cut(body, wanted);
        let kept = match self.cut.get(session) {
            Some((_, _, before)) if **before == now => Arc::clone(before),
            _ => Arc::new(now),
        };
        self.cut.insert(
            session.to_owned(),
            (Arc::clone(body), wanted, Arc::clone(&kept)),
        );
        kept
    }

    /// Forgets `session`, which ended.
    pub fn ended(&mut self, session: &str) {
        self.cut.remove(session);
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::store::Presence;

    /// A presence of `machine`'s, or this machine's where it is `None`.
    fn presence(session: &str, machine: Option<&str>, body: Value) -> Presence {
        Presence {
            session: session.to_owned(),
            body: Arc::new(body),
            elsewhere: machine.map(str::to_owned),
            lives: true,
            unreachable_since: None,
        }
    }

    /// A reading of tern's lane, in the quest under kestrel's hub's, and a
    /// session of osprey's in another.
    fn reading() -> Reading {
        Reading::new(vec![
            presence(
                "lane",
                Some("tern"),
                json!({"quest": "QEST-B", "groups": ["#quest/a/b", "#repo/world", "#aquifer"],
                       "orchestratedBy": "ORCH01"}),
            ),
            presence(
                "other",
                Some("osprey"),
                json!({"quest": "QEST-C", "groups": ["#quest/c"]}),
            ),
        ])
    }

    #[test]
    fn a_worker_reads_whole_the_cells_of_its_quests_and_those_above_and_below() {
        let interest = Interest::of(&reading(), "tern");

        let hub = json!({"quest": "QEST-A", "groups": ["#quest/a"]});
        let beside = json!({"quest": "QEST-B", "groups": []});
        let below = json!({"groups": ["#QUEST/a/b/d"]});
        let named_alike = json!({"groups": ["#quest/a/bc"]});
        let orchestrator = json!({"addresses": ["orch01"], "groups": ["#quest/o"]});
        let elsewhere =
            json!({"quest": "QEST-C", "groups": ["#quest/c", "#repo/world", "#aquifer"]});

        assert!(interest.wants(&hub), "the hub's quest is above the lane's");
        assert!(interest.wants(&beside), "the same quest");
        assert!(interest.wants(&below), "a quest under the lane's");
        assert!(interest.wants(&orchestrator), "the cell orchestrating it");
        assert!(
            !interest.wants(&named_alike),
            "a group named alike is another quest"
        );
        assert!(
            !interest.wants(&elsewhere),
            "another worker's quest, and groups no quest's, aren't the worker's"
        );
    }

    #[test]
    fn a_worker_hears_what_its_sessions_hear_and_answers_to_them() {
        let reading = Reading::new(vec![presence(
            "lane",
            Some("tern"),
            json!({"addresses": ["LANE01"], "groups": ["#quest/a/b", "#aquifer"]}),
        )]);
        let interest = Interest::of(&reading, "tern");
        let asked = json!({"from": "LANE01", "to": ["@HUB001"]});
        let earlier = |id: &str| (id == "asked").then(|| asked.clone());
        let to = |to: Value| json!({"from": "HUB001", "to": to});

        assert!(interest.hears(&to(json!(["@lane01"])), earlier), "its home");
        assert!(
            interest.hears(&to(json!(["#quest/a"])), earlier),
            "a group above its own"
        );
        assert!(
            interest.hears(&to(json!(["#Aquifer"])), earlier),
            "a named group it is in"
        );
        assert!(
            interest.hears(
                &json!({"from": "HUB001", "to": ["@HUB002"], "re": "asked"}),
                earlier
            ),
            "an answer to what it said"
        );
        assert!(
            interest.hears(&json!({"from": "HUB001"}), earlier),
            "one naming no one"
        );
        assert!(
            !interest.hears(&to(json!(["@HUB002", "#quest/a/c"])), earlier),
            "another's"
        );
        assert!(
            !interest.hears(&to(json!(["#quest/a/b/d"])), earlier),
            "a group under its own"
        );
        assert!(
            !interest.hears(
                &json!({"from": "HUB001", "to": ["@HUB002"], "re": "other"}),
                earlier
            ),
            "an answer to another"
        );
    }

    /// A body holding a field of each kind: one a stub keeps, one only
    /// the launcher reads, and one a session's whole body keeps besides.
    fn body() -> Value {
        json!({
            "session": "s", "addresses": ["P9R1KI"], "stops": ["B0B0B0B0"],
            "worksOn": "much", "fence": "strict", "wake": {}, "driven": true,
            "trees": ["big"], "usage": {"turns": 9}, "cwd": "/x",
            "doing": "reading", "events": [],
        })
    }

    #[test]
    fn a_wanted_session_goes_whole_but_for_the_launchers_fields() {
        assert_eq!(
            cut(&body(), true),
            json!({
                "session": "s", "addresses": ["P9R1KI"], "stops": ["B0B0B0B0"],
                "worksOn": "much", "fence": "strict", "wake": {}, "driven": true,
                "doing": "reading", "events": [],
            })
        );
    }

    #[test]
    fn a_stub_keeps_what_routing_carries_placement_and_wakes_read() {
        assert_eq!(
            cut(&body(), false),
            json!({
                "session": "s", "addresses": ["P9R1KI"], "stops": ["B0B0B0B0"],
                "worksOn": "much", "fence": "strict", "wake": {}, "driven": true,
            })
        );
    }

    #[test]
    fn a_body_moved_only_in_what_is_cut_away_gives_the_cut_before() {
        let mut cuts = Cuts::default();
        let first = Arc::new(json!({"session": "s", "usage": {"turns": 1}}));
        let ticked = Arc::new(json!({"session": "s", "usage": {"turns": 2}}));
        let moved = Arc::new(json!({"session": "s", "state": "busy", "doing": "x"}));

        let a = cuts.of("s", &first, true);
        let again = cuts.of("s", &first, true);
        let b = cuts.of("s", &ticked, true);
        let c = cuts.of("s", &moved, true);
        let d = cuts.of("s", &moved, false);

        assert!(Arc::ptr_eq(&a, &again), "the same body, the same cut");
        assert!(
            Arc::ptr_eq(&a, &b),
            "the launcher's usage moving moves nothing"
        );
        assert!(
            !Arc::ptr_eq(&b, &c),
            "what a worker reads moving makes a new one"
        );
        assert_eq!(*c, json!({"session": "s", "state": "busy", "doing": "x"}));
        assert_eq!(
            *d,
            json!({"session": "s", "state": "busy"}),
            "turned back to a stub, it loses what only the whole keeps"
        );
    }
}
