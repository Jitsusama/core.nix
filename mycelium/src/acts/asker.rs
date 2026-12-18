//! Who asks an act, told to its program where its machine says so
//! (`asker`): the address of the session that asks, handed as the
//! program's one last word, and what refuses an ask no session's
//! address was proved for and a row that takes a word too.
//!
//! A session is to act on the desktop the person sits at, and the
//! first such act is of the asking session itself: its own window
//! brought to the front. An act took nothing of its asker's and was
//! told nothing of it, so the only way to say which session was a
//! word the asker sent, and that word names any session. The key
//! is outside `takes` for that reason: `takes` says what an act
//! takes of its asker, and this is what its node tells it. No word
//! of the asker's reaches the program, since a row that says this
//! takes none, so a session names no other in its own place.
//!
//! The address is a node's word. Asked at the node's own socket, it
//! is the one this node holds of the session the kernel and pi's
//! records prove of the asking process. Where a link carried the
//! ask it is the asking machine's node's word, as the record of runs
//! and the hyphae a row names go by it, held here to an address's
//! shape ([`crate::forage::is_address`]) so what is handed as one
//! word is letters and digits and nothing a program reads as a
//! flag. It says whose thing the program acts on and never whether
//! the act is let: who may ask a row is judged as it was.
//!
//! One word and never one fewer: the person, who is no session, an
//! agent no session was proved for and a session known by no
//! address are each refused, since a program run with no word would
//! read that as another ask.

use super::{Act, TELLS};

/// What refuses every ask for the act `name` on `machine`, whose
/// `row` says it is told its asker and takes a word of that asker
/// too, an https address or a path, and nothing where it says one
/// of them alone: its program is handed one word, and which the
/// node is not to choose. What mends it names the key the row
/// holds, `https` or `path`.
pub(super) fn unread(row: &Act, machine: &str, name: &str) -> Option<String> {
    let takes = row.takes.as_ref().filter(|_| row.asker)?;
    let word = match (&takes.https, &takes.path) {
        (Some(_), _) => "https",
        (None, Some(_)) => "path",
        (None, None) => return None,
    };
    Some(format!(
        "{machine}'s act {name} says it is told its asker and takes a word of that \
         asker too, and an act is handed one word, so it is run for no ask. What \
         mends it is its declaration leaving out \"asker\" or the \"{word}\" of its \
         \"takes\", in {machine}'s configuration, which is for whoever keeps \
         {machine} to bring about. No ask runs {name} there until then: {TELLS}"
    ))
}

/// The one word the act `name` on `machine` is told of who asks it:
/// `proved`, the address a node proved of the asking session, where
/// it is one in an address's shape.
///
/// # Errors
///
/// Where none was proved, or what was carried as one is no address,
/// ending with the ask that works.
pub fn told(machine: &str, name: &str, proved: Option<&str>) -> Result<String, String> {
    (proved.filter(|said| crate::forage::is_address(said)))
        .map(str::to_owned)
        .ok_or_else(|| {
            format!(
                "{machine}'s act {name} is told the address of the session that asks it, \
                 and its node proved no session's address for this ask, so nothing is \
                 run: ask it from a session that goes by an address, as `mycelium act \
                 {name} --on {machine}`"
            )
        })
}
