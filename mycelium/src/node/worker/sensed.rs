//! What cells sense, as a worker asks it through the worker socket, where
//! nothing but the node opens the node's own: a reader says what it found
//! of a source, and a lane reads what its own cell was told, at once or
//! waiting for it to move.
//!
//! Each is answered as the node's own socket answers it, so the one
//! client speaks to either. What keeps all three shut everywhere else
//! is the node's own start line ([`Worker::senses`](super::Worker)),
//! as it keeps the cover shut ([`super::wanted`]): a home node, whose
//! worker socket an agent in a fence reaches, takes no word of what a
//! change holds and says no cell's tray, whatever is said on it.
//!
//! What a reader says is the lanes' account's word, any lane's, and
//! the tray marks it so ([`Shared::lanes_found`]). A lane reads as the
//! session of the hold the kernel names its process in, at the fence
//! this node says it started that hold in ([`read_at`]), and never by
//! what it says of itself beyond the address
//! ([`Shared::lane_sensed`]). A read it is refused
//! is said on the node's log by that hold, with no word of the ask
//! and with what no answer says: whether a cell that senses here goes
//! by the address asked ([`refused`]). A wait it is refused is said
//! there too, and why, by its hold or with why no hold is named.
//!
//! What a lane's own cell may sense is judged by a fence too, and no
//! look at this machine's processes tells a lane's: it runs as another
//! account, in a process namespace of its own, and its presence is
//! said here with no owner. So the node tells it by the hold it took
//! the lane's presence in ([`Shared::sessions_fenced`]).

use std::collections::BTreeMap;
use std::path::Path;

use serde::Deserialize;
use serde_json::Value;
use tokio::io::{BufReader, Lines};
use tokio::net::unix::{OwnedReadHalf, OwnedWriteHalf};

use super::super::sensed::{Reads, Through};
use super::super::{Shared, started_at, write};
use super::{Asked, own, reads};
use crate::declared::Kind;
use crate::sense::{MOST_SAYINGS, WORKER_SOCKET_SHUT};
use crate::store::Store;
use crate::wire::{Reply, Response};

/// What a reader found of a source, a line a unit.
#[derive(Debug, Deserialize)]
pub(super) struct Found {
    /// The source, as a unit opens with it.
    source: String,
    /// What each unit holds.
    lines: Vec<Line>,
}

/// A line as its reader wrote it ([`crate::heard::word`]): a map of
/// the name the library keeps for a word's text is that map, which
/// is no line of a unit, and never whatever line the text under it
/// would read as.
#[derive(Debug, Deserialize)]
#[serde(transparent)]
struct Line {
    /// What the line holds.
    #[serde(deserialize_with = "crate::heard::word")]
    said: Value,
}

/// A read of what the cell at an address was told.
#[derive(Debug, Deserialize)]
pub(super) struct Read {
    /// The cell's address.
    cell: String,
    /// The count the asker has read up to, or none for all.
    #[serde(default)]
    after: u64,
    /// How long a wait is held for a record to move, in seconds.
    within: Option<u32>,
}

/// Answers `first`, an ask of what cells sense, for the process
/// `asker` names, where the node's start line `opens` it, and each
/// saying of what was found after it on `lines`; a wait ends as its
/// asker hangs up.
pub(super) async fn keep<S: Store>(
    first: Asked,
    shared: &Shared<S>,
    opens: bool,
    asker: reads::Asker,
    mut lines: Lines<BufReader<OwnedReadHalf>>,
    mut writing: OwnedWriteHalf,
) {
    // Judged first, so nothing a worker says is weighed where the node
    // was never started to answer.
    if !opens {
        let _ = write(&mut writing, &Reply::Err(WORKER_SOCKET_SHUT.to_owned())).await;
        return;
    }
    let (read, within) = match first {
        Asked::Found(found) => return found_on(found, shared, lines, writing).await,
        Asked::Sensed(read) => (read, None),
        Asked::SensedWithin(read) if read.within.is_some() => {
            let within = read.within;
            (read, within)
        }
        Asked::SensedWithin(_) => {
            let unbounded = "a wait says how long it waits, in `within`";
            // By its hold, or with why none is named, as a read is.
            match hold_of(shared, asker) {
                Ok((hold, _)) => refused(Some(&hold), &format!("{WAIT}: {unbounded}")),
                Err((hold, why)) => {
                    refused(hold.as_deref(), &format!("{WAIT}: {unbounded}; {why}"));
                }
            }
            let _ = write(&mut writing, &Reply::Err(unbounded.to_owned())).await;
            return;
        }
        _ => {
            let other = "not an ask of what cells sense";
            let _ = write(&mut writing, &Reply::Err(other.to_owned())).await;
            return;
        }
    };
    let reply = match hold_of(shared, asker) {
        Ok((hold, wake)) => {
            // An asker that hangs up leaves its wait. What can be
            // answered at once is answered first, so one that closed
            // its side once it had asked is no hang-up.
            let fence = read_at(shared, &hold);
            let lane = (wake.as_str(), fence);
            let reply = tokio::select! {
                biased;
                reply = shared.lane_sensed(lane, &read.cell, read.after, within) => reply,
                _ = lines.next_line() => return,
            };
            // A hold said strict while its wait stood is answered as
            // one that asks now, at once: a wait is judged as it ends.
            let now = read_at(shared, &hold);
            let reply = if now == fence {
                reply
            } else {
                let lane = (wake.as_str(), now);
                shared.lane_sensed(lane, &read.cell, read.after, None).await
            };
            match &reply {
                Ok(Response::Sensed(_)) => {
                    reads::told(format!("{hold}, held here, read what its cell senses"));
                }
                // Why is the same whichever it is, so the asker learns
                // nothing of the cell; the log says which.
                Ok(Response::Unheld(_)) if shared.senses_here_as(&read.cell) => {
                    refused(
                        Some(&hold),
                        "what a cell here senses that it isn't known to run",
                    );
                }
                Ok(Response::Unheld(_)) => {
                    refused(
                        Some(&hold),
                        "what a cell senses by an address no cell here senses by",
                    );
                }
                // Only a wait is refused so, and why is the tray's own
                // word: a session holds so many open and no more. No
                // other error ends a lane's read, and none may hold a
                // word of the ask ([`Shared::lane_sensed`]).
                Err(why) => refused(Some(&hold), &format!("{WAIT}: {why}")),
                _ => {}
            }
            reply
        }
        Err((hold, why)) => {
            refused(hold.as_deref(), &format!("what a cell senses: {why}"));
            Ok(Response::Unheld(why))
        }
    };
    let _ = write(&mut writing, &reply).await;
}

/// Tells the process `asker` names how each unit beneath `senses`
/// stands, past the count it read up to, of what the node reads of
/// itself, then each move, as the node's own socket tells a place
/// ([`Shared::keep_sensing_through`]), where it runs in a hold here;
/// or why not, on the log too. Nothing of the node's start line is
/// weighed, so a session on a worker machine, which reaches the node
/// through this socket alone, is told what one at home is where it
/// reads the realm. One the realm's reads keep to its own machine is
/// told only that machine's units, since what the node says of its
/// cells names every session's title and quest across the realm.
pub(super) async fn sense<S: Store>(
    senses: (Vec<String>, u64),
    shared: &Shared<S>,
    asker: reads::Asker,
    (lines, mut writing): (Lines<BufReader<OwnedReadHalf>>, OwnedWriteHalf),
) {
    match hold_of(shared, asker) {
        Ok((hold, _)) => {
            // Judged as the realm's reads judge it, which say why on the
            // node's log where it reads its own machine alone.
            let realm = reads::reader(shared, asker).ok();
            let what = if realm.is_some() { ITSELF } else { HERE };
            reads::told(format!("{hold}, held here, senses {what}"));
            let still = |(held, kind): &(String, Kind)| {
                let since = || reads::strict_since(held);
                reads::still(shared, held, *kind)
                    .then_some(())
                    .ok_or_else(since)
            };
            let judge = realm.map(|realm| move || still(&realm));
            let reads = judge
                .as_ref()
                .map_or(Reads::Here, |judge| Reads::Realm(judge));
            let through = (Through::Worker, reads);
            (shared.keep_sensing_through(senses, through, (lines, writing))).await;
        }
        Err((hold, why)) => {
            refused(hold.as_deref(), &format!("{ITSELF}: {why}"));
            let _ = write(&mut writing, &Reply::Err(why)).await;
        }
    }
}

/// Answers the process `client` names what may be sensed on this
/// machine, as the node's own socket answers it
/// ([`Shared::lane_senseable`]). It is refused to nobody and nothing
/// of the node's start line is weighed, since it names sources and
/// rows and never what a unit holds: a process in a hold here whose
/// fence this node says is told the rows open to that fence, where
/// it names the address a session of that hold goes by, and any
/// other the rows open to every session.
pub(super) async fn senseable<S: Store>(
    asked: &crate::wire::Senseable,
    shared: &Shared<S>,
    client: reads::Asker,
    mut writing: OwnedWriteHalf,
) {
    let held = hold_of(shared, client).ok();
    let held = held.as_ref().map(|(hold, wake)| {
        let told = reads::nodes_word(shared, hold).ok().flatten();
        (wake.as_str(), told)
    });
    let reply: Reply = Ok(shared.lane_senseable(asked, held));
    let _ = write(&mut writing, &reply).await;
}

/// What a `Sense` through this socket is said to sense ([`sense`]).
const ITSELF: &str = "what the node reads of itself";

/// What one held to its own machine is said to sense ([`sense`]).
const HERE: &str = "what the node reads of its own machine";

/// What a wait refused is said as having been refused ([`refused`]).
const WAIT: &str = "a wait for what a cell senses";

/// The fence a read from the hold `hold` is judged at: the one this
/// node says it started that hold in, by its own sealed word alone
/// ([`reads::nodes_word`]), as the rows a lane is named are judged
/// ([`senseable`]); and the strictest where it says none of the hold,
/// or what says it isn't the node's word alone, as it never is where
/// this node's sessions run as its own account, one of which may
/// write it ([`reads::reader`]). Nothing a presence or the asker says
/// of a fence is weighed.
fn read_at<S>(shared: &Shared<S>, hold: &str) -> Kind {
    if !shared.starts_apart {
        return Kind::Strict;
    }
    let told = reads::nodes_word(shared, hold).ok().flatten();
    told.unwrap_or(Kind::Strict)
}

/// Says on the node's log that a read of a cell's tray, or a wait on
/// it, was refused, `what` and why in the node's own words, by the
/// `hold` the kernel names its asker in, or as the worker account's
/// where the node names no one hold for it. The address and the count
/// asked are the asker's own text, so the line holds neither: what it
/// says is the node's word alone, a few lines a hold at the most, each
/// left unsaid for a minute once said, for as long as that is
/// remembered ([`reads::told`]).
fn refused(hold: Option<&str>, what: &str) {
    reads::told(match hold {
        Some(hold) => format!("{hold}, held here, was refused {what}"),
        None => format!("a process of the worker's account was refused {what}"),
    });
}

/// Takes what a reader `found`, and each saying after it on `lines`,
/// answering each, up to [`MOST_SAYINGS`] a connection; one more, or
/// anything else asked after it, is refused and the connection ends.
async fn found_on<S: Store>(
    found: Found,
    shared: &Shared<S>,
    mut lines: Lines<BufReader<OwnedReadHalf>>,
    mut writing: OwnedWriteHalf,
) {
    let mut next = Some(found);
    for _ in 0..MOST_SAYINGS {
        let Some(found) = next.take() else {
            return;
        };
        reads::told("the worker's account said what a receptor found".to_owned());
        let said = found.lines.into_iter().map(|line| line.said).collect();
        let reply = shared.lanes_found(found.source, said).await;
        if write(&mut writing, &reply).await.is_err() {
            return;
        }
        let Ok(Some(line)) = lines.next_line().await else {
            return;
        };
        if let Ok(Asked::Found(more)) = serde_json::from_str(&line) {
            next = Some(more);
        } else {
            let other = "only what was found follows what was found";
            let _ = write(&mut writing, &Reply::Err(other.to_owned())).await;
        }
    }
    if next.is_some() {
        let full = format!("a connection says what was found in at most {MOST_SAYINGS} sayings");
        let _ = write(&mut writing, &Reply::Err(full)).await;
    }
}

impl<S: Store> Shared<S> {
    /// The fence each of `sessions` runs in as the hold it is seated
    /// in tells it, for what its cell may sense: the fence this node
    /// itself said it started that hold in, or strict where the node
    /// has said so of the hold since ([`reads::latch`]). Asked for the
    /// sessions no look at this machine's processes told and one
    /// standing presence alone names, and only
    /// where this node's sessions run as an account of their own: a
    /// session that runs as the node's account could write what says
    /// its hold's fence, so there a hold tells nothing.
    ///
    /// A session is a hold's session by the node's own record, as a session
    /// that asks its own carry is proved ([`super::carry`]): the node took
    /// its presence through the worker socket from a process the kernel
    /// named in that hold, whatever hold the presence names, or took up
    /// again by its own mark a presence it kept for that hold while it was
    /// parked. The word is read at each asking and never kept as a fence
    /// the session was seen in, so it loosens nothing a look or a carry is
    /// held to.
    ///
    /// One it can't tell is left out, so its cell is judged as one
    /// the look left out is, and the log says why, though not a line
    /// it said within the minute and still remembers
    /// ([`reads::told`]): no connection holds its presence from a
    /// process in a hold; the node says no fence of the hold; or
    /// what says it isn't the node's word alone. A presence a node
    /// before this one kept is the first of these while that node
    /// still reads as running, and none of them after: it reads as
    /// of a process that ended until a process in the hold presents
    /// it once more, and no sense of it is gathered till then.
    pub(in crate::node) fn sessions_fenced<'a>(
        &self,
        sessions: impl IntoIterator<Item = &'a str>,
    ) -> BTreeMap<String, Kind> {
        if !self.starts_apart {
            return BTreeMap::new();
        }
        let presented = self.lanes.presented();
        (sessions.into_iter())
            .filter_map(|session| {
                let wake = presented.get(session).map(String::as_str);
                match session_fenced(self, session, wake) {
                    Ok(kind) => Some((session.to_owned(), kind)),
                    Err(why) => {
                        reads::told(why);
                        None
                    }
                }
            })
            .collect()
    }
}

/// The fence this node says it started the hold in whose `wake` it
/// took `session`'s presence in, or why none is told
/// ([`Shared::sessions_fenced`]). The hold is the one whose wake, as
/// this node names it, is `wake` letter for letter.
fn session_fenced<S>(
    shared: &Shared<S>,
    session: &str,
    wake: Option<&str>,
) -> Result<Kind, String> {
    let escaped = session.escape_debug();
    let hold = wake.and_then(|wake| {
        let hold = Path::new(wake).file_stem()?.to_str()?;
        (crate::hold::wake(&shared.held, hold).to_str() == Some(wake)).then_some(hold)
    });
    let Some(hold) = hold else {
        return Err(format!(
            "{escaped}'s presence is held through the worker socket by no process this node found \
             in a hold of its own, so no hold tells the fence it runs in"
        ));
    };
    match reads::nodes_word(shared, hold) {
        Ok(Some(kind)) => Ok(kind),
        Ok(None) => Err(format!(
            "this node says no fence of {hold}, so the fence its seat {escaped} runs in can't be \
             told"
        )),
        Err(why) => Err(format!(
            "what says {hold}'s fence isn't this node's word alone: {why}"
        )),
    }
}

/// The one hold here the process `asker` names runs in, and its wake
/// as the node stamps it on that hold's presence; or why it reads no
/// cell's tray: it runs in none, or can't be told from a process that
/// took its number since it connected, as one whose start was never
/// read can't be either, which the socket's other reads refuse too
/// ([`reads`]). Why comes with the hold only where the process is
/// known to be the one that connected, so no line names a hold for a
/// process that may have taken another's number.
fn hold_of<S: Store>(
    shared: &Shared<S>,
    asker: reads::Asker,
) -> Result<(String, String), (Option<String>, String)> {
    let (pid, started) = asker;
    let unnamed = |why: &str| (None, why.to_owned());
    let hold = own::hold_of(&shared.held, pid, &shared.processes).map_err(|why| unnamed(&why))?;
    let Some(began) = started else {
        return Err(unnamed(
            "when the process that asked started can't be read here, so it can't be told from \
             one that took its number since",
        ));
    };
    if started_at(Some(pid), &shared.processes) != Some(began) {
        return Err(unnamed(
            "the process that asked can't be told from one that took its number since",
        ));
    }
    let wake = crate::hold::wake(&shared.held, &hold);
    match wake.to_str() {
        Some(wake) => Ok((hold, wake.to_owned())),
        None => Err((Some(hold), "its hold's wake can't be said".to_owned())),
    }
}
