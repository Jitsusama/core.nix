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
//!   or names it as its steward. One named as what orchestrates a
//!   session draws nothing: only a session started on a harness from
//!   before it stopped writing that word says it, and the cell it
//!   names is told as any other. Every
//!   other goes as a stub of who it is ([`STUB`]): what mesh routing,
//!   need routing, carries and wakes read of it, so the worker's
//!   sessions still find it and stop it, and the stub changes only
//!   when one of those does.
//!
//! A machine beside this one, each a worker by what it declares and neither
//! made by the other, is told so too: a machine once told each sibling it
//! links up to 64 of its sessions whole each ten seconds, the only road a
//! session's usage took to a machine. It is told two things more of a
//! session it works with ([`Reads::Beside`]): whether it is paused and when
//! its last turn ended, which a machine's node reads of the lanes its hub
//! started on the machines beside it. And it works with one more kind of
//! session: one that names a session of its own as its steward, or that
//! this machine's node says one of its own started
//! ([`Interest::works_with`]). What its node acts on goes with every
//! session it is told of, a stub too ([`Reads::StubBeside`]): that node
//! watches each lane its own book says one of its cells started or owns.
//! The opening pass of a link still goes whole, since the other end has yet
//! to say its machine and may be a lasting one.
//!
//! Both cut bandwidth, not what a worker may know: a worker says its own
//! sessions' groups, so it can make any session wanted. Two things are
//! kept from it, wanted or not: the fence, and what a session on a
//! quest kept home says in its own words ([`Reads::Home`]), which a
//! worker's want opens only where the person gave it that quest.

use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::sync::{Arc, LazyLock};

use serde_json::Value;

use crate::hyphae::begins_id;
use crate::link::presence::told::made_once::MadeOnce;
use crate::link::usable::group_written;
use crate::store::Reading;

/// The fields only the person's launcher reads, which go to no worker.
/// A worker's node reads `hosted` only of its own machine's sessions,
/// to join a window to one, so none of this machine's. `strip` is the
/// lines a session pins above its window, written at each standing
/// call, and `footer` the status line it says in parts for a viewer
/// to draw, which moves as its step does: nothing on a worker reads
/// or draws another machine's, but the status line of a session a
/// viewer there shows ([`Cuts::watches`]).
pub const LAUNCHER: [&str; 10] = [
    "trees",
    "usage",
    "hosted",
    "landings",
    "shares",
    "questInfo",
    "repo",
    "paused",
    "strip",
    FOOTER,
];

/// The status line a session says in parts for a viewer to draw.
/// It goes as the session's harness wrote it: no part of it is
/// read or taken out here, so keeping what [`UNTOLD`] names out of
/// it is the harness's.
pub const FOOTER: &str = "footer";

/// Whether a session is paused, which a machine's node counts a team's
/// paused by: of the launcher's fields the one a worker machine beside
/// this one is told ([`Reads::Beside`]).
const PAUSED: &str = "paused";

/// What a session waits on of its own, which a machine's node reads to tell
/// no lane idle that waits: told a machine beside this one with a stub as
/// with a whole body ([`Reads::StubBeside`]).
const WAITS: &str = "waits";

/// Where a presence's usage says when its session's last model call
/// ended, which a machine's node dates a far lane's idleness by: all a
/// machine beside this one is told of a session's usage.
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
/// use, so both go too. So does `code`, cut to what is of its shape
/// ([`told_code`]): which build of its harness a session runs and
/// whether it follows its install, by which a watch on a worker
/// counts this machine's sessions still on a build a fix replaced.
/// So does `ended` ([`ENDED`]), a time the node holding a park sets
/// where the park ended, which a link's last word of it says in place
/// of its `state`: without it a far end reads that word as a session
/// running. It goes as the instant it names ([`instant`]), and is
/// left out where it names none. So does `ownWindow` ([`OWN_WINDOW`]),
/// by which whoever puts a question to the person's own window is
/// told to send it to the person: said only as the one word a harness
/// writes there. And so does `mission` ([`MISSION`]),
/// why its session exists and what ends it, said as it was where it is
/// of the shape a node keeps and left out where not ([`cut`]): what
/// counts the cells that state one reads presences, and a worker
/// machine is told most sessions as stubs.
/// What else the node's records read of it
/// (`doing`, `step`, `events`) goes only where it is wanted. `owner`, the
/// process facts the receiving store drops, goes in neither.
pub const STUB: [&str; 27] = [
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
    ENDED,
    CODE,
    OWN_WINDOW,
    MISSION,
];

/// Whether a session is the person's own window, as its harness
/// says where it is: `true`, and no word where it is not. A stub
/// says that one word and nothing else under the name, since a
/// stub goes to machines its session never chose. A stub of a
/// session on a quest kept home ([`HOME`]) says none.
const OWN_WINDOW: &str = "ownWindow";

/// Why a session exists and what ends it, as its hypha states it: an
/// object of the one shape [`crate::mesh::mission`] tells.
const MISSION: &str = "mission";

/// When a park its node says ended ended, as the link's last word of
/// it says: a time the node sets, no word of the session's.
const ENDED: &str = "ended";

/// The instant `said` names, spelled as one: a parser lets a zone and
/// words in brackets ride behind a time, and a time spelled anew would
/// send a stub again with nothing of it moved. Nothing, where it names
/// none.
fn instant(said: &str) -> Option<String> {
    Some(said.parse::<jiff::Timestamp>().ok()?.to_string())
}

/// What a session's harness says of the code it runs: an object, as
/// the harness writes it.
const CODE: &str = "code";

/// What a follower says of whether its session follows its install,
/// as a `code`'s `follow` says it.
const FOLLOWS: [&str; 3] = ["following", "waiting", "cannot"];

/// The most characters of a `code`'s `runs`: the harness cuts one
/// to 200 and says `...` behind it.
const RUNS_MOST: usize = 203;

/// What a cut short of the whole says of `code`, a session's word of
/// the code it runs: its `runs`, the build, which is a commit or the
/// name of the folder it loaded from, so [`RUNS_MOST`] characters at
/// most, each a visible ASCII one or a space; its `follow`, one of
/// [`FOLLOWS`]; and its `since` and `loaded`, each a time
/// ([`instant`]). A stub goes to machines the session's own never
/// chose, what a presence holds here is its harness's to write, and a
/// watch on another machine shows the build: so a key out of its shape
/// goes with none, as does one not named here. Its `why` is the
/// follower's own words, which a whole body alone says. Nothing, where
/// it says no build of that shape: a build is what a watch counts, and
/// one that counts none reads a stub with no `code` so. All of it is
/// the session's own claim.
fn told_code(code: &Value) -> Option<Value> {
    let word = |name: &str| code.get(name).and_then(Value::as_str);
    let seen = |runs: &&str| {
        !runs.is_empty()
            && runs.len() <= RUNS_MOST
            && runs.bytes().all(|byte| (b' '..=b'~').contains(&byte))
    };
    let runs = word("runs").filter(seen)?;
    let follow = word("follow").filter(|follow| FOLLOWS.contains(follow));
    let time = |name| word(name).and_then(instant);
    let mut told = serde_json::Map::new();
    let each = [
        ("runs", Some(runs.to_owned())),
        ("follow", follow.map(str::to_owned)),
        ("since", time("since")),
        ("loaded", time("loaded")),
    ];
    for (name, said) in each {
        if let Some(said) = said {
            told.insert(name.to_owned(), Value::String(said));
        }
    }
    Some(Value::Object(told))
}

/// The field of a worker's session naming a cell it works for, by its
/// address: its steward. Its starter isn't one: a link drops what a
/// worker says of who started its sessions. Nor is what it says
/// orchestrates it, which draws nothing.
const NAMING: &str = "stewardedBy";

/// The quests a worker's sessions work in, as their groups and quests
/// say, and the cells they name as working for.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Interest {
    /// Each quest group a worker's session is in, as `#quest/...`.
    groups: BTreeSet<String>,
    /// Each quest a worker's session works on, by its id.
    quests: BTreeSet<String>,
    /// Each cell a worker's session names as its steward, by its
    /// address uppercased.
    named: BTreeSet<String>,
    /// Each session of a machine beside this one, by its id and by each of
    /// its addresses, uppercased: who a session here may name as leading it
    /// ([`Self::leads`]). None of a worker by its way in ([`Self::of`]),
    /// which is told as it ever was.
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
            interest
                .named
                .extend(presence.body[NAMING].as_str().map(str::to_ascii_uppercase));
        }
        interest
    }

    /// What the sessions of `machine`, a machine beside this one, work in,
    /// and who they are. A hub on one machine starts lanes on those beside
    /// it and its node watches each, so its machine reads whole a session
    /// that names one of the machine's own as leading it too.
    #[must_use]
    pub fn beside(reading: &Reading, machine: &str) -> Self {
        let mut interest = Self::of(reading, machine);
        for presence in &reading.presences {
            if presence.elsewhere.as_deref() == Some(machine) {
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
    /// of the machine beside this one: whether that machine leads what
    /// names it so, as its starter or its steward.
    fn leads(&self, named: &str) -> bool {
        self.own.contains(&named.to_ascii_uppercase())
    }

    /// Whether the other machine's sessions work with the session
    /// saying `body`, which this machine's node says `started_by`
    /// started: one they want ([`Self::wants`]), or one a session of
    /// a machine beside this one started. A session doesn't say its starter
    /// itself; its node's book does.
    #[must_use]
    pub fn works_with(&self, body: &Value, started_by: Option<&str>) -> bool {
        self.wants(body) || started_by.is_some_and(|by| self.leads(by))
    }

    /// Whether a worker reads the session saying `body` whole.
    #[must_use]
    pub fn wants(&self, body: &Value) -> bool {
        let led = body[NAMING].as_str().is_some_and(|named| self.leads(named));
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
/// Its `code` is none of those and is left out all the same until it
/// is named here, which is a risk owner's to say: named, it goes cut
/// to its shape as a stub's does ([`told_code`]), without its `why`.
/// So a need asked on a worker finds no such session by what it works
/// on, which is the mark's own meaning, and a field added to a stub
/// goes to no such stub until it is named here.
pub const HOME: [&str; 19] = [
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
    ENDED,
];

/// The quest `body` says its session works on: its `quest`, or, of a
/// presence from before presences said theirs, the first quest among
/// what it `owns`, as the node reads a session's quest.
#[must_use]
pub fn quest_of(body: &Value) -> Option<&str> {
    body["quest"]
        .as_str()
        .or_else(|| strings(&body["owns"]).find(|owned| begins_id(owned)))
}

/// How far a worker reads a session of the machine that tells it.
/// Whoever cuts says which, so nothing here reads a file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reads {
    /// Whole, but for the [`LAUNCHER`]'s fields: one of its own
    /// sessions works in that session's quest, or for it
    /// ([`Interest::wants`]).
    Whole,
    /// Whole as a machine beside the one that tells it reads, a sibling and
    /// no worker of that machine's: as [`Self::Whole`], with whether the
    /// session is paused and when its last turn ended ([`cut`]), which its
    /// node counts a team's paused by and dates an idle lane by. A
    /// machine's hub runs beside the lanes it started on its siblings,
    /// where no home stands between them.
    Beside,
    /// As who the session is: its [`STUB`] fields.
    Stub,
    /// As who the session is, to a machine beside the one that tells it:
    /// its [`STUB`] fields and what a machine's node acts on of a far
    /// session, whoever works with it: whether it waits on something of its
    /// own, whether it is paused and when its last turn ended. That node
    /// tells a lane's starter and its owner it is idle by its own book of
    /// the starts it relayed, which is more than this machine can know
    /// works with that machine.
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

    /// This, as a machine beside the one that tells it reads it: whole as
    /// [`Self::Beside`] says, a stub as [`Self::StubBeside`] says, and one
    /// of a quest kept home as any worker reads it.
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
/// [`LAUNCHER`]'s fields, or cut to its [`STUB`] fields, or to those of
/// them a quest kept home leaves ([`HOME`]), without its fence
/// ([`UNTOLD`]) each way. Any but a whole body says of its `code` what
/// is of its shape ([`told_code`]), and of its `ended` the instant it
/// names ([`instant`]), where it is named to say it at all, and of
/// its `ownWindow` the one word `true`. It says a
/// `mission` as its session said it where that is one a node keeps
/// ([`crate::mesh::mission::read`]), and none of any other shape: the
/// node it lands on judges it again, so this only keeps what is no
/// mission from machines its session never chose. A machine
/// beside this one reads of its usage when its last turn ended
/// ([`LAST_TURN`]) and nothing else.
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
    if !matches!(reads, Reads::Whole | Reads::Beside)
        && let Some(code) = cut.remove(CODE)
        && let Some(told) = told_code(&code)
    {
        cut.insert(CODE.to_owned(), told);
    }
    if !matches!(reads, Reads::Whole | Reads::Beside)
        && let Some(ended) = cut.remove(ENDED)
        && let Some(told) = ended.as_str().and_then(instant)
    {
        cut.insert(ENDED.to_owned(), Value::String(told));
    }
    let own = cut.get(OWN_WINDOW).and_then(Value::as_bool);
    if !matches!(reads, Reads::Whole | Reads::Beside) && own != Some(true) {
        cut.remove(OWN_WINDOW);
    }
    if !matches!(reads, Reads::Whole | Reads::Beside)
        && let Some(mission) = cut.remove(MISSION)
        && crate::mesh::mission::read(&mission).is_ok()
    {
        cut.insert(MISSION.to_owned(), mission);
    }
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

/// What was cut of each body, read as far as a [`Reads`] says and
/// with its [`FOOTER`] or without, kept once for the links that read
/// it so ([`MadeOnce`]).
static CUT_ONCE: LazyLock<MadeOnce<(Reads, bool)>> = LazyLock::new(MadeOnce::default);

/// `body` as a worker reads it, as far as `reads` says ([`cut`]),
/// with its [`FOOTER`] where `shown` says the worker's viewers show
/// its session.
fn cut_as(body: &Value, (reads, shown): (Reads, bool)) -> Value {
    let mut now = cut(body, reads);
    if shown && let (Some(footer), Some(fields)) = (body.get(FOOTER), now.as_object_mut()) {
        fields.insert(FOOTER.to_owned(), footer.clone());
    }
    now
}

/// What was last cut of each session's body for a worker, so a body
/// unchanged gives the same cut, known by pointer as the link's pacing
/// knows a body, and a body changed only in what is cut away gives the
/// cut before it. And the sessions the worker's viewers show, as its
/// end last named them: one of them read whole keeps its [`FOOTER`].
#[derive(Debug, Default)]
pub struct Cuts {
    /// Each session's body, how far it was read, and what was cut of it.
    cut: BTreeMap<String, (Arc<Value>, Reads, Arc<Value>)>,
    /// Each session the worker's viewers show.
    watched: BTreeSet<String>,
}

impl Cuts {
    /// What a worker reads of `session`'s `body`, as far as `reads`
    /// says, with its [`FOOTER`] where the worker's viewers show it
    /// and it is read whole: the status line opens nothing to a
    /// worker that reads the session as who it is alone. The cut is
    /// the one another link made of this body read so, where one
    /// holds it ([`CUT_ONCE`]), unless it says what the cut before
    /// said, which is then kept.
    pub fn of(&mut self, session: &str, body: &Arc<Value>, reads: Reads) -> Arc<Value> {
        if let Some((last, was, kept)) = self.cut.get(session)
            && Arc::ptr_eq(last, body)
            && *was == reads
        {
            return Arc::clone(kept);
        }
        let whole = matches!(reads, Reads::Whole | Reads::Beside);
        let how = (reads, whole && self.watched.contains(session));
        let made = CUT_ONCE.of(body, how);
        let now = made.clone().unwrap_or_else(|| Arc::new(cut_as(body, how)));
        let kept = match self.cut.get(session) {
            Some((_, _, before)) if Arc::ptr_eq(before, &now) || **before == *now => {
                Arc::clone(before)
            }
            _ => now,
        };
        if made.is_none() {
            CUT_ONCE.keep(body, how, &kept);
        }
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

    /// Takes `sessions` as those the worker's viewers show, in place
    /// of those it held, and answers each named now and not before,
    /// or before and not now: each is cut anew when next it is read.
    pub fn watches(&mut self, sessions: BTreeSet<String>) -> Vec<String> {
        let moved: Vec<String> = (self.watched.symmetric_difference(&sessions))
            .cloned()
            .collect();
        for session in &moved {
            self.cut.remove(session);
        }
        self.watched = sessions;
        moved
    }
}

#[cfg(test)]
mod tests;
