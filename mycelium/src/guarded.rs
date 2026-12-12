//! The networks a node guards: a machine that reaches one of them is
//! held to a worker's rules, whatever else it says of itself.
//!
//! A machine says what it reaches and never which networks are
//! guarded: that is the word of the node of whoever judges it. A node
//! is started with the networks ([`Guarded::started_with`]) and says
//! them to whoever asks at its own socket
//! ([`crate::wire::Request::Guarded`]); a process that judges apart
//! from its node, as the end of a link and a command do, asks once
//! and keeps what it read, an answer or none, for its life
//! ([`Guarded::asked`]). One no node stands behind holds that none
//! answered ([`Guarded::of_no_node`]). A build that runs has those
//! three makers; a source test holds where each is named, how often
//! the value is built here and which functions this file gives it.
//!
//! A network is guarded where the node said it. One name is guarded
//! besides, whatever a node said or didn't, until every node is
//! started with it ([`Guarded::holds`]): a judge whose node gave no
//! answer holds that name alone, as every judge did before a node
//! could be started with a network. A machine that always reaches a
//! guarded network is a worker to whoever judges it, and a worker's
//! standing is given as well as held to: what only a worker is given
//! opens to it too, so a network that a machine of the person's own
//! always reaches is named in no start.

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
/// says nothing.
pub fn says_at_start(networks: &[String]) {
    let named = once_each(networks.to_vec());
    if !named.is_empty() {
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

impl Guarded {
    /// What a node guards, started with `networks` in that order, one
    /// it was given again kept once, where it was first given.
    #[must_use]
    pub fn started_with(networks: Vec<String>) -> Self {
        Self(Said::Networks(once_each(networks)))
    }

    /// What a node guards, by its own answer to the one ask `ask`
    /// puts to it; where it gives none, that it gave none, of which
    /// nothing is said.
    pub fn asked(ask: impl FnOnce(&Request) -> Option<Response>) -> Self {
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

    /// The networks the node said, in its order; none where it said
    /// none or gave no answer.
    #[must_use]
    pub fn said(&self) -> &[String] {
        match &self.0 {
            Said::Networks(networks) => networks,
            Said::Nothing => &[],
        }
    }

    /// Whether `network` is guarded: where the node said that network,
    /// and for the one name whatever the node said or didn't. A
    /// machine that always reaches such a one is read as a worker;
    /// one it only probes for, or was last found to reach, counts
    /// where a carry's ground is judged.
    #[must_use]
    pub fn holds(&self, network: &str) -> bool {
        network == ALWAYS
            || match &self.0 {
                Said::Networks(said) => said.iter().any(|one| one == network),
                Said::Nothing => false,
            }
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
