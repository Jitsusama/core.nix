//! How the hold a sprout is asked from stood as this node counted
//! the sprout, for the lane it starts to weigh: how many terminals
//! were joined to it and since when none was, as the hold's own
//! record says, and what the asking session said the person typed
//! and whether it said the person is behind it ([`Words`]), each
//! kept only of a process that session's pi started itself. A
//! session's sprout at its worker socket says it
//! ([`super::worker`]), and so does one at the node's own socket,
//! where a machine's sessions run as the node's own account and
//! ask there.
//!
//! At the node's own socket the cell a start counts toward and the
//! hold its asker runs in are two readings: the cell is the nearest
//! session that claims a process on the asker's line, the hold the
//! one whose program that line runs below. A hold's terminals are
//! the one session's it was started for, so the two are taken
//! together only where that hold is one session's alone
//! ([`sessions_within`]): a pi that session started runs in its
//! hold, and so does each session of a pi that hosts several, and
//! neither is told by that hold's terminals.
//!
//! A conversation a pi host holds runs in no hold: whoever views
//! it joins it through its host, from another machine as from
//! this one, and each such join here says its own to this node,
//! which counts them ([`super::joins::Standing::hosted`]).
//! So of an asker in no one hold whose start counts toward such a
//! conversation, that count is how it stood ([`Among`]).
//!
//! How an asker stood is read before its start is counted, and
//! the sessions standing here may change between the two. So the
//! reading names the cell it was read for, and is kept only of a
//! start that counts toward that cell ([`Stood::of`]).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use super::asker::{Claim, charged};
use super::uncounted::Hosted;
use super::worker::{asker_record, still_the_asker};
use super::{Processes, Shared};
use crate::hold::Held;
use crate::store::Store;
use crate::wire::{Asked, Asker, By, Typed};

/// What the session asking a sprout says of the person, its word
/// alone: what the person `typed` to it, and whether the person is
/// `behind` it.
#[derive(Debug, Default)]
pub(super) struct Words {
    /// What it says the person typed.
    pub(super) typed: Option<Typed>,
    /// Whether it says the person is behind it.
    pub(super) behind: bool,
}

impl Words {
    /// Which of the two it says, as the lines of a log name them
    /// ([`Said`]).
    fn said(&self) -> Said {
        Said(self.typed.is_some(), self.behind)
    }
}

/// Which words of the person an asker said: what was typed, and
/// that the person is behind it.
#[derive(Clone, Copy)]
struct Said(bool, bool);

impl Said {
    /// Whether it said either.
    fn any(self) -> bool {
        self.0 || self.1
    }

    /// What it said, as a line says an asker said it.
    fn what(self) -> &'static str {
        match self {
            Self(_, false) => "what was typed",
            Self(false, true) => "that the person is behind it",
            Self(true, true) => "what was typed and that the person is behind it",
        }
    }

    /// What a sprout that keeps none of it goes on as one that said.
    fn nothing(self) -> &'static str {
        match self {
            Self(_, false) => "nothing typed",
            Self(false, true) => "nothing of who is behind it",
            Self(true, true) => "neither",
        }
    }

    /// What a line that keeps nothing of how a hold stood says
    /// after it of these words, which go with it.
    fn nor(self) -> &'static str {
        match self {
            Self(false, false) => "",
            Self(true, false) => ", nor of what it said was typed",
            Self(false, true) => ", nor of its word that the person is behind it",
            Self(true, true) => {
                ", nor of what it said was typed or of its word that the person is behind it"
            }
        }
    }
}

/// What a node read on its own thread, as a sprout was asked at its
/// own socket, of the sessions standing here.
pub(super) struct Among {
    /// What their presences say owns each.
    claims: Vec<Claim>,
    /// The address each answers to, of those whose address a cell
    /// goes by: its id, then that address.
    cells: Vec<(String, String)>,
    /// Each a pi host here holds whose joins this node counts
    /// ([`super::joins::Standing::hosted`]): its id, how many joins of it
    /// stood, and when the last left where none did.
    hosted: Vec<(String, u32, Option<jiff::Timestamp>)>,
}

impl<S: Store> Shared<S> {
    /// What this node reads now of the sessions standing here, for
    /// the reading of how a sprout's asker stood ([`of_client`]).
    /// What it can't count of a conversation no presence here says
    /// a host holds any longer is let go first
    /// ([`super::joins::Standing::ended`]).
    pub(super) fn asked_among(&self) -> Among {
        let standing = self.standing();
        let claims = (standing.iter())
            .filter_map(|presence| Claim::of(&presence.session, &presence.body))
            .collect();
        let mut kept = self.lock();
        if kept.joins.owes() {
            let held = Hosted::among(&self.store.presences());
            kept.joins.ended(&self.machine, &held);
        }
        let cells = (kept.state.sessions().into_iter())
            .filter(|session| crate::forage::is_address(&session.address))
            .map(|session| (session.id, session.address))
            .collect();
        let counted = |presence: &crate::store::Presence| {
            let Hosted { host, conversation } = Hosted::said_by(&presence.body)?;
            let (joined, left) = kept.joins.hosted(&self.machine, &host, &conversation)?;
            Some((presence.session.clone(), joined, left))
        };
        let hosted = standing.iter().filter_map(counted).collect();
        Among {
            claims,
            cells,
            hosted,
        }
    }
}

impl Among {
    /// The address a cell goes by that `session` answers to, where
    /// it answers to one.
    fn cell(&self, session: &str) -> Option<String> {
        let its = self.cells.iter().find(|(id, _)| id == session);
        its.map(|(_, address)| address.clone())
    }
}

/// How the asker of a sprout at the node's own socket stood, as
/// the node read it before it counted that sprout's start, and the
/// cell it read that for: the one session's whose hold the asker
/// runs in, or the conversation's whose joins it counted; none
/// where it read no session owned on the asker's line.
pub(super) struct Stood {
    asker: Asker,
    cell: Option<String>,
}

impl Stood {
    /// What is kept of this reading for a start asked `by` that
    /// counts toward `cell`: how its asker stood, where that is the
    /// cell this was read for. Of any other cell's nothing is kept,
    /// and the log says so: the sessions standing here changed
    /// between the reading and the count, and whose terminals and
    /// whose typed word these are can no longer be said. The
    /// person's start keeps it as read, since nothing of it is said
    /// of the person's ([`crate::wire::Asked::fit`]).
    pub(super) fn of(&self, (by, cell): (By, Option<&str>)) -> Option<Box<Asker>> {
        if by == By::Person || self.cell.as_deref() == cell {
            return Some(Box::new(self.asker.clone()));
        }
        let named = |cell: Option<&str>| match cell {
            Some(cell) => format!("the cell {cell}"),
            None => "no cell".to_owned(),
        };
        let too = Said(self.asker.typed.is_some(), self.asker.behind).nor();
        said!(
            "a sprout at the node's own socket was read as asked by {} where the node read \
             how its asker stood, and its start counts toward {}: the sessions standing \
             here changed between the two readings, so nothing is kept of how its asker \
             stood{too}",
            named(self.cell.as_deref()),
            named(cell)
        );
        None
    }
}

/// What a node read of the hold a sprout was asked from: how it
/// stood, where its record says, and the line its log is owed where
/// something of it was dropped, which whoever asked for the reading
/// says once the reading is back, on the thread that serves the
/// ask.
pub(super) type Read = (Option<Asker>, Option<String>);

/// How `own`, the hold the process `client` asks a sprout from,
/// stood, as its record says, and what its session `says` of the
/// person ([`Asker`]), kept only where that process is its harness's own
/// ([`its_harness`]). None where the record counts no terminals, as
/// one whose holder is from before the count and left no mark of a
/// join beside it. Whatever is dropped is said in the line beside
/// it, naming the asker as `who` says it, and stops no sprout.
pub(super) fn stood(
    own: &Held,
    who: &str,
    client: (i32, Option<u64>),
    processes: &Processes,
    says: Words,
) -> Read {
    let Some(joined) = own.joined else {
        let too = says.said().nor();
        let uncounted = format!(
            "{who} asked a sprout from a hold that counts no terminals joined to it, as one \
             whose holder is from before the count, so nothing is kept of how that hold \
             stood{too}"
        );
        return (None, Some(uncounted));
    };
    counted(
        (joined, own.unjoined_since.clone()),
        who,
        client,
        processes,
        says,
    )
}

/// The reading of an asker whose terminals this node counted:
/// `joined` of them, and since when none was, with what its
/// session `says` of the person, kept only where the process `client`
/// is its harness's own ([`its_harness`]); and the line owed where
/// those words are dropped, naming the asker as `who` says it.
fn counted(
    (joined, unjoined_since): (u32, Option<String>),
    who: &str,
    client: (i32, Option<u64>),
    processes: &Processes,
    says: Words,
) -> Read {
    let said = says.said();
    let kept = !said.any() || its_harness(processes, client);
    let dropped = (!kept).then(|| {
        format!(
            "{who} said {}, and none of it is kept: the node can't tell the \
             asking process is one its pi started itself that may still gain privileges, \
             which it can tell of no fenced command, and of no process where the kernel \
             doesn't say; its sprout goes on as one that said {}",
            said.what(),
            said.nothing()
        )
    });
    let asker = Asker {
        joined,
        unjoined_since,
        typed: says.typed.filter(|_| kept),
        behind: says.behind && kept,
    };
    (Some(asker), dropped)
}

/// The conversation a pi host here holds that a start the process
/// `asker` asks counts toward ([`charged`]), where this node
/// counts its joins ([`Among`]): its session's id, how many joins
/// of it stood and when the last left. Where its host holds
/// several the one is the session the asker names its own, as
/// the cell its start counts toward is, which proves nothing: so
/// the count is worth what that cell is.
fn hosted<'a>(
    asker: i32,
    processes: &Processes,
    among: &'a Among,
) -> Option<&'a (String, u32, Option<jiff::Timestamp>)> {
    let cell = charged(Some(asker), processes, &among.claims)?;
    among.hosted.iter().find(|(session, ..)| *session == cell)
}

/// How the hold kept in `held` that the process `client` runs in
/// stood ([`stood`]), for a sprout that process asks at the node's
/// own socket, saying what it `says` of the person. None where the node
/// took no process for its asker, as of its own asks, or that
/// process runs in no one hold here or is the one that connected no
/// longer ([`asker_record`]): a sprout from no hold says nothing of
/// one, and what it said of the person is dropped and said so. None
/// too where that hold isn't one session's alone, as what the
/// presences standing here say owns each session, `among`, tells
/// it ([`sessions_within`]): nothing is kept of how it stood or of
/// what was said of the person, and the line beside says so. Where they
/// tell of no session on the asker's line at all it is read as
/// it ever was, since the start then counts toward no cell.
///
/// Of a process in no one hold whose start counts toward a
/// conversation a pi host here holds, how the joins of that
/// conversation stood is answered in a hold's place ([`hosted`]):
/// how many stood, and since when none did, as this node counted
/// them, with what was said of the person on a hold's terms.
///
/// Either reading names the cell it is of ([`Stood`]).
pub(super) fn of_client(
    held: &Path,
    client: Option<(i32, Option<u64>)>,
    (processes, among): (&Processes, &Among),
    says: Words,
) -> (Option<Stood>, Option<String>) {
    let found = client
        .ok_or_else(|| "the node took no process for its asker".to_owned())
        .and_then(|client| Ok((asker_record(held, client, processes)?, client)));
    let read_for = |(asker, dropped): Read, cell: Option<String>| {
        (asker.map(|asker| Stood { asker, cell }), dropped)
    };
    match found {
        Ok((own, client)) => {
            let who = format!("the asker in {}, at the node's own socket,", own.id);
            let cell = match sessions_within(&own, client.0, processes, &among.claims) {
                None => None,
                Some(Within::Alone(session)) => among.cell(session),
                Some(Within::Shared(sessions, on_its_line)) => {
                    let shared = not_its_alone(&who, (sessions, on_its_line), says.said());
                    return (None, Some(shared));
                }
            };
            read_for(stood(&own, &who, client, processes, says), cell)
        }
        Err(why) => {
            let viewed =
                client.and_then(|client| Some((client, hosted(client.0, processes, among)?)));
            if let Some((client, (session, joined, left))) = viewed {
                let who =
                    format!("the asker of the hosted session {session}, at the node's own socket,");
                let stands = (*joined, left.map(|left| left.to_string()));
                let read = counted(stands, &who, client, processes, says);
                return read_for(read, among.cell(session));
            }
            let said = says.said();
            let dropped = said.any().then(|| {
                format!(
                    "a sprout at the node's own socket said {}, and none of it \
                     is kept: {why}; it goes on as one that said {}",
                    said.what(),
                    said.nothing()
                )
            });
            (None, dropped)
        }
    }
}

/// Whose a hold is, as the claims standing here tell it
/// ([`sessions_within`]).
enum Within<'a> {
    /// The one session's owned in it, which is owned on the
    /// asker's line.
    Alone(&'a str),
    /// No one session's: how many are owned in it, and how many
    /// of those on the asker's line.
    Shared(usize, usize),
}

/// Whose the hold `own` is, as `claims` say which sessions are
/// owned by a process that is its program or runs below it: one
/// session's alone where they say so of one only, and that one is
/// owned on the line of `asker`, itself or a forebear of it. It
/// is then the cell the asker's start counts toward
/// ([`super::asker::charged`]), the nearest claimed on that line.
/// No one session's where more are owned in it, wherever in it:
/// a pi that session started, a session of a pi that hosts
/// several, and a session whose pi runs beside the asker's below
/// one program, whose terminals the hold's are as much. Nor where
/// none is, the sessions owned on the asker's line all owned
/// above that hold, as of a hold a session's command started,
/// whose terminals aren't that session's; nor where the one owned
/// in it is owned off the asker's line. None where no session
/// here is owned on the asker's line at all: the start then
/// counts toward no cell, of which the node keeps nothing
/// whatever the hold, and says nothing of that. This node's own
/// process is no session's, as everywhere a claim is read. A
/// claim proves nothing, so a session that says no owner is
/// counted by none: this bounds a mistake, and no session set on
/// being taken for another. The asker's line is read once, and
/// each owner's off it once.
fn sessions_within<'a>(
    own: &Held,
    asker: i32,
    processes: &Processes,
    claims: &'a [Claim],
) -> Option<Within<'a>> {
    let line = processes.lineage(asker);
    let owned = |claim: &'a Claim| {
        let owner = claim.pid?;
        let a_sessions = u32::try_from(owner) != Ok(std::process::id());
        a_sessions.then_some((claim.session.as_str(), owner))
    };
    let owned: Vec<(&str, i32)> = claims.iter().filter_map(owned).collect();
    if !owned.iter().any(|(_, owner)| line.contains(owner)) {
        return None;
    }
    let program = i32::try_from(own.pid).ok();
    let mut lines: BTreeMap<i32, bool> = BTreeMap::new();
    let mut in_it = |owner: i32| {
        let reads = || program.is_some_and(|program| processes.runs_below(owner, program));
        *lines.entry(owner).or_insert_with(reads)
    };
    let (mut within, mut on_its_line) = (BTreeSet::new(), BTreeSet::new());
    for (session, owner) in owned {
        if in_it(owner) {
            within.insert(session);
            if line.contains(&owner) {
                on_its_line.insert(session);
            }
        }
    }
    match (within.len(), on_its_line.first()) {
        (1, Some(session)) => Some(Within::Alone(session)),
        (sessions, _) => Some(Within::Shared(sessions, on_its_line.len())),
    }
}

/// The line a node's log is owed of a sprout `who` asked from a
/// hold that isn't one session's alone ([`Within::Shared`]):
/// how many `sessions` are owned in it, and how many of them
/// `on_its_line`, the asker's, which `said` what it did of the
/// person.
fn not_its_alone(who: &str, (sessions, on_its_line): (usize, usize), said: Said) -> String {
    let too = said.nor();
    format!(
        "{who} asked a sprout from a hold that isn't one session's alone: {sessions} sessions \
         here are owned, as their presences say, by a process in that hold, {on_its_line} of \
         them on the asker's line, so whose terminals its count tells of can't be said, and \
         nothing is kept of how that hold stood{too}"
    )
}

/// Whether the process `client`, which asks a sprout, is one its
/// session's pi started by itself and fenced in nothing, as the
/// kernel tells it ([`Processes::started_by_pi_unfenced`]), and is
/// still the process that connected, read after
/// ([`still_the_asker`]). What was typed, and that the person is
/// behind it, are kept from such a one alone: a command a session
/// fenced reaches a socket as its harness does, and a model writes
/// its commands, so a claim from one could be of a line no person
/// typed, or of a person who is behind nothing. The name `pi` is any
/// process's to take, so what bounds this is the kernel's word that
/// the asker may still gain privileges, which no fenced command
/// may: where a session's commands run unfenced, a command of its
/// model's passes as its harness does.
fn its_harness(processes: &Processes, client: (i32, Option<u64>)) -> bool {
    processes.started_by_pi_unfenced(client.0) && still_the_asker(client, processes).is_ok()
}

/// Who asked the start of `command`, for the machine it may be relayed
/// to ([`crate::wire::Asked`]): the person, or the cell `started_by`,
/// as this node judged its asker `by` at its own socket, counted at
/// `at`, with the hash of the seed its command hands its session
/// ([`crate::sprout::seed_hash`]). None where a node `relayed` it
/// here, since only the node that counted a start at its own socket
/// says who asked it; where an agent's start has no cell; and where
/// its command hands its session no one seed to hash. What the ask
/// itself said there is never read, so whichever this says replaces
/// it. With them, of a cell's sprout at this node's own socket, how
/// the hold it was asked from stood, `asker`, as this node read it
/// ([`of_client`]); of the person's it says none
/// ([`crate::wire::Asked::fit`]). A sprout this node itself asks for
/// a session of its own is said apart, since its command hands that
/// session no seed ([`Shared::sprout_asked`]).
pub(super) fn said_asking(
    (by, started_by): (By, Option<&str>),
    at: i64,
    command: &[String],
    relayed: Option<(&str, bool)>,
    asker: Option<Box<Asker>>,
) -> Option<Asked> {
    if relayed.is_some() {
        return None;
    }
    let by = super::starts::found_asking(by, started_by)?;
    let words = crate::sprout::seed_hash(command)?;
    Asked {
        by,
        at,
        words,
        asker,
    }
    .fit()
}
