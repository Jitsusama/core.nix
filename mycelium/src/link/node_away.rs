//! A start the other end asks while this machine's node is away, as
//! it is for the seconds a take of a build restarts it.
//!
//! A link another machine dialled runs apart from its node and hands
//! it each start over the node's socket. While the node restarts no
//! node answers there, and until 9 December 2026 such a start was
//! refused at once, though nothing of it had left this link: an asker
//! that placed a session in those seconds lost it to a restart it
//! could not see. This end alone sees its node come back, since its
//! own asking of the node ([`super::carried::from_node`]) is taken
//! anew then, so the start is held here until that happens and
//! handed on once: the hold asks nothing by itself and dials
//! nothing.
//!
//! The asker isn't told how long it is held, so the hold ends
//! before its asker stops waiting: the end that asks says on the
//! start's frame how long its asker still waits, and the start is
//! held no longer than that less what a node may take to begin it
//! ([`BEFORE_ASKER`]), nor longer than [`NAMED_HELD`]. An end built
//! before 10 December 2026 says no wait, and most askers wait thirty
//! seconds at the least, so of its starts one that names itself
//! ([`crate::wire::Start::once`]) is held [`NAMED_HELD`]: where it
//! lands after its asker gave up it is joined by the same start
//! asked again. One that names nothing and says no wait is not
//! held: it would be a session nobody knows of, and an asker past
//! every machine's room waits as little as a moment.
//! A node away [`AWAY_MOST`] is not restarting, and nothing is held
//! for it. Not held, or past its bound, or where [`HELD_MOST`] are
//! held already, a start is refused in the words it always was.
//!
//! A node that comes back may have been started with other networks
//! to guard than the one that went, and this end judges machines by
//! what its node guards. So each time a node answers this end's
//! asking, whether it took the asks or refused them, the first as
//! the end began among them, the end asks it again what it guards
//! ([`guards_again`]). An answer it reads is what it judges by from
//! the next machine it hears or says; where it reads none, the
//! answer it held stands.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::sync::{Semaphore, watch};

use super::carried::{Left, Node};
use super::starts::Starting;
use super::{End, successor};
use crate::guarded::{Guarded, Kept};
use crate::store::Store;

/// How long a start is held for its node to come back, at the
/// most, and how long one that names itself is held whose asker
/// said no wait: five seconds short of the thirty most askers wait
/// at the least.
pub(super) const NAMED_HELD: Duration = Duration::from_secs(25);

/// How long before its asker stops waiting a held start is handed
/// on or refused, at the latest: what a node may take to begin a
/// start it is handed, so the answer reaches an asker that still
/// waits.
pub(super) const BEFORE_ASKER: Duration = Duration::from_secs(10);

/// How long a node may have been away for a start to be held for it
/// still. A node that restarts is back in seconds; one away a
/// minute has stopped, and a start held for it would only wait out
/// its bound for the refusal it gets at once, which is also what
/// tells its asker to pass the machine over.
pub(super) const AWAY_MOST: Duration = Duration::from_secs(60);

/// The most starts one link holds at once. A node seconds old is
/// handed them one after another, [`HANDED_APART`] apart, so eight
/// are all handed on two seconds after it came back, well inside
/// the hold.
pub(super) const HELD_MOST: usize = 8;

/// How long after its node came back, or after the start handed on
/// before it, a held start is handed on: no two reach a node that
/// just started in the same instant.
pub(super) const HANDED_APART: Duration = Duration::from_millis(250);

/// How a start no node was there to take fared while it was held.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Held {
    /// A node answered since and the start's turn came inside its
    /// bound: it is handed on.
    Back,
    /// This link holds nothing: its node keeps it in its own
    /// process, or its asking of the node has ended with the link.
    Never,
    /// It names nothing and its asker said no wait, so nothing would
    /// find it again.
    Unnamed,
    /// Its asker waits only this much longer, too little for a hold
    /// to end [`BEFORE_ASKER`] it.
    Brief(Duration),
    /// The node has been away this long, past [`AWAY_MOST`].
    Gone(Duration),
    /// [`HELD_MOST`] are held already.
    Full,
    /// Its bound ran out, with a node `back` by then or with none.
    Late {
        /// Whether a node had answered, so only its turn came late.
        back: bool,
    },
}

/// Whether `error`, which connecting to this machine's node ended
/// in, says that no node is there: its socket is gone, or nothing
/// listens at it, as while a node restarts. Any other end of a
/// connect, a socket this account may not open among them, is a
/// refusal no wait mends.
pub(super) fn no_node_there(error: &std::io::Error) -> bool {
    use std::io::ErrorKind::{ConnectionRefused, NotFound};
    matches!(error.kind(), NotFound | ConnectionRefused)
}

/// How long a start no node was there to take may be held, or why
/// it is not: one whose asker stops waiting at `until`, as its
/// frame said, until [`BEFORE_ASKER`] that and no longer than
/// [`NAMED_HELD`], whether it names itself or not, and not at all
/// where that leaves nothing; one whose asker said no wait,
/// [`NAMED_HELD`] where it is `named` and not at all where it is
/// not.
pub(super) fn held_most(
    named: bool,
    until: Option<tokio::time::Instant>,
) -> Result<Duration, Held> {
    let Some(until) = until else {
        return if named {
            Ok(NAMED_HELD)
        } else {
            Err(Held::Unnamed)
        };
    };
    let left = until.saturating_duration_since(tokio::time::Instant::now());
    let most = left.saturating_sub(BEFORE_ASKER).min(NAMED_HELD);
    if most.is_zero() {
        Err(Held::Brief(left))
    } else {
        Ok(most)
    }
}

/// When the line of each start that says how long its asker still
/// waits was read off the link, by its ask, until the link's loop
/// hears that start ([`Self::heard`]). A frame waits its turn
/// between the two, behind the shares said before it for seconds
/// or minutes, and a wait counted from when it was heard would be
/// longer than its asker's by that much.
#[derive(Clone, Default)]
pub(super) struct StartsRead(Arc<Mutex<HashMap<u64, tokio::time::Instant>>>);

impl StartsRead {
    /// The most starts kept so at once: a far end sets how many it
    /// asks. One read past these takes the place of the one read
    /// longest ago, which is then counted from when it is heard.
    const MOST: usize = 1024;

    /// Keeps that `frame` was read now, where it is such a start.
    /// Not every start read is heard ([`Self::heard`]): one refused
    /// ahead of its hearing, as a worker's plain start is, leaves
    /// its moment here. So where the most are kept, the one read
    /// longest ago gives way, since it is the likeliest to be one
    /// nobody will hear; turning the newest away instead left a
    /// link that had refused a thousand starts counting every start
    /// after from its hearing, for good (our council, 000013).
    pub(super) fn read(&self, frame: &super::Frame) {
        let super::Frame::Start {
            ask,
            within: Some(_),
            ..
        } = frame
        else {
            return;
        };
        let Ok(mut read) = self.0.lock() else {
            return;
        };
        if read.len() >= Self::MOST && !read.contains_key(ask) {
            let oldest = read
                .iter()
                .min_by_key(|(_, at)| **at)
                .map(|(kept, _)| *kept);
            if let Some(oldest) = oldest {
                read.remove(&oldest);
            }
        }
        read.insert(*ask, tokio::time::Instant::now());
    }

    /// When the start asked as `ask` was read off the link, which is
    /// kept no longer: now, for one not kept.
    pub(super) fn heard(&self, ask: u64) -> tokio::time::Instant {
        let read = (self.0.lock().ok()).and_then(|mut read| read.remove(&ask));
        read.unwrap_or_else(tokio::time::Instant::now)
    }
}

/// What a link holds a start by while its node is away.
#[derive(Clone)]
pub(super) struct Away {
    /// What this link's asking of its node knows of it, where the
    /// link asks it for its asks; none for a link its node keeps in
    /// its own process, which holds nothing.
    node: Option<watch::Receiver<Node>>,
    /// Where the link's end says to that asking that it let its
    /// machine's claim go; none where the link asks no node.
    left: Option<Left>,
    /// A place for each start held.
    held: Arc<Semaphore>,
    /// The turn to be handed on, one start at a time.
    turn: Arc<tokio::sync::Mutex<()>>,
    /// Which of the node's answers ([`Node::answered`]) a start was
    /// last said refused at with no hold, so a far end that asks on
    /// fills no log: one line until a node answers again.
    said: Arc<Mutex<Option<u64>>>,
}

impl Away {
    /// What holds starts for a link whose `asking` of its node says
    /// what it knows of it, or holds none where it is none.
    pub(super) fn new(asking: Option<(watch::Receiver<Node>, Left)>) -> Self {
        let (node, left) = asking.unzip();
        Self {
            node,
            left,
            held: Arc::new(Semaphore::new(HELD_MOST)),
            turn: Arc::new(tokio::sync::Mutex::new(())),
            said: Arc::new(Mutex::new(None)),
        }
    }

    /// Says the link's end let its machine's claim go to a newer
    /// link, so its asking asks the node no more ([`Left`]).
    pub(super) fn leaves(&self) {
        if let Some(left) = &self.left {
            left.leaves();
        }
    }

    /// What this link's asking of its node last knew of it, where
    /// the link asks one: whether it is gone, which an end says the
    /// far end ([`super::presence::told::going`]).
    pub(super) fn node(&self) -> Option<Node> {
        self.node.as_ref().map(|node| *node.borrow())
    }

    /// How often a node has answered this link's asking so far, read
    /// before a start is handed on, so a node that came back between
    /// that handing and the hold is not waited on again.
    pub(super) fn seen(&self) -> Option<u64> {
        self.node.as_ref().map(|node| node.borrow().answered)
    }

    /// Holds a start no node was there to take until a node answers
    /// this link's asking anew since `seen`, and then until its turn
    /// among those held, and says how it fared ([`Held`]): handed on
    /// only where both came inside `most`, which is how long it may
    /// be held or why it is not ([`held_most`]).
    pub(super) async fn back(&self, seen: Option<u64>, most: Result<Duration, Held>) -> Held {
        let (Some(mut node), Some(seen)) = (self.node.clone(), seen) else {
            return Held::Never;
        };
        let most = match most {
            Ok(most) => most,
            Err(unheld) => return unheld,
        };
        let away = node.borrow().away.map(|since| since.elapsed());
        if let Some(away) = away.filter(|away| *away >= AWAY_MOST) {
            return Held::Gone(away);
        }
        let Ok(_held) = Arc::clone(&self.held).try_acquire_owned() else {
            return Held::Full;
        };
        let mut back = false;
        let turn = async {
            if node.wait_for(|node| node.answered != seen).await.is_err() {
                return Held::Never;
            }
            back = true;
            let _turn = self.turn.lock().await;
            tokio::time::sleep(HANDED_APART).await;
            Held::Back
        };
        let held = tokio::time::timeout(most, turn).await;
        held.unwrap_or(Held::Late { back })
    }

    /// Whether a start refused with no hold is still to be said on
    /// the log: the first since a node last answered this link's
    /// asking, and no other until one answers again.
    pub(super) fn says(&self) -> bool {
        let at = self.seen();
        let mut said = self
            .said
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        *said != at && {
            *said = at;
            true
        }
    }
}

/// What a link's end keeps of the networks its node guards: what it
/// is started with, or that none answered where it is started with
/// nothing of a node's.
pub(super) fn guards_of(starting: Option<&Starting>) -> Kept {
    starting.map_or_else(|| Guarded::of_no_node().into(), |one| one.guarded.clone())
}

/// The asking again of what a node guards, until it is dropped.
pub(super) struct GuardsAgain(tokio::task::JoinHandle<()>);

impl Drop for GuardsAgain {
    fn drop(&mut self) {
        self.0.abort();
    }
}

/// The most a link waits before it leaves to begin again because an
/// answer of the networks its node guards moved what a machine held
/// by its reach is taken for ([`End::leave_spread`]): ten seconds.
pub(super) const LEAVES_WITHIN: Duration = Duration::from_secs(10);

/// How a link leaves where it ends to begin again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Leaves {
    /// In the keep that ends it.
    AtOnce,
    /// After its part of [`LEAVES_WITHIN`]: a machine at either end
    /// left the hold its reach put it in as this end came to hold an
    /// answer of the networks its node guards, and the judging that
    /// followed ends the link, so it is one of as many as that
    /// answer reached. A judging that ends no link takes the mark
    /// back, and so an ending for any other cause leaves at once.
    Spread,
}

impl<S: Store> End<S> {
    /// Waits, as the link leaves to begin again, where it leaves
    /// spread ([`Leaves::Spread`]): a
    /// part of [`LEAVES_WITHIN`] read from the other machine's name,
    /// whole seconds ([`successor::spread`]), which the log is told.
    /// One answer of a node reaches every link another machine
    /// dialled into its machine, and links begun together keep
    /// together, so each would leave in the second the others do and
    /// be dialled again in one second too.
    pub(super) async fn leave_spread(&mut self) {
        if self.homed.leaves != Leaves::Spread {
            return;
        }
        let after = successor::spread(&self.other).as_secs() % LEAVES_WITHIN.as_secs();
        said!(
            "{}'s link to {other} leaves in {after} s, a part of {} s read from {other}'s \
             name, so the links that one answer of {}'s node ends aren't all dialled again \
             in one second",
            self.here,
            LEAVES_WITHIN.as_secs(),
            self.here,
            other = self.other
        );
        tokio::time::sleep(Duration::from_secs(after)).await;
    }
}

/// Has the end that keeps `guarded` ask its node again what it
/// guards each time a node answers that end's asking, as `node`
/// tells it ([`Node::answered`]), the first answer among them: the
/// end asked once before its asking began, and a node that went and
/// came between the two is told from none other by the count. The
/// ask waits on a socket, so the end puts it apart from the link's
/// own work. It ends with what it answers, or with the asking.
pub(super) fn guards_again(guarded: Kept, mut node: watch::Receiver<Node>) -> GuardsAgain {
    GuardsAgain(tokio::spawn(async move {
        let mut seen = 0;
        loop {
            let anew = node.wait_for(|node| node.answered != seen).await;
            let Ok(answered) = anew.map(|node| node.answered) else {
                return;
            };
            seen = answered;
            guarded.ask_again().await;
        }
    }))
}
