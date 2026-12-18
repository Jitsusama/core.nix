//! Shared files: a quest's record and scratch, the same on every machine
//! that shares the quest, so a session on any of them carries it on.
//!
//! What crosses is a quest's record and the folders of its scratch named
//! for sharing ([`tree`]), with each git clone in them carried as its
//! remote, for the other end to clone ([`clones`]).
//! Each file is kept by content, with a [`version::Version`] saying which
//! machines' changes it has seen. A newer version replaces a file whole;
//! two written apart are both kept and said to be ([`settle`]), except where a file's
//! own shape lets the two be merged, as a quest's journey's ([`journey`]),
//! its harness log's ([`log`]) and, where only its sessions and trees
//! differ, its README's ([`readme`]) do.

pub mod aside;
pub mod asked_back;
pub mod clones;
pub mod crossing;
pub mod disk;
pub mod ended;
pub mod exchange;
pub mod forget;
pub mod journey;
pub mod landed;
pub mod ledger;
mod lock;
pub mod log;
mod moved;
pub mod pieces;
mod plain;
pub mod reached;
pub mod readme;
mod remade;
pub mod renamed;
pub mod settle;
pub mod shed;
pub mod tree;
pub mod version;
pub mod watch;
