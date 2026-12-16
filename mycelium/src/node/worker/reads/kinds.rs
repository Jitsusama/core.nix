//! The kinds a read through the worker socket lists, each list by what
//! its hold reads it for, and which of them the log says a hold read. A
//! module of `../reads.rs`.

use super::super::super::{BUILDER, arrangements, bidding, cell, formed, hub, team, tie, woven};
use crate::{forage, receptor, unanswered};

/// The kinds a read of the cells lists, as `mycelium cells` asks them of
/// a node's own socket: no other kind is held here.
pub(super) const LISTED: [&str; 7] = [
    team::KIND,
    "session",
    "machine",
    receptor::KIND,
    BUILDER,
    formed::KIND,
    woven::KIND,
];

/// The kinds that hold words of the mesh, listed beside those, as
/// `mycelium unanswered` and `mycelium forage` ask them of a node's own
/// socket: who waits on whom and how each question opens, and what each
/// of this machine's cells works on, read from this machine's store. A
/// seat on a room has no other socket to ask (8 December 2026), and its
/// hold reads every session and quest of the room already.
pub(super) const WORDS: [&str; 2] = [unanswered::KIND, forage::KIND];

/// The kinds a need reads, listed beside those, as a session's harness
/// asks them of a node's own socket to find who works on a thing: the
/// realm's cells, the ties between them and the hubs of the subjects
/// they declare. A need asked from a room went nowhere without them (8
/// December 2026), and none holds what its hold doesn't read here
/// already: a cell is made of the teams, sessions, machines,
/// receptors, builders and networks listed above and of which
/// sessions are parked here, a hub of the subjects those sessions
/// declare, and a tie says who talked with whom, when, how and in
/// which groups, never the words, which the latest messages give it.
/// What a feeding leaves is left out of both ([`super::fed`]). Each is
/// what this node holds: the cells are the realm's and the hubs those
/// of the subjects a room is told, which is each session's but one on
/// a quest kept home, each ordered by how much its cells talked, one
/// living elsewhere as its machine says (`Shared::talk_said`), and
/// the ties are those the messages in this machine's store make, so
/// its own cells' ties are whole and a tie between two cells
/// elsewhere is seldom here.
pub(super) const NEEDS: [&str; 3] = [cell::KIND, tie::KIND, hub::KIND];

/// The kinds that hold the person's say on a post in their name, listed
/// beside those: what they bid of a change and what they arranged with
/// an author, as a review asks them of a node's own socket before it
/// posts. A fenced session on a room has no other socket to ask (16
/// December 2026), so its review was held for the person whatever they
/// bid. Each record is the person's own words and the node's, none a
/// stranger's, and nothing is bid or arranged through this socket.
pub(super) const SAID: [&str; 2] = [bidding::KIND, arrangements::KIND];

/// Whether a read through this socket lists `kind`.
pub(super) fn listed(kind: &str) -> bool {
    LISTED.contains(&kind) || logged(kind)
}

/// Whether the log says which hold read `kind`: each kind beyond those
/// a read of the cells lists.
pub(super) fn logged(kind: &str) -> bool {
    WORDS.contains(&kind) || NEEDS.contains(&kind) || SAID.contains(&kind)
}
