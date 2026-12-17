//! How the holds a machine's relayed starts began on another ended,
//! over the link between the two.
//!
//! A start relayed to another machine is counted by the node that
//! relayed it and begun by the node it went to, whose book alone
//! learns how its hold ended ([`crate::wire::relayed_ended`]). So
//! the end on the machine that began the holds asks its own node how
//! those the other machine relayed ended ([`End::ask_ended`]) and
//! tells the other end ([`Frame::EndedHere`]), which gives what it
//! hears to its node, the one that counted the starts
//! ([`End::take_ended`]).
//!
//! An end is told, and what it tells is taken, where it is proved
//! the machine it says or is this machine's worker
//! ([`End::tells_ends`]), and only where its hello says it takes the
//! telling. An end asks no oftener than [`ASKED_EVERY`] and one ask
//! at a time, and tells nothing of an answer that holds no end it
//! hasn't told ([`Ends::learned`]): a link at rest costs its node one
//! read of its book a minute and the other end nothing.
//!
//! An end the other machine dialled runs apart from its node and
//! asks at the node's socket, which proves it the end of its link.
//! One the node keeps in its own process is no such asker, so it
//! reads and writes the book its node handed its links
//! ([`Asks::ends_read_of`]), and asks nothing until one is handed.

use super::biddings::Woke;
use crate::link::frames::read_and_sent::send;
use crate::link::frames::tally::Counted;
use crate::link::hands::ToNode;
use crate::link::membership::Hello;
use crate::link::presence::told::started::{Unasked, answered};
use crate::link::starts::Asks;
use crate::link::{End, Frame};
use crate::store::Store;
use crate::wire::relayed_ended::{Answered, Asked, HoldEnded, MOST, Told};
use crate::wire::{Request, Response};
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use std::{fmt, io};
use tokio::io::AsyncWrite;
use tokio::sync::{mpsc, watch};
use tokio::time::Instant;

/// The book of starts of this machine's node, as an end the node
/// keeps in its own process reads and writes it.
pub trait Book: Send + Sync {
    /// How the holds on this machine whose newest start `from`
    /// relayed ended.
    fn relayed_ended(&self, from: &str) -> Answered;
    /// Keeps how holds on `from` `ended`: how many starts say an end
    /// from now, and how many of those its file took no line of.
    fn ended_from(&self, from: &str, ended: &[HoldEnded]) -> (usize, usize);
}

/// The book a node handed the links it keeps in its own process.
#[derive(Clone)]
pub(in crate::link::asks) struct Handed(Arc<dyn Book>);

impl fmt::Debug for Handed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a node's book of starts")
    }
}

impl Asks {
    /// Hands each link the node keeps in its own process the node's
    /// `book` of starts, so each reads of it how the holds the other
    /// machine relayed ended and gives it what the other end tells:
    /// the node says it once, as it starts. A link the other machine
    /// dialled hears nothing of it and asks at the node's socket.
    pub fn ends_read_of(&self, book: Arc<dyn Book>) {
        self.moves_said()
            .send_modify(|woke| woke.ends = Some(Handed(book)));
    }

    /// The book the node handed its links: none until it hands one.
    #[cfg(test)]
    pub(crate) fn ends_read(&self) -> Option<Arc<dyn Book>> {
        let Handed(book) = self.moves_said().borrow().ends.clone()?;
        Some(book)
    }
}

/// How often at the most an end asks its node how the holds the
/// other machine relayed ended. An end asks as it says its presences
/// and at each keep, a minute apart, so one at rest asks once a
/// minute and a busy one no oftener than this.
pub(in crate::link) const ASKED_EVERY: Duration = Duration::from_secs(45);

/// What one ask of the node found: its answer, or why it gave none.
pub(in crate::link) type Found = Result<Answered, Unasked>;

/// Why a telling the other end said is dropped, a bit each.
#[derive(Clone, Copy)]
enum Dropped {
    /// The other end is neither proved nor this machine's worker.
    Untold = 1,
    /// It is past the wire's bounds ([`Told::amiss`]).
    Amiss = 2,
    /// This end reaches no node to give it.
    Nodeless = 4,
}

/// Where an end's asking of its node stands.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Ask {
    /// No ask is out.
    Rests,
    /// An ask is out, so no second one goes while it is.
    Out,
    /// Its node refused an ask, so this end asks no more.
    Stopped,
}

/// Where each telling taken of the other end goes, over the one
/// before it: none until one is taken.
type Last = watch::Sender<Option<Vec<HoldEnded>>>;

/// What an end holds of asking its node how the holds the other
/// machine relayed ended, of telling the other end, and of giving
/// its node what the other end tells.
pub(in crate::link) struct Ends {
    /// Whether the other end's hello says it takes a telling
    /// (`ended_here`).
    takes: bool,
    /// Where its asking stands.
    asking: Ask,
    /// When this end last asked.
    asked: Option<Instant>,
    /// The ends it told last.
    told: Vec<HoldEnded>,
    /// Whether what it told last is owed once more.
    again: bool,
    /// Each way an ask found nothing, said once a link.
    unasked: BTreeSet<Unasked>,
    /// Which causes a telling was dropped for were said, a bit each.
    dropped: u8,
    /// Where each ask's answer goes, for the link's loop.
    learning: mpsc::UnboundedSender<Found>,
    /// Where each ask's answer comes out.
    pub(in crate::link) answers: mpsc::UnboundedReceiver<Found>,
    /// The other end's last telling, and what gives it to the node
    /// for as long as this is held, from the first telling taken.
    heard: Option<(Last, ToNode)>,
}

impl Default for Ends {
    fn default() -> Self {
        let (learning, answers) = mpsc::unbounded_channel();
        Self {
            takes: false,
            asking: Ask::Rests,
            asked: None,
            told: Vec::new(),
            again: false,
            unasked: BTreeSet::new(),
            dropped: 0,
            learning,
            answers,
            heard: None,
        }
    }
}

impl Ends {
    /// What an end holds as it opens, the other end having said
    /// `other`: nothing asked and nothing told.
    pub(in crate::link) fn opening(other: &Hello) -> Self {
        Self {
            takes: other.ended_here,
            ..Self::default()
        }
    }

    /// Whether this end asks its node at `now`: only for an end it
    /// `tells` whose hello takes a telling, never while an ask is
    /// out nor once its node refused one, and no oftener than
    /// [`ASKED_EVERY`].
    pub(in crate::link) fn due(&self, tells: bool, now: Instant) -> bool {
        let paced = |asked: Instant| now.duration_since(asked) >= ASKED_EVERY;
        self.takes && tells && self.asking == Ask::Rests && self.asked.is_none_or(paced)
    }

    /// Notes that this end asks at `now`.
    pub(in crate::link) const fn asked(&mut self, now: Instant) {
        self.asking = Ask::Out;
        self.asked = Some(now);
    }

    /// What this end tells the other of what an ask `found`, and why
    /// it found nothing where the log is yet to say that way on this
    /// link. An answer is told whole, cut to [`MOST`], where it holds
    /// an end this link hasn't told, and once more at the next ask:
    /// the node that counted a start keeps an end only once the
    /// start has landed in its book, and one it holds costs it
    /// nothing. Nothing is told to an end it doesn't `tell`. A node
    /// that can't read the ask or answers it with an error would say
    /// the same each minute, so this end then asks no more.
    pub(in crate::link) fn learned(
        &mut self,
        tells: bool,
        found: Found,
    ) -> (Vec<HoldEnded>, Option<Unasked>) {
        self.asking = match found {
            Err(Unasked::Refused | Unasked::Failed) => Ask::Stopped,
            Ok(_) | Err(Unasked::NoNode | Unasked::Unanswered) => Ask::Rests,
        };
        let mut ended = match found {
            Ok(answered) => answered.ended,
            Err(why) => return (Vec::new(), self.unasked.insert(why).then_some(why)),
        };
        ended.truncate(MOST);
        let news = ended.iter().any(|one| !self.told.contains(one));
        if !tells || ended.is_empty() || !(news || self.again) {
            return (Vec::new(), None);
        }
        self.again = news;
        self.told.clone_from(&ended);
        (ended, None)
    }

    /// Whether `why` is yet to be said on this link, which marks it
    /// said.
    const fn first(&mut self, why: Dropped) -> bool {
        let bit = why as u8;
        let first = self.dropped & bit == 0;
        self.dropped |= bit;
        first
    }
}

/// How an end reaches its machine's node's book of starts.
enum Node {
    /// By the book the node handed the links it keeps in its own
    /// process, as this end last heard of it.
    Own(watch::Receiver<Woke>),
    /// At the node's socket, for an end the other machine dialled.
    Apart(PathBuf),
}

impl Node {
    /// The book or the socket this end asks now: nothing where its
    /// node keeps it and has handed its links no book.
    fn reach(&self) -> Option<Reach> {
        match self {
            Self::Own(told) => {
                let Handed(book) = told.borrow().ends.clone()?;
                Some(Reach::Book(book))
            }
            Self::Apart(node) => Some(Reach::Socket(node.clone())),
        }
    }
}

/// What an end asks of its node's book of starts.
enum Reach {
    /// The book itself, in the node's own process.
    Book(Arc<dyn Book>),
    /// The node's socket.
    Socket(PathBuf),
}

impl Reach {
    /// How the holds on this machine that `from` relayed ended, or
    /// why its node said none. A book is read apart from the link's
    /// thread: it is the node's lock and as many starts as it holds.
    async fn relayed_ended(self, from: String) -> Found {
        match self {
            Self::Book(book) => {
                let read = tokio::task::spawn_blocking(move || book.relayed_ended(&from));
                read.await.map_err(|_| Unasked::Failed)
            }
            Self::Socket(node) => {
                let ask = Request::RelayedEnded(Asked { from: Some(from) });
                let read = |answer: Response| match answer {
                    Response::RelayedEnded(answered) => Some(answered),
                    _ => None,
                };
                answered(&node, &ask, read).await
            }
        }
    }

    /// Gives the node what `told` says, or says why its book keeps
    /// less than the whole of it.
    async fn ended_from(self, told: Told) -> Result<(), String> {
        match self {
            Self::Book(book) => {
                let kept = move || book.ended_from(&told.from, &told.ended);
                match tokio::task::spawn_blocking(kept).await {
                    Ok((_, 0)) => Ok(()),
                    Ok((_, unwritten)) => Err(format!(
                        "its file took no line of {unwritten} of them, which it keeps while \
                         its node runs"
                    )),
                    Err(_) => Err("the keeping of them failed".to_owned()),
                }
            }
            Self::Socket(node) => {
                let noted = |answer: Response| matches!(answer, Response::Noted).then_some(());
                let given = answered(&node, &Request::EndedFrom(told), noted).await;
                given.map_err(|why| why.to_string())
            }
        }
    }
}

/// Gives this machine's node, by `node`, each telling of `from` that
/// `heard` brings: the last alone, since each is a whole answer of
/// its node and so says all an earlier one did; one at a time, and
/// on its own, so the link's loop never waits on the node. Why a
/// telling isn't kept whole is said where it is another cause than
/// the last said.
fn giving(node: Node, from: String, mut heard: watch::Receiver<Option<Vec<HoldEnded>>>) -> ToNode {
    ToNode(tokio::spawn(async move {
        let mut said = String::new();
        while heard.changed().await.is_ok() {
            let Some(ended) = heard.borrow_and_update().clone() else {
                continue;
            };
            let told = Told {
                from: from.clone(),
                ended,
            };
            let given = match node.reach() {
                Some(reach) => reach.ended_from(told).await,
                None => Err("its node handed this link no book of starts".to_owned()),
            };
            if let Err(why) = given
                && why != said
            {
                said!(
                    "mycelium: how holds ended on {from}, as it told, isn't kept whole by this \
                     machine's book of starts: {why}"
                );
                said = why;
            }
        }
    }))
}

impl<S: Store> End<S> {
    /// Whether the other end is one told how the holds it relayed
    /// ended, and one whose telling is taken: a machine proved the
    /// one it says ([`Self::proved`]), or this machine's worker,
    /// which a start it relays is let in as whatever proved its
    /// link. How a hold ended is said to the machine that relayed
    /// its start, and is its machine's alone to say.
    const fn tells_ends(&self) -> bool {
        self.proved() || self.worker
    }

    /// How this end reaches its machine's node's book of starts: as
    /// an end its node keeps, as one the other machine dialled, or
    /// not at all, as an end with no node.
    fn ends_node(&self) -> Option<Node> {
        // An end the other machine dialled is woken too, by what
        // its node writes it, which hands it no book.
        if self.handed_on.dialled {
            return self.node.clone().map(Node::Apart);
        }
        self.moved.clone().map(Node::Own)
    }

    /// Asks this machine's node, away from the link's loop, how the
    /// holds the other machine relayed to it ended, where an ask is
    /// due ([`Ends::due`]) and this end reaches a book or a socket
    /// to ask. Its answer comes out where the link's loop hears it
    /// ([`Self::ended_learned`]).
    pub(in crate::link) fn ask_ended(&mut self) {
        let now = Instant::now();
        if !self.handed_on.ended.due(self.tells_ends(), now) {
            return;
        }
        let Some(reach) = self.ends_node().and_then(|node| node.reach()) else {
            return;
        };
        self.handed_on.ended.asked(now);
        let (from, learning) = (self.other.clone(), self.handed_on.ended.learning.clone());
        tokio::spawn(async move {
            // The link has ended once nothing hears this.
            let _ = learning.send(reach.relayed_ended(from).await);
        });
    }

    /// Tells the other end what an ask of this machine's node
    /// `found` of the holds it relayed, where there is something to
    /// tell ([`Ends::learned`]), and says in the log each way an ask
    /// found nothing, once a link.
    pub(in crate::link) async fn ended_learned(
        &mut self,
        found: Found,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        let tells = self.tells_ends();
        let (ended, unasked) = self.handed_on.ended.learned(tells, found);
        if let Some(why) = unasked {
            let more = match why {
                Unasked::Refused | Unasked::Failed => "; this link asks no more",
                Unasked::NoNode | Unasked::Unanswered => "",
            };
            said!(
                "mycelium: {}'s node can't say how the holds {other} relayed to it ended, so \
                 {other} is told none: {why}{more}",
                self.here,
                other = self.other
            );
        }
        if ended.is_empty() {
            return Ok(());
        }
        send(writing, &Frame::EndedHere { ended }).await
    }

    /// Takes what the other end told of how holds ended on it, for
    /// this machine's node, which counted the starts that began
    /// them. It is dropped, and the log says so once a link for each
    /// cause, where the other end is none this end tells
    /// ([`Self::tells_ends`]), where the telling is past the wire's
    /// bounds ([`Told::amiss`]), and where this end reaches no node.
    /// The node hears the last telling taken ([`giving`]).
    pub(in crate::link) fn take_ended(&mut self, ended: Vec<HoldEnded>) {
        let told = Told {
            from: self.other.clone(),
            ended,
        };
        let other = &self.other;
        if !self.tells_ends() {
            if self.handed_on.ended.first(Dropped::Untold) {
                said!(
                    "mycelium: {other} told how holds ended on it over a link that neither \
                     proves its name nor reaches a worker of this machine's, so they are dropped"
                );
            }
            return;
        }
        if let Some(amiss) = told.amiss() {
            if self.handed_on.ended.first(Dropped::Amiss) {
                said!(
                    "mycelium: {other} told how holds ended on it in a telling that is \
                     dropped whole: {amiss}"
                );
            }
            return;
        }
        if self.handed_on.ended.heard.is_none() {
            let Some(node) = self.ends_node() else {
                if self.handed_on.ended.first(Dropped::Nodeless) {
                    said!(
                        "mycelium: {other} told how holds ended on it, which this end has no \
                         node to give, so they are dropped"
                    );
                }
                return;
            };
            let (last, heard) = watch::channel(None);
            let to_node = giving(node, told.from, heard);
            self.handed_on.ended.heard = Some((last, to_node));
        }
        if let Some((last, _)) = &self.handed_on.ended.heard {
            last.send_replace(Some(told.ended));
        }
    }
}
