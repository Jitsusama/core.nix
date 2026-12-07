//! The node saying its receptors' climbs on their networks (`stimuli`):
//! as the receptor's own cell, `<source>@<machine>`, which only this node
//! speaks as. A client can't send as a name with `@` in it, a link never
//! carries one, and a message from a receptor's name is served only when
//! this node said it this run. Its own name, `mycelium@<machine>`, is
//! held the same way, but for a finding that answers nothing, which a
//! link and a share write by paths of their own. What reads the store's
//! folder itself, as a session does, isn't the node's to vouch for.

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

/// The lines the node refused under a name only it speaks as, and how
/// many of them it said in its log.
#[derive(Debug)]
pub(super) struct Refused {
    /// Their ids, so reading the store whole skips each.
    ids: HashSet<String>,
    /// How many under the node's own name, sent since it started, the
    /// log was told of.
    said: usize,
    /// When the node started, in milliseconds, as an id says when its
    /// line was sent.
    since: i64,
    /// Whether the log was told of one sent before the node started.
    earlier: bool,
}

impl Default for Refused {
    /// None refused yet, by a node starting now.
    fn default() -> Self {
        Self {
            ids: HashSet::new(),
            said: 0,
            since: Timestamp::now().as_millisecond(),
            earlier: false,
        }
    }
}

/// What the log is told of a line refused under the node's own name.
enum Telling {
    /// That it was sent before the node started, said of the first
    /// such line alone.
    Earlier,
    /// That it isn't one the node said, as the one of this number
    /// among those sent since it started.
    Since(usize),
}

impl Refused {
    /// What the log is told of the line `id`, first refused now under
    /// the node's own name, or nothing. One whose id says it was sent
    /// before the node started is, as a rule, what the node said in an
    /// earlier run and vouches for no longer: the first is said and
    /// stands for the rest, so a start among many spends none of the
    /// [`REFUSALS_SAID`] kept for lines sent since.
    fn tells(&mut self, id: &str) -> Option<Telling> {
        if crate::store::folders::sent_at(id).is_some_and(|sent| sent < self.since) {
            let first = !self.earlier;
            self.earlier = true;
            return first.then_some(Telling::Earlier);
        }
        (self.said < REFUSALS_SAID).then(|| {
            self.said += 1;
            Telling::Since(self.said)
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
        let (table, why) = Table::read(self.stimuli.as_deref(), &self.runs.declarers);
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
        from.split_once('@').is_some_and(|(said, machine)| {
            let letters: String = said
                .chars()
                .filter(char::is_ascii_alphabetic)
                .map(|c| c.to_ascii_lowercase())
                .collect();
            letters == "mycelium"
                && machine
                    .replace('-', "_")
                    .eq_ignore_ascii_case(&self.machine.replace('-', "_"))
        })
    }

    /// Whether `message` is one the node takes: any but one from a
    /// receptor's name or its own, which it takes only when it said it
    /// this run and the line still says all it said. One kind under its
    /// own name is taken unsaid, since a link and a share write it by
    /// paths of their own: a finding that answers nothing, replaces
    /// nothing, ends no hold, crosses no realm and invites nobody,
    /// which starts no turn and wakes no seat. One it refuses is
    /// remembered, so reading the store whole skips it, and one under
    /// its own name is said in the log: the first few of a run sent
    /// since the node started, and the first sent before it.
    pub(super) fn takes(&self, message: &Message) -> bool {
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
        let telling = {
            let mut refused = self
                .refused
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let first = refused.ids.insert(message.id.clone());
            (first && own).then(|| refused.tells(&message.id)).flatten()
        };
        let (from, id) = (cut(&message.from), cut(&message.id));
        match telling {
            Some(Telling::Earlier) => said!(
                "mycelium: a line kept as from {from}, which only this node speaks as, was \
                 sent before this node started, so the node takes none of it: {id}; it says \
                 no other sent before it started"
            ),
            Some(Telling::Since(nth)) => {
                let more = if nth == REFUSALS_SAID {
                    "; it says no more of these this run"
                } else {
                    ""
                };
                said!(
                    "mycelium: a line kept as from {from}, which only this node speaks as, \
                     isn't one it said this run as it is kept, so the node takes none of it: \
                     {id}{more}"
                );
            }
            None => {}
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
