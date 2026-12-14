//! The ostioles daemon's own logic, apart from its socket so its tests
//! reach it: what a client asks ([`interface`]), the folder the windows'
//! sockets are in, heard as one is made or goes ([`folder`]), each
//! window's own socket followed ([`follows`]), reached as a window's
//! only where its own process listens on it ([`socket`]), the records
//! held of them and their order ([`held`]), and what it tells the
//! journal, each kind of line paced ([`journal`]).
//!
//! The folder's watch and each following hand what they hear to the
//! daemon's one loop (main.rs) as a [`Heard`], which is all that moves
//! what is served.

use serde_json::Value;

pub mod folder;
pub mod follows;
pub mod held;
pub mod interface;
pub mod journal;
pub mod socket;

/// What the daemon's loop is told.
#[derive(Debug)]
pub enum Heard {
    /// The folder is watched from now, and these windows' sockets are in
    /// it: every one there is, so one followed that isn't among them went.
    Open(Vec<u32>),
    /// A window's socket was made, named for this process.
    Came(u32),
    /// A window's socket went.
    Went(u32),
    /// The folder can't be watched, and why; it is tried again.
    Unwatched(String),
    /// A window's watch answered, in this following of it.
    Said {
        process: u32,
        turn: u64,
        answer: Value,
    },
    /// A window's watch ended or couldn't be opened, in this following.
    Ended { process: u32, turn: u64 },
    /// This following of a window ended, so its thread and its place
    /// among those followed at once are free: its socket went, it was
    /// given up, or its socket is another process's.
    Left { process: u32, turn: u64 },
}
