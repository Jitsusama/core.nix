//! The words a pass ahead is failed in, where they are these hands'
//! own. Each names a machine first and ends on a way, and each stays
//! under [`MOST`] characters whatever fills it: a name longer than
//! its bound is said by its two ends, and so are another program's
//! words, which keeps what they open with and the cause they end on.
//! What a node refuses is said in the node's own words and is none
//! of these.

use super::Asked;

/// A refusal is shorter than this many characters.
pub const MOST: usize = crate::bulk::refusals::MOST;

/// Why no pass stands where the harness packed one that holds
/// nothing of the scratch: it names the session's trees alone.
pub const NO_SCRATCH: &str = "its pass names its trees and holds nothing of its scratch";

/// What `here` says where its session's harness packed no pass
/// though one was due, for `why`, the harness's words.
#[must_use]
pub fn unpacked(_here: &str, _of: &Asked, _why: &str) -> String {
    String::new()
}

/// What is said where the landing laid no pass `pass`, for `why`,
/// the landing's words.
#[must_use]
pub fn unlaid(_of: &Asked, _pass: u64, _why: &str) -> String {
    String::new()
}

/// What is said where the landing says another pass stands there
/// than the one `here` sent it: `(sent, stands)`.
#[must_use]
pub fn another_laid(_here: &str, _of: &Asked, _passes: (u64, u64)) -> String {
    String::new()
}

/// What is said where the parts the landing holds of pass `pass`
/// aren't those the ahead file on `here` names now, by their names,
/// bytes or sums: the same whatever is unlike.
#[must_use]
pub fn another_pass(_here: &str, _of: &Asked, _pass: u64) -> String {
    String::new()
}

/// What `here` says where it holds no ahead file of the session
/// that names the parts of pass `pass`, though its harness said it
/// packed that pass.
#[must_use]
pub fn unnamed(_here: &str, _of: &Asked, _pass: u64) -> String {
    String::new()
}

/// What `here` says where a pass of the session is in hand as
/// another is asked: one is taken at a time, and nothing is asked
/// for the second.
#[must_use]
pub fn in_hand(_here: &str, _of: &Asked) -> String {
    String::new()
}

/// What `here` says where a pass ended at none of its ends: what
/// took it broke off, or its node answered a step with what is no
/// answer to it.
#[must_use]
pub fn broke_off(_here: &str, _of: &Asked) -> String {
    String::new()
}

/// What `here` says where the parts of pass `pass` stood still for
/// as long as a pass waits on them, or whoever asked it stopped.
#[must_use]
pub fn stood_still(_here: &str, _of: &Asked, _pass: u64) -> String {
    String::new()
}

/// What `here` says where its session's harness kept no pass `pass`
/// as landed though the landing laid it, for `why`, the harness's
/// words.
#[must_use]
pub fn unkept(_here: &str, _of: &Asked, _pass: u64, _why: &str) -> String {
    String::new()
}
