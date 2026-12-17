//! A lane a worker sprouts on the machine that dialled it: the one
//! whole start a worker asks of this machine, which of a worker's
//! starts is one, and how it is handed to this machine's node.
//!
//! A worker is asked and asks nothing back, so a session there
//! could begin work on every machine but the one that reached it.
//! A cell begins a cell wherever it runs, so a worker's sprout is
//! let here, held to what makes it one: its command is a sprout's
//! word for word, it declares the strict fence, and it begins in a
//! folder of its own, with no repository, no tree cut and no carry.
//! Any other start a worker asks stays refused, and the refusal
//! names this one.

use crate::link::End;
use crate::placement::FenceKind;
use crate::store::Store;
use crate::wire::Start;

/// What a machine does of the starts a worker it dialled asks, said
/// ahead of whom it is refused as: the one start it does take.
const ONLY_A_SPROUT: &str = "starts only a sprout with no repository for";

impl<S: Store> End<S> {
    /// Whether `start` is a lane a worker this node dialled sprouts
    /// here: the other end is a worker a provider lent
    /// ([`Self::lent`]), never the machine that keeps copies, the
    /// command is a sprout's own ([`crate::sprout::is_a_sprouts`]), it declares
    /// the strict fence, since this machine's agent fence may open
    /// what a worker's opens none of, and it begins strictly in a
    /// sprout's own folder
    /// ([`crate::sprout::own_id`]), which that node makes itself: it
    /// names no zone, since a tree is cut only where a machine
    /// declares how, and marks no carry.
    pub(in crate::link) fn sprouts_as_its_worker(&self, start: &Start) -> bool {
        let folder = start.folder.as_deref();
        let its_own = folder.is_some_and(|folder| crate::sprout::own_id(folder).is_some());
        self.lent()
            && crate::sprout::is_a_sprouts(&start.command)
            && start
                .work
                .fence
                .is_some_and(|fence| fence.kind == FenceKind::Strict)
            && (start.strict && its_own && start.zone.is_none())
            && !start.carries
    }

    /// Whether a worker's `start` is judged as it's answered and not
    /// refused as a worker's is: a sibling's arrival
    /// ([`Self::asks_an_arrival`]), the arrival of a carry this end
    /// asked back ([`Self::carried_back`]), or a lane the worker
    /// sprouts here ([`Self::sprouts_as_its_worker`]).
    pub(in crate::link) fn lets_a_workers(&self, start: &Start) -> bool {
        self.asks_an_arrival(start) || self.carried_back(start) || self.sprouts_as_its_worker(start)
    }

    /// Hands the lane `start` a worker sprouts here
    /// ([`Self::sprouts_as_its_worker`]) to this machine's node, said
    /// proven though no key proved the worker: this node's own dial
    /// reached it, by its provider's program, and the name it goes by
    /// is the one held to that dial. So the node books the start as
    /// relayed from that worker, and that worker alone ends it for
    /// the cell that sprouted it ([`Self::end_refused`]). A node
    /// where a person works takes it as every relay of its link, in
    /// the fence it declares, and counts it toward no cell: its
    /// bounds are the asking node's, but for how many of one
    /// worker's lanes go on this machine at once, which this node
    /// holds to four. One where none works takes it as an agent's,
    /// counted and fenced as a proven sibling's is.
    pub(in crate::link) fn answer_sprouted(&self, ask: u64, start: Start) {
        let mut handing = self.handing();
        handing.said.0 = true;
        tokio::spawn(handing.hand(ask, start));
    }

    /// What this machine does of the starts the other end asks, where
    /// that end is refused one as a worker is
    /// ([`Self::start_refused`]): nothing, or, of a worker a provider
    /// lent, only the lane it sprouts
    /// ([`Self::sprouts_as_its_worker`]).
    pub(in crate::link) const fn starts_nothing_for(&self) -> &'static str {
        if self.lent() {
            ONLY_A_SPROUT
        } else {
            "starts nothing for"
        }
    }
}
