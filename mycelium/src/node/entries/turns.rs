//! The turns an ask for a session's entries takes at this node. Each
//! kind of ask has turns of its own, so none takes one from another:
//! the person's own asks here, those its maker's link makes for the
//! person, and of each the asks that follow, which hold a turn for
//! as long as they are answered. An ask past its kind's turns is
//! refused at once, never held to wait.

use std::sync::Arc;

use tokio::sync::Semaphore;

use super::{AFAR_AT_ONCE, FOLLOWS_AFAR_AT_ONCE, FOLLOWS_HERE_AT_ONCE, HERE_AT_ONCE};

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
}

impl Default for Turns {
    fn default() -> Self {
        let of = |turns| Arc::new(Semaphore::new(turns));
        Self {
            here: of(HERE_AT_ONCE),
            afar: of(AFAR_AT_ONCE),
            follows_here: of(FOLLOWS_HERE_AT_ONCE),
            follows_afar: of(FOLLOWS_AFAR_AT_ONCE),
        }
    }
}
