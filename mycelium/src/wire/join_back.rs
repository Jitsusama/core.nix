//! A window's ask to be joined back, as a node is asked it at its
//! own socket.
//!
//! A window on a machine whose link another machine dialled can dial
//! nothing itself. It waits at a socket of its own under a token
//! ([`crate::hold::back`]) and asks its node this: the node asks the
//! machine that dialled their link, over the link, to carry a
//! terminal's stream to that socket from the session's holder. The
//! stream is that machine's own, beside the link and no part of it.

use serde::{Deserialize, Serialize};

/// An ask of a node to have the window that waits by `token` joined
/// back to the session held as `held` on `machine`.
///
/// A window says the first three, and its node asks the machine
/// whose node dialled the link that told it of the session. That
/// machine's end of the link hands the same ask to its own node with
/// `from` said, the machine at the link's far end: only then does a
/// node start the stream, by the way it dials that machine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JoinBack {
    /// The machine that holds the session, by its name.
    pub machine: String,
    /// The id its holder keeps it by there.
    pub held: String,
    /// The token its window waits by.
    pub token: String,
    /// The machine the window waits on, which the ask comes from,
    /// said only by the end of a link this node dialled to it; a
    /// window says none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
}

impl JoinBack {
    /// Whether each word of it is shaped as what it names: a
    /// machine's name as a command carries one, a hold's id and a
    /// window's token. Each is a word of a command some machine runs,
    /// so none is taken that could read there as anything else.
    #[must_use]
    pub fn shaped(&self) -> bool {
        let from = self.from.as_deref();
        crate::ssh::shaped_as_a_machine(&self.machine)
            && from.is_none_or(crate::ssh::shaped_as_a_machine)
            && crate::hold::is_an_id(&self.held)
            && crate::hold::back::is_a_token(&self.token)
    }
}

/// How a refusal goes on after the name of the machine that holds
/// the session where this machine's own node dials it: the window
/// joins it by the words its node gives, and is told nothing.
pub const DIALLED: &str = " is dialled by this machine's own node";

/// How a refusal goes on after the name of the machine asked to
/// join a window back where its node reads no such session held: a
/// window that was joined to it is closed and joins it no more.
pub const UNHELD: &str = " reads no session held as ";

/// What a link here from before this ask carries none of, in the
/// words that follow the machine's name and «'s link here is too
/// old to carry».
pub const AN_OLDER_LINK_CARRIES_NO: &str = "an ask to join a window back";

/// What the machine's end of a link from before this ask can't do,
/// in the words that follow the machine's name and «'s mycelium is
/// too old to».
pub const AN_OLDER_END_CANNOT: &str = "join a window back";

/// Whether `why`, what came back for an ask of `machine` to join a
/// window back, is what this machine says of a build from before
/// the ask, at its own link's end or at the other: that machine's
/// node was asked nothing, and the window joins by the words it
/// went by before there was this ask.
#[must_use]
pub fn from_before(machine: &str, why: &str) -> bool {
    let says = |too_old_to: &str, what: &str| {
        let rest = why.strip_prefix(machine);
        rest.and_then(|rest| rest.strip_prefix(too_old_to)) == Some(what)
    };
    says(
        "'s link here is too old to carry ",
        AN_OLDER_LINK_CARRIES_NO,
    ) || says("'s mycelium is too old to ", AN_OLDER_END_CANNOT)
}
