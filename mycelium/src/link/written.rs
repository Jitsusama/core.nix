//! What an end writes of the other end's machine, a word at a time.
//!
//! An end says its machine again each minute and as the machines it
//! links move, and a word is written to the store only where it says
//! more than the last written ([`Written::more`]), as it was said but
//! for one thing.
//!
//! An end whose node has yet to answer it says its machine as the end
//! measures it, with nothing declared, and a node starts again at
//! each build it takes. What the machine last declared over a link
//! stands through such a silence on that link
//! ([`super::declared_heard`]), but a new link has heard nothing, and
//! its first word was written whole over the record the link before
//! it left: a machine whose launcher takes an arrival read as saying
//! no such thing, and a carry to it was refused, until its node
//! answered. So a link reads what the record declares once, at its
//! first word that declares nothing, its node yet to answer, and
//! writes each such word with that, for [`KEPT_FOR`] at most from
//! the first, the bound a silence is kept through on one link: a
//! node that never answers must come to read as declaring nothing. A
//! word the node answered, declaring something or saying that it
//! declares nothing, is written as said at once, and the link goes
//! by what it heard from then on.
//!
//! A record that reads as having left stands for nothing: its
//! leaving may be this node's word of a machine it let go
//! ([`crate::store::left`]), which a machine made again under that
//! name, or put back, never said.
//!
//! Only the record stands so. What this end shares with the machine,
//! and what it takes the machine for, go by what this link heard: the
//! record is a file a session of this machine may write, so the word
//! is handed back as it was heard. Whoever reads the record meanwhile
//! reads the older word, as the node does where it judges a carry to
//! a machine beside it.

use std::io;

use tokio::time::Instant;

use super::declared_heard::KEPT_FOR;
use super::stubs::{More, Written};
use crate::declared::Declared;
use crate::facts::Machine;
use crate::store::Store;

/// How this link stands with the other end's node, by the words of
/// its machine heard so far.
#[derive(Debug, Default)]
enum Node {
    /// No word of the machine was heard yet.
    #[default]
    Unheard,
    /// Each word heard declared nothing, the node not having
    /// answered: when the first of them was heard, and what the
    /// record declared then.
    Silent(Instant, Box<Declared>),
    /// The node answered, the record had nothing to stand with, or
    /// the silence passed [`KEPT_FOR`]: the record stands in for
    /// nothing on this link any more.
    Settled,
}

/// The other end's machine as this end last wrote it to the store,
/// and how the link stands with that machine's node.
#[derive(Debug, Default)]
pub struct Kept {
    last: Option<Written>,
    node: Node,
}

impl Kept {
    /// Writes `said`, the other end's machine as heard at `now`, to
    /// `store`, where it says more than the last written, and answers
    /// how the write went, or nothing where none was made. A word
    /// that says only more machines linked is written linking those
    /// the last written linked too. One that declares nothing, where
    /// its node has not `answered` on this link, in this word or one
    /// before, is written with what the record declared before the
    /// link ([`Self::declared_before`]), and `said` is handed back
    /// declaring nothing, as it was heard. One the store refused is
    /// put again by the next.
    pub fn keep(
        &mut self,
        store: &impl Store,
        said: &mut Machine,
        answered: bool,
        now: Instant,
    ) -> Option<io::Result<()>> {
        if answered {
            self.node = Node::Settled;
        }
        let silent = !answered && said.declared.is_none();
        if silent {
            said.declared = self.declared_before(store, &said.name, now);
        }
        let put = self.put(store, said);
        if silent {
            said.declared = None;
        }
        put
    }

    /// Writes `said` to `store` where it says more than the last
    /// written, and answers how the write went.
    fn put(&mut self, store: &impl Store, said: &mut Machine) -> Option<io::Result<()>> {
        match self.last.as_ref().map(|last| last.more(said)) {
            Some(More::Nothing) => return None,
            Some(More::Links(all)) => said.links = all,
            Some(More::Else) | None => {}
        }
        let put = store.put_machine(said);
        self.last = put.is_ok().then(|| Written::of(said));
        Some(put)
    }

    /// What `store`'s record of `machine` declared before this link,
    /// for a word heard at `now` that declares nothing, its node
    /// having answered nothing here: what the record held at the
    /// first such word, where it didn't read as left, while that
    /// word is no older than [`KEPT_FOR`], and nothing past that,
    /// from then on. The log is told once as it begins to stand and
    /// once as it ends.
    fn declared_before(
        &mut self,
        store: &impl Store,
        machine: &str,
        now: Instant,
    ) -> Option<Declared> {
        match &self.node {
            Node::Settled => None,
            Node::Silent(since, declared) => {
                let silent = now.saturating_duration_since(*since);
                if silent <= KEPT_FOR {
                    return Some(Declared::clone(declared));
                }
                said!(
                    "{machine}'s node has answered nothing on this link for {}s, so what its \
                     record declared before the link is no longer taken for it",
                    silent.as_secs()
                );
                self.node = Node::Settled;
                None
            }
            Node::Unheard => {
                let kept = (store.machines().into_iter()).find(|kept| kept.name == machine);
                let declared = kept
                    .and_then(|kept| kept.declared)
                    .filter(|declared| !declared.has_left(jiff::Timestamp::now()));
                let Some(declared) = declared else {
                    self.node = Node::Settled;
                    return None;
                };
                said!(
                    "{machine}'s node has yet to answer on this link, as one does while it \
                     starts, so what its record declared before the link stands for up to {}s",
                    KEPT_FOR.as_secs()
                );
                self.node = Node::Silent(now, Box::new(declared.clone()));
                Some(declared)
            }
        }
    }
}
