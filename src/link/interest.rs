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
//! A room beside this one, each a worker by what it declares and
//! neither made by the other, is told so too: a room once told each
//! sibling it links up to 64 of its sessions whole each ten seconds,
//! the only road a session's usage took to a room. It is told two
//! things more of a session it works with ([`Reads::Beside`]): whether
//! it is paused and when its last turn ended, which a room's node reads
//! of the lanes its hub started on the rooms beside it. And it works
//! with one more kind of session: one that names a session of its own
//! as what orchestrates or stewards it, or that this machine's node
//! says one of its own started ([`Interest::works_with`]). What its
//! node acts on goes with every session it is told of, a stub too
//! ([`Reads::StubBeside`]): that node watches each lane its own book
//! says one of its cells started or owns. The opening
//! pass of a link still goes whole, since the other end has yet to say
//! its machine and may be a lasting one.
//!
//! Both cut bandwidth, not what a worker may know: a worker says its own
//! sessions' groups, so it can make any session wanted. Two things are
//! kept from it, wanted or not: the fence, and what a session on a
//! quest kept home says in its own words ([`Reads::Home`]), which a
//! worker's want opens only where the person gave it that quest.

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

/// Whether a session is paused, which a room's node counts a team's
/// stuck by: of the launcher's fields the one a room beside this one
/// is told ([`Reads::Beside`]).
const PAUSED: &str = "paused";

/// What a session waits on of its own, which a room's node reads to
/// tell no lane idle that waits: told a room beside this one with a
/// stub as with a whole body ([`Reads::StubBeside`]).
const WAITS: &str = "waits";

/// Where a presence's usage says when its session's last model call
/// ended, which a room's node dates a far lane's idleness by: all a
/// room beside this one is told of a session's usage.
pub const LAST_TURN: &str = "/turns/last/at";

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
    /// Each session of a room beside this one, by its id and by each
    /// of its addresses, uppercased: who a session here may name as
    /// leading it ([`Self::leads`]). None of a worker by its way in
    /// ([`Self::of`]), which is told as it ever was.
    own: BTreeSet<String>,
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

    /// What the sessions of `room`, a room beside this one, work
    /// in, and who they are. A hub on one room starts lanes on those
    /// beside it and its node watches each, so its room reads whole a
    /// session that names one of the room's own as leading it too.
    #[must_use]
    pub fn beside(reading: &Reading, room: &str) -> Self {
        let mut interest = Self::of(reading, room);
        for presence in &reading.presences {
            if presence.elsewhere.as_deref() == Some(room) {
                interest.own.extend(
                    strings(&presence.body["addresses"])
                        .chain([presence.session.as_str()])
                        .map(str::to_ascii_uppercase),
                );
            }
        }
        interest
    }

    /// Whether `named`, an address or a session's id, is a session
    /// of the room beside this one: whether that room leads what
    /// names it so, as its starter, its orchestrator or its steward.
    fn leads(&self, named: &str) -> bool {
        self.own.contains(&named.to_ascii_uppercase())
    }

    /// Whether the other machine's sessions work with the session
    /// saying `body`, which this machine's node says `started_by`
    /// started: one they want ([`Self::wants`]), or one a session of
    /// a room beside this one started. A session doesn't say its
    /// starter itself; its node's book does.
    #[must_use]
    pub fn works_with(&self, body: &Value, started_by: Option<&str>) -> bool {
        self.wants(body) || started_by.is_some_and(|by| self.leads(by))
    }

    /// Whether a worker reads the session saying `body` whole.
    #[must_use]
    pub fn wants(&self, body: &Value) -> bool {
        let led = NAMING
            .iter()
            .filter_map(|field| body[*field].as_str())
            .any(|named| self.leads(named));
        led || body["quest"]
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

/// The fields a stub of a session on a quest kept home keeps
/// ([`Reads::Home`]): who the session is, where a word reaches it and
/// what routes, stops, wakes and carries it, each an id, a name of
/// the mesh's or a time. Every other field of a [`STUB`] is the
/// session's own words, which of such a quest may be the matter
/// itself: its window's `title`, the line it tells its peers of its
/// work (`worksOn`), the `subjects` the node's hubs are made of, what
/// it asks its person (`wants`), and the folder it runs in (`cwd`).
/// So a need asked on a worker finds no such session by what it works
/// on, which is the mark's own meaning, and a field added to a stub
/// goes to no such stub until it is named here.
pub const HOME: [&str; 18] = [
    "session",
    "machine",
    "addresses",
    "groups",
    "stops",
    "driven",
    "wake",
    "state",
    "busy",
    "since",
    "at",
    "quest",
    "owns",
    "orchestratedBy",
    "stewardedBy",
    "orchestrates",
    "joined",
    "signsSince",
];

/// The quest `body` says its session works on: its `quest`, or, of a
/// presence from before presences said theirs, the first quest among
/// what it `owns`, as the node reads a session's quest.
#[must_use]
pub fn quest_of(body: &Value) -> Option<&str> {
    body["quest"]
        .as_str()
        .or_else(|| strings(&body["owns"]).find(|owned| owned.starts_with("QEST-")))
}

/// How far a worker reads a session of the machine that tells it.
/// Whoever cuts says which, so nothing here reads a file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reads {
    /// Whole, but for the [`LAUNCHER`]'s fields: one of its own
    /// sessions works in that session's quest, or for it
    /// ([`Interest::wants`]).
    Whole,
    /// Whole as a room beside the one that tells it reads, a sibling
    /// and no worker of that machine's: as [`Self::Whole`], with
    /// whether the session is paused and when its last turn ended
    /// ([`cut`]), which a room's node counts a team's stuck by and
    /// dates an idle lane by. A room's hub runs beside the lanes it
    /// started on its siblings, where no home stands between them.
    Beside,
    /// As who the session is: its [`STUB`] fields.
    Stub,
    /// As who the session is, to a room beside the one that tells
    /// it: its [`STUB`] fields and what a room's node acts on of a
    /// far session, whoever works with it: whether it waits on
    /// something of its own, whether it is paused and when its last
    /// turn ended. That node tells a lane's starter and its owner it
    /// is idle by its own book of the starts it relayed, which is
    /// more than this machine can know works with that room.
    StubBeside,
    /// As a stub of a session whose quest keeps its documents home on
    /// the machine that tells of it, where the quest's title may be
    /// the matter itself (the person's steward, 7 December 2026):
    /// its [`HOME`] fields alone, none of them its own words. Its
    /// quest's id stays, and its addresses and groups.
    Home,
}

impl Reads {
    /// How far a worker reads a session: whole where it is `wanted`,
    /// and else as a stub, which names no quest kept `home`.
    #[must_use]
    pub const fn of(wanted: bool, home: bool) -> Self {
        match (wanted, home) {
            (true, _) => Self::Whole,
            (false, true) => Self::Home,
            (false, false) => Self::Stub,
        }
    }

    /// This, as a room beside the one that tells it reads it: whole
    /// as [`Self::Beside`] says, a stub as [`Self::StubBeside`]
    /// says, and one of a quest kept home as any worker reads it.
    #[must_use]
    pub const fn beside(self) -> Self {
        match self {
            Self::Whole | Self::Beside => Self::Beside,
            Self::Stub | Self::StubBeside => Self::StubBeside,
            Self::Home => Self::Home,
        }
    }

    /// Whether a body's field `name` is read.
    fn takes(self, name: &str) -> bool {
        match self {
            Self::Whole => !LAUNCHER.contains(&name) && name != UNTOLD,
            Self::Beside => Self::Whole.takes(name) || name == PAUSED,
            Self::Stub => STUB.contains(&name),
            Self::StubBeside => Self::Stub.takes(name) || name == PAUSED || name == WAITS,
            Self::Home => HOME.contains(&name),
        }
    }
}

/// `body` as a worker reads it, as far as `reads` says: but for the
/// [`LAUNCHER`]'s fields, or cut to its [`STUB`] fields, or to those
/// of them a quest kept home leaves ([`HOME`]), without its fence
/// ([`UNTOLD`]) each way. A room beside this one reads of its usage
/// when its last turn ended ([`LAST_TURN`]) and nothing else.
#[must_use]
pub fn cut(body: &Value, reads: Reads) -> Value {
    let Some(fields) = body.as_object() else {
        return body.clone();
    };
    let mut cut: serde_json::Map<String, Value> = fields
        .iter()
        .filter(|(name, _)| reads.takes(name))
        .map(|(name, value)| (name.clone(), value.clone()))
        .collect();
    let ended = fields
        .get("usage")
        .and_then(|usage| usage.pointer(LAST_TURN));
    if let (Reads::Beside | Reads::StubBeside, Some(ended)) = (reads, ended) {
        cut.insert(
            "usage".to_owned(),
            serde_json::json!({"turns": {"last": {"at": ended}}}),
        );
    }
    Value::Object(cut)
}

/// What was last cut of each session's body for a worker, so a body
/// unchanged gives the same cut, known by pointer as the link's pacing
/// knows a body, and a body changed only in what is cut away gives the
/// cut before it.
#[derive(Debug, Default)]
pub struct Cuts {
    /// Each session's body, how far it was read, and what was cut of it.
    cut: BTreeMap<String, (Arc<Value>, Reads, Arc<Value>)>,
}

impl Cuts {
    /// What a worker reads of `session`'s `body`, as far as `reads`
    /// says.
    pub fn of(&mut self, session: &str, body: &Arc<Value>, reads: Reads) -> Arc<Value> {
        if let Some((last, was, kept)) = self.cut.get(session)
            && Arc::ptr_eq(last, body)
            && *was == reads
        {
            return Arc::clone(kept);
        }
        let now = cut(body, reads);
        let kept = match self.cut.get(session) {
            Some((_, _, before)) if **before == now => Arc::clone(before),
            _ => Arc::new(now),
        };
        self.cut.insert(
            session.to_owned(),
            (Arc::clone(body), reads, Arc::clone(&kept)),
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

        // A room beside this one reads whole what one of its own
        // leads as well; a worker by its way in is told as ever.
        let led = json!({"orchestratedBy": "lane", "groups": []});
        let stewarded = json!({"stewardedBy": "LaNe", "groups": []});
        let beside = Interest::beside(&reading(), "tern");
        assert!(beside.wants(&led), "a session tern's lane orchestrates");
        assert!(beside.wants(&stewarded), "one it stewards, however spelled");
        assert!(
            beside.works_with(&elsewhere, Some("Lane")),
            "one it started, by the node's book"
        );
        assert!(
            !beside.works_with(&elsewhere, Some("other")) && !beside.works_with(&elsewhere, None),
            "one osprey's session started, or nobody, is as it was"
        );
        assert!(
            !interest.works_with(&elsewhere, Some("lane")),
            "a worker by its way in reads no more for what it started"
        );
        assert!(beside.wants(&hub) && !beside.wants(&elsewhere));
        assert!(!interest.wants(&led) && !interest.leads("lane"));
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
            cut(&body(), Reads::Whole),
            json!({
                "session": "s", "addresses": ["P9R1KI"], "stops": ["B0B0B0B0"],
                "worksOn": "much", "wake": {}, "driven": true,
                "cwd": "/x", "orchestrates": "QEST-1", "joined": ["#harness"],
                "doing": "reading", "events": [],
            })
        );

        // A room beside this one is told two things more of it:
        // whether it is paused and when its last turn ended.
        let mut said = body();
        said["paused"] = json!(true);
        said["usage"] = json!({"context": 3, "turns": {"today": 9, "last": {"at": "then"}}});
        let mut beside = cut(&body(), Reads::Whole);
        beside["paused"] = json!(true);
        beside["usage"] = json!({"turns": {"last": {"at": "then"}}});
        assert_eq!(cut(&said, Reads::Beside), beside);
        assert_eq!(
            cut(&body(), Reads::Beside),
            cut(&body(), Reads::Whole),
            "usage that says no last turn says nothing to a room beside"
        );
        assert_eq!(Reads::Whole.beside(), Reads::Beside);
        // What a room's node acts on goes with a stub as well.
        let mut waiting = said.clone();
        waiting["waits"] = json!(["a build"]);
        let mut stub = cut(&body(), Reads::Stub);
        stub["paused"] = json!(true);
        stub["waits"] = json!(["a build"]);
        stub["usage"] = json!({"turns": {"last": {"at": "then"}}});
        assert_eq!(cut(&waiting, Reads::StubBeside), stub);
        assert_eq!(Reads::Stub.beside(), Reads::StubBeside);
        assert_eq!(Reads::Home.beside(), Reads::Home, "and names nothing");
    }

    #[test]
    fn a_stub_keeps_what_routing_carries_and_wakes_read() {
        assert_eq!(
            cut(&body(), Reads::Stub),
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

        let a = cuts.of("s", &first, Reads::Whole);
        let again = cuts.of("s", &first, Reads::Whole);
        let b = cuts.of("s", &ticked, Reads::Whole);
        let c = cuts.of("s", &moved, Reads::Whole);
        let d = cuts.of("s", &moved, Reads::Stub);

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
        let each = [Reads::Whole, Reads::Beside, Reads::Stub, Reads::StubBeside];
        for reads in each.into_iter().chain([Reads::Home]) {
            let before = cuts.of("f", &loose, reads);
            let after = cuts.of("f", &strict, reads);
            assert!(
                Arc::ptr_eq(&before, &after),
                "a fence moving alone made a new cut ({reads:?})"
            );
        }
    }
}
