//! The ways that stand aside: of the machines a node was given, each
//! way whose way in said its machine is stopped, which waits until
//! what names the machine names it afresh. A machine stopped and
//! started again with what names it left as it was is named afresh
//! by nothing, so its way stood aside, and the machine read stopped
//! though it ran, for as long as the node did.
//!
//! So a take asked of this node that names such a machine has each
//! way to it dialled once more ([`StoodAside::names`]), and waits for
//! its link only until a way in says the machine stopped again
//! ([`StoodAside::awaited`]), or, where the machine's link was
//! dialled out of a rest within the minute, while a way kept to it
//! doesn't stand aside
//! ([`AtRest::may_bring`](super::at_rest::AtRest::may_bring)).
//! However many takes name the machine, its ways are dialled so no
//! more than once in
//! [`DIALLED_FOR`](super::at_rest::DIALLED_FOR). While its way in
//! goes on saying stopped no clock dials one but the one wait after
//! a node's start, below, which a way waits again where a rest of
//! its machine's link ends with its word kept, and no ask but a take
//! does, a take the node passes on by itself no more than a lend. A
//! way whose word was not kept, as one given by `--via`, is dialled
//! at once as such a rest ends.
//!
//! A way whose dial for a take ends any other way stands aside no
//! longer: its way in says the machine stopped no more, so it is
//! whatever any way given is whose dial ended so. Most are dialled
//! as a way whose link dropped, on that loop's own pace, which is
//! what links a machine just started, one given by `--via` and said
//! gone among them; one a file names that is said gone, one turned
//! away and one out of account wait as such a way does, dialled by
//! no take. A take within the minute then waits for the link until
//! the minute ends or a way in says stopped again, and no longer
//! than an ask waits for one dialled out of its rest, whether or
//! not a way still dials; where the link was dialled out of a rest
//! within the minute, it waits for that link as said above.
//!
//! One record for the node, kept in its
//! [`AtRest`](super::at_rest::AtRest) while the node runs and no
//! longer: a node that starts dials each such way once
//! ([`crate::node`]'s `rested_before`).

use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex, MutexGuard, PoisonError},
};

use tokio::sync::Notify;

use super::at_rest::DIALLED_FOR;

/// The ways that stand aside, and the machines a take had dialled out
/// of it.
#[derive(Debug, Clone, Default)]
pub struct StoodAside(Arc<Kept>);

#[derive(Debug, Default)]
struct Kept {
    of: Mutex<Of>,
    /// Told as a take has ways dialled.
    moved: Notify,
}

#[derive(Debug, Default)]
struct Of {
    /// Each way that stands aside now, by the number it was counted
    /// under, with the machine it reaches and whether a link over it
    /// named that machine in this run of the node.
    ways: BTreeMap<u64, (String, bool)>,
    /// The number the next way to stand aside is counted under.
    next: u64,
    /// Each machine whose ways a take had dialled: until when no
    /// take has them dialled so again, and whether its link is
    /// awaited still, which it is until a way to it stands aside
    /// anew.
    named: BTreeMap<String, (tokio::time::Instant, bool)>,
}

/// A way that stands aside, for as long as this is kept
/// ([`StoodAside::stands`]).
#[derive(Debug)]
pub struct Aside {
    all: StoodAside,
    way: u64,
}

impl Aside {
    /// Waits until a take names the machine this way reaches
    /// ([`StoodAside::names`]), which has it dialled once more.
    pub async fn named(&self) {
        loop {
            // Listening before it looks, so a take between the look
            // and the wait isn't missed.
            let moved = self.all.0.moved.notified();
            tokio::pin!(moved);
            moved.as_mut().enable();
            if !self.all.of().ways.contains_key(&self.way) {
                return;
            }
            moved.await;
        }
    }
}

impl Drop for Aside {
    fn drop(&mut self) {
        self.all.of().ways.remove(&self.way);
    }
}

impl StoodAside {
    /// Counts a way to `machine` as standing aside, until what this
    /// gives is dropped. A link awaited from a take's dial of the
    /// machine is awaited no longer: its way in said it stopped
    /// again.
    #[must_use]
    pub fn stands(&self, machine: &str) -> Aside {
        self.stood(machine, true)
    }

    /// [`Self::stands`], of a way no link over which has named its
    /// machine in this run of the node, `machine` being the name
    /// kept over the way from a run before: the node counts such a
    /// way among those kept to no machine
    /// ([`AtRest::kept`](super::at_rest::AtRest::kept)), so it is
    /// not counted among those kept to `machine` that stand aside
    /// ([`Self::stand`]).
    #[must_use]
    pub fn stands_unlinked(&self, machine: &str) -> Aside {
        self.stood(machine, false)
    }

    fn stood(&self, machine: &str, linked: bool) -> Aside {
        let mut of = self.of();
        let way = of.next;
        of.next += 1;
        of.ways.insert(way, (machine.to_owned(), linked));
        if let Some((_, awaited)) = of.named.get_mut(machine) {
            *awaited = false;
        }
        drop(of);
        Aside {
            all: self.clone(),
            way,
        }
    }

    /// Has each way to `machine` that stands aside dialled once
    /// more, for a take that names the machine, saying `why` in the
    /// one line the log holds of it: whether the take waits for the
    /// machine's link. A take within [`DIALLED_FOR`] of such a dial
    /// has nothing dialled, and waits only where no way in has said
    /// the machine stopped again since.
    pub fn names(&self, machine: &str, why: &str) -> bool {
        let now = tokio::time::Instant::now();
        let mut of = self.of();
        of.named.retain(|_, (until, _)| now < *until);
        if let Some((_, awaited)) = of.named.get(machine) {
            return *awaited;
        }
        let stood = of.ways.len();
        of.ways
            .retain(|_, (reached, _)| reached.as_str() != machine);
        if of.ways.len() == stood {
            return false;
        }
        of.named
            .insert(machine.to_owned(), (now + DIALLED_FOR, true));
        drop(of);
        self.0.moved.notify_waiters();
        said!("{machine}, which its way in said is stopped, is dialled once more: {why}");
        true
    }

    /// How many of the ways the node counts as kept to `machine`
    /// stand aside now, where any way to it does: none where no way
    /// to it stands aside. One whose machine no link named in this
    /// run ([`Self::stands_unlinked`]) is a way to it and not
    /// counted.
    #[must_use]
    pub fn stand(&self, machine: &str) -> Option<usize> {
        let of = self.of();
        let mut ways = (of.ways.values())
            .filter(|(reached, _)| reached.as_str() == machine)
            .peekable();
        ways.peek()?;
        Some(ways.filter(|(_, linked)| *linked).count())
    }

    /// Whether `machine`'s link is awaited still from a take's dial
    /// of its ways ([`Self::names`]): they were dialled so within
    /// [`DIALLED_FOR`], and none has stood aside since.
    #[must_use]
    pub fn awaited(&self, machine: &str) -> bool {
        let now = tokio::time::Instant::now();
        (self.of().named.get(machine)).is_some_and(|(until, awaited)| *awaited && now < *until)
    }

    fn of(&self) -> MutexGuard<'_, Of> {
        self.0.of.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
