//! The words a node lays on what a session is told as its carry is
//! ordered: its own to say, of the machine the session goes to,
//! whatever whoever asked the carry gave.

use crate::declared::Declared;
use crate::steer;

/// Lays on `body`, what a session is told as its carry is ordered,
/// the words that are this node's own to say whatever whoever asked
/// the carry gave: `by`, who ordered it, as `by` and as who it is
/// from, so it never reads as the person's; and what the machine it
/// goes to says the program laying its work down there takes
/// ([`steer::TAKES`]), only ever as `there`, that machine's own
/// record, declares it, which is kept off the link that is that
/// machine, and [`steer::TAKES_UNSAID`] where it declares none or
/// isn't known. The session's harness judges by that line whether
/// its tree is taken there, before anything leaves.
pub(in crate::node) fn ordered_as_judged(
    body: &mut serde_json::Map<String, serde_json::Value>,
    by: &str,
    there: Option<&Declared>,
) {
    body.insert("by".to_owned(), by.into());
    body.insert("from".to_owned(), by.into());
    let takes = there.and_then(|declared| declared.carry_takes.as_deref());
    let takes = takes.unwrap_or(steer::TAKES_UNSAID);
    body.insert(steer::TAKES.to_owned(), takes.into());
}
