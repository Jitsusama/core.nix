//! The messages an end sends and those it holds back, a file for each
//! part of it, as the folder's note lists them.

mod catching_up;
pub(in crate::link) mod far_has;
pub(in crate::link) mod have;
pub(in crate::link) mod held_back;
mod owed;
pub(in crate::link) mod paths;
pub(in crate::link) mod read_back;
pub(in crate::link) mod theirs;
pub(in crate::link) mod whole;
