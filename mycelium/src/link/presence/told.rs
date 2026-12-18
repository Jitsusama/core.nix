//! What is told of this machine's sessions, a file for each part of
//! it, as the folder's note lists them.

#[cfg(test)]
pub(in crate::link) mod built;
pub(in crate::link) mod going;
pub(in crate::link) mod held_once;
pub(in crate::link) mod interest;
pub(in crate::link) mod left_out;
pub(in crate::link) mod made_once;
pub(in crate::link) mod moved_alone;
pub(in crate::link) mod parks;
pub(in crate::link) mod patch;
pub(in crate::link) mod returns;
pub(in crate::link) mod shown;
pub(in crate::link) mod started;
pub(in crate::link) mod started_on;
pub(in crate::link) mod stuck;
pub(in crate::link) mod watched;

// `left_out.rs` names these two through `super`, as it did where the
// link's own file stood above it.
use crate::link::{set_aside, stubs};
