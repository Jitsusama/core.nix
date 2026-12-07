//! A lend handed over a link: the end of a machine that lends to the
//! other end's hands it the budget its lend file names for it, the key
//! with it, so the other machine's sessions call their model straight
//! from there rather than through this machine. The handing end sends it
//! as the link comes up and again every [`EVERY`], so a changed file or a
//! new key reaches it within that, and takes it back within
//! [`LOOKED_EVERY`] of a cut, of `hands` leaving its lend file or of
//! spend-watch saying its budget is spent, saying so again every
//! [`EVERY`] while it hands nothing. The
//! handed end takes one only over a link its far key proved, and gives
//! it to its node the way the node's asks come: from the node's own
//! process, for a link it keeps, or over the connection carrying its
//! asks, for one the other machine dialled ([`super::carried`]). The node
//! takes it only from there, and only from the machine it borrows from,
//! and keeps it in memory, and through its own start in a file kept
//! in memory ([`crate::lend::lender`]), for
//! [`crate::lend::lender::HANDED_LASTS`] past the last it was handed
//! while a link reaches its lender, and for up to
//! [`crate::lend::lender::HANDED_APART_MOST`] while none does.
//! To a worker its lend file names and that isn't cut off, each hand, a
//! budget or a take-back alike, carries the tokens the lender feeds too
//! ([`crate::lend::lender::feeds`]), which the worker writes where its
//! node is told to. Feeds ride only a hand said, so while none can be
//! made (its key not had, its lend file unread) none is fed.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use tokio::sync::{mpsc, watch};

use super::runs::RunSaid;
use crate::client::Client;
use crate::lend::Hands;
use crate::lend::lender::{Hand, Lender, Unhanded};
use crate::wire::{Request, Response};

/// How often a lend is handed again over a link that stays up: soon
/// enough that a key turned over at its source reaches every machine
/// within the hour, and seldom enough that running the key's command
/// costs nothing worth counting.
pub const EVERY: Duration = Duration::from_secs(10 * 60);

/// How often the handing end reads whether it still hands the other end
/// a budget, its cuts and its lend file both, without having the key: so
/// a cut, or `hands` dropped from its lend, takes back what was handed
/// within a minute rather than at the next [`EVERY`].
pub const LOOKED_EVERY: Duration = Duration::from_secs(60);

/// Handing a lend to the other end of one link, for as long as it is
/// held: dropping it stops it, as the link ends.
pub(super) struct Handing(tokio::task::JoinHandle<()>);

impl Handing {
    /// Hands `machine` what `lender` says it hands it, through `saying`
    /// to the link's loop, now and every [`EVERY`] after, looking every
    /// [`LOOKED_EVERY`] whether it still does, until the loop is gone or
    /// this is dropped. Where `feeding`, as it is for a worker alone,
    /// each hand carries what the lender feeds.
    pub(super) fn start(
        lender: Arc<Lender>,
        machine: String,
        saying: mpsc::UnboundedSender<RunSaid>,
        feeding: bool,
    ) -> Self {
        Self::start_paced(lender, machine, saying, feeding, (LOOKED_EVERY, EVERY))
    }

    /// Hands as [`Self::start`] does, looking and handing again at the
    /// paces `(looked, every)`. Where the lender hands `machine` nothing
    /// now, as a cut, its file or its spend-watch says, it takes back what
    /// it handed, and says so again every `every` while it still hands
    /// nothing, as it would hand a budget again, so a take-back the other
    /// end lost is said anew. A file that can't be read leaves what was
    /// handed standing until it lapses, as a key not had does, since it
    /// says nothing of whether the machine is handed one ([`unhanded`]).
    /// Why is said in the log each time it changes, never once a turn
    /// nor again at each link-up, since the lender notes what was said
    /// of the machine last ([`Lender::notes_anew`]),
    /// where a cut or the file hands it nothing as where one refuses.
    /// A lender that reads no lend file hands no machine anything, and
    /// says nothing of it.
    pub(super) fn start_paced(
        lender: Arc<Lender>,
        machine: String,
        saying: mpsc::UnboundedSender<RunSaid>,
        feeding: bool,
        (looked, every): (Duration, Duration),
    ) -> Self {
        Self(tokio::spawn(async move {
            let mut looking = tokio::time::interval(looked);
            // When it last said something, and whether that handed a
            // budget or took one back, so a link that comes up with
            // nothing to hand takes back what an older link handed.
            let mut said_last: Option<Said> = None;
            loop {
                looking.tick().await;
                let handing_now = |said: &Said| said.handed && said.at.elapsed() < every;
                let said = match lender.hand_for(&machine) {
                    Ok(Hand::Budget) if said_last.as_ref().is_some_and(handing_now) => None,
                    Ok(Hand::Budget) => match lender.handing(&machine).await {
                        Ok(Some(hands)) => {
                            lender.notes_none(&machine);
                            said_last = Some(Said::now(true));
                            Some(hands)
                        }
                        Ok(None) => taken_back(&mut said_last, every),
                        // A key not had leaves what was handed standing,
                        // and is asked again at the next look.
                        Err(why) => {
                            note(&lender, &machine, &why);
                            None
                        }
                    },
                    Ok(Hand::Nothing(why)) => {
                        match why {
                            Some(why) => note(&lender, &machine, &why),
                            None => lender.notes_none(&machine),
                        }
                        taken_back(&mut said_last, every)
                    }
                    Err(why) => unhanded(&lender, &machine, why, &mut said_last, every),
                };
                if let Some(mut said) = said {
                    // A mint runs only when a token is due, within its
                    // command's 30 s, and the hand waits for it. A cut
                    // machine's take-back is fed nothing.
                    if feeding
                        && lender.feeds_to(&machine)
                        && let Some(feeds) = lender.feeds()
                    {
                        said.feeds = feeds.fed(jiff::Timestamp::now().as_second()).await;
                    }
                    if saying.send(RunSaid::Hands(said)).is_err() {
                        return;
                    }
                }
            }
        }))
    }
}

/// What a link's handing said last, and when.
struct Said {
    at: tokio::time::Instant,
    /// Whether it handed a budget, rather than took one back.
    handed: bool,
}

impl Said {
    fn now(handed: bool) -> Self {
        Self {
            at: tokio::time::Instant::now(),
            handed,
        }
    }
}

/// What takes back what was handed: where nothing was said yet, a budget
/// was handed, or it was last taken back `every` ago or more; none where
/// a take-back was said since.
fn taken_back(said_last: &mut Option<Said>, every: Duration) -> Option<Hands> {
    let due = said_last
        .as_ref()
        .is_none_or(|said| said.handed || said.at.elapsed() >= every);
    due.then(|| {
        *said_last = Some(Said::now(false));
        Hands::taken_back()
    })
}

/// What a look says where the lender hands `machine` nothing it can tell,
/// as `why` says, given what was `said` last: a lend file that can't be
/// read says nothing of this machine, so what was handed stands until it
/// lapses, and a bad edit on the maker never stops every room's model
/// calls at once; one that reads and refuses takes it back.
fn unhanded(
    lender: &Lender,
    machine: &str,
    why: Unhanded,
    said_last: &mut Option<Said>,
    every: Duration,
) -> Option<Hands> {
    match why {
        Unhanded::Unread(why) => {
            note(lender, machine, &why);
            None
        }
        Unhanded::Refused(why) => {
            note(lender, machine, &why);
            taken_back(said_last, every)
        }
    }
}

/// Says in the log why `machine` is handed nothing, where it differs from
/// what `lender` last said of it.
fn note(lender: &Lender, machine: &str, why: &str) {
    if lender.notes_anew(machine, why) {
        said!("mycelium: {machine} is handed no lend: {why}");
    }
}

impl Drop for Handing {
    fn drop(&mut self) {
        self.0.abort();
    }
}

/// Handing what `from`, the machine at the other end, last handed this
/// one on to this machine's node at `node`, from the node's own process,
/// for as long as it is held: dropping it stops it, as the link ends.
pub(super) struct ToNode(tokio::task::JoinHandle<()>);

impl Drop for ToNode {
    fn drop(&mut self) {
        self.0.abort();
    }
}

/// Gives what `from` last `handed` this machine to its node at `node`,
/// for a link the node keeps in its own process, which is the one asker
/// of its socket it takes a lend from. One at a time and the last alone,
/// so an older lend never reaches the node after a newer one; it runs on
/// its own, so the link's loop never waits on the node, and what the node
/// refuses is said in the log.
pub(super) fn to_node(
    node: PathBuf,
    from: &str,
    mut handed: watch::Receiver<Option<Hands>>,
) -> ToNode {
    let from = from.to_owned();
    ToNode(tokio::spawn(async move {
        while handed.changed().await.is_ok() {
            let Some(hands) = handed.borrow_and_update().clone() else {
                continue;
            };
            let asked = Request::Hands {
                from: from.clone(),
                hands,
            };
            let node = node.clone();
            let reply =
                tokio::task::spawn_blocking(move || Client::connect(&node)?.ask(&asked)).await;
            let why = match reply {
                Ok(Ok(Ok(Response::Handed))) => continue,
                Ok(Ok(Ok(other))) => format!("its node answered {other:?}"),
                Ok(Ok(Err(why))) => why,
                Ok(Err(error)) => format!("its node didn't answer: {error}"),
                Err(error) => format!("handing it on stopped: {error}"),
            };
            said!("mycelium: what {from} handed this machine isn't taken: {why}");
        }
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lend_that_cant_be_read_leaves_the_hand_and_one_that_refuses_takes_it_back() {
        let every = Duration::from_secs(3600);
        let lender = Lender::handed(false, false);
        let noted = || {
            crate::lines::said()
                .iter()
                .filter(|said| **said == "mycelium: skiff is handed no lend: a lend isn't JSON")
                .count()
        };
        let mut said_last = Some(Said::now(true));
        let unread = || Unhanded::Unread("a lend isn't JSON".to_owned());
        assert!(
            unhanded(&lender, "skiff", unread(), &mut said_last, every).is_none(),
            "a lend that can't be read says nothing"
        );
        assert!(
            said_last.as_ref().is_some_and(|said| said.handed),
            "so what was handed stands"
        );
        assert_eq!(noted(), 1, "and why is said");
        assert!(
            unhanded(&lender, "skiff", unread(), &mut said_last, every).is_none(),
            "as at the next look"
        );
        assert_eq!(noted(), 1, "where the same why is said no more");
        let refused = Unhanded::Refused("spend-watch won't let room be spent".to_owned());
        let taken = unhanded(&lender, "skiff", refused, &mut said_last, every);
        assert!(
            taken.is_some_and(|hands| hands.is_taken_back()),
            "a lend that reads and refuses takes it back"
        );
        assert!(
            said_last.as_ref().is_some_and(|said| !said.handed),
            "and that is what was said last"
        );
        assert!(unhanded(&lender, "skiff", unread(), &mut said_last, every).is_none());
        assert_eq!(
            noted(),
            2,
            "a why that comes back after another is said again"
        );
    }
}
