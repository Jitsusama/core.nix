//! The sessions a node starts, each written down, and an agent's held to
//! a number an hour. Cells start cells, so one gone wrong could start
//! them without end, each spending on the person's account: the node
//! refuses an agent's start past what one cell, and all of them together,
//! may start in an hour, and every one while the person has stopped them,
//! which takes one act. The person's own starts are never held back, and
//! nor is pi's first start in the hour bringing back a session that
//! ended, since it begins no new work, up to [`RESUMED_AN_HOUR`] through
//! the node.
//!
//! The book is kept in `starts.jsonl` beside the node's runs, a line a
//! start: `{"at", "by", "started_by", "folder", "program"}`, `"made_by"`
//! where its ask said who asked for the cell, `"resumes"`
//! with the session's id when it brings one back uncounted, `"reopens"`
//! with it when it brings one back counted or not,
//! `"left_with_no_starter"` with a session's id when the start is
//! the arrival of a carry the node kept of it, or the node's own
//! bringing back of it once its carry failed, and that carry's line
//! kept no starter of it, `"arrival_matched_no_carry"` with a
//! session's id when an agent's start has the shape of the arrival
//! of a session the node kept a carry of and is the arrival of none
//! it kept, then where it
//! started (`"machine"` and `"held"`), or why it didn't (`"failed"`), or
//! why it was refused (`"refused"`). The person's stop is the file
//! `starts.stopped` beside it, there for as long as starts are stopped.

use std::collections::{BTreeMap, VecDeque};
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

use serde::{Deserialize, Serialize};

use crate::forage;
use crate::record::{Session, State};
use crate::wire::By;

mod lives;

#[cfg(test)]
pub(super) use lives::PAST_MOST;

/// The program whose sessions a start may bring back.
const PI: &str = "pi";

/// Where a pi named by its path is the person's own: folders only the
/// system's own build points, so no agent can put a program of its own
/// there named `pi`. The store is not one, since anyone may build into it.
const PIS_FOLDERS: [&str; 2] = ["/run/current-system/sw/bin/", "/etc/profiles/per-user/"];

/// The word before the session pi is to bring back. Never
/// `--session-id`, with which pi, finding no session of that id, begins
/// a new one under it, so a presence an agent wrote could make new work
/// look like a session brought back.
const RESUMING: [&str; 1] = ["--session"];

/// The most sessions one cell may start in an hour: room for a cell
/// that seats a queue of work in cloud rooms to start a hundred and
/// fifty in an hour, since one held to thirty-two had a hundred and
/// thirty-five asks standing on 7 December 2026, four hours of seating
/// by one hand. A cell gone wrong starts as many before it is held.
pub const CELL_AN_HOUR: usize = 160;

/// The most sessions agents together may start through one node in an
/// hour: room for four cells' whole hours at once, four such queues
/// seated in the one hour. A claim of a cell proves nothing, so this,
/// with [`RESUMED_AN_HOUR`], is what agents gone wrong may start in an
/// hour before the person's stop: 1,408, where it was 384.
pub const NODE_AN_HOUR: usize = 640;

/// The most sessions the agents no cell is charged for may start
/// together through one node in an hour, the relays counted by
/// machine ([`Kept::relay`]) and the agents of no known cell alike:
/// three cells' whole numbers, so a cell's number of the
/// [`NODE_AN_HOUR`] is left for the cells that live here. Until 8
/// December 2026 four busy rooms beside a node could spend its whole
/// hour between them, and a cell of its own was refused for starts
/// none of its machine asked. The first mend of that day held the
/// relays counted by machine alone, so three such rooms and the
/// agents of no known cell, who kept a cell's number beside them,
/// still could.
pub const RELAYED_AN_HOUR: usize = 480;

const _: () = assert!(
    RELAYED_AN_HOUR == 480 && RELAYED_AN_HOUR + CELL_AN_HOUR <= NODE_AN_HOUR,
    "PROTOCOL.md tells this number too, and it leaves a cell's of the node's"
);

/// What a refusal of an agent's start, while the person's stop stands,
/// ends by telling it to do: only the person lifts it, and an agent is
/// to ask no one but its orchestrator.
pub const STOPPED_FOR_AN_AGENT: &str =
    "don't ask them to, but tell your orchestrator, as a finding";

/// What a refusal of an agent's start past the limits ends by telling
/// it to do: the limits pace agents, so the person is no one to ask.
pub const PACED_FOR_AN_AGENT: &str =
    "It paces agents and isn't the person's to lift: tell your orchestrator, as a finding";

/// How a refusal of a start of one session coming back already ends,
/// telling its asker when to ask again, so an asker can tell it from a
/// refusal of every start.
pub const UNLESS_RUNNING: &str = " only if it isn't running";

/// How a refusal of an agent's start opens where whether the person's
/// stop stands can't be told, so it is held before anything begins.
pub const UNTOLD_FOR_AN_AGENT: &str =
    "agents' starts are held, since whether the person stopped them can't be told from ";

/// The most ended sessions agents together may bring back through one
/// node in an hour uncounted: past it, each counts as new work. A
/// machine's sessions coming back after a restart fit within it, and an
/// agent that ends the sessions it starts to bring them back free gains
/// at most this many an hour beside the [`NODE_AN_HOUR`]. It is set on
/// its own, past the node's number, so a wave past that still comes
/// back whole, and raising the node's pace widens it only by a choice:
/// it stands as far past the node's number as it stood before that
/// rose.
pub const RESUMED_AN_HOUR: usize = 768;

const _: () = assert!(
    NODE_AN_HOUR == 640 && RESUMED_AN_HOUR == 768 && CELL_AN_HOUR == 160,
    "PROTOCOL.md tells clients these numbers, so change it with them"
);

/// How long after a start that brings a session back a second is
/// refused, in milliseconds: the first may still be on its way, its pi
/// not yet saying it runs, and a second would open the same log beside
/// it. One still going refuses a second however long it takes, and one
/// that failed, having brought nothing back, refuses none.
pub const COMING_BACK: i64 = 120_000;

/// An hour, in milliseconds.
const HOUR: i64 = 3_600_000;

/// The most starts held in memory, the newest, which reach back further
/// than an hour of starts within the limits. One that counts within the
/// hour is never let go for room, so asking past the limits pushes none
/// of them out. The newest start of a hold that lives is held beside
/// these once it is let go ([`lives`]), since it alone says who asked
/// for that hold's cell.
pub(super) const KEPT_MOST: usize = 2048;

// An hour of the most agents may start, none of which is let go for
// room, fits within it: a pace raised past this grows the bound too.
const _: () = assert!(KEPT_MOST >= NODE_AN_HOUR + RESUMED_AN_HOUR);

/// How many bytes the book's file grows by, at least, before it is
/// written again from what memory holds, so asks refused without end fill
/// no disk; past that, it waits till the file has doubled since.
const WRITTEN_MOST: u64 = 8 * 1024 * 1024;

/// The most characters of why a start failed that the book keeps.
const FAILED_MOST: usize = 512;

/// The longest folder a start keeps, in bytes: a longer one is kept as
/// none. With [`PROGRAM_MOST`], it keeps the [`KEPT_MOST`] starts held
/// far under [`WRITTEN_MOST`], so a rewrite of those alone always leaves
/// room to grow. With the starts held past the bound ([`lives`]) a book
/// can weigh more than that, and its file is then written again only
/// once it has doubled, so it reaches about twice what the book holds.
const FOLDER_MOST: usize = 1024;

/// The most characters of a program's name a start keeps.
const PROGRAM_MOST: usize = 128;

/// A start the node made, or was asked and refused.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Kept {
    /// When it was asked, in milliseconds since the epoch.
    pub at: i64,
    /// Who asked it.
    pub by: By,
    /// The cell whose session asked, by its address, as the nearest
    /// session claiming the asker's process says, or on a pi host the
    /// claim its `PI_SESSION_ID` names; none for the person's, or an
    /// agent's no session claims. A claim proves nothing, so this
    /// says who it counted toward, not who it was.
    pub started_by: Option<String>,
    /// The folder it was asked to begin in.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub folder: Option<PathBuf>,
    /// The program it starts, its first word alone, so no argument it was
    /// given is kept.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub program: Option<String>,
    /// The session it brings back, one the node knew had ended, on the
    /// machine it ran on, as [`brings_back`] tells: the first such start
    /// in the hour counts toward no number, since it begins no new work,
    /// so every session a restarted machine held comes back at once. The
    /// person's stop still holds it. A second within the hour counts as
    /// new work, so bringing one back again and again is bounded;
    /// but the node's own bringing back of a session that stood on
    /// its machine, which no asker chose, says it of each, row or
    /// no row of that session, up to [`RESUMED_AN_HOUR`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resumes: Option<String>,
    /// The session it brings back, counted or not, as [`brings_back`]
    /// tells, so a second start of it within [`COMING_BACK`] is refused
    /// rather than opening its log beside the first's, however the first
    /// was counted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reopens: Option<String>,
    /// The session it starts where a carry its cell ordered from here
    /// took it, as the node holds it to the carry it kept: like
    /// [`Kept::resumes`], the first in the hour counts toward no number,
    /// since the session it starts already ran, and together they stay
    /// within [`RESUMED_AN_HOUR`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub carried: Option<String>,
    /// The cell the book of the machine it left names the starter
    /// of the session this start carries in, on the start of a
    /// carry's arrival, and what the line of a carry that failed
    /// kept of the session this node brings back by its own resume.
    /// Of an arrival asked of this node it is the
    /// starter this node's own book named of the hold that session
    /// ran in here as its carry was kept, read off that carry's
    /// line. Of one relayed here it is what the relaying node said
    /// of its own book ([`crate::wire::Start::starter`]), kept only
    /// of that machine's carry's arrival, relayed over a link a key
    /// proved by the end holding this node's claim on that machine,
    /// or, with no such proof, where this node's own newest carry
    /// of that session to that machine kept the same cell.
    /// A carry moves a session and starts none, so the book names
    /// this cell the starter of the start that brings it in
    /// ([`Starts::starters`]), in place of the cell that asked it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub left_started_by: Option<String>,
    /// The session this start brings in or back, where the node
    /// read no starter of it off the line of the carry it left by,
    /// as of a session the person started: of the arrival of a
    /// carry this node kept, whoever asks it, and of this node's
    /// own resume of a session whose carry failed. The node says
    /// it from its own carry's line alone, never on an asker's
    /// word or of a start relayed here. The start still counts
    /// toward whichever cell asked it ([`Kept::started_by`]), as
    /// the cell that ordered the carry, which started no hold by
    /// it, so
    /// the book names no starter of a line that says this
    /// ([`Starts::starters`]), no quest as its starter's
    /// ([`Starts::named`]) and nobody as asking for its cell
    /// ([`Kept::asked_by`]): that cell can't end the hold as its
    /// starter, and hears nothing of the hold as one. The word
    /// takes a name away and gives none. It is written only where
    /// it is so, on a line refused or failed too, which lands as no
    /// hold and so names no starter either way. A line without it,
    /// as every line an older node wrote or wrote again, reads as
    /// it did.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub left_with_no_starter: Option<String>,
    /// The session an agent's start is shaped as the arrival of
    /// (`carry::arrives`), where this node kept a carry of that
    /// session from its machine, as far back as it looks at its
    /// carries, and the start is, by its words, its time or who
    /// asks it, the arrival of no carry it kept. Its asker chose
    /// its words, so the node can say neither that the hold this
    /// start makes is that session's nor that it is new work: the
    /// book names no starter of a line that says this, as of one
    /// that says its session left with none
    /// ([`Kept::left_with_no_starter`]): not the cell that asked
    /// it, which a changed word would else make the starter of a
    /// session it only moved, nor the starter of a carry's line
    /// the start did not match. It says nothing of who started
    /// that session. Written only of an agent's start no link
    /// relayed here, and only by a build that keeps it: a line
    /// without it reads as it did.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub arrival_matched_no_carry: Option<String>,
    /// Whether its command had the shape of a carried session's
    /// arrival, as this node read its words (`carry::arrives`),
    /// whoever asked it and however it counted. An arrival moves a
    /// cell and makes none, so such a line names nobody as asking
    /// for one ([`Kept::asked_by`]). The shape is the asker's own
    /// words, read with any words after it let by, so a start
    /// worded as an arrival that begins other work names nobody
    /// either: the mark can take a name away and gives none. Only a
    /// build that keeps it writes it: a line an older one wrote, or
    /// wrote again, says none, and is known an arrival only by
    /// [`Kept::carried`] or [`Kept::left_started_by`].
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub arrives: bool,
    /// The machine it started on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub machine: Option<String>,
    /// Its held id there.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub held: Option<String>,
    /// Why it was asked but didn't start: the node's own reason, naming no
    /// argument.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub failed: Option<String>,
    /// Why the node refused it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refused: Option<String>,
    /// The asker's name for it, under which an ask again joins it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub once: Option<String>,
    /// How many asks again under its name joined it while it landed,
    /// none of which started or counted another.
    #[serde(default, skip_serializing_if = "is_none_joined")]
    pub joined: u32,
    /// Whether it asks again, of the machine it went to under the same
    /// name, a start that machine answered nothing to: that start counted
    /// already, so this one doesn't.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub again: bool,
    /// The fence it declared its session runs in, and what declared it,
    /// where it declared one: kept whether or not it moved who asked, so
    /// the book says what each start claimed. A start relayed from
    /// another machine keeps none, since that machine weighed it. One
    /// this build can't read is none, costing the line only that.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::placement::declared_or_none"
    )]
    pub declared: Option<crate::placement::DeclaredFence>,
    /// The machine whose node relayed it here, where it was taken as an
    /// agent's start relayed from there, or as the person's over a link
    /// its key proved: the one machine that may end it for the cell its
    /// own book names as starting it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub relayed_from: Option<String>,
    /// Whether a link's key proved that relay and the link's own end
    /// asked it, one holding the node's claim on that machine, as the
    /// node that wrote this line read both. Only then is the start
    /// counted beside its machine's relays alone ([`Kept::relay`]):
    /// any other asker chose the machine its relay names, and a name
    /// must buy no hour. Said or not, it counts with every start no
    /// cell is charged for toward the [`RELAYED_AN_HOUR`]. An
    /// agent's start alone says it: the
    /// person's relay, booked only over a link a key proved, counts
    /// toward no number and leaves it unsaid.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub relay_proven: bool,
    /// What its cell is called on the map in place of its window's name,
    /// as the start named it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// The cell its asker named as owning the work, by its address, its
    /// word alone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
    /// The quest its starter worked on as it asked, by id, as that
    /// session's presence said: none where no session was proven to ask.
    /// Of a carry's arrival, or this node's own bringing back of a
    /// session whose carry failed, that names the starter its
    /// session left
    /// with ([`Kept::left_started_by`]), the quest of the cell that
    /// asked it, named the starter's only where that cell is the one
    /// it left with ([`Starts::named`]), and nobody's where the line
    /// says its session left with no starter
    /// ([`Kept::left_with_no_starter`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quest: Option<String>,
    /// The hold on this machine whose session sprouted it through the
    /// worker socket, as the kernel named the asker's process: once that
    /// hold is gone, the one this start held ends too, with whatever it
    /// sprouted in turn ([`Starts::sprouted`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sprouted_from: Option<String>,
    /// Who its asker said asked for the cell, a cell or the person,
    /// their word alone: apart from [`Kept::started_by`], the hand the
    /// node found asking, which for a cell started through another is
    /// that other. Nothing weighs it. One this build can't read, or
    /// whose cell could be no address, is none, costing the line only
    /// that.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::wire::Maker::or_none"
    )]
    pub made_by: Option<crate::wire::Maker>,
    /// Who asked it, as the node that counted it at its own socket
    /// said as it relayed it here ([`crate::wire::Asked`]): kept only
    /// of a start taken as its maker's, relayed over a link whose key
    /// proved the machine that made this one, which
    /// [`Kept::relayed_from`] names; and, as this node said it, of a
    /// sprout it counted for a session in a hold of its own, which
    /// says how that hold stood ([`crate::wire::Asker`]). No line
    /// made of a start alone keeps it ([`Kept::asked`]), so no asker's
    /// word is ever read as one. One this build can't read is none,
    /// costing the line only that.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::wire::Asked::or_none"
    )]
    pub asked: Option<crate::wire::Asked>,
}

/// Whether no ask joined a start, so its line says nothing of it.
#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "serde's skip_serializing_if passes a reference"
)]
fn is_none_joined(joined: &u32) -> bool {
    *joined == 0
}

impl Kept {
    /// A line for `asked`, asked by `by` at `at`, keeping what its ask
    /// says of itself and nothing of what the node judged of it: no
    /// starter, quest, session it brings back or outcome yet, and
    /// nothing of who a relaying node says asked it, which only the
    /// node that judged that relay may keep.
    #[must_use]
    pub fn asked(at: i64, by: By, asked: &crate::wire::Start) -> Self {
        Self {
            at,
            by,
            started_by: None,
            folder: asked.folder.clone(),
            program: asked.command.first().cloned(),
            resumes: None,
            reopens: None,
            carried: None,
            left_started_by: None,
            left_with_no_starter: None,
            arrival_matched_no_carry: None,
            arrives: crate::carry::arrives(&asked.command).is_some(),
            machine: None,
            held: None,
            failed: None,
            refused: None,
            once: None,
            joined: 0,
            again: false,
            declared: asked.work.fence,
            relayed_from: None,
            relay_proven: false,
            title: asked.title.clone(),
            owner: asked.owner.clone(),
            quest: None,
            sprouted_from: None,
            made_by: asked.made_by.clone(),
            asked: None,
        }
    }

    /// The machine whose relays it is counted beside, apart from each
    /// other start no cell is charged for: the one that relayed it,
    /// where no cell started it and a link's key proved the relay
    /// ([`Kept::relay_proven`]). Until 8 December 2026 every room's
    /// relays shared one cell's number, so one busy room spent the
    /// hour of all the rest.
    fn relay(&self) -> Option<&str> {
        self.relayed_from
            .as_deref()
            .filter(|_| self.relay_proven && self.started_by.is_none())
    }

    /// Who the node that counted it at its own socket found asking
    /// it, where its line says it began a cell: of a line this node
    /// counted itself, who the line is booked as asked by
    /// ([`found_asking`]); of one relayed here, what the node that
    /// relayed it said, which is kept of its maker's relay alone
    /// ([`Kept::asked`]). None of an agent's start no session
    /// claimed, of a relayed line that keeps no asker, and of a line
    /// that says its start brought a session back
    /// ([`Kept::resumes`], [`Kept::reopens`]) or had an arrival's
    /// shape ([`Kept::arrives`], and on an older line
    /// [`Kept::carried`] or [`Kept::left_started_by`]), since
    /// whoever asks to bring back or move a cell makes none; the
    /// last, or [`Kept::left_with_no_starter`] where that carry
    /// kept no starter, also marks this node's own bringing back of
    /// a session whose carry failed, whatever agent it was asked
    /// with; and none of a line that names no starter for its
    /// words matching no carry ([`Kept::arrival_matched_no_carry`]).
    /// It
    /// reads the line's marks and no more, and they err both ways:
    /// a session brought back by words the node knows as no bringing
    /// back ([`brings_back`]) is booked as new work and names its
    /// asker, and new work worded as an arrival names nobody. The
    /// marks are read before the relay's word, so a relayed arrival
    /// that keeps an asker names nobody too. The line of its maker's
    /// relay, the one relayed line that keeps an asker, is made with
    /// no mark but [`Kept::arrives`]; an agent's relayed line may
    /// say the others and keeps no asker. It is the line's word and
    /// not the hold's: what a hold's own process named for it to
    /// start next has no line, and is read as the first start's.
    fn asked_by(&self) -> Option<crate::wire::Maker> {
        let back = self.resumes.is_some() || self.reopens.is_some();
        let moved = self.arrives || self.carried.is_some() || self.left_started_by.is_some();
        if back || moved || self.says_no_starter() {
            return None;
        }
        match self.relayed_from {
            Some(_) => self.asked.as_ref().map(|asked| asked.by.clone()),
            None => found_asking(self.by, self.started_by.as_deref()),
        }
    }

    /// Whether its line says the book names no starter of it,
    /// whichever cell it counts toward: its session left with none
    /// ([`Kept::left_with_no_starter`]), or it is shaped as the
    /// arrival of a session this node carried and matched no carry
    /// it kept ([`Kept::arrival_matched_no_carry`]).
    fn says_no_starter(&self) -> bool {
        self.left_with_no_starter.is_some() || self.arrival_matched_no_carry.is_some()
    }

    /// Whether it counts toward its cell's number and agents' number
    /// through the node: an agent's start of new work the node let go
    /// ahead, started or not, since a start that fails can still have
    /// spent; one asked again where it went counted as the first.
    fn counts(&self) -> bool {
        matches!(self.by, By::Agent(_))
            && self.refused.is_none()
            && !self.again
            && self.resumes.is_none()
            && self.carried.is_none()
    }

    /// Whether it is the node's own bringing back of a session that
    /// stood on its machine, after a carry of it failed with nothing
    /// started or after a boot: it brings a session back, came by no
    /// link, is shaped as no carry's arrival, and says what the
    /// node's own line kept of who started that session
    /// ([`Kept::left_started_by`], [`Kept::left_with_no_starter`]),
    /// which the node says of such a start alone beside a carry's
    /// arrival, and never on an asker's word.
    ///
    /// What it gives: the book tells the node's own return of a
    /// session from an asker's resume of one by words it already
    /// keeps.
    fn returns_by_the_node(&self) -> bool {
        let says_who_left = self.left_started_by.is_some() || self.left_with_no_starter.is_some();
        self.resumes.is_some() && self.relayed_from.is_none() && !self.arrives && says_who_left
    }

    /// Whether it was asked under the name `once`, by an asker like `by`
    /// for `cell`.
    fn under(&self, by: By, cell: Option<&str>, once: &str) -> bool {
        // The person apart from an agent, but not one fence from
        // another, since the asker's fence may come out otherwise when it
        // asks again; the cell and the name tell one agent's asks apart.
        let alike = matches!(
            (self.by, by),
            (By::Person, By::Person) | (By::Agent(_), By::Agent(_))
        );
        self.once.as_deref() == Some(once) && alike && self.started_by.as_deref() == cell
    }
}

/// The session of `sessions` that `command` brings back, if it is pi's
/// and says only one that ended, by its id, after `--session`: no
/// other word, so no prompt or flag gives the
/// session new work as it comes back, and no file, which an agent may
/// have written, nor an id that could name one: only letters, digits,
/// `-` and `_`, never first `-`, which pi would read as a flag, since a
/// presence's id is its writer's word. Only pi itself is read, named
/// bare, as the person's login finds it, or by a path in
/// [`PIS_FOLDERS`], so no shell, nor a program an agent wrote and named
/// `pi` elsewhere, hides other work behind the words; and only an ended
/// session, so one running, or on a machine out of reach, where it may
/// still run, is never brought back uncounted. A bare `pi` is fenced by
/// habit alone, since the login finds it on a path an agent may write:
/// each session the node knows ended, once an hour through each node,
/// and [`RESUMED_AN_HOUR`] still bound what that hides. Where it runs,
/// and in which folder, is the caller's to pin to the session's own.
#[must_use]
pub fn brings_back<'a>(command: &[String], sessions: &'a [Session]) -> Option<&'a Session> {
    if !persons_pi(command.first()?) {
        return None;
    }
    let named = match &command[1..] {
        [flag, named] if RESUMING.contains(&flag.as_str()) => named.as_str(),
        [word] => word
            .split_once('=')
            .and_then(|(flag, named)| RESUMING.contains(&flag).then_some(named))?,
        _ => return None,
    };
    let plain = |id: &str| {
        !id.is_empty()
            && !id.starts_with('-')
            && id
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    };
    sessions
        .iter()
        .find(|session| plain(&session.id) && session.id == named)
        .filter(|session| session.state == State::Ended)
}

/// Whether the id of `session` begins another of the `sessions` the
/// node knows on its machine: pi opens a session by an id it begins
/// when none there has that id, so a resume of it may open that other
/// instead, and counts. Only that machine's, since pi looks only at
/// its own, so a presence another machine's agent wrote makes no resume
/// here count. The session named is still the one [`brings_back`]
/// finds, so a start of it is judged parked or coming back all the same.
#[must_use]
pub fn begins_another(session: &Session, sessions: &[Session]) -> bool {
    sessions.iter().any(|other| {
        other.machine == session.machine
            && other.id != session.id
            && other.id.starts_with(&session.id)
    })
}

/// Whether `program` is the person's pi: named bare, as the person's
/// login finds it, or by a path in [`PIS_FOLDERS`].
#[must_use]
pub fn persons_pi(program: &str) -> bool {
    let persons = program == PI
        || (PIS_FOLDERS.iter().any(|folder| program.starts_with(folder))
            && !program.contains("/../"));
    named_pi(program) && persons
}

/// Whether `program` is named pi, by any path.
fn named_pi(program: &str) -> bool {
    Path::new(program)
        .file_name()
        .and_then(|name| name.to_str())
        == Some(PI)
}

/// The session `command` reopens and does nothing more: the person's pi,
/// as [`brings_back`] reads it, given `--session` and the session's bare
/// id, with at most `--model` and a model after them, so no first words,
/// other flags, file or shell ride into it. A model is a provider's and
/// its own name, never a path: none begins `/` or `.`, or holds `..`. Whether such a session ended
/// is for its own machine's node to say, since another keeps none.
#[must_use]
pub fn reopens(command: &[String]) -> Option<&str> {
    let bare = |word: &str| {
        !word.is_empty()
            && !word.starts_with('-')
            && word
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '/' | ':'))
    };
    let [program, flag, session, rest @ ..] = command else {
        return None;
    };
    let model = match rest {
        [] => true,
        [model_flag, model] => {
            model_flag == "--model"
                && bare(model)
                && !model.starts_with(['/', '.'])
                && !model.contains("..")
        }
        _ => false,
    };
    let id = session
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'));
    (persons_pi(program) && flag == "--session" && bare(session) && id && model)
        .then_some(session.as_str())
}

/// The flags a told new session may be given, each with its value: they
/// choose its model, and nothing pi loads, reads or opens.
const TOLD_FLAGS: [&str; 3] = ["--model", "--provider", "--thinking"];

/// Whether the session `command` opens is told: it runs the person's pi
/// by its path in [`PIS_FOLDERS`], reopening a session as [`reopens`]
/// reads it, which is raised to the strictest it ran in, or opening a new
/// one given only first words and [`TOLD_FLAGS`]. First words are plain
/// words to it: none begins, past any space, `@`, which pi reads as a
/// file, `/`, which it may read as a command, or `!`, which it may run,
/// and none is only spaces. Anything else isn't, so its start keeps no
/// looser fence than strict: a bare `pi`, which the login finds on a
/// path a session there may write, a shell, `env` or another program,
/// which may run pi itself, a program named pi elsewhere, which an agent
/// may have written, or pi given any other flag, which may load an
/// extension or open a session of its choosing.
/// It tells only the session pi itself opens: one a session's own
/// commands open runs within that session's fence, as all its commands
/// do.
#[must_use]
pub fn tells_what_it_opens(command: &[String]) -> bool {
    let Some((program, mut words)) = command.split_first() else {
        return false;
    };
    if !persons_pi(program) || program == PI {
        return false;
    }
    if reopens(command).is_some() {
        return true;
    }
    while let Some((word, rest)) = words.split_first() {
        words = if TOLD_FLAGS.contains(&word.as_str()) {
            match rest.split_first() {
                Some((value, after)) if !value.starts_with('-') => after,
                _ => return false,
            }
        } else if word.trim_start().is_empty()
            || word.trim_start().starts_with(['-', '@', '/', '!'])
        {
            return false;
        } else {
            rest
        };
    }
    true
}

/// Whether `command` opens a new session of pi named bare, as a
/// harness's held spawn or a sprout starts one: after at most `env` and
/// the variables a harness sets for a new session, each judged by its
/// name and value, `pi` alone or `sh -c pi`, or a sprout's own command word for word
/// ([`crate::sprout::is_a_sprouts`]). No word of it reopens a session,
/// so there is no strict run of one it could let looser, and a room keeps
/// the fence such a start declares (KP0L6A, 2 December). Which pi the
/// room's login finds is the room's PATH's to say: the risk that one a
/// session wrote comes first is ISXEG8's R-room-bare-pi-told, closed by
/// a room running its kit's pi by its store path.
#[must_use]
pub fn opens_a_new_pi(command: &[String]) -> bool {
    if crate::sprout::is_a_sprouts(command) {
        return true;
    }
    let run = match command {
        [env, rest @ ..] if env == "env" => {
            let set = rest
                .iter()
                .take_while(|word| set_for_a_new_pi(word))
                .count();
            &rest[set..]
        }
        _ => command,
    };
    match run {
        [program] => program == PI,
        [sh, c, script] => sh == "sh" && c == "-c" && script == PI,
        _ => false,
    }
}

/// Whether `word` sets a variable a harness's held spawn gives a new pi,
/// each named: a fenced sandbox and the mark that keeps it, its first
/// text where that reads as a prompt, and the quest it loads and the
/// token naming its first words, each a plain word. Anything else, such
/// as `PATH` or `NODE_OPTIONS`, could load code into pi or point it at
/// a session, and no sandbox at all is never told.
fn set_for_a_new_pi(word: &str) -> bool {
    let plain = |value: &str| {
        !value.is_empty()
            && value
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b"._-".contains(&byte))
    };
    match word.split_once('=') {
        Some(("PI_SANDBOX", value)) => matches!(value, "fence" | "strict"),
        Some(("PI_FENCE_DECLARED", value)) => value == "1",
        Some(("QUEST_WORKFLOW_FIRST_TEXT", value)) => crate::sprout::reads_as_a_prompt(value),
        Some(("QUEST_WORKFLOW_AUTOLOAD_ID" | "QUEST_WORKFLOW_FIRST_WORDS", value)) => plain(value),
        _ => false,
    }
}

/// A start let go ahead, held as counted till it is kept.
#[derive(Debug)]
#[must_use = "a start let go ahead is kept once it ends"]
pub struct Admitted {
    id: u64,
    asked: Kept,
}

impl Admitted {
    /// The cell whose start this is, as its line will name it.
    #[must_use]
    pub fn starter(&self) -> Option<&str> {
        self.asked.started_by.as_deref()
    }
}

/// Who started each session a node's book of starts names, as
/// [`Starts::starters`] read it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Starters(BTreeMap<(String, String), String>);

impl Starters {
    /// The cell that started the session held as `held` on `machine`, if
    /// the book names one.
    #[must_use]
    pub fn of(&self, machine: &str, held: &str) -> Option<&str> {
        self.0
            .get(&(machine.to_owned(), held.to_owned()))
            .map(String::as_str)
    }

    /// These starters but for each hold that more than one of `claims`,
    /// each a living session's machine and hold, names, since the book
    /// can't say which of its claimants it started.
    #[must_use]
    pub fn but_shared<'a>(mut self, claims: impl IntoIterator<Item = (&'a str, &'a str)>) -> Self {
        unshared(&mut self.0, claims);
        self
    }
}

/// What the newest start of a session named of it, as its node's book
/// keeps it: what it is called on the map, whose work it does as its
/// asker said, and the quest its proven starter worked on.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Naming {
    /// What its cell is called in place of its window's name.
    pub title: Option<String>,
    /// The cell its asker named as owning the work.
    pub owner: Option<String>,
    /// The quest its starter worked on as it asked.
    pub quest: Option<String>,
    /// Who its asker said asked for its cell.
    pub made_by: Option<crate::wire::Maker>,
    /// Who the node that counted it found asking it, apart from what
    /// its asker said: this node's own judgement of a start it
    /// counted, and of one relayed here what its maker's node said.
    pub asked_by: Option<crate::wire::Maker>,
}

/// Who a node that judged a start's asker `by` at its own socket
/// found asking it: the person, or the cell `started_by` an agent's
/// start counted toward, where that could be an address
/// ([`crate::wire::Maker::fit`]); nobody for an agent's no session
/// claimed. A claim proves nothing, and the person is what a node
/// takes its asker for where nothing says otherwise, so this is a
/// reading to count and draw by and never a proof.
pub(super) fn found_asking(by: By, started_by: Option<&str>) -> Option<crate::wire::Maker> {
    use crate::wire::Maker;
    match (by, started_by) {
        (By::Person, _) => Some(Maker::Person),
        (By::Agent(_), Some(cell)) => Maker::Cell(cell.to_owned()).fit(),
        (By::Agent(_), None) => None,
    }
}

/// What each session a node's book of starts names, as
/// [`Starts::named`] read it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Named(BTreeMap<(String, String), Naming>);

impl Named {
    /// What the start of the session held as `held` on `machine` named of
    /// it, if the book keeps anything.
    #[must_use]
    pub fn of(&self, machine: &str, held: &str) -> Option<&Naming> {
        self.0.get(&(machine.to_owned(), held.to_owned()))
    }

    /// These but for each hold that more than one of `claims` names, as
    /// [`Starters::but_shared`] holds starters, since the book can't say
    /// which of its claimants it started.
    #[must_use]
    pub fn but_shared<'a>(mut self, claims: impl IntoIterator<Item = (&'a str, &'a str)>) -> Self {
        unshared(&mut self.0, claims);
        self
    }
}

/// `booked` but for each hold that more than one of `claims`, each a
/// living session's machine and hold, names.
fn unshared<'a, V>(
    booked: &mut BTreeMap<(String, String), V>,
    claims: impl IntoIterator<Item = (&'a str, &'a str)>,
) {
    let mut claimed: BTreeMap<(&str, &str), usize> = BTreeMap::new();
    for claim in claims {
        *claimed.entry(claim).or_default() += 1;
    }
    booked.retain(|(machine, held), _| {
        claimed
            .get(&(machine.as_str(), held.as_str()))
            .is_none_or(|claimants| *claimants < 2)
    });
}

/// The node's book of starts.
#[derive(Debug)]
pub struct Starts {
    file: PathBuf,
    stopped: PathBuf,
    book: Mutex<Book>,
}

#[derive(Debug, Default)]
struct Book {
    kept: VecDeque<Kept>,
    going: Vec<(u64, Kept)>,
    next: u64,
    /// The bytes its file has grown by since it was last written whole.
    written: u64,
    /// The bytes it was last written whole in: it is written whole again
    /// only once it has grown past twice that, so a book whose held starts
    /// weigh more than [`WRITTEN_MOST`], escaped lines and all, is never
    /// rewritten on every ask.
    whole: u64,
    /// The newest start of each hold let go for room, while it lives.
    past: lives::Past,
}

impl Book {
    /// Holds `start`, letting go of the oldest refused start for room,
    /// else the oldest that no longer counts within the hour, else none.
    /// One let go that is the newest of its hold is held past the bound
    /// ([`lives`]).
    fn hold(&mut self, start: Kept) {
        let since = start.at - HOUR;
        let ahead = start.at + HOUR;
        self.newer(&start);
        self.kept.push_back(start);
        while self.kept.len() > KEPT_MOST {
            let oldest = self
                .kept
                .iter()
                .position(|one| one.refused.is_some())
                .or_else(|| {
                    self.kept
                        .iter()
                        // As the count reads them: one more than an hour
                        // ahead counts no more than one long gone. An
                        // agent's resume in the hour counts toward
                        // nothing but is kept, since a second of its
                        // session counts, whether its line says
                        // `reopens` or, from an earlier node, `resumes`
                        // alone; one asked again of where it went counts
                        // toward nothing, whatever it brings back, since the
                        // first ask's line stands for it, and is let go.
                        .position(|one| {
                            !matches!(one.by, By::Agent(_))
                                || one.at <= since
                                || one.at > ahead
                                || one.again
                                || !(one.counts()
                                    || one.reopens.is_some()
                                    || one.resumes.is_some()
                                    || one.carried.is_some())
                        })
                });
            match oldest.and_then(|at| Some((at, self.kept.remove(at)?))) {
                Some((at, gone)) => self.passes(gone, at),
                None => break,
            }
        }
    }
}

/// `asked` with what an agent chose held to a bound, so its asks, refused
/// ones too, can't grow the book past what starts would.
fn bounded(mut asked: Kept) -> Kept {
    asked.folder = asked
        .folder
        .filter(|folder| folder.as_os_str().len() <= FOLDER_MOST);
    asked.program = asked
        .program
        .map(|program| program.chars().take(PROGRAM_MOST).collect());
    // A machine's name as the link's other end said it, so bounded too.
    asked.relayed_from = asked
        .relayed_from
        .map(|from| from.chars().take(PROGRAM_MOST).collect());
    // A title only as a start may name one, since a refused start's
    // line keeps what was asked, and one past the bound would grow the
    // book or break its line.
    asked.title = asked
        .title
        .filter(|title| crate::wire::title_refused(title).is_none());
    // An owner and a quest only as they read, since either is the
    // asker's or a presence's word and would otherwise grow the book.
    asked.owner = asked.owner.filter(|owner| forage::is_address(owner));
    // A maker likewise, though one unfit is left out where an owner
    // unfit is refused: an owner is whom the work answers to, and a
    // maker is only drawn.
    asked.made_by = asked.made_by.and_then(crate::wire::Maker::fit);
    asked.quest = asked
        .quest
        .filter(|quest| crate::wire::title_refused(quest).is_none());
    asked
}

impl Starts {
    /// The book kept in `file`, read back as far as [`KEPT_MOST`] starts
    /// and the newest start of each hold before them ([`lives`]), a line
    /// it can't read passed over alone.
    #[must_use]
    pub fn at(file: PathBuf) -> Self {
        let mut book = Book::default();
        if let Ok(read) = std::fs::File::open(&file) {
            book.written = read.metadata().map_or(0, |meta| meta.len());
            // By bytes, so a line that isn't UTF-8 is passed over alone
            // rather than ending the read and every start after it.
            for line in std::io::BufReader::new(read).split(b'\n') {
                let Ok(line) = line else { break };
                if let Ok(start) = serde_json::from_slice::<Kept>(&line) {
                    book.hold(start);
                }
            }
        }
        Self {
            stopped: file.with_file_name("starts.stopped"),
            file,
            book: Mutex::new(book),
        }
    }

    /// Whether the person has stopped agents' starts: also while whether
    /// they have can't be told, so a stop never lifts for a fault.
    #[must_use]
    pub fn stopped(&self) -> bool {
        self.stop_stands().unwrap_or(true)
    }

    /// Whether the person's stop stands, or why that can't be told.
    fn stop_stands(&self) -> std::io::Result<bool> {
        match self.stopped.symlink_metadata() {
            Ok(_) => Ok(true),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
            Err(error) => Err(error),
        }
    }

    /// Stops every agent's start till the person resumes them.
    ///
    /// # Errors
    ///
    /// When the stop can't be written.
    pub fn stop(&self) -> std::io::Result<()> {
        std::fs::write(&self.stopped, "")
    }

    /// Lets agents start again, within their limits.
    ///
    /// # Errors
    ///
    /// When the stop is there and can't be taken away.
    pub fn resume(&self) -> std::io::Result<()> {
        match std::fs::remove_file(&self.stopped) {
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        }
    }

    /// Lets `asked` go ahead, counting it till it is kept, or refuses it,
    /// keeping why: an agent's while the person has stopped starts, once
    /// its cell, or agents together, have started their most in the hour
    /// before it, or where it brings back a session already coming back.
    /// Each is judged under the lock that holds it as going, so two asked
    /// at once can't both pass.
    ///
    /// # Errors
    ///
    /// Why it is refused.
    pub fn admit(&self, asked: Kept) -> Result<Admitted, String> {
        let mut asked = bounded(asked);
        let refused = {
            let mut book = self.lock();
            let refused = Self::coming_back(&book, &asked).or_else(|| {
                Self::once_an_hour(&book, &mut asked);
                self.refusal(&book, &asked, asked.at).map(|(why, _)| why)
            });
            if refused.is_none() {
                let id = book.next;
                book.next += 1;
                book.going.push((id, asked.clone()));
                return Ok(Admitted { id, asked });
            }
            refused
        };
        asked.refused.clone_from(&refused);
        self.keep_line(&mut self.lock(), asked);
        Err(refused.unwrap_or_default())
    }

    /// Which of `asked` would be refused first as [`Self::admit`] judges
    /// each, admitted one after another, where waiting `waits`
    /// milliseconds for the limits to let it wouldn't do, and why: each
    /// asked no sooner than the one before it would have gone, as a caller
    /// waiting on each does, and gone when there is room. A refusal's room
    /// is said from when it was asked, not from when it would have gone.
    /// It keeps, counts and holds nothing as going, so a carry can ask for
    /// all its starts before it tells any session to end.
    pub fn would_refuse(&self, asked: &[Kept], waits: i64) -> Option<(usize, String)> {
        let mut book = self.lock().within();
        let mut gone = i64::MIN;
        for (index, one) in asked.iter().enumerate() {
            let mut one = bounded(one.clone());
            let said_at = one.at;
            one.at = one.at.max(gone);
            let refused = Self::coming_back(&book, &one).or_else(|| {
                Self::once_an_hour(&book, &mut one);
                match self.refusal(&book, &one, said_at)? {
                    (_, Some(room)) if room <= one.at + waits => {
                        one.at = room;
                        None
                    }
                    (why, _) => Some(why),
                }
            });
            if let Some(why) = refused {
                return Some((index, why));
            }
            gone = one.at;
            book.going.push((book.next, one));
            book.next += 1;
        }
        None
    }

    /// Keeps `asked` as refused for `why`, a reason the node found
    /// outside the book, such as its session being parked for its holder
    /// to wake, so every refusal is in the book whatever refused it; and
    /// answers `why`.
    pub fn refuse(&self, asked: Kept, why: String) -> String {
        let mut asked = bounded(asked);
        asked.refused = Some(why.clone());
        self.keep_line(&mut self.lock(), asked);
        why
    }

    /// Why `asked`, an agent's start bringing back a session, is refused
    /// where that session is coming back already: a start of it an agent
    /// or the person asked, counted or not, is going, or was let go
    /// within [`COMING_BACK`] of it and didn't fail, its pi perhaps not
    /// yet saying it runs, so a second would open its log beside the
    /// first. The person's own start is never refused, and nor is one
    /// asked again of the machine it went to, which that machine joins to
    /// the first under its name. Only a start of a session the node holds
    /// as ended is judged: once its pi says it runs, nothing here refuses
    /// another.
    fn coming_back(book: &Book, asked: &Kept) -> Option<String> {
        let id = asked.reopens.as_deref()?;
        if asked.by == By::Person || asked.again {
            return None;
        }
        let its = |one: &Kept| one.reopens.as_deref().or(one.resumes.as_deref()) == Some(id);
        if book.going.iter().any(|(_, going)| its(going)) {
            return Some(format!(
                "{id} is coming back already, from a start of it still going; \
                 ask again once it has gone{UNLESS_RUNNING}"
            ));
        }
        let let_go = book.kept.iter().any(|one| {
            its(one)
                && one.refused.is_none()
                && one.failed.is_none()
                && one.at > asked.at - COMING_BACK
                && one.at <= asked.at + COMING_BACK
        });
        let_go.then(|| {
            format!(
                "{id} is coming back already, from a start asked in the last {} seconds; \
                 ask again after that{UNLESS_RUNNING}",
                COMING_BACK / 1000
            )
        })
    }

    /// When the limits that refuse `asked` would let it, in milliseconds
    /// since the epoch, or none while they let it or the person's stop
    /// holds it.
    #[must_use]
    pub fn room(&self, asked: &Kept) -> Option<i64> {
        let book = self.lock();
        let mut asked = asked.clone();
        Self::once_an_hour(&book, &mut asked);
        self.refusal(&book, &asked, asked.at)
            .and_then(|(_, room)| room)
    }

    /// Counts `asked` after all where it brings back a session the book
    /// already shows brought back uncounted in the hour before it, going
    /// or kept, so a burst of starts of one ended session counts from the
    /// second on, before the first has run long enough to say so; or
    /// where agents have brought back [`RESUMED_AN_HOUR`] uncounted in
    /// that hour already. So too for one starting a session a carry
    /// took, as [`Kept::carried`] says, the two sharing that ceiling.
    /// The node's own bringing back of a session
    /// ([`Kept::returns_by_the_node`]) is held to that ceiling and to
    /// no session's hour: the session stood here until its carry or
    /// a boot closed it, and no asker chose that it be asked. Until
    /// 11 December 2026 the second in an hour counted as new work, so
    /// one whose carry failed twice inside an hour agents had filled
    /// was paced and left closed.
    fn once_an_hour(book: &Book, asked: &mut Kept) {
        let since = asked.at - HOUR;
        if asked.resumes.is_none() && asked.carried.is_none() {
            return;
        }
        let free: Vec<&Kept> = book
            .kept
            .iter()
            .chain(book.going.iter().map(|(_, going)| going))
            .filter(|one| {
                matches!(one.by, By::Agent(_))
                    && one.refused.is_none()
                    && (one.resumes.is_some() || one.carried.is_some())
                    && one.at > since
                    && one.at <= asked.at + HOUR
            })
            .collect();
        // One that failed brought nothing back, so it spends no session's
        // hour, though it still counts toward the node's ceiling.
        let again = |of: fn(&Kept) -> Option<&String>| {
            of(asked).is_some_and(|session| {
                free.iter()
                    .any(|one| one.failed.is_none() && of(one) == Some(session))
            })
        };
        let full = free.len() >= RESUMED_AN_HOUR;
        let resumed_again =
            full || (!asked.returns_by_the_node() && again(|one| one.resumes.as_ref()));
        let carried_again = full || again(|one| one.carried.as_ref());
        if resumed_again {
            asked.resumes = None;
        }
        if carried_again {
            asked.carried = None;
        }
    }

    /// Why `asked` is refused, if it is, with its room said from `said_at`,
    /// and when the limits that refuse it would let it, where it is they
    /// that do.
    fn refusal(&self, book: &Book, asked: &Kept, said_at: i64) -> Option<(String, Option<i64>)> {
        if !matches!(asked.by, By::Agent(_)) {
            return None;
        }
        match self.stop_stands() {
            Ok(false) => {}
            Ok(true) => {
                return Some((
                    format!(
                        "the person stopped agents starting sessions, and only they resume \
                         it, with `mycelium starts resume`; {STOPPED_FOR_AN_AGENT}"
                    ),
                    None,
                ));
            }
            Err(error) => {
                return Some((
                    format!("{UNTOLD_FOR_AN_AGENT}{}: {error}", self.stopped.display()),
                    None,
                ));
            }
        }
        if !asked.counts() {
            return None;
        }
        let (why, room) = Self::past_limits(book, asked)?;
        Some((paced(&why, room, said_at), Some(room)))
    }

    /// Which limit `asked` would pass, said, and when it would no longer.
    fn past_limits(book: &Book, asked: &Kept) -> Option<(String, i64)> {
        let since = asked.at - HOUR;
        let counted: Vec<&Kept> = book
            .kept
            .iter()
            .chain(book.going.iter().map(|(_, going)| going))
            // One dated up to an hour ahead of the ask, as a clock set
            // back leaves it, still counts, so a step back hands no cell a
            // fresh hour; one further ahead, as a clock run far ahead left
            // it, counts no more than one long gone, so it blocks no hour.
            .filter(|one| one.counts() && one.at > since && one.at <= asked.at + HOUR)
            .collect();
        let begun: Vec<i64> = counted
            .iter()
            .filter(|one| one.started_by == asked.started_by && one.relay() == asked.relay())
            .map(|one| one.at)
            .collect();
        let all: Vec<i64> = counted.iter().map(|one| one.at).collect();
        // Every start no cell is charged for, each machine's relays
        // and the agents of no known cell alike, which only another
        // such start is held by.
        let uncharged: Vec<i64> = counted
            .iter()
            .filter(|one| asked.started_by.is_none() && one.started_by.is_none())
            .map(|one| one.at)
            .collect();
        let cell = match (asked.started_by.as_deref(), asked.relay()) {
            (Some(cell), _) => cell.to_owned(),
            (None, Some(machine)) => format!("agents of no known cell relayed from {machine}"),
            (None, None) => "agents of no known cell".to_owned(),
        };
        // Room comes once enough of the oldest have passed the hour: the
        // node's for every start, the cell's for its own, and for a
        // start no cell is charged for the number all such share.
        let cell_limit = room_after(begun.clone(), CELL_AN_HOUR).map(|room| {
            let why = format!(
                "{cell} started {} sessions in the last hour, and a cell starts at most \
                 {CELL_AN_HOUR} an hour",
                begun.len()
            );
            (why, room)
        });
        let node_limit = room_after(all.clone(), NODE_AN_HOUR).map(|room| {
            let why = format!(
                "agents started {} sessions through this node in the last hour, and they start \
                 at most {NODE_AN_HOUR} an hour",
                all.len()
            );
            (why, room)
        });
        let uncharged_limit = room_after(uncharged.clone(), RELAYED_AN_HOUR).map(|room| {
            let why = format!(
                "agents of no known cell started {} sessions through this node in the last \
                 hour, counting those each machine beside it relayed, and together they \
                 start at most {RELAYED_AN_HOUR} an hour",
                uncharged.len()
            );
            (why, room)
        });
        // The limit said is the one whose room comes last, and of two
        // that come together the narrower.
        [cell_limit, uncharged_limit, node_limit]
            .into_iter()
            .flatten()
            .reduce(|said, next| if next.1 > said.1 { next } else { said })
    }

    /// Keeps how `admitted` ended: where it started, or why it didn't, as
    /// [`failure`] tells it, and how many asks under its name `joined` it.
    pub fn keep(&self, admitted: Admitted, ended: Result<(String, String), String>, joined: u32) {
        let Admitted { id, mut asked } = admitted;
        asked.joined = joined;
        match ended {
            Ok((machine, held)) => {
                asked.machine = Some(machine);
                asked.held = Some(held);
            }
            Err(why) => asked.failed = Some(failure(&why)),
        }
        // Going and kept under one lock, so a start asked meanwhile never
        // sees it in neither.
        let mut book = self.lock();
        book.going.retain(|(going, _)| *going != id);
        self.keep_line(&mut book, asked);
    }

    /// Keeps `admitted`, joined `joined` times, as refused for `why`,
    /// where it was refused once admitted but before anything began, so
    /// it spends none of the limits a start that began or failed counts
    /// toward ([`Kept::counts`]).
    pub fn keep_unbegun(&self, admitted: Admitted, why: &str, joined: u32) {
        let Admitted { id, mut asked } = admitted;
        asked.joined = joined;
        // Cut as a failure is, to its first words, since what follows
        // may be as long as the asker's words make it.
        asked.refused = Some(failure(why));
        let mut book = self.lock();
        book.going.retain(|(going, _)| *going != id);
        self.keep_line(&mut book, asked);
    }

    /// Writes `start` in the book, in one write so two kept at once never
    /// interleave, and holds it in `book`; once the file has grown by
    /// [`WRITTEN_MOST`], or names starts the book let go for being too
    /// many past its bound, writes it again whole from what `book`
    /// holds.
    fn keep_line(&self, book: &mut Book, start: Kept) {
        let written = serde_json::to_string(&start)
            .map_err(std::io::Error::other)
            .and_then(|line| {
                let line = format!("{line}\n");
                std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(&self.file)?
                    .write_all(line.as_bytes())?;
                Ok(line.len() as u64)
            });
        match written {
            Ok(bytes) => book.written += bytes,
            Err(error) => said!("a start isn't kept in {}: {error}", self.file.display()),
        }
        book.hold(start);
        let thinned = book.thinned();
        if thinned || book.written > WRITTEN_MOST.max(book.whole.saturating_mul(2)) {
            match self.write_whole(book) {
                Ok(bytes) => {
                    book.written = bytes;
                    book.whole = bytes;
                }
                Err(error) => {
                    // Tried again only once it doubles again, so a full
                    // disk isn't rewritten on every ask, and no copy is
                    // left beside it.
                    book.whole = book.written;
                    let _ = std::fs::remove_file(self.file.with_extension("jsonl.new"));
                    said!(
                        "the starts in {} aren't written again: {error}",
                        self.file.display()
                    );
                }
            }
        }
    }

    /// Writes the book's file again as `book` holds it, through a file
    /// beside it, so a stop part way leaves the old one whole.
    fn write_whole(&self, book: &Book) -> std::io::Result<u64> {
        let mut text = String::new();
        for start in book.written_as() {
            text.push_str(&serde_json::to_string(start).map_err(std::io::Error::other)?);
            text.push('\n');
        }
        let beside = self.file.with_extension("jsonl.new");
        std::fs::write(&beside, &text)?;
        std::fs::rename(&beside, &self.file)?;
        Ok(text.len() as u64)
    }

    /// The cell that started each session this node started for one, as
    /// its book says, by the machine and held id it landed as: the newest
    /// line for each, read under one hold of the book, so a node judging
    /// every session holds back no start while it does.
    #[must_use]
    pub fn starters(&self) -> Starters {
        let mut starters = BTreeMap::new();
        for one in self.lock().lines() {
            let (Some(machine), Some(held)) = (&one.machine, &one.held) else {
                continue;
            };
            let landed = (machine.clone(), held.clone());
            // Only an agent's start names its starter, so no cell ends a
            // start booked as the person's, whatever its line says of
            // who asked. A carry's arrival names the cell its line keeps
            // as its session's starter where it left: alone where the
            // start is the person's, and before the cell that asked it
            // where an agent's, which gains no end by carrying. So
            // does the node's own resume of a session whose carry
            // failed, where that carry's line keeps one. Where the
            // carry's line keeps none, either start's line says so
            // and names nobody, whichever cell it counts toward,
            // and so takes away what an older line named for the
            // same machine and hold. So does the line of an agent's
            // start shaped as the arrival of a session this node
            // carried that matched no carry it kept.
            let left = one.left_started_by.as_ref();
            let starter = match one.by {
                By::Agent(_) => left.or(one.started_by.as_ref()),
                By::Person => left,
            };
            let starter = starter.filter(|_| !one.says_no_starter());
            match starter {
                Some(by) => starters.insert(landed, by.clone()),
                None => starters.remove(&landed),
            };
        }
        Starters(starters)
    }

    /// What each session this node started was named, as its book says,
    /// by the machine and held id it landed as: the newest line for
    /// each, as [`Self::starters`] reads them, so a start again under the
    /// same hold that names no title leaves it its window's name.
    #[must_use]
    pub fn named(&self) -> Named {
        let mut named = BTreeMap::new();
        for one in self.lock().lines() {
            let (Some(machine), Some(held)) = (&one.machine, &one.held) else {
                continue;
            };
            // The quest a line keeps is the asking cell's, which a
            // carry's arrival names the starter only where it is the
            // cell its session left with, and which a line that says
            // its session left with no starter, or that its arrival
            // matched no carry, names nobody's.
            let left = one.left_started_by.as_ref();
            let asked = left.is_none_or(|left| Some(left) == one.started_by.as_ref())
                && !one.says_no_starter();
            let naming = Naming {
                title: one.title.clone(),
                owner: one.owner.clone(),
                quest: one.quest.clone().filter(|_| asked),
                made_by: one.made_by.clone(),
                asked_by: one.asked_by(),
            };
            named.insert((machine.clone(), held.clone()), naming);
        }
        Named(named)
    }

    /// Each hold on `machine` the book keeps as sprouted below another,
    /// by its held id, with the hold it sprouted from: the newest line
    /// for each held id, as [`Self::named`] reads them, so a hold started
    /// again under the same id by anything but a sprout is no longer one.
    /// A refused start held nothing, so it says nothing.
    #[must_use]
    pub fn sprouted(&self, machine: &str) -> BTreeMap<String, String> {
        let mut sprouted = BTreeMap::new();
        for one in self.lock().lines() {
            let Some(held) = one.held.as_ref().filter(|_| one.refused.is_none()) else {
                continue;
            };
            if one.machine.as_deref() != Some(machine) {
                continue;
            }
            match &one.sprouted_from {
                Some(parent) => sprouted.insert(held.clone(), parent.clone()),
                None => sprouted.remove(held),
            };
        }
        sprouted
    }

    /// The machine that relayed the newest start the book keeps as `held`
    /// landed on `here`, where it let that start go ahead as relayed from
    /// there, an agent's or the person's: none for one refused, one that
    /// landed elsewhere, or one asked here. Read of `here`'s hold alone:
    /// a start another machine holds under the id, which a far end may
    /// choose, says nothing of who may end this one.
    #[must_use]
    pub fn relayed_from(&self, held: &str, here: &str) -> Option<String> {
        self.lock()
            .newest_on(here, held)
            .filter(|one| one.refused.is_none())
            .and_then(|one| one.relayed_from.clone())
    }

    /// The newest start the book keeps as `held` landed on `here`, where
    /// it let that start go ahead: none for one refused or one that
    /// landed elsewhere, as [`Starts::relayed_from`] reads none.
    #[must_use]
    pub fn started(&self, held: &str, here: &str) -> Option<Kept> {
        self.lock()
            .newest_on(here, held)
            .filter(|one| one.refused.is_none())
            .cloned()
    }

    /// The strictest fence the book says an agent's start let go ahead on
    /// `here` ran `session` in: one that reopened, resumed or carried it,
    /// or one whose hold a session of that id on `here` among `sessions`
    /// names. None where the book names none, or only the person's. A
    /// hold is the session's own claim, so it only ever raises the fence.
    #[must_use]
    pub fn fence_of(
        &self,
        session: &str,
        here: &str,
        sessions: &[Session],
    ) -> Option<crate::declared::Kind> {
        let holds: Vec<&str> = sessions
            .iter()
            .filter(|one| one.id == session && one.machine == here)
            .filter_map(|one| one.held.as_deref())
            .collect();
        self.lock()
            .lines()
            .filter(|one| one.refused.is_none() && one.machine.as_deref() == Some(here))
            .filter(|one| {
                [&one.reopens, &one.resumes, &one.carried]
                    .into_iter()
                    .any(|named| named.as_deref() == Some(session))
                    || one
                        .held
                        .as_deref()
                        .is_some_and(|held| holds.contains(&held))
            })
            .filter_map(|one| match one.by {
                By::Agent(kind) => Some(kind),
                By::Person => None,
            })
            .max()
    }

    /// The machine the newest start the book keeps as `held` landed on,
    /// if it keeps one: the book is kept on disk, so a node started
    /// again still knows where it started each hold, as far back as
    /// [`KEPT_MOST`] starts and, of a hold that lives, past them
    /// ([`lives`]).
    #[must_use]
    pub fn landed_on(&self, held: &str) -> Option<String> {
        self.lock()
            .newest_as(held)
            .and_then(|one| one.machine.clone())
    }

    /// A machine other than `machine` that a start the book keeps
    /// as `held` landed on, the one whose name sorts first, if it
    /// keeps any: the book keeps each start by its machine and its
    /// hold, ended or not, so one id on two machines is two holds.
    #[must_use]
    pub fn landed_elsewhere(&self, held: &str, machine: &str) -> Option<String> {
        let book = self.lock();
        let held_as = |one: &&Kept| one.held.as_deref() == Some(held);
        let machines = book.lines().filter(held_as);
        let others = machines.filter_map(|one| one.machine.as_deref());
        others.filter(|on| *on != machine).min().map(str::to_owned)
    }

    /// Counts one more ask under the name `once`, by `by` for the cell
    /// `cell`, as joining the start still landing under it, as the list
    /// of starts shows it; the count its line keeps is its lead's.
    pub fn joined(&self, by: By, cell: Option<&str>, once: &str) {
        let mut book = self.lock();
        if let Some((_, going)) = book
            .going
            .iter_mut()
            .find(|(_, one)| one.under(by, cell, once))
        {
            going.joined = going.joined.saturating_add(1);
        }
    }

    /// Where the start under the name `once`, by `by` for the cell `cell`,
    /// landed within the hour before `at`, as the book read back says:
    /// its machine and held id.
    #[must_use]
    pub fn landed(
        &self,
        by: By,
        cell: Option<&str>,
        once: &str,
        at: i64,
    ) -> Option<(String, String)> {
        self.lock()
            .kept
            .iter()
            .rev()
            .filter(|one| one.at > at - HOUR && one.under(by, cell, once))
            .find_map(|one| one.machine.clone().zip(one.held.clone()))
    }

    /// The newest `most` starts, newest last, those still landing after
    /// those that ended.
    #[must_use]
    pub fn newest(&self, most: usize) -> Vec<Kept> {
        let book = self.lock();
        let all: Vec<&Kept> = book
            .kept
            .iter()
            .chain(book.going.iter().map(|(_, going)| going))
            .collect();
        all[all.len().saturating_sub(most)..]
            .iter()
            .map(|&one| one.clone())
            .collect()
    }

    fn lock(&self) -> MutexGuard<'_, Book> {
        // A panic while holding the lock leaves the book as it was before
        // it, so carrying on with it is sound.
        self.book.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// When starts dated `ats` leave room under `most` an hour: once the
/// oldest past `most`, one fewer, have passed the hour; none while they
/// leave room already.
fn room_after(mut ats: Vec<i64>, most: usize) -> Option<i64> {
    let past = ats.len().checked_sub(most)?;
    ats.sort_unstable();
    Some(ats[past] + HOUR)
}

/// `why` a start is refused, said with when there is room again, `room`,
/// as from `at`, and what an agent does then: it paces agents, so the
/// person is no one to ask.
pub fn paced(why: &str, room: i64, at: i64) -> String {
    let minutes = match u64::try_from(room - at).unwrap_or(0).div_ceil(60_000) {
        1 => "1 minute".to_owned(),
        minutes => format!("{minutes} minutes"),
    };
    let clock = jiff::Timestamp::from_millisecond(room)
        .map(|room| {
            room.to_zoned(jiff::tz::TimeZone::system())
                .strftime("%H:%M")
                .to_string()
        })
        .unwrap_or_default();
    format!(
        "{why}; there is room again in {minutes}, at {clock}, so ask again then. \
         {PACED_FOR_AN_AGENT}"
    )
}

/// Where a node whose runs are kept in `runs` keeps its starts: beside
/// them.
#[must_use]
pub fn beside(runs: &Path) -> PathBuf {
    runs.with_file_name("starts.jsonl")
}

/// Why a start failed, as the book keeps it: the node's own reason alone,
/// before the first `: `, past which a holder's words name the whole
/// command, and no more than [`FAILED_MOST`] characters. The asker is
/// told the whole of it; the book keeps no argument rather than more.
fn failure(why: &str) -> String {
    why.split(": ")
        .next()
        .unwrap_or_default()
        .chars()
        .take(FAILED_MOST)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::declared::Kind;

    const NOW: i64 = 1_800_000_000_000;

    /// The person's pi by a path in [`PIS_FOLDERS`].
    const PERSONS_PI: &str = "/run/current-system/sw/bin/pi";

    // The login finds a bare pi on its path, and on a room the first
    // folder there is one its sessions' account may write, so a pi a
    // session wrote could open what it likes: what it opens is untold.
    #[test]
    fn a_bare_pi_tells_nothing_of_what_it_opens() {
        for words in [
            &["pi"][..],
            &["pi", "go on"],
            &["pi", "--session", "s-gone_1"],
        ] {
            let command: Vec<String> = words.iter().map(|&word| word.to_owned()).collect();
            assert!(!tells_what_it_opens(&command), "{words:?}");
        }
    }

    // A harness's held spawn and a sprout each open a new session of a
    // bare pi, which reopens nothing; anything that could reopen one, or
    // set what loads code into pi, isn't one.
    #[test]
    fn a_new_pi_a_harness_or_a_sprout_starts_is_told_apart() {
        let owned =
            |words: &[&str]| -> Vec<String> { words.iter().map(|&word| word.to_owned()).collect() };
        let spawn = owned(&[
            "env",
            "QUEST_WORKFLOW_AUTOLOAD_ID=QEST-20261107-HARBOR",
            "QUEST_WORKFLOW_FIRST_TEXT=go on, then say so",
            "PI_SANDBOX=fence",
            "PI_FENCE_DECLARED=1",
            "sh",
            "-c",
            "pi",
        ]);
        for (command, why) in [
            (owned(&["pi"]), "pi alone"),
            (spawn.clone(), "a harness's held spawn"),
            (crate::sprout::command("hello", None), "a sprout"),
            (
                crate::sprout::command("hello", Some(r#"{"v":1}"#)),
                "a seeded sprout",
            ),
        ] {
            assert!(opens_a_new_pi(&command), "{why}: {command:?}");
        }
        let mut guarded = crate::sprout::command("hello", None);
        guarded[2].push_str("; pi --session s-gone");
        for (command, why) in [
            (owned(&["pi", "--session", "s-gone"]), "a reopening"),
            (
                owned(&["sh", "-c", "pi --session s-gone"]),
                "a reopening shelled",
            ),
            (owned(&["env", "PATH=/tmp", "pi"]), "a path set"),
            (
                owned(&["env", "QUEST_WORKFLOW_AUTOLOAD_ID=$(sh)", "pi"]),
                "a shell's word",
            ),
            (owned(&["bash", "-c", "pi"]), "another shell"),
            (owned(&["/tmp/pi"]), "pi by a path anyone writes"),
            (guarded, "a sprout whose guard runs more"),
            (
                owned(&["env", "PI_SANDBOX=none", "pi"]),
                "no sandbox at all",
            ),
            (
                owned(&["env", "QUEST_WORKFLOW_ORCHESTRATE=1", "pi"]),
                "a variable no held spawn sets",
            ),
            (
                owned(&["env", "QUEST_WORKFLOW_FIRST_TEXT= /resume", "pi"]),
                "a command of pi's behind a space",
            ),
            (
                owned(&["env", "QUEST_WORKFLOW_FIRST_TEXT=   ", "pi"]),
                "first text of spaces alone",
            ),
            (
                crate::sprout::command(" !pi --session s-gone", None),
                "a sprout's shell command behind a space",
            ),
        ] {
            assert!(!opens_a_new_pi(&command), "{why}: {command:?}");
        }
    }

    // A room keeps the fence a sprout declares only where its command
    // opens a new pi, so one naming its model must still read as one.
    #[test]
    fn a_sprout_naming_its_model_opens_a_new_pi() {
        let naming = |model: &str| {
            let mut command = crate::sprout::command("hello", None);
            command.extend(["--model".to_owned(), model.to_owned()]);
            command
        };
        assert!(opens_a_new_pi(&naming("anthropic/claude-fable-5-2")));
        assert!(
            !opens_a_new_pi(&naming("--session")),
            "a flag in a model's place may reopen one"
        );
    }

    #[test]
    fn only_the_persons_pi_opening_a_new_session_or_a_reopening_tells_what_it_opens() {
        // pi below is the person's by its path: a bare pi is judged apart.
        let tells = |words: &[&str]| {
            let command: Vec<String> = words
                .iter()
                .map(|&word| if word == PI { PERSONS_PI } else { word })
                .map(str::to_owned)
                .collect();
            tells_what_it_opens(&command)
        };
        for (words, why) in [
            (&["pi", "--session", "s-gone_1"][..], "a reopening"),
            (&["pi", "go on"], "a new session"),
            (&["pi"], "pi given nothing"),
            (
                &[
                    "pi",
                    "--model",
                    "skiff/large",
                    "--thinking",
                    "high",
                    "go on",
                ],
                "a new session choosing its model",
            ),
            (
                &["/run/current-system/sw/bin/pi", "go on"],
                "the person's pi by its path",
            ),
        ] {
            assert!(tells(words), "{why}: {words:?}");
        }
        for (words, why) in [
            (&["sh", "-c", "pi -c"][..], "a shell running pi"),
            (
                &["sh", "-c", "exec pi --session s-gone_1"],
                "a shell reopening",
            ),
            (&["env", "pi", "--continue"], "env running pi"),
            (&["agent"], "another program"),
            (&["/opt/bin/pi", "go on"], "a program named pi elsewhere"),
            (&["/tmp/skiff/pi"], "a pi an agent may have written"),
            (&["pi", "-c"], "pi picking its session"),
            (&["pi", "--session=s-gone_1"], "a session named another way"),
            (
                &["pi", "--session", "s-gone_1", "go on"],
                "a reopening with more words",
            ),
            (
                &["pi", "--session-id", "s-gone_1"],
                "a session by its id flag",
            ),
            (&["pi", "--continue", "go on"], "pi continuing"),
            (&["pi", "-r"], "pi resuming"),
            (&["pi", "--fork", "s-gone_1"], "pi forking"),
            (&["pi", "-e", "ext.ts"], "pi loading an extension"),
            (&["pi", "@notes.md"], "pi reading a file"),
            (&["pi", "/resume"], "pi given a command"),
            (&["pi", "!pi --session s-gone_1"], "pi given a shell line"),
            (&["pi", " /resume"], "a command behind a space"),
            (
                &["pi", "\t!pi --session s-gone_1"],
                "a shell line behind a tab",
            ),
            (&["pi", "\n@notes.md"], "a file behind a new line"),
            (&["pi", "  "], "words of nothing but spaces"),
            (
                &["pi", "go on", "--fork", "s-gone_1"],
                "a flag after first words",
            ),
            (&["pi", "--model"], "a told flag without its value"),
            (&["pi", "--model", "--continue"], "a told flag given a flag"),
            (&[], "nothing"),
        ] {
            assert!(!tells(words), "{why}: {words:?}");
        }
    }

    // WCJQSG's ruling (2026-11-19): a strict cell may reopen a session
    // homed on looser ground with nothing carried into it.
    #[test]
    fn a_reopening_is_the_persons_pi_given_a_bare_session_and_nothing_more() {
        let read = |words: &[&str]| {
            let command: Vec<String> = words.iter().map(|&word| word.to_owned()).collect();
            reopens(&command).map(str::to_owned)
        };
        let gone = Some("s-gone_1".to_owned());
        assert_eq!(read(&["pi", "--session", "s-gone_1"]), gone);
        assert_eq!(
            read(&[
                "pi",
                "--session",
                "s-gone_1",
                "--model",
                "anthropic/opus-4.5:high"
            ]),
            gone,
            "a model may be named"
        );
        assert_eq!(
            read(&[
                "/etc/profiles/per-user/joel/bin/pi",
                "--session",
                "s-gone_1"
            ]),
            gone,
            "and pi by the person's own path"
        );
        for (words, why) in [
            (&["pi", "--session", "s-gone_1", "go on"][..], "first words"),
            (&["pi", "--session", "s-gone_1", "-p", "x"], "another flag"),
            (
                &["pi", "--session", "s-gone_1", "--model", "-p"],
                "a flag as model",
            ),
            (&["pi", "--session", "/tmp/x_s-gone_1.jsonl"], "a file"),
            (
                &["pi", "--session", "s-gone_1", "--model", "/tmp/model"],
                "a path as model",
            ),
            (
                &["pi", "--session", "s-gone_1", "--model", "./model"],
                "a relative path as model",
            ),
            (
                &["pi", "--session", "s-gone_1", "--model", "x/../../model"],
                "a model climbing out",
            ),
            (&["pi", "--session-id", "s-gone_1"], "another resuming flag"),
            (&["pi", "--session", "-x"], "a flag as session"),
            (
                &["/home/x/bin/pi", "--session", "s-gone_1"],
                "an agent's pi",
            ),
            (&["sh", "-c", "pi --session s-gone_1"], "a shell"),
            (&["pi", "--session"], "no session"),
        ] {
            assert_eq!(read(words), None, "none with {why}");
        }
    }

    #[test]
    fn a_hold_two_living_sessions_claim_takes_no_starter_from_the_book() {
        let booked = |machine: &str, held: &str| {
            ((machine.to_owned(), held.to_owned()), "OAR001".to_owned())
        };
        let starters = Starters(BTreeMap::from([
            booked("kestrel", "h-1"),
            booked("kestrel", "h-2"),
            booked("skiff", "h-1"),
        ]))
        .but_shared([
            ("kestrel", "h-1"),
            ("kestrel", "h-1"),
            ("kestrel", "h-2"),
            ("skiff", "h-1"),
        ]);
        assert_eq!(starters.of("kestrel", "h-1"), None, "claimed twice");
        assert_eq!(
            [starters.of("kestrel", "h-2"), starters.of("skiff", "h-1")],
            [Some("OAR001"); 2],
            "claimed once, and the same hold on another machine is its own"
        );
    }

    #[test]
    fn a_failure_keeps_the_nodes_reason_and_no_argument() {
        let (dir, starts) = book();
        let admitted = starts.admit(agent("OSPREY", NOW)).expect("within");
        let why = "it didn't start: couldn't hold pi --said-once: gone";
        starts.keep(admitted, Err(why.to_owned()), 0);
        let book = std::fs::read_to_string(dir.path().join("starts.jsonl")).expect("kept");
        assert!(book.contains(r#""failed":"it didn't start""#), "{book}");
        assert!(!book.contains("--said-once"), "{book}");
        let long = "x".repeat(FAILED_MOST * 2);
        assert_eq!(failure(&long).chars().count(), FAILED_MOST);
    }

    #[test]
    fn a_failed_rewrite_waits_for_the_next_doubling_and_leaves_no_copy() {
        let (dir, starts) = book();
        let beside = dir.path().join("starts.jsonl.new");
        // A folder where the book goes takes no copy renamed onto it.
        std::fs::create_dir(dir.path().join("starts.jsonl")).expect("a folder");
        started(&starts, agent("OSPREY", NOW), "h-1");
        starts.lock().written = WRITTEN_MOST + 1;
        started(&starts, agent("OSPREY", NOW), "h-2");
        let book = starts.lock();
        assert_eq!(
            book.whole, book.written,
            "the next try waits for a doubling"
        );
        drop(book);
        assert!(!beside.exists(), "no copy is left beside the book");
    }

    #[test]
    fn a_start_dated_far_ahead_is_let_go_before_one_that_counts() {
        let (_dir, starts) = book();
        let mut book = starts.lock();
        book.hold(agent("OSPREY", NOW + 2 * HOUR));
        for one in 1..KEPT_MOST {
            book.hold(agent("OSPREY", NOW + i64::try_from(one).expect("few")));
        }
        book.hold(agent("TERN", NOW + 5_000));
        assert_eq!(book.kept.len(), KEPT_MOST);
        assert!(
            book.kept.iter().all(|one| one.at < NOW + HOUR),
            "the far one went"
        );
    }

    fn asked(by: By, cell: Option<&str>, at: i64) -> Kept {
        Kept {
            at,
            by,
            started_by: cell.map(str::to_owned),
            folder: None,
            program: Some("pi".to_owned()),
            resumes: None,
            reopens: None,
            carried: None,
            left_started_by: None,
            left_with_no_starter: None,
            arrival_matched_no_carry: None,
            arrives: false,
            machine: None,
            held: None,
            failed: None,
            refused: None,
            once: None,
            joined: 0,
            again: false,
            declared: None,
            relayed_from: None,
            relay_proven: false,
            title: None,
            owner: None,
            quest: None,
            sprouted_from: None,
            made_by: None,
            asked: None,
        }
    }

    /// A start of `session` where a carry `cell` ordered took it, as the
    /// node asks it once it has held it to that carry.
    fn carrying(cell: &str, session: &str, at: i64) -> Kept {
        Kept {
            carried: Some(session.to_owned()),
            ..agent(cell, at)
        }
    }

    // WCJQSG (2026-11-19): an orchestrator carrying its quest's sessions
    // to another machine begins no new work, so it spends none of its
    // cell's number; bringing one back and forth is still bounded.
    #[test]
    fn a_carry_an_orchestrator_ordered_starts_its_sessions_uncounted_once_an_hour() {
        let (_dir, starts) = book();
        // Past the cell's number, as a quest of many sessions carries.
        for one in 0..=CELL_AN_HOUR {
            let at = NOW + i64::try_from(one).expect("few");
            started(&starts, carrying("OSPREY", &format!("s-{one}"), at), "h");
        }
        for _ in 0..CELL_AN_HOUR {
            started(&starts, agent("OSPREY", NOW + 100), "h");
        }
        starts
            .admit(agent("OSPREY", NOW + 100))
            .expect_err("new work still counts");
        starts
            .admit(carrying("OSPREY", "s-0", NOW + 100))
            .expect_err("and so does carrying one again within the hour");
        // The node's ceiling is shared with the sessions brought back.
        let (_dir, starts) = book();
        for one in 0..RESUMED_AN_HOUR {
            let at = NOW + i64::try_from(one).expect("few");
            let cell = format!("C{one:05}");
            let kept = if one % 2 == 0 {
                resuming(&cell, &format!("s-{one}"), at)
            } else {
                carrying(&cell, &format!("s-{one}"), at)
            };
            started(&starts, kept, "h");
        }
        let next = starts
            .admit(carrying("OSPREY", "s-last", NOW + 200))
            .expect("room in the cell");
        assert_eq!(
            next.asked.carried, None,
            "past the ceiling, one more counts"
        );
    }

    // A2VLJN (2026-11-21): a carry asks for all its starts before it
    // tells any session to end, so the ask weighs them together as admit
    // would let them go one after another, and holds none as going.
    #[test]
    fn a_carrys_starts_are_weighed_together_as_admit_would_let_them_go() {
        let (_dir, starts) = book();
        for one in 0..CELL_AN_HOUR - 2 {
            let at = NOW + i64::try_from(one).expect("few");
            started(&starts, agent("OSPREY", at), "h");
        }
        let two = [agent("OSPREY", NOW + 100), agent("OSPREY", NOW + 101)];
        assert_eq!(refused(&starts, &two, 0), None, "two fit its number");
        let three = [
            agent("OSPREY", NOW + 100),
            agent("OSPREY", NOW + 101),
            agent("OSPREY", NOW + 102),
        ];
        let (third, why) = starts.would_refuse(&three, 0).expect("the third doesn't");
        assert_eq!(third, 2, "the third is the one refused");
        assert!(why.contains(&osprey_full()), "{why}");
        started(&starts, agent("OSPREY", NOW + 200), "h");
        started(&starts, agent("OSPREY", NOW + 201), "h");
        let late = agent("OSPREY", NOW + 300);
        assert_eq!(
            refused(&starts, std::slice::from_ref(&late), 0),
            starts.admit(late).err(),
            "the ask held none as going, and refuses as admit does"
        );
        let soon = NOW + HOUR - 30_000;
        assert_eq!(
            refused(&starts, &[agent("OSPREY", soon)], 60_000),
            None,
            "room within the wait lets it"
        );
        assert!(
            refused(&starts, &[agent("OSPREY", soon)], 10_000).is_some(),
            "room past it doesn't"
        );
        let carried = [
            carrying("OSPREY", "s-a", NOW + 400),
            carrying("OSPREY", "s-b", NOW + 401),
        ];
        assert_eq!(
            refused(&starts, &carried, 0),
            None,
            "an ordered carry's arrivals start uncounted"
        );
        let twice = [
            carrying("OSPREY", "s-a", NOW + 400),
            carrying("OSPREY", "s-a", NOW + 401),
        ];
        assert!(
            refused(&starts, &twice, 0).is_some(),
            "but one carried twice in the hour counts"
        );
        let back = |at| reopening(By::Agent(Kind::Fence), Some("SKIFFS"), "s-c", at);
        let coming = refused(&starts, &[back(NOW + 500), back(NOW + 501)], 0)
            .expect("one session brought back twice");
        assert!(coming.contains("coming back already"), "{coming}");
    }

    #[test]
    fn each_start_asked_waits_its_minute_from_when_the_one_before_it_went() {
        let (_dir, starts) = book();
        // The cell's number: the oldest leaves the hour 30 s after the ask,
        // the next 70 s after it, which is 40 s after the first asked goes,
        // and the rest twenty minutes on.
        started(&starts, agent("OSPREY", NOW), "h");
        started(&starts, agent("OSPREY", NOW + 40_000), "h");
        for one in 0..CELL_AN_HOUR - 2 {
            let at = NOW + 1_200_000 + i64::try_from(one).expect("few");
            started(&starts, agent("OSPREY", at), "h");
        }
        let ask = NOW + HOUR - 30_000;
        let two = [agent("OSPREY", ask), agent("OSPREY", ask)];
        assert_eq!(
            refused(&starts, &two, START_WAITS_MOST),
            None,
            "the second waits from when the first went, not from the ask"
        );
        let three = [
            agent("OSPREY", ask),
            agent("OSPREY", ask),
            agent("OSPREY", ask),
        ];
        let third = refused(&starts, &three, START_WAITS_MOST)
            .expect("a third, with no room for minutes after, doesn't");
        // Its room comes 1,230 s after the ask, when the oldest of the
        // rest leaves the hour, said from the ask rather than from 70 s on,
        // when the second would have gone.
        assert!(third.contains("room again in 21 minutes"), "{third}");
    }

    /// The longest the node lets an agent's start wait, as its ask weighs.
    const START_WAITS_MOST: i64 = super::super::START_WAITS_MOST;

    /// Why the first of `asked` [`Starts::would_refuse`] refuses would be.
    fn refused(starts: &Starts, asked: &[Kept], waits: i64) -> Option<String> {
        starts.would_refuse(asked, waits).map(|(_, why)| why)
    }

    fn resuming(cell: &str, session: &str, at: i64) -> Kept {
        Kept {
            resumes: Some(session.to_owned()),
            ..agent(cell, at)
        }
    }

    /// A start bringing `session` back, as the node asks it: uncounted
    /// where the book lets it, and marked as reopening it either way.
    fn reopening(by: By, cell: Option<&str>, session: &str, at: i64) -> Kept {
        Kept {
            resumes: Some(session.to_owned()),
            reopens: Some(session.to_owned()),
            ..asked(by, cell, at)
        }
    }

    fn session(id: &str, state: &str) -> Session {
        serde_json::from_value(serde_json::json!({
            "id": id, "address": "OSPREY", "machine": "kestrel", "groups": [],
            "state": state, "at": "2026-11-18T23:00:00Z",
        }))
        .expect("a session")
    }

    #[test]
    fn a_wave_of_sessions_brought_back_all_start_though_the_persons_stop_holds_them() {
        let (_dir, starts) = book();
        // Past the cell's number and the node's together, as every session
        // a restarted machine held comes back at once.
        for one in 0..=NODE_AN_HOUR {
            let at = NOW + i64::try_from(one).expect("few");
            started(&starts, resuming("OSPREY", &format!("s-{one}"), at), "h");
        }
        for _ in 1..CELL_AN_HOUR {
            started(&starts, agent("OSPREY", NOW + 100), "h");
        }
        // Bringing one back again within the hour counts, as new work.
        started(&starts, resuming("OSPREY", "s-0", NOW + 100), "h");
        starts
            .admit(agent("OSPREY", NOW + 100))
            .expect_err("new work still counts");
        starts
            .admit(resuming("OSPREY", "s-1", NOW + 100))
            .expect_err("and so does bringing one back again");
        started(&starts, resuming("OSPREY", "s-new", NOW + 100), "h");
        starts.stop().expect("stopped");
        starts
            .admit(resuming("SKIFFS", "s-else", NOW + 100))
            .expect_err("the person's stop holds every agent's start");
    }

    #[test]
    fn the_book_keeps_an_agents_resume_in_the_hour_and_lets_the_persons_go() {
        let (_dir, starts) = book();
        let persons = Kept {
            resumes: Some("s-1".to_owned()),
            ..asked(By::Person, None, NOW)
        };
        {
            let mut book = starts.lock();
            book.hold(resuming("OSPREY", "s-0", NOW));
            book.hold(persons.clone());
            for _ in 1..KEPT_MOST {
                book.hold(asked(By::Person, None, NOW + 1));
            }
            assert!(!book.kept.contains(&persons), "the person's went first");
        }
        for _ in 0..CELL_AN_HOUR {
            started(&starts, agent("OSPREY", NOW + 2), "h");
        }
        starts
            .admit(resuming("OSPREY", "s-0", NOW + 3))
            .expect_err("the agent's was kept, so a second counts");
    }

    #[test]
    fn a_resume_the_persons_stop_held_leaves_the_next_free() {
        let (_dir, starts) = book();
        starts.stop().expect("stopped");
        starts
            .admit(resuming("OSPREY", "s-0", NOW))
            .expect_err("held");
        starts.resume().expect("resumed");
        for _ in 0..CELL_AN_HOUR {
            started(&starts, agent("OSPREY", NOW + 1), "h");
        }
        started(&starts, resuming("OSPREY", "s-0", NOW + 2), "h");
    }

    #[test]
    fn sessions_brought_back_count_toward_no_number_so_new_work_still_starts() {
        let (_dir, starts) = book();
        for one in 0..=NODE_AN_HOUR {
            let at = NOW + i64::try_from(one).expect("few");
            let cell = format!("CELL{:02}", one % 2);
            started(&starts, resuming(&cell, &format!("s-{one}"), at), "h");
        }
        assert_eq!(
            starts.room(&agent("CELL00", NOW + 100)),
            None,
            "a cell that brought back a wave has its whole hour for new work"
        );
        for one in 0..NODE_AN_HOUR {
            let at = NOW + 100 + i64::try_from(one).expect("few");
            let cell = format!("CELL{:02}", one / CELL_AN_HOUR);
            started(&starts, agent(&cell, at), "h");
        }
        let refused = starts
            .admit(agent("SKIFFS", NOW + 200))
            .expect_err("new work past the node's number still waits");
        assert!(
            refused.contains(&format!("agents started {NODE_AN_HOUR} sessions")),
            "{refused}"
        );
        started(&starts, resuming("SKIFFS", "s-last", NOW + 200), "h");
    }

    #[test]
    fn past_the_nodes_uncounted_resumes_an_hour_each_counts_as_new_work() {
        let (_dir, starts) = book();
        for one in 0..RESUMED_AN_HOUR {
            let at = NOW + i64::try_from(one).expect("few");
            started(&starts, resuming("OSPREY", &format!("s-{one}"), at), "h");
        }
        for _ in 0..CELL_AN_HOUR {
            started(&starts, agent("OSPREY", NOW + 200), "h");
        }
        let refused = starts
            .admit(resuming("OSPREY", "s-more", NOW + 201))
            .expect_err("one more resume in the hour counts");
        assert!(refused.contains(&osprey_full()), "{refused}");
        started(&starts, resuming("OSPREY", "s-more", NOW + HOUR + 1), "h");
    }

    #[test]
    fn a_resume_that_failed_still_fills_the_nodes_uncounted() {
        let (_dir, starts) = book();
        for one in 0..RESUMED_AN_HOUR {
            let at = NOW + i64::try_from(one).expect("few");
            let admitted = starts
                .admit(resuming("OSPREY", &format!("s-{one}"), at))
                .expect("it may start");
            starts.keep(admitted, Err("pi didn't start".to_owned()), 0);
        }
        let next = starts
            .admit(resuming("OSPREY", "s-more", NOW + 200))
            .expect("the cell has room for new work");
        assert_eq!(next.asked.resumes, None, "so one more counts as new work");
    }

    /// The node's own bringing back of `session`, as the node books
    /// it: a resume that says its own line kept no starter of it.
    fn returning(cell: &str, session: &str, at: i64) -> Kept {
        Kept {
            left_with_no_starter: Some(session.to_owned()),
            ..resuming(cell, session, at)
        }
    }

    // 11 December 2026: a session whose carry failed twice inside an
    // hour was brought back as new work the second time, which the
    // limits paced where agents had filled that hour, and it stayed
    // closed. No asker chooses that the node bring a session back.
    #[test]
    fn the_nodes_own_return_of_a_session_is_free_each_time_in_its_hour() {
        let (_dir, starts) = book();
        started(&starts, returning("OSPREY", "s-0", NOW), "h-1");
        let again = starts
            .admit(returning("OSPREY", "s-0", NOW + 1))
            .expect("it may start");
        assert_eq!(
            again.asked.resumes.as_deref(),
            Some("s-0"),
            "the second in its hour brings it back uncounted too"
        );
        let named = Kept {
            left_with_no_starter: None,
            left_started_by: Some("HERON".to_owned()),
            ..returning("OSPREY", "s-0", NOW + 2)
        };
        let third = starts.admit(named).expect("it may start");
        assert_eq!(
            third.asked.resumes.as_deref(),
            Some("s-0"),
            "and so does one whose line kept a starter"
        );
    }

    // The book tells the node's own return from every other start by
    // what its line says, so one that says more or less than that
    // counts from its second in the hour, as any resume does.
    #[test]
    fn no_start_but_the_nodes_own_return_is_free_past_its_first_in_the_hour() {
        let relayed = Kept {
            relayed_from: Some("tern".to_owned()),
            ..returning("OSPREY", "s-0", NOW + 1)
        };
        let arrival = Kept {
            arrives: true,
            ..returning("OSPREY", "s-0", NOW + 1)
        };
        let shapes = [
            ("an asker's resume", resuming("OSPREY", "s-0", NOW + 1)),
            ("one a link relayed", relayed),
            ("one shaped as a carry's arrival", arrival),
        ];
        for (which, second) in shapes {
            let (_dir, starts) = book();
            started(&starts, returning("OSPREY", "s-0", NOW), "h-1");
            let second = starts.admit(second).expect("it may start");
            assert_eq!(
                second.asked.resumes, None,
                "{which} of a session brought back in the hour counts"
            );
        }
    }

    #[test]
    fn the_nodes_own_returns_are_held_to_the_nodes_uncounted_an_hour() {
        let (_dir, starts) = book();
        for one in 0..RESUMED_AN_HOUR {
            let at = NOW + i64::try_from(one).expect("few");
            started(&starts, returning("OSPREY", &format!("s-{one}"), at), "h");
        }
        let next = starts
            .admit(returning("OSPREY", "s-more", NOW + 200))
            .expect("the cell has room for new work");
        assert_eq!(next.asked.resumes, None, "so one more counts as new work");
    }

    #[test]
    fn resumes_dated_up_to_an_hour_ahead_still_fill_the_nodes_uncounted() {
        let ahead = |by: i64| {
            let (dir, starts) = book();
            for one in 0..RESUMED_AN_HOUR {
                let at = NOW + by + i64::try_from(one).expect("few");
                started(&starts, resuming("OSPREY", &format!("s-{one}"), at), "h");
            }
            for _ in 0..CELL_AN_HOUR {
                started(&starts, agent("OSPREY", NOW), "h");
            }
            (dir, starts)
        };
        let (_dir, starts) = ahead(HOUR / 2);
        let refused = starts
            .admit(resuming("OSPREY", "s-more", NOW))
            .expect_err("a clock set back half an hour gains no fresh hour");
        assert!(refused.contains(&osprey_full()), "{refused}");
        let (_dir, starts) = ahead(2 * HOUR);
        started(&starts, resuming("OSPREY", "s-more", NOW), "h");
    }

    #[test]
    fn a_session_brought_back_is_coming_back_for_two_minutes_however_it_counted() {
        let (dir, starts) = book();
        let agents = By::Agent(Kind::Fence);
        let back = |session: &str, at: i64| reopening(agents, Some("OSPREY"), session, at);
        started(&starts, back("s-0", NOW), "h");
        let refused = starts
            .admit(back("s-0", NOW + COMING_BACK - 1))
            .expect_err("a retry soon after finds it coming back");
        assert!(refused.contains("s-0 is coming back already"), "{refused}");
        let book = std::fs::read_to_string(dir.path().join("starts.jsonl")).expect("kept");
        let line = book.lines().last().expect("its line");
        assert!(
            line.contains(r#""refused":"s-0 is coming back"#),
            "the refusal is booked: {line}"
        );
        // Its second in the hour counts, and still comes back only once.
        started(&starts, back("s-0", NOW + COMING_BACK), "h");
        let refused = starts
            .admit(back("s-0", NOW + COMING_BACK + 1))
            .expect_err("one counted comes back once too");
        assert!(refused.contains("s-0 is coming back already"), "{refused}");
        started(&starts, back("s-1", NOW + 1), "h");
        // One still going refuses a second however long it has taken.
        let going = starts.admit(back("s-2", NOW)).expect("it may start");
        let refused = starts
            .admit(back("s-2", NOW + 10 * COMING_BACK))
            .expect_err("a start still going is coming back");
        assert!(
            refused.contains("s-2 is coming back already, from a start of it still going"),
            "{refused}"
        );
        starts.keep(going, Ok(("skiff".to_owned(), "h".to_owned())), 0);
        // One dated past the window ahead, as a clock set back would,
        // holds none back.
        started(&starts, back("s-3", NOW + 3 * COMING_BACK), "h");
        started(&starts, back("s-3", NOW + 2), "h");
        started(
            &starts,
            reopening(By::Person, None, "s-0", NOW + COMING_BACK + 2),
            "h",
        );
        let again = Kept {
            again: true,
            ..back("s-0", NOW + COMING_BACK + 3)
        };
        started(&starts, again, "h");
    }

    #[test]
    fn one_brought_back_a_little_ahead_of_an_ask_is_coming_back() {
        let (_dir, starts) = book();
        let back = |at: i64| reopening(By::Agent(Kind::Fence), Some("OSPREY"), "s-4", at);
        started(&starts, back(NOW + COMING_BACK / 2), "h");
        let refused = starts
            .admit(back(NOW))
            .expect_err("a clock a minute behind finds it coming back");
        assert!(refused.contains("s-4 is coming back already"), "{refused}");
    }

    #[test]
    fn a_resume_that_failed_leaves_its_session_free_to_come_back() {
        let (_dir, starts) = book();
        let agents = By::Agent(Kind::Fence);
        let failed = starts
            .admit(reopening(agents, Some("OSPREY"), "s-0", NOW))
            .expect("it may start");
        starts.keep(failed, Err("pi didn't start".to_owned()), 0);
        let next = starts
            .admit(reopening(agents, Some("OSPREY"), "s-0", NOW + 1))
            .expect("one that failed brought nothing back");
        assert_eq!(
            next.asked.resumes.as_deref(),
            Some("s-0"),
            "and spent none of its hour"
        );
    }

    #[test]
    fn the_book_lets_go_of_a_start_asked_again_before_a_resume_or_one_that_counts() {
        let (_dir, starts) = book();
        // One asked again of where it went, bringing back the session its
        // first ask did.
        let again = Kept {
            again: true,
            ..reopening(By::Agent(Kind::Fence), Some("OSPREY"), "s-2", NOW)
        };
        // An uncounted resume, as this node books it and as an earlier one
        // did, with `resumes` alone: each is kept, since a second of its
        // session counts and comes back only once.
        let earlier = resuming("OSPREY", "s-0", NOW);
        let resume = reopening(By::Agent(Kind::Fence), Some("OSPREY"), "s-1", NOW);
        let mut book = starts.lock();
        book.hold(earlier.clone());
        book.hold(resume.clone());
        book.hold(again.clone());
        for _ in 2..KEPT_MOST {
            book.hold(agent("OSPREY", NOW + 1));
        }
        assert_eq!(book.kept.len(), KEPT_MOST, "the book grew past its bound");
        assert!(
            !book.kept.contains(&again),
            "the one counting nothing stayed"
        );
        assert!(
            book.kept.contains(&earlier),
            "an earlier node's resume went"
        );
        assert!(book.kept.contains(&resume), "an uncounted resume went");
    }

    #[test]
    fn a_start_brings_back_a_session_only_by_its_id_alone_while_it_doesnt_run() {
        let words = |words: &[&str]| {
            words
                .iter()
                .map(|&word| word.to_owned())
                .collect::<Vec<_>>()
        };
        let sessions = [
            session("0193-ended", "ended"),
            session("0193-busy", "busy"),
            session("0193-away", "unreachable"),
            // A presence an agent wrote, naming a file of its own as the id.
            session("/home/x/work/new.jsonl", "ended"),
            session("../new", "ended"),
            // One pi would read as a flag.
            session("--continue", "ended"),
            // A short id an agent wrote, which pi with no session of that
            // id opens as the first whose id it begins, here a busy one.
            session("0193", "ended"),
        ];
        let file = "/home/x/.pi/agent/sessions/--x--/2026-11-18T22-00-00_0193-ended.jsonl";
        for brought in [
            words(&["pi", "--session", "0193-ended"]),
            words(&["/run/current-system/sw/bin/pi", "--session", "0193-ended"]),
            words(&["pi", "--session=0193-ended"]),
            words(&["/etc/profiles/per-user/x/bin/pi", "--session=0193-ended"]),
        ] {
            assert_eq!(
                brings_back(&brought, &sessions).map(|session| session.id.as_str()),
                Some("0193-ended"),
                "{brought:?}"
            );
        }
        for new in [
            words(&["pi", "--session", "0193-busy"]),
            words(&["pi", "--session", "0193-away"]),
            words(&["pi", "--session", "0193-unknown"]),
            // Pi begins a new session under an id it finds none of.
            words(&["pi", "--session-id", "0193-ended"]),
            words(&["pi", "--session-id=0193-ended"]),
            words(&["pi", "--session", "x0193-ended"]),
            words(&["pi", "0193-ended"]),
            words(&["pi", "--session", "0193-busy", "--session", "0193-ended"]),
            words(&["pi", "--session=0193-new", "--session-id", "0193-ended"]),
            words(&["pi", "--session", "0193-ended", "-p", "new work"]),
            words(&["pi", "new work", "--session", "0193-ended"]),
            words(&["pi", "--session", "0193-ended", "--session", "0193-ended"]),
            words(&["pi", "--model", "x", "--session=0193-ended"]),
            words(&["pi", "--session", file]),
            words(&["pi", "--session", "/home/x/work/new.jsonl"]),
            words(&["pi", "--session=../new"]),
            words(&["pi", "--session", "--continue"]),
            words(&["pi", "--session=--continue"]),
            words(&["sh", "-c", "new work", "--session", "0193-ended"]),
            words(&["pip", "--session", "0193-ended"]),
            words(&["/home/x/work/pi", "--session", "0193-ended"]),
            words(&["./pi", "--session", "0193-ended"]),
            words(&["/nix/store/0000-not-pi/bin/pi", "--session", "0193-ended"]),
            words(&[
                "/run/current-system/sw/bin/../../../../tmp/pi",
                "--session",
                "0193-ended",
            ]),
        ] {
            assert_eq!(brings_back(&new, &sessions), None, "{new:?}");
        }
        // A short id still names its own session, to be judged parked or
        // coming back, but begins another, which pi may open instead.
        let short = words(&["pi", "--session", "0193"]);
        assert_eq!(
            brings_back(&short, &sessions).map(|session| session.id.as_str()),
            Some("0193")
        );
        let named = |id: &str| {
            sessions
                .iter()
                .find(|session| session.id == id)
                .expect("a session")
        };
        assert!(
            begins_another(named("0193"), &sessions),
            "0193 begins 0193-busy"
        );
        assert!(
            !begins_another(named("0193-ended"), &sessions),
            "a whole id begins none"
        );
        let mut elsewhere = sessions.to_vec();
        elsewhere.retain(|session| !session.id.starts_with("0193-"));
        let mut far = session("0193-far", "busy");
        far.machine = "tern".to_owned();
        elsewhere.push(far);
        assert!(
            !begins_another(named("0193"), &elsewhere),
            "nor one another machine's session begins, which pi here never opens"
        );
    }

    #[test]
    fn a_session_brought_back_twice_at_once_counts_the_second_and_its_room_says_so() {
        let (_dir, starts) = book();
        for _ in 0..CELL_AN_HOUR {
            started(&starts, agent("OSPREY", NOW), "h");
        }
        // The first still going, as a burst of the same one is.
        let first = starts
            .admit(resuming("OSPREY", "s-0", NOW + 1))
            .expect("the first is free");
        assert_eq!(
            starts.room(&resuming("OSPREY", "s-0", NOW + 2)),
            Some(NOW + HOUR),
            "the second waits for a counted start's room"
        );
        starts
            .admit(resuming("OSPREY", "s-0", NOW + 2))
            .expect_err("the second counts");
        assert_eq!(
            starts.room(&resuming("OSPREY", "s-1", NOW + 2)),
            None,
            "another session is still free"
        );
        starts.keep(first, Ok(("kestrel".to_owned(), "h".to_owned())), 0);
        starts
            .admit(resuming("OSPREY", "s-0", NOW + 3))
            .expect_err("and counts once the first has started");
        let person = Kept {
            resumes: Some("s-2".to_owned()),
            ..asked(By::Person, None, NOW + 3)
        };
        started(&starts, person, "h");
        started(&starts, resuming("OSPREY", "s-2", NOW + 4), "h");
    }

    #[test]
    fn a_start_past_the_limits_says_when_there_is_room_and_not_to_ask_the_person() {
        let (_dir, starts) = book();
        // Ten seconds apart, so a cell's hour of them is started
        // within the half hour before the late one asks.
        for one in 0..CELL_AN_HOUR {
            let at = NOW + 10_000 * i64::try_from(one).expect("few");
            started(&starts, agent("OSPREY", at), "h");
        }
        let late = agent("OSPREY", NOW + 30 * 60_000);
        assert_eq!(
            starts.room(&late),
            Some(NOW + HOUR),
            "once the oldest is an hour old"
        );
        let refused = starts.admit(late).expect_err("past its number");
        assert!(refused.contains("room again in 30 minutes"), "{refused}");
        assert!(
            refused.ends_with("tell your orchestrator, as a finding"),
            "{refused}"
        );
        assert_eq!(
            starts.room(&agent("SKIFFS", NOW)),
            None,
            "another cell has room"
        );
        starts.stop().expect("stopped");
        assert_eq!(
            starts.room(&agent("SKIFFS", NOW)),
            None,
            "the stop names no time"
        );
    }

    fn agent(cell: &str, at: i64) -> Kept {
        asked(By::Agent(Kind::Fence), Some(cell), at)
    }

    // ISXEG8 (3305003f): a node asks another to end a start for its
    // starter only where its own book says that cell started it as an
    // agent, so a start booked as the person's names no starter, whatever
    // its line says of who asked, even where an agent's start was held
    // under its id before it.
    #[test]
    fn a_persons_start_names_no_starter_whatever_its_line_says() {
        let (dir, starts) = book();
        started(&starts, asked(By::Person, Some("OSPREY"), NOW), "h-1");
        started(&starts, agent("OSPREY", NOW), "h-2");
        started(&starts, agent("OSPREY", NOW), "h-3");
        started(&starts, asked(By::Person, Some("OSPREY"), NOW), "h-3");
        let again = Starts::at(dir.path().join("starts.jsonl"));
        for read in [&starts, &again] {
            let starters = read.starters();
            assert_eq!(starters.of("kestrel", "h-1"), None, "the person's");
            assert_eq!(starters.of("kestrel", "h-2"), Some("OSPREY"));
            assert_eq!(
                starters.of("kestrel", "h-3"),
                None,
                "the person's start, the newest held as h-3"
            );
        }
    }

    // KP0L6A (d3280238, 9 Dec 2026): a seat a carry took to a room
    // named no starter, or the cell that asked the carry, so the cell
    // that started it could end it no more. A carry moves a session and
    // starts none, so the book names of its arrival the cell that
    // started the session where it left.
    #[test]
    fn a_carrys_arrival_names_the_starter_its_session_left_with() {
        let (dir, _) = book();
        let line = |by: By, cell: Option<&str>, held: &str, left: Option<&str>| {
            let mut line = serde_json::to_value(asked(by, cell, NOW)).expect("a line");
            line["machine"] = serde_json::json!("tern");
            line["held"] = serde_json::json!(held);
            line["quest"] = serde_json::json!(cell.map(|_| "QEST-20261112-HARBOR"));
            if let Some(left) = left {
                line["left_started_by"] = serde_json::json!(left);
            }
            format!("{line}\n")
        };
        let agent = By::Agent(Kind::Fence);
        // One that says its session left with no starter, as the node's
        // own resume of a session whose failed carry kept none does.
        let unstarted = |held: &str, left: Option<&str>| {
            let said = line(agent, Some("HARBOR"), held, left);
            let mut kept: serde_json::Value = serde_json::from_str(&said).expect("a line");
            kept["left_with_no_starter"] = serde_json::json!("s-harbour");
            format!("{kept}\n")
        };
        let lines = [
            line(By::Person, None, "h-1", Some("OSPREY")),
            line(By::Person, None, "h-2", None),
            line(agent, Some("HARBOR"), "h-3", Some("OSPREY")),
            line(agent, Some("HARBOR"), "h-4", None),
            line(agent, Some("HARBOR"), "h-5", Some("HARBOR")),
            unstarted("h-6", None),
            line(agent, Some("HARBOR"), "h-7", None),
            unstarted("h-7", None),
            unstarted("h-8", Some("OSPREY")),
        ];
        assert!(
            !lines[3].contains("left_with_no_starter"),
            "a line says that word only where it is so"
        );
        let file = dir.path().join("carried.jsonl");
        std::fs::write(&file, lines.concat()).expect("a book");
        let book = Starts::at(file);
        let starters = book.starters();
        assert_eq!(
            ["h-1", "h-2", "h-3", "h-4", "h-5"].map(|held| starters.of("tern", held)),
            [
                Some("OSPREY"),
                None,
                Some("OSPREY"),
                Some("HARBOR"),
                Some("HARBOR")
            ],
            "a carry's arrival names who started its session where it left, in place of \
             the cell that asked it; the person's other starts name none, and an \
             agent's its asker"
        );
        assert_eq!(
            ["h-6", "h-7", "h-8"].map(|held| starters.of("tern", held)),
            [None, None, None],
            "one that says its session left with no starter names none, whatever an \
             older line named for its hold or it says of a starter beside"
        );
        let named = book.named();
        let quest = |held| {
            named
                .of("tern", held)
                .and_then(|naming| naming.quest.as_deref())
        };
        let harbours = Some("QEST-20261112-HARBOR");
        assert_eq!(
            ["h-3", "h-4", "h-5", "h-6"].map(quest),
            [None, harbours, harbours, None],
            "the quest its line keeps is the asking cell's, so it is named the starter's \
             only where that cell is"
        );
        let asker = |held| {
            named
                .of("tern", held)
                .is_some_and(|naming| naming.asked_by.is_some())
        };
        assert_eq!(
            ["h-4", "h-6"].map(asker),
            [true, false],
            "and nobody is named as asking for the cell of one that left with no starter"
        );
    }

    fn book() -> (tempfile::TempDir, Starts) {
        let dir = tempfile::tempdir().expect("a folder");
        let starts = Starts::at(dir.path().join("starts.jsonl"));
        (dir, starts)
    }

    /// How a refusal names OSPREY once it has started its whole hour.
    fn osprey_full() -> String {
        format!("OSPREY started {CELL_AN_HOUR}")
    }

    fn started(starts: &Starts, asked: Kept, held: &str) {
        let admitted = starts.admit(asked).expect("it may start");
        starts.keep(admitted, Ok(("kestrel".to_owned(), held.to_owned())), 0);
    }

    fn named(cell: &str, at: i64, once: &str) -> Kept {
        Kept {
            once: Some(once.to_owned()),
            ..agent(cell, at)
        }
    }

    // One asked again of the machine that answered nothing to it counted
    // as the first, so a cell at its number may still ask it there; the
    // person's stop still holds it.
    #[test]
    fn a_start_asked_again_where_it_went_counts_nothing_but_still_heeds_a_stop() {
        let (dir, starts) = book();
        for one in 0..CELL_AN_HOUR {
            let failed = starts
                .admit(agent("OSPREY", NOW + i64::try_from(one).expect("few")))
                .expect("within");
            starts.keep(
                failed,
                Err("kestrel didn't answer within 30s".to_owned()),
                0,
            );
        }
        let again = Kept {
            again: true,
            ..named("OSPREY", NOW + 100, "01J")
        };
        let admitted = starts.admit(again.clone()).expect("it counted already");
        starts.keep(admitted, Ok(("kestrel".to_owned(), "h-1".to_owned())), 2);
        let book = std::fs::read_to_string(dir.path().join("starts.jsonl")).expect("kept");
        let line = book.lines().last().expect("its line");
        assert!(line.contains(r#""again":true"#), "{line}");
        assert!(
            line.contains(r#""joined":2"#),
            "the joins its lead counted: {line}"
        );
        starts.stop().expect("stopped");
        starts
            .admit(again)
            .expect_err("the person's stop holds it too");
    }

    // After the node starts again, a start under a name within the hour
    // is found in the book read back, by its asker's name alone.
    #[test]
    fn a_start_under_a_name_is_found_again_in_the_book_read_back_for_an_hour() {
        let (dir, starts) = book();
        started(&starts, named("OSPREY", NOW, "01J"), "h-1");
        let failed = starts.admit(named("OSPREY", NOW, "01K")).expect("within");
        starts.keep(failed, Err("it didn't start".to_owned()), 0);
        drop(starts);
        let again = Starts::at(dir.path().join("starts.jsonl"));
        let by = By::Agent(Kind::Fence);
        assert_eq!(
            again.landed(by, Some("OSPREY"), "01J", NOW + 1),
            Some(("kestrel".to_owned(), "h-1".to_owned()))
        );
        assert_eq!(
            again.landed(By::Agent(Kind::Strict), Some("OSPREY"), "01J", NOW + 1),
            Some(("kestrel".to_owned(), "h-1".to_owned())),
            "an ask again whose fence came out otherwise is the same asker's"
        );
        assert_eq!(again.landed(by, Some("OSPREY"), "01K", NOW + 1), None);
        assert_eq!(again.landed(by, Some("KESTRL"), "01J", NOW + 1), None);
        assert_eq!(again.landed(By::Person, None, "01J", NOW + 1), None);
        assert_eq!(
            again.landed(by, Some("OSPREY"), "01J", NOW + HOUR + 1),
            None
        );
    }

    // A newer node may declare a fence this build doesn't know: the line
    // still reads, so its start still counts toward the hour's limits.
    #[test]
    fn a_declared_fence_this_build_cant_read_costs_its_line_only_that() {
        let mut line = serde_json::to_value(named("OSPREY", NOW, "01J")).expect("a line");
        line["declared"] = serde_json::json!({"kind": "sealed", "from": "spawn"});
        let kept: Kept = serde_json::from_value(line).expect("the line still reads");
        assert_eq!(kept.declared, None);
        assert_eq!(kept.started_by.as_deref(), Some("OSPREY"));
    }

    #[test]
    fn a_cell_starts_at_most_its_number_an_hour_and_again_once_the_hour_has_passed() {
        let (_dir, starts) = book();
        for one in 0..CELL_AN_HOUR {
            started(
                &starts,
                agent("OSPREY", NOW + i64::try_from(one).expect("few")),
                "h",
            );
        }
        let refused = starts
            .admit(agent("OSPREY", NOW + 100))
            .expect_err("past its number");
        assert!(refused.contains(&osprey_full()), "{refused}");
        started(&starts, agent("SKIFFS", NOW + 100), "h");
        started(&starts, agent("OSPREY", NOW + HOUR + 10), "h");
    }

    #[test]
    fn agents_together_start_at_most_the_nodes_number_an_hour() {
        let (_dir, starts) = book();
        for one in 0..NODE_AN_HOUR {
            let cell = format!("CELL{:02}", one / CELL_AN_HOUR);
            started(&starts, agent(&cell, NOW), "h");
        }
        let refused = starts
            .admit(agent("TERNSS", NOW))
            .expect_err("past the node's");
        assert!(refused.contains("through this node"), "{refused}");
        started(&starts, asked(By::Person, None, NOW), "h");
    }

    // The rooms' finding, 7 December 2026: home's node refused the
    // starts of the cell seating its queue of work at a cell's
    // thirty-two an hour, a hundred and thirty-five asks standing,
    // four hours of seating by one hand. A cell that seats a queue
    // starts a hundred and fifty in an hour, and the node four such
    // waves, each still held to a number.
    #[test]
    fn a_cell_seating_a_queue_starts_a_hundred_and_fifty_an_hour_and_the_node_four_such() {
        let (_dir, starts) = book();
        for cell in ["OSPREY", "SKIFFS", "TERNSS", "HERONS"] {
            for one in 0..150 {
                started(&starts, agent(cell, NOW + one), "h");
            }
        }
        for _ in 150..CELL_AN_HOUR {
            started(&starts, agent("OSPREY", NOW + 150), "h");
        }
        let refused = starts
            .admit(agent("OSPREY", NOW + 200))
            .expect_err("past its number");
        assert!(refused.contains(&osprey_full()), "{refused}");
        // The four waves and the first cell's rest are started; what
        // the node has left goes to a fifth cell, and a sixth is
        // refused for the node's number.
        for _ in 450 + CELL_AN_HOUR..NODE_AN_HOUR {
            started(&starts, agent("WRENSS", NOW + 150), "h");
        }
        let refused = starts
            .admit(agent("GULLSS", NOW + 200))
            .expect_err("past the node's");
        assert!(refused.contains("through this node"), "{refused}");
    }

    #[test]
    fn a_start_still_going_counts_and_one_refused_or_the_persons_never_does() {
        let (_dir, starts) = book();
        let going: Vec<Admitted> = (0..CELL_AN_HOUR)
            .map(|_| starts.admit(agent("OSPREY", NOW)).expect("within"))
            .collect();
        starts
            .admit(agent("OSPREY", NOW))
            .expect_err("those going count");
        for one in going {
            starts.keep(one, Err("it didn't start".to_owned()), 0);
        }
        starts
            .admit(agent("OSPREY", NOW))
            .expect_err("those that failed count");
        for _ in 0..NODE_AN_HOUR {
            started(&starts, asked(By::Person, None, NOW), "h");
        }
        started(&starts, agent("SKIFFS", NOW), "h");
    }

    #[test]
    fn a_start_refused_once_admitted_but_begun_nowhere_counts_for_nothing() {
        let (dir, starts) = book();
        for _ in 0..=CELL_AN_HOUR {
            let admitted = starts.admit(agent("OSPREY", NOW)).expect("within");
            starts.keep_unbegun(admitted, "osprey doesn't take it now: it's over", 0);
        }
        started(&starts, agent("OSPREY", NOW), "h");
        let book = std::fs::read_to_string(dir.path().join("starts.jsonl")).expect("kept");
        assert!(
            book.contains(r#""refused":"osprey doesn't take it now""#),
            "{book}"
        );
        assert!(!book.contains("it's over"), "kept cut: {book}");
    }

    #[test]
    fn a_start_dated_ahead_counts_for_an_hour_ahead_and_no_further() {
        let (_dir, starts) = book();
        for _ in 0..CELL_AN_HOUR {
            started(&starts, agent("OSPREY", NOW + HOUR), "h");
            started(&starts, agent("SKIFFS", NOW + HOUR + 1), "h");
        }
        starts
            .admit(agent("OSPREY", NOW))
            .expect_err("a clock stepped back hands no cell a fresh hour");
        // SKIFFS's, dated past an hour ahead, block no hour.

        started(&starts, agent("SKIFFS", NOW), "h");
    }

    #[test]
    fn the_persons_stop_refuses_every_agents_start_till_they_resume() {
        let (_dir, starts) = book();
        starts.stop().expect("stopped");
        let refused = starts.admit(agent("OSPREY", NOW)).expect_err("stopped");
        assert!(refused.contains("mycelium starts resume"), "{refused}");
        started(&starts, asked(By::Person, None, NOW), "h");
        starts.resume().expect("resumed");
        starts.resume().expect("resuming twice is no harm");
        started(&starts, agent("OSPREY", NOW), "h");
    }

    #[test]
    fn the_book_is_written_whole_only_once_it_has_doubled() {
        let (dir, starts) = book();
        let file = dir.path().join("starts.jsonl");
        started(&starts, agent("OSPREY", NOW), "h-1");
        let mut written = std::fs::read(&file).expect("the book");
        written.extend(b"left over\n");
        std::fs::write(&file, written).expect("a line a rewrite drops");
        {
            let mut book = starts.lock();
            book.written = WRITTEN_MOST + 1;
            book.whole = WRITTEN_MOST;
        }
        started(&starts, agent("OSPREY", NOW), "h-2");
        let read = || std::fs::read_to_string(&file).expect("the book");
        assert!(read().contains("left over"), "past 8 MiB, not yet doubled");
        starts.lock().written = 2 * WRITTEN_MOST + 1;
        started(&starts, agent("OSPREY", NOW), "h-3");
        assert!(!read().contains("left over"), "doubled, so written whole");
        let book = starts.lock();
        assert_eq!(
            book.whole, book.written,
            "the next bound reads from this one"
        );
        drop(book);
        assert_eq!(read().lines().count(), 3, "{}", read());
    }

    #[test]
    fn every_start_is_written_down_and_read_back_past_a_line_it_cant_read() {
        let (dir, starts) = book();
        started(&starts, agent("OSPREY", NOW), "h-1");
        starts.stop().expect("stopped");
        starts.admit(agent("OSPREY", NOW)).expect_err("stopped");
        let file = dir.path().join("starts.jsonl");
        // A line that isn't UTF-8 first, then one that isn't a start:
        // each is passed over alone.
        let mut written = b"\xff\xfe\n".to_vec();
        written.extend(std::fs::read(&file).expect("the book"));
        written.extend(b"not a start\n");
        std::fs::write(&file, written).expect("lines it can't read");
        let again = Starts::at(file);
        let kept = again.newest(10);
        assert_eq!(kept.len(), 2, "{kept:?}");
        assert_eq!(kept[0].held.as_deref(), Some("h-1"));
        assert!(kept[1].refused.is_some(), "{kept:?}");
        let starters = again.starters();
        assert_eq!(starters.of("kestrel", "h-1"), Some("OSPREY"));
        assert_eq!(starters.of("osprey", "h-1"), None, "another machine's");
        assert!(again.stopped(), "the stop outlives the node");
    }

    #[test]
    fn asks_refused_without_end_count_for_nothing_and_push_no_counted_start_out() {
        let (dir, starts) = book();
        starts.stop().expect("stopped");
        for _ in 0..CELL_AN_HOUR {
            starts.admit(agent("OSPREY", NOW)).expect_err("stopped");
        }
        starts.resume().expect("resumed");
        for _ in 0..CELL_AN_HOUR {
            started(&starts, agent("OSPREY", NOW), "h");
        }
        for _ in 0..=KEPT_MOST {
            starts
                .admit(agent("OSPREY", NOW + 1))
                .expect_err("past its number");
        }
        starts
            .admit(agent("OSPREY", NOW + 2))
            .expect_err("its counted starts are all still held");
        let again = Starts::at(dir.path().join("starts.jsonl"));
        again
            .admit(agent("OSPREY", NOW + 3))
            .expect_err("and read back so after a restart");
        started(&again, agent("SKIFFS", NOW + 3), "h");
    }

    // The node ends a hold no presence shows where its book says it
    // started it, so the book must say so after the node starts again,
    // the newest start under the id winning.
    #[test]
    fn the_book_says_where_a_hold_landed_after_it_is_read_again() {
        let (dir, starts) = book();
        let person = || asked(By::Person, None, NOW);
        let admitted = starts.admit(person()).expect("the person may start");
        starts.keep(admitted, Ok(("osprey".to_owned(), "h-1".to_owned())), 0);
        let admitted = starts.admit(person()).expect("the person may start");
        starts.keep(admitted, Err("it didn't start".to_owned()), 0);
        started(&starts, agent("OSPREY", NOW), "h-2");
        let admitted = starts.admit(person()).expect("the person may start");
        starts.keep(admitted, Ok(("tern".to_owned(), "h-1".to_owned())), 0);
        let again = Starts::at(dir.path().join("starts.jsonl"));
        for read in [&starts, &again] {
            assert_eq!(read.landed_on("h-1").as_deref(), Some("tern"), "the newest");
            assert_eq!(read.landed_on("h-2").as_deref(), Some("kestrel"));
            assert_eq!(read.landed_on("h-3"), None, "no start landed as it");
        }
    }

    // A starter's end from afar is taken only for a start the book let go
    // ahead as relayed from the asking machine, and landed here, the
    // newest under its id winning, after a start again too: the person's
    // too, booked so where a link's key proved the machine relaying it
    // (ISXEG8, 3305003f), since that machine alone may end it.
    #[test]
    fn the_book_names_the_machine_that_relayed_a_start_here() {
        let (dir, starts) = book();
        let relayed = |by, from: &str| Kept {
            relayed_from: Some(from.to_owned()),
            title: None,
            owner: None,
            quest: None,
            ..asked(by, Some("OSPREY"), NOW)
        };
        let fenced = By::Agent(Kind::Fence);
        started(&starts, relayed(fenced, "wren"), "h-1");
        started(&starts, relayed(By::Person, "wren"), "h-2");
        started(&starts, agent("OSPREY", NOW), "h-3");
        started(&starts, relayed(fenced, "wren"), "h-4");
        started(&starts, agent("OSPREY", NOW), "h-4");
        let admitted = starts.admit(relayed(fenced, "wren")).expect("it may start");
        starts.keep(admitted, Err("it didn't start".to_owned()), 0);
        let again = Starts::at(dir.path().join("starts.jsonl"));
        for read in [&starts, &again] {
            assert_eq!(read.relayed_from("h-1", "kestrel").as_deref(), Some("wren"));
            assert_eq!(
                read.relayed_from("h-1", "tern"),
                None,
                "it landed elsewhere"
            );
            assert_eq!(
                read.relayed_from("h-2", "kestrel").as_deref(),
                Some("wren"),
                "the person's"
            );
            assert_eq!(read.relayed_from("h-3", "kestrel"), None, "asked here");
            assert_eq!(read.relayed_from("h-4", "kestrel"), None, "the newest");
            assert_eq!(read.relayed_from("h-5", "kestrel"), None, "none landed");
        }
    }

    #[test]
    fn a_book_grown_past_its_most_is_written_again_from_what_it_holds() {
        let (dir, starts) = book();
        started(&starts, agent("OSPREY", NOW), "h-1");
        starts.lock().written = WRITTEN_MOST;
        started(&starts, agent("OSPREY", NOW), "h-2");
        let file = dir.path().join("starts.jsonl");
        let written = std::fs::read_to_string(&file).expect("the book");
        assert_eq!(written.lines().count(), 2, "{written}");
        assert_eq!(
            starts.lock().written,
            written.len() as u64,
            "it counts from the file written again"
        );
        assert_eq!(
            Starts::at(file).starters().of("kestrel", "h-2"),
            Some("OSPREY")
        );
    }

    #[test]
    fn a_stop_that_cant_be_looked_at_holds_agents_back() {
        let dir = tempfile::tempdir().expect("a folder");
        let not_a_folder = dir.path().join("state");
        std::fs::write(&not_a_folder, "").expect("a file");
        let starts = Starts::at(not_a_folder.join("starts.jsonl"));
        assert!(starts.stopped(), "a stop that can't be told is a stop");
        let refused = starts.admit(agent("OSPREY", NOW)).expect_err("held back");
        assert!(
            refused.starts_with("agents' starts are held, since whether"),
            "it says the stop can't be told, not that the person stopped: {refused}"
        );
    }

    #[test]
    fn what_an_agent_names_is_kept_within_a_bound() {
        let (_dir, starts) = book();
        let mut asked = agent("OSPREY", NOW);
        asked.folder = Some(PathBuf::from("f".repeat(FOLDER_MOST + 1)));
        asked.program = Some("p".repeat(PROGRAM_MOST + 1));
        started(&starts, asked, "h-1");
        let kept = starts.newest(1);
        assert_eq!(
            kept[0].folder, None,
            "a folder past the bound is kept as none"
        );
        assert_eq!(
            kept[0].program.as_deref().map(str::len),
            Some(PROGRAM_MOST),
            "a program is cut at the bound"
        );
        let mut asked = agent("OSPREY", NOW + 1);
        asked.folder = Some(PathBuf::from("f".repeat(FOLDER_MOST + 1)));
        asked.program = Some("p".repeat(PROGRAM_MOST + 1));
        assert_eq!(
            starts.refuse(asked, "it is parked".to_owned()),
            "it is parked"
        );
        let kept = starts.newest(1);
        assert_eq!(kept[0].refused.as_deref(), Some("it is parked"));
        assert_eq!(kept[0].folder, None, "one refused outside the book too");
        assert_eq!(
            kept[0].program.as_deref().map(str::len),
            Some(PROGRAM_MOST),
            "and its program is cut"
        );
    }

    // Who asked for a cell is the asker's word, kept on its start's line
    // as said, so the book says it for as long as it holds the line and
    // after it is read again; the cell the node found asking stands
    // beside it, apart.
    #[test]
    fn a_line_keeps_who_its_start_said_asked_for_the_cell() {
        let (dir, starts) = book();
        let saying = |maker: serde_json::Value| {
            let said = serde_json::json!({"work": {}, "command": ["pi"], "made_by": maker});
            let start = serde_json::from_value(said).expect("a start naming who asked");
            Kept {
                started_by: Some("OSPREY".to_owned()),
                ..Kept::asked(NOW, By::Agent(Kind::Fence), &start)
            }
        };
        started(
            &starts,
            saying(serde_json::json!({"cell": "TERN01"})),
            "h-1",
        );
        started(&starts, saying(serde_json::json!("person")), "h-2");
        started(&starts, agent("OSPREY", NOW), "h-3");
        let again = Starts::at(dir.path().join("starts.jsonl"));
        for read in [&starts, &again] {
            let lines = serde_json::to_value(read.newest(3)).expect("its lines");
            let makers: Vec<_> = lines
                .as_array()
                .expect("three lines")
                .iter()
                .map(|line| {
                    (
                        line["held"].clone(),
                        line["started_by"].clone(),
                        line.get("made_by").cloned(),
                    )
                })
                .collect();
            assert_eq!(
                makers,
                [
                    (
                        serde_json::json!("h-1"),
                        serde_json::json!("OSPREY"),
                        Some(serde_json::json!({"cell": "TERN01"}))
                    ),
                    (
                        serde_json::json!("h-2"),
                        serde_json::json!("OSPREY"),
                        Some(serde_json::json!("person"))
                    ),
                    (serde_json::json!("h-3"), serde_json::json!("OSPREY"), None),
                ],
                "each line says who asked as its start said, beside the hand"
            );
        }
    }

    // A line whose maker this build can't read, as a later build may
    // write one, or one whose cell could be no address, as another
    // hand may write one, costs the line that word alone: the line is
    // kept, and so is the next line's maker.
    #[test]
    fn a_line_whose_maker_cant_be_read_is_kept_without_one() {
        let (dir, starts) = book();
        started(&starts, agent("OSPREY", NOW), "h-1");
        let mut line = serde_json::to_value(&starts.newest(1)[0]).expect("a line");
        let mut book = std::fs::OpenOptions::new()
            .append(true)
            .open(dir.path().join("starts.jsonl"))
            .expect("the book");
        for (held, maker) in [
            ("h-2", serde_json::json!({"receptor": "SKIFF1"})),
            ("h-3", serde_json::json!({"cell": "TERN 01"})),
            ("h-4", serde_json::json!({"cell": "TERN01"})),
        ] {
            line["held"] = serde_json::json!(held);
            line["made_by"] = maker;
            writeln!(book, "{line}").expect("a line written");
        }
        let later = Starts::at(dir.path().join("starts.jsonl"));
        let lines = serde_json::to_value(later.newest(3)).expect("its lines");
        let makers: Vec<_> = lines
            .as_array()
            .expect("three lines")
            .iter()
            .map(|line| (line["held"].clone(), line.get("made_by").cloned()))
            .collect();
        assert_eq!(
            makers,
            [
                (serde_json::json!("h-2"), None),
                (serde_json::json!("h-3"), None),
                (
                    serde_json::json!("h-4"),
                    Some(serde_json::json!({"cell": "TERN01"}))
                ),
            ],
            "each line is kept, a maker unread or unfit left out of its own alone"
        );
    }

    // What the book names of each session says who asked for its cell,
    // by the newest line of its hold, as it says its title and owner.
    #[test]
    fn the_book_names_who_asked_for_each_session_it_started() {
        let (_dir, starts) = book();
        let saying = |maker: serde_json::Value| {
            let said = serde_json::json!({"work": {}, "command": ["pi"], "made_by": maker});
            let start = serde_json::from_value(said).expect("a start naming who asked");
            Kept::asked(NOW, By::Agent(Kind::Fence), &start)
        };
        started(
            &starts,
            saying(serde_json::json!({"cell": "TERN01"})),
            "h-1",
        );
        started(&starts, saying(serde_json::json!("person")), "h-2");
        started(&starts, agent("OSPREY", NOW), "h-3");
        // A hold started again is named by its newest line.
        started(
            &starts,
            saying(serde_json::json!({"cell": "SKIFF1"})),
            "h-4",
        );
        started(&starts, saying(serde_json::json!("person")), "h-4");
        started(&starts, saying(serde_json::json!("person")), "h-5");
        started(&starts, agent("OSPREY", NOW), "h-5");
        let named = starts.named();
        let maker = |held: &str| {
            named
                .of("kestrel", held)
                .and_then(|one| one.made_by.clone())
        };
        assert_eq!(
            (maker("h-1"), maker("h-2"), maker("h-3")),
            (
                Some(crate::wire::Maker::Cell("TERN01".to_owned())),
                Some(crate::wire::Maker::Person),
                None
            ),
            "each session's naming says who its start said asked for it"
        );
        assert_eq!(
            (maker("h-4"), maker("h-5")),
            (Some(crate::wire::Maker::Person), None),
            "by the newest line of its hold, one that names none too"
        );
    }

    // A maker is the asker's word, so one that could be no cell's address
    // is kept as none, as an owner is, and grows no line. A start read
    // off a socket has lost such a one already, so each is put here as
    // the node itself would make it, which nothing else guards.
    #[test]
    fn a_maker_is_kept_only_where_it_could_be_a_cells_address() {
        let (_dir, starts) = book();
        let naming = |maker: &str| {
            let said = serde_json::json!({"work": {}, "command": ["pi"]});
            let mut start: crate::wire::Start = serde_json::from_value(said).expect("a start");
            start.made_by = Some(crate::wire::Maker::Cell(maker.to_owned()));
            Kept::asked(NOW, By::Person, &start)
        };
        let newest = || {
            let line = serde_json::to_value(&starts.newest(1)[0]).expect("its line");
            (line["refused"].is_string(), line.get("made_by").cloned())
        };
        let kept = |maker: &str| {
            started(&starts, naming(maker), "h-1");
            newest()
        };
        let refused = |maker: &str| {
            starts.refuse(naming(maker), "it is parked".to_owned());
            newest()
        };
        let longest = "T".repeat(forage::ADDRESS_MOST);
        let whole = Some(serde_json::json!({"cell": longest}));
        assert_eq!(
            (kept(&longest), refused(&longest)),
            ((false, whole.clone()), (true, whole)),
            "an address of the most letters is kept whole, started or refused"
        );
        for unfit in ["", "TERN 01", &format!("{longest}T")] {
            assert_eq!(
                (kept(unfit), refused(unfit)),
                ((false, None), (true, None)),
                "{unfit:?} is no address"
            );
        }
    }

    #[test]
    fn a_line_keeps_the_program_alone_and_never_its_arguments() {
        let line = serde_json::to_value(agent("OSPREY", NOW)).expect("a line");
        assert_eq!(
            line,
            serde_json::json!({
                "at": NOW,
                "by": {"Agent": "fence"},
                "started_by": "OSPREY",
                "program": "pi",
            })
        );
    }

    /// A start an agent of no cell asked, as the book's line keeps
    /// one: relayed from `from` where it names one, and saying, where
    /// `proven`, that a link's key proved that relay to the node that
    /// wrote the line.
    fn relayed(from: Option<&str>, proven: bool, at: i64) -> Kept {
        let mut line =
            serde_json::to_value(asked(By::Agent(Kind::Fence), None, at)).expect("a line");
        if let Some(from) = from {
            line["relayed_from"] = serde_json::json!(from);
        }
        if proven {
            line["relay_proven"] = serde_json::json!(true);
        }
        serde_json::from_value(line).expect("a start")
    }

    /// `count` starts kept in `starts`, each as `one` makes it from
    /// its number and when it was asked.
    fn kept_each(starts: &Starts, count: usize, one: impl Fn(usize, i64) -> Kept) {
        for number in 0..count {
            let at = NOW + i64::try_from(number).expect("few");
            started(starts, one(number, at), "h");
        }
    }

    // Our read of 7 December 2026 for the third word: every start a
    // room's node relayed for an agent no cell is charged for shared
    // one cell's number with every other room's and with each agent
    // here no session claims, so one busy room spent the hour of all
    // the rest. A relay a link's key proved counts beside those of
    // its own machine alone.
    #[test]
    fn a_relay_a_key_proved_counts_beside_its_own_machines_alone() {
        let (_dir, starts) = book();
        kept_each(&starts, CELL_AN_HOUR, |_, at| {
            relayed(Some("wren"), true, at)
        });
        let why = starts
            .admit(relayed(Some("wren"), true, NOW + 500))
            .expect_err("wren's hour is spent");
        assert!(
            why.contains(&format!(
                "agents of no known cell relayed from wren started {CELL_AN_HOUR} sessions"
            )),
            "naming the machine whose relays they were: {why}"
        );
        started(&starts, relayed(Some("tern"), true, NOW + 500), "h");
        started(&starts, relayed(None, false, NOW + 500), "h");
        started(&starts, relayed(Some("wren"), false, NOW + 500), "h");
    }

    // The node's own number is the bound on what agents spend through
    // it, and a count for each machine moves none of it: the relays'
    // whole number and one cell's fill it.
    #[test]
    fn relays_counted_by_machine_count_toward_the_nodes_number() {
        let (_dir, starts) = book();
        let machines = ["wren", "tern", "heron"];
        assert_eq!(machines.len() * CELL_AN_HOUR, RELAYED_AN_HOUR);
        assert_eq!(RELAYED_AN_HOUR + CELL_AN_HOUR, NODE_AN_HOUR);
        kept_each(&starts, RELAYED_AN_HOUR, |number, at| {
            relayed(Some(machines[number % machines.len()]), true, at)
        });
        kept_each(&starts, CELL_AN_HOUR, |_, at| agent("OSPREY", at));
        let why = starts
            .admit(agent("KESTREL", NOW + 900))
            .expect_err("the node's hour is spent");
        assert!(
            why.contains(&format!(
                "agents started {NODE_AN_HOUR} sessions through this node"
            )),
            "another cell's start is held by the node's number: {why}"
        );
    }

    // HBZALA, 8 December 2026: where the asker is no link's end an
    // agent chose the machine its relay names, so a name alone buys no
    // hour, nor does a line that says a key proved a relay from no
    // machine, as one laid by hand might.
    #[test]
    fn a_machine_named_buys_no_hour_where_no_key_proved_the_relay() {
        let (_dir, starts) = book();
        kept_each(&starts, CELL_AN_HOUR, |number, at| {
            relayed(Some(&format!("kite{number}")), false, at)
        });
        for (from, proven) in [(Some("gull"), false), (None, true), (None, false)] {
            let why = starts
                .admit(relayed(from, proven, NOW + 500))
                .expect_err("the shared hour is spent");
            assert!(
                why.contains(&format!(
                    "agents of no known cell started {CELL_AN_HOUR} sessions"
                )),
                "{from:?}, proven {proven}, counts with the rest: {why}"
            );
        }
        let (_dir, starts) = book();
        kept_each(&starts, CELL_AN_HOUR, |_, at| relayed(None, true, at));
        starts
            .admit(relayed(Some("gull"), false, NOW + 500))
            .expect_err("lines that name no machine spent the shared hour");
    }

    // A cell's number is the cell's, whatever machines relayed its
    // starts: were each machine's counted apart, a cell would have
    // its number over again for every room it asked through.
    #[test]
    fn a_cells_number_is_one_whatever_machines_relayed_its_starts() {
        let (_dir, starts) = book();
        let of_cell = |from: &str, at: i64| Kept {
            started_by: Some("OAR001".to_owned()),
            ..relayed(Some(from), true, at)
        };
        let machines = ["wren", "tern"];
        kept_each(&starts, CELL_AN_HOUR, |number, at| {
            of_cell(machines[number % machines.len()], at)
        });
        let why = starts
            .admit(of_cell("gull", NOW + 500))
            .expect_err("the cell's hour is spent");
        assert!(
            why.contains(&format!("OAR001 started {CELL_AN_HOUR} sessions")),
            "a third machine's relay is the same cell's: {why}"
        );
    }

    /// Three machines' whole hours of relays their links' keys
    /// proved, kept in `starts`, and how many that is.
    fn three_rooms_hours(starts: &Starts) -> usize {
        let machines = ["wren", "tern", "heron"];
        let most = machines.len() * CELL_AN_HOUR;
        kept_each(starts, most, |number, at| {
            relayed(Some(machines[number % machines.len()]), true, at)
        });
        most
    }

    // Our council 000130, 8 December 2026: four busy rooms beside a
    // node could spend its whole hour between them, each within its
    // own machine's number, and a cell that lives there was refused
    // for starts none of its machine asked. Every machine's relays
    // together stop a cell's number short of the node's.
    #[test]
    fn relays_together_leave_a_cells_number_for_the_cells_that_live_here() {
        let (_dir, starts) = book();
        let most = three_rooms_hours(&starts);
        let why = starts
            .admit(relayed(Some("gull"), true, NOW + 900))
            .expect_err("the relays' hour is spent");
        assert!(
            why.contains(&format!(
                "agents of no known cell started {most} sessions through this node"
            )),
            "a fourth machine's relay is held by the number they share: {why}"
        );
        // What is left is a cell's whole number.
        kept_each(&starts, CELL_AN_HOUR, |_, at| agent("OSPREY", at + 900));
        let why = starts
            .admit(agent("OSPREY", NOW + 2000))
            .expect_err("its own hour is spent");
        assert!(why.contains(&osprey_full()), "its own, whole: {why}");
    }

    // And that number holds no start a cell is charged for: a cell's
    // start and a cell's relay each go ahead past it.
    #[test]
    fn the_number_they_share_holds_no_start_a_cell_is_charged_for() {
        let (_dir, starts) = book();
        three_rooms_hours(&starts);
        started(&starts, agent("OSPREY", NOW + 900), "h");
        let of_cell = Kept {
            started_by: Some("OAR001".to_owned()),
            ..relayed(Some("gull"), true, NOW + 900)
        };
        started(&starts, of_cell, "h");
    }

    // Our council 000133, 8 December 2026: the number held the relays
    // counted by machine alone, and the agents of no known cell kept
    // a cell's number of their own beside it. So three busy rooms and
    // one asker counted with the rest still filled the node's hour,
    // and a cell that lives there was refused for starts none of its
    // machine asked. Every start no cell is charged for is held by
    // the one number, whichever of them spent it.
    #[test]
    fn starts_no_cell_is_charged_for_share_one_number_that_leaves_a_cells() {
        let (_dir, starts) = book();
        let most = three_rooms_hours(&starts);
        for (from, proven) in [(Some("kite"), false), (None, false), (None, true)] {
            let why = starts
                .admit(relayed(from, proven, NOW + 900))
                .expect_err("the hour they share is spent");
            assert!(
                why.contains(&format!(
                    "agents of no known cell started {most} sessions through this node"
                )),
                "{from:?}, proven {proven}, is held with the relays: {why}"
            );
        }

        // And the other way: what the agents of no known cell spent
        // is no longer there for a room's relays.
        let (_dir, starts) = book();
        kept_each(&starts, CELL_AN_HOUR, |_, at| relayed(None, false, at));
        let machines = ["wren", "tern"];
        kept_each(&starts, machines.len() * CELL_AN_HOUR, |number, at| {
            relayed(Some(machines[number % machines.len()]), true, at)
        });
        let why = starts
            .admit(relayed(Some("heron"), true, NOW + 900))
            .expect_err("the hour they share is spent");
        assert!(
            why.contains(&format!("at most {RELAYED_AN_HOUR} an hour")),
            "a third room's relay is held by what the rest spent: {why}"
        );
        // What is left is a cell's whole number.
        kept_each(&starts, CELL_AN_HOUR, |_, at| agent("OSPREY", at + 900));
        let why = starts
            .admit(agent("OSPREY", NOW + 2000))
            .expect_err("its own hour is spent");
        assert!(why.contains(&osprey_full()), "its own, whole: {why}");
    }

    // The same council: nothing held that the number they share
    // counts no start a cell is charged for, so one that counted
    // every start would have the cells that live here spend the
    // rooms' hour, the fault of 8 December turned about.
    #[test]
    fn starts_cells_are_charged_for_spend_none_of_the_number_the_rest_share() {
        let (_dir, starts) = book();
        let cells = ["OSPREY", "KESTREL", "HERON1", "WREN01"];
        kept_each(&starts, RELAYED_AN_HOUR, |number, at| {
            agent(cells[number % cells.len()], at)
        });
        started(&starts, relayed(Some("gull"), true, NOW + 900), "h");
        started(&starts, relayed(None, false, NOW + 900), "h");
    }

    // The same council: which limit a refusal says where two bind at
    // once was held by no case. It says the one whose room comes
    // last, and of two that come together the narrower: a machine's
    // own number before the one all such starts share, and that one
    // before the node's.
    #[test]
    fn of_two_limits_whose_room_comes_together_the_narrower_is_said() {
        let (_dir, starts) = book();
        three_rooms_hours(&starts);
        let why = starts
            .admit(relayed(Some("wren"), true, NOW + 900))
            .expect_err("wren's hour and the shared one are spent");
        assert!(
            why.contains(&format!(
                "agents of no known cell relayed from wren started {CELL_AN_HOUR} sessions"
            )),
            "its own machine's number is said: {why}"
        );

        kept_each(&starts, CELL_AN_HOUR, |_, at| agent("OSPREY", at));
        let why = starts
            .admit(relayed(Some("gull"), true, NOW + 900))
            .expect_err("the shared hour and the node's are spent");
        assert!(
            why.contains(&format!("at most {RELAYED_AN_HOUR} an hour")),
            "the number such starts share is said, not the node's: {why}"
        );
    }
}
