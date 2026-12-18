//! The holds on other machines that this machine's node's book of
//! starts names each of its sessions' cells as starting, which an end
//! of a link says beside their presences so that a machine hearing
//! such a hold's own machine name the cell its starter finds the
//! word borne out.
//!
//! A lane that lands on another machine is counted in the book of
//! the machine its asker runs on, and the machine it lands on says
//! who asked for it. A machine that hears both keeps the second
//! word of a cell shown elsewhere only where the first bears it out
//! (`presence::heard::kept`), so the asker's machine says it.
//!
//! An end asks the node over its socket, as it asks what the node
//! says of its held sessions' returns ([`super::returns`]), by the
//! addresses its sessions go by: a cell with no hold of its own
//! starts lanes too. The ask runs in a task of its own and its
//! answer comes out where the returns' does. An address is asked
//! about again no oftener than [`ASKED_AGAIN_AFTER`], with the next
//! presence or the next minute's keep, and what the node last said
//! of one stands while it can't say. A node from before the ask
//! refuses it, which is read as none said of any.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::time::Duration;

use serde_json::Value;
use tokio::sync::mpsc;
use tokio::time::Instant;

use super::returns;
use super::started::{self, Unasked};
use crate::link::stubs;
use crate::wire::{Request, Response, StartedOn};

/// How long an address waits before its node is asked about it
/// again: this bounds how late a hold just started is said, and how
/// long one that ended is said still.
const ASKED_AGAIN_AFTER: Duration = Duration::from_secs(30);

/// What one ask of the node found: the addresses it asked about,
/// and the holds the node said each started, or why it said none.
#[derive(Debug)]
pub(in crate::link) struct Learned {
    due: Vec<String>,
    answer: Result<BTreeMap<String, Vec<StartedOn>>, Unasked>,
}

/// What an end knows its node to say its sessions' cells started on
/// other machines.
#[derive(Debug, Default)]
pub(in crate::link) struct Asked {
    /// The holds the node last said each address started, by the
    /// address in capitals; one it said none of is left out.
    said: BTreeMap<String, Vec<StartedOn>>,
    /// When each address was last asked about, answered or not.
    last: BTreeMap<String, Instant>,
    /// Whether an ask is out, so no second one goes while it is.
    asking: bool,
}

/// The addresses `body`, a presence of this machine's own session,
/// says it goes by, in capitals as addresses are compared: none of
/// a stub, which is another machine's session.
pub(in crate::link) fn addresses(body: &Value) -> impl Iterator<Item = String> + '_ {
    let own = body.get(stubs::RELAYED_FROM).is_none();
    let said = body.get("addresses").and_then(Value::as_array);
    let named = said.into_iter().flatten().filter(move |_| own);
    named
        .filter_map(Value::as_str)
        .filter(|address| crate::forage::is_address(address))
        .map(str::to_ascii_uppercase)
}

impl Asked {
    /// Whether the address `at` was last asked about leaves it due
    /// an ask at `now`.
    fn again(at: Option<&Instant>, now: Instant) -> bool {
        at.is_none_or(|at| now.duration_since(*at) >= ASKED_AGAIN_AFTER)
    }

    /// Whether [`Self::ask`] would ask at `now` of any of
    /// `addresses`: none is out, and one of them was never asked
    /// about or was at least [`ASKED_AGAIN_AFTER`] before.
    pub(in crate::link) fn due_of(&self, addresses: &[String], now: Instant) -> bool {
        let due = |address: &String| Self::again(self.last.get(address), now);
        !self.asking && addresses.iter().any(due)
    }

    /// Forgets every address not among `addresses`, and asks the
    /// node on `node` which holds on other machines its book names
    /// those of them due an ask as starting, as many as one ask
    /// names ([`StartedOn::ASKED_MOST`]), those asked about longest
    /// ago first, in a task of its own, unless an ask is out
    /// already; its answer goes to `learning`.
    pub(in crate::link) fn ask(
        &mut self,
        node: &Path,
        addresses: &BTreeSet<String>,
        learning: mpsc::UnboundedSender<returns::Learned>,
    ) {
        self.said.retain(|address, _| addresses.contains(address));
        self.last.retain(|address, _| addresses.contains(address));
        if self.asking {
            return;
        }
        let now = Instant::now();
        let mut due: Vec<(Option<Instant>, &String)> = (addresses.iter())
            .map(|address| (self.last.get(address).copied(), address))
            .filter(|(at, _)| Self::again(at.as_ref(), now))
            .collect();
        due.sort_unstable();
        due.truncate(StartedOn::ASKED_MOST);
        if due.is_empty() {
            return;
        }
        let due: Vec<String> = due
            .into_iter()
            .map(|(_, address)| address.clone())
            .collect();
        self.asking = true;
        let node = node.to_owned();
        tokio::spawn(async move {
            let said = |answer: Response| match answer {
                Response::StartedOn(said) => Some(said),
                _ => None,
            };
            let answer = started::answered(&node, &Request::StartedOn(due.clone()), said).await;
            // The link has ended once nothing hears this.
            let _ = learning.send(returns::Learned::started_on(Learned { due, answer }));
        });
    }

    /// Keeps what one ask found, at `now`, and answers whether it
    /// moved what the node says of any address, so the presence of
    /// the session that goes by it is owed again. A node from before
    /// the ask says none of any; one that couldn't say moves
    /// nothing, and what it last said stands.
    pub(in crate::link) fn learned(&mut self, learned: Learned, now: Instant) -> bool {
        self.asking = false;
        let Learned { due, answer } = learned;
        let mut said = match answer {
            Ok(said) => Some(said),
            Err(Unasked::Refused) => Some(BTreeMap::new()),
            Err(_) => None,
        };
        let mut moved = false;
        for address in due {
            if let Some(said) = &mut said {
                let mut holds = said.remove(&address).unwrap_or_default();
                holds.truncate(StartedOn::MOST);
                let before = if holds.is_empty() {
                    self.said.remove(&address)
                } else {
                    self.said.insert(address.clone(), holds.clone())
                };
                moved |= before.unwrap_or_default() != holds;
            }
            self.last.insert(address, now);
        }
        moved
    }

    /// The holds the node last said the cell of the session whose
    /// presence is `body` started on other machines, newest first
    /// as the node said them, [`StartedOn::MOST`] at most: those of
    /// each address it goes by, in the order it lists them, none
    /// twice.
    pub(in crate::link) fn of(&self, body: &Value) -> Vec<StartedOn> {
        let mut holds: Vec<StartedOn> = Vec::new();
        if self.said.is_empty() {
            return holds;
        }
        for hold in addresses(body)
            .filter_map(|address| self.said.get(&address))
            .flatten()
        {
            if holds.len() < StartedOn::MOST && !holds.contains(hold) {
                holds.push(hold.clone());
            }
        }
        holds
    }
}
