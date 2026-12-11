//! What this machine's node asks of another machine, carried to a link that
//! machine dialled. Only one link joins two machines, and whichever dialled
//! first holds it. A link another machine dialled runs in a process SSH
//! started, not in the node, so it asks the node over the node's socket for
//! what the node would ask of that machine, and answers each as the other
//! end does. The node then reaches that machine whichever end dialled.
//!
//! A run is carried, since of two machines only one dials the other.
//! What it says comes back a line a piece, and the link says no more
//! than [`RUN_AHEAD`] pieces ahead of those the node said its asker
//! took, which a piece is once it is in the backlog that asker reads
//! from: a run that writes faster than its asker reads waits, as it
//! does over a link this machine dialled, and the node never waits on
//! a run's asker, so no run holds up the other asks of that machine.
//! A take is carried, one a person asked and one the node passes on
//! alike, so that a room's build reaches the rooms that dialled it.
//!
//! A lend is carried, since a machine borrows its model calls over the
//! link the lender dialled. Its answer comes back a line a piece, and the
//! node never waits on a lend's reader to read the next line: a reader
//! [`STALLED_AFTER`] pieces behind has its lend let go, as one that hangs
//! up does, so no lend holds up the other asks of that machine.
//!
//! A lend the other machine hands this one ([`crate::lend::Hands`]) goes
//! to the node over this connection too, the last handed alone, and again
//! each time the link reaches its node anew: the node takes one only from
//! here, from the link to the machine it borrows from, never from a plain
//! client of its socket naming that machine.

use std::collections::{HashMap, HashSet};
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use tokio::io::{AsyncBufRead, AsyncBufReadExt, AsyncWrite, AsyncWriteExt, BufReader, Lines};
use tokio::net::UnixStream;
use tokio::sync::{mpsc, oneshot, watch};
use tokio::task::{AbortHandle, JoinSet};

use super::starts::{Ask, Asked, Asks, Homing, Reaching};
use crate::lend::{BACKLOG, Hands, Lend, Lent};
use crate::steer::Steer;
use crate::wire::{Entered, Entries, Ran, Reply, Request, Response, Run, Start};

/// How long a link waits before asking its node again once it can't reach
/// it, as while the node restarts: short, since until it asks again the
/// node reads its machine ready with no link to ask it through, and a
/// missing socket costs nothing to try. A node that refuses the link is
/// asked again slower ([`asked_again_after`]).
const ASKED_AGAIN_AFTER: Duration = Duration::from_millis(500);

/// What a link answers its node for an ask the other machine never
/// answered, its connection there having ended first.
///
/// These words are wire: the node that reads them may be another
/// build than the link that says them, and tells a take or a carry
/// that may have been asked from one refused by them alone, so they
/// change only with a word both read.
const DROPPED: &str = "the link dropped before it answered";

/// How long a link waits for its node to answer that it carries the
/// link's asks, before it hangs up and asks again: a node that took the
/// call and never answers would otherwise hold the asks for good.
const ANSWERED_WITHIN: Duration = Duration::from_secs(5);

/// A node's own answer that it carries none of a link's asks, told
/// apart from a node that can't be reached, never answers or hangs up:
/// it answers the same until what it refused changes.
#[derive(Debug)]
struct Refused(String);

impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Refused {}

/// The longest a link waits before it asks again a node that refuses
/// to let it carry: long enough that a link refused for good costs its
/// node two judgements a minute, and short enough that one whose
/// refusal is mended carries within the half minute.
const REFUSED_AGAIN_WITHIN: Duration = Duration::from_secs(30);

/// How long a link waits before it asks its node again, having waited
/// `waited` before the asking that ended as `carried`: twice as long
/// where the node refused it ([`Refused`]), up to
/// [`REFUSED_AGAIN_WITHIN`], since a node that refuses answers the
/// same until what it refused changes, and each asking costs it a
/// connection and a judgement of the process that asks; and
/// [`ASKED_AGAIN_AFTER`] after any other end, a node away, one that
/// never answered and one that carried and hung up among them, since
/// such a node is restarting.
fn asked_again_after(waited: Duration, carried: &io::Result<()>) -> Duration {
    if refused(carried) {
        (waited * 2).min(REFUSED_AGAIN_WITHIN)
    } else {
        ASKED_AGAIN_AFTER
    }
}

/// Whether an asking of the node that ended as `carried` was refused
/// by it ([`Refused`]): by a node that is there, then.
fn refused(carried: &io::Result<()>) -> bool {
    let why = carried.as_ref().err().and_then(io::Error::get_ref);
    matches!(why, Some(why) if why.is::<Refused>())
}

/// What a link's asking of its node last knew of whether a node is
/// there, which a start held for it goes by
/// ([`super::node_away::Away`]).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Node {
    /// How often a node answered this link's asking at all, whether
    /// it took the asks or refused them: each is a node at its
    /// socket, the first as the link began and each after one that
    /// came back, as after a restart.
    pub(super) answered: u64,
    /// Since when this asking found no node, where the last asking
    /// ended with none there; none while a node holds the asks or
    /// has just refused them.
    pub(super) away: Option<tokio::time::Instant>,
    /// Whether the log was told the node went away, or that none
    /// answers yet, and not since that one answers ([`from_node`]).
    told_away: bool,
}

/// How many pieces of a lend's answer the node holds for a reader that
/// has stopped taking them, before it lets the lend go. A streamed answer
/// comes in many small pieces, a few bytes each, so a reader busy for a
/// moment must not count as one that stopped: at most 16 KiB each, these
/// hold 16 MiB at the very most.
const STALLED_AFTER: usize = 1024;

/// How many pieces of what a run says a link writes its node ahead of
/// those the node said the run's asker took, and how many the node
/// keeps waiting to go on to that asker. A piece is taken once it is
/// in the backlog its asker reads from, which holds four, so with the
/// one in hand thirteen pieces of a run are the most held here for an
/// asker that has stopped reading.
const RUN_AHEAD: usize = 8;

/// Where what a lend, a run or an ask for a session's entries
/// answers goes, a piece at a time.
enum Askers {
    Lent(mpsc::Sender<Lent>),
    Ran(mpsc::Sender<Ran>),
    Entered(mpsc::Sender<Entered>),
}

/// Where what a lend, a run or an ask for a session's entries
/// answers comes from, a piece at a time.
enum Pieces {
    Lent(mpsc::Receiver<Lent>),
    Ran(mpsc::Receiver<Ran>),
    Entered(mpsc::Receiver<Entered>),
}

/// A piece of what a run or a session's entries say, as the node
/// hands it on from a link the other machine dialled.
trait Crossed: super::Piece {
    /// What its asker hears where the ask made of `machine` is let
    /// go before it ended.
    fn let_go(machine: &str) -> Self;
}

impl Crossed for Ran {
    fn let_go(machine: &str) -> Self {
        Self::Failed(format!(
            "the run asked of {machine} was let go before it ended: its link here dropped, or \
             said more of it than was taken"
        ))
    }
}

impl Crossed for Entered {
    fn let_go(machine: &str) -> Self {
        Self::Failed(format!(
            "the entries asked of {machine} were let go before they ended: its link here \
             dropped, or said more of them than was taken"
        ))
    }
}

/// Something the node asks of the other machine, as it crosses the socket.
#[derive(Debug, Serialize, Deserialize)]
enum Carried {
    Start(Start),
    Reopen(Start),
    Steer {
        address: String,
        steer: Map<String, Value>,
        #[serde(default)]
        checked: bool,
    },
    Update,
    Stood,
    Stays {
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        lift: bool,
    },
    Unbegun {
        session: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        held: Option<String>,
    },
    Weigh {
        start: Box<Start>,
    },
    Stands {
        sessions: Vec<String>,
    },
    Stops(crate::stop_kept::Act),
    StartsOf(crate::wire::StartsAct),
    Carry {
        quest: String,
        to: String,
        #[serde(default)]
        checked: bool,
        /// What the node says of a carry asked back to this machine.
        #[serde(default)]
        back: Homing,
        /// The program on this machine that asks it, and why, where
        /// one does.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        asked: Option<crate::wire::ByAProgram>,
    },
    End {
        held: String,
        by: crate::hold::end::Asker,
    },
    Lend(Lend),
    Hypha {
        quest: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        document: Option<String>,
        by: String,
    },
    Senses {
        source: String,
        units: Vec<String>,
        #[serde(default)]
        after: u64,
        /// The fence each unit's cell runs in on the room. A link
        /// built before the word drops it unread, so its room is
        /// told only what the table opens to every cell.
        #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
        fences: std::collections::BTreeMap<String, crate::declared::Kind>,
    },
    Run(Run),
    /// A session's entries, said a piece at a time as a run's
    /// output is.
    Entries(Entries),
    Take {
        #[serde(flatten)]
        take: crate::take::Take,
        /// Whether the node proved the build and passes it on.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        passed: bool,
    },
}

impl Carried {
    /// What the node asks, as it crosses the socket, with where a lend's
    /// or a run's answer goes.
    fn of(asked: Asked) -> (Self, Option<Askers>) {
        let carried = match asked {
            Asked::Start(start) => Self::Start(start),
            Asked::Reopen(start) => Self::Reopen(start),
            Asked::Steer(steer) => Self::Steer {
                address: steer.address,
                steer: steer.body,
                checked: steer.checked,
            },
            Asked::Update => Self::Update,
            Asked::Stood => Self::Stood,
            Asked::Stays { lift } => Self::Stays { lift },
            Asked::Unbegun { session, held } => Self::Unbegun { session, held },
            Asked::Weigh { start } => Self::Weigh { start },
            Asked::Stands { sessions } => Self::Stands { sessions },
            Asked::Stops(act) => Self::Stops(act),
            Asked::StartsOf(act) => Self::StartsOf(act),
            Asked::Carry {
                quest,
                to,
                checked,
                back,
                asked,
            } => Self::Carry {
                quest,
                to,
                checked,
                back,
                asked,
            },
            Asked::End { held, by } => Self::End { held, by },
            Asked::Hypha {
                quest,
                document,
                by,
            } => Self::Hypha {
                quest,
                document,
                by,
            },
            Asked::Lend(lend, answers) => {
                return (Self::Lend(lend), Some(Askers::Lent(answers)));
            }
            Asked::Run(run, said) => return (Self::Run(run), Some(Askers::Ran(said))),
            Asked::Entries(entries, said) => {
                return (Self::Entries(entries), Some(Askers::Entered(said)));
            }
            Asked::Senses {
                source,
                units,
                after,
                fences,
            } => Self::Senses {
                source,
                units,
                after,
                fences,
            },
            Asked::Take(take) => Self::Take {
                take,
                passed: false,
            },
            Asked::Passed(take) => Self::Take { take, passed: true },
        };
        (carried, None)
    }

    /// What the link asks of the other machine, with where a lend's or
    /// a run's answer comes as the link hands it on.
    fn asked(self) -> (Asked, Option<Pieces>) {
        let asked = match self {
            Self::Start(start) => Asked::Start(start),
            Self::Reopen(start) => Asked::Reopen(start),
            Self::Steer {
                address,
                steer,
                checked,
            } => Asked::Steer(Steer {
                address,
                body: steer,
                checked,
            }),
            Self::Update => Asked::Update,
            Self::Stood => Asked::Stood,
            Self::Stays { lift } => Asked::Stays { lift },
            Self::Unbegun { session, held } => Asked::Unbegun { session, held },
            Self::Weigh { start } => Asked::Weigh { start },
            Self::Stands { sessions } => Asked::Stands { sessions },
            Self::Stops(act) => Asked::Stops(act),
            Self::StartsOf(act) => Asked::StartsOf(act),
            Self::Carry {
                quest,
                to,
                checked,
                back,
                asked,
            } => Asked::Carry {
                quest,
                to,
                checked,
                back,
                asked,
            },
            Self::End { held, by } => Asked::End { held, by },
            Self::Hypha {
                quest,
                document,
                by,
            } => Asked::Hypha {
                quest,
                document,
                by,
            },
            Self::Senses {
                source,
                units,
                after,
                fences,
            } => Asked::Senses {
                source,
                units,
                after,
                fences,
            },
            Self::Take {
                take,
                passed: false,
            } => Asked::Take(take),
            Self::Take { take, passed: true } => Asked::Passed(take),
            Self::Lend(lend) => {
                let (sending, answers) = mpsc::channel(BACKLOG);
                return (Asked::Lend(lend, sending), Some(Pieces::Lent(answers)));
            }
            Self::Run(run) => {
                let (sending, said) = mpsc::channel(crate::run::BACKLOG);
                return (Asked::Run(run, sending), Some(Pieces::Ran(said)));
            }
            Self::Entries(entries) => {
                let (sending, said) = mpsc::channel(crate::run::BACKLOG);
                return (
                    Asked::Entries(entries, sending),
                    Some(Pieces::Entered(said)),
                );
            }
        };
        (asked, None)
    }
}

/// An ask the node hands the link, numbered so its answer can say which.
#[derive(Debug, Serialize, Deserialize)]
struct Handed {
    ask: u64,
    asked: Carried,
    /// How many milliseconds more a start's asker waits for its
    /// answer, as the node hands it, where it waits only so long:
    /// the link says what is left of it on the start's frame
    /// ([`Ask::until`]). Left out of any other ask, and where the
    /// asker says no wait; a link built before 10 December 2026
    /// drops it unread.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    within: Option<u64>,
}

/// The link's answer to the ask of that number, as the other end gave it.
#[derive(Debug, Serialize, Deserialize)]
struct Answered {
    ask: u64,
    reply: Reply,
}

/// A kind of ask added after the first links ran, which a link says it
/// carries as it connects, since one older than it can't read one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Newer {
    /// A reopening.
    Reopening,
    /// A quest's ask.
    Hypha,
    /// An ask of what a room senses.
    Senses,
    /// A run.
    Run,
    /// A take of a build.
    Take,
    /// An ask of how a machine's take went.
    Stood,
    /// A mark to lay or lift that keeps a machine on its build.
    Stays,
    /// That an ask of how a machine's take went is sent on only to
    /// an end something held to its name before it said one.
    Held,
    /// A take of mycelium that names the link's machine among the
    /// rooms it goes onward to, which the link's end holds to a room
    /// beside this one ([`super::beside`]).
    Beside,
    /// That such a take is asked only of an end that says it holds
    /// one under its machine's mark.
    Braked,
    /// No kind of ask: that the link's end was started with the
    /// word that its machine keeps copies of the quests shared with
    /// it, which it says as it says the rest
    /// ([`Carries::keeps_copies`]).
    Copies,
    /// An ask whether an arrival began no session.
    Unbegun,
    /// An arrival to weigh before its carry tells a session
    /// anything.
    Weighs,
    /// An ask how sessions stand on the machine it reaches.
    Stands,
    /// An ask that a stop's record be kept or dropped.
    Stops,
    /// An ask that a room's starts be stopped, resumed or listed.
    StartsOf,
    /// An ask for a session's entries.
    Entries,
}

/// What a link said it carries as it connected. A link runs apart from
/// its node and may be older than it, so one that doesn't say it
/// carries a kind of ask couldn't read the line that hands it one, and
/// would end its connection on it, with every ask and lend it carries.
#[derive(Debug, Clone)]
pub struct Carries(Vec<Newer>);

impl Carries {
    /// What a link carries that said of each kind in `said` whether it
    /// carries it.
    #[must_use]
    pub fn of(said: impl IntoIterator<Item = (Newer, bool)>) -> Self {
        let carried = said
            .into_iter()
            .filter_map(|(kind, carries)| carries.then_some(kind));
        Self(carried.collect())
    }

    /// The machine a link's end names as it asks to carry its node's
    /// asks of it (`Carry`), and what it said it carries; none of
    /// any other request.
    #[must_use]
    pub fn asked(request: &Request) -> Option<(&str, Self)> {
        let Request::Carry {
            machine,
            reopens,
            hyphae,
            senses,
            runs,
            takes,
            stood,
            stays,
            held,
            beside,
            braked,
            copies,
            unbegun,
            weighs,
            stands,
            stops,
            starts_of,
            entries,
        } = request
        else {
            return None;
        };
        let said = Self::of([
            (Newer::Reopening, *reopens),
            (Newer::Hypha, *hyphae),
            (Newer::Senses, *senses),
            (Newer::Run, *runs),
            (Newer::Take, *takes),
            (Newer::Stood, *stood),
            (Newer::Stays, *stays),
            (Newer::Held, *held),
            (Newer::Beside, *beside),
            (Newer::Braked, *braked),
            (Newer::Copies, *copies),
            (Newer::Unbegun, *unbegun),
            (Newer::Weighs, *weighs),
            (Newer::Stands, *stands),
            (Newer::Stops, *stops),
            (Newer::StartsOf, *starts_of),
            (Newer::Entries, *entries),
        ]);
        Some((machine, said))
    }

    /// Whether the link said its end was started with the word that
    /// its machine keeps copies of the quests shared with it.
    fn keeps_copies(&self) -> bool {
        self.0.contains(&Newer::Copies)
    }

    /// `carried` where the link can read it, or what its asker is told
    /// in place of handing the link reaching `machine` a line it can't.
    fn reads<T>(&self, carried: (Carried, T), machine: &str) -> Result<(Carried, T), String> {
        let (kind, unread) = match &carried.0 {
            // A node that declares itself a worker lets by a take
            // that names a machine beside it, and says so, for the
            // end of its link to hold to a room beside it: an end
            // from before that hold would send it on whatever the
            // machine is.
            Carried::Take { take, .. } if take.named => {
                (Newer::Beside, "a build asked of it by name")
            }
            Carried::Reopen(_) => (Newer::Reopening, "a reopening"),
            Carried::Hypha { .. } => (Newer::Hypha, "a quest's ask"),
            Carried::Senses { .. } => (Newer::Senses, "what a room senses"),
            Carried::Run(_) => (Newer::Run, "a run"),
            Carried::Entries(_) => (Newer::Entries, "a session's entries"),
            Carried::Take { .. } => (Newer::Take, "a take"),
            Carried::Stood => (Newer::Stood, "how a take went"),
            Carried::Stays { .. } => (Newer::Stays, "a brake's word"),
            Carried::Unbegun { .. } => (Newer::Unbegun, "an ask whether an arrival began"),
            Carried::Weigh { .. } => (Newer::Weighs, "an arrival to weigh"),
            Carried::Stands { .. } => (Newer::Stands, super::stands::AN_OLDER_LINK_CARRIES_NO),
            Carried::Stops(_) => (Newer::Stops, crate::stop_kept::AN_OLDER_LINK_CARRIES_NO),
            Carried::StartsOf(_) => (Newer::StartsOf, crate::starts_of::AN_OLDER_LINK_CARRIES_NO),
            // Each named, so a kind added later says here whether a
            // link older than it is handed one.
            Carried::Start(_)
            | Carried::Steer { .. }
            | Carried::Update
            | Carried::Carry { .. }
            | Carried::End { .. }
            | Carried::Lend(_) => return Ok(carried),
        };
        if !self.0.contains(&kind) {
            return Err(format!(
                "{machine}'s link here is too old to carry {unread}"
            ));
        }
        // A link reads this ask from the day it carried one, and sent
        // it on to any end until it held it to one something held to
        // its name. It runs apart from its node, so one from before
        // that hold stays up as its node takes a newer build, and is
        // asked nothing (council 000164, F23).
        if matches!(carried.0, Carried::Stood) && !self.0.contains(&Newer::Held) {
            return Err(format!(
                "{machine}'s link here is too old to be asked how a take went"
            ));
        }
        // And a link held a take by name to a room beside before its
        // end asked one only of an end that says it holds it, so one
        // from before that is handed none (council 000186, F1). The
        // node holds one it says is by name to that where it is
        // passed on too, which it says of no build today; the link's
        // end would ask that one as any build passed on (council
        // 000191, F4).
        let by_name = matches!(&carried.0, Carried::Take { take, .. } if take.named);
        if by_name && !self.0.contains(&Newer::Braked) {
            return Err(super::too_old::handed_none_by_name(machine));
        }
        Ok(carried)
    }
}

/// A line the node writes to the link.
#[derive(Debug, Serialize, Deserialize)]
#[serde(untagged)]
enum ToLink {
    /// Boxed, since a start it hands grows it far past an unlend.
    Handed(Box<Handed>),
    /// Let the lend of this ask go, as its reader hung up or stalled.
    Unlend { unlend: u64 },
    /// Let the run of this ask go, or the saying of the entries it
    /// asked: an ask is one or the other, under the one number.
    Unrun { unrun: u64 },
    /// The asker of the run of this ask, or of the entries it
    /// asked, took a piece of what was said.
    Took { took: u64 },
}

/// A line the link writes to the node.
#[derive(Debug, Serialize, Deserialize)]
#[serde(untagged)]
enum FromLink {
    Answered(Answered),
    /// A piece of the answer to the lend of this ask.
    Lent {
        ask: u64,
        lent: Lent,
    },
    /// A piece of what the run of this ask says.
    Ran {
        ask: u64,
        ran: Ran,
    },
    /// A piece of what is said of the entries this ask asked.
    Entered {
        ask: u64,
        entered: Entered,
    },
    /// What the machine at the other end of the link handed this one to
    /// lend its own sessions from, in place of all it handed before.
    Hands {
        hands: Hands,
    },
    /// The sessions held on the node's machine that the machine at the
    /// other end of the link says live there, in place of all it said
    /// before ([`super::twice`]). A node older than this reads no such
    /// line, and drops it.
    Twice {
        twice: Vec<String>,
    },
}

/// Hands what the node asks of `machine` to the link at the other end of a
/// connection, one line each, and gives each ask the answer the link sends
/// back, until the connection closes or another link reaching `machine`
/// takes its place. An ask still waiting then hears that the link dropped,
/// a lend still answering ends short, and a run still going tells its
/// asker it was let go.
///
/// A link that doesn't say it carries a reopening, a quest's ask, an
/// ask of what a room senses, a run or a take (`said`) is older than
/// that ask and couldn't read one, so each is answered here instead,
/// before a line is written, rather than handed to it.
///
/// What the link says `machine` handed this one goes to `taking`, which
/// takes it only where `machine` is the machine this one borrows from;
/// what it refuses is said in the log.
pub async fn to_link<R, W>(
    asks: &Asks,
    (machine, said): (&str, Carries),
    mut lines: Lines<R>,
    mut writing: W,
    taking: impl Fn(Hands) -> Reply,
) where
    R: AsyncBufRead + Unpin,
    W: AsyncWrite + Unpin,
{
    // Reached before the link hears it is carried, so a link that waits
    // for that before saying its machine's facts never has the node read
    // the machine ready with no link to ask it through.
    let (mut asked, reaching) = asks.reach_said(machine, asks.way(machine), said.keeps_copies());
    if write(&mut writing, &Reply::Ok(Response::Carrying))
        .await
        .is_err()
    {
        return;
    }
    let (gone, mut let_go) = mpsc::unbounded_channel();
    let (of_runs, mut run_said) = mpsc::unbounded_channel();
    let mut handing = Handing {
        machine,
        reaching: &reaching,
        said,
        unanswered: HashMap::new(),
        run_on: HashSet::new(),
        lending: HashMap::new(),
        running: HashMap::new(),
        entering: HashMap::new(),
        gone,
        of_runs,
        next: 0,
        said_why: None,
    };
    loop {
        let written = tokio::select! {
            ask = asked.recv() => {
                // None once another link reaching the machine has taken
                // this one's place.
                let Some(ask) = ask else { return };
                handing.hand(ask, &mut writing).await
            }
            Some(ask) = let_go.recv() => handing.unlend(ask, &mut writing).await,
            Some(said) = run_said.recv() => handing.of_run(said, &mut writing).await,
            line = lines.next_line() => {
                let Ok(Some(line)) = line else { return };
                handing.heard(&line, &taking, &mut writing).await
            }
        };
        if written.is_err() {
            return;
        }
    }
}

/// The node's end of a `Carry` connection to the link reaching
/// `machine`: what that link said it carries, the asks handed it that
/// wait on an answer, and where the pieces of each lend and each run
/// go while it answers.
struct Handing<'a> {
    machine: &'a str,
    /// What holds the link as reaching `machine`, where what it says
    /// of the sessions held twice is kept.
    reaching: &'a Reaching,
    said: Carries,
    unanswered: HashMap<u64, oneshot::Sender<Reply>>,
    /// Which of those run on at the other machine though its link
    /// drops before the answer crosses: a take, whose machine
    /// restarts on the build, and a carry, which goes on telling
    /// and starting sessions there. The link's answer that it
    /// dropped is no answer of that machine's to one of these.
    run_on: HashSet<u64>,
    lending: HashMap<u64, mpsc::Sender<Lent>>,
    running: HashMap<u64, mpsc::Sender<Ran>>,
    /// Each ask for a session's entries the link is saying, by the
    /// number it shares with the runs.
    entering: HashMap<u64, mpsc::Sender<Entered>>,
    /// Where a lend's handing says its reader hung up.
    gone: mpsc::UnboundedSender<u64>,
    /// Where the handing of a run, or of a session's entries, says
    /// what its asker did.
    of_runs: mpsc::UnboundedSender<OfRun>,
    next: u64,
    /// Why what the link last handed wasn't taken, said once.
    said_why: Option<String>,
}

impl Handing<'_> {
    /// Hands the link `ask` under the next number, or answers it here
    /// where the link is too old to read it.
    async fn hand(&mut self, ask: Ask, writing: &mut (impl AsyncWrite + Unpin)) -> io::Result<()> {
        let Ask {
            asked,
            answer,
            until,
            ..
        } = ask;
        let machine = self.machine;
        let (asked, askers) = match self.said.reads(Carried::of(asked), machine) {
            Ok(read) => read,
            Err(why) => {
                // The asker may have given up waiting.
                let _ = answer.send(Err(why));
                return Ok(());
            }
        };
        let ask = self.next;
        if matches!(asked, Carried::Take { .. } | Carried::Carry { .. }) {
            self.run_on.insert(ask);
        }
        // Only a start's frame says the wait, so only a start's
        // line does.
        let starts = matches!(asked, Carried::Start(_) | Carried::Reopen(_));
        let within = until.filter(|_| starts).map(Ask::left);
        let handed = Handed { ask, asked, within };
        write(writing, &ToLink::Handed(Box::new(handed))).await?;
        self.unanswered.insert(ask, answer);
        match askers {
            Some(Askers::Lent(lent)) => {
                let handing = handing_on(ask, lent, self.gone.clone());
                self.lending.insert(ask, handing);
            }
            Some(Askers::Ran(ran)) => {
                let handing = running_on((ask, machine), ran, self.of_runs.clone());
                self.running.insert(ask, handing);
            }
            Some(Askers::Entered(entered)) => {
                let handing = running_on((ask, machine), entered, self.of_runs.clone());
                self.entering.insert(ask, handing);
            }
            None => {}
        }
        self.next += 1;
        Ok(())
    }

    /// Lets the lend `ask` go at the link, as its reader hung up. One
    /// that ended meanwhile has nothing to let go.
    async fn unlend(
        &mut self,
        ask: u64,
        writing: &mut (impl AsyncWrite + Unpin),
    ) -> io::Result<()> {
        if self.lending.remove(&ask).is_some() {
            write(writing, &ToLink::Unlend { unlend: ask }).await?;
        }
        Ok(())
    }

    /// Tells the link what the asker of a run, or of a session's
    /// entries, did: took a piece, so the link says one more, or
    /// hung up, so the ask is let go there. One that ended or was
    /// let go meanwhile is told none.
    async fn of_run(
        &mut self,
        said: OfRun,
        writing: &mut (impl AsyncWrite + Unpin),
    ) -> io::Result<()> {
        match said {
            OfRun::Took(took) => {
                if self.running.contains_key(&took) || self.entering.contains_key(&took) {
                    write(writing, &ToLink::Took { took }).await?;
                }
            }
            OfRun::Gone(unrun) => {
                if self.running.remove(&unrun).is_some() || self.entering.remove(&unrun).is_some() {
                    write(writing, &ToLink::Unrun { unrun }).await?;
                }
            }
        }
        Ok(())
    }

    /// Takes a line the link wrote: an ask's answer, a piece of a
    /// lend or of a run, or what the other machine handed this one.
    /// A line that is none of these answers nothing.
    async fn heard(
        &mut self,
        line: &str,
        taking: &impl Fn(Hands) -> Reply,
        writing: &mut (impl AsyncWrite + Unpin),
    ) -> io::Result<()> {
        match serde_json::from_str(line) {
            Ok(FromLink::Answered(Answered { ask, reply })) => {
                // A lend, a run or a session's entries refused there
                // has nothing to hand on.
                if reply.is_err() {
                    self.lending.remove(&ask);
                    self.running.remove(&ask);
                    self.entering.remove(&ask);
                }
                // A machine that takes a build restarts on it, and its
                // link may drop before its answer crosses; one asked
                // to carry runs on, and its node listens for what
                // the carry starts here over a link made again. The
                // asker of either then hears that it was asked and
                // no answer came, as where this machine dialled, and
                // not that it refused. The other machine can say
                // these words itself, and gains nothing it wouldn't
                // by dropping its link.
                let unanswered =
                    self.run_on.remove(&ask) && reply.as_ref().is_err_and(|why| why == DROPPED);
                if let Some(answer) = self.unanswered.remove(&ask)
                    && !unanswered
                {
                    // The asker may have given up waiting; then
                    // nobody hears it.
                    let _ = answer.send(reply);
                }
            }
            Ok(FromLink::Lent { ask, lent }) => return self.lent(ask, lent, writing).await,
            Ok(FromLink::Ran { ask, ran }) => {
                return Self::said_of(&mut self.running, ask, ran, writing).await;
            }
            Ok(FromLink::Entered { ask, entered }) => {
                return Self::said_of(&mut self.entering, ask, entered, writing).await;
            }
            Ok(FromLink::Twice { twice }) => self.reaching.held_twice(twice),
            // Each reason is said once, as it changes, since the
            // same lend is handed again every ten minutes.
            Ok(FromLink::Hands { hands }) => match taking(hands) {
                Ok(_) => self.said_why = None,
                Err(why) if self.said_why.as_ref() == Some(&why) => {}
                Err(why) => {
                    said!(
                        "what {} handed this machine isn't taken: {why}",
                        self.machine
                    );
                    self.said_why = Some(why);
                }
            },
            Err(_) => {}
        }
        Ok(())
    }

    /// Hands a piece of the lend `ask` on to its reader. A reader
    /// that fell behind, or hung up, has its lend let go at the link;
    /// what it was handed ends short.
    async fn lent(
        &mut self,
        ask: u64,
        lent: Lent,
        writing: &mut (impl AsyncWrite + Unpin),
    ) -> io::Result<()> {
        let Some(handing) = self.lending.get(&ask) else {
            return Ok(());
        };
        let ends = matches!(lent, Lent::Done | Lent::Refused { .. });
        if handing.try_send(lent).is_ok() {
            if ends {
                self.lending.remove(&ask);
            }
            return Ok(());
        }
        self.lending.remove(&ask);
        write(writing, &ToLink::Unlend { unlend: ask }).await
    }

    /// Hands a piece of what the run `ask` says, or of what is said
    /// of the entries it asked, on to its asker, `saying` being the
    /// asks of its kind the link is saying. A link says no more of
    /// one than [`RUN_AHEAD`] pieces ahead of those taken, so no
    /// more than that many wait here to go on; one that writes a
    /// piece while that many wait has the ask let go there, and its
    /// asker hears that it was.
    async fn said_of<T: Crossed>(
        saying: &mut HashMap<u64, mpsc::Sender<T>>,
        ask: u64,
        piece: T,
        writing: &mut (impl AsyncWrite + Unpin),
    ) -> io::Result<()> {
        let Some(handing) = saying.get(&ask) else {
            return Ok(());
        };
        let ends = piece.last();
        if handing.try_send(piece).is_ok() {
            if ends {
                saying.remove(&ask);
            }
            return Ok(());
        }
        saying.remove(&ask);
        write(writing, &ToLink::Unrun { unrun: ask }).await
    }
}

/// Hands the pieces the link lends for `ask` on to `lent` as its reader
/// takes them, telling `gone` once that reader hangs up. Answers where
/// the node puts each piece, which holds [`STALLED_AFTER`] at most, so a
/// reader that stops reading never holds up the node's other asks.
fn handing_on(
    ask: u64,
    lent: mpsc::Sender<Lent>,
    gone: mpsc::UnboundedSender<u64>,
) -> mpsc::Sender<Lent> {
    let (handing, mut held) = mpsc::channel(STALLED_AFTER);
    tokio::spawn(async move {
        loop {
            tokio::select! {
                biased;
                piece = held.recv() => {
                    // None once the lend ended, or was let go.
                    let Some(piece) = piece else { return };
                    if lent.send(piece).await.is_err() {
                        break;
                    }
                }
                () = lent.closed() => break,
            }
        }
        // The connection may have closed; then there is nothing to let go.
        let _ = gone.send(ask);
    });
    handing
}

/// What becomes of a run the node handed a link, as its asker has it.
enum OfRun {
    /// Its asker took a piece of what it said.
    Took(u64),
    /// Its asker hung up.
    Gone(u64),
}

/// Hands the pieces the link says of the run `ask` asked of `machine`,
/// or of the entries it asked, on to `ran` as its asker takes them,
/// telling `told` each time one is taken, so the link says one more,
/// and once that asker hangs up. Answers where the node puts each
/// piece, which holds [`RUN_AHEAD`], all a link says ahead of what
/// was taken, so a reader that stops reading never holds up the
/// node's other asks. An asker whose ask is let go before it ended
/// hears so.
fn running_on<T: Crossed>(
    (ask, machine): (u64, &str),
    ran: mpsc::Sender<T>,
    told: mpsc::UnboundedSender<OfRun>,
) -> mpsc::Sender<T> {
    let (handing, mut held) = mpsc::channel::<T>(RUN_AHEAD);
    let let_go = T::let_go(machine);
    tokio::spawn(async move {
        loop {
            tokio::select! {
                biased;
                piece = held.recv() => {
                    // None once the run is let go: one that ended has
                    // said so by its last piece, and never comes here.
                    let Some(piece) = piece else {
                        let _ = ran.send(let_go).await;
                        return;
                    };
                    let ends = piece.last();
                    if ran.send(piece).await.is_err() {
                        break;
                    }
                    if ends {
                        return;
                    }
                    // The connection may have closed; then nobody counts.
                    let _ = told.send(OfRun::Took(ask));
                }
                () = ran.closed() => break,
            }
        }
        // The connection may have closed; then there is nothing to let go.
        let _ = told.send(OfRun::Gone(ask));
    });
    handing
}

/// A link's asking of its node, until it is dropped, and what it
/// last knew of whether a node is there.
pub(super) struct Carrying(tokio::task::JoinHandle<()>, watch::Receiver<Node>);

impl Carrying {
    /// What this asking last knew of the node ([`Node`]), which a
    /// start held for a node away waits on
    /// ([`super::node_away::Away`]).
    pub(super) fn node(&self) -> watch::Receiver<Node> {
        self.1.clone()
    }
}

impl Drop for Carrying {
    fn drop(&mut self) {
        self.0.abort();
    }
}

/// What this machine's node at `node` asks of `machine`, for a link
/// `machine` dialled: asked of the node over its socket for as long as
/// what this answers is held, and asked again whenever the node can't be
/// reached, as while it restarts. `copies` is whether this end was
/// started with the word that `machine` keeps copies of the quests
/// shared with it, said to the node each time it is asked. The last it answers hears once the node
/// first takes the asks, or the first asking fails: a node that can't be
/// reached places no start to miss them. What `machine` last `handed`
/// this one goes to the node each time it reaches it, and again as it
/// changes. What it answers says each time a node answers the asking
/// and since when none does ([`Carrying::node`]).
///
/// The log is told once that the node went away, where an asking
/// after the one that first found none finds none still, and once
/// that it answers again, with how long none did, where it was told
/// the first: this end's lines go to the log of the machine that
/// dialled it, which otherwise reads nothing of a node that started
/// again under a link that stands. A node back by the asking after
/// the one that found none, [`ASKED_AGAIN_AFTER`] on, is said nothing
/// of, as one that never went. A link no node has answered yet is
/// told of in words of its own, that none answers it yet and then
/// that one does: its node didn't go and come back, and the machine
/// that dialled reads these lines to tell a node started again from
/// one that was never there (our council 000060: F2, F9, F12).
pub(super) fn from_node(
    node: PathBuf,
    (machine, copies): (&str, bool),
    (mut handed, mut twice): (watch::Receiver<Option<Hands>>, watch::Receiver<Vec<String>>),
) -> (
    mpsc::UnboundedReceiver<Ask>,
    Carrying,
    oneshot::Receiver<()>,
) {
    let (asks, asked) = mpsc::unbounded_channel();
    let (taken, first_taken) = oneshot::channel();
    let (took, taking) = watch::channel(Node::default());
    let machine = machine.to_owned();
    let task = tokio::spawn(async move {
        let mut said = None;
        let mut taken = (Some(taken), took);
        let mut wait = ASKED_AGAIN_AFTER;
        loop {
            // Each new reason is said once, so a node that stays away for
            // long fills no log.
            let handing = (&mut handed, &mut twice);
            let carried = carry(&node, (&machine, copies), &asks, &mut taken, handing).await;
            if let Some(first) = taken.0.take() {
                let _ = first.send(());
            }
            wait = asked_again_after(wait, &carried);
            if !refused(&carried) {
                // The node hung up or none answered: away from now,
                // unless it was already.
                let now = tokio::time::Instant::now();
                let noticed = taken.1.send_if_modified(|node| {
                    let noticed = node.away.is_none();
                    node.away.get_or_insert(now);
                    noticed
                });
                // Away at the asking before this one too: said once
                // for each going, and never of a node back by the
                // next asking.
                if !noticed {
                    node_away_still(&taken.1, &machine);
                }
            }
            if let Err(error) = carried {
                let why = error.to_string();
                if said.as_ref() != Some(&why) {
                    said!("mycelium: this link can't carry its node's asks of {machine}: {why}");
                    said = Some(why);
                }
            }
            tokio::time::sleep(wait).await;
        }
    });
    (asked, Carrying(task, taking), first_taken)
}

/// What a link of this build says to its node as it connects: that
/// it carries its asks of `machine`, each kind added since the first
/// links among them, and whether its end was started with the word
/// that `machine` keeps `copies` of the quests shared with it.
fn carries(machine: &str, copies: bool) -> Request {
    Request::Carry {
        machine: machine.to_owned(),
        reopens: true,
        hyphae: true,
        senses: true,
        runs: true,
        takes: true,
        stood: true,
        stays: true,
        held: true,
        beside: true,
        braked: true,
        copies,
        unbegun: true,
        weighs: true,
        stands: true,
        stops: true,
        starts_of: true,
        entries: true,
    }
}

/// Tells the log, where it wasn't told since a node last answered,
/// that the node this link asks for `machine` is away
/// ([`from_node`]): that it went away, or, of a link no node has
/// answered yet, that none answers it, since a link begun while
/// its node was down saw none go. Whatever waits on the node is
/// told nothing by it.
fn node_away_still(taken: &watch::Sender<Node>, machine: &str) {
    let was = *taken.borrow();
    if was.told_away {
        return;
    }
    if was.answered == 0 {
        said!(
            "mycelium: this link carries its node's asks of {machine}, and no node answers \
             it yet"
        );
    } else {
        said!("mycelium: this link carries its node's asks of {machine}, and its node went away");
    }
    taken.send_if_modified(|node| {
        node.told_away = true;
        false
    });
}

/// Counts in `taken` that a node answered this link's asking of what
/// it asks of `machine`, and tells the log first that one answers
/// again, or of the first to answer that one does, with how long
/// none did, where it was told none was there ([`node_away_still`]):
/// whatever reads the count reads a log that already holds the line.
fn node_answered(taken: &watch::Sender<Node>, machine: &str) {
    let was = *taken.borrow();
    if was.told_away
        && let Some(since) = was.away
    {
        let ms = since.elapsed().as_millis();
        if was.answered == 0 {
            said!(
                "mycelium: this link carries its node's asks of {machine}, and a node answers \
                 it, after {ms} ms"
            );
        } else {
            said!(
                "mycelium: this link carries its node's asks of {machine}, and its node \
                 answers again, after {ms} ms"
            );
        }
    }
    taken.send_modify(|node| {
        node.answered += 1;
        node.away = None;
        node.told_away = false;
    });
}

/// Says to a node that has just taken this link's asks what `machine`
/// last `handed` this one and the sessions held twice, where there are
/// any: a node that started again holds neither until it hears.
async fn say_held(
    writing: &mut (impl AsyncWrite + Unpin),
    handed: &mut watch::Receiver<Option<Hands>>,
    twice: &mut watch::Receiver<Vec<String>>,
) -> io::Result<()> {
    let held = handed.borrow_and_update().clone();
    if let Some(hands) = held {
        write(writing, &FromLink::Hands { hands }).await?;
    }
    let held = twice.borrow_and_update().clone();
    if !held.is_empty() {
        write(writing, &FromLink::Twice { twice: held }).await?;
    }
    Ok(())
}

/// Asks the node at `node` for what it asks of `machine`, sending each to
/// the link through `asks` and each answer back, until the node hangs up,
/// telling `taken`, if it is still there, once the node takes them. What
/// `machine` last `handed` this one goes to the node as it takes them,
/// so a node that started again holds it anew, and again each time it
/// changes, the last alone, so an older lend never follows a newer one;
/// the sessions held twice go likewise. Where the log was told the
/// node went away it is told, as a node answers, that one does again
/// and how long none did ([`node_answered`]).
async fn carry(
    node: &Path,
    (machine, copies): (&str, bool),
    asks: &mpsc::UnboundedSender<Ask>,
    taken: &mut (Option<oneshot::Sender<()>>, watch::Sender<Node>),
    (handed, twice): (
        &mut watch::Receiver<Option<Hands>>,
        &mut watch::Receiver<Vec<String>>,
    ),
) -> io::Result<()> {
    let (reading, mut writing) = UnixStream::connect(node).await?.into_split();
    let mut lines = BufReader::new(reading).lines();
    write(&mut writing, &carries(machine, copies)).await?;
    let first = tokio::time::timeout(ANSWERED_WITHIN, lines.next_line())
        .await
        .map_err(|_| io::Error::new(io::ErrorKind::TimedOut, "the node didn't answer"))??
        .ok_or_else(|| io::Error::other("the node hung up"))?;
    // Counted whatever it answered, so a start held while the node
    // was away hears that one is back: a start goes to the node over
    // a connection of its own, whether or not the node lets this
    // link carry.
    node_answered(&taken.1, machine);
    match serde_json::from_str::<Reply>(&first) {
        Ok(Ok(Response::Carrying)) => {
            if let Some(first) = taken.0.take() {
                // A link that no longer waits for it has nothing to hear.
                let _ = first.send(());
            }
        }
        Ok(Err(why)) => return Err(io::Error::other(Refused(why))),
        _ => return Err(io::Error::other(format!("the node answered {first}"))),
    }
    say_held(&mut writing, handed, twice).await?;
    // The node's lines are read apart from this end's writing, so a write
    // the node is slow to take never stops what the node writes being
    // read: a lend handed over while another's pieces stream back would
    // otherwise leave both ends writing to a full socket, for ever.
    let (heard, mut hearing) = mpsc::unbounded_channel();
    let mut listening = JoinSet::new();
    listening.spawn(async move {
        loop {
            let line = lines.next_line().await;
            let ended = !matches!(line, Ok(Some(_)));
            if heard.send(line).is_err() || ended {
                return;
            }
        }
    });
    let mut answering = JoinSet::new();
    let (lending, mut lent) = mpsc::channel(BACKLOG);
    let (running, mut ran) = mpsc::channel(crate::run::BACKLOG);
    let (entering, mut entered) = mpsc::channel(crate::run::BACKLOG);
    let mut readers = Readers {
        reading: JoinSet::new(),
        lends: HashMap::new(),
        runs: HashMap::new(),
        lending,
        running,
        entering,
    };
    loop {
        tokio::select! {
            line = hearing.recv() => {
                let Some(Some(line)) = line.transpose()? else { return Ok(()) };
                let said = serde_json::from_str(&line)
                    .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
                let Some(Handed { ask, asked, within }) = readers.told(said) else { continue };
                let (asked, pieces) = asked.asked();
                let (answer, answered) = oneshot::channel();
                let asking = Ask::waited_on(asked, answer, within);
                if asks.send(asking).is_err() {
                    // The link has ended, and its asking ends with it.
                    return Ok(());
                }
                readers.read(ask, pieces);
                answering.spawn(async move {
                    let reply = answered
                        .await
                        .unwrap_or_else(|_| Err(DROPPED.to_owned()));
                    Answered { ask, reply }
                });
            }
            Some(answered) = answering.join_next() => {
                let answered = FromLink::Answered(answered.map_err(io::Error::other)?);
                write(&mut writing, &answered).await?;
            }
            Some((ask, piece)) = lent.recv() => match piece {
                Some(lent) => write(&mut writing, &FromLink::Lent { ask, lent }).await?,
                None => {
                    readers.lends.remove(&ask);
                }
            },
            Some((ask, piece)) = ran.recv() => match piece {
                Some(ran) => write(&mut writing, &FromLink::Ran { ask, ran }).await?,
                None => {
                    readers.runs.remove(&ask);
                }
            },
            Some((ask, piece)) = entered.recv() => match piece {
                Some(entered) => write(&mut writing, &FromLink::Entered { ask, entered }).await?,
                None => {
                    readers.runs.remove(&ask);
                }
            },
            // A reading that ended, or was let go, has nothing more.
            Some(_) = readers.reading.join_next() => {}
            // Ended once the link drops what it was handed, as it ends.
            Ok(()) = handed.changed() => {
                let held = handed.borrow_and_update().clone();
                if let Some(hands) = held {
                    write(&mut writing, &FromLink::Hands { hands }).await?;
                }
            }
            // The last set alone, as it changes.
            Ok(()) = twice.changed() => {
                let held = twice.borrow_and_update().clone();
                write(&mut writing, &FromLink::Twice { twice: held }).await?;
            }
        }
    }
}

/// A link's reading, for its node, of what each lend, each run and
/// each ask for a session's entries its node handed it answers: each
/// ends as the node hangs up.
struct Readers {
    reading: JoinSet<()>,
    lends: HashMap<u64, AbortHandle>,
    /// The reading of each run, and of each ask for a session's
    /// entries, with where the node's word that its asker took a
    /// piece goes.
    runs: HashMap<u64, (AbortHandle, mpsc::Sender<()>)>,
    lending: mpsc::Sender<(u64, Option<Lent>)>,
    running: mpsc::Sender<(u64, Option<Ran>)>,
    entering: mpsc::Sender<(u64, Option<Entered>)>,
}

impl Readers {
    /// The ask the node handed as `said`, or none where it said of a
    /// lend, a run or a session's entries handed before that it is
    /// let go, which dropping its reader does there, or that the
    /// asker of a run or of entries took a piece, so one more is
    /// said.
    fn told(&mut self, said: ToLink) -> Option<Handed> {
        match said {
            ToLink::Handed(handed) => return Some(*handed),
            ToLink::Unlend { unlend } => {
                if let Some(reader) = self.lends.remove(&unlend) {
                    reader.abort();
                }
            }
            ToLink::Unrun { unrun } => {
                if let Some((reader, _)) = self.runs.remove(&unrun) {
                    reader.abort();
                }
            }
            ToLink::Took { took } => {
                // More taken than were said counts for nothing.
                if let Some((_, taken)) = self.runs.get(&took) {
                    let _ = taken.try_send(());
                }
            }
        }
        None
    }

    /// Reads what the lend, the run or the ask for a session's
    /// entries handed as `ask` answers, for the node. The reading of
    /// a run or of entries may say [`RUN_AHEAD`] pieces before the
    /// node says any was taken.
    fn read(&mut self, ask: u64, pieces: Option<Pieces>) {
        match pieces {
            Some(Pieces::Lent(answers)) => {
                let reading = read_lend(ask, answers, self.lending.clone());
                self.lends.insert(ask, self.reading.spawn(reading));
            }
            Some(Pieces::Ran(said)) => self.read_paced(ask, said, self.running.clone()),
            Some(Pieces::Entered(said)) => self.read_paced(ask, said, self.entering.clone()),
            None => {}
        }
    }

    /// Reads what the run handed as `ask` says, or what is said of
    /// the entries it asked, for the node through `saying`, no more
    /// than [`RUN_AHEAD`] pieces ahead of those the node says were
    /// taken. The two are kept as one, since an ask is one or the
    /// other and the node's words of it are the same.
    fn read_paced<T: super::Piece>(
        &mut self,
        ask: u64,
        said: mpsc::Receiver<T>,
        saying: mpsc::Sender<(u64, Option<T>)>,
    ) {
        let (taken, took) = mpsc::channel(RUN_AHEAD);
        for _ in 0..RUN_AHEAD {
            // It holds that many, so each goes in.
            let _ = taken.try_send(());
        }
        let reading = read_run(ask, said, saying, took);
        self.runs.insert(ask, (self.reading.spawn(reading), taken));
    }
}

/// Hands each piece the link lends for `ask` to `lending`, a line each
/// for the node, waiting while the node's connection is behind, then that
/// the lend ended.
async fn read_lend(
    ask: u64,
    mut answers: mpsc::Receiver<Lent>,
    lending: mpsc::Sender<(u64, Option<Lent>)>,
) {
    while let Some(piece) = answers.recv().await {
        if lending.send((ask, Some(piece))).await.is_err() {
            return;
        }
    }
    // The connection may have closed; then nobody needs telling.
    let _ = lending.send((ask, None)).await;
}

/// Hands each piece the link's end says of the run `ask`, or of the
/// entries it asked, to `running`, a line each for the node, waiting
/// while the node's connection is behind, and no more than
/// [`RUN_AHEAD`] ahead of those the node said its asker `took`; then
/// that it ended.
async fn read_run<T: super::Piece>(
    ask: u64,
    mut said: mpsc::Receiver<T>,
    running: mpsc::Sender<(u64, Option<T>)>,
    mut took: mpsc::Receiver<()>,
) {
    // None once the run is let go, and this reading with it.
    while took.recv().await.is_some() {
        let Some(piece) = said.recv().await else {
            break;
        };
        let ends = piece.last();
        if running.send((ask, Some(piece))).await.is_err() {
            return;
        }
        if ends {
            break;
        }
    }
    // The connection may have closed; then nobody needs telling.
    let _ = running.send((ask, None)).await;
}

/// Writes `said` as one JSON line, in a single write so no reader sees part
/// of it.
async fn write(writing: &mut (impl AsyncWrite + Unpin), said: &impl Serialize) -> io::Result<()> {
    let mut line = serde_json::to_string(said).map_err(io::Error::other)?;
    line.push('\n');
    writing.write_all(line.as_bytes()).await
}

#[cfg(test)]
mod tests {
    use std::pin::Pin;
    use std::sync::{Arc, OnceLock};
    use std::task::{Context, Poll};

    use serde_json::json;
    use tokio::io::{DuplexStream, ReadHalf, WriteHalf};

    use crate::wire::{Entered, Entries};

    use super::*;

    /// A take of a build of mycelium, as it is asked and as the node
    /// hands a link it: the take, and the line.
    fn take_handed() -> (crate::take::Take, Value) {
        let take = crate::take::Take {
            kind: crate::take::Kind::Mycelium,
            path: "/nix/store/abc-mycelium".into(),
            onward: crate::take::Onward::No,
            named: false,
        };
        let asked = json!({"kind": "mycelium", "path": "/nix/store/abc-mycelium"});
        (take, json!({"ask": 0, "asked": {"Take": asked}}))
    }

    /// How a machine answers a take it took.
    fn took() -> Response {
        Response::Taken(
            json!({"kind": "mycelium", "path": "/nix/store/abc-mycelium", "ended": "took"}),
        )
    }

    /// What a link said it carries that is older than a take, and than
    /// nothing else.
    fn older_than_a_take() -> Carries {
        older_than(&[Newer::Take])
    }

    /// What `asked` is as it crosses the node's socket to a link, if
    /// it can be said.
    fn crossing(asked: Asked) -> Option<Value> {
        serde_json::to_value(Carried::of(asked).0).ok()
    }

    // KP0L6A 14210c57, Toward (1), 6 December 2026: of two rooms only
    // one dials, and a take went only to the machine this one dialled,
    // so a build proved on the room the other dialled reached no room.
    // A take crosses the node's socket to a link the other machine
    // dialled, as each ask it carries does.
    #[tokio::test]
    async fn a_take_a_node_asks_crosses_to_a_dialled_link_and_its_answer_comes_back() {
        let asks = Asks::default();
        let mut link = Link::carried_by(&asks).await;
        let (take, handed) = take_handed();
        let mut asking = std::pin::pin!(asks.take("tern", take));
        let crossed = tokio::select! {
            biased;
            crossed = link.heard() => crossed,
            reply = &mut asking => panic!("the link was handed nothing: {reply:?}"),
        };
        assert_eq!(
            serde_json::from_str::<Value>(&crossed).ok(),
            Some(handed),
            "the build's kind and path cross as they were asked"
        );
        let reply = Ok(took());
        link.say(&FromLink::Answered(Answered { ask: 0, reply }))
            .await;
        let answered = tokio::time::timeout(PATIENCE, asking).await;
        assert_eq!(
            answered.map(|answered| answered.map_err(|unsent| unsent.why)),
            Ok(Ok(Ok(took()))),
            "what the link answers is the node's answer"
        );
    }

    // Our council 000126: a room beside this one takes a build from
    // this one only where this one's node says it proved the build
    // and passes it on, and of two rooms only one dials. The word
    // crosses the node's socket to a link the other machine dialled,
    // whose end asks the take as one passed on. A take a client
    // asked says nothing of it, as before, so an older end reads it.
    #[test]
    fn a_take_crosses_to_a_dialled_link_as_passed_on_only_where_its_node_said_so() {
        let asked = take_handed().1["asked"].clone();
        let mut passed = asked.clone();
        passed["Take"]["passed"] = json!(true);
        // What the link's end is asked, said again as it would cross.
        let asked_as = |line: &Value| {
            let carried = serde_json::from_value::<Carried>(line.clone()).ok()?;
            crossing(carried.asked().0)
        };
        assert_eq!(
            asked_as(&passed),
            Some(passed.clone()),
            "a take its node passes on is asked as one passed on"
        );
        assert_eq!(
            asked_as(&asked),
            Some(asked.clone()),
            "one a client asked says nothing of it"
        );
        passed["Take"]["passed"] = json!(false);
        assert_eq!(
            asked_as(&passed),
            Some(asked),
            "and one said not to be passed on is asked as a client's"
        );
    }

    // KP0L6A ae8eebc8, 6 December 2026: a take that asks for its
    // build to go onward says so as it crosses the node's socket to a
    // link the other machine dialled, passed on or asked by a client,
    // and one that asks for none says nothing, as before the word.
    // Our council 000150 (F6, F28), 7 December 2026: tried with the
    // words this build's node hands a link, every room in so many
    // words and the rooms named, where it was tried with the bare word
    // that node never hands on.
    #[test]
    fn a_take_crosses_to_a_dialled_link_as_going_onward_only_where_it_was_asked_so() {
        let asked = take_handed().1["asked"].clone();
        let asked_as = |line: &Value| {
            let carried = serde_json::from_value::<Carried>(line.clone()).ok()?;
            crossing(carried.asked().0)
        };
        let mut onward = asked.clone();
        onward["Take"]["onward"] = json!(true);
        onward["Take"]["to_all"] = json!(true);
        assert_eq!(
            asked_as(&onward),
            Some(onward.clone()),
            "a take a client asked onward to every room is asked so"
        );
        onward["Take"]["passed"] = json!(true);
        assert_eq!(
            asked_as(&onward),
            Some(onward.clone()),
            "and so is one its node passes on"
        );
        let mut named = asked.clone();
        named["Take"]["to"] = json!(["osprey", "wren"]);
        for passed in [false, true] {
            let mut said = named.clone();
            if passed {
                said["Take"]["passed"] = json!(true);
            }
            assert_eq!(
                asked_as(&said),
                Some(said.clone()),
                "one that names its rooms crosses with them and no bare word, passed on or \
                 not ({passed})"
            );
        }
        onward["Take"]["passed"] = json!(false);
        onward["Take"]["onward"] = json!(false);
        onward["Take"]["to_all"] = json!(false);
        assert_eq!(
            asked_as(&onward),
            Some(asked),
            "one said not to go onward is asked as a take of the one machine"
        );
    }

    #[tokio::test]
    async fn a_dialled_link_says_it_carries_a_take_and_asks_what_its_node_hands_it() {
        let folder = tempfile::tempdir().expect("a folder");
        let path = folder.path().join("node.sock");
        let listener = tokio::net::UnixListener::bind(&path).expect("the node binds");
        let (asks, mut asked) = mpsc::unbounded_channel();
        let linking = tokio::spawn(async move {
            let (taken, _first_taken) = oneshot::channel();
            carry(
                &path,
                ("tern", false),
                &asks,
                &mut (Some(taken), watch::channel(Node::default()).0),
                (
                    &mut watch::channel(None).1,
                    &mut watch::channel(Vec::new()).1,
                ),
            )
            .await
        });
        let (stream, _) = listener.accept().await.expect("the link asks its node");
        let (reading, mut writing) = stream.into_split();
        let mut node = BufReader::new(reading).lines();
        let first = node.next_line().await.expect("it asks").expect("a line");
        let said: Value = serde_json::from_str(&first).expect("a line of JSON");
        assert_eq!(
            (&said["Carry"]["machine"], &said["Carry"]["takes"]),
            (&json!("tern"), &json!(true)),
            "the link says it carries a take for tern: {first}"
        );
        // Council 000164 (F23): and that its end asks how a take went
        // only of an end something held to its name, which a link
        // must say to be handed that ask at all.
        assert_eq!(
            said["Carry"]["held"],
            json!(true),
            "the link says its end holds that ask: {first}"
        );
        // Council 000167 (F10): and that its end holds a take its
        // node says was asked by name to a room beside it, which a
        // link must say to be handed one at all.
        assert_eq!(
            said["Carry"]["beside"],
            json!(true),
            "the link says its end holds a take asked by name: {first}"
        );
        write(&mut writing, &Reply::Ok(Response::Carrying))
            .await
            .expect("the node answers");
        let (take, handed) = take_handed();
        write(&mut writing, &handed)
            .await
            .expect("the node hands it");
        // A link that can't read the line ends its connection on it.
        let asked = tokio::time::timeout(PATIENCE, asked.recv()).await;
        let Ok(Some(Ask {
            asked, answer: to, ..
        })) = asked
        else {
            panic!("the link couldn't read a take");
        };
        assert!(
            matches!(&asked, Asked::Take(asked) if asked.kind == take.kind && asked.path == take.path),
            "the link is asked what its node handed it, word for word"
        );
        to.send(Ok(took())).expect("the link answers");
        let line = tokio::time::timeout(PATIENCE, node.next_line())
            .await
            .expect("the link says it in time")
            .expect("its connection holds")
            .expect("a line");
        assert!(
            matches!(
                serde_json::from_str::<FromLink>(&line),
                Ok(FromLink::Answered(Answered { ask: 0, reply })) if reply == Ok(took())
            ),
            "the node hears what the other machine answered: {line}"
        );
        linking.abort();
    }

    // The machine asked to take a build restarts on it, and where it
    // dialled this one its end of the link runs inside the node that
    // restarts, so the link may drop before its answer crosses. The
    // link here then answers that the link dropped, which reads as a
    // refusal. The asker of a take hears that no answer came, as it
    // does where this machine dialled, so it waits on the machine's
    // `taken` fact ([`crate::take::asked::outcome`]).
    #[tokio::test]
    async fn a_take_whose_link_dropped_before_it_answered_is_unanswered_and_not_refused() {
        let asks = Asks::default();
        let mut link = Link::carried_by(&asks).await;
        let dropped = || Err("the link dropped before it answered".to_owned());
        let mut asking = std::pin::pin!(asks.take("tern", take_handed().0));
        let crossed = tokio::select! {
            biased;
            crossed = link.heard() => crossed,
            reply = &mut asking => panic!("the link was handed nothing: {reply:?}"),
        };
        assert!(crossed.contains("\"Take\""), "the take crosses: {crossed}");
        let reply = dropped();
        link.say(&FromLink::Answered(Answered { ask: 0, reply }))
            .await;
        assert_eq!(
            tokio::time::timeout(PATIENCE, asking).await,
            Ok(Err(super::super::starts::Unsent {
                why: "the link to tern dropped before it answered".to_owned(),
                sent: true,
            })),
            "its asker hears that tern was asked and that no answer came"
        );
        // Only a dropped link is no answer: what tern refused a take
        // for is its asker's answer, word for word.
        let refused = || Err("tern takes no build for a worker".to_owned());
        let mut asking = std::pin::pin!(asks.take("tern", take_handed().0));
        let crossed = tokio::select! {
            biased;
            crossed = link.heard() => crossed,
            reply = &mut asking => panic!("the link was handed nothing: {reply:?}"),
        };
        assert!(crossed.contains("\"Take\""), "the take crosses: {crossed}");
        let reply = refused();
        link.say(&FromLink::Answered(Answered { ask: 1, reply }))
            .await;
        assert_eq!(
            tokio::time::timeout(PATIENCE, asking).await,
            Ok(Ok(refused())),
            "a take tern refused is refused in tern's words"
        );
        // A start hears it as the link said it, as before.
        let starting = {
            let asks = asks.clone();
            tokio::spawn(async move { asks.ask("tern", reopening()).await })
        };
        let crossed = link.heard().await;
        assert!(crossed.contains("\"Start\""), "a start crosses: {crossed}");
        let reply = dropped();
        link.say(&FromLink::Answered(Answered { ask: 2, reply }))
            .await;
        assert_eq!(
            tokio::time::timeout(PATIENCE, starting)
                .await
                .map(|joined| joined.expect("the asker runs")),
            Ok(Ok(dropped())),
            "what a link answers any other ask is its asker's answer"
        );
    }

    // KP0L6A's c182d189, 8 December 2026: where the other machine
    // dialled, a carry whose link dropped unanswered came back to
    // the node as the link's answer, which reads as a refusal, so
    // the node ended what its carry back had listed and a link made
    // again let no arrival (#1809). The asker of a carry hears that
    // no answer came, as it does where this machine dialled.
    #[tokio::test]
    async fn a_carry_whose_link_dropped_before_it_answered_is_unanswered_and_not_refused() {
        const QUEST: &str = "QEST-20261115-HARBOR";
        let asks = Asks::default();
        let mut link = Link::carried_by(&asks).await;
        let dropped = || Err("the link dropped before it answered".to_owned());
        let unanswered = || super::super::starts::Unsent {
            why: "the link to tern dropped before it answered".to_owned(),
            sent: true,
        };
        let back = || Homing {
            sessions: ["s-harbour".to_owned()].into_iter().collect(),
            ..Homing::default()
        };
        let mut asking = std::pin::pin!(asks.carry_back("tern", QUEST, "skiff", back()));
        let crossed = tokio::select! {
            biased;
            crossed = link.heard() => crossed,
            reply = &mut asking => panic!("the link was handed nothing: {reply:?}"),
        };
        assert!(
            crossed.contains("\"Carry\""),
            "the carry crosses: {crossed}"
        );
        let reply = dropped();
        link.say(&FromLink::Answered(Answered { ask: 0, reply }))
            .await;
        assert_eq!(
            tokio::time::timeout(PATIENCE, asking).await,
            Ok(Err(unanswered())),
            "the asker of a carry back hears that tern was asked and that no answer came"
        );
        let mut asking = std::pin::pin!(asks.carry("tern", QUEST, "osprey", true));
        let crossed = tokio::select! {
            biased;
            crossed = link.heard() => crossed,
            reply = &mut asking => panic!("the link was handed nothing: {reply:?}"),
        };
        assert!(
            crossed.contains("\"Carry\""),
            "the carry crosses: {crossed}"
        );
        let reply = dropped();
        link.say(&FromLink::Answered(Answered { ask: 1, reply }))
            .await;
        assert_eq!(
            tokio::time::timeout(PATIENCE, asking).await,
            Ok(Err(unanswered())),
            "and so does the asker of a carry to another machine"
        );
        // Only a dropped link is no answer: what tern refused a carry
        // for is its asker's answer, word for word.
        let refused = || Err(format!("{QUEST} wasn't carried to skiff: tern said no"));
        let mut asking = std::pin::pin!(asks.carry_back("tern", QUEST, "skiff", back()));
        let crossed = tokio::select! {
            biased;
            crossed = link.heard() => crossed,
            reply = &mut asking => panic!("the link was handed nothing: {reply:?}"),
        };
        assert!(
            crossed.contains("\"Carry\""),
            "the carry crosses: {crossed}"
        );
        let reply = refused();
        link.say(&FromLink::Answered(Answered { ask: 2, reply }))
            .await;
        assert_eq!(
            tokio::time::timeout(PATIENCE, asking).await,
            Ok(Ok(refused())),
            "a carry tern refused is refused in tern's words"
        );
    }

    // A link process older than a carried take can't read one and would
    // end its connection on it, with every ask and lend it carries, so
    // its node hands one only to a link that says it carries them.
    #[tokio::test]
    async fn a_link_that_doesnt_say_it_carries_a_take_is_handed_none() {
        let said = json!({"Carry": {"machine": "kestrel", "runs": true}}).to_string();
        let read = serde_json::from_str::<Request>(&said).expect("an older link's carry reads");
        assert_eq!(
            serde_json::to_value(&read).expect("a carry is said")["Carry"]["takes"],
            json!(false),
            "a link that doesn't say it carries one carries none: {said}"
        );
        let asks = Asks::default();
        let (node_end, link_end) = tokio::io::duplex(4096);
        let (reading, writing) = tokio::io::split(node_end);
        let older = older_than_a_take();
        let carrying = tokio::spawn({
            let asks = asks.clone();
            async move {
                to_link(
                    &asks,
                    ("kestrel", older),
                    BufReader::new(reading).lines(),
                    writing,
                    |_| Err("this node takes nothing handed".to_owned()),
                )
                .await;
            }
        });
        let mut link = BufReader::new(link_end).lines();
        assert!(
            link.next_line().await.is_ok_and(|said| said.is_some()),
            "the link is told it carries"
        );
        let asking = asks.take("kestrel", take_handed().0);
        let answered = tokio::time::timeout(PATIENCE, asking).await;
        assert_eq!(
            answered.map(|answered| answered.map_err(|unsent| unsent.why)),
            Ok(Ok(Err(
                "kestrel's link here is too old to carry a take".to_owned()
            ))),
            "its asker is told why, and the link is written nothing"
        );
        // The next line the link reads is the start handed after it,
        // under the first number: nothing of the take was written.
        let started = tokio::spawn({
            let asks = asks.clone();
            async move { asks.ask("kestrel", reopening()).await }
        });
        let handed = tokio::time::timeout(PATIENCE, link.next_line())
            .await
            .expect("the link is handed the start in time")
            .expect("the link reads on")
            .expect("a start is handed on");
        assert!(
            handed.contains("\"ask\":0") && handed.contains("\"Start\""),
            "a take was never handed on: {handed}"
        );
        started.abort();
        carrying.abort();
    }

    // Councils 000186 (F6) and 000188 (F2, F10), 7 December 2026: a
    // node hands a build it passes on to a link that says no newer
    // word than that it carries takes, as a link process from before
    // a take by name does.
    #[tokio::test]
    async fn a_node_hands_a_build_it_passes_on_to_a_link_from_before_a_take_by_name() {
        let asks = Asks::default();
        let (node_end, link_end) = tokio::io::duplex(4096);
        let (reading, writing) = tokio::io::split(node_end);
        let before = Carries::of(
            [
                Newer::Reopening,
                Newer::Hypha,
                Newer::Senses,
                Newer::Run,
                Newer::Take,
            ]
            .map(|kind| (kind, true)),
        );
        let carrying = tokio::spawn({
            let asks = asks.clone();
            async move {
                to_link(
                    &asks,
                    ("kestrel", before),
                    BufReader::new(reading).lines(),
                    writing,
                    |_| Err("this node takes nothing handed".to_owned()),
                )
                .await;
            }
        });
        let mut link = BufReader::new(link_end).lines();
        assert!(
            tokio::time::timeout(PATIENCE, link.next_line())
                .await
                .expect("in time")
                .is_ok_and(|said| said.is_some()),
            "the link is told it carries"
        );
        let passing = tokio::spawn({
            let asks = asks.clone();
            async move { asks.pass("kestrel", take_handed().0).await }
        });
        let handed = tokio::time::timeout(PATIENCE, link.next_line())
            .await
            .expect("the link is handed the build in time")
            .expect("the link reads on")
            .expect("a take is handed on");
        let handed: Value = serde_json::from_str(&handed).expect("a line of JSON");
        assert_eq!(
            handed.pointer("/asked/Take/passed"),
            Some(&json!(true)),
            "the build is handed it, said as passed on: {handed}"
        );
        passing.abort();
        carrying.abort();
    }

    // Council 000186 (F1), 7 December 2026: the hold of a take by
    // name to an end that says it holds one is the asking link's
    // own, and a link runs apart from its node, so one from before
    // that hold was still handed such a take by its newer node and
    // sent it to any room beside. A link says its end holds so, and
    // a node hands a take by name to no link that doesn't.
    #[tokio::test]
    async fn a_node_hands_a_build_asked_by_name_only_to_a_link_that_asks_an_end_that_holds_it() {
        let asks = Asks::default();
        let (node_end, link_end) = tokio::io::duplex(4096);
        let (reading, writing) = tokio::io::split(node_end);
        // Every word a link said before this one.
        let before = Carries::of(
            [
                Newer::Reopening,
                Newer::Hypha,
                Newer::Senses,
                Newer::Run,
                Newer::Take,
                Newer::Stood,
                Newer::Stays,
                Newer::Held,
                Newer::Beside,
            ]
            .map(|kind| (kind, true)),
        );
        let carrying = tokio::spawn({
            let asks = asks.clone();
            async move {
                to_link(
                    &asks,
                    ("kestrel", before),
                    BufReader::new(reading).lines(),
                    writing,
                    |_| Err("this node takes nothing handed".to_owned()),
                )
                .await;
            }
        });
        let mut link = BufReader::new(link_end).lines();
        assert!(
            tokio::time::timeout(PATIENCE, link.next_line())
                .await
                .expect("in time")
                .is_ok_and(|said| said.is_some()),
            "the link is told it carries"
        );
        let rooms = ["kestrel", "wren"].map(str::to_owned);
        let by_name = crate::take::Take {
            onward: crate::take::Onward::To(rooms.into()),
            named: true,
            ..take_handed().0
        };
        let answered = tokio::time::timeout(PATIENCE, async {
            tokio::select! {
                biased;
                handed = link.next_line() => panic!("the link was handed it: {handed:?}"),
                answered = asks.take("kestrel", by_name) => {
                    answered.map_err(|unsent| unsent.why)
                }
            }
        })
        .await;
        let too_old = "kestrel's link here is too old to be handed a build asked of it by name: \
                       its end would ask one of a room that doesn't say it holds it. It \
                       runs the build this machine's way in started it as when kestrel \
                       dialled, and is renewed as kestrel dials again once that way in \
                       starts a newer build";
        assert_eq!(
            answered,
            Ok(Ok(Err(too_old.to_owned()))),
            "its asker is told why, and the link is written nothing"
        );
        // That PROTOCOL.md says the refusal as the node does (council
        // 000191, F6) is a test of tests/written.rs, by the words
        // both take from [`super::super::too_old`].
        // Any other take is handed to it as before.
        let taking = tokio::spawn({
            let asks = asks.clone();
            async move { asks.take("kestrel", take_handed().0).await }
        });
        let handed = tokio::time::timeout(PATIENCE, link.next_line())
            .await
            .expect("the link is handed the take in time")
            .expect("the link reads on")
            .expect("a take is handed on");
        // The next line it reads is that take: the one by name, which
        // names its rooms, was written it at no time.
        let handed: Value = serde_json::from_str(&handed).expect("a line of JSON");
        let take = handed.pointer("/asked/Take").expect("a take");
        assert!(
            take.get("to").is_none() && take.get("named").is_none(),
            "a plain take, and no line before it: {handed}"
        );
        taking.abort();
        carrying.abort();
    }

    // The same council: and this build's link says its end holds so.
    #[tokio::test]
    async fn a_link_says_braked_as_it_connects_to_its_node() {
        let folder = tempfile::tempdir().expect("a folder");
        let path = folder.path().join("node.sock");
        let listener = tokio::net::UnixListener::bind(&path).expect("the node binds");
        let (asks, _asked) = mpsc::unbounded_channel();
        let linking = tokio::spawn(async move {
            let (taken, _first_taken) = oneshot::channel();
            carry(
                &path,
                ("tern", false),
                &asks,
                &mut (Some(taken), watch::channel(Node::default()).0),
                (
                    &mut watch::channel(None).1,
                    &mut watch::channel(Vec::new()).1,
                ),
            )
            .await
        });
        let (stream, _) = tokio::time::timeout(PATIENCE, listener.accept())
            .await
            .expect("the link connects in time")
            .expect("the link asks its node");
        let (reading, _writing) = stream.into_split();
        let mut node = BufReader::new(reading).lines();
        let first = tokio::time::timeout(PATIENCE, node.next_line())
            .await
            .expect("the link says what it carries in time")
            .expect("it asks")
            .expect("a line");
        let said: Value = serde_json::from_str(&first).expect("a line of JSON");
        assert_eq!(
            said["Carry"]["braked"],
            json!(true),
            "the link says its end asks a build by name only of an end that holds one: {first}"
        );
        linking.abort();
    }

    /// A node's writing to a link, noting at its first write whether the
    /// node then reached tern through the link.
    struct Watched {
        asks: Asks,
        writing: WriteHalf<DuplexStream>,
        reached: Arc<OnceLock<bool>>,
    }

    impl AsyncWrite for Watched {
        fn poll_write(
            mut self: Pin<&mut Self>,
            cx: &mut Context<'_>,
            bytes: &[u8],
        ) -> Poll<io::Result<usize>> {
            let reached = self.asks.there("tern").is_some();
            self.reached.get_or_init(|| reached);
            Pin::new(&mut self.writing).poll_write(cx, bytes)
        }

        fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
            Pin::new(&mut self.writing).poll_flush(cx)
        }

        fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
            Pin::new(&mut self.writing).poll_shutdown(cx)
        }
    }

    /// What a link said it carries that is older than each kind in
    /// `unread`, and than no other.
    fn older_than(unread: &[Newer]) -> Carries {
        let kinds = [
            Newer::Reopening,
            Newer::Hypha,
            Newer::Senses,
            Newer::Run,
            Newer::Take,
        ];
        Carries::of(kinds.map(|kind| (kind, !unread.contains(&kind))))
    }

    /// A bare reopening of `s-gone`, asked of no machine in particular.
    fn reopening() -> Start {
        Start {
            title: None,
            owner: None,
            work: crate::placement::Work {
                needs: Vec::new(),
                prefers: Vec::new(),
                tolerates: Vec::new(),
                may_wait: false,
                lasts: None,
                fence: None,
            },
            folder: None,
            strict: false,
            command: vec!["pi".to_owned(), "--session".to_owned(), "s-gone".to_owned()],
            may_cost: false,
            carries: false,
            none_joined: false.into(),
            once: None,
            zone: None,
            made_by: None,
            asked: None,
            starter: None,
        }
    }

    // Our council on the reopen rule (2026-11-19): a link process older
    // than reopenings couldn't read one, so its node answers it instead.
    #[tokio::test]
    async fn a_link_that_doesnt_say_it_carries_a_reopening_is_handed_none() {
        let said = serde_json::to_string(&Request::Carry {
            machine: "kestrel".to_owned(),
            reopens: true,
            hyphae: true,
            senses: true,
            runs: true,
            takes: true,
            stood: true,
            stays: true,
            held: true,
            beside: true,
            braked: true,
            copies: false,
            unbegun: true,
            weighs: true,
            stands: true,
            stops: true,
            starts_of: true,
            entries: true,
        })
        .expect("a carry is said")
        .replace(",\"reopens\":true", "");
        assert!(
            matches!(
                serde_json::from_str::<Request>(&said),
                Ok(Request::Carry { reopens: false, .. })
            ),
            "a link that doesn't say it carries one carries none: {said}"
        );
        let asks = Asks::default();
        let (node_end, link_end) = tokio::io::duplex(4096);
        let (reading, writing) = tokio::io::split(node_end);
        let older = older_than(&[Newer::Reopening]);
        let carrying = tokio::spawn({
            let asks = asks.clone();
            async move {
                to_link(
                    &asks,
                    ("kestrel", older),
                    BufReader::new(reading).lines(),
                    writing,
                    |_| Err("this node takes nothing handed".to_owned()),
                )
                .await;
            }
        });
        let mut link = BufReader::new(link_end).lines();
        assert!(
            link.next_line().await.is_ok_and(|said| said.is_some()),
            "the link is told it carries"
        );
        assert_eq!(
            asks.reopen("kestrel", reopening()).await,
            Ok(Err(
                "kestrel's link here is too old to carry a reopening".to_owned()
            )),
            "a reopening is answered here, never handed on"
        );
        let started = tokio::spawn({
            let asks = asks.clone();
            async move { asks.ask("kestrel", reopening()).await }
        });
        let handed = link
            .next_line()
            .await
            .expect("the link reads on")
            .expect("a start is handed on");
        assert!(
            handed.contains("\"Start\"") && !handed.contains("\"Reopen\""),
            "any other start is still handed on: {handed}"
        );
        started.abort();
        carrying.abort();
    }

    /// Longer than any of these waits should take, so a test fails rather
    /// than hangs.
    const PATIENCE: Duration = Duration::from_secs(10);

    /// A model call, as the node asks it.
    fn lend() -> Lend {
        Lend {
            budget: None,
            method: "POST".to_owned(),
            path: "/apis/anthropic/v1/messages".to_owned(),
            headers: vec![("content-type".to_owned(), "application/json".to_owned())],
            body: "e30=".to_owned(),
        }
    }

    /// The link's end of a connection a node carries its asks of tern
    /// across, once the node said it carries them.
    struct Link {
        lines: Lines<BufReader<ReadHalf<DuplexStream>>>,
        writing: WriteHalf<DuplexStream>,
    }

    impl Link {
        async fn carried_by(asks: &Asks) -> Self {
            Self::carrying(asks, older_than(&[])).await
        }

        /// As [`Self::carried_by`], the link having said it carries
        /// `newest`.
        async fn carrying(asks: &Asks, newest: Carries) -> Self {
            let (node, link) = tokio::io::duplex(64 * 1024);
            let (reading, writing) = tokio::io::split(node);
            let node_asks = asks.clone();
            let reached = Arc::new(OnceLock::new());
            let watched = Watched {
                asks: asks.clone(),
                writing,
                reached: Arc::clone(&reached),
            };
            tokio::spawn(async move {
                to_link(
                    &node_asks,
                    ("tern", newest),
                    BufReader::new(reading).lines(),
                    watched,
                    |_| Err("this node takes nothing handed".to_owned()),
                )
                .await;
            });
            let (reading, writing) = tokio::io::split(link);
            let mut link = Self {
                lines: BufReader::new(reading).lines(),
                writing,
            };
            let first = link.heard().await;
            assert!(first.contains("Carrying"), "the node carries: {first}");
            assert_eq!(
                reached.get(),
                Some(&true),
                "the node reaches tern through the link before it says it carries"
            );
            link
        }

        async fn heard(&mut self) -> String {
            tokio::time::timeout(PATIENCE, self.lines.next_line())
                .await
                .expect("the node says it in time")
                .expect("the node's connection holds")
                .expect("the node stays")
        }

        async fn say(&mut self, said: &FromLink) {
            write(&mut self.writing, said)
                .await
                .expect("the link says it");
        }

        /// Takes the lend the node hands it, answering that it is lent.
        async fn lent(&mut self) -> u64 {
            let line = self.heard().await;
            let Ok(ToLink::Handed(handed)) = serde_json::from_str(&line) else {
                panic!("the node handed what isn't a lend: {line}");
            };
            let Handed {
                ask,
                asked: Carried::Lend(asked),
                ..
            } = *handed
            else {
                panic!("the node handed what isn't a lend: {line}");
            };
            assert_eq!(asked, lend(), "the lend crosses as it was asked");
            let reply = Ok(Response::Carrying);
            self.say(&FromLink::Answered(Answered { ask, reply })).await;
            ask
        }
    }

    /// Asks tern for a lend through `asks`, answering what it lends.
    async fn borrowed(asks: &Asks, link: &mut Link) -> (u64, mpsc::Receiver<Lent>) {
        let asking = {
            let asks = asks.clone();
            tokio::spawn(async move { asks.lend("tern", lend()).await })
        };
        let ask = link.lent().await;
        let answers = asking.await.expect("the asker runs").expect("tern lends");
        (ask, answers)
    }

    #[tokio::test]
    async fn a_lend_crosses_to_a_dialled_link_and_its_answer_comes_back_in_order() {
        let asks = Asks::default();
        let mut link = Link::carried_by(&asks).await;
        let (ask, mut answers) = borrowed(&asks, &mut link).await;
        let pieces = [
            Lent::Head {
                status: 200,
                headers: vec![],
            },
            Lent::Body("b25l".to_owned()),
            Lent::Body("dHdv".to_owned()),
            Lent::Done,
        ];
        for lent in pieces.clone() {
            link.say(&FromLink::Lent { ask, lent }).await;
        }
        let mut heard = Vec::new();
        while let Some(lent) = tokio::time::timeout(PATIENCE, answers.recv())
            .await
            .expect("the lend answers in time")
        {
            heard.push(lent);
        }
        assert_eq!(
            heard, pieces,
            "each piece arrives once, in order, and then it ends"
        );
    }

    // A test lead's row of 10 December 2026: a line shaped as no word
    // the link says, though it names those held twice, answers nothing
    // and moves nothing of what the link said of them before; a link
    // lead's row of that day adds one with a key beside it, and one
    // that is no JSON at all.
    #[tokio::test]
    async fn a_twice_line_out_of_shape_leaves_the_word_as_it_was() {
        use tokio::io::AsyncWriteExt;
        let asks = Asks::default();
        let mut link = Link::carried_by(&asks).await;
        let mut moved = asks.twice_moved();
        let twice = vec!["LANE7".to_owned()];
        link.say(&FromLink::Twice { twice }).await;
        tokio::time::timeout(PATIENCE, moved.changed())
            .await
            .expect("the word moves in time")
            .expect("the word is held");

        for bad in [
            r#"{"twice":"LANE8"}"#,
            r#"{"twice":[8]}"#,
            r#"{"twice":null}"#,
            r#"{"twice":"LANE8","beside":1}"#,
            "twice LANE8",
        ] {
            let said = format!("{bad}\n");
            (link.writing.write_all(said.as_bytes()).await).expect("the link says it");
        }
        // A lend that crosses after them shows the node read past each.
        let _lent = borrowed(&asks, &mut link).await;

        let held =
            std::collections::BTreeMap::from([("LANE7".to_owned(), vec!["tern".to_owned()])]);
        assert_eq!(asks.twice(), held, "the word stands as it was said");
        assert!(
            !moved.has_changed().expect("the word is held"),
            "and nothing woke on the lines out of shape"
        );
    }

    // Test leads' rows of 10 December 2026, on the case before: a line
    // that is no JSON at all, a twice beside an answer's words, a key
    // this node doesn't know beside a twice, a name said twice in one
    // line, and an empty set in shape with a key beside it.
    #[tokio::test]
    async fn a_twice_line_is_read_by_its_shape_alone_and_an_empty_one_lets_go() {
        use tokio::io::AsyncWriteExt;
        let asks = Asks::default();
        let mut link = Link::carried_by(&asks).await;
        let mut moved = asks.twice_moved();
        let tern = |sessions: &[&str]| {
            (sessions.iter())
                .map(|session| ((*session).to_owned(), vec!["tern".to_owned()]))
                .collect::<std::collections::BTreeMap<_, _>>()
        };
        let set = r#"{"twice":["LANE7","LANE7"],"beside":1}"#;
        (link.writing.write_all(format!("{set}\n").as_bytes()).await).expect("the link says it");
        tokio::time::timeout(PATIENCE, moved.changed())
            .await
            .expect("the word moves in time")
            .expect("the word is held");
        // Read with no lend between, as the set is kept under the lock
        // that moves the watch, before it moves.
        assert_eq!(
            asks.twice(),
            tern(&["LANE7"]),
            "a twice with a key beside it is read, its name kept once"
        );

        // Said after the set, so a node that read either as a twice
        // would set LANE9 in its place.
        moved.mark_unchanged();
        let lines = [
            "twice LANE9",
            r#"{"ask":999,"reply":{"Err":"no"},"twice":["LANE9"]}"#,
        ];
        for line in lines {
            let said = format!("{line}\n");
            (link.writing.write_all(said.as_bytes()).await).expect("the link says it");
        }
        let _lent = borrowed(&asks, &mut link).await;
        assert_eq!(
            asks.twice(),
            tern(&["LANE7"]),
            "a line of no shape, and one shaped as an answer, set nothing"
        );
        assert!(
            !moved.has_changed().expect("the word is held"),
            "and wake nothing"
        );

        let empty = r#"{"twice":[],"beside":1}"#;
        (link
            .writing
            .write_all(format!("{empty}\n").as_bytes())
            .await)
            .expect("the link says it");
        tokio::time::timeout(PATIENCE, moved.changed())
            .await
            .expect("the word moves in time")
            .expect("the word is held");
        assert_eq!(asks.twice(), tern(&[]), "an empty set lets each go");
    }

    #[tokio::test]
    async fn a_lend_whose_reader_hangs_up_is_let_go_there() {
        let asks = Asks::default();
        let mut link = Link::carried_by(&asks).await;
        let (ask, answers) = borrowed(&asks, &mut link).await;
        drop(answers);
        let said = link.heard().await;
        assert!(
            matches!(serde_json::from_str(&said), Ok(ToLink::Unlend { unlend }) if unlend == ask),
            "the node lets the lend go: {said}"
        );
    }

    #[tokio::test]
    async fn a_lend_whose_reader_stalls_is_let_go_without_holding_up_the_rest() {
        let asks = Asks::default();
        let mut link = Link::carried_by(&asks).await;
        let (ask, mut answers) = borrowed(&asks, &mut link).await;
        let first = Lent::Head {
            status: 200,
            headers: vec![],
        };
        link.say(&FromLink::Lent { ask, lent: first }).await;
        // More than the reader's backlog and the node's hold together.
        let sent = BACKLOG + STALLED_AFTER + 8;
        for _ in 0..sent {
            let lent = Lent::Body("cGllY2U=".to_owned());
            link.say(&FromLink::Lent { ask, lent }).await;
        }
        link.say(&FromLink::Lent {
            ask,
            lent: Lent::Done,
        })
        .await;
        let said = link.heard().await;
        assert!(
            matches!(serde_json::from_str(&said), Ok(ToLink::Unlend { unlend }) if unlend == ask),
            "the node lets the stalled lend go: {said}"
        );
        let (other, _answers) = borrowed(&asks, &mut link).await;
        assert_ne!(other, ask, "another lend still crosses");
        let mut heard = Vec::new();
        while let Some(lent) = tokio::time::timeout(PATIENCE, answers.recv())
            .await
            .expect("what was held arrives in time")
        {
            heard.push(lent);
        }
        assert!(
            heard.len() < sent && !heard.contains(&Lent::Done),
            "the stalled lend ends short, without its end: {} pieces",
            heard.len()
        );
    }

    #[tokio::test]
    async fn a_dialled_link_hands_its_node_a_lend_and_lets_it_go_when_told() {
        let folder = tempfile::tempdir().expect("a folder");
        let path = folder.path().join("node.sock");
        let listener = tokio::net::UnixListener::bind(&path).expect("the node binds");
        let (asks, mut asked) = mpsc::unbounded_channel();
        let (taken, first_taken) = oneshot::channel();
        let linking = tokio::spawn(async move {
            carry(
                &path,
                ("tern", false),
                &asks,
                &mut (Some(taken), watch::channel(Node::default()).0),
                (
                    &mut watch::channel(None).1,
                    &mut watch::channel(Vec::new()).1,
                ),
            )
            .await
        });
        let (stream, _) = listener.accept().await.expect("the link asks its node");
        let (reading, mut writing) = stream.into_split();
        let mut node = BufReader::new(reading).lines();
        let first = node.next_line().await.expect("it asks").expect("a line");
        assert!(first.contains("Carry"), "the link asks to carry: {first}");
        write(&mut writing, &Reply::Ok(Response::Carrying))
            .await
            .expect("the node answers");
        tokio::time::timeout(PATIENCE, first_taken)
            .await
            .expect("the link hears in time")
            .expect("the link hears its node takes its asks");
        let handed = ToLink::Handed(Box::new(Handed {
            ask: 7,
            asked: Carried::Lend(lend()),
            within: None,
        }));
        write(&mut writing, &handed)
            .await
            .expect("the node hands it");
        let Some(Ask {
            asked: Asked::Lend(asked, lent),
            answer,
            ..
        }) = tokio::time::timeout(PATIENCE, asked.recv())
            .await
            .expect("the link is asked in time")
        else {
            panic!("the link was asked what isn't a lend");
        };
        assert_eq!(asked, lend(), "the lend crosses as it was asked");
        answer
            .send(Ok(Response::Carrying))
            .expect("the link answers");
        lent.send(Lent::Body("b25l".to_owned()))
            .await
            .expect("the link lends");
        let mut heard = Vec::new();
        for _ in 0..2 {
            let line = tokio::time::timeout(PATIENCE, node.next_line())
                .await
                .expect("the link says it in time")
                .expect("its connection holds")
                .expect("a line");
            heard.push(serde_json::from_str::<FromLink>(&line).expect("a line from a link"));
        }
        assert!(
            heard.iter().any(|said| matches!(
                said,
                FromLink::Answered(Answered {
                    ask: 7,
                    reply: Ok(_)
                })
            )),
            "the node hears the lend was asked: {heard:?}"
        );
        assert!(
            heard.iter().any(|said| matches!(
                said,
                FromLink::Lent {
                    ask: 7,
                    lent: Lent::Body(_)
                }
            )),
            "the node hears the lend's piece: {heard:?}"
        );
        write(&mut writing, &ToLink::Unlend { unlend: 7 })
            .await
            .expect("the node lets it go");
        tokio::time::timeout(PATIENCE, lent.closed())
            .await
            .expect("the lend is let go in time");
        linking.abort();
    }

    /// A quest's ask as a node hands it to a link, and its answer.
    fn quest_handed() -> (Value, Reply) {
        let quest = "QEST-20261124-SKIFF1";
        let asked = json!({"quest": quest, "document": "README.md", "by": "5e551011"});
        let answer = Response::Hypha(Box::new(crate::wire::Hypha {
            record: json!({"id": quest}),
            document: Some(crate::wire::Document::Said("what it says".to_owned())),
        }));
        (json!({"ask": 0, "asked": {"Hypha": asked}}), Ok(answer))
    }

    // Hyphae step 2 (BRIF-20261201-KW38WA): a room's link is one the
    // machine that made it dialled, so a quest the room's node asks of
    // that machine crosses the node's socket to the link, as each ask
    // it carries does (KP0L6A 7e3b5c03).
    #[tokio::test]
    async fn a_quest_a_node_asks_crosses_to_a_dialled_link_and_its_answer_comes_back() {
        let asks = Asks::default();
        let mut link = Link::carried_by(&asks).await;
        let (handed, answer) = quest_handed();
        let (quest, document) = ("QEST-20261124-SKIFF1", Some("README.md"));
        let mut asking = std::pin::pin!(asks.hypha("tern", quest, document, "5e551011"));
        let crossed = tokio::select! {
            biased;
            crossed = link.heard() => crossed,
            reply = &mut asking => panic!("the link was handed nothing: {reply:?}"),
        };
        assert_eq!(
            serde_json::from_str::<Value>(&crossed).ok(),
            Some(handed),
            "the quest, the document and who it is for cross as they were asked"
        );
        let reply = answer.clone();
        link.say(&FromLink::Answered(Answered { ask: 0, reply }))
            .await;
        assert_eq!(
            tokio::time::timeout(PATIENCE, asking).await,
            Ok(answer),
            "what the link answers is the node's answer"
        );
    }

    #[tokio::test]
    async fn a_dialled_link_asks_the_other_machine_the_quest_its_node_hands_it() {
        let folder = tempfile::tempdir().expect("a folder");
        let path = folder.path().join("node.sock");
        let listener = tokio::net::UnixListener::bind(&path).expect("the node binds");
        let (asks, mut asked) = mpsc::unbounded_channel();
        let linking = tokio::spawn(async move {
            let (taken, _first_taken) = oneshot::channel();
            carry(
                &path,
                ("tern", false),
                &asks,
                &mut (Some(taken), watch::channel(Node::default()).0),
                (
                    &mut watch::channel(None).1,
                    &mut watch::channel(Vec::new()).1,
                ),
            )
            .await
        });
        let (stream, _) = listener.accept().await.expect("the link asks its node");
        let (reading, mut writing) = stream.into_split();
        let mut node = BufReader::new(reading).lines();
        let first = node.next_line().await.expect("it asks").expect("a line");
        assert!(first.contains("Carry"), "the link asks to carry: {first}");
        write(&mut writing, &Reply::Ok(Response::Carrying))
            .await
            .expect("the node answers");
        let (handed, answer) = quest_handed();
        write(&mut writing, &handed)
            .await
            .expect("the node hands it");
        let Some(Ask {
            asked, answer: to, ..
        }) = tokio::time::timeout(PATIENCE, asked.recv())
            .await
            .expect("the link is asked in time")
        else {
            panic!("the link couldn't read a quest's ask");
        };
        // What the link is asked, said again as it crossed: the quest,
        // the document and who it is for, each where it was handed.
        assert_eq!(
            crossing(asked),
            Some(handed["asked"].clone()),
            "the link is asked what its node handed it, field for field"
        );
        to.send(answer.clone()).expect("the link answers");
        let line = tokio::time::timeout(PATIENCE, node.next_line())
            .await
            .expect("the link says it in time")
            .expect("its connection holds")
            .expect("a line");
        assert!(
            matches!(
                serde_json::from_str::<FromLink>(&line),
                Ok(FromLink::Answered(Answered { ask: 0, reply })) if reply == answer
            ),
            "the node hears what the other machine answered: {line}"
        );
        linking.abort();
    }

    // Of two rooms only one dials, so the room that didn't dial asks
    // the other whether it would let an arrival through the link that
    // room dialled: the ask crosses its node's socket, and the answer
    // comes back by it.
    #[tokio::test]
    async fn a_dialled_link_asks_the_other_machine_to_weigh_the_arrival_its_node_hands_it() {
        let folder = tempfile::tempdir().expect("a folder");
        let path = folder.path().join("node.sock");
        let listener = tokio::net::UnixListener::bind(&path).expect("the node binds");
        let (asks, mut asked) = mpsc::unbounded_channel();
        let linking = tokio::spawn(async move {
            let (taken, _first_taken) = oneshot::channel();
            carry(
                &path,
                ("tern", false),
                &asks,
                &mut (Some(taken), watch::channel(Node::default()).0),
                (
                    &mut watch::channel(None).1,
                    &mut watch::channel(Vec::new()).1,
                ),
            )
            .await
        });
        let (stream, _) = listener.accept().await.expect("the link asks its node");
        let (reading, mut writing) = stream.into_split();
        let mut node = BufReader::new(reading).lines();
        let first = node.next_line().await.expect("it asks").expect("a line");
        let said: Value = serde_json::from_str(&first).expect("what it asks reads");
        assert_eq!(
            said["Carry"]["weighs"],
            json!(true),
            "the link says it carries an arrival to weigh: {first}"
        );
        write(&mut writing, &Reply::Ok(Response::Carrying))
            .await
            .expect("the node answers");
        let start = serde_json::to_value(reopening()).expect("a start is said");
        let handed = json!({"ask": 0, "asked": {"Weigh": {"start": start}}});
        write(&mut writing, &handed)
            .await
            .expect("the node hands it");
        let Some(Ask {
            asked, answer: to, ..
        }) = tokio::time::timeout(PATIENCE, asked.recv())
            .await
            .expect("the link is asked in time")
        else {
            panic!("the link couldn't read an arrival to weigh");
        };
        assert_eq!(
            crossing(asked),
            Some(handed["asked"].clone()),
            "the link is asked what its node handed it, field for field"
        );
        let answer: Reply = serde_json::from_value(json!({"Ok": "Weighed"})).expect("a yes reads");
        to.send(answer).expect("the link answers");
        let line = tokio::time::timeout(PATIENCE, node.next_line())
            .await
            .expect("the link says it in time")
            .expect("its connection holds")
            .expect("a line");
        assert_eq!(
            serde_json::from_str::<Value>(&line).ok(),
            Some(json!({"ask": 0, "reply": {"Ok": "Weighed"}})),
            "the node hears what the other machine answered"
        );
        linking.abort();
    }

    // The node that would tell of a lane asks the node of the machine
    // it was held on how its session stands, through whichever of the
    // two dialled: the ask crosses its node's socket to a link the
    // other machine dialled, and the answer comes back by it.
    #[tokio::test]
    async fn a_dialled_link_asks_the_other_machine_how_sessions_stand_as_its_node_hands_it() {
        let folder = tempfile::tempdir().expect("a folder");
        let path = folder.path().join("node.sock");
        let listener = tokio::net::UnixListener::bind(&path).expect("the node binds");
        let (asks, mut asked) = mpsc::unbounded_channel();
        let linking = tokio::spawn(async move {
            let (taken, _first_taken) = oneshot::channel();
            carry(
                &path,
                ("tern", false),
                &asks,
                &mut (Some(taken), watch::channel(Node::default()).0),
                (
                    &mut watch::channel(None).1,
                    &mut watch::channel(Vec::new()).1,
                ),
            )
            .await
        });
        let (stream, _) = listener.accept().await.expect("the link asks its node");
        let (reading, mut writing) = stream.into_split();
        let mut node = BufReader::new(reading).lines();
        let first = node.next_line().await.expect("it asks").expect("a line");
        let said: Value = serde_json::from_str(&first).expect("what it asks reads");
        assert_eq!(
            said["Carry"]["stands"],
            json!(true),
            "the link says it carries an ask how sessions stand: {first}"
        );
        write(&mut writing, &Reply::Ok(Response::Carrying))
            .await
            .expect("the node answers");
        let handed = json!({"ask": 0, "asked": {"Stands": {"sessions": ["s-harbour"]}}});
        write(&mut writing, &handed)
            .await
            .expect("the node hands it");
        let Some(Ask {
            asked, answer: to, ..
        }) = tokio::time::timeout(PATIENCE, asked.recv())
            .await
            .expect("the link is asked in time")
        else {
            panic!("the link couldn't read an ask how sessions stand");
        };
        assert_eq!(
            crossing(asked),
            Some(handed["asked"].clone()),
            "the link is asked what its node handed it, field for field"
        );
        let stands = json!({"Ok": {"Stands": {"s-harbour": {"is": "runs"}}}});
        let answer: Reply = serde_json::from_value(stands.clone()).expect("an answer reads");
        to.send(answer).expect("the link answers");
        let line = tokio::time::timeout(PATIENCE, node.next_line())
            .await
            .expect("the link says it in time")
            .expect("its connection holds")
            .expect("a line");
        assert_eq!(
            serde_json::from_str::<Value>(&line).ok(),
            Some(json!({"ask": 0, "reply": stands})),
            "the node hears what the other machine answered"
        );
        linking.abort();
    }

    // A room's starts are stopped from where the person works over a
    // link that machine dialled, so the ask crosses the node's socket
    // to the link, as each ask it carries does, and the link says as
    // it connects that it carries one.
    #[tokio::test]
    async fn a_dialled_link_asks_a_room_of_its_starts_as_its_node_hands_it() {
        let folder = tempfile::tempdir().expect("a folder");
        let path = folder.path().join("node.sock");
        let listener = tokio::net::UnixListener::bind(&path).expect("the node binds");
        let (asks, mut asked) = mpsc::unbounded_channel();
        let linking = tokio::spawn(async move {
            let (taken, _first_taken) = oneshot::channel();
            carry(
                &path,
                ("tern", false),
                &asks,
                &mut (Some(taken), watch::channel(Node::default()).0),
                (
                    &mut watch::channel(None).1,
                    &mut watch::channel(Vec::new()).1,
                ),
            )
            .await
        });
        let (stream, _) = listener.accept().await.expect("the link asks its node");
        let (reading, mut writing) = stream.into_split();
        let mut node = BufReader::new(reading).lines();
        let first = node.next_line().await.expect("it asks").expect("a line");
        let said: Value = serde_json::from_str(&first).expect("what it asks reads");
        assert_eq!(
            said["Carry"]["starts_of"],
            json!(true),
            "the link says it carries an ask of a room's starts: {first}"
        );
        write(&mut writing, &Reply::Ok(Response::Carrying))
            .await
            .expect("the node answers");
        let handed = json!({"ask": 0, "asked": {"StartsOf": "stop"}});
        write(&mut writing, &handed)
            .await
            .expect("the node hands it");
        let Some(Ask {
            asked, answer: to, ..
        }) = tokio::time::timeout(PATIENCE, asked.recv())
            .await
            .expect("the link is asked in time")
        else {
            panic!("the link couldn't read an ask of a room's starts");
        };
        assert_eq!(
            crossing(asked),
            Some(handed["asked"].clone()),
            "the link is asked what its node handed it, word for word"
        );
        let stopped = json!({"Ok": {"StartsOf": {
            "machine": "tern",
            "ended": {"stopped": {"newest": []}},
        }}});
        let answer: Reply = serde_json::from_value(stopped.clone()).expect("an answer reads");
        to.send(answer).expect("the link answers");
        let line = tokio::time::timeout(PATIENCE, node.next_line())
            .await
            .expect("the link says it in time")
            .expect("its connection holds")
            .expect("a line");
        assert_eq!(
            serde_json::from_str::<Value>(&line).ok(),
            Some(json!({"ask": 0, "reply": stopped})),
            "the node hears how the room's starts stand after it"
        );
        linking.abort();
    }

    /// What a room asks to be told of a source as a node hands it to a
    /// link, and its answer.
    fn senses_handed() -> (Value, Reply) {
        let asked = json!({"source": "threads", "units": ["threads/harbour/rooms/1"], "after": 7});
        let answer = Response::RoomSensed {
            lines: vec![json!({"unit": "threads/harbour/rooms/1"})],
            count: 9,
            shut: Vec::new(),
        };
        (json!({"ask": 0, "asked": {"Senses": asked}}), Ok(answer))
    }

    // KP0L6A's 6b75f718, 6 December 2026: a room's link is one the
    // machine that made it dialled, so what the room's node asks that
    // machine to tell it of a source crosses the node's socket to the
    // link, as each ask it carries does; until it did, a room's node
    // could ask that machine only over a link the room dialled, and a
    // room dials none to it.
    #[tokio::test]
    async fn what_a_rooms_node_asks_of_a_source_crosses_to_a_dialled_link_and_is_answered() {
        let asks = Asks::default();
        let mut link = Link::carried_by(&asks).await;
        let (handed, answer) = senses_handed();
        let units = vec!["threads/harbour/rooms/1".to_owned()];
        let mut asking = std::pin::pin!(asks.senses(
            "tern",
            "threads",
            units,
            7,
            std::collections::BTreeMap::new()
        ));
        let crossed = tokio::select! {
            biased;
            crossed = link.heard() => crossed,
            reply = &mut asking => panic!("the link was handed nothing: {reply:?}"),
        };
        assert_eq!(
            serde_json::from_str::<Value>(&crossed).ok(),
            Some(handed),
            "the source, the units and the count cross as they were asked"
        );
        let reply = answer.clone();
        link.say(&FromLink::Answered(Answered { ask: 0, reply }))
            .await;
        assert_eq!(
            tokio::time::timeout(PATIENCE, asking).await,
            Ok(answer),
            "what the link answers is the node's answer"
        );
    }

    // A room's ask handed to a dialled link with each unit's fence
    // says the fences beside the rest; one with none says none, as
    // the case above holds.
    #[tokio::test]
    async fn the_fence_of_each_unit_a_rooms_node_asks_of_crosses_to_a_dialled_link() {
        let asks = Asks::default();
        let mut link = Link::carried_by(&asks).await;
        let (mut handed, _) = senses_handed();
        let unit = "threads/harbour/rooms/1";
        handed["asked"]["Senses"]["fences"] = json!({unit: "strict"});
        let fences =
            std::collections::BTreeMap::from([(unit.to_owned(), crate::declared::Kind::Strict)]);
        let units = vec![unit.to_owned()];
        let mut asking = std::pin::pin!(asks.senses("tern", "threads", units, 7, fences));
        let crossed = tokio::select! {
            biased;
            crossed = link.heard() => crossed,
            reply = &mut asking => panic!("the link was handed nothing: {reply:?}"),
        };
        assert_eq!(
            serde_json::from_str::<Value>(&crossed).ok(),
            Some(handed),
            "each unit's fence crosses as it was asked, beside the rest"
        );
    }

    #[tokio::test]
    async fn a_dialled_link_says_it_carries_senses_and_asks_what_its_node_hands_it() {
        let folder = tempfile::tempdir().expect("a folder");
        let path = folder.path().join("node.sock");
        let listener = tokio::net::UnixListener::bind(&path).expect("the node binds");
        let (asks, mut asked) = mpsc::unbounded_channel();
        let linking = tokio::spawn(async move {
            let (taken, _first_taken) = oneshot::channel();
            carry(
                &path,
                ("tern", false),
                &asks,
                &mut (Some(taken), watch::channel(Node::default()).0),
                (
                    &mut watch::channel(None).1,
                    &mut watch::channel(Vec::new()).1,
                ),
            )
            .await
        });
        let (stream, _) = listener.accept().await.expect("the link asks its node");
        let (reading, mut writing) = stream.into_split();
        let mut node = BufReader::new(reading).lines();
        let first = node.next_line().await.expect("it asks").expect("a line");
        let said: Value = serde_json::from_str(&first).expect("a line of JSON");
        assert_eq!(
            (&said["Carry"]["machine"], &said["Carry"]["senses"]),
            (&json!("tern"), &json!(true)),
            "the link says it carries what a room senses for tern: {first}"
        );
        write(&mut writing, &Reply::Ok(Response::Carrying))
            .await
            .expect("the node answers");
        let (mut handed, answer) = senses_handed();
        let unit = "threads/harbour/rooms/1";
        handed["asked"]["Senses"]["fences"] = json!({unit: "fence"});
        write(&mut writing, &handed)
            .await
            .expect("the node hands it");
        let fenced =
            std::collections::BTreeMap::from([(unit.to_owned(), crate::declared::Kind::Fence)]);
        let Some(Ask {
            asked, answer: to, ..
        }) = tokio::time::timeout(PATIENCE, asked.recv())
            .await
            .expect("the link is asked in time")
        else {
            panic!("the link couldn't read an ask of what a room senses");
        };
        assert!(
            matches!(
                &asked,
                Asked::Senses { source, units, after: 7, fences }
                    if source == "threads" && units == &[unit] && fences == &fenced
            ),
            "the link is asked what its node handed it, word for word, each unit's \
             fence with it"
        );
        to.send(answer.clone()).expect("the link answers");
        let line = tokio::time::timeout(PATIENCE, node.next_line())
            .await
            .expect("the link says it in time")
            .expect("its connection holds")
            .expect("a line");
        assert!(
            matches!(
                serde_json::from_str::<FromLink>(&line),
                Ok(FromLink::Answered(Answered { ask: 0, reply })) if reply == answer
            ),
            "the node hears what the other machine answered: {line}"
        );
        linking.abort();
    }

    // A link process older than the ask can't read one and would end
    // its connection on it, with every ask and lend it carries, so
    // its node hands one only to a link that says it carries them.
    #[tokio::test]
    async fn a_link_that_doesnt_say_it_carries_what_a_room_senses_is_handed_none() {
        let said = serde_json::to_string(&Request::Carry {
            machine: "kestrel".to_owned(),
            reopens: true,
            hyphae: true,
            senses: true,
            runs: true,
            takes: true,
            stood: true,
            stays: true,
            held: true,
            beside: true,
            braked: true,
            copies: false,
            unbegun: true,
            weighs: true,
            stands: true,
            stops: true,
            starts_of: true,
            entries: true,
        })
        .expect("a carry is said");
        assert!(
            said.contains(",\"senses\":true"),
            "a link that carries one says so: {said}"
        );
        let said = said.replace(",\"senses\":true", "");
        assert!(
            matches!(
                serde_json::from_str::<Request>(&said),
                Ok(Request::Carry { senses: false, .. })
            ),
            "a link that doesn't say it carries one carries none: {said}"
        );
        let asks = Asks::default();
        let (node_end, link_end) = tokio::io::duplex(4096);
        let (reading, writing) = tokio::io::split(node_end);
        let older = older_than(&[Newer::Senses]);
        let carrying = tokio::spawn({
            let asks = asks.clone();
            async move {
                to_link(
                    &asks,
                    ("kestrel", older),
                    BufReader::new(reading).lines(),
                    writing,
                    |_| Err("this node takes nothing handed".to_owned()),
                )
                .await;
            }
        });
        let mut link = BufReader::new(link_end).lines();
        assert!(
            link.next_line().await.is_ok_and(|said| said.is_some()),
            "the link is told it carries"
        );
        let asking = asks.senses(
            "kestrel",
            "threads",
            Vec::new(),
            0,
            std::collections::BTreeMap::new(),
        );
        assert_eq!(
            tokio::time::timeout(PATIENCE, asking).await,
            Ok(Err(
                "kestrel's link here is too old to carry what a room senses".to_owned()
            )),
            "an ask of what a room senses is answered here, in time"
        );
        // The next line the link reads is the start handed after it,
        // under the first number: nothing of the ask was written.
        let started = tokio::spawn({
            let asks = asks.clone();
            async move { asks.ask("kestrel", reopening()).await }
        });
        let handed = tokio::time::timeout(PATIENCE, link.next_line())
            .await
            .expect("the link is handed the start in time")
            .expect("the link reads on")
            .expect("a start is handed on");
        assert!(
            handed.contains("\"ask\":0") && handed.contains("\"Start\""),
            "what a room senses was never handed on: {handed}"
        );
        started.abort();
        carrying.abort();
    }

    /// A command to run, as a node asks it.
    fn a_run() -> Run {
        serde_json::from_str(r#"{"work": {}, "command": ["true"]}"#).expect("a run")
    }

    /// Asks tern to run a command through `asks`, answering the number
    /// the node handed it to the link under, once the link said it
    /// runs, and where what it says comes out.
    async fn running(asks: &Asks, link: &mut Link) -> (u64, mpsc::Receiver<Ran>) {
        let mut asking = tokio::spawn({
            let asks = asks.clone();
            async move { asks.run("tern", a_run()).await }
        });
        let crossed = tokio::select! {
            biased;
            crossed = link.heard() => crossed,
            said = &mut asking => panic!("the link was handed no run: {said:?}"),
        };
        let Ok(ToLink::Handed(handed)) = serde_json::from_str(&crossed) else {
            panic!("the node handed what isn't a run: {crossed}");
        };
        let Handed {
            ask,
            asked: Carried::Run(asked),
            ..
        } = *handed
        else {
            panic!("the node handed what isn't a run: {crossed}");
        };
        assert_eq!(asked.command, ["true"], "the run crosses as it was asked");
        let machine = "tern".to_owned();
        let reply = Ok(Response::Running { machine });
        link.say(&FromLink::Answered(Answered { ask, reply })).await;
        let said = asking.await.expect("the asker runs").expect("tern runs it");
        (ask, said)
    }

    /// All a run says through `said`, until it says no more.
    async fn all_said(said: &mut mpsc::Receiver<Ran>) -> Vec<Ran> {
        let mut heard = Vec::new();
        while let Some(ran) = tokio::time::timeout(PATIENCE, said.recv())
            .await
            .expect("the run says it in time")
        {
            heard.push(ran);
        }
        heard
    }

    // KP0L6A's a74e5f48, 5 December 2026: of two machines one dials
    // the other, and a run went only where this machine dialled, so
    // of two rooms one alone could ask the other to run. A run now
    // crosses the node's socket to a link the other machine dialled,
    // as a lend does, and what it says comes back a line a piece.
    #[tokio::test]
    async fn a_run_crosses_to_a_dialled_link_and_what_it_says_comes_back_in_order() {
        let asks = Asks::default();
        let mut link = Link::carried_by(&asks).await;
        let (ask, mut said) = running(&asks, &mut link).await;
        let pieces = [Ran::Out("b25l".to_owned()), Ran::Err("dHdv".to_owned())];
        for ran in pieces.clone() {
            link.say(&FromLink::Ran { ask, ran }).await;
        }
        // The link is told of each piece its asker took, so it says
        // one more for each.
        for piece in pieces {
            assert_eq!(
                tokio::time::timeout(PATIENCE, said.recv()).await,
                Ok(Some(piece)),
                "each piece arrives once, in order"
            );
            let told = link.heard().await;
            assert!(
                matches!(serde_json::from_str(&told), Ok(ToLink::Took { took }) if took == ask),
                "the node says its asker took a piece: {told}"
            );
        }
        let ran = Ran::Exited(0);
        link.say(&FromLink::Ran { ask, ran }).await;
        assert_eq!(
            all_said(&mut said).await,
            [Ran::Exited(0)],
            "then how it ended, and no more"
        );
    }

    #[tokio::test]
    async fn a_run_whose_asker_hangs_up_is_let_go_there() {
        let asks = Asks::default();
        let mut link = Link::carried_by(&asks).await;
        let (ask, said) = running(&asks, &mut link).await;
        drop(said);
        let told = link.heard().await;
        assert!(
            matches!(serde_json::from_str(&told), Ok(ToLink::Unrun { unrun }) if unrun == ask),
            "the node lets the run go: {told}"
        );
    }

    // The node never waits on a run's asker to read the next line: a
    // link says no more than eight pieces ahead of those taken, and
    // one that says more has the run let go rather than held. Its
    // asker's backlog holds four, one more is in hand and the node
    // holds eight, so a fourteenth piece untaken has nowhere to go.
    #[tokio::test]
    async fn a_link_that_says_more_of_a_run_than_was_taken_has_it_let_go_and_the_rest_go_on() {
        let asks = Asks::default();
        let mut link = Link::carried_by(&asks).await;
        let (ask, mut said) = running(&asks, &mut link).await;
        for _ in 0..14 {
            let ran = Ran::Out("cGllY2U=".to_owned());
            link.say(&FromLink::Ran { ask, ran }).await;
        }
        let mut took = 0;
        loop {
            let told = link.heard().await;
            match serde_json::from_str(&told) {
                Ok(ToLink::Took { took: of }) if of == ask => took += 1,
                Ok(ToLink::Unrun { unrun }) if unrun == ask => break,
                _ => panic!("the node says what isn't of the run: {told}"),
            }
        }
        assert!(took <= 4, "no more were taken than its asker holds: {took}");
        let (other, _said) = running(&asks, &mut link).await;
        assert_ne!(other, ask, "another run still crosses");
        let heard = all_said(&mut said).await;
        let let_go = Ran::Failed(
            "the run asked of tern was let go before it ended: its link here dropped, or said \
             more of it than was taken"
                .to_owned(),
        );
        assert!(
            heard.len() < 15 && heard.last() == Some(&let_go),
            "the run ends short, and its asker hears why: {heard:?}"
        );
        // Nothing more is said of a run let go, though its asker took
        // what was held of it: the next line hands on another.
        let (last, _kept) = running(&asks, &mut link).await;
        assert!(other < last, "and another run crosses after: {last}");
    }

    #[tokio::test]
    async fn a_run_whose_link_drops_tells_its_asker_so() {
        let asks = Asks::default();
        let mut link = Link::carried_by(&asks).await;
        let (ask, mut said) = running(&asks, &mut link).await;
        let ran = Ran::Out("b25l".to_owned());
        link.say(&FromLink::Ran { ask, ran }).await;
        drop(link);
        assert_eq!(
            all_said(&mut said).await,
            [
                Ran::Out("b25l".to_owned()),
                Ran::Failed(
                    "the run asked of tern was let go before it ended: its link here dropped, \
                     or said more of it than was taken"
                        .to_owned()
                ),
            ],
            "what it said arrives, and then that it was let go"
        );
    }

    /// Hears the node say that the asker of the run `ask` took a piece.
    async fn hears_took(link: &mut Link, ask: u64) {
        let told = link.heard().await;
        assert!(
            matches!(serde_json::from_str(&told), Ok(ToLink::Took { took }) if took == ask),
            "the node says its asker took a piece, and no more: {told}"
        );
    }

    // A link that says no more of a run than it may never has it let
    // go, though its asker reads none: eight pieces, and one more for
    // each the node said was taken, which are the four its asker's
    // backlog holds.
    #[tokio::test]
    async fn a_run_whose_asker_reads_none_is_kept_while_its_link_says_no_more_than_it_may() {
        let asks = Asks::default();
        let mut link = Link::carried_by(&asks).await;
        let (ask, mut said) = running(&asks, &mut link).await;
        let pieces: Vec<Ran> = (0..12).map(|piece| Ran::Out(piece.to_string())).collect();
        for ran in pieces[..8].iter().cloned() {
            link.say(&FromLink::Ran { ask, ran }).await;
        }
        for _ in 0..4 {
            hears_took(&mut link, ask).await;
        }
        for ran in pieces[8..].iter().cloned() {
            link.say(&FromLink::Ran { ask, ran }).await;
        }
        // Another run answered after them: the node read each line the
        // link wrote before that answer, so it holds all twelve.
        let (other, _kept) = running(&asks, &mut link).await;
        assert_ne!(other, ask, "another run crosses meanwhile");
        let mut heard = Vec::new();
        while heard.len() < pieces.len() {
            let piece = tokio::time::timeout(PATIENCE, said.recv())
                .await
                .expect("each piece arrives in time")
                .expect("the run is kept");
            heard.push(piece);
        }
        assert_eq!(heard, pieces, "every piece arrives once, in order");
        for _ in 4..12 {
            hears_took(&mut link, ask).await;
        }
        let ran = Ran::Exited(0);
        link.say(&FromLink::Ran { ask, ran }).await;
        assert_eq!(
            all_said(&mut said).await,
            [Ran::Exited(0)],
            "then how it ended, and no more"
        );
    }

    // A run that ended is said no more of: no piece its asker takes
    // after is counted.
    #[tokio::test]
    async fn a_run_that_ended_is_said_no_more_of_as_its_asker_takes_the_rest() {
        let asks = Asks::default();
        let mut link = Link::carried_by(&asks).await;
        let (ask, mut said) = running(&asks, &mut link).await;
        // Five pieces, of which its asker's backlog holds four, and
        // then how it ended.
        for piece in 0..5 {
            let ran = Ran::Out(piece.to_string());
            link.say(&FromLink::Ran { ask, ran }).await;
        }
        for _ in 0..4 {
            hears_took(&mut link, ask).await;
        }
        let ran = Ran::Exited(0);
        link.say(&FromLink::Ran { ask, ran }).await;
        // Another run answered after it: the node read how the first
        // ended before that answer.
        let (next, _kept) = running(&asks, &mut link).await;
        // Its asker reads all of it: the fifth piece reaches it only
        // once it left the node's hand, after the run ended here.
        let mut whole: Vec<Ran> = (0..5).map(|piece| Ran::Out(piece.to_string())).collect();
        whole.push(Ran::Exited(0));
        assert_eq!(all_said(&mut said).await, whole, "all it said arrives");
        // Each line the link hears next hands it a run, or `running`
        // fails on it: no piece taken is counted.
        let (later, _held) = running(&asks, &mut link).await;
        let (last, _still) = running(&asks, &mut link).await;
        assert!(
            ask < next && next < later && later < last,
            "each run after crosses under a number of its own"
        );
    }

    // A run its link can't ask of the other machine, which is too old
    // for one, has nothing to hand on: its asker hears why, and the
    // link is told no more of it.
    #[tokio::test]
    async fn a_run_its_link_cant_ask_is_answered_so_and_no_more_is_said_of_it() {
        let asks = Asks::default();
        let mut link = Link::carried_by(&asks).await;
        let asking = tokio::spawn({
            let asks = asks.clone();
            async move { asks.run("tern", a_run()).await.map(drop) }
        });
        let crossed = link.heard().await;
        let Ok(ToLink::Handed(handed)) = serde_json::from_str(&crossed) else {
            panic!("the node handed what isn't a run: {crossed}");
        };
        let ask = handed.ask;
        let refused = "tern's mycelium is too old to run commands".to_owned();
        let reply = Err(refused.clone());
        link.say(&FromLink::Answered(Answered { ask, reply })).await;
        assert_eq!(
            asking.await.expect("the asker runs"),
            Err(refused),
            "its asker hears why"
        );
        // Each line the link hears next hands it a run: none lets go
        // the one it refused.
        let (next, _kept) = running(&asks, &mut link).await;
        let (last, _held) = running(&asks, &mut link).await;
        assert!(
            ask < next && next < last,
            "each run after crosses under a number of its own: {ask}, {next}, {last}"
        );
    }

    // A link writes what a run says and its own answer in either
    // order, so what the node hears of a run before that answer is
    // kept for its asker, how it ended included.
    #[tokio::test]
    async fn what_a_run_says_before_its_link_answers_reaches_its_asker() {
        let asks = Asks::default();
        let mut link = Link::carried_by(&asks).await;
        let asking = tokio::spawn({
            let asks = asks.clone();
            async move { asks.run("tern", a_run()).await }
        });
        let crossed = link.heard().await;
        let Ok(ToLink::Handed(handed)) = serde_json::from_str(&crossed) else {
            panic!("the node handed what isn't a run: {crossed}");
        };
        let ask = handed.ask;
        let pieces = [Ran::Out("b25l".to_owned()), Ran::Exited(0)];
        for ran in pieces.clone() {
            link.say(&FromLink::Ran { ask, ran }).await;
        }
        let machine = "tern".to_owned();
        let reply = Ok(Response::Running { machine });
        link.say(&FromLink::Answered(Answered { ask, reply })).await;
        let mut said = asking.await.expect("the asker runs").expect("tern runs it");
        assert_eq!(
            all_said(&mut said).await,
            pieces,
            "what it said before the answer arrives, and how it ended"
        );
    }

    // Another link reaching the machine takes the place of the one a
    // run crossed, as when that machine dials again: the run's asker
    // hears that it was let go.
    #[tokio::test]
    async fn a_run_whose_link_gives_way_to_another_tells_its_asker_so() {
        let asks = Asks::default();
        let mut link = Link::carried_by(&asks).await;
        let (_ask, mut said) = running(&asks, &mut link).await;
        let _another = Link::carried_by(&asks).await;
        assert_eq!(
            all_said(&mut said).await,
            [Ran::Failed(
                "the run asked of tern was let go before it ended: its link here dropped, or \
                 said more of it than was taken"
                    .to_owned()
            )],
            "its asker hears that the run was let go"
        );
    }

    // A run let go for what its link wrote is said no more of, though
    // its asker hangs up on what was held: nothing is let go twice.
    #[tokio::test]
    async fn a_run_let_go_is_said_no_more_of_as_its_asker_hangs_up() {
        let asks = Asks::default();
        let mut link = Link::carried_by(&asks).await;
        let (ask, said) = running(&asks, &mut link).await;
        for _ in 0..14 {
            let ran = Ran::Out("cGllY2U=".to_owned());
            link.say(&FromLink::Ran { ask, ran }).await;
        }
        loop {
            let told = link.heard().await;
            match serde_json::from_str(&told) {
                Ok(ToLink::Took { took }) if took == ask => {}
                Ok(ToLink::Unrun { unrun }) if unrun == ask => break,
                _ => panic!("the node says what isn't of the run: {told}"),
            }
        }
        // Its asker took none, so the piece in the node's hand waits
        // on it, and its hanging up is what ends that wait.
        drop(said);
        // Each line the link hears next hands it a run, or `running`
        // fails on it.
        let (next, _kept) = running(&asks, &mut link).await;
        let (last, _held) = running(&asks, &mut link).await;
        assert!(
            ask < next && next < last,
            "each crosses under its own number"
        );
    }

    // A link's reading of a run ends with its node's connection, as
    // when that node starts again, so the other machine's run is let
    // go rather than left saying to nobody.
    #[tokio::test]
    async fn a_dialled_link_lets_a_run_go_as_its_node_hangs_up() {
        let folder = tempfile::tempdir().expect("a folder");
        let NodeEnd {
            mut node,
            mut writing,
            mut asked,
            ..
        } = link_asking(folder.path()).await;
        write(&mut writing, &Reply::Ok(Response::Carrying))
            .await
            .expect("the node answers");
        let handed = ToLink::Handed(Box::new(Handed {
            ask: 7,
            asked: Carried::Run(a_run()),
            within: None,
        }));
        write(&mut writing, &handed)
            .await
            .expect("the node hands it");
        let (_run, ran) = run_asked(&mut asked).await;
        ran.send(Ran::Out("b25l".to_owned()))
            .await
            .expect("the link takes a piece");
        while !matches!(from_link(&mut node).await, FromLink::Ran { ask: 7, .. }) {}
        drop((node, writing));
        tokio::time::timeout(PATIENCE, ran.closed())
            .await
            .expect("the link lets the run go in time");
    }

    // A link process older than a carried run can't read one and would
    // end its connection on it, with every ask and lend it carries, so
    // its node hands one only to a link that says it carries them.
    #[tokio::test]
    async fn a_link_that_doesnt_say_it_carries_a_run_is_handed_none() {
        let said = serde_json::to_string(&Request::Carry {
            machine: "kestrel".to_owned(),
            reopens: true,
            hyphae: true,
            senses: true,
            runs: true,
            takes: true,
            stood: true,
            stays: true,
            held: true,
            beside: true,
            braked: true,
            copies: false,
            unbegun: true,
            weighs: true,
            stands: true,
            stops: true,
            starts_of: true,
            entries: true,
        })
        .expect("a carry is said");
        assert!(
            said.contains(",\"runs\":true"),
            "a link that carries one says so: {said}"
        );
        let said = said.replace(",\"runs\":true", "");
        assert!(
            matches!(
                serde_json::from_str::<Request>(&said),
                Ok(Request::Carry { runs: false, .. })
            ),
            "a link that doesn't say it carries one carries none: {said}"
        );
        let asks = Asks::default();
        let (node_end, link_end) = tokio::io::duplex(4096);
        let (reading, writing) = tokio::io::split(node_end);
        let older = older_than(&[Newer::Run]);
        let carrying = tokio::spawn({
            let asks = asks.clone();
            async move {
                to_link(
                    &asks,
                    ("kestrel", older),
                    BufReader::new(reading).lines(),
                    writing,
                    |_| Err("this node takes nothing handed".to_owned()),
                )
                .await;
            }
        });
        let mut link = BufReader::new(link_end).lines();
        assert!(
            link.next_line().await.is_ok_and(|said| said.is_some()),
            "the link is told it carries"
        );
        assert_eq!(
            tokio::time::timeout(PATIENCE, asks.run("kestrel", a_run()))
                .await
                .map(|said| said.map(drop)),
            Ok(Err(
                "kestrel's link here is too old to carry a run".to_owned()
            )),
            "a run is answered here, in time"
        );
        // The next line the link reads is the start handed after it,
        // under the first number: nothing of the run was written.
        let started = tokio::spawn({
            let asks = asks.clone();
            async move { asks.ask("kestrel", reopening()).await }
        });
        let handed = tokio::time::timeout(PATIENCE, link.next_line())
            .await
            .expect("the link is handed the start in time")
            .expect("the link reads on")
            .expect("a start is handed on");
        assert!(
            handed.contains("\"ask\":0") && handed.contains("\"Start\""),
            "the run was never handed on: {handed}"
        );
        started.abort();
        carrying.abort();
    }

    /// A link's asking of its node, as the node's end sees it once
    /// the link said what it carries.
    struct NodeEnd {
        /// The link's first line.
        first: String,
        /// What the link writes its node.
        node: Lines<BufReader<tokio::net::unix::OwnedReadHalf>>,
        /// Where the node writes the link.
        writing: tokio::net::unix::OwnedWriteHalf,
        /// What the link is asked for the other machine.
        asked: mpsc::UnboundedReceiver<Ask>,
    }

    /// A link's asking of its node at a socket in `folder`.
    async fn link_asking(folder: &Path) -> NodeEnd {
        let path = folder.join("node.sock");
        let listener = tokio::net::UnixListener::bind(&path).expect("the node binds");
        let (asks, asked) = mpsc::unbounded_channel();
        tokio::spawn(async move {
            let (taken, _first_taken) = oneshot::channel();
            carry(
                &path,
                ("tern", false),
                &asks,
                &mut (Some(taken), watch::channel(Node::default()).0),
                (
                    &mut watch::channel(None).1,
                    &mut watch::channel(Vec::new()).1,
                ),
            )
            .await
        });
        let (stream, _) = listener.accept().await.expect("the link asks its node");
        let (reading, writing) = stream.into_split();
        let mut node = BufReader::new(reading).lines();
        let first = node.next_line().await.expect("it asks").expect("a line");
        NodeEnd {
            first,
            node,
            writing,
            asked,
        }
    }

    /// The next line a link wrote its node, read from `node`.
    async fn from_link(node: &mut Lines<BufReader<tokio::net::unix::OwnedReadHalf>>) -> FromLink {
        let line = tokio::time::timeout(PATIENCE, node.next_line())
            .await
            .expect("the link says it in time")
            .expect("its connection holds")
            .expect("a line");
        serde_json::from_str(&line).expect("a line from a link")
    }

    /// The run a link is asked for the other machine next, with where
    /// what it says goes, once the link heard that it runs.
    async fn run_asked(asked: &mut mpsc::UnboundedReceiver<Ask>) -> (Run, mpsc::Sender<Ran>) {
        let Some(Ask {
            asked: Asked::Run(run, ran),
            answer,
            ..
        }) = tokio::time::timeout(PATIENCE, asked.recv())
            .await
            .expect("the link is asked in time")
        else {
            panic!("the link was asked what isn't a run");
        };
        let machine = "tern".to_owned();
        answer
            .send(Ok(Response::Running { machine }))
            .expect("the link answers");
        (run, ran)
    }

    /// Hands a link the update `ask` over `writing` and has it
    /// answered, which is the next line the link writes its `node`:
    /// no piece of a run crosses first.
    async fn an_update_is_answered_next(
        writing: &mut tokio::net::unix::OwnedWriteHalf,
        node: &mut Lines<BufReader<tokio::net::unix::OwnedReadHalf>>,
        asked: &mut mpsc::UnboundedReceiver<Ask>,
        ask: u64,
    ) {
        let asked_of = Carried::Update;
        let handed = ToLink::Handed(Box::new(Handed {
            ask,
            asked: asked_of,
            within: None,
        }));
        write(writing, &handed).await.expect("the node hands it");
        let Some(Ask { answer, .. }) = tokio::time::timeout(PATIENCE, asked.recv())
            .await
            .expect("the link is asked in time")
        else {
            panic!("the link is asked the update");
        };
        answer
            .send(Ok(Response::Carrying))
            .expect("the link answers");
        let next = from_link(node).await;
        assert!(
            matches!(&next, FromLink::Answered(Answered { ask: of, .. }) if *of == ask),
            "no piece more crosses untaken: {next:?}"
        );
    }

    // A run that writes faster than its asker reads waits, as it does
    // over a link this machine dialled: the link says eight pieces of
    // it ahead of those its node said were taken, and no more.
    #[tokio::test]
    async fn a_dialled_link_says_it_carries_runs_and_says_no_more_of_one_than_its_node_took() {
        let folder = tempfile::tempdir().expect("a folder");
        let NodeEnd {
            first,
            mut node,
            mut writing,
            mut asked,
        } = link_asking(folder.path()).await;
        let said: Value = serde_json::from_str(&first).expect("a line of JSON");
        assert_eq!(
            (&said["Carry"]["machine"], &said["Carry"]["runs"]),
            (&json!("tern"), &json!(true)),
            "the link says it carries a run for tern: {first}"
        );
        write(&mut writing, &Reply::Ok(Response::Carrying))
            .await
            .expect("the node answers");
        let handed = |ask, asked| {
            ToLink::Handed(Box::new(Handed {
                ask,
                asked,
                within: None,
            }))
        };
        write(&mut writing, &handed(7, Carried::Run(a_run())))
            .await
            .expect("the node hands it");
        let (run, ran) = run_asked(&mut asked).await;
        assert_eq!(run, a_run(), "the run crosses as it was asked");
        // The other machine says twenty pieces, more than the link
        // holds and says together, and the node takes none.
        let saying = tokio::spawn(async move {
            for piece in 0..20 {
                if ran.send(Ran::Out(piece.to_string())).await.is_err() {
                    break;
                }
            }
        });
        let mut pieces = Vec::new();
        let mut answered = false;
        while pieces.len() < 8 || !answered {
            match from_link(&mut node).await {
                FromLink::Ran { ask: 7, ran } => pieces.push(ran),
                FromLink::Answered(Answered {
                    ask: 7,
                    reply: Ok(_),
                }) => answered = true,
                other => panic!("the link says what isn't of the run: {other:?}"),
            }
        }
        let eight: Vec<Ran> = (0..8).map(|piece| Ran::Out(piece.to_string())).collect();
        assert_eq!(pieces, eight, "eight pieces cross, in order");
        // An update handed now is answered before any ninth piece.
        an_update_is_answered_next(&mut writing, &mut node, &mut asked, 8).await;
        write(&mut writing, &ToLink::Took { took: 7 })
            .await
            .expect("the node says one was taken");
        let next = from_link(&mut node).await;
        assert!(
            matches!(&next, FromLink::Ran { ask: 7, ran } if *ran == Ran::Out("8".to_owned())),
            "one more crosses for the one taken: {next:?}"
        );
        // And one alone: an update is answered before any tenth.
        an_update_is_answered_next(&mut writing, &mut node, &mut asked, 9).await;
        // Let go, the link reads no more of it, so the other machine's
        // saying ends rather than waiting on a reader.
        write(&mut writing, &ToLink::Unrun { unrun: 7 })
            .await
            .expect("the node lets it go");
        tokio::time::timeout(PATIENCE, saying)
            .await
            .expect("the run is let go in time")
            .expect("the other machine's saying ends");
    }

    // Both ends joined, as a node and the link its machine was dialled
    // by are: a run saying far more than either holds comes back
    // whole and in order to an asker reading in its own time.
    #[tokio::test]
    async fn a_run_saying_more_than_a_dialled_link_holds_comes_back_whole() {
        let folder = tempfile::tempdir().expect("a folder");
        let NodeEnd {
            node,
            writing,
            mut asked,
            ..
        } = link_asking(folder.path()).await;
        let asks = Asks::default();
        let newest = older_than(&[]);
        let carrying = tokio::spawn({
            let asks = asks.clone();
            async move {
                let taking = |_| Err("this node takes nothing handed".to_owned());
                to_link(&asks, ("tern", newest), node, writing, taking).await;
            }
        });
        let asking = tokio::spawn({
            let asks = asks.clone();
            async move {
                // Asked once the node reaches tern through the link.
                while asks.there("tern").is_none() {
                    tokio::task::yield_now().await;
                }
                asks.run("tern", a_run()).await
            }
        });
        let (run, ran) = run_asked(&mut asked).await;
        assert_eq!(run.command, ["true"], "the run crosses as it was asked");
        tokio::spawn(async move {
            for piece in 0..200 {
                if ran.send(Ran::Out(piece.to_string())).await.is_err() {
                    return;
                }
            }
            let _ = ran.send(Ran::Exited(3)).await;
        });
        let mut said = tokio::time::timeout(PATIENCE, asking)
            .await
            .expect("the run is asked in time")
            .expect("the asker runs")
            .expect("tern runs it");
        let mut whole: Vec<Ran> = (0..200).map(|piece| Ran::Out(piece.to_string())).collect();
        whole.push(Ran::Exited(3));
        assert_eq!(
            all_said(&mut said).await,
            whole,
            "every piece arrives once, in order, and then how it ended"
        );
        carrying.abort();
    }

    /// The entries of a session, as a node asks them of tern.
    fn its_entries() -> Entries {
        Entries {
            session: "0190a7c4-3b6e-7d52-8a11-5c0e9f2b4d67".to_owned(),
            after: None,
            follow: false,
            last: None,
            before: None,
            lean: false,
        }
    }

    /// What a link says it carries where it carries a session's
    /// entries beside the rest, read from the line it says as it
    /// connects, so a build that knows no such word reads a link
    /// that carries none.
    fn carries_entries() -> Carries {
        let said = json!({"Carry": {
            "machine": "tern", "reopens": true, "hyphae": true, "senses": true,
            "runs": true, "takes": true, "entries": true,
        }});
        let request: Request = serde_json::from_value(said).expect("a link's first line");
        let (_, carries) = Carries::asked(&request).expect("a carry says what it carries");
        carries
    }

    /// Says `said` to the node as tern's link would.
    async fn says(link: &mut Link, said: &Value) {
        write(&mut link.writing, said)
            .await
            .expect("the link says it");
    }

    /// Asks tern for a session's entries through `asks`, answering
    /// the number the node handed the ask to the link under, once
    /// the link said tern says them, and where they come out.
    async fn entering(asks: &Asks, link: &mut Link) -> (u64, mpsc::Receiver<Entered>) {
        let mut asking = tokio::spawn({
            let asks = asks.clone();
            async move { asks.entries("tern", its_entries()).await }
        });
        let crossed = tokio::select! {
            biased;
            crossed = link.heard() => crossed,
            said = &mut asking => panic!("the link was handed no entries: {said:?}"),
        };
        let handed: Value = serde_json::from_str(&crossed).expect("a line of JSON");
        assert_eq!(
            handed["asked"],
            json!({"Entries": {"session": its_entries().session}}),
            "the ask crosses as it was asked: {crossed}"
        );
        let ask = handed["ask"].as_u64().expect("the ask's number");
        let machine = "tern".to_owned();
        let reply = Ok(Response::Entering { machine });
        link.say(&FromLink::Answered(Answered { ask, reply })).await;
        let said = asking
            .await
            .expect("the asker runs")
            .expect("tern says them");
        (ask, said)
    }

    /// All that is said of a session's entries through `said`, until
    /// no more is.
    async fn all_entered(said: &mut mpsc::Receiver<Entered>) -> Vec<Entered> {
        let mut heard = Vec::new();
        while let Some(entered) = tokio::time::timeout(PATIENCE, said.recv())
            .await
            .expect("they are said in time")
        {
            heard.push(entered);
        }
        heard
    }

    // A row of 11 December 2026: a node asked a session's entries
    // only of a machine it had dialled, so of two machines one alone
    // could read the other's sessions. The ask now crosses the node's
    // socket to a link the other machine dialled, as a run does, and
    // what is said comes back a line a piece.
    #[tokio::test]
    async fn a_sessions_entries_cross_to_a_dialled_link_and_come_back_in_order() {
        let asks = Asks::default();
        let mut link = Link::carrying(&asks, carries_entries()).await;
        let (ask, mut said) = entering(&asks, &mut link).await;
        for piece in ["b25l", "dHdv"] {
            says(&mut link, &json!({"ask": ask, "entered": {"Out": piece}})).await;
            assert_eq!(
                tokio::time::timeout(PATIENCE, said.recv()).await,
                Ok(Some(Entered::Out(piece.to_owned()))),
                "each piece arrives once, in order"
            );
            // The link is told of each piece its asker took, so it
            // says one more for each.
            hears_took(&mut link, ask).await;
        }
        says(&mut link, &json!({"ask": ask, "entered": "Ended"})).await;
        assert_eq!(
            all_entered(&mut said).await,
            [Entered::Ended],
            "then how they ended, and no more"
        );
    }

    #[tokio::test]
    async fn entries_whose_asker_hangs_up_are_let_go_at_the_link() {
        let asks = Asks::default();
        let mut link = Link::carrying(&asks, carries_entries()).await;
        let (ask, said) = entering(&asks, &mut link).await;
        drop(said);
        let told = link.heard().await;
        assert!(
            matches!(serde_json::from_str(&told), Ok(ToLink::Unrun { unrun }) if unrun == ask),
            "the node lets the ask go: {told}"
        );
    }

    // Entries a link can't ask of the other machine, which is too
    // old for them, have nothing to hand on: their asker hears why,
    // and the link is told no more of them.
    #[tokio::test]
    async fn entries_a_link_cant_ask_are_answered_so_and_no_more_is_said_of_them() {
        let asks = Asks::default();
        let mut link = Link::carrying(&asks, carries_entries()).await;
        let mut asking = tokio::spawn({
            let asks = asks.clone();
            async move { asks.entries("tern", its_entries()).await.map(drop) }
        });
        let crossed = tokio::select! {
            biased;
            crossed = link.heard() => crossed,
            said = &mut asking => panic!("the link was handed no entries: {said:?}"),
        };
        let handed: Value = serde_json::from_str(&crossed).expect("a line of JSON");
        let ask = handed["ask"].as_u64().expect("the ask's number");
        let refused = "tern's mycelium is too old to say a session's entries".to_owned();
        let reply = Err(refused.clone());
        link.say(&FromLink::Answered(Answered { ask, reply })).await;
        assert_eq!(
            asking.await.expect("the asker runs"),
            Err(refused),
            "their asker hears why"
        );
        // Each line the link hears next hands it an ask: none lets go
        // the one it refused.
        let (next, _kept) = entering(&asks, &mut link).await;
        let (last, _held) = entering(&asks, &mut link).await;
        assert!(
            ask < next && next < last,
            "each ask after crosses under a number of its own: {ask}, {next}, {last}"
        );
    }

    #[tokio::test]
    async fn entries_whose_link_drops_tell_their_asker_so() {
        let asks = Asks::default();
        let mut link = Link::carrying(&asks, carries_entries()).await;
        let (ask, mut said) = entering(&asks, &mut link).await;
        says(&mut link, &json!({"ask": ask, "entered": {"Out": "b25l"}})).await;
        drop(link);
        assert_eq!(
            all_entered(&mut said).await,
            [
                Entered::Out("b25l".to_owned()),
                Entered::Failed(
                    "the entries asked of tern were let go before they ended: its link here \
                     dropped, or said more of them than was taken"
                        .to_owned()
                ),
            ],
            "what was said arrives, and then that the ask was let go"
        );
    }

    // A link process older than carried entries can't read the line
    // that hands it the ask and would end its connection on it, with
    // every ask and lend it carries, so its node hands one only to a
    // link that says it carries them.
    #[tokio::test]
    async fn a_link_that_doesnt_say_it_carries_entries_is_handed_none() {
        let asks = Asks::default();
        let mut link = Link::carried_by(&asks).await;
        let refused = tokio::time::timeout(PATIENCE, asks.entries("tern", its_entries()))
            .await
            .map(|said| said.map(|_| ()));
        assert_eq!(
            refused,
            Ok(Err(
                "tern's link here is too old to carry a session's entries".to_owned()
            )),
            "the ask is answered here, in time"
        );
        // The next line the link reads is the start handed after it,
        // under the first number: nothing of the ask was written.
        let started = tokio::spawn({
            let asks = asks.clone();
            async move { asks.ask("tern", reopening()).await }
        });
        let handed = link.heard().await;
        assert!(
            handed.contains("\"ask\":0") && handed.contains("\"Start\""),
            "a session's entries were never handed on: {handed}"
        );
        started.abort();
    }

    /// The next line a link wrote its node, as it reads.
    async fn line_from(node: &mut Lines<BufReader<tokio::net::unix::OwnedReadHalf>>) -> Value {
        let line = tokio::time::timeout(PATIENCE, node.next_line())
            .await
            .expect("the link says it in time")
            .expect("its connection holds")
            .expect("a line");
        serde_json::from_str(&line).expect("a line of JSON")
    }

    /// The entries a link is asked for the other machine next, with
    /// where what is said of them goes, once the link heard that
    /// they are being said.
    async fn entries_asked(
        asked: &mut mpsc::UnboundedReceiver<Ask>,
    ) -> (Entries, mpsc::Sender<Entered>) {
        let Some(Ask {
            asked: Asked::Entries(entries, entered),
            answer,
            ..
        }) = tokio::time::timeout(PATIENCE, asked.recv())
            .await
            .expect("the link is asked in time")
        else {
            panic!("the link was asked what isn't a session's entries");
        };
        let machine = "tern".to_owned();
        answer
            .send(Ok(Response::Entering { machine }))
            .expect("the link answers");
        (entries, entered)
    }

    // The link's half. It says it carries them as it connects, asks
    // its end what its node handed it, and says eight pieces ahead
    // of those its node said were taken and no more, as of a run: a
    // reader that writes faster than its asker reads waits.
    #[tokio::test]
    async fn a_dialled_link_says_it_carries_entries_and_says_no_more_than_its_node_took() {
        let folder = tempfile::tempdir().expect("a folder");
        let NodeEnd {
            first,
            mut node,
            mut writing,
            mut asked,
        } = link_asking(folder.path()).await;
        let said: Value = serde_json::from_str(&first).expect("a line of JSON");
        assert_eq!(
            (&said["Carry"]["machine"], &said["Carry"]["entries"]),
            (&json!("tern"), &json!(true)),
            "the link says it carries a session's entries for tern: {first}"
        );
        write(&mut writing, &Reply::Ok(Response::Carrying))
            .await
            .expect("the node answers");
        let handed = json!({"ask": 7, "asked": {"Entries": {"session": its_entries().session}}});
        write(&mut writing, &handed)
            .await
            .expect("the node hands it");
        let (entries, entered) = entries_asked(&mut asked).await;
        assert_eq!(entries, its_entries(), "the ask crosses as it was handed");
        // The other machine says twenty pieces, more than the link
        // holds and says together, and the node takes none.
        let saying = tokio::spawn(async move {
            for piece in 0..20 {
                if entered.send(Entered::Out(piece.to_string())).await.is_err() {
                    break;
                }
            }
        });
        let mut pieces = Vec::new();
        let mut answered = false;
        while pieces.len() < 8 || !answered {
            let line = line_from(&mut node).await;
            assert_eq!(
                line["ask"],
                json!(7),
                "the link says only of the ask: {line}"
            );
            match line.get("entered") {
                Some(entered) => pieces.push(entered.clone()),
                None => answered = true,
            }
        }
        let eight: Vec<Value> = (0..8)
            .map(|piece| json!({"Out": piece.to_string()}))
            .collect();
        assert_eq!(pieces, eight, "eight pieces cross, in order");
        // An update handed now is answered before any ninth piece.
        an_update_is_answered_next(&mut writing, &mut node, &mut asked, 8).await;
        write(&mut writing, &ToLink::Took { took: 7 })
            .await
            .expect("the node says one was taken");
        assert_eq!(
            line_from(&mut node).await,
            json!({"ask": 7, "entered": {"Out": "8"}}),
            "one more crosses for the one taken"
        );
        // Let go, the link reads no more of them, so the other
        // machine's saying ends rather than waiting on a reader.
        write(&mut writing, &ToLink::Unrun { unrun: 7 })
            .await
            .expect("the node lets it go");
        tokio::time::timeout(PATIENCE, saying)
            .await
            .expect("the ask is let go in time")
            .expect("the other machine's saying ends");
    }

    // Both ends joined, as a node and the link its machine was dialled
    // by are: entries saying far more than either holds come back
    // whole and in order to an asker reading in its own time.
    #[tokio::test]
    async fn entries_saying_more_than_a_dialled_link_holds_come_back_whole() {
        let folder = tempfile::tempdir().expect("a folder");
        let NodeEnd {
            node,
            writing,
            mut asked,
            ..
        } = link_asking(folder.path()).await;
        let asks = Asks::default();
        let carrying = tokio::spawn({
            let asks = asks.clone();
            async move {
                let taking = |_| Err("this node takes nothing handed".to_owned());
                to_link(&asks, ("tern", carries_entries()), node, writing, taking).await;
            }
        });
        let asking = tokio::spawn({
            let asks = asks.clone();
            async move {
                // Asked once the node reaches tern through the link.
                while asks.there("tern").is_none() {
                    tokio::task::yield_now().await;
                }
                asks.entries("tern", its_entries()).await
            }
        });
        let (entries, entered) = entries_asked(&mut asked).await;
        assert_eq!(entries, its_entries(), "the ask crosses as it was asked");
        tokio::spawn(async move {
            for piece in 0..200 {
                if entered.send(Entered::Out(piece.to_string())).await.is_err() {
                    return;
                }
            }
            let _ = entered.send(Entered::Ended).await;
        });
        let mut said = tokio::time::timeout(PATIENCE, asking)
            .await
            .expect("the entries are asked in time")
            .expect("the asker runs")
            .expect("tern says them");
        let mut whole: Vec<Entered> = (0..200)
            .map(|piece| Entered::Out(piece.to_string()))
            .collect();
        whole.push(Entered::Ended);
        assert_eq!(
            all_entered(&mut said).await,
            whole,
            "every piece arrives once, in order, and then how they ended"
        );
        carrying.abort();
    }

    /// A node that takes the link's call and never answers is hung up on,
    /// so the link asks again rather than holding its asks for good.
    #[tokio::test(start_paused = true)]
    async fn a_link_hangs_up_on_a_node_that_never_answers() {
        let folder = tempfile::tempdir().expect("a folder");
        let path = folder.path().join("node.sock");
        let listener = tokio::net::UnixListener::bind(&path).expect("the node binds");
        let (asks, _asked) = mpsc::unbounded_channel();
        let (taken, _first_taken) = oneshot::channel();
        let linking = tokio::spawn(async move {
            carry(
                &path,
                ("tern", false),
                &asks,
                &mut (Some(taken), watch::channel(Node::default()).0),
                (
                    &mut watch::channel(None).1,
                    &mut watch::channel(Vec::new()).1,
                ),
            )
            .await
        });
        let (stream, _) = listener.accept().await.expect("the link asks its node");
        // Held, so the link never reads the node as gone.
        let (reading, _writing) = stream.into_split();
        let mut node = BufReader::new(reading).lines();
        let first = node.next_line().await.expect("it asks").expect("a line");
        assert!(first.contains("Carry"), "the link asks to carry: {first}");
        let error = linking
            .await
            .expect("the asking runs")
            .expect_err("a node that never answers is hung up on");
        assert_eq!(error.kind(), io::ErrorKind::TimedOut, "{error}");
    }

    // A link process older than a quest's ask can't read one, so its
    // node hands one only to a link that says it carries them, as this
    // one does when it connects (KP0L6A 3548e318).
    #[tokio::test]
    async fn a_dialled_link_says_it_carries_a_quests_ask_as_it_connects() {
        let folder = tempfile::tempdir().expect("a folder");
        let path = folder.path().join("node.sock");
        let listener = tokio::net::UnixListener::bind(&path).expect("the node binds");
        let (asks, _asked) = mpsc::unbounded_channel();
        let (taken, _first_taken) = oneshot::channel();
        let linking = tokio::spawn(async move {
            carry(
                &path,
                ("tern", false),
                &asks,
                &mut (Some(taken), watch::channel(Node::default()).0),
                (
                    &mut watch::channel(None).1,
                    &mut watch::channel(Vec::new()).1,
                ),
            )
            .await
        });
        let (stream, _) = listener.accept().await.expect("the link asks its node");
        let (reading, _writing) = stream.into_split();
        let mut node = BufReader::new(reading).lines();
        let first = node.next_line().await.expect("it asks").expect("a line");
        let said: Value = serde_json::from_str(&first).expect("a line of JSON");
        assert_eq!(
            (&said["Carry"]["machine"], &said["Carry"]["hyphae"]),
            (&json!("tern"), &json!(true)),
            "the link says it carries a quest's ask for tern: {first}"
        );
        linking.abort();
    }

    #[test]
    fn a_command_runs_on_a_machine_as_the_dial_that_reached_it_says_or_else_over_ssh_by_name() {
        let asks = Asks::default();
        let words = ["mycelium".to_owned(), "attach".to_owned()];
        asks.know(
            "tern",
            Arc::new(|_: &str, words: &[String]| {
                let mut there = vec!["into-tern".to_owned()];
                there.extend_from_slice(words);
                there
            }),
        );
        assert_eq!(
            asks.way("tern")("tern", &words),
            ["into-tern", "mycelium", "attach"],
            "a machine the node dialled is reached as its dial says"
        );
        assert_eq!(
            asks.way("skiff")("skiff", &words),
            [
                "mycelium",
                "attach",
                "--on",
                "skiff",
                "--",
                "ssh",
                "-t",
                "-o",
                "ServerAliveInterval=5",
                "-o",
                "ServerAliveCountMax=3",
                "--",
                "skiff",
                "mycelium",
                "attach"
            ],
            "one it never dialled is reached over SSH by its name, joined again as it drops"
        );
    }

    // A node that refuses a link's `Carry` answers the same until what
    // it refused changes, and until 6 December 2026 a refused link
    // asked it again twice a second for as long as it ran, a connection
    // and a judgement of its process each time. Each refusal now waits
    // twice as long as the last, thirty seconds at most; a node away,
    // one that never answers and one that carried and hung up are asked
    // again as soon as before, since such a node is restarting and
    // reads its machine ready with no link to ask it through.
    #[test]
    fn a_link_its_node_refuses_waits_twice_as_long_each_time_and_thirty_seconds_at_most() {
        let mut wait = ASKED_AGAIN_AFTER;
        let mut waits = Vec::new();
        for _ in 0..8 {
            let refused = Err(io::Error::other(Refused("it carries none".to_owned())));
            wait = asked_again_after(wait, &refused);
            waits.push(wait.as_millis());
        }
        assert_eq!(
            waits,
            [1000, 2000, 4000, 8000, 16000, 30000, 30000, 30000],
            "twice the last wait after each refusal, and no longer than thirty seconds"
        );
        assert_eq!(
            io::Error::other(Refused("it carries none".to_owned())).to_string(),
            "it carries none",
            "and a refusal reads in the link's log word for word as its node said it"
        );
        for (carried, how) in [
            (Ok(()), "carried, then hung up on"),
            (Err(io::ErrorKind::NotFound.into()), "away"),
            (Err(io::ErrorKind::TimedOut.into()), "never answering"),
            (Err(io::Error::other("the node hung up")), "hanging up"),
            (
                Err(io::Error::other("the node answered {}")),
                "answering what is no answer",
            ),
        ] {
            assert_eq!(
                asked_again_after(Duration::from_secs(30), &carried),
                ASKED_AGAIN_AFTER,
                "a node {how} is asked again as soon as ever, however long the last wait"
            );
        }
    }

    // The same through the asking itself: a node that refuses three
    // times is asked a second, two and four after each, and one that
    // then carries and hangs up is asked again half a second on.
    #[tokio::test(start_paused = true)]
    async fn a_refused_link_asks_its_node_slower_each_time_and_as_soon_as_ever_once_carried() {
        let folder = tempfile::tempdir().expect("a folder");
        let path = folder.path().join("node.sock");
        let listener = tokio::net::UnixListener::bind(&path).expect("the node binds");
        let (_handing, handed) = watch::channel(None);
        let (_asked, _carrying, _taken) = from_node(
            path,
            ("tern", false),
            (handed, watch::channel(Vec::new()).1),
        );
        let mut asked_at = Vec::new();
        for nth in 0..5 {
            let (stream, _) = listener.accept().await.expect("the link asks its node");
            asked_at.push(tokio::time::Instant::now());
            let (reading, mut writing) = stream.into_split();
            let mut asked = BufReader::new(reading).lines();
            let first = asked.next_line().await.expect("it asks").expect("a line");
            assert!(first.contains("Carry"), "the link asks to carry: {first}");
            let reply: Reply = if nth < 3 {
                Err("the process that asked isn't proved the end of its link".to_owned())
            } else {
                Ok(Response::Carrying)
            };
            write(&mut writing, &reply).await.expect("the node answers");
            // Dropped here, so the node hangs up once it has answered.
        }
        let waited: Vec<u128> = asked_at
            .windows(2)
            .map(|pair| (pair[1] - pair[0]).as_millis())
            .collect();
        assert!(
            matches!(
                waited[..],
                [1000..=1100, 2000..=2100, 4000..=4100, 500..=600]
            ),
            "each refusal doubles the wait, and a link once carried starts over: {waited:?}"
        );
    }

    // K205V7's stamps, 10 December 2026: a room's node was started
    // again by hand under a link home dialled, and home's log held
    // no line of it. The room's end of that link is a process apart
    // from its node, which lives through the restart; it said a line
    // only where it couldn't reach its node, and none when one
    // answered again. A machine that dialled reads its far end's
    // lines in its own log, so the end says each going and coming
    // once (the owner's seat, 7c61ac7b).
    #[tokio::test(start_paused = true)]
    async fn a_link_says_once_that_its_node_went_away_and_once_that_one_answers_again() {
        let folder = tempfile::tempdir().expect("a folder");
        let path = folder.path().join("node.sock");
        let listener = tokio::net::UnixListener::bind(&path).expect("the node binds");
        let (_handing, handed) = watch::channel(None);
        let (_asked, carrying, _taken) = from_node(
            path.clone(),
            ("tern", false),
            (handed, watch::channel(Vec::new()).1),
        );
        let mut node = carrying.node();
        tokio::time::timeout(PATIENCE, carries_and_hangs_up(&listener))
            .await
            .expect("the link asks its node");
        // The node goes: nothing is at its socket for three askings.
        drop(listener);
        std::fs::remove_file(&path).expect("its socket goes with it");
        let went = tokio::time::timeout(PATIENCE, node.wait_for(|node| node.away.is_some())).await;
        let went = went
            .expect("the link finds none")
            .expect("the asking stands");
        let since = went.away.expect("away since");
        drop(went);
        let went_away = |said: &[String]| {
            let line =
                "mycelium: this link carries its node's asks of tern, and its node went away";
            said.iter().filter(|said| said.as_str() == line).count()
        };
        // Said at the asking after the one that first found none, and
        // so while the node is away: never by the first, which a node
        // back by the next one would make a going of.
        tokio::time::sleep_until(since + ASKED_AGAIN_AFTER / 2).await;
        let said = crate::lines::said();
        assert_eq!(
            went_away(&said),
            0,
            "said by the first that found none: {said:?}"
        );
        tokio::time::sleep_until(since + ASKED_AGAIN_AFTER + ASKED_AGAIN_AFTER / 2).await;
        let said = crate::lines::said();
        assert_eq!(went_away(&said), 1, "unsaid by the asking after: {said:?}");
        tokio::time::sleep_until(since + ASKED_AGAIN_AFTER * 3 + ASKED_AGAIN_AFTER / 2).await;
        let listener = tokio::net::UnixListener::bind(&path).expect("the node binds anew");
        tokio::time::timeout(PATIENCE, carries_and_hangs_up(&listener))
            .await
            .expect("the link asks the node that came");
        let back = tokio::time::timeout(PATIENCE, node.wait_for(|node| node.answered == 2)).await;
        let back = back
            .expect("a node answers again")
            .expect("the asking stands");
        assert_eq!(back.answered, 2);
        drop(back);

        let said = crate::lines::said();
        assert_eq!(
            went_away(&said),
            1,
            "said once, however many askings found none: {said:?}"
        );
        // None answered from the going until the fourth asking after
        // it, each half a second on.
        let again: Vec<u64> = (said.iter())
            .filter_map(|line| line.split_once("and its node answers again, after "))
            .filter_map(|(_, ms)| ms.strip_suffix(" ms")?.parse().ok())
            .collect();
        assert!(
            matches!(again[..], [2000..=2100]),
            "said once as one answers, with how long none did: {said:?}"
        );
    }

    // A node started again is back by the asking after the one that
    // found it gone, half a second on, where it starts fast: the
    // link lost it for no asking, and says nothing of it, as the
    // owner's seat asked (7c61ac7b).
    #[tokio::test(start_paused = true)]
    async fn a_link_says_nothing_of_a_node_back_by_its_next_asking() {
        let folder = tempfile::tempdir().expect("a folder");
        let path = folder.path().join("node.sock");
        let listener = tokio::net::UnixListener::bind(&path).expect("the node binds");
        let (_handing, handed) = watch::channel(None);
        let (_asked, carrying, _taken) = from_node(
            path,
            ("tern", false),
            (handed, watch::channel(Vec::new()).1),
        );
        let mut node = carrying.node();
        for _ in 0..2 {
            tokio::time::timeout(PATIENCE, carries_and_hangs_up(&listener))
                .await
                .expect("the link asks its node");
        }
        let back = tokio::time::timeout(PATIENCE, node.wait_for(|node| node.answered == 2)).await;
        let back = back
            .expect("a node answers again")
            .expect("the asking stands");
        assert_eq!(back.answered, 2);
        drop(back);

        let said = crate::lines::said();
        let of = |words: &str| said.iter().any(|line| line.contains(words));
        assert!(
            !of("its node went away") && !of("its node answers again"),
            "a node back by the next asking is said to have gone: {said:?}"
        );
    }

    // Our council on the going and coming (000060: F1, F6, F15): no
    // case took the node away a second time, so a link that forgot
    // to say a later going, once it had said the first coming back,
    // passed them all.
    #[tokio::test(start_paused = true)]
    async fn a_link_says_each_going_and_coming_of_its_node() {
        let folder = tempfile::tempdir().expect("a folder");
        let path = folder.path().join("node.sock");
        let mut listener = tokio::net::UnixListener::bind(&path).expect("the node binds");
        let (_handing, handed) = watch::channel(None);
        let (_asked, carrying, _taken) = from_node(
            path.clone(),
            ("tern", false),
            (handed, watch::channel(Vec::new()).1),
        );
        let mut node = carrying.node();
        tokio::time::timeout(PATIENCE, carries_and_hangs_up(&listener))
            .await
            .expect("the link asks its node");
        for answered in 2..=3 {
            // The node goes: nothing is at its socket for three askings.
            drop(listener);
            std::fs::remove_file(&path).expect("its socket goes with it");
            let went = node.wait_for(|node| node.away.is_some());
            let went = tokio::time::timeout(PATIENCE, went).await;
            let went = went
                .expect("the link finds none")
                .expect("the asking stands");
            let since = went.away.expect("away since");
            drop(went);
            tokio::time::sleep_until(since + ASKED_AGAIN_AFTER * 3 + ASKED_AGAIN_AFTER / 2).await;
            listener = tokio::net::UnixListener::bind(&path).expect("the node binds anew");
            tokio::time::timeout(PATIENCE, carries_and_hangs_up(&listener))
                .await
                .expect("the link asks the node that came");
            let back = node.wait_for(|node| node.answered == answered);
            let back = tokio::time::timeout(PATIENCE, back).await;
            let back = back
                .expect("a node answers again")
                .expect("the asking stands");
            assert_eq!(back.answered, answered);
            drop(back);
        }

        let said = crate::lines::said();
        let of = |words: &str| said.iter().filter(|line| line.contains(words)).count();
        assert_eq!(
            (
                of("its node went away"),
                of("its node answers again, after ")
            ),
            (2, 2),
            "each going and each coming back is said once: {said:?}"
        );
    }

    // Our council on the going and coming (000060: F2, F9, F12): a
    // link begun while no node was at its socket said its node
    // «went away», and then that it «answers again», of a node that
    // had never answered it. The machine that dialled reads these
    // lines to tell a node that started again from one that never
    // was, so a first node is said as a first.
    #[tokio::test(start_paused = true)]
    async fn a_link_begun_with_no_node_says_none_answers_yet_and_then_that_one_does() {
        let folder = tempfile::tempdir().expect("a folder");
        let path = folder.path().join("node.sock");
        let (_handing, handed) = watch::channel(None);
        let (_asked, carrying, _taken) = from_node(
            path.clone(),
            ("tern", false),
            (handed, watch::channel(Vec::new()).1),
        );
        let mut node = carrying.node();
        let unanswered =
            tokio::time::timeout(PATIENCE, node.wait_for(|node| node.away.is_some())).await;
        let unanswered = unanswered
            .expect("the first asking ends")
            .expect("the asking stands");
        let since = unanswered.away.expect("away since");
        drop(unanswered);
        tokio::time::sleep_until(since + ASKED_AGAIN_AFTER * 3 + ASKED_AGAIN_AFTER / 2).await;
        let listener = tokio::net::UnixListener::bind(&path).expect("the node binds");
        tokio::time::timeout(PATIENCE, carries_and_hangs_up(&listener))
            .await
            .expect("the link asks the node that came");
        let first = tokio::time::timeout(PATIENCE, node.wait_for(|node| node.answered == 1)).await;
        let first = first.expect("a node answers").expect("the asking stands");
        assert_eq!(first.answered, 1);
        drop(first);

        let said = crate::lines::said();
        let of = |words: &str| said.iter().filter(|line| line.contains(words)).count();
        assert_eq!(
            of("asks of tern, and no node answers it yet"),
            1,
            "said once that none answers a link begun with none: {said:?}"
        );
        assert_eq!(
            of("asks of tern, and a node answers it, after "),
            1,
            "said once as the first node answers, with how long none did: {said:?}"
        );
        assert!(
            of("went away") == 0 && of("answers again") == 0,
            "a node that never answered is said to have gone or come back: {said:?}"
        );
    }

    /// A node at `listener` that takes the next asking of a link,
    /// answers that the link carries, and hangs up.
    async fn carries_and_hangs_up(listener: &tokio::net::UnixListener) {
        let (stream, _) = listener.accept().await.expect("the link asks its node");
        let (reading, mut writing) = stream.into_split();
        let mut asked = BufReader::new(reading).lines();
        let first = asked.next_line().await.expect("it asks").expect("a line");
        assert!(first.contains("Carry"), "the link asks to carry: {first}");
        let reply: Reply = Ok(Response::Carrying);
        write(&mut writing, &reply).await.expect("the node answers");
    }

    // KP0L6A 46da9b43, 7 December 2026: how a take went is a frame an
    // end from before it skips unread, so its asker would wait on
    // nothing.
    #[test]
    fn how_a_take_went_is_asked_only_of_an_end_that_says_it_answers_that() {
        use crate::link::membership::{Membership as _, Realm, VERSION};
        let carried: Carried = serde_json::from_value(json!("Stood")).expect("the ask reads");
        let asked = carried.asked().0;
        let newer = Realm {
            name: "work".to_owned(),
            machine: "kestrel".to_owned(),
        }
        .hello();
        let older = json!({"machine": "kestrel", "realm": "work", "version": VERSION,
            "updates": true, "takes": true});
        let older = serde_json::from_value(older).expect("an older hello reads");
        assert_eq!(
            super::super::cannot_carry(&asked, &newer),
            None,
            "this build's end says it answers that"
        );
        assert_eq!(
            super::super::cannot_carry(&asked, &older),
            Some("say how its take went"),
            "an end whose hello lacks `stood` would skip the frame unread, so it is asked \
             none, in these words"
        );
        assert_eq!(
            super::super::cannot_carry(&Asked::Update, &older),
            None,
            "it is still asked to update"
        );
    }

    // KP0L6A a64e853f, 7 December 2026: a brake is a frame an end
    // from before it skips unread, so its asker would wait on nothing.
    #[test]
    fn a_brake_is_asked_only_of_an_end_that_says_it_hands_one_on() {
        use crate::link::membership::{Membership as _, Realm, VERSION};
        let brake = |said: Value| {
            let carried: Carried = serde_json::from_value(said).expect("a brake reads");
            carried.asked().0
        };
        let newer = Realm {
            name: "work".to_owned(),
            machine: "kestrel".to_owned(),
        }
        .hello();
        // Every word this build says but the brake's, so no other
        // word of a hello stands in for it.
        let mut older = serde_json::to_value(&newer).expect("a hello writes");
        assert_eq!(older["version"], json!(VERSION));
        let said = older.as_object_mut().expect("a hello's words");
        assert_eq!(
            said.remove("stays"),
            Some(json!(true)),
            "this build says it"
        );
        let older = serde_json::from_value(older).expect("an older hello reads");
        for said in [json!({"Stays": {}}), json!({"Stays": {"lift": true}})] {
            assert_eq!(
                super::super::cannot_carry(&brake(said.clone()), &newer),
                None,
                "this build's end says it hands one on"
            );
            assert_eq!(
                super::super::cannot_carry(&brake(said), &older),
                Some("be asked to stay on the build it runs"),
                "an end whose hello lacks `stays` would skip the frame unread, so it is \
                 asked none, in these words"
            );
        }
        assert_eq!(
            super::super::cannot_carry(&Asked::Update, &older),
            None,
            "it is still asked to update"
        );
    }

    // An ask how sessions stand is a frame an end from before it
    // skips unread, so its asker would wait on nothing: it is put
    // only to an end whose hello says it hands one on.
    #[test]
    fn how_sessions_stand_is_asked_only_of_an_end_that_says_it_hands_the_ask_on() {
        use crate::link::membership::{Membership as _, Realm, VERSION};
        let said = json!({"Stands": {"sessions": ["s-harbour"]}});
        let carried: Carried = serde_json::from_value(said).expect("the ask reads");
        let asked = carried.asked().0;
        let newer = Realm {
            name: "work".to_owned(),
            machine: "kestrel".to_owned(),
        }
        .hello();
        // Every word this build says but this ask's, so no other
        // word of a hello stands in for it.
        let mut older = serde_json::to_value(&newer).expect("a hello writes");
        assert_eq!(older["version"], json!(VERSION));
        let words = older.as_object_mut().expect("a hello's words");
        assert_eq!(
            words.remove("stands"),
            Some(json!(true)),
            "this build says it"
        );
        let older = serde_json::from_value(older).expect("an older hello reads");
        assert_eq!(
            super::super::cannot_carry(&asked, &newer),
            None,
            "this build's end says it hands one on"
        );
        assert_eq!(
            super::super::cannot_carry(&asked, &older),
            Some("say how a session stands there"),
            "an end whose hello lacks `stands` would skip the frame unread, so it is asked \
             none, in these words"
        );
        assert_eq!(
            super::super::cannot_carry(&Asked::Update, &older),
            None,
            "it is still asked to update"
        );
    }

    // An ask of a room's starts is a frame an end from before it
    // skips unread, so its asker would wait on nothing: it is put
    // only to an end whose hello says it hands one on.
    #[test]
    fn a_rooms_starts_are_asked_only_of_an_end_that_says_it_hands_the_ask_on() {
        use crate::link::membership::{Membership as _, Realm, VERSION};
        let newer = Realm {
            name: "work".to_owned(),
            machine: "kestrel".to_owned(),
        }
        .hello();
        // Every word this build says but this ask's, so no other
        // word of a hello stands in for it.
        let mut older = serde_json::to_value(&newer).expect("a hello writes");
        assert_eq!(older["version"], json!(VERSION));
        let words = older.as_object_mut().expect("a hello's words");
        assert_eq!(
            words.remove("starts_of"),
            Some(json!(true)),
            "this build says it"
        );
        let older = serde_json::from_value(older).expect("an older hello reads");
        for act in ["stop", "resume", "list"] {
            let said = json!({"StartsOf": act});
            let carried: Carried = serde_json::from_value(said).expect("the ask reads");
            let asked = carried.asked().0;
            assert_eq!(
                super::super::cannot_carry(&asked, &newer),
                None,
                "this build's end says it hands one on, to {act}"
            );
            assert_eq!(
                super::super::cannot_carry(&asked, &older),
                Some("stop, resume or list a room's starts"),
                "an end whose hello lacks `starts_of` would skip the frame unread, so it \
                 is asked none to {act}, in these words"
            );
        }
        assert_eq!(
            super::super::cannot_carry(&Asked::Update, &older),
            None,
            "it is still asked to update"
        );
    }

    // The owner's seat, 10 December 2026 (bfa76e77): the far end of a
    // link holds a start for its restarting node no longer than the
    // start's asker waits, which the asking end says on the frame. A
    // node that asks through an end another machine dialled knows
    // that wait and its end does not, so the node hands it with the
    // ask.
    #[tokio::test]
    async fn a_node_hands_a_dialled_link_how_long_a_starts_asker_still_waits() {
        let asks = Asks::default();
        let mut link = Link::carried_by(&asks).await;
        let start: Start =
            serde_json::from_value(json!({"work": {}, "command": ["pi"]})).expect("a start");
        let mut asking = tokio::spawn({
            let asks = asks.clone();
            async move {
                asks.ask_within("tern", start, Duration::from_secs(40))
                    .await
            }
        });
        let crossed = tokio::select! {
            biased;
            crossed = link.heard() => crossed,
            said = &mut asking => panic!("the link was handed no start: {said:?}"),
        };
        let handed: Value = serde_json::from_str(&crossed).expect("a line of JSON");
        assert!(
            handed["asked"]["Start"].is_object(),
            "the node hands the start: {crossed}"
        );
        assert!(
            handed["within"]
                .as_u64()
                .is_some_and(|within| (20_000..=40_000).contains(&within)),
            "with what is left of its asker's forty seconds, in milliseconds: {crossed}"
        );
        asking.abort();
    }
}
