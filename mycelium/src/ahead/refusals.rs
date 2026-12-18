//! The words a pass ahead is failed in, where they are these hands'
//! own. Each names a machine first and ends on a way, and each stays
//! under [`MOST`] characters whatever fills it: a name longer than
//! its bound is said by its two ends, and so are another program's
//! words, which keeps what they open with and the cause they end on.
//! What a node refuses is said in the node's own words and is none
//! of these.

use super::Asked;
use crate::bulk::refusals::short;

/// A refusal is shorter than this many characters.
pub const MOST: usize = crate::bulk::refusals::MOST;

/// The most of a machine's name a refusal says.
const MACHINE: usize = 36;

/// The most of a session's id a refusal says.
const SESSION: usize = 40;

/// The way every refusal here ends on: a pass asked again packs what
/// changed since the last that stood, and a carry ordered with no
/// pass brings the scratch whole.
const WAY: &str = "ask it again, or carry it whole";

/// Why no pass stands where the harness packed one that holds
/// nothing of the scratch: it names the session's trees alone.
pub const BARE: &str = "its pass names its trees and holds nothing of its scratch";

/// `said`, another program's words, with no control character as
/// itself, by its two ends where it is longer than `most` characters.
fn quoted(said: &str, most: usize) -> String {
    short(&crate::declared::controls_escaped(said.trim()), most)
}

/// What `here` says where its session's harness packed no pass
/// though one was due, for `why`, the harness's words.
#[must_use]
pub fn unpacked(here: &str, of: &Asked, why: &str) -> String {
    let (here, session) = (short(here, MACHINE), short(&of.session, SESSION));
    let why = quoted(why, 100);
    format!("{here} packed no pass ahead of {session}: {why}; {WAY}")
}

/// What is said where the landing laid no pass `pass`, for `why`,
/// the landing's words.
#[must_use]
pub fn unlaid(of: &Asked, pass: u64, why: &str) -> String {
    let (to, session) = (short(&of.to, MACHINE), short(&of.session, SESSION));
    let why = quoted(why, 90);
    format!("{to} laid no pass {pass} of {session}: {why}; {WAY}")
}

/// What is said where the landing says another pass stands there
/// than the one `here` sent it: `(sent, stands)`.
#[must_use]
pub fn another_laid(here: &str, of: &Asked, (sent, stands): (u64, u64)) -> String {
    let (here, to) = (short(here, MACHINE), short(&of.to, MACHINE));
    let session = short(&of.session, SESSION);
    format!(
        "{to} says pass {stands} of {session} stands there, not pass {sent}, which {here} \
         sent; {WAY}"
    )
}

/// What is said where the landing never came to say it holds the
/// file that names pass `pass`, which `here` bound to it.
#[must_use]
pub fn never_held(here: &str, of: &Asked, pass: u64) -> String {
    let (here, to) = (short(here, MACHINE), short(&of.to, MACHINE));
    let session = short(&of.session, SESSION);
    format!(
        "{to} never said it holds the file naming pass {pass} of {session}, which {here} \
         bound to it; {WAY}"
    )
}

/// What is said where the parts the landing holds of pass `pass`
/// aren't those the ahead file on `here` names now, by their names,
/// bytes or sums: the same whatever is unlike.
#[must_use]
pub fn another_pass(here: &str, of: &Asked, pass: u64) -> String {
    let (here, to) = (short(here, MACHINE), short(&of.to, MACHINE));
    let session = short(&of.session, SESSION);
    format!(
        "{to} holds parts of pass {pass} of {session} other than {here}'s ahead file names \
         now; {WAY}"
    )
}

/// What `here` says where the parts of pass `pass` stood still for
/// as long as a pass waits on them, or whoever asked it stopped.
#[must_use]
pub fn stood_still(here: &str, of: &Asked, pass: u64) -> String {
    let (here, to) = (short(here, MACHINE), short(&of.to, MACHINE));
    let session = short(&of.session, SESSION);
    format!("{here}'s parts of pass {pass} of {session} stood still on their way to {to}; {WAY}")
}

/// What `here` says where its session's harness kept no pass `pass`
/// as landed though the landing laid it, for `why`, the harness's
/// words.
#[must_use]
pub fn unkept(here: &str, of: &Asked, pass: u64, why: &str) -> String {
    let (here, session) = (short(here, MACHINE), short(&of.session, SESSION));
    let why = quoted(why, 70);
    format!("{here}'s harness kept no pass {pass} of {session} as landed: {why}; {WAY}")
}
