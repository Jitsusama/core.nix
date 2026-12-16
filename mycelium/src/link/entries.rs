//! A session's entries across a link. Those the other end asks of
//! this machine are handed to this machine's own node, for the
//! machine at the link's other end, and what that node's reader says
//! is sent back a piece at a time, no faster than the asker takes it
//! ([`RUN_WINDOW`]); a refusal names this machine, since the asker
//! would otherwise read it as its own node's.
//!
//! What a session wrote is the person's, and this machine's node is
//! the one that judges who is answered it
//! ([`crate::wire::EntriesFor`]): this end tells it which machine the
//! link reaches, that the link proved it, and whether this
//! machine's record names it as its maker
//! ([`End::vouches_for_its_maker`]). A link proves the machine it
//! reaches by the key it came in by, by this node's own dial of a
//! line of its SSH file ([`End::proved`]), or by its own program's
//! dial of a machine it held to a name before its hello
//! ([`End::dialled_as_booked`]): of two machines only one dials,
//! so the key alone had the one that dialled say nothing to the
//! other. It hands on nothing for an end weighed as a worker, a
//! machine lent beside this one among them, nor over a link that
//! proved nothing, and says so in its log, once for each reason
//! as it changes.
//!
//! That is of entries asked as the machine's. Those an end asks
//! for a session, naming it as the ask's `asker`, are handed on as
//! that session's ([`crate::wire::EntriesAs`]) over any link that
//! proved its far end, a worker's too: its node judges a session
//! with the machine the link proved, and answers none of them as
//! the person's. An `asker` that is no session's id, a null among
//! them, is refused here, never read as none. Where the asking
//! end says its node judged that session to run looser than
//! strictly fenced (`looser`), this end hands that word on as it
//! came: it is the asking machine's own, this machine's node is
//! the one that weighs it, and it is said only with an `asker`.
//!
//! No more than [`AT_ONCE`] are answered over one link at a time,
//! and no more than [`FOLLOWS_AT_ONCE`] of those that follow, which
//! take turns of their own since each holds one for as long as it
//! is answered; the next of either is refused, never held to wait.
//! Those asked for a session are counted apart from those asked as
//! the machine's, as many of each: agents ask in numbers no person
//! does, and counted together theirs had the person's own refused.
//! The end keeps no clock of its own over an answer: its node ends
//! its reader at a bound of its own, and an ask is let go as the
//! other end says so ([`super::Frame::Unentries`]) or the link ends.
//! One whose asker takes nothing and lets go of nothing keeps its
//! place for as long as the link stands, which costs that asker its
//! own asks alone.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use serde::{Deserialize, Deserializer, Serialize};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::sync::{Semaphore, mpsc, oneshot};

use super::runs::{RUN_WINDOW, RunSaid, RunningHere};
use super::{Dialled, End, Frame, Refused};
use crate::store::Store;
use crate::wire::{self, Entered, Entries, EntriesAs, EntriesFor, Reply, Request, Response};

/// How many asks for entries that don't follow one link has
/// answered at once.
pub(super) const AT_ONCE: usize = 2;

/// How many asks that follow one link has answered at once, of
/// their own and apart from [`AT_ONCE`]: counted with the rest, two
/// pages left open on one machine's sessions had every read of that
/// machine refused. It is as many as this machine's node answers of
/// follows made over links in all, so an end refuses no follow its
/// node would answer, and bounds an asker that keeps to no count.
pub(super) const FOLLOWS_AT_ONCE: usize = crate::node::entries_bounds::FOLLOWS_AFAR_AT_ONCE;

/// The most letters of a reader's bytes one frame carries: those of
/// [`crate::run::PIECE`] bytes in base64, the most a node says in
/// one piece.
pub(super) const PIECE_MOST: usize = crate::run::PIECE.div_ceil(3) * 4;

/// A session's entries as one end asks them of the other: which,
/// and the session that asks them where its machine's node proved
/// one. With no `asker` the person asks, or a node for itself.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Wanted {
    /// The entries asked.
    #[serde(flatten)]
    pub entries: Entries,
    /// The session that asks, by its id. Left out when none does.
    #[serde(default, deserialize_with = "asker_said")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asker: Option<String>,
    /// Whether that session's own machine's node judged it to run
    /// looser than strictly fenced. Left out when not, and where
    /// no session asks.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub looser: bool,
}

/// The session that asks a session's entries of another machine,
/// as its own machine's node proved and judged it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asker {
    /// The session, by its id.
    pub session: String,
    /// Whether its node judged it to run looser than strictly
    /// fenced, so the machine asked may read it a session its
    /// own node keeps and may send.
    pub looser: bool,
}

/// Reads an `asker` that is said. A null is one said, of no id's
/// shape: read as none, a session's ask would be answered as the
/// person's own.
pub(super) fn asker_said<'de, D>(said: D) -> Result<Option<String>, D::Error>
where
    D: Deserializer<'de>,
{
    Option::<String>::deserialize(said).map(|id| Some(id.unwrap_or_default()))
}

impl Wanted {
    /// `entries` as the session `asker` asks them, or as none does.
    #[must_use]
    pub fn by(asker: Option<Asker>, entries: Entries) -> Self {
        let looser = asker.as_ref().is_some_and(|one| one.looser);
        Self {
            entries,
            asker: asker.map(|one| one.session),
            looser,
        }
    }
}

/// The entries the other end asked of this machine, while they are
/// read.
#[derive(Default)]
pub(super) struct Entering {
    /// Each ask being answered, by its number.
    here: HashMap<u64, Answering>,
    /// Why the last ask refused before its node was asked was, as
    /// the log last said it.
    refused: Option<String>,
}

/// An ask for entries while it is answered.
struct Answering {
    /// What reads it, and how far ahead of its asker.
    reading: RunningHere,
    /// Whether it follows, and so holds a turn of the follows' own.
    follows: bool,
    /// Whether a session asks it, and so it holds a turn of the
    /// sessions' own.
    as_session: bool,
}

impl Entering {
    /// Why an ask that `follows` or doesn't, made `as_session` or
    /// as the machine's, is refused where as many of its kind as
    /// one link has answered at once are being answered, naming
    /// `here` and, of a session's, that kind; none where it has a
    /// turn. The asks
    /// answered are the count, read anew for each ask and kept
    /// nowhere beside them: one said again under a number that
    /// stands takes that ask's place where it has a turn, so the
    /// turn moves to the kind it now says and none is left held,
    /// and ends the ask that stood where it is refused, as the
    /// refusal ends all under its number.
    fn busy(&self, follows: bool, as_session: bool, here: &str) -> Option<String> {
        let alike = |ask: &&Answering| ask.follows == follows && ask.as_session == as_session;
        let at_once = self.here.values().filter(alike).count();
        let whose = if as_session { " by sessions" } else { "" };
        if follows {
            (at_once >= FOLLOWS_AT_ONCE).then(|| {
                format!(
                    "{here} answers {FOLLOWS_AT_ONCE} asks{whose} to follow a session's entries \
                     over one link at once, the most: ask without following, and follow again \
                     once one has ended"
                )
            })
        } else {
            (at_once >= AT_ONCE).then(|| {
                format!(
                    "{here} answers {AT_ONCE} asks{whose} for a session's entries over one link \
                     at once, the most: ask again once one has ended"
                )
            })
        }
    }

    /// Whether no entries the other end asked for are being sent.
    pub(super) fn idle(&self) -> bool {
        self.here.is_empty()
    }

    /// Lets the entries asked as `ask` send one more piece, where
    /// they are being read, widening their window by one the other
    /// end took, never past [`RUN_WINDOW`]: an end that says it took
    /// what it was never sent has no more sent ahead of it.
    pub(super) fn taken(&self, ask: u64) {
        if let Some(Answering { reading, .. }) = self.here.get(&ask)
            && reading.window.available_permits() < RUN_WINDOW
        {
            reading.window.add_permits(1);
        }
    }

    /// Lets go of the entries asked as `ask`, which hangs up on the
    /// node that reads them and so ends its reader.
    pub(super) fn let_go(&mut self, ask: u64) {
        self.here.remove(&ask);
    }
}

impl<S: Store> End<S> {
    /// Refuses the entries an end weighed as a worker asks as `ask`
    /// where they name no session as their `asker`, as all else
    /// such an end asks is refused, in a line that ends them, and
    /// says so in this end's log. Those that name one are refused
    /// nothing here: they go on as any end's do
    /// ([`Self::entries_here`]), and this machine's node judges them.
    pub(super) fn entries_refused(&mut self, ask: u64, asker: Option<&str>) -> Option<Refused> {
        if asker.is_some() {
            return None;
        }
        let why = self.does_nothing("says no session's entries for");
        self.says_entries_refused(&why);
        Some(Refused::Answered(Box::new(Frame::Entered {
            ask,
            entered: Entered::Failed(why),
        })))
    }

    /// Has this end's log say that the other end's ask for entries
    /// was refused for `why`, where it didn't say so of the ask
    /// refused before it.
    fn says_entries_refused(&mut self, why: &str) {
        if self.runs.entering.refused.as_deref() == Some(why) {
            return;
        }
        let (here, other) = (&self.here, &self.other);
        said!("{other} asked {here} for a session's entries, refused: {why}");
        self.runs.entering.refused = Some(why.to_owned());
    }

    /// Whether this node's own program dialled the other end and
    /// held it to its name before it said one: the place dialled
    /// is that name ([`Dialled::Placed`]), or a make of this
    /// node's booked the name its way held ahead
    /// ([`Dialled::Program`], [`CarryingBack::booked`]). It rests
    /// on the provider's program having reached the machine this
    /// node booked or placed, so whatever of the provider's can
    /// reach or point that place elsewhere is read as the machine.
    /// A way no make booked holds its far end to the first name
    /// said over it, a hello's word, and is no such dial. It is
    /// the name a machine's fences are handed on by
    /// ([`fences_of`]), less a name its way only reached before.
    /// It proves no sibling: [`Self::proved`], what is said its
    /// maker's ([`Self::vouches_for_its_maker`]) and what a run is
    /// taken by are none of them moved by it.
    ///
    /// [`CarryingBack::booked`]: super::asks::asked_back::CarryingBack::booked
    /// [`fences_of`]: super::asks::senses::fences_of
    pub(in crate::link) const fn dialled_as_booked(&self) -> bool {
        match self.dialled {
            Dialled::Placed => true,
            Dialled::Program => self.carrying_back.booked,
            Dialled::Unpinned | Dialled::Line | Dialled::Named | Dialled::Word => false,
        }
    }

    /// Hands the entries the other end asks as `ask` to this
    /// machine's node, for that end's machine, and sends back what
    /// its reader says until it ends, the other end lets go of it or
    /// the link drops. It is handed on only over a link that proved
    /// the other end, by a key or by this node's own dial
    /// ([`Self::proved`], [`Self::dialled_as_booked`]), and said
    /// `made` where a key a hand pinned proved it and this
    /// machine's record names that machine as its maker; the node
    /// judges whom it answers.
    /// Where a session asks, `by` its id, the ask is handed on as
    /// that session's, and refused where `by` is no id; `looser`
    /// is handed on with it, and dropped where no session asks.
    /// While [`AT_ONCE`] of its kind are being answered the next
    /// is refused, and so is the next that follows while
    /// [`FOLLOWS_AT_ONCE`] of those are ([`Entering::busy`]): a
    /// session's asks and the machine's are each a kind.
    pub(super) fn entries_here(&mut self, asks: Frame) {
        let Frame::Entries {
            ask,
            asked,
            asker: by,
            looser,
        } = asks
        else {
            return;
        };
        let here = self.here.clone();
        let node = if self.proved() || self.dialled_as_booked() {
            let unasked = || format!("{here} says no session's entries over this link");
            self.node.clone().ok_or_else(unasked)
        } else {
            Err(format!(
                "{here} says a session's entries only over a link that proved who asks: a \
                 key pinned to its name, or its own dial of a line of its SSH file or of a \
                 machine it booked or placed; ask from a machine linked so"
            ))
        };
        // An asker that is no id is never read as none: that would
        // answer a session's ask as the person's own.
        let shaped = by.as_deref().is_none_or(wire::Asked::is_a_session);
        let node = node.and_then(|node| shaped.then_some(node).ok_or_else(|| no_asker(&here)));
        if let Err(why) = &node {
            self.says_entries_refused(why);
        }
        let (follows, as_session) = (asked.follow, by.is_some());
        let busy = self.runs.entering.busy(follows, as_session, &here);
        let node = match node.and_then(|node| busy.map_or(Ok(node), Err)) {
            Ok(node) => node,
            Err(why) => {
                // The link outlives this call, so its loop is there to send it.
                let failed = RunSaid::Entered(ask, Entered::Failed(why));
                let _ = self.runs.saying.send(failed);
                return;
            }
        };
        let (from, proven) = (self.other.clone(), true);
        let made = self.vouches_for_its_maker();
        // A session's ask is handed on as that session's alone: as
        // the machine's it would be answered as the person's.
        let asked = match by {
            Some(session) => Request::EntriesAs(EntriesAs {
                from,
                asker: session,
                asked,
                proven,
                made,
                looser,
            }),
            None => Request::EntriesFor(EntriesFor {
                from,
                asked,
                proven,
                made,
            }),
        };
        let window = Arc::new(Semaphore::new(RUN_WINDOW));
        let (stop, stopped) = oneshot::channel();
        self.runs.entering.here.insert(
            ask,
            Answering {
                reading: RunningHere {
                    window: window.clone(),
                    _stop: stop,
                    fed: None,
                },
                follows,
                as_session,
            },
        );
        let back = (ask, self.runs.saying.clone());
        tokio::spawn(read((node, here), asked, back, window, stopped));
    }
}

/// How `here` refuses entries whose `asker` is no id a session is
/// said by.
fn no_asker(here: &str) -> String {
    let longest = wire::Asked::SESSION_LONGEST;
    format!(
        "{here} reads no session in who asks: an id is 1 to {longest} lowercase letters, \
         digits and `-`"
    )
}

/// Asks this machine's node at `node` for the entries `asked`, and
/// sends what it says to `back` as `ask`'s, a piece of what its
/// reader wrote only once `window` lets it, until they end or `stop`
/// is dropped, which hangs up on the node and so ends its reader. A
/// refusal names `here`, as does a node that answers amiss: one
/// that can't be asked, answers what is no answer to this, says a
/// line that is no entry's or a piece past [`PIECE_MOST`] letters,
/// or stops answering before the entries ended.
async fn read(
    (node, here): (PathBuf, String),
    asked: Request,
    (ask, back): (u64, mpsc::UnboundedSender<RunSaid>),
    window: Arc<Semaphore>,
    mut stop: oneshot::Receiver<()>,
) {
    let reading = async {
        let unanswered = |error| format!("{here}'s node didn't answer: {error}");
        let (reading, mut writing) = tokio::net::UnixStream::connect(&node)
            .await
            .map_err(unanswered)?
            .into_split();
        let mut line = serde_json::to_string(&asked).map_err(|error| error.to_string())?;
        line.push('\n');
        writing
            .write_all(line.as_bytes())
            .await
            .map_err(unanswered)?;
        let mut lines = BufReader::new(reading).lines();
        let stopped = || format!("{here}'s node stopped answering before the entries ended");
        let first = lines.next_line().await.ok().flatten().ok_or_else(stopped)?;
        match serde_json::from_str::<Reply>(&first) {
            Ok(Ok(Response::Entering { .. })) => {}
            Ok(Err(why)) => return Err(format!("{here} refused the entries: {why}")),
            _ => {
                return Err(format!(
                    "{here}'s node answered an ask for entries with what is no answer to one"
                ));
            }
        }
        loop {
            let line = lines.next_line().await.ok().flatten().ok_or_else(stopped)?;
            let entered = serde_json::from_str::<Entered>(&line)
                .map_err(|error| format!("{here}'s node said what is no entry's: {error}"))?;
            if let Entered::Out(piece) = &entered {
                if piece.len() > PIECE_MOST {
                    return Err(format!(
                        "{here}'s node said a piece of {} letters, past the {PIECE_MOST} one \
                         frame of entries carries",
                        piece.len()
                    ));
                }
                // The window is never closed while the reading holds it.
                if let Ok(piece) = window.acquire().await {
                    piece.forget();
                }
            }
            let ends = entered.ends();
            if back.send(RunSaid::Entered(ask, entered)).is_err() || ends {
                return Ok(());
            }
        }
    };
    tokio::select! {
        read = reading => if let Err(why) = read {
            // A link that dropped meanwhile has nobody to tell.
            let _ = back.send(RunSaid::Entered(ask, Entered::Failed(why)));
        },
        // Hanging up on the node ends its reader.
        _ = &mut stop => {}
    }
}
