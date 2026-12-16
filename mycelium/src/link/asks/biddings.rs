//! A bidding the other end's node keeps, told over a link for this
//! machine's node to keep beside its own: whose is taken, how long
//! one may be and how many wait on the node, and the giving of each
//! to it from the node's own process, which is the one asker its
//! node takes one from ([`crate::wire::Bidden`]).
//!
//! A link this machine's node keeps gives its node what it hears. One
//! the other machine dialled runs apart from the node, which takes a
//! bidding from such an end only where the other machine is the one
//! that made this one: so such a link gives its node what its maker
//! tells, lets any other machine's go and says so once. What an end
//! tells of its own node's is in `biddings/told.rs`.

use crate::client::Client;
use crate::lend::Hands;
use crate::link::hands::ToNode;
use crate::link::membership::Hello;
use crate::link::starts::{Asking, Starting};
use crate::link::{Arrivals, End};
use crate::store::Store;
use crate::wire::{Bidden, Request, Response};
use serde_json::Value;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU8, Ordering};
use tokio::sync::mpsc::error::TrySendError;
use tokio::sync::{mpsc, watch};

mod told;

pub(in crate::link) use told::{Woke, wakes_of};

/// How many biddings heard wait on this machine's node at once. One
/// heard while as many wait is let go, so an end that tells them
/// faster than the node keeps them grows nothing here.
pub(in crate::link) const WAITING_MOST: usize = 64;

/// How many bytes a bidding told holds at the most, written as JSON,
/// where this end gives it to its node: one a node keeps holds under
/// half of them, and a longer one is let go. So what waits on the
/// node is [`WAITING_MOST`] times this at the most.
pub(in crate::link) const LONGEST: usize = 4096;

/// How many letters of why the node kept none the log shows.
const WHY_SHOWN: usize = 200;

/// What the other end says that this machine's node takes, as the
/// link's end holds it to give: the lend it handed last, and each
/// bidding it told.
pub(in crate::link) struct ForNode {
    /// What the other end handed this machine last.
    pub(in crate::link) hands: watch::Sender<Option<Hands>>,
    /// Each bidding it told, in the order told.
    biddings: mpsc::Sender<Value>,
    /// Which reasons a bidding was let go for have been said on this
    /// link, a bit each, so each is said once.
    said: AtomicU8,
    /// What this end holds of telling the other end the biddings its
    /// own node keeps.
    telling: told::Telling,
    /// Whether the other machine dialled this link, so that this end
    /// runs apart from its machine's node.
    dialled: bool,
}

/// What [`ForNode`] gives, as what hands it to the node reads it.
pub(in crate::link) struct FromEnd {
    /// What the other end handed this machine last.
    pub(in crate::link) hands: watch::Receiver<Option<Hands>>,
    /// Each bidding it told, in the order told.
    pub(in crate::link) biddings: mpsc::Receiver<Value>,
}

/// What a link's end gives its machine's node and what reads it,
/// with nothing handed and nothing told.
pub(in crate::link) fn for_node() -> (ForNode, FromEnd) {
    let (hands, handed) = watch::channel(None);
    let (biddings, told) = mpsc::channel(WAITING_MOST);
    let for_node = ForNode {
        hands,
        biddings,
        said: AtomicU8::new(0),
        telling: told::Telling::default(),
        dialled: false,
    };
    let from_end = FromEnd {
        hands: handed,
        biddings: told,
    };
    (for_node, from_end)
}

/// What an end gives its machine's node and what reads it, as
/// [`for_node`] has them, the end holding what it tells the other end
/// as that end's hello, `other`, and whether this end's way in
/// releases its machine (`releases`) have it, and whether the other
/// machine dialled the link as `starting` says.
pub(in crate::link) fn for_end(
    other: &Hello,
    releases: bool,
    starting: Option<&Starting>,
) -> (ForNode, FromEnd) {
    let (mut for_node, from_end) = for_node();
    for_node.telling = told::Telling::opening(other, releases);
    let asking = starting.and_then(|starting| starting.asking.as_ref());
    for_node.dialled = matches!(asking, Some(Asking::Dialled));
    (for_node, from_end)
}

impl ForNode {
    /// Lays `bidding` to wait on this machine's node, behind those
    /// told before it, or says why it can't wait.
    fn bid(&self, bidding: Value) -> Result<(), LetGo> {
        self.biddings
            .try_send(bidding)
            .map_err(|unsent| match unsent {
                TrySendError::Full(_) => LetGo::Crowded,
                TrySendError::Closed(_) => LetGo::Uncarried,
            })
    }

    /// Whether this end made the other end's machine, as the way it
    /// came in by says, whatever the two hellos show.
    const fn made(&self) -> bool {
        self.telling.made
    }

    /// Whether `why` is yet to be said on this link, which marks it
    /// said.
    fn first(&self, why: LetGo) -> bool {
        let bit = 1 << why as u8;
        self.said.fetch_or(bit, Ordering::Relaxed) & bit == 0
    }
}

/// Why a bidding the other end told is let go.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LetGo {
    /// No key proved the other end to be its machine.
    Unproved,
    /// This end's way in releases the other end's machine, as the end
    /// that made it does.
    MadeHere,
    /// The other end is neither a machine this one tells its carries
    /// with nor the one that made it.
    NotItsOwn,
    /// The other end dialled the link and isn't the machine that made
    /// this one.
    Dialled,
    /// No node here takes one.
    Nodeless,
    /// It is longer than [`LONGEST`].
    Long,
    /// This link hands its machine's node nothing: none asks
    /// through it, or what gave it biddings ended.
    Uncarried,
    /// As many as may wait on the node do.
    Crowded,
}

impl LetGo {
    /// What the log says of `other` telling one let go for this.
    fn said(self, other: &str) -> String {
        match self {
            Self::Unproved => {
                format!("{other} told a bidding over a link its key didn't prove, which is dropped")
            }
            Self::NotItsOwn => format!(
                "{other} told a bidding, which is taken only over a link whose two ends tell \
                 each other their carries or from the machine that made this one, so it is \
                 dropped"
            ),
            Self::Dialled => format!(
                "{other} told a bidding over a link it dialled, which is taken only from the \
                 machine that made this one, so it is dropped"
            ),
            Self::MadeHere => format!(
                "{other} told a bidding, which is taken from no machine this one made, so it \
                 is dropped"
            ),
            Self::Nodeless => format!("{other} told a bidding, which no node here takes"),
            Self::Long => {
                format!("{other} told a bidding longer than {LONGEST} bytes, which is dropped")
            }
            Self::Uncarried => format!(
                "{other} told a bidding over a link that hands this machine's node nothing, \
                 so it is dropped"
            ),
            Self::Crowded => format!(
                "{other} told a bidding while {WAITING_MOST} wait on this machine's node, so \
                 it is dropped"
            ),
        }
    }
}

/// Whether a bidding is taken from the other end of a link: one a
/// key `proven` to be its machine, where the two ends tell each other
/// their carries (`shows`) or that end made this machine (`maker`),
/// and where a `node` here takes it. Never one this end made
/// (`made_here`), whatever else is so of it: a link whose way
/// releases the other end shows no carries today, and this stands
/// where that is ever otherwise. Over a link the other machine
/// `dialled` only the machine that made this one is taken from: this
/// end runs apart from its node there, which takes one such an end
/// hands it from its maker alone.
const fn whose(
    (proven, dialled): (bool, bool),
    made_here: bool,
    (shows, maker): (bool, bool),
    node: bool,
) -> Result<(), LetGo> {
    if !proven {
        Err(LetGo::Unproved)
    } else if made_here {
        Err(LetGo::MadeHere)
    } else if !(shows || maker) {
        Err(LetGo::NotItsOwn)
    } else if dialled && !maker {
        Err(LetGo::Dialled)
    } else if !node {
        Err(LetGo::Nodeless)
    } else {
        Ok(())
    }
}

/// Whether `bidding` is short enough to give the node, written as
/// JSON.
fn short(bidding: &Value) -> Result<(), LetGo> {
    if bidding.to_string().len() > LONGEST {
        return Err(LetGo::Long);
    }
    Ok(())
}

impl<S: Store> End<S> {
    /// Takes a `bidding` the other end told, for this machine's node.
    /// A bidding stands for what the person bid, so it is taken only
    /// from a machine its key proved that is either one the two ends
    /// tell each other their carries with or the one that made this
    /// machine, and over a link the other machine dialled only the
    /// one that made this machine: never a worker's, whose frame is
    /// passed to here, nor that of a machine this one made, which is
    /// refused by what this end's own way says of it; only where a
    /// node here takes it, and only one no longer than [`LONGEST`].
    /// The log says why one is
    /// let go, each reason once a link. What the bidding says is the
    /// node's to read and refuse.
    pub(in crate::link) fn take_bidding(&self, bidding: Value) {
        let own = (self.shows, self.made_by_other());
        let made_here = self.arrivals == Arrivals::Tells || self.handed_on.made();
        let by = (self.proven, self.handed_on.dialled);
        let taken = whose(by, made_here, own, self.node.is_some())
            .and_then(|()| short(&bidding))
            .and_then(|()| self.handed_on.bid(bidding));
        let Err(why) = taken else {
            return;
        };
        if self.handed_on.first(why) {
            said!("mycelium: {}", why.said(&self.other));
        }
    }
}

/// Gives each bidding `from` told, as `told` brings them, to this
/// machine's node at `node`: from the node's own process, for a link
/// the node keeps, and from this end's own, for one `from` dialled,
/// which the node proves the end of its link with the machine that
/// made it. One at a time and in the order told, so the node
/// never takes an older word of a change after a newer one; it runs
/// on its own, so the link's loop never waits on the node. One the
/// node keeps none of is counted by why ([`Unkept`]), and the log
/// says it of each why's first, its tenth and each ten times as
/// many ([`Unkepts::heard`]).
pub(super) fn to_node(node: PathBuf, from: &str, mut told: mpsc::Receiver<Value>) -> ToNode {
    let from = from.to_owned();
    ToNode(tokio::spawn(async move {
        let mut unkept = Unkepts::default();
        while let Some(bidding) = told.recv().await {
            let asked = Request::Bidden(Bidden {
                from: from.clone(),
                bidding,
            });
            let node = node.clone();
            let reply =
                tokio::task::spawn_blocking(move || Client::connect(&node)?.ask(&asked)).await;
            let (kind, why) = match reply {
                Ok(Ok(Ok(Response::Bidding(_)))) => continue,
                Ok(Ok(Ok(_))) => (Unkept::Another, "its node answered no bidding".to_owned()),
                Ok(Ok(Err(why))) => (Unkept::Refused, why),
                Ok(Err(error)) => (Unkept::Silent, format!("its node didn't answer: {error}")),
                Err(error) => (Unkept::Stopped, format!("giving it stopped: {error}")),
            };
            if let Some(line) = unkept.heard(kind, &from, &why) {
                said!("{line}");
            }
        }
    }))
}

/// Why this machine's node kept none of a bidding given it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Unkept {
    /// The node refused it, saying why.
    Refused,
    /// The node answered, and not with a bidding.
    Another,
    /// The node gave no answer.
    Silent,
    /// The asking itself stopped.
    Stopped,
}

impl Unkept {
    /// What the count of its kind is said to be of.
    const fn of(self) -> &'static str {
        match self {
            Self::Refused => "its node refused",
            Self::Another => "its node answered otherwise",
            Self::Silent => "its node gave no answer to",
            Self::Stopped => "whose giving stopped",
        }
    }
}

/// How many biddings one link gave its node that the node kept none
/// of, by why.
#[derive(Debug, Default)]
struct Unkepts([u64; 4]);

impl Unkepts {
    /// Counts one `from` told that the node kept none of for `kind`,
    /// and gives the log's line of it where it is that kind's first
    /// on this link, its tenth or ten times as many again, with how
    /// many there were: what the node refuses holds words of the
    /// bidding itself, so a machine that told another with each
    /// would else write a line a bidding. `why` is shown by its first
    /// [`WHY_SHOWN`] letters, none of them one that ends a line or
    /// doesn't show, since some of it is the other machine's to write.
    fn heard(&mut self, kind: Unkept, from: &str, why: &str) -> Option<String> {
        let many = &mut self.0[kind as usize];
        *many = many.saturating_add(1);
        let many = *many;
        if many != 10_u64.pow(many.ilog10()) {
            return None;
        }
        let shown = why.chars().take(WHY_SHOWN);
        let why: String = shown
            .map(|c| if crate::declared::escaped(c) { ' ' } else { c })
            .collect();
        let of = kind.of();
        let count = match many {
            1 => format!("the first of this link {of}, and the next is said when there are ten"),
            many => format!(
                "{many} of this link {of} so far, and the next is said when there are {}",
                many.saturating_mul(10)
            ),
        };
        Some(format!(
            "mycelium: a bidding {from} told this machine isn't kept: {why}; {count}"
        ))
    }
}

#[cfg(test)]
mod tests;
