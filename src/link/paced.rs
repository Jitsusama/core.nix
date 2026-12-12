//! What of a living session's presence a far end reads, so that a link
//! sends one again soon only when that moves: no oftener than every ten
//! seconds, the latest body going when the time comes. A change of only
//! what no far end reads goes too, but no oftener than every minute, so
//! a far session's `at`, which readers there judge it heard by, lags by
//! at most about a minute. A worker's link sends such a change no oftener
//! than every ten minutes, and a worker's node reads a far `at` older
//! by that wherever it reads one. As it judges whom a line that
//! landed wakes, a session out of reach is read as having left a name
//! to one that ended later, and the words of two that ended are
//! ordered by it, an end said from a machine since out of reach among
//! them. PROTOCOL.md says both, and the ten minutes among the first's
//! known wrongs: no margin is kept for them. The second orders by the
//! `at` a presence said as it said its end, which goes within the
//! pace, so the ten minutes reach it only where a session writes its
//! `at` anew after that. As any node does, a worker's reads a far `at`
//! too in telling a lane lost from one that went on, in how long an
//! end it keeps may be a leaving, and as when a lane went idle that
//! says no other mark; it dates by it, at its first look, a going
//! from before that look, tells of none it dates over a day back,
//! and of one it dates ahead of its own clock only once that clock
//! is ten minutes past the date; it says a session elsewhere runs
//! or is parked only where its `at` is no older than this machine's
//! boot, where the machine says when it booted; and it dates and
//! orders the node's records and health's count of presences left
//! saying they run, which no launcher reads. Each takes the far
//! machine's word for the time. So does a worker's link to a
//! sibling it links, and to either what a session's step, what it
//! has used, the lines it pins, the footer it says and what it waits
//! on say is unread as its `at` is ([`WORKER_UNREAD`]): on 7 December
//! 2026 a room where nobody
//! worked had 198 of its 460 presence files written whole in 24
//! seconds, about 150 of them for a step, a clock and a usage alone.
//! So a lease that moved may stand there beside an older step, until
//! something else the session says moves.
//!
//! A presence is written each time anything in it moves, and most moves
//! are of fields that tick as a session works. Each far reader of another
//! machine's presences decided what is left out of the comparison:
//!
//! - `owner` goes unread, since a far end's store takes it out of each
//!   presence a link writes and puts its machine there instead.
//! - `at` goes unread as a reason to send soon: the node's records and
//!   the launcher take it as when a far session was last heard, which a
//!   minute's lag leaves true enough, and the harness reads it only of
//!   presences with an owner, which far ones lack, and of a starting
//!   session's own last presence, which it takes as its restart within
//!   ten minutes. A node's own store may leave the `at` in a session's
//!   file up to five minutes behind the one it reads out (its
//!   `TICKS_FOR`), which the harness's reading of a restart meets, and
//!   the node's own next run until each machine says its sessions
//!   again. A worker's node reads it too, as said above, older by
//!   the ten minutes and by the five more where it ended holding one
//!   unwritten, each on top of what the far session's own clock
//!   says: nothing holds an `at` to the clock of the node that reads
//!   it. It goes in
//!   each body sent, and at least each minute while it moves, or each
//!   ten minutes to a worker.
//! - Of `usage`, only what the launcher's lists read is compared, as the
//!   networks' `kept::PRESENCE` names it, so a field they come to read is
//!   compared too; the harness reads only its own session's usage.
//! - What a session says under the link's own fields, which never goes.
//!
//! Every other field is read somewhere far, and so is compared: mesh
//! routing reads `addresses`, `groups` and `stops`; the node's session
//! records read `title`, `worksOn`, `state`, `busy`, `step`, `since`,
//! `quest`, `owns`, `wants`, `landings`, `doing`, `events`, `hosted` and
//! `orchestratedBy`; the launcher's lists read `cwd`, `paused`,
//! `questInfo`, `repo`, `shares`, `subjects` and `trees`; carries read
//! `driven`; placement reads `fence`; wakes read `wake`; and the harness's
//! peer list reads `stepDetail` and the rest. A field no reader is known
//! to leave unread is compared, so a new one still goes. What messages
//! are routed by, wakes read, and the fence and quest far authorisation
//! reads go at once rather than on the pace, as leases, the holder and
//! the starter do, since a far end holds back a message from a link by
//! where its peers live, and a narrowed fence must not wait. At once
//! is as the link is told: the store hands a change of presence on by
//! its half-second beat (`store::PRESENCE_BEAT`), a fence's among them.
//!
//! The first change a far end reads after a send that moved the leases
//! goes at once too. A lease may go with the word said before it: the
//! session took it before writing its word, or the leases were read
//! before a kept reading of presence saw the word. The far end then
//! holds the new lease beside the old word, which must not stand for a
//! whole pace.

use std::collections::BTreeMap;
use std::sync::Arc;

use serde_json::Value;
use tokio::time::{Duration, Instant};

use crate::mesh;
use crate::networks::kept::{self, Kept};
use crate::wire::Returned;

/// The least time between two sends of one session's presence over a
/// link, when what a far end reads of it has moved.
pub const PACE: Duration = Duration::from_secs(10);

/// The least time between two sends of one session's presence over a
/// link, when only what no far end reads has moved, so its `at` there
/// lags by at most about this.
pub const REFRESH: Duration = Duration::from_secs(60);

/// [`REFRESH`] over a link to a worker, so a far `at` there lags by at
/// most about this, and what that machine's node reads by one (the
/// module's note, above) it reads older by that much more.
pub const WORKER_REFRESH: Duration = Duration::from_secs(10 * 60);

/// The fields of a presence no far reader takes as news.
const UNREAD: [&str; 4] = ["at", "owner", mesh::HELD_AS, mesh::STARTED_BY_AS];

/// The fields of a presence that tick as its session works and
/// whose words nothing on a worker acts on, beside [`UNREAD`]: what
/// it does this moment, what it has used, the lines it pins above
/// its window, and its footer, the status line it says in parts for
/// a viewer to draw, which moves as its step does and no worker
/// draws; and what it says of the code it runs, which
/// every session of a machine moves at once, twice, as an install
/// lands, and which a watch on a worker counts builds by and
/// nothing there acts on (council 000118, F21 and F34). Whether it
/// says each is read, so one a worker
/// comes to be told whole goes on the pace. The harness's list of
/// peers reads `stepDetail` to say how long a step has run, so there
/// a step reads up to a span old. What else only a launcher reads
/// (`interest::LAUNCHER`) moves seldom and is read as said: a
/// worker's node counts a far session `paused` as stuck, and one
/// said alone waited ten minutes to reach a sibling.
const WORKER_UNREAD: [&str; 6] = ["step", "stepDetail", "usage", "strip", "footer", "code"];

/// What a session waits on of its own, of which a worker's node reads
/// only whether there is any, to tell no lane idle that waits: so
/// that is what is read of it there.
const WAITS: &str = "waits";

/// Where a presence's usage says when its session's last model call
/// ended, which a worker's node dates a far lane's idleness by. It
/// moves at each call while a session works, and is read there only
/// of one not at work ([`at_work`]): a turn that came and went inside
/// one pace leaves a session idle as it was last said, and its end
/// must still go, or a lane that just ran is told idle for hours.
const LAST_TURN: &str = super::interest::LAST_TURN;

/// Whether a presence's `fields` say its session is at work, by
/// `busy` or by `state` alone, as the node takes either
/// (`mesh::session`). One that says neither reads as not at work, so
/// when its last turn ended is read.
fn at_work(fields: &serde_json::Map<String, Value>) -> bool {
    fields.get("busy") == Some(&Value::Bool(true))
        || fields.get("state").and_then(Value::as_str) == Some("busy")
}

/// The fields of a presence a far end routes messages by.
const ROUTED: [&str; 3] = ["addresses", "groups", "stops"];

/// The fields of a presence a link judges what it holds back by: its
/// addresses and groups. Its stops it leaves to the far end, which
/// reads them only as a message reaches it.
const JUDGED: [&str; 2] = ["addresses", "groups"];

/// The fields of a presence a far end acts on as soon as they move,
/// beside those it routes by: what wakes a parked session, and the fence
/// and quest far authorisation reads.
const ACTED_ON: [&str; 3] = ["wake", "fence", "quest"];

/// The fields of a presence a person waits on, or said in it of
/// himself, which go as soon as they move: what the session asks of
/// him (`wants`, the ask standing longest; `wanting`, every want
/// oldest first, with what word it waits on from outside after them);
/// the looks it laid on his list; and what he said in it of himself,
/// as that he left it (`person`). Each is said by one session of
/// what is its own, never by every session of a machine at once, as
/// `code` is at an install, so letting them off the pace lets no herd
/// through.
const WAITED_ON: [&str; 4] = ["wants", "wanting", "looks", "person"];

/// A living session's presence as last sent: its body, what of it far
/// readers read, the leases it holds, the id its holder keeps it by,
/// who started it, as its node names them, and what that node says of
/// its return and of the holds it stood in before.
#[derive(Debug)]
pub struct Said {
    /// Its body, shared with the store's reading of it, so one unchanged
    /// is known by pointer and never read again.
    pub body: Arc<Value>,
    /// What of its body far readers read, judged once for each body.
    pub read: Arc<Value>,
    /// The leases it holds.
    pub leases: Vec<Value>,
    /// The id its holder keeps it by.
    pub held: Option<String>,
    /// Who started it, as its node's book names them.
    pub started_by: Option<String>,
    /// What its holder counts of the terminals joined to it, as it
    /// goes under the link's own field of its body.
    pub joined: Option<Value>,
    /// What its machine's node says of its return after a boot and of
    /// the holds it stood in before, where it says either.
    pub returned: Option<Returned>,
    /// Whether its leases moved as it went, so the next change a far end
    /// reads goes at once rather than on the pace.
    leases_moved: bool,
    /// The body its session's presence held when a link last judged
    /// it, sent or not, and which of the link's passes judged it
    /// ([`Self::judged`]).
    judged: Option<(Arc<Value>, u64)>,
}

impl Said {
    /// A presence as it would be sent now, far ends reading `read` of its
    /// `body`.
    #[must_use]
    pub fn of(
        body: Arc<Value>,
        read: Arc<Value>,
        leases: Vec<Value>,
        held: Option<String>,
        started_by: Option<String>,
    ) -> Self {
        Self {
            body,
            read,
            leases,
            held,
            started_by,
            joined: None,
            returned: None,
            leases_moved: false,
            judged: None,
        }
    }

    /// This, its holder counting `joined` of the terminals joined to it.
    #[must_use]
    pub fn joined(mut self, joined: Option<Value>) -> Self {
        self.joined = joined;
        self
    }

    /// This, its machine's node saying `returned` of its return and of
    /// the holds it stood in before.
    #[must_use]
    pub fn returned(mut self, returned: Option<Returned>) -> Self {
        self.returned = returned;
        self
    }

    /// Marks that a link judges this by `whole`, its session's
    /// presence as the store holds it, in its pass numbered `pass`.
    pub fn judge(&mut self, whole: &Arc<Value>, pass: u64) {
        self.judged = Some((Arc::clone(whole), pass));
    }

    /// Whether a link judged this by `whole`, the same body and not
    /// one that reads the same, in a pass numbered `pass`: so nothing
    /// it was judged by has moved since, where the link numbers its
    /// passes anew as often as anything else it judges by moves.
    #[must_use]
    pub fn judged(&self, whole: &Arc<Value>, pass: u64) -> bool {
        (self.judged.as_ref()).is_some_and(|(by, at)| *at == pass && Arc::ptr_eq(by, whole))
    }

    /// This, as it goes after `before`: marked as moving the leases where
    /// they differ from those `before` held, or where it is the first to
    /// go and holds any. The mark stays on a send that far ends read the
    /// same as `before`, such as a tick or a newly named holder, since
    /// the word that goes with the leases is still to come.
    #[must_use]
    pub fn going_after(mut self, before: Option<&Self>) -> Self {
        self.leases_moved = before.map_or(!self.leases.is_empty(), |before| {
            before.leases != self.leases
                || (before.leases_moved
                    && (Arc::ptr_eq(&before.read, &self.read) || before.read == self.read))
        });
        self
    }

    /// How a link sends this, last having sent `before`.
    #[must_use]
    pub fn after(&self, before: Option<&Self>) -> Going {
        match before {
            None => Going::AtOnce,
            Some(before)
                if before.leases != self.leases
                    || before.held != self.held
                    || before.started_by != self.started_by
                    || before.returned != self.returned
                    || before.joined != self.joined
                    || (!Arc::ptr_eq(&before.body, &self.body)
                        && ROUTED
                            .iter()
                            .chain(&ACTED_ON)
                            .chain(&WAITED_ON)
                            .any(|field| before.body.get(field) != self.body.get(field))) =>
            {
                Going::AtOnce
            }
            Some(before) if Arc::ptr_eq(&before.body, &self.body) => Going::Not,
            Some(before) if Arc::ptr_eq(&before.read, &self.read) || before.read == self.read => {
                if before.body == self.body {
                    Going::Not
                } else {
                    Going::Refresh
                }
            }
            Some(before) if before.leases_moved => Going::AtOnce,
            Some(_) => Going::Paced,
        }
    }
}

/// How a session's presence goes over a link.
#[derive(Debug, PartialEq, Eq)]
pub enum Going {
    /// Now, since it is new, or its leases, holder or starter moved, or
    /// what its node says of its return or of the holds it stood in
    /// before, or what a far end routes messages by, wakes it by or
    /// authorises by, or what a person waits on of it or said in it of
    /// himself, or it is the first change read since its leases moved.
    AtOnce,
    /// When its pace allows, since only what it says moved.
    Paced,
    /// When a minute since it last went allows, or ten minutes to a
    /// worker, since only what no far end reads moved.
    Refresh,
    /// Not at all, since nothing moved.
    Not,
}

impl Going {
    /// How long after the last send this may go, over a link to a worker
    /// where `worker` says so.
    #[must_use]
    pub const fn after(&self, worker: bool) -> Duration {
        match self {
            Self::AtOnce | Self::Not => Duration::ZERO,
            Self::Paced => PACE,
            Self::Refresh if worker => WORKER_REFRESH,
            Self::Refresh => REFRESH,
        }
    }
}

/// What of a presence's `body` far readers read: all but its unread
/// fields, and of its usage only what the launcher's lists show. Where
/// the far end is told as a `worker` is, what its step, its usage,
/// the lines it pins and its footer say is unread too, but for when
/// the last turn of one not at work ended, and of what it waits on
/// only whether there is any.
#[must_use]
pub fn read(body: &Value, worker: bool) -> Value {
    let mut read = body.clone();
    if let Some(fields) = read.as_object_mut() {
        for name in UNREAD {
            fields.remove(name);
        }
        if worker {
            let ended = (!at_work(fields))
                .then(|| fields.get("usage")?.pointer(LAST_TURN).cloned())
                .flatten();
            for name in WORKER_UNREAD {
                if let Some(said) = fields.get_mut(name) {
                    *said = Value::Null;
                }
            }
            if let (Some(ended), Some(usage)) = (ended, fields.get_mut("usage")) {
                *usage = ended;
            }
            if let Some(waits) = fields.get_mut(WAITS) {
                *waits = Value::Bool(waits.as_array().is_some_and(|waits| !waits.is_empty()));
            }
        } else if let Some(usage) = fields.get_mut("usage") {
            let shown = kept::pruned(usage, usage_read());
            *usage = shown;
        }
    }
    read
}

/// What of `body` a link judges the messages it holds back by: its
/// addresses and groups, each null where it says none.
#[must_use]
pub fn routed(body: &Value) -> Value {
    Value::Array(
        JUDGED
            .iter()
            .map(|field| body.get(field).cloned().unwrap_or(Value::Null))
            .collect(),
    )
}

/// What the launcher's lists read of a presence's usage, as the
/// networks' `kept::PRESENCE` names it.
fn usage_read() -> &'static Kept {
    match kept::PRESENCE {
        Kept::Only(fields) => fields
            .iter()
            .find(|(name, _)| *name == "usage")
            .map_or(&Kept::Whole, |(_, usage)| usage),
        Kept::Whole => &Kept::Whole,
    }
}

/// When a link last sent each session's presence, the sessions it holds
/// back until their pace allows, and what it last read of each body.
#[derive(Debug, Default)]
pub struct Pacing {
    /// When each session's presence last went.
    sent: BTreeMap<String, Instant>,
    /// When each session held back may go.
    held: BTreeMap<String, Instant>,
    /// The body each session's read was last judged from, that read,
    /// and whether it was judged as a worker reads.
    reads: BTreeMap<String, (Arc<Value>, Arc<Value>, bool)>,
}

impl Pacing {
    /// What far ends read of `session`'s `body`, an end told as a
    /// `worker` is reading less ([`read`]): the read last judged while
    /// the body is the same one and the end told the same, else judged
    /// again.
    pub fn read(&mut self, session: &str, body: &Arc<Value>, worker: bool) -> Arc<Value> {
        #[cfg(test)]
        super::built::one("judged");
        match self.reads.get(session) {
            Some((last, read, as_worker)) if Arc::ptr_eq(last, body) && *as_worker == worker => {
                Arc::clone(read)
            }
            _ => {
                let read = Arc::new(read(body, worker));
                let judged = (Arc::clone(body), Arc::clone(&read), worker);
                self.reads.insert(session.to_owned(), judged);
                read
            }
        }
    }

    /// Whether `session`'s presence may go at `now`, `pace` after it last
    /// went; when it may not, it is held back until it may.
    pub fn allows(&mut self, session: &str, now: Instant, pace: Duration) -> bool {
        match self.sent.get(session) {
            Some(last) if now < *last + pace => {
                self.held.insert(session.to_owned(), *last + pace);
                false
            }
            _ => true,
        }
    }

    /// Marks `session`'s presence sent at `now`.
    pub fn sent(&mut self, session: &str, now: Instant) {
        self.sent.insert(session.to_owned(), now);
        self.held.remove(session);
    }

    /// Forgets when each session's presence last went, so what moved
    /// of any goes at the next pass and waits out no pace.
    pub fn unsent(&mut self) {
        self.sent.clear();
        self.held.clear();
    }

    /// Lets go of `session` held back, since it has nothing new to send.
    pub fn settled(&mut self, session: &str) {
        self.held.remove(session);
    }

    /// Forgets `session`, which ended.
    pub fn ended(&mut self, session: &str) {
        self.sent.remove(session);
        self.held.remove(session);
        self.reads.remove(session);
    }

    /// Each session held back whose time has come by `now`, to be
    /// judged again though nothing of it moved.
    #[must_use]
    pub fn due_by(&self, now: Instant) -> Vec<String> {
        let due = self.held.iter().filter(|(_, at)| **at <= now);
        due.map(|(session, _)| session.clone()).collect()
    }

    /// When the first session held back may go, if any is.
    #[must_use]
    pub fn due(&self) -> Option<Instant> {
        self.held.values().min().copied()
    }
}

/// Waits until `due`, or for ever when nothing is.
pub async fn until(due: Option<Instant>) {
    match due {
        Some(due) => tokio::time::sleep_until(due).await,
        None => std::future::pending().await,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn ticking_fields_read_as_nothing_moved() {
        // Proves a presence whose only moves are of fields no far reader
        // takes as news reads the same, and one whose shown usage moves
        // does not.
        let before = json!({
            "session": "16V6F4",
            "at": "2026-11-28T18:00:00Z",
            "owner": {"pid": 1},
            "usage": {"day": "2026-11-28", "today": {"input": 1}, "turns": {"today": 3}},
        });
        let ticked = json!({
            "session": "16V6F4",
            "at": "2026-11-28T18:00:05Z",
            "owner": {"pid": 2},
            "usage": {"day": "2026-11-28", "today": {"input": 9}, "turns": {"today": 3}},
        });
        let turned = json!({
            "session": "16V6F4",
            "at": "2026-11-28T18:00:05Z",
            "usage": {"turns": {"today": 4}},
        });

        assert_eq!(read(&before, false), read(&ticked, false));
        assert_ne!(read(&before, false), read(&turned, false));

        // As a worker reads: what a step, a strip and the usage of a
        // session at work say is nothing moved; that it waits or not,
        // a field newly said, and when an idle one's last turn ended
        // are.
        let working = |step: &str, waits: Value, turn: &str| {
            json!({
                "session": "16V6F4", "busy": true, "step": step,
                "stepDetail": {"name": step}, "strip": [step], "waits": waits,
                "usage": {"turns": {"today": 3, "last": {"at": turn}}},
            })
        };
        let idle = |turn: &str, today: u64| {
            json!({"session": "16V6F4", "busy": false,
                   "usage": {"turns": {"today": today, "last": {"at": turn}}}})
        };
        // One that says it is at work by its state alone, and one
        // that says neither way, which reads as not at work.
        let by_state = |turn: &str| {
            json!({"session": "16V6F4", "state": "busy",
                   "usage": {"turns": {"last": {"at": turn}}}})
        };
        let silent =
            |turn: &str| json!({"session": "16V6F4", "usage": {"turns": {"last": {"at": turn}}}});
        let paused = |paused: bool| json!({"session": "16V6F4", "paused": paused});
        let one = working("a", json!([{"job": "j1"}]), "18:00:00");
        let two = working("b", json!([{"job": "j1"}, {"job": "j2"}]), "18:00:09");
        let none = working("a", json!([]), "18:00:00");
        let unsaid = json!({"session": "16V6F4", "busy": true});
        let stepping = json!({"session": "16V6F4", "busy": true, "step": "a"});
        assert_eq!(read(&one, true), read(&two, true));
        assert_ne!(read(&one, false), read(&two, false));
        // Council 000118 (F21 and F34), 8 December 2026: an install
        // landing moves what every session of a machine says of the
        // code it runs, twice, and a stub says it now. Nothing on a
        // worker acts on it, a watch there counts builds by it, so
        // it is unread there as a step is: said or not is read.
        let running = |runs: &str| json!({"session": "16V6F4", "code": {"runs": runs}});
        assert_eq!(
            read(&running("0a1b2c3"), true),
            read(&running("4d5e6f7"), true)
        );
        assert_ne!(
            read(&running("0a1b2c3"), false),
            read(&running("4d5e6f7"), false)
        );
        assert_ne!(read(&running("0a1b2c3"), true), read(&unsaid, true));
        assert_ne!(read(&one, true), read(&none, true));
        assert_ne!(read(&unsaid, true), read(&stepping, true));
        assert_eq!(
            read(&idle("18:00:00", 3), true),
            read(&idle("18:00:00", 9), true)
        );
        assert_ne!(
            read(&idle("18:00:00", 3), true),
            read(&idle("18:00:09", 3), true)
        );
        assert_eq!(
            read(&by_state("18:00:00"), true),
            read(&by_state("18:00:09"), true)
        );
        assert_ne!(
            read(&silent("18:00:00"), true),
            read(&silent("18:00:09"), true)
        );
        assert_ne!(read(&paused(false), true), read(&paused(true), true));
    }

    #[test]
    fn a_footer_that_ticks_is_nothing_moved_to_a_worker() {
        // Proves the status line a session says in parts, which ticks
        // as its step does and nothing on a worker draws, reads there
        // as nothing moved; that it says one or not is read, and a
        // far end told whole reads each move.
        let saying = |meter: &str| {
            json!({"session": "16V6F4", "busy": true, "footer": {"drawn": true,
                   "left": [], "right": [{"text": meter, "rank": 10}]}})
        };
        let unsaid = json!({"session": "16V6F4", "busy": true});
        assert_eq!(read(&saying("12%"), true), read(&saying("13%"), true));
        assert_ne!(read(&saying("12%"), false), read(&saying("13%"), false));
        assert_ne!(read(&saying("12%"), true), read(&unsaid, true));
    }

    #[test]
    fn a_session_sent_goes_again_only_once_its_pace_allows() {
        // Proves a session sent is held back for ten seconds, and is due
        // when those end.
        let mut pacing = Pacing::default();
        let start = Instant::now();
        assert!(pacing.allows("16V6F4", start, PACE));
        pacing.sent("16V6F4", start);

        assert!(!pacing.allows("16V6F4", start + Duration::from_secs(3), PACE));
        assert_eq!(pacing.due(), Some(start + PACE));
        assert!(pacing.allows("16V6F4", start + PACE, PACE));
    }

    #[test]
    fn a_change_goes_as_what_a_far_end_reads_of_it_moved() {
        // Proves the same body goes not at all, a tick alone goes on the
        // minute's refresh, a read field on the pace, and a moved lease or
        // group at once; and that the same body shares the read last
        // judged.
        let mut pacing = Pacing::default();
        let mut said = |body: &Arc<Value>, leases: Vec<Value>| {
            let read = pacing.read("16V6F4", body, false);
            Said::of(Arc::clone(body), read, leases, None, None)
        };
        let first = Arc::new(json!({"session": "16V6F4", "at": "18:00:00", "step": "a"}));
        let sent = said(&first, vec![]);
        let same = said(&first, vec![]);
        let leased = said(&first, vec![json!({"kind": "change"})]);
        let grouped = Arc::new(
            json!({"session": "16V6F4", "at": "18:00:00", "step": "a", "groups": ["#harbour"]}),
        );
        let grouped = said(&grouped, vec![]);
        let ticked = Arc::new(json!({"session": "16V6F4", "at": "18:00:05", "step": "a"}));
        let ticked = said(&ticked, vec![]);
        let stepped = Arc::new(json!({"session": "16V6F4", "at": "18:00:05", "step": "b"}));
        let stepped = said(&stepped, vec![]);

        assert!(Arc::ptr_eq(&same.read, &sent.read));
        assert_eq!(sent.after(None), Going::AtOnce);
        assert_eq!(same.after(Some(&sent)), Going::Not);
        assert_eq!(ticked.after(Some(&sent)), Going::Refresh);
        assert_eq!(stepped.after(Some(&sent)), Going::Paced);
        assert_eq!(leased.after(Some(&sent)), Going::AtOnce);
        assert_eq!(grouped.after(Some(&sent)), Going::AtOnce);
        assert_eq!(Going::Refresh.after(false), REFRESH);
        assert_eq!(Going::Refresh.after(true), WORKER_REFRESH);
        assert_eq!(Going::Paced.after(true), PACE);

        // A read judged as one kind of end reads is not handed to the
        // other of the same body.
        let body = Arc::new(json!({"session": "16V6F4", "step": "b"}));
        let plain = pacing.read("16V6F4", &body, false);
        assert_ne!(plain, pacing.read("16V6F4", &body, true));
        assert_eq!(plain, pacing.read("16V6F4", &body, false));
    }

    #[test]
    fn the_first_change_read_after_moved_leases_goes_at_once() {
        // Proves the first change a far end reads after a send that moved
        // the leases goes at once, a tick alone still on the refresh, and
        // the change after that on the pace; and that a first send holding
        // leases counts as moving them, one holding none as not.
        let mut pacing = Pacing::default();
        let mut said = |step: &str, at: &str, leases: Vec<Value>| {
            let body = Arc::new(json!({"session": "16V6F4", "at": at, "step": step}));
            let read = pacing.read("16V6F4", &body, false);
            Said::of(body, read, leases, None, None)
        };
        let lease = || vec![json!({"kind": "change"})];
        let first = said("a", "18:00:00", vec![]).going_after(None);
        let leased = said("a", "18:00:00", lease()).going_after(Some(&first));
        let ticked = said("a", "18:00:05", lease());
        let stepped = said("b", "18:00:05", lease()).going_after(Some(&leased));
        let again = said("c", "18:00:05", lease());
        let first_leased = said("a", "18:00:00", lease()).going_after(None);
        let unleased = said("b", "18:00:05", vec![]);

        assert_eq!(unleased.after(Some(&first)), Going::Paced);
        assert_eq!(ticked.after(Some(&leased)), Going::Refresh);
        assert_eq!(stepped.after(Some(&leased)), Going::AtOnce);
        assert_eq!(again.after(Some(&stepped)), Going::Paced);
        assert_eq!(stepped.after(Some(&first_leased)), Going::AtOnce);
    }

    #[test]
    fn a_send_reading_the_same_after_moved_leases_keeps_the_next_change_at_once() {
        // Proves a tick or a newly named holder sent after the leases moved
        // leaves the first change a far end reads to go at once, since no
        // word went with the leases yet.
        let mut pacing = Pacing::default();
        let mut said = |step: &str, at: &str, held: Option<&str>| {
            let body = Arc::new(json!({"session": "16V6F4", "at": at, "step": step}));
            let read = pacing.read("16V6F4", &body, false);
            let leases = vec![json!({"kind": "change"})];
            Said::of(body, read, leases, held.map(str::to_owned), None)
        };
        let leased = said("a", "18:00:00", None).going_after(None);
        let ticked = said("a", "18:01:00", None).going_after(Some(&leased));
        let after_tick = said("b", "18:01:05", None);
        let held = said("a", "18:00:00", Some("tern")).going_after(Some(&leased));
        let after_held = said("b", "18:00:05", Some("tern"));

        assert_eq!(after_tick.after(Some(&ticked)), Going::AtOnce);
        assert_eq!(after_held.after(Some(&held)), Going::AtOnce);
    }

    #[test]
    fn a_moved_fence_or_quest_goes_at_once() {
        // Proves a narrowed fence or a moved quest goes at once rather than
        // on the pace, since far authorisation reads them.
        let mut pacing = Pacing::default();
        let mut said = |body: Value| {
            let body = Arc::new(body);
            let read = pacing.read("16V6F4", &body, false);
            Said::of(body, read, vec![], None, None)
        };
        let sent = said(json!({"session": "16V6F4", "fence": "fence", "quest": "tern"}));
        let fenced = said(json!({"session": "16V6F4", "fence": "strict", "quest": "tern"}));
        let moved = said(json!({"session": "16V6F4", "fence": "fence", "quest": "wren"}));

        assert_eq!(fenced.after(Some(&sent)), Going::AtOnce);
        assert_eq!(moved.after(Some(&sent)), Going::AtOnce);
    }

    #[test]
    fn what_the_person_waits_on_goes_at_once_where_a_step_waits_on_the_pace() {
        // Proves a session that asks the person, lays a look on his
        // list or hears that he left, a second after its last send,
        // goes at once, and so does the answer that ends it, since a
        // person waits on both; and that a step alone still goes on
        // the pace.
        let mut pacing = Pacing::default();
        let mut said = |body: Value| {
            let body = Arc::new(body);
            let read = pacing.read("16V6F4", &body, false);
            Said::of(body, read, vec![], None, None)
        };
        let sent = said(json!({"session": "16V6F4", "at": "18:00:00", "step": "a"}));
        for (field, says) in [
            ("wants", json!({"kind": "question", "said": "Which tide?"})),
            (
                "wanting",
                json!([{"kind": "question", "said": "Which tide?"}]),
            ),
            ("looks", json!([{"title": "The tide table"}])),
            ("person", json!("away")),
        ] {
            let mut body = json!({"session": "16V6F4", "at": "18:00:01", "step": "a"});
            body[field] = says;
            let asking = said(body);
            let answered = said(json!({"session": "16V6F4", "at": "18:00:02", "step": "a"}));

            assert_eq!(
                asking.after(Some(&sent)),
                Going::AtOnce,
                "a presence that newly says `{field}` waits behind its last send"
            );
            assert_eq!(
                answered.after(Some(&asking)),
                Going::AtOnce,
                "a presence whose `{field}` ended waits behind its last send"
            );
        }
        let stepped = said(json!({"session": "16V6F4", "at": "18:00:01", "step": "b"}));

        assert_eq!(
            stepped.after(Some(&sent)),
            Going::Paced,
            "a presence whose step alone moved skips the pace"
        );
        assert_eq!(
            Going::AtOnce.after(false),
            Duration::ZERO,
            "a presence going at once is held back"
        );
    }
}
