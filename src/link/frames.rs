//! The frames a link says and how each is read, written and taken in
//! its turn, as the folder's note lists them.

pub mod copies;
pub(in crate::link) mod kinds;
pub(in crate::link) mod queued;
pub(in crate::link) mod read_and_sent;
pub mod tally;
pub(in crate::link) mod turns;
pub(in crate::link) mod unread;
mod with_copies;
