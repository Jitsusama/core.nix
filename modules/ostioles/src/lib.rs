//! The ostioles daemon's own logic, apart from its socket so its tests
//! reach it: what its unit hands it ([`handed`]), what a client asks
//! ([`interface`]), the folder the windows'
//! sockets are in, heard as one is made or goes ([`folder`]), each
//! window's own socket followed ([`follows`]) and tried again where its
//! watch ended ([`tries`]), reached as a window's only where its own
//! process listens on it ([`socket`]), the records
//! held of them and their order ([`held`]), a show of a cell passed to
//! the window that takes it ([`show`]), who asked it, since a show is
//! the person's own press ([`caller`]), and what it tells the journal,
//! each kind of line paced ([`journal`]), a show's line among them
//! ([`told`]).
//!
//! The folder's watch and each following hand what they hear to the
//! daemon's one loop (main.rs) as a [`Heard`], which is all that moves
//! what is served. No more than [`UNTAKEN`] wait on the loop at once:
//! whoever hands it another waits until it has taken one, so a window
//! is read no faster than what it says is served.

use serde_json::Value;

/// Who asked a show, read as an ostiole window reads it of one asked at
/// its own socket (../who-asked).
pub use who_asked as caller;

pub mod folder;
pub mod follows;
pub mod handed;
pub mod held;
pub mod interface;
pub mod journal;
pub mod show;
pub mod socket;
pub mod told;
pub mod tries;

/// The most windows followed at once, which is far past how many he
/// opens: each is a thread and a connection, and the names in the
/// windows' folder are any program's of his account to lay.
pub const MOST: usize = 256;

/// The most the loop is yet to take at once. A window says a record as
/// often as it likes, and what it said that the loop hasn't taken is
/// kept until it has: with no bound a window that says them faster than
/// they're served would grow the daemon without end.
pub const UNTAKEN: usize = 64;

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
    /// A window's watch ended or couldn't be opened, in this following,
    /// and what the window said of itself is held no longer.
    Ended { process: u32, turn: u64 },
    /// A window's watch that had answered was hung up on, in this
    /// following, as a window that runs hangs up on a watch that reads
    /// too slowly: what it said stays held while the watch is opened
    /// again, which says whether it runs.
    Dropped { process: u32, turn: u64 },
    /// This following of a window ended, so its thread and its place
    /// among those followed at once are free: its socket went, it was
    /// given up, or its socket is another process's.
    Left { process: u32, turn: u64 },
}
