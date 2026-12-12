//! What is told of this machine's sessions, a file for each part of
//! it, as the folder's note lists them.

#[cfg(test)]
pub(in crate::link) mod built;
pub(in crate::link) mod held_once;
pub(in crate::link) mod interest;
pub(in crate::link) mod left_out;
pub(in crate::link) mod patch;
pub(in crate::link) mod returns;
pub(in crate::link) mod started;

use crate::link::{set_aside, stubs};
