//! A program to start held, and where, as a client or a node
//! asks it of a node, the title a start may name, and a start as
//! the node that placed it relays it to the machine it starts on.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use super::{ArrivalKept, Asked, Behind, Maker, NoneJoined, Rehearsal, Unattended};
use crate::placement::Work;

/// A program to start held, and where.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Start {
    /// What the machine it starts on must be.
    pub work: Work,
    /// The folder it starts in on that machine: a full path, or a path
    /// within its home, since only that machine knows where its home is.
    /// It starts in its home when this names none. Naming a folder that
    /// machine hasn't, it is refused where `strict`, and where it came
    /// in a fence to a machine that begins it under another account's
    /// home; any other still starts in that machine's home, until the
    /// callers that lean on that name none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub folder: Option<PathBuf>,
    /// Whether a `folder` named that the machine hasn't refuses the start
    /// rather than beginning it at home, as a sprout's must, its folder
    /// being the work's. Left out when not, so an older node still reads
    /// the start, and begins it at home.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub strict: bool,
    /// The program and its arguments, run through the login shell there.
    pub command: Vec<String>,
    /// Whether a machine may be made for it from a provider's offer, which
    /// may cost money, where no machine of the realm takes it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub may_cost: bool,
    /// Whether it brings in a session the person carried: set by the node
    /// first asked, which judged who asked, only for the person's start
    /// of a carry's command, and passed on as it relays it. What an asker
    /// says of it is never taken, so no agent's start is taken for a carry.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub carries: bool,
    /// Whether no terminal ever joined the session it brings in, where
    /// it is a carry's arrival: set by the node first asked, of a
    /// session that leaves its own machine for another, where the
    /// hold that session is seen in there says none ever joined it,
    /// and passed on as it relays it. What an asker says of it is
    /// never taken, and the node it is relayed to keeps it only of a
    /// carry's arrival from the machine that relayed it, asked by the
    /// end of a link whose key proved that machine, where no hold it
    /// kept of that session says otherwise; so kept, the arrival's
    /// holder is told none ever joined, and the session isn't listed
    /// as having lost a terminal it never had. Left out when not, so an older
    /// node still reads the start; one that drops the word starts the
    /// arrival as it did before it, its session listed from its
    /// arrival on, never hidden.
    #[serde(default, skip_serializing_if = "NoneJoined::unsaid")]
    pub none_joined: NoneJoined,
    /// The asker's own name for this one start, which it asks again
    /// under when no answer came: an ask under a name the same asker
    /// already asked joins that start, landing or landed, rather than
    /// starting and counting another. A node that knows no such name
    /// passes over it and starts each ask.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub once: Option<String>,
    /// What its cell is called on the map in place of its window's name,
    /// kept in the book with the start and carried with it as it is
    /// relayed. A node that knows no title passes over it, and its cell
    /// goes by its window's name as before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// The cell that owns the work, by its address, as the asker names it:
    /// kept in the book with the start and carried with it as it is
    /// relayed, so a map says whose work a session does. Its word alone,
    /// so it proves nothing, unlike the starter the node finds itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
    /// The zone its work is in, within the checkout it was asked from,
    /// as `home/someone/harbour`, where a rule moved it out of that
    /// checkout ([`crate::sprout::Sprouted::cut`]): a machine declaring
    /// how to cut a tree ([`crate::declared::Trees`]) cuts one with that
    /// zone and begins it there. A node that knows no zone passes over
    /// it, and begins it where it would have.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zone: Option<PathBuf>,
    /// Who asked for its cell, as the asker says: kept in the book with
    /// the start for as long as the book holds its line, so a map says
    /// which cell made which. The starter the node finds itself is the
    /// hand the start came by, which for a cell started through another
    /// is that other, whoever asked it. This is the asker's word alone,
    /// so it proves nothing and nothing weighs it: it is drawn, never
    /// judged by. One left out names none, an end that knows no maker
    /// passes over it, and one this build can't read, or whose cell
    /// could be no address, is read as none: a start that didn't read
    /// would end the link it came over, for a word nothing rests on.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "Maker::or_none"
    )]
    pub made_by: Option<Maker>,
    /// Who asked it and when, with a hash of its seed's words, as the
    /// node that counted it at its own socket says to the machine it
    /// relays it to ([`Asked`]). Never the asker's word: a node drops
    /// whatever a client or a worker's session hands it here and says
    /// its own, and a node it is relayed to keeps it whole only from the
    /// machine that made it, over a link whose key proved that one, and
    /// of any other proven relay only which session asked. One left out
    /// says nothing, as a node from before it says nothing, and one this
    /// build can't read is read as none, costing the start this word alone.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "Asked::or_none"
    )]
    pub asked: Option<Asked>,
    /// The cell the book of the machine it left names the starter of
    /// the session this start carries in, where it is a carry's
    /// arrival: `{"cell": ADDRESS}`, as the node that carries the
    /// session read its own book of the hold the session left, which
    /// of a session carried to it is the word it kept of the node
    /// before. Never the asker's word: a node drops whatever a client
    /// or a worker's session hands it here and says its own, or none,
    /// and a node it is relayed to keeps it only of a carry's arrival
    /// from the machine that relayed it, asked by the end holding its
    /// claim on that machine over a link whose key proved that one, or
    /// where its own carry of that session there kept the same cell.
    /// One left out says nothing, and anything but a cell that could
    /// be an address is read as none, costing the start this word alone.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "Maker::a_cell_or_none"
    )]
    pub starter: Option<Maker>,
    /// Whether the node relaying it kept a carry it is the arrival of, held as `starter` is.
    #[serde(default, skip_serializing_if = "ArrivalKept::unsaid")]
    pub arrival_kept: ArrivalKept,
    /// Asked of the node that keeps the session, not of the machine
    /// it starts on: that nobody attends the session this starts, so
    /// whatever it would put to the person it holds back. The node
    /// that starts it keeps the word on its book's line, and that
    /// line alone answers a session that asks who started its hold.
    /// It only makes a start stricter, so it is kept on any asker's
    /// word and any relay's, with no proof of who said it, and a
    /// node says it itself of every start asked from a hold its book
    /// keeps so, whatever that ask said or left out. Left out where
    /// false. A node from before it passes over the word, so a start
    /// that says it crosses a link only to an end whose hello says
    /// `unattended`, and is refused of any other.
    #[serde(default, skip_serializing_if = "Unattended::unsaid")]
    pub unattended: Unattended,
    /// Asked of the node that keeps the session, as `unattended`
    /// is, and carried every road that word is: that the session
    /// this starts is a rehearsal ([`Rehearsal`]), so what it would
    /// put to the person is kept and answered and shown on no list
    /// of the person's. The node that starts it keeps the word on
    /// its book's line, and by that line alone says which session
    /// is one, to the session itself and in its row: a session says
    /// it of itself nowhere. It hides what the session asks, so a
    /// node keeps it only of a start that makes its own hypha, of a
    /// carry's arrival and of its own bringing back of a session,
    /// and refuses any other that bears it; it says the word itself
    /// of every start asked from a hold its book keeps so. Left out
    /// where false. A node from
    /// before it passes over the word, so a start that says it
    /// crosses a link only to an end whose hello says `rehearsal`,
    /// and is refused of any other; one said at the socket of such
    /// a node itself begins real work, which is why a command says
    /// the word by a sprout alone, which that node refuses.
    #[serde(default, skip_serializing_if = "Rehearsal::unsaid")]
    pub rehearsal: Rehearsal,
    /// Asked of a node at its own socket by a cell's session: that
    /// the person is behind that session, its word alone. That node
    /// takes the word off the start and keeps it in what it says
    /// asked the start ([`Asked`]), beside how the asking hold stood
    /// as it read it, only where the process that asks is the very
    /// one that session's presence names its owner. Said on any
    /// other road it is nobody's word and nothing reads it. Left
    /// out where false. A node from before it passes over the
    /// word, and the start begins as one that said nothing of who
    /// is behind it. A word of any shape but a boolean is no start
    /// at all.
    #[serde(default, skip_serializing_if = "Behind::nobody")]
    pub behind: Behind,
}

impl Start {
    /// A start of `command` where `work` places it that says nothing
    /// more: no folder, title or name of its own, and none of the
    /// words a node lays on one. A start is written over it with
    /// only what it is about (`..Start::bare(work, command)`), so a
    /// word a start gains is said here once and costs no other
    /// start a line.
    #[must_use]
    pub fn bare(work: Work, command: Vec<String>) -> Self {
        Self {
            work,
            folder: None,
            strict: false,
            command,
            may_cost: false,
            carries: false,
            none_joined: false.into(),
            once: None,
            title: None,
            owner: None,
            zone: None,
            made_by: None,
            asked: None,
            starter: None,
            arrival_kept: false.into(),
            unattended: Unattended::Unsaid,
            rehearsal: Rehearsal::Unsaid,
            behind: false.into(),
        }
    }
}

/// The longest title a start may name, in characters, so a cell's name
/// fits a line of the map.
pub const TITLE_LONGEST: usize = 120;

/// Why `title` can't name a start's cell, if it can't: it is empty, longer
/// than [`TITLE_LONGEST`] characters, or holds a control character, a line
/// break among them, which would break the map's one line per cell.
#[must_use]
pub fn title_refused(title: &str) -> Option<String> {
    if title.trim().is_empty() {
        Some("a title says something".to_owned())
    } else if title.chars().count() > TITLE_LONGEST {
        Some(format!("a title is at most {TITLE_LONGEST} characters"))
    } else if title.chars().any(char::is_control) {
        Some("a title is one line, with no control characters".to_owned())
    } else {
        None
    }
}

/// Start a program here that the node of the linked machine `from`
/// was asked to start, has judged, counted and booked, and placed
/// here, so it starts here alone, where this machine's facts as they
/// are now still take it. Only this node's own process, or one judged
/// the person's, as a link's end is, relays it, and neither does
/// where no person works and it is marked `proven`. From any other
/// asker, and so marked there, it is taken as an agent's start:
/// counted and limited here, started here or nowhere, and never read
/// for a carry. Where a person works, one marked as the person's
/// carry is refused instead.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RelayedStart {
    /// The machine whose node was asked.
    pub from: String,
    /// What it was asked to start.
    pub start: Start,
    /// Whether the link's key proved `from` the machine asking, or
    /// this node's own dial reached it, a sibling by a line of its SSH
    /// file or a worker that sprouts here by its provider's program,
    /// said by the link's end. A node where no person works takes it,
    /// or a worker's that keeps which machine made it, of a relay its
    /// end doesn't say that maker sent, only of an asker that speaks
    /// for a link, where its sessions run as an account of their own,
    /// so only its own account, as the link's end runs, opens its
    /// socket. Left out when not, so an older node still reads the
    /// start.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub proven: bool,
    /// Whether the link's end says `from` is the machine that made
    /// this one: its link's key proved `from`, and this machine's
    /// record of its maker names it. What that machine relays, its
    /// node has judged, counted and booked, its person's and its
    /// agents' alike, so by this word a node that takes no asker
    /// for the person may tell it from any other machine's relay.
    /// Left out when not, so an older node still reads the start.
    /// Only a link's end says it. A worker's node that keeps which
    /// machine made it believes it, and takes such a start as the
    /// person's; it takes every other relay as an agent's. It
    /// believes it only of an asker that may say it: where a
    /// person works, the node's own process or one judged the
    /// person's, as a link's end is; where none does, one that
    /// speaks for a link, and only where its sessions run as an
    /// account of their own. A node that keeps no such record, or
    /// is no worker's, reads nothing in it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub made: bool,
}
