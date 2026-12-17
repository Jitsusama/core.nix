//! The release line's first experiment: an ask for a secret, put up as a
//! file, drawn by the launcher as a row in Asks, and released on Joel's
//! yes into one fixed checker (daemon.rs says what it holds and what it
//! doesn't yet).
//!
//! - `ask`: an ask as its file says it, checked.
//! - `tree`: the tree an ask runs in, as git says it, asked safely.
//! - `forge`: what a forge says a repository's default branch holds.
//! - `row`: an ask as the launcher draws it, and the digest of it.
//! - `mask`: a command's output with the value masked.
//! - `words`: Asks' words, from the launcher's vocabulary.
//! - `reading`: how each ask ended, told to the journal as fields alone.
//! - `told`: the engine's own lines for the journal, each with its level.
//! - `aside`: standard error, for a line the journal didn't take, told
//!   only what it takes at once, by a door of its own that waits on
//!   nothing, with what went unsaid counted in the daemon's name,
//!   and why where it takes nothing without a wait.
//! - `shut`: why an ask's file couldn't be read, and whose doing that
//!   is taken as.
//! - `grant`: a yes that lasts a week, for one item, one command and
//!   one repository, held in the daemon alone.
//! - `releaser`: what a daemon decides of its own, and the value it
//!   reads, zeroed once let go.
//! - `seal`: a value sealed to the session that asked for it on
//!   another machine, where its command runs.
//! - `engine`: the folder watched, the asks held as rows, and the yes,
//!   whatever a daemon may release.
//! - `daemon`: the experiment's engine, served over its own socket.

pub mod aside;
pub mod ask;
pub mod daemon;
pub mod engine;
pub mod forge;
pub mod grant;
pub mod mask;
pub mod reading;
pub mod releaser;
pub mod row;
pub mod seal;
pub mod shut;
pub mod told;
pub mod tree;
pub mod words;
