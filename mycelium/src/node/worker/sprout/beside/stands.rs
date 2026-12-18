//! Whether a machine stands beside this one as a worker a run here
//! may name, read alone: what waits on such a machine's link, or
//! keeps its run from every other machine, asks it with nothing
//! counted and nothing refused.

use super::super::super::super::Shared;
use super::{Asks, Known};
use crate::store::Store;

/// Whether `named` is a worker beside this one that a run here may
/// name ([`Known::lacks`]), whether or not a link here reaches it
/// now. One this node can't tell is none.
pub(in crate::node::worker) fn is_beside<S: Store>(shared: &Shared<S>, named: &str) -> bool {
    let known = Known::of(shared, Asks::Run);
    known.is_ok_and(|known| known.lacks(shared, named).is_none())
}
