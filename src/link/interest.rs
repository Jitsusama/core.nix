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
//!   nothing. Nor is any told a session's fence ([`UNTOLD`]).
//! - A worker's sessions work with a few of this machine's: the hub that
//!   started them, and the cells of their own quest and those above and
//!   below it. So a session goes whole, but for the launcher's fields,
//!   only where one of the worker's sessions shares a quest with it, by a
//!   quest group of one at or under the other's, or by the quest itself,
//!   or names it as what orchestrates or stewards it. Every
//!   other goes as a stub of who it is ([`STUB`]): what mesh routing,
//!   need routing, carries and wakes read of it, so the worker's
//!   sessions still find it and stop it, and the stub changes only
//!   when one of those does.
//!
//! Both cut bandwidth, not what a worker may know: a worker says its own
//! sessions' groups, so it can make any session wanted. The fence is
//! the one thing kept from it, wanted or not.

use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::sync::Arc;

use serde_json::Value;

use super::usable::group_written;
use crate::store::Reading;

/// The fields only the person's launcher reads, which go to no worker.
/// A worker's node reads `hosted` only of its own machine's sessions,
/// to join a window to one, so none of this machine's. `strip` is the
/// lines a session pins above its window, written at each standing
/// call: nothing on a worker reads another machine's.
pub const LAUNCHER: [&str; 9] = [
    "trees",
    "usage",
    "hosted",
    "landings",
    "shares",
    "questInfo",
    "repo",
    "paused",
    "strip",
];

/// The field no worker is told of this machine's sessions, whole or as
/// a stub: a worker is lent, nothing on one decides by another
/// machine's fence, and which sessions here run unfenced says where a
/// word of its own would land hardest.
pub const UNTOLD: &str = "fence";

/// The fields a stub keeps: what mesh routing (`addresses`, `groups`,
/// `stops`), need routing (`worksOn`, and `subjects`, which the node's
/// hubs are made of), carries (`driven`) and wakes
/// (`wake`) read, the folder a start bringing it back there opens in
/// (`cwd`), and what tells who a session is, its quest and whether it is
/// there. The harness's peers read `orchestrates` to send a pivot or a
/// question to whoever orchestrates it, and `joined` to find a hub from
/// use, so both go too. What else the node's records read of it
/// (`doing`, `step`, `events`) goes only where it is wanted. `owner`, the
/// process facts the receiving store drops, goes in neither.
pub const STUB: [&str; 23] = [
    "session",
    "machine",
    "addresses",
    "groups",
    "stops",
    "worksOn",
    "subjects",
    "driven",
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
    "orchestrates",
    "joined",
    "cwd",
    "signsSince",
];

/// The fields of a worker's session naming a cell it works for, by its
/// address. Its starter isn't one: a link drops what a worker says of
/// who started its sessions.
const NAMING: [&str; 2] = ["orchestratedBy", "stewardedBy"];

/// The quests a worker's sessions work in, as their groups and quests
/// say, and the cells they name as working for.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Interest {
    /// Each quest group a worker's session is in, as `#quest/...`.
    groups: BTreeSet<String>,
    /// Each quest a worker's session works on, by its id.
    quests: BTreeSet<String>,
    /// Each cell a worker's session names as what orchestrates or
    /// stewards it, by its address uppercased.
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
            interest.named.extend(
                NAMING
                    .iter()
                    .filter_map(|field| presence.body[*field].as_str())
                    .map(str::to_ascii_uppercase),
            );
        }
        interest
    }

    /// Whether a worker reads the session saying `body` whole.
    #[must_use]
    pub fn wants(&self, body: &Value) -> bool {
        body["quest"]
            .as_str()
            .is_some_and(|quest| self.quests.contains(quest))
            || strings(&body["addresses"])
                .chain(body["session"].as_str())
                .any(|name| self.named.contains(&name.to_ascii_uppercase()))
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

/// The quest groups `body` says its session is in, each as a link
/// matches a group ([`group_written`]), however it is spelled.
fn quest_groups(body: &Value) -> impl Iterator<Item = String> + '_ {
    strings(&body["groups"])
        .map(group_written)
        .filter(|group| group.starts_with("#quest/"))
}

/// Whether quest group `inner` is `outer` or under it.
fn within(inner: &str, outer: &str) -> bool {
    inner
        .strip_prefix(outer)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

/// `body` as a worker reads it: but for the [`LAUNCHER`]'s fields where
/// it is `wanted`, and else cut to its [`STUB`] fields, without its
/// fence ([`UNTOLD`]) either way.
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
                    !LAUNCHER.contains(&name.as_str()) && name.as_str() != UNTOLD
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
                       "orchestratedBy": "ORCH01", "stewardedBy": "steward"}),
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
        let steward = json!({"session": "steward", "groups": ["#quest/s"]});
        let elsewhere =
            json!({"quest": "QEST-C", "groups": ["#quest/c", "#repo/world", "#aquifer"]});

        assert!(interest.wants(&hub), "the hub's quest is above the lane's");
        assert!(interest.wants(&beside), "the same quest");
        assert!(interest.wants(&below), "a quest under the lane's");
        assert!(interest.wants(&orchestrator), "the cell orchestrating it");
        assert!(interest.wants(&steward), "its steward, named by its id");
        assert!(
            !interest.wants(&named_alike),
            "a group named alike is another quest"
        );
        assert!(
            !interest.wants(&elsewhere),
            "another worker's quest, and groups no quest's, aren't the worker's"
        );
    }

    // Our round on #850 (F33): a link matched a listed group as the
    // mesh reads it, yet read a session's quest groups by their
    // letters to cut its stub, so a quest spelled with dots was one
    // group to the first and none to the second, and its session
    // went to the worker cut.
    #[test]
    fn a_quest_group_is_read_as_the_mesh_reads_it_however_it_is_spelled() {
        let dotted = Reading::new(vec![presence(
            "lane",
            Some("tern"),
            json!({"groups": ["#Quest.a.b"]}),
        )]);
        let interest = Interest::of(&dotted, "tern");
        let hub = json!({"groups": ["#quest/a"]});
        let below = json!({"groups": ["#QUEST.a.b.d"]});
        let named_alike = json!({"groups": ["#quest.a.bc"]});
        assert!(interest.wants(&hub), "the quest above the lane's");
        assert!(interest.wants(&below), "a quest under the lane's");
        assert!(!interest.wants(&named_alike), "another quest");

        let slashed = Interest::of(&reading(), "tern");
        assert!(slashed.wants(&below), "a dotted quest under a slashed");
    }

    /// A body holding a field of each kind: one a stub keeps, one only
    /// the launcher reads, and one a session's whole body keeps besides.
    fn body() -> Value {
        json!({
            "session": "s", "addresses": ["P9R1KI"], "stops": ["B0B0B0B0"],
            "worksOn": "much", "fence": "strict", "wake": {}, "driven": true,
            "trees": ["big"], "usage": {"turns": 9}, "hosted": {"host": "h"},
            "cwd": "/x", "orchestrates": "QEST-1", "joined": ["#harness"],
            "doing": "reading", "events": [],
        })
    }

    #[test]
    fn a_wanted_session_goes_whole_but_for_the_launchers_fields() {
        assert_eq!(
            cut(&body(), true),
            json!({
                "session": "s", "addresses": ["P9R1KI"], "stops": ["B0B0B0B0"],
                "worksOn": "much", "wake": {}, "driven": true,
                "cwd": "/x", "orchestrates": "QEST-1", "joined": ["#harness"],
                "doing": "reading", "events": [],
            })
        );
    }

    #[test]
    fn a_stub_keeps_what_routing_carries_and_wakes_read() {
        assert_eq!(
            cut(&body(), false),
            json!({
                "session": "s", "addresses": ["P9R1KI"], "stops": ["B0B0B0B0"],
                "worksOn": "much", "wake": {}, "driven": true,
                "cwd": "/x", "orchestrates": "QEST-1", "joined": ["#harness"],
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

        // A fence is told no worker, so one that moves alone moves
        // nothing a worker reads, whole or as a stub.
        let loose = Arc::new(json!({"session": "f", "fence": "none", "doing": "x"}));
        let strict = Arc::new(json!({"session": "f", "fence": "strict", "doing": "x"}));
        for wanted in [true, false] {
            let before = cuts.of("f", &loose, wanted);
            let after = cuts.of("f", &strict, wanted);
            assert!(
                Arc::ptr_eq(&before, &after),
                "a fence moving alone made a new cut (wanted: {wanted})"
            );
        }
    }
}
