//! The turns an ask for a session's entries takes at this node. Each
//! kind of ask has turns of its own, so none takes one from another:
//! the person's own asks here, those its maker's link makes for the
//! person, those a link makes for a session, and of each the asks
//! that follow, which hold a turn for as long as they are answered.
//! An ask past its kind's turns is refused at once, never held to
//! wait.

use std::sync::Arc;

use tokio::sync::Semaphore;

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
        }
    }
}
