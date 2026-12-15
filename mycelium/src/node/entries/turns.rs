//! The turns an ask for a session's entries takes at this node. Each
//! kind of ask has turns of its own, so none takes one from another:
//! the person's own asks here, those its maker's link makes for the
//! person, those a link makes for a session, and of each the asks
//! that follow, which hold a turn for as long as they are answered.
//! The asks sessions make at this node's own socket have turns
//! apart from the person's, and each session fewer of its own,
//! here and over links together. An ask past its kind's turns is
//! refused at once, never held to wait.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use tokio::sync::{OwnedSemaphorePermit, Semaphore};

use super::refused::Refused;
use super::{AFAR_AT_ONCE, FOLLOWS_AFAR_AT_ONCE, FOLLOWS_HERE_AT_ONCE, HERE_AT_ONCE};

/// How many asks for entries made as sessions over links this node
/// answers at once, of their own and apart from
/// [`AFAR_AT_ONCE`]: a session's ask is an agent's, and agents ask
/// in numbers no person does, so counted with its maker's they
/// would have the person's own read of a session here refused.
pub const AS_SESSIONS_AT_ONCE: usize = 4;

/// What an ask made as a session past [`AS_SESSIONS_AT_ONCE`] is
/// refused with, at once.
pub(super) fn as_sessions_busy() -> String {
    format!(
        "{AS_SESSIONS_AT_ONCE} asks by sessions over links for a session's entries are \
         being answered here already, the most at once: ask again once one has ended"
    )
}

/// How many asks that follow made as sessions over links this node
/// answers at once, apart from [`AS_SESSIONS_AT_ONCE`] as
/// [`FOLLOWS_AFAR_AT_ONCE`] is from [`AFAR_AT_ONCE`].
pub const FOLLOWS_AS_SESSIONS_AT_ONCE: usize = 8;

/// What an ask that follows made as a session past
/// [`FOLLOWS_AS_SESSIONS_AT_ONCE`] is refused with, at once.
pub(super) fn follows_as_sessions_busy() -> String {
    format!(
        "{FOLLOWS_AS_SESSIONS_AT_ONCE} asks by sessions over links to follow a session's \
         entries are being answered here already, the most at once: ask without following, \
         and follow again once one has ended"
    )
}

/// How many asks for entries that sessions make at this node's own
/// socket its reader answers at once, apart from [`HERE_AT_ONCE`]:
/// agents that all ask at once refuse one another, and never the
/// person.
pub const SESSIONS_HERE_AT_ONCE: usize = 4;

/// What a session's ask here past [`SESSIONS_HERE_AT_ONCE`] is
/// refused with, at once.
pub(super) fn sessions_here_busy() -> String {
    format!(
        "{SESSIONS_HERE_AT_ONCE} asks by sessions for a session's entries are being answered \
         here already, the most at once: ask again once one has ended"
    )
}

/// How many asks that follow that sessions make at this node's own
/// socket its reader answers at once, apart from
/// [`SESSIONS_HERE_AT_ONCE`] as [`FOLLOWS_HERE_AT_ONCE`] is from
/// [`HERE_AT_ONCE`].
pub const FOLLOWS_SESSIONS_HERE_AT_ONCE: usize = 8;

/// What a session's ask here that follows past
/// [`FOLLOWS_SESSIONS_HERE_AT_ONCE`] is refused with, at once.
pub(super) fn follows_sessions_here_busy() -> String {
    format!(
        "{FOLLOWS_SESSIONS_HERE_AT_ONCE} asks by sessions to follow a session's entries are \
         being answered here already, the most at once: ask without following, and follow \
         again once one has ended"
    )
}

/// How many asks for entries one session has answered at once at
/// this node's own socket, whichever machine's reader answers
/// them: fewer than [`SESSIONS_HERE_AT_ONCE`], so one agent that
/// asks in a loop takes neither every turn the sessions have here
/// nor every turn a link's end has for them.
pub const ONES_AT_ONCE: usize = 2;

/// How many asks that follow one session has answered at once,
/// apart from [`ONES_AT_ONCE`].
pub const ONES_FOLLOWS_AT_ONCE: usize = 4;

/// The turns of each session that has one taken, by its id and
/// whether the ask follows.
type Taken = HashMap<(String, bool), Arc<Semaphore>>;

/// The turns each session that asks here has of its own, by its id
/// and whether the ask follows. A session with none taken is kept
/// no count of.
#[derive(Clone, Default)]
pub(super) struct Ones(Arc<Mutex<Taken>>);

impl Ones {
    /// A turn of the session `session`'s own, of its follows where
    /// `follow`, held until what is answered is let go.
    ///
    /// # Errors
    ///
    /// While that session has [`ONES_AT_ONCE`] answered, or
    /// [`ONES_FOLLOWS_AT_ONCE`] that follow, in words that name it
    /// and the count.
    pub(super) fn turn(&self, session: &str, follow: bool) -> Result<OwnedSemaphorePermit, String> {
        let mut counted = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        // A turn out holds its count, so one held here alone is
        // of a session that has none taken.
        counted.retain(|_, turns| Arc::strong_count(turns) > 1);
        let most = if follow {
            ONES_FOLLOWS_AT_ONCE
        } else {
            ONES_AT_ONCE
        };
        let turns = counted
            .entry((session.to_owned(), follow))
            .or_insert_with(|| Arc::new(Semaphore::new(most)));
        Arc::clone(turns).try_acquire_owned().map_err(|_| {
            if follow {
                format!(
                    "session {session} has {most} asks to follow a session's entries being \
                     answered here already, the most one session has at once: ask without \
                     following, and follow again once one has ended"
                )
            } else {
                format!(
                    "session {session} has {most} asks for a session's entries being answered \
                     here already, the most one session has at once: ask again once one has \
                     ended"
                )
            }
        })
    }
}

/// The turns of each kind of ask for entries, one an ask answered.
/// A copy counts the same turns: each connection's copy of the
/// node's state takes them from the one count.
#[derive(Clone)]
pub(in crate::node) struct Turns {
    /// Those of the asks made here ([`HERE_AT_ONCE`]).
    pub(in crate::node) here: Arc<Semaphore>,
    /// Those of the asks made over links for the person
    /// ([`AFAR_AT_ONCE`]).
    pub(in crate::node) afar: Arc<Semaphore>,
    /// Those of the asks made here that follow
    /// ([`FOLLOWS_HERE_AT_ONCE`]).
    pub(in crate::node) follows_here: Arc<Semaphore>,
    /// Those of the asks made over links for the person that follow
    /// ([`FOLLOWS_AFAR_AT_ONCE`]).
    pub(in crate::node) follows_afar: Arc<Semaphore>,
    /// Those of the asks made over links as sessions
    /// ([`AS_SESSIONS_AT_ONCE`]).
    pub(super) as_sessions: Arc<Semaphore>,
    /// Those of the asks made over links as sessions that follow
    /// ([`FOLLOWS_AS_SESSIONS_AT_ONCE`]).
    pub(super) follows_as_sessions: Arc<Semaphore>,
    /// Those of the asks sessions make here
    /// ([`SESSIONS_HERE_AT_ONCE`]).
    pub(super) sessions_here: Arc<Semaphore>,
    /// Those of the asks sessions make here that follow
    /// ([`FOLLOWS_SESSIONS_HERE_AT_ONCE`]).
    pub(super) follows_sessions_here: Arc<Semaphore>,
    /// Those each session that asks here has of its own.
    pub(super) ones: Ones,
    /// The asks a worker socket refused, counted for the log by
    /// the hold that asked: no turn, and kept here as the one
    /// memory of these asks every connection's copy shares.
    pub(in crate::node) refused: Refused,
}

impl Default for Turns {
    fn default() -> Self {
        let of = |turns| Arc::new(Semaphore::new(turns));
        Self {
            here: of(HERE_AT_ONCE),
            afar: of(AFAR_AT_ONCE),
            follows_here: of(FOLLOWS_HERE_AT_ONCE),
            follows_afar: of(FOLLOWS_AFAR_AT_ONCE),
            as_sessions: of(AS_SESSIONS_AT_ONCE),
            follows_as_sessions: of(FOLLOWS_AS_SESSIONS_AT_ONCE),
            sessions_here: of(SESSIONS_HERE_AT_ONCE),
            follows_sessions_here: of(FOLLOWS_SESSIONS_HERE_AT_ONCE),
            ones: Ones::default(),
            refused: Refused::default(),
        }
    }
}
