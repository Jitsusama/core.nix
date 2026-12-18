//! The words that join, from a terminal here, a session a list
//! names, given the words that join it on its own machine: those as
//! they are for one here, and for one elsewhere what the link that
//! reaches its machine says runs them there.
//!
//! A link the other machine dialled says no way to it that this
//! node dialled: its words are SSH to that machine by its name,
//! which reaches it only where this machine's own SSH does. The
//! machine that dialled can join a window back
//! ([`super::super::joins::back`]), where the join asks this node
//! to have it done, and a join asks only where its words say
//! `--joined-back`. So the words of a session held on such a
//! machine say it, last of the join's own and ahead of the way they
//! carry: the join asks first, and goes on by that way where the
//! node has it joined back by none.
//!
//! The word is said of a machine reached only by a link another
//! process carries to this node, as the end of one that machine
//! dialled does. One this node keeps a link to in its own process
//! it dials itself, and would answer the ask in a sentence the
//! window prints at every join. It is a word of `attach --on` with
//! a hold's id, so it is said in a join of that hold on that
//! machine that carries a way and in no other words: a session
//! within a pi host stands in no hold, and is joined as it was.
//! Whether the machine that dialled joins the window back is its
//! own to say, in words the window prints.

use super::super::Shared;
use crate::record::Session;
use crate::store::Store;

/// The word a join says to ask its node to have its window joined
/// back, as `mycelium attach` reads it.
const JOINED_BACK: &str = "--joined-back";

/// `joins` with the word that asks a window joined back
/// ([`JOINED_BACK`]), ahead of the `--` their way follows, where
/// they are a join of the hold `held` on `machine` that carries a
/// way and this node `dials` that machine by no link of its own;
/// and as they are otherwise.
pub(super) fn asking_back(
    mut joins: Vec<String>,
    (machine, held): (&str, &str),
    dials: bool,
) -> Vec<String> {
    let join = ["attach", "--on", machine, held, "--"];
    let mut said = joins.windows(join.len());
    let at = said.position(|said| said.iter().eq(join));
    if let Some(at) = at.filter(|_| !dials) {
        joins.insert(at + join.len() - 1, JOINED_BACK.to_owned());
    }
    joins
}

impl<S: Store> Shared<S> {
    /// The words that join `session` from a terminal here, given
    /// `words`, those that join it on its own machine: `words` for
    /// one here, and for one elsewhere what the link that reaches
    /// its machine says runs them there, with the word that asks
    /// its window joined back where it is held on a machine this
    /// node keeps no link to in its own process
    /// ([`asking_back`]). None for one elsewhere that no link
    /// reaches now.
    pub(in crate::node) fn joined_from_here(
        &self,
        session: &Session,
        words: Vec<String>,
    ) -> Option<Vec<String>> {
        let machine = session.machine.as_str();
        if machine == self.machine {
            return Some(words);
        }
        let there = self.asks.there(machine)?;
        let joins = there(machine, &words);
        let Some(held) = session.held.as_deref() else {
            return Some(joins);
        };
        Some(asking_back(
            joins,
            (machine, held),
            self.asks.keeps(machine),
        ))
    }
}
