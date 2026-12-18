//! Whether a carry would land, asked before its session quits: the
//! two ends of one ask.
//!
//! - `asks.rs`: a session that runs here asks the machine its
//!   carry is bound for, through this node, whether that carry would
//!   land there, before it quits.
//! - `asked.rs`: whether a carry would land here, as the node of
//!   the machine its session runs on asks over its link, answered
//!   by what this machine's `pi-carry` says of its own trees.

mod asked;
mod asks;
