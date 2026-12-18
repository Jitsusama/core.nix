//! Where a start is placed and begun: the methods of the node's
//! shared state that start a program on the machine placement
//! chooses, kept apart from `../mod.rs` for its length.
//!
//! - `chosen.rs`: a start begun where placement chooses as the realm
//!   stands, or on this machine alone, what is kept of one as it
//!   ended, and where each of some starts would be taken, starting
//!   and counting nothing.
//! - `stopped.rs`: a machine this node made that its provider stopped,
//!   started again for a start that only its being stopped keeps off.
//! - `there.rs`: a start begun on the machine placement chose, on the
//!   next where that one hasn't the folder it names, or here.
//! - `made.rs`: a machine made for a start no machine of the realm
//!   takes, and that start begun there once it links.
//! - `fed.rs`: the wait for a machine to be handed what a
//!   session there would lack, what a refusal says of it, and a start
//!   had wait beside the one a machine linked for.
//! - `lanes.rs`: a lane a worker this node dialled sprouts here,
//!   begun only while fewer than four go here for that worker.
//! - `asked_as.rs`: the work of a start as this node places it,
//!   beyond what the start asks itself.
//! - `word_alone.rs`: what a start that says nobody attends its
//!   session is told where only that word kept it from a machine.
//! - `screened.rs`: the screen a held start is placed through, by
//!   who asks it and the program it starts, and the Macs it keeps
//!   that start off.
//! - `begun.rs`: the start itself, by this machine's own starter or
//!   asked of another through the link reaching it.

mod asked_as;
mod begun;
mod chosen;
mod fed;
mod lanes;
mod made;
mod screened;
mod stopped;
mod there;
mod word_alone;

pub(super) use asked_as::{placed_as, rather_a_cutter};
