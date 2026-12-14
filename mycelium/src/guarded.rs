//! The networks a node guards: a machine that reaches one of them is
//! held to a worker's rules, whatever else it says of itself.
//!
//! A machine says what it reaches and never which networks are
//! guarded: that is the word of the node of whoever judges it. A node
//! is started with the networks ([`Guards::started_with`]) and says
//! them to whoever asks at its own socket
//! ([`crate::wire::Request::Guarded`]); a process that judges apart
//! from its node, as the end of a link and a command do, asks it
//! and keeps what it read, an answer or none: a command for its
//! life, saying once where it read none ([`Guarded::asked`]), and
//! with nothing said of that ([`Guarded::read_by`]) the end of a
//! link another machine
//! dialled until a node next answers that end's asking of it, when
//! it asks again, as it does at each keep of its link while its
//! last ask read no answer, since such an end outlives a start of
//! its node; an ask of its that reads none leaves standing the
//! answer it last read ([`Kept`]). One no node stands behind holds
//! that none answered ([`Guarded::of_no_node`]). A build that runs
//! has those makers and no other; a source test holds where each is
//! named, how often the value is built here and which functions
//! this file gives.
//!
//! A network is guarded where the node said it. One name is guarded
//! besides, whatever a node said or didn't, until every node is
//! started with it ([`Guarded::holds`]). Two questions are asked of
//! a machine that always reaches a network, never one. Is it held
//! to a worker's rules: yes where the node said that network or it
//! is the one name, and yes for any network where the node gave no
//! answer, since which it guards can't then be told
//! ([`Guarded::may_hold`]). Is it given a worker's standing, which
//! opens what only a worker is given: only where the node said that
//! network or it is the one name, so by no other where the node
//! gave no answer ([`Guarded::holds`]). A judge whose node gave no
//! answer so holds every machine that says a reach to a worker's
//! rules, and gives a worker's standing by its reach only to one
//! that reaches the one name, until an answer comes. A named
//! network gives as well as holds, so one that a machine of the
//! person's own always reaches is named in no start.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use tokio::sync::{Mutex, watch};

use crate::wire::{Request, Response};

/// The one network that is guarded whatever a node says, until every
/// node is started with it.
const ALWAYS: &str = "aquifer";

/// Whether `network` is a name a network is guarded by: one of the
/// letters a to z in either case or a digit, then those, dots,
/// dashes and underscores.
fn is_a_name(network: &str) -> bool {
    let plain = |letter: char| letter.is_ascii_alphanumeric();
    network.starts_with(plain)
        && (network.chars()).all(|letter| plain(letter) || "._-".contains(letter))
}

/// Why a node isn't started to guard `networks`, where one of them is
/// no name a network is guarded by ([`is_a_name`]), as one of no
/// letters, two in one word and one with a blank are. The shape is
/// this start's own rule: a machine's word of what it reaches is
/// held to none and matched letter for letter, so a word mistyped
/// out of the shape is refused rather than read as though it
/// guarded, and a network a machine says by a name of another shape
/// is guarded by no start. A name of the right shape that no machine
/// says is not told from one that some do, and starts.
///
/// # Errors
///
/// When one of `networks` is no such name, in words that show it,
/// a backtick in it as its code point since the words name a call,
/// and end by the start words that work.
pub fn each_named(networks: &[String]) -> Result<(), String> {
    let Some(wrong) = networks.iter().find(|network| !is_a_name(network)) else {
        return Ok(());
    };
    let shown = format!("{wrong:?}").replace('`', "\\u{60}");
    Err(format!(
        "--guards names a network as {shown}, and a start guards a network only by a name of \
         the letters a to z in either case, digits, dots, dashes and underscores that begins \
         with a letter or a digit, so a network of any other name is guarded by no start: \
         start the node with each network's name after a --guards of its own, as `mycelium \
         node --guards NETWORK` does for one, or with no --guards to guard none by its start"
    ))
}

/// Each of `networks` once, in the order given, one given again
/// kept where it was first given.
fn once_each(networks: Vec<String>) -> Vec<String> {
    let mut said: Vec<String> = Vec::with_capacity(networks.len());
    for network in networks {
        if !said.contains(&network) {
            said.push(network);
        }
    }
    said
}

/// Has a node started to guard `networks` say them in its journal
/// as it starts, each once in the order given, so a name given
/// wrongly shows where the start is read. One started to guard none
/// says that it guards the one name the source holds and no other,
/// since a start that lost its names would otherwise show nowhere.
pub fn says_at_start(networks: &[String]) {
    let named = once_each(networks.to_vec());
    if named.is_empty() {
        crate::lines::tell(&format!(
            "mycelium: guards {ALWAYS} alone, the one network the source names, since its \
             start names none, and reads a machine that always reaches it as a worker"
        ));
    } else {
        crate::lines::tell(&format!(
            "mycelium: guards each network its start names, and reads a machine that always \
             reaches one as a worker: {}",
            named.join(", ")
        ));
    }
}

/// The networks a node guards, as it was started with them or as it
/// answered an ask for them; or that its node answered none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Guarded(Said);

/// What a judge has of its node's word.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Said {
    /// The networks the node was started with, in the order given.
    Networks(Vec<String>),
    /// The node gave no answer to the ask: it is from before the ask,
    /// refused it, answered something else or answered nothing.
    Nothing,
}

/// The networks a node named as it started: its own word of what it
/// guards, which a judge in that node's own process is handed. It is
/// made only where a node is started with its networks, so it can't
/// hold that no node answered, and a machine is asked one question
/// by it ([`crate::declared::Declared::is_worker`]). What a judge
/// apart from its node may hold is made from it ([`Self::word`]),
/// and never it from that.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Guards(Guarded);

impl Guards {
    /// What a node guards, started with `networks` in that order, one
    /// it was given again kept once, where it was first given.
    #[must_use]
    pub fn started_with(networks: Vec<String>) -> Self {
        Self(Guarded(Said::Networks(once_each(networks))))
    }

    /// The node's word as a judge that may be handed no answer reads
    /// one: an answer, always.
    #[must_use]
    pub const fn word(&self) -> &Guarded {
        &self.0
    }

    /// What a node that was started with `networks` named, for a
    /// test of a judge in a node's own process.
    #[cfg(test)]
    pub(crate) fn of(networks: &[&str]) -> Self {
        Self(Guarded::of(networks))
    }
}

impl Guarded {
    /// What a node guards, by its own answer to the one ask `ask`
    /// puts to it, as a command that judges a machine asks; where
    /// it gives none, that it gave none, said once to whoever ran
    /// the command, since it then judges otherwise than its node
    /// does.
    pub fn asked(ask: impl FnOnce(&Request) -> Option<Response>) -> Self {
        let read = Self::read_by(ask);
        if !read.answered() {
            crate::lines::tell(UNREAD);
        }
        read
    }

    /// As [`Self::asked`], with nothing said where the ask read no
    /// answer: for the end of a link, which says lines of its own,
    /// and for a wait, which no answer moves.
    pub fn read_by(ask: impl FnOnce(&Request) -> Option<Response>) -> Self {
        match ask(&Request::Guarded {}) {
            Some(Response::Guarded(networks)) => Self(Said::Networks(networks)),
            _ => Self(Said::Nothing),
        }
    }

    /// What a judge that no node stands behind has of one: that none
    /// answered it, as a link run with nothing of a node's is.
    #[must_use]
    pub const fn of_no_node() -> Self {
        Self(Said::Nothing)
    }

    /// Whether the node answered, with networks or with none.
    #[must_use]
    pub const fn answered(&self) -> bool {
        matches!(self.0, Said::Networks(_))
    }

    /// The networks the node said, in its order; none where it said
    /// none or gave no answer.
    #[must_use]
    pub fn said(&self) -> &[String] {
        match &self.0 {
            Said::Networks(networks) => networks,
            Said::Nothing => &[],
        }
    }

    /// Whether `network` gives a machine that always reaches it a
    /// worker's standing: where the node said it, and for the one
    /// name whatever the node said or didn't, so for no other where
    /// the node gave no answer.
    #[must_use]
    pub fn holds(&self, network: &str) -> bool {
        network == ALWAYS
            || match &self.0 {
                Said::Networks(said) => said.iter().any(|one| one == network),
                Said::Nothing => false,
            }
    }

    /// Whether `network` may be one the node guards, so that a
    /// machine which reaches it is held to a worker's rules: where
    /// the node said it, and any network where the node gave no
    /// answer, since which it guards can't then be told.
    #[must_use]
    pub fn may_hold(&self, network: &str) -> bool {
        !self.answered() || self.holds(network)
    }

    /// What a node that was started with `networks` guards, for a
    /// test that judges.
    #[cfg(test)]
    pub(crate) fn of(networks: &[&str]) -> Self {
        Self(Said::Networks(
            networks.iter().map(|&one| one.to_owned()).collect(),
        ))
    }
}

/// What a command says, to whoever ran it, whose ask read no answer
/// of its node's.
const UNREAD: &str = "mycelium: no answer was read from this machine's node of the networks it \
                      guards, so a machine that says a reach is held to a worker's rules \
                      wherever this command judges one, and given a worker's standing by \
                      that reach only where it is the one network the source names; what \
                      the command refuses for that may be asked again once that node \
                      answers, and where none comes ask whoever started that node";

/// What an end says in the log as an ask of its reads no answer of
/// its node's, where the ask before read one or as it starts; what
/// it judges by until one comes follows it.
const UNANSWERED: &str = "this link's end read no answer from its node of the networks it guards, \
                          so it asks again at each keep of the link until one comes, and until \
                          then it";

/// By what an end that has read no answer yet judges.
const BY_NONE: &str = "holds every machine that says a reach to a worker's rules, and gives a \
                       worker's standing by its reach only to one that reaches the network \
                       the source names";

/// By what an end judges whose ask read none after one that read an
/// answer.
const BY_THE_LAST: &str = "judges by the answer it last read";

/// What an end says as an ask reads an answer after one that read
/// none.
const ANSWERED: &str = "this link's end now holds its node's answer of the networks it guards";

/// How the end of a link asks its node what it guards: the one ask,
/// put as that end's maker judges whom it asks.
type Ask = Arc<dyn Fn() -> Guarded + Send + Sync>;

/// What the end of a link keeps of the networks its node guards for
/// as long as it stands: the last answer that node gave it, or that
/// it has given none, and for an end that runs apart from its node
/// the way to ask it again. Each copy of it reads and renews the one
/// word. An ask that reads no answer leaves the last answer
/// standing: a node too busy to answer still guards what it said,
/// and the end can't tell it from one that won't answer. An ask
/// holds every ask after it until it ends, which its maker bounds,
/// its connect with it: one to a node that stands and takes no
/// connection ends as one unanswered does.
#[derive(Clone)]
pub struct Kept {
    /// The last answer the node gave, told to whoever waits on it;
    /// that it gave none, until an ask reads one.
    last: Arc<watch::Sender<Guarded>>,
    /// The ask, for an end that runs apart from its node; none for
    /// one in its node's own process, whose word can't change while
    /// that process runs.
    ask: Option<Ask>,
    /// Whether the last ask read no answer, so a keep asks again
    /// ([`Self::asks_where_unanswered`]).
    unanswered: Arc<AtomicBool>,
    /// Held by the one ask on its way, so none joins it and what
    /// each reads is kept in the order they were put.
    asking: Arc<Mutex<()>>,
}

impl From<Guarded> for Kept {
    /// What an end in its node's own process keeps: `guarded`, the
    /// word that node was started with, and no way to ask again.
    fn from(guarded: Guarded) -> Self {
        Self {
            last: Arc::new(watch::Sender::new(guarded)),
            ask: None,
            unanswered: Arc::default(),
            asking: Arc::default(),
        }
    }
}

impl Kept {
    /// What an end that runs apart from its node keeps: `first`,
    /// what its one ask read as the end started, and `again`, the
    /// ask to put again ([`Self::ask_again`]).
    pub fn asking(first: Guarded, again: impl Fn() -> Guarded + Send + Sync + 'static) -> Self {
        let unanswered = !first.answered();
        if unanswered {
            said!("{UNANSWERED} {BY_NONE}");
        }
        Self {
            last: Arc::new(watch::Sender::new(first)),
            ask: Some(Arc::new(again)),
            unanswered: Arc::new(AtomicBool::new(unanswered)),
            asking: Arc::default(),
        }
    }

    /// The last answer the node gave, or that it has given none, as
    /// this end judges a machine by it now.
    #[must_use]
    pub fn now(&self) -> Guarded {
        self.last.borrow().clone()
    }

    /// Asks the node again, once any ask on its way has ended, and
    /// keeps the answer it reads in place of what it kept; where it
    /// reads none what it kept stands. An end in its node's own
    /// process asks nothing. The ask waits on a socket, so it is put
    /// apart from the runtime's own work and waited on here.
    pub async fn ask_again(&self) {
        let Some(ask) = self.ask.clone() else {
            return;
        };
        let _one = self.asking.lock().await;
        self.keeps(tokio::task::spawn_blocking(move || ask()).await.ok());
    }

    /// Keeps the answer `read` holds in place of what was kept; where
    /// it holds none, or the ask stopped before it read, what was
    /// kept stands. It says in the log when an ask reads none after
    /// one that read an answer, and when one reads an answer after
    /// one that read none, so the log shows for how long the end
    /// judged by a word its node didn't just say.
    fn keeps(&self, read: Option<Guarded>) {
        let read = read.filter(Guarded::answered);
        let was = self.unanswered.swap(read.is_none(), Ordering::SeqCst);
        match read {
            Some(read) => {
                self.last.send_replace(read);
                if was {
                    said!("{ANSWERED}");
                }
            }
            None if !was => said!("{UNANSWERED} {BY_THE_LAST}"),
            None => {}
        }
    }

    /// Asks the node again where the last ask read no answer, as a
    /// node too busy to answer in time leaves an end, and keeps what
    /// that reads as [`Self::ask_again`] does. It is put apart from
    /// whoever calls, which waits on nothing, and joins no ask still
    /// on its way; an end whose last ask read an answer, or that has
    /// no way to ask, asks nothing. It is called from a task of the
    /// runtime the end runs on.
    pub fn asks_where_unanswered(&self) {
        let Some(ask) = self.ask.clone() else {
            return;
        };
        if !self.unanswered.load(Ordering::SeqCst) {
            return;
        }
        let Ok(one) = Arc::clone(&self.asking).try_lock_owned() else {
            return;
        };
        let kept = self.clone();
        tokio::spawn(async move {
            kept.keeps(tokio::task::spawn_blocking(move || ask()).await.ok());
            drop(one);
        });
    }

    /// Whether an ask is on its way, for a test that holds when one
    /// is put.
    #[cfg(test)]
    pub(crate) fn asks_now(&self) -> bool {
        self.asking.try_lock().is_err()
    }

    /// Waits until no ask is on its way and what the last read is
    /// kept, for a test that reads what an ask left.
    #[cfg(test)]
    pub(crate) async fn idle(&self) {
        drop(self.asking.lock().await);
    }

    /// Waits until what is kept is as `is` says, for a test that
    /// waits on an end asking again.
    #[cfg(test)]
    pub(crate) async fn until(&self, is: impl FnMut(&Guarded) -> bool) {
        let mut last = self.last.subscribe();
        let _ = last.wait_for(is).await;
    }
}

#[cfg(test)]
mod tests {
    mod named;
    mod sprouts;
    mod unanswered;
    mod waits;
}
