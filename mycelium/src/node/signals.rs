//! The node saying its receptors' climbs on their networks (`stimuli`):
//! as the receptor's own cell, `<source>@<machine>`, which only this node
//! speaks as. A client can't send as a name with `@` in it, a link never
//! carries a receptor's, and a message from a receptor's name is served
//! only when this node said it this run. Its own name,
//! `mycelium@<machine>`, is held the same way on this machine, but for
//! a finding that answers nothing, which a link and a share write by
//! paths of their own. A link asks the node nothing of a line under
//! that name: it carries one as any other, and one carried in to the
//! machine whose node it names is kept and wakes no parked session. What
//! reads the store's folder itself, as a session does, isn't the node's
//! to vouch for.

mod accounts;
mod program;

use std::collections::{BTreeMap, HashMap, HashSet};

use jiff::Timestamp;
use serde_json::Value;

use super::Shared;
use crate::mesh;
use crate::record::{Intent, Message};
use crate::stimuli::{Signals, Table, speaks_as_receptor};
use crate::store::Store;
use crate::wire::Draft;

/// How many lines refused under the node's own name a run says in its
/// log, so a folder filled with them fills no log.
const REFUSALS_SAID: usize = 16;

/// How much of a refused line's sender and id the log says, since
/// whoever laid the line chose both.
const SAID_MOST: usize = 80;

/// What the node said this run under a name only it speaks as: each
/// line's id with a digest of all it said, so a file rewritten under an
/// id the node said reads as another hand's.
#[derive(Debug, Default)]
pub(super) struct Spoken(HashMap<String, blake3::Hash>);

impl Spoken {
    /// The ids of the lines it said.
    #[cfg(test)]
    pub(super) fn iter(&self) -> impl Iterator<Item = &String> {
        self.0.keys()
    }
}

/// The lines the node refused under a name only it speaks as, and what
/// of them it said in its log.
#[derive(Debug, Default)]
pub(super) struct Refused {
    /// Their ids, so reading the store whole skips each.
    ids: HashSet<String>,
    /// How many under the node's own name the log was told of, each
    /// by itself.
    said: usize,
    /// Those under the node's own name found as it first read the
    /// store whole, until the log is told of them together.
    held: Held,
    /// Whether that first read has ended.
    read: bool,
}

/// The lines under the node's own name that it held when it started:
/// how many, and the first's sender and id as the log is given them.
#[derive(Debug, Default)]
struct Held {
    count: usize,
    first: Option<(String, String)>,
}

impl Refused {
    /// Counts the line `id` from `from`, first refused now under the
    /// node's own name, and answers its number among those the log is
    /// told of each by itself, or nothing. One found `reading` the
    /// store whole for the first time is, as a rule, what the node
    /// said in an earlier run and vouches for no longer: it is kept
    /// for [`Shared::held_said`] to say with the rest of that read,
    /// so a start among many spends none of the [`REFUSALS_SAID`].
    /// When a line came is what the node saw, never what its id says.
    fn tells(&mut self, from: &str, id: &str, reading: bool) -> Option<usize> {
        if reading && !self.read {
            self.held.count += 1;
            self.held.first.get_or_insert_with(|| (cut(from), cut(id)));
            return None;
        }
        (self.said < REFUSALS_SAID).then(|| {
            self.said += 1;
            self.said
        })
    }
}

/// All `message` says, as one digest: a line read back from the store
/// is the one the node wrote only where every field of it is. None
/// where it can't be written out, which then matches nothing.
fn digest(message: &Message) -> Option<blake3::Hash> {
    let said = serde_json::to_vec(message).ok()?;
    Some(blake3::hash(&said))
}

/// The first of `said` the log is given, with nothing in it that could
/// start a line of its own.
fn cut(said: &str) -> String {
    let cut: String = said.chars().take(SAID_MOST).collect();
    cut.escape_debug().to_string()
}

impl<S: Store + Clone + Send + Sync + 'static> Shared<S> {
    /// Says each receptor's climb the person's table names, as the
    /// receptors are judged again, until the node ends.
    pub(super) async fn signal_receptors(self) {
        let (table, why) =
            Table::read(self.stimuli.as_deref(), &self.runs.declarers, &self.machine);
        if let Some(why) = why {
            said!("mycelium: {why}");
        }
        let mut told = self.said.receptors.subscribe();
        let mut signals = Signals::default();
        loop {
            let held: BTreeMap<_, _> = self
                .receptors
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .clone();
            for draft in signals.after(&held, &table, &self.machine, Timestamp::now()) {
                if let Err(why) = self.speak(&draft) {
                    said!("mycelium: {} couldn't be said: {why}", draft.from);
                }
            }
            if told.changed().await.is_err() {
                return;
            }
        }
    }

    /// Holds `body`, a line the node is about to write under a name
    /// only it speaks as, as its own: its id with all it says.
    pub(super) fn vouch(&self, body: &Value) -> Result<Message, String> {
        let unread = || "the message didn't read back".to_owned();
        let message = mesh::message(body).ok_or_else(unread)?;
        let said = digest(&message).ok_or_else(unread)?;
        self.spoken
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .0
            .insert(message.id.clone(), said);
        Ok(message)
    }

    /// Writes one of its receptors' signals to the store, vouched for
    /// first, so the store's change brings it back as this node's own.
    pub(super) fn speak(&self, draft: &Draft) -> std::io::Result<()> {
        let (id, body) = mesh::written(draft, std::process::id());
        self.vouch(&body).map_err(std::io::Error::other)?;
        self.store.put_message(&id, &body).map(drop)
    }

    /// Sends what the node says under its own name, vouched for first
    /// as a receptor's signal is. A client's message and a worker's
    /// never come this way, so neither is vouched for.
    pub(super) fn say(&self, draft: &Draft) -> Result<Message, String> {
        let (id, body) = self.drafted(draft)?;
        self.vouch(&body)?;
        self.put(&id, &body)
    }

    /// Whether `from` reads as this node's own name: `mycelium` before
    /// its `@` once case, digits and punctuation are set aside, as a
    /// receptor's name is read, and this machine after it, whatever its
    /// case.
    fn reads_as_itself(&self, from: &str) -> bool {
        crate::stimuli::speaks_as_node(from, &self.machine)
    }

    /// Whether `message` is one the node takes: any but one from a
    /// receptor's name or its own, which it takes only when it said it
    /// this run and the line still says all it said. One kind under its
    /// own name is taken unsaid, since a link and a share write it by
    /// paths of their own: a finding that answers nothing, replaces
    /// nothing, ends no hold, crosses no realm and invites nobody,
    /// which starts no turn and wakes no session. One it refuses is
    /// remembered, so reading the store whole skips it, and one under
    /// its own name is said in the log, the first few of a run. One
    /// that bears words the judge of what leaves a machine is asked
    /// of is judged as it is read ([`Self::judge_line`]), taken or
    /// not: every message the node reads comes by here or by
    /// [`Self::takes_read`].
    pub(super) fn takes(&self, message: &Message) -> bool {
        self.judge_line(message);
        self.judges(message, false)
    }

    /// Whether `message`, found reading the store whole, is one the
    /// node takes, as [`Self::takes`] judges it. One under its own
    /// name refused in the node's first such read is said with the
    /// rest of that read, by [`Self::held_said`].
    pub(super) fn takes_read(&self, message: &Message) -> bool {
        self.judge_line(message);
        self.judges(message, true)
    }

    /// Ends the node's first read of the store whole: the log is told,
    /// together, of the lines under its own name refused in it, by
    /// their number and the first's sender and id. Any read after
    /// says nothing here.
    pub(super) fn held_said(&self) {
        let held = {
            let mut refused = self
                .refused
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if refused.read {
                return;
            }
            refused.read = true;
            std::mem::take(&mut refused.held)
        };
        if let Some((from, id)) = held.first {
            said!(
                "mycelium: lines kept as from {from}, which only this node speaks as, that \
                 it held when it started: {}, the first {id}; it said none of them this \
                 run, so it takes none",
                held.count
            );
        }
    }

    /// Whether `message` is one the node takes, found `reading` the
    /// store whole or as it landed.
    fn judges(&self, message: &Message, reading: bool) -> bool {
        let own = self.reads_as_itself(&message.from);
        let unasked = message.intent == Some(Intent::Finding)
            && message.re.is_none()
            && message.supersedes.is_none()
            && message.for_realm.is_none()
            && message.invite.is_none()
            && !message.ends_hold;
        if (own && unasked) || !(own || speaks_as_receptor(&message.from)) {
            return true;
        }
        let said = self
            .spoken
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .0
            .get(&message.id)
            .copied();
        if said.is_some() && said == digest(message) {
            return true;
        }
        let nth = {
            let mut refused = self
                .refused
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let first = refused.ids.insert(message.id.clone());
            (first && own)
                .then(|| refused.tells(&message.from, &message.id, reading))
                .flatten()
        };
        if let Some(nth) = nth {
            let more = if nth == REFUSALS_SAID {
                "; it says no more of these this run"
            } else {
                ""
            };
            said!(
                "mycelium: a line kept as from {}, which only this node speaks as, isn't \
                 one it said this run as it is kept, so the node takes none of it: {}{more}",
                cut(&message.from),
                cut(&message.id)
            );
        }
        false
    }

    /// The ids of the messages from a receptor's name or its own it
    /// refused.
    pub(super) fn refused_ids(&self) -> HashSet<String> {
        self.refused
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .ids
            .clone()
    }
}
