//! A line judged as a client says it: one that would go no further
//! than the machine it is said on.
//!
//! A worker's line is taken elsewhere only from a session that
//! machine holds a presence for. So one said at a worker's node
//! under a name only another machine's session holds is left by
//! each of its ends that passes none on, and one under a name no
//! session holds waits two minutes at each far end and is let go
//! there. Either was answered `Sent`, so a program that is no
//! session, saying under a session's name, heard nothing of it. The
//! node can tell both as the line is said, by the presences its
//! ends read: it refuses one that names no session standing here,
//! and keeps one that does under [`mesh::NO_FURTHER`], which no end
//! says.
//!
//! Only a worker is judged: a lasting machine's ends pass each line
//! on, and what they say is taken at their word. Nor is a worker
//! that made a machine still standing, whose end to it passes each
//! on too. A name nobody holds is judged only of an asker the
//! kernel puts in no hold here, so a session's own line, said in
//! the moment its presence reads as gone, goes on and waits at the
//! far end. A line to the whole machine stays on it as it is, and a
//! reading of presences that came up short judges nothing.

use serde_json::{Value, json};

use super::answers;
use crate::group::Group;
use crate::link;
use crate::link::messages::sent::theirs::{Holder, holder};
use crate::made::Standing;
use crate::mesh;
use crate::node::{Shared, runs_in};
use crate::store::leaves::FROM_PROVED;
use crate::store::{Presence, Store};
use crate::wire::{Draft, Reply, Response, Saying};

/// Why a line goes no further than the machine it was said on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NoFurther {
    /// Only a session on another machine answers to its sender's
    /// name.
    HeldElsewhere,
    /// No session holds its sender's name.
    HeldNowhere,
}

impl NoFurther {
    /// The word a line kept so says under [`mesh::NO_FURTHER`].
    const fn word(self) -> &'static str {
        match self {
            Self::HeldElsewhere => "held-elsewhere",
            Self::HeldNowhere => "held-nowhere",
        }
    }

    /// What a client is told of a line as `from` that `machine`
    /// keeps none of, since it names no session there: the longer
    /// of the two says less, so neither passes what a refusal may
    /// hold under the longest names.
    fn refusal(self, machine: &str, from: &str) -> String {
        let (why, lacks) = match self {
            Self::HeldElsewhere => (
                "only a session on another machine answers to that name",
                "session here, so it would reach nobody",
            ),
            Self::HeldNowhere => (
                "no session holds that name, which a worker's line needs to be taken elsewhere",
                "session here",
            ),
        };
        format!(
            "{machine} carries no line as {from} past itself: {why}, and the line names no \
             {lacks}; say it with --program NAME"
        )
    }
}

/// Whether `presence` hears a line to `group`: the group is a
/// peer's own and names an address it answers to, or it lists the
/// group, or one within it, among its own.
fn hears(presence: &Presence, group: &Group) -> bool {
    let address = group.as_str().strip_prefix("peer.");
    if address.is_some_and(|address| answers(presence, address)) {
        return true;
    }
    let within = format!("{}.", group.as_str());
    let listed = presence.body.get("groups").and_then(Value::as_array);
    (listed.into_iter().flatten())
        .filter_map(|said| Group::said(said.as_str()?).ok())
        .any(|said| said == *group || said.as_str().starts_with(&within))
}

impl<S: Store> Shared<S> {
    /// Sends what a client `said` on the mesh; the store's change
    /// brings it back to every watch, as any session's message
    /// comes. One that would go no further than this machine
    /// ([`Self::held_to`]) is refused, with nothing kept, where no
    /// session standing here hears it, and else kept saying why
    /// under [`mesh::NO_FURTHER`]. A program's line is the node's
    /// to say ([`Self::said_by_a_program`]), and what the node says
    /// of itself goes by [`Self::say`] instead.
    pub(in crate::node) fn sent(&self, said: &Saying) -> Reply {
        self.sent_as(said, false)
    }

    /// [`Self::sent`], the line kept saying that its sender was
    /// proved ([`FROM_PROVED`]) where the process that asks was
    /// `proved` to be the session it names ([`Self::asks_as`]):
    /// this node keeps that it marked the line, in its memory
    /// alone, before the line is kept.
    pub(super) fn sent_as(&self, said: &Saying, proved: bool) -> Reply {
        if let Some(label) = &said.program {
            return self.said_by_a_program(&said.draft, label);
        }
        let draft = &said.draft;
        let (id, mut body) = self.drafted(draft)?;
        if let Some((why, heard)) = self.held_to(draft) {
            if !heard {
                return Err(why.refusal(&self.machine, &draft.from));
            }
            body[mesh::NO_FURTHER] = json!(why.word());
        }
        if proved {
            body[FROM_PROVED] = json!(true);
            self.store.marks().prove(&id, &body);
        }
        let sent = self.put(&id, &body)?;
        Ok(Response::Sent(Box::new(sent)))
    }

    /// Why `draft` would go no further than this machine, and
    /// whether a session standing here hears it; none where it goes
    /// as any line does, or the node can't tell.
    fn held_to(&self, draft: &Draft) -> Option<(NoFurther, bool)> {
        let whole = |group: &Group| mesh::machine_wide(&mesh::target_for(group));
        if draft.groups.iter().any(whole) || !self.is_a_worker() {
            return None;
        }
        let reading = self.store.reading();
        let why = match holder(&reading, &draft.from)? {
            Holder::Here => return None,
            Holder::Elsewhere => NoFurther::HeldElsewhere,
            Holder::Nobody if self.asker_is_held() => return None,
            Holder::Nobody => NoFurther::HeldNowhere,
        };
        if self.made_one_standing() {
            return None;
        }
        let here = |one: &&Presence| one.elsewhere.is_none() && link::stands(one);
        let mut standing = reading.presences.iter().filter(here);
        let heard = standing.any(|one| draft.groups.iter().any(|group| hears(one, group)));
        Some((why, heard))
    }

    /// Whether this machine declares itself a worker, as its links
    /// are told it does: one whose lines another machine takes only
    /// from a session it holds a presence for.
    fn is_a_worker(&self) -> bool {
        crate::declared::kept(&self.declared).is_some_and(|said| said.is_worker(&self.guarded))
    }

    /// Whether the book of machines made holds one still standing,
    /// for this realm or for none it names, or can't be read: this
    /// node's end of a link to a machine it made passes on each line
    /// it holds.
    fn made_one_standing(&self) -> bool {
        let stands = |made: Standing| !(made.made.is_empty() && made.unnamed.is_empty());
        self.book.standing().map_or(true, stands)
    }

    /// Whether the process that asks runs in a hold kept here, as
    /// the kernel tells its forebears, or the kernel named none.
    pub(in crate::node) fn asker_is_held(&self) -> bool {
        let Some(asker) = self.client else {
            return true;
        };
        let holds = crate::hold::held(&self.held);
        (holds.iter()).any(|one| runs_in(&holds, &one.id, asker, &self.processes).is_ok())
    }
}
