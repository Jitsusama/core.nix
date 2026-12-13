//! The windows here that joins of sessions on other machines run in,
//! as each join says its own ([`crate::wire::Request::Joined`]): a
//! session elsewhere is listed in the window of the newest join of it
//! that stands, for as long as that join's connection to this node
//! does, and in none otherwise. Only this machine's processes say
//! them, at this node's own socket, and no link carries one, since a
//! window is gone to on its own machine.
//!
//! A join of a conversation a pi host on this machine holds may say
//! its own too. It places nothing, since a session here keeps the
//! window its holder or its own presence says, and it takes no
//! window from a join of a session elsewhere. It is counted
//! ([`Standing::hosted`]): such a conversation runs in no hold of
//! its own, so nothing else on its machine counts the terminals on
//! it. A view of it from another machine joins through its host
//! too, by the command that machine's link key runs here, and says
//! its own as any does ([`crate::viewed`]).
//!
//! A portal showing a cloud room's cell sent the talk line to nobody
//! on 9 December 2026: the node listed no session of another machine
//! in any window here, so nothing could say which cell it showed.

use tokio::io::BufReader;

use super::{Shared, asker, write};
use crate::record::{Session, Window};
use crate::store::Store;
use crate::wire::{Reply, Response};

/// The most joins a node keeps: past it one more is refused in words.
pub const MOST: usize = 256;

/// The longest any word of a join may be, in bytes, and the window it
/// says as written: a holder's frame, which carries a window joined
/// to it whole, holds no more.
pub const LONGEST: usize = u16::MAX as usize;

/// Which session a join joins on its machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Joins {
    /// One a holder there keeps, by its held id.
    Held(String),
    /// A conversation within a pi host there.
    Hosted {
        /// The host's key.
        host: String,
        /// The conversation's id.
        conversation: String,
    },
}

impl Joins {
    /// The session a join's ask names: a held id alone, or a host and a
    /// conversation together.
    pub fn named(
        held: Option<String>,
        host: Option<String>,
        conversation: Option<String>,
    ) -> Result<Self, String> {
        match (held, host, conversation) {
            (Some(id), None, None) => Ok(Self::Held(id)),
            (None, Some(host), Some(conversation)) => Ok(Self::Hosted { host, conversation }),
            _ => Err("a join names a held id, or a host and a conversation".to_owned()),
        }
    }

    fn is(&self, session: &Session) -> bool {
        match self {
            Self::Held(id) => session.held.as_deref() == Some(id),
            Self::Hosted { host, conversation } => {
                session.host.as_deref() == Some(host)
                    && session.conversation.as_deref() == Some(conversation)
            }
        }
    }
}

/// One join that stands, by the key its connection was given.
#[derive(Debug, Clone)]
struct Join {
    key: u64,
    on: String,
    joins: Joins,
    window: Window,
}

/// A conversation hosted on this node's machine whose last join
/// left, and when.
#[derive(Debug, Clone)]
struct Left {
    joins: Joins,
    at: jiff::Timestamp,
}

/// The joins that stand now.
#[derive(Debug, Default)]
pub struct Standing {
    joins: Vec<Join>,
    /// Each conversation hosted on this node's machine whose last
    /// join left since this node began, newest last, [`MOST`] at
    /// most: the oldest goes first, and of one gone nothing is said
    /// ([`Standing::hosted`]). One joined again since keeps its
    /// place, unread while a join of it stands.
    left: Vec<Left>,
    next: u64,
    /// How many times the joins have changed, so a judgement of the
    /// sessions knows whether those it kept were placed by these.
    changed: u64,
}

impl Standing {
    /// Keeps a join of `joins` on `on` from `window`, joined `at`,
    /// answering its key, or why it is refused.
    ///
    /// # Errors
    ///
    /// Where [`MOST`] stand already.
    pub fn join(
        &mut self,
        on: String,
        joins: Joins,
        mut window: Window,
        at: jiff::Timestamp,
    ) -> Result<u64, String> {
        if self.joins.len() >= MOST {
            return Err(format!(
                "this node keeps the windows of {MOST} joins at most, and {MOST} stand"
            ));
        }
        window.joined_at = Some(at);
        let key = self.next;
        self.next += 1;
        self.changed += 1;
        self.joins.push(Join {
            key,
            on,
            joins,
            window,
        });
        Ok(key)
    }

    /// Lets go of the join keyed `key`, whose connection closed
    /// `at`, keeping when it left where it was the last to stand of
    /// a conversation hosted on `here`, this node's machine. A join
    /// of a conversation another machine hosts is counted by
    /// nothing here, and one that goes while others of its
    /// conversation stand is no last join, so neither leaves a
    /// time, nor takes the place of one that did.
    pub fn leaves(&mut self, key: u64, here: &str, at: jiff::Timestamp) {
        let Some(place) = self.joins.iter().position(|join| join.key == key) else {
            return;
        };
        let Join { on, joins, .. } = self.joins.remove(place);
        self.changed += 1;
        let hosted_here = on == here && matches!(joins, Joins::Hosted { .. });
        let stands = |join: &Join| join.on == on && join.joins == joins;
        if hosted_here && !self.joins.iter().any(stands) {
            self.left.retain(|left| left.joins != joins);
            if self.left.len() >= MOST {
                self.left.remove(0);
            }
            self.left.push(Left { joins, at });
        }
    }

    /// How the joins said here of `conversation`, which the pi host
    /// `host` on `here` holds, stand: how many do now, and when the
    /// last left where none does. None where no join of it has said
    /// its own since this node began, or as many as [`MOST`] other
    /// conversations' last joins have left since its own did: a
    /// join from before joins said theirs says none, and a node
    /// can't tell that from no join.
    #[must_use]
    pub fn hosted(
        &self,
        here: &str,
        host: &str,
        conversation: &str,
    ) -> Option<(u32, Option<jiff::Timestamp>)> {
        let is = |on: &str, joins: &Joins| {
            on == here
                && matches!(joins, Joins::Hosted { host: its, conversation: one }
                    if its == host && one == conversation)
        };
        let stand = (self.joins.iter())
            .filter(|join| is(&join.on, &join.joins))
            .count();
        if stand > 0 {
            return Some((u32::try_from(stand).unwrap_or(u32::MAX), None));
        }
        let left = (self.left.iter().rev()).find(|left| is(here, &left.joins));
        left.map(|left| (0, Some(left.at)))
    }

    /// How many times the joins have changed.
    #[must_use]
    pub fn changed(&self) -> u64 {
        self.changed
    }

    /// Puts `session`, of a machine other than `here`, in the window of
    /// the newest join of it that stands and is the newest in its
    /// window, or in none. A session of `here` keeps the window its
    /// holder or its own presence says.
    pub fn place(&self, session: &mut Session, here: &str) {
        if session.machine == here {
            return;
        }
        session.window = (self.joins.iter().rev())
            .filter(|join| join.on == session.machine && join.joins.is(session))
            .find(|join| self.newest_in(join, here))
            .map(|join| join.window.clone());
    }

    /// Whether no later join of a session elsewhere stands in
    /// `join`'s window: one window shows one session, the one joined
    /// there last. A join of a conversation on `here` places
    /// nothing, so takes no window from one that does.
    fn newest_in(&self, join: &Join, here: &str) -> bool {
        let pane = |window: &Window| {
            (window.terminal == join.window.terminal)
                && window.within == join.window.within
                && window.id == join.window.id
        };
        let later = |later: &&Join| later.key > join.key && later.on != here;
        !(self.joins.iter().filter(later)).any(|later| pane(&later.window))
    }
}

/// Keeps the window a join here says it runs in, of the session it joins
/// on another machine or through a pi host here, until the join hangs up,
/// judging the sessions again as it comes and as it goes. Only a process judged
/// the person's own here says one: a link key's command is, whoever ran it on the far machine.
pub(super) async fn be_joined<S: Store>(
    shared: &Shared<S>,
    (on, joins, window): (String, Result<Joins, String>, Window),
    lines: tokio::io::Lines<BufReader<tokio::net::unix::OwnedReadHalf>>,
    mut writing: tokio::net::unix::OwnedWriteHalf,
) {
    let (client, processes) = (shared.client, shared.processes.clone());
    let asked = tokio::task::spawn_blocking(move || {
        asker::persons_own(client, &processes, "say which window a join is in")
    });
    let judged = match asked.await {
        Ok(judged) => judged.and(joins),
        Err(error) => Err(format!("who asks couldn't be told: {error}")),
    };
    let judged = judged.and_then(|joins| bounded(&on, &joins, &window).map(|()| joins));
    let key = judged
        .and_then(|joins| (shared.lock().joins).join(on, joins, window, jiff::Timestamp::now()));
    let key = match key {
        Ok(key) => key,
        Err(refused) => {
            // A join that hung up already hears nothing either way.
            let _ = write(&mut writing, &Reply::Err(refused)).await;
            return;
        }
    };
    shared.judge_sessions_apart();
    if write(&mut writing, &Reply::Ok(Response::Joined))
        .await
        .is_ok()
    {
        // A join says nothing more; its hanging up is its end. What it
        // says anyway is read as bytes and dropped, as a present
        // process's is.
        let _ = tokio::io::copy(&mut lines.into_inner(), &mut tokio::io::sink()).await;
    }
    (shared.lock().joins).leaves(key, &shared.machine, jiff::Timestamp::now());
    shared.judge_sessions_apart();
}

/// Why a join's words are refused, if one is past [`LONGEST`] bytes.
///
/// # Errors
///
/// Naming the word that is.
pub fn bounded(on: &str, joins: &Joins, window: &Window) -> Result<(), String> {
    let written = serde_json::to_vec(window).map_or(usize::MAX, |written| written.len());
    let named = match joins {
        Joins::Held(id) => vec![("machine", on.len()), ("hold", id.len())],
        Joins::Hosted { host, conversation } => vec![
            ("machine", on.len()),
            ("host", host.len()),
            ("conversation", conversation.len()),
        ],
    };
    let too_long =
        (named.into_iter().chain([("window", written)])).find(|(_, length)| *length > LONGEST);
    match too_long {
        Some((word, _)) => Err(format!(
            "the {word} a join names is too long: {LONGEST} bytes at most"
        )),
        None => Ok(()),
    }
}
