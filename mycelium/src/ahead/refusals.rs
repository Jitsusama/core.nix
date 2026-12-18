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

/// The most of a session's id a refusal says where it names two
/// machines and a pass or two, which leave it less room.
const SESSION_OF_TWO: usize = 22;

/// The way every refusal here ends on: a pass asked again packs what
/// changed since the last that stood, and a carry ordered with no
/// pass brings the scratch whole.
const WAY: &str = "ask for it again, or carry the session with no pass";

/// Why no pass stands where the harness packed one that holds
/// nothing of the scratch: it names the session's trees alone.
pub const NO_SCRATCH: &str = "its pass names its trees and holds nothing of its scratch";

/// The refusal that opens with `opens`, says `said`, another
/// program's words, and ends on the way: `said` with no control
/// character as itself, and by its two ends where the refusal
/// would else reach [`MOST`] characters, so short names leave it
/// whole and the longest leave it the least room.
fn with_why(opens: &str, said: &str) -> String {
    let ends = format!("; {WAY}");
    let taken = opens.chars().count() + ends.chars().count();
    let left = (MOST - 1).saturating_sub(taken);
    let said = short(&crate::declared::controls_escaped(said.trim()), left);
    format!("{opens}{said}{ends}")
}

/// What `here` says where its session's harness packed no pass
/// though one was due, for `why`, the harness's words.
#[must_use]
pub fn unpacked(here: &str, of: &Asked, why: &str) -> String {
    let (here, session) = (short(here, MACHINE), short(&of.session, SESSION));
    with_why(&format!("{here} packed no pass ahead of {session}: "), why)
}

/// What `here` says where it bound no pass of the session to its
/// landing, which held the hypha for one: the mark that binds the
/// session's ahead file there wasn't written, for `why`, the words
/// it was refused in.
#[must_use]
pub fn unbound(here: &str, of: &Asked, why: &str) -> String {
    let (here, to) = (short(here, MACHINE), short(&of.to, MACHINE));
    let session = short(&of.session, SESSION);
    let opens = format!("{here} bound no pass ahead of {session} to {to}: ");
    with_why(&opens, why)
}

/// Whether `refused`, what a landing gave a part up for, says only
/// that it holds no ahead file naming the part: a bind is answered
/// as its mark is written, and the file crosses the two machines'
/// link after it, so a part may reach the landing first. Read by
/// the way that refusal ends on, which says to send again once the
/// file has crossed, whatever machines and file it names.
#[must_use]
pub fn uncrossed(refused: &str) -> bool {
    let said = crate::bulk::refusals::no_ahead_file("", "", "");
    (said.rsplit_once("; ")).is_some_and(|(_, way)| refused.ends_with(&format!("; {way}")))
}

/// What is said where the landing laid no pass `pass`, for `why`,
/// the landing's words.
#[must_use]
pub fn unlaid(of: &Asked, pass: u64, why: &str) -> String {
    let (to, session) = (short(&of.to, MACHINE), short(&of.session, SESSION));
    with_why(&format!("{to} laid no pass {pass} of {session}: "), why)
}

/// What is said where the landing says another pass stands there
/// than the one `here` sent it: `(sent, stands)`.
#[must_use]
pub fn another_laid(here: &str, of: &Asked, (sent, stands): (u64, u64)) -> String {
    let (here, to) = (short(here, MACHINE), short(&of.to, MACHINE));
    let session = short(&of.session, SESSION_OF_TWO);
    format!(
        "{to} says pass {stands} of {session} stands there, not pass {sent}, which {here} \
         sent; {WAY}"
    )
}

/// What is said where the parts the landing holds of pass `pass`
/// aren't those the ahead file on `here` names now, by their names,
/// bytes or sums: the same whatever is unlike.
#[must_use]
pub fn another_pass(here: &str, of: &Asked, pass: u64) -> String {
    let (here, to) = (short(here, MACHINE), short(&of.to, MACHINE));
    let session = short(&of.session, SESSION_OF_TWO);
    format!(
        "{to} holds parts of pass {pass} of {session} other than those {here}'s ahead file \
         names; {WAY}"
    )
}

/// What `here` says where it holds no ahead file of the session
/// that names the parts of pass `pass`, though its harness said it
/// packed that pass.
#[must_use]
pub fn unnamed(here: &str, of: &Asked, pass: u64) -> String {
    let (here, session) = (short(here, MACHINE), short(&of.session, SESSION));
    format!("{here} holds no ahead file of {session} that stands at pass {pass}; {WAY}")
}

/// What `here` says where a pass of the session is in hand as
/// another is asked: one is taken at a time, and nothing is asked
/// for the second.
#[must_use]
pub fn in_hand(here: &str, of: &Asked) -> String {
    let (here, session) = (short(here, MACHINE), short(&of.session, SESSION));
    format!("{here} has a pass of {session} in hand already and takes one at a time; {WAY}")
}

/// What `here` says where a pass ended at none of its ends: what
/// took it broke off, or its node answered a step with what is no
/// answer to it.
#[must_use]
pub fn broke_off(here: &str, of: &Asked) -> String {
    let (here, session) = (short(here, MACHINE), short(&of.session, SESSION));
    format!("{here} broke off a pass ahead of {session} before its end; {WAY}")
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
    let opens = format!("{here}'s harness kept no pass {pass} of {session} as landed: ");
    with_why(&opens, why)
}
