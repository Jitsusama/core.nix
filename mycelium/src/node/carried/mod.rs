//! A carry from this machine as the node orders it, carries it on and
//! answers for it where it fails: the methods of the node's shared
//! state for that, kept apart from `../mod.rs` for its length.
//!
//! - `ordered.rs`: a carry an orchestrator orders, or a session asks
//!   of itself, judged once and put into the session's inbox.
//! - `shared_from.rs`: where a carry shares its quest from, and the
//!   refusal of one whose quest this machine couldn't share.
//! - `on.rs`: a carry carried on in the background, and how it ended.
//! - `moved.rs`: what such a carry's line says of each session it
//!   carried, and the copy of the line laid for this machine's maker.
//! - `owed_home.rs`: a carry a made machine's node made to a worker
//!   beside it, owed the machine that made it past its day: which
//!   that machine heard, and those laid apart for the end that tells
//!   it, until it has heard them and a day after.
//! - `timed.rs`: what a made machine's node tells of how long a
//!   carry of its own took, once it has ended: the line its timings
//!   keep of it, bounded.
//! - `together.rs`: the sessions of one quest a program's asking
//!   carries together, judged all first, then each kept and told.
//! - `told.rs`: who is told of a carry: the cell that orchestrates its
//!   quest and the cell that started each session.
//! - `failed.rs`: what the node does once a carry failed, and what it
//!   says in the handover of each session's done file.
//! - `dated_before.rs`: what is told of a told session at rest here
//!   whose done file is dated before its carry was ordered.
//! - `judged.rs`: the words a node lays on what a session is told as
//!   its carry is ordered, its own to say whatever the asker gave.
//! - `kept.rs`: what is kept beside a failed carry's line, and the
//!   telling an earlier run of the node left untold.
//! - `stopped.rs`: a failed carry a stopped run of the node left, done
//!   and told by the node started again.
//! - `unended.rs`: a carry a stopped run of the node told and kept
//!   no end of, kept as failed by the node started again.
//! - `own_failed.rs`: the failed carries a run of the node holds in
//!   memory: its own to tell of, and the minute of each the limits
//!   paced again.
//! - `back.rs`: a session brought back here after its carry failed.
//! - `arrival_said.rs`: what a node says on a carry's arrival it
//!   relays, and what the node it is relayed to keeps of that.
//! - `paced.rs`: the count of failed carries each session ran here
//!   again after, which paces an agent's next carry of it.
//! - `whys.rs`: why a session whose carry failed isn't started again,
//!   as `back.rs` and `failed.rs` both say it.
//! - `looked_at.rs`: the carries the node ordered as far back as
//!   settling looks, and those of the last day, read off its record,
//!   which a look that finds it past its length trims first; and
//!   those shown, each with what settling it came to.
//! - `counted.rs`: how long that record is, said in the node's log
//!   once as it starts, and the trim of one past its length.
//! - `told_beside.rs`: a carry a worker this node made told it of,
//!   made to a worker beside it: the session on its quest the node
//!   gives the worker it went to, each minute, by the marks.
//! - `gave_beside.rs`: a hypha a sprout of this node's gave the
//!   worker beside it, kept and told as a carry that left for it.
//! - `sworn_beside.rs`: the same gift by the line a worker swore of
//!   its carry, told by the worker it went to, where the one that
//!   left is gone before this node heard it.
//! - `order_stands.rs`: an order that stands through its session's
//!   refusal: what the session is told, what the node holds of it
//!   while it carries the carry on, and how it is taken back.
//! - `settle_asked.rs`: a carry settled now, as the node of the
//!   machine its session runs on asks over its link, honoured by what
//!   this node itself keeps of the carry and sees of the session.
//! - `asks_left.rs`: a session that runs here asks the machine it
//!   was carried from, through this node, to let go the trees its
//!   carry left there.
//! - `asks_landed.rs`: the scratch a carry left on another machine,
//!   asked taken by this node at the minute's look once the
//!   session it brought here says its arrival was laid whole, with
//!   what the node keeps in memory of having asked.
//! - `settle_landed.rs`: that ask answered on the machine left: the
//!   scratch taken by `pi-carry`, run as a session's account runs,
//!   only for the machine this node's own record says the session
//!   left for.
//! - `lands/`: whether a carry would land, asked before its session
//!   quits: a session that runs here asks the machine its carry is
//!   bound for through this node, and this node answers the same
//!   ask of another machine's by what its own `pi-carry` says of
//!   the trees here.
//! - `lays_ahead.rs`: a pass ahead of a session that runs here,
//!   asked laid on the machine it will land on through this node,
//!   or its landing there dropped.
//! - `lay_ahead_asked.rs`: a pass ahead laid here, or a landing
//!   dropped, as the node of the machine its session runs on asks
//!   over its link, honoured by what this node itself sees of the
//!   asker and the session.
//! - `fixed_word.rs`: a fixed word of `pi-carry` run here for
//!   another machine's node, as a session's account and in its
//!   fence.
//! - `ahead_kept.rs`: the passes ahead this node laid here, kept in
//!   a book of its own until each one's session arrives or its
//!   landing is dropped.
//! - `ahead_unfollowed.rs`: a pass ahead no ask named for a day and
//!   no session arrived in, taken away once the next ask on this
//!   machine is answered.
//! - `ahead_weighed.rs`: the disk read before a pass ahead is laid,
//!   and the lay refused where one part more would take it past the
//!   line its keeper holds it under.
//! - `ahead_let_go.rs`: a hypha held here for a pass ahead alone,
//!   let go once the pass is dropped.
//! - `claim_ended.rs`: the end of a claim, once a carry of a parked
//!   session went through: its presence here let go, its unread
//!   steers sent on, and its hold ended by the program that settles
//!   the carry.

mod ahead_kept;
mod ahead_let_go;
mod ahead_unfollowed;
mod ahead_weighed;
mod arrival_said;
pub(super) mod asks_landed;
mod asks_left;
mod back;
// Built for its cases alone: a carry of a parked session is what
// asks it, and nothing in the node carries one.
#[cfg(test)]
mod claim_ended;
pub(super) mod counted;
mod dated_before;
mod failed;
mod fixed_word;
mod gave_beside;
pub(super) mod judged;
mod kept;
mod lands;
mod lay_ahead_asked;
mod lays_ahead;
mod looked_at;
mod moved;
mod on;
pub(super) mod order_stands;
mod ordered;
mod owed_home;
mod own_failed;
pub(super) mod paced;
mod settle_asked;
mod settle_landed;
mod shared_from;
mod stopped;
mod sworn_beside;
mod timed;
pub(super) mod together;
mod told;
mod told_beside;
mod unended;
mod whys;

/// What the node's one answer says of the asks answered elsewhere.
pub(super) const ANSWERED_BY: &str = "an asked carry is answered by `carry_asked`, an ask to \
    settle by `settle_for_asker`, one to lay a pass ahead by `lay_ahead_for_asker`, one \
    whether a carry would land by `lands_for_asker`";

/// Whether `asked` is what a process here asks of another machine
/// for a session that runs here, each answered by
/// [`super::Shared::left_asked`].
pub(super) fn is_asked_afar(asked: &crate::wire::Request) -> bool {
    use crate::wire::Request;
    matches!(
        asked,
        Request::Settle(_) | Request::LayAhead(_) | Request::Lands(_)
    )
}

pub(super) use own_failed::OwnFailed;
