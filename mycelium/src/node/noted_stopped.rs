//! A way in whose line in the links file has a note that says its
//! machine is stopped ([`crate::link::discovery::Named::noted_stopped`]):
//! kept undialled from the node's start.
//!
//! Whoever writes a links file may keep a stopped machine's line in
//! it, under a note that says so. The note is its provider's word of
//! the machine now, so its way is dialled by no clock: not as the
//! node starts, and not some minutes on, as a way that said stopped
//! before the node stopped is ([`super::rested_before`]). A machine
//! started while its note still says stopped stays undialled until
//! its note says otherwise, a take names it or its start is said
//! at the node's socket ([`super::made_said`]).

use super::{Dial, Refusals, Store, Whose, rest_ended, stood_aside};
use crate::link::refused;

/// What the machine of a way noted stopped reads stopped by.
const NOTED: &str = "the note under its line in the links file says its machine is stopped";

/// Waits, where the note under the line of the way in `dial`, a
/// machine `whose` says a file names, says its machine is stopped,
/// until what names it names it afresh, as that note saying anything
/// else does, or a take or a start said names its machine
/// ([`stood_aside`]): the machine reads stopped meanwhile, by
/// [`NOTED`]. Whatever the way
/// dialled by `words` said earlier of its machine is forgotten as
/// the wait ends ([`rest_ended`]), so nothing waits on that word
/// after. A way noted otherwise, or not at all, waits for nothing.
pub(super) async fn waited(
    dial: &impl Dial,
    store: &impl Store,
    (refusals, words): (&Refusals, &[String]),
    whose: &Whose,
) {
    let Whose::Given(named) = whose else {
        return;
    };
    // Read ahead of the note, so a write between the two is waited
    // on no longer.
    let write = named.write();
    if !named.noted_stopped() {
        return;
    }
    let noted = refused::Rests::Stopped(NOTED.to_owned());
    stood_aside(dial, (store, &refusals.at_rest), whose, write, &noted).await;
    rest_ended(dial, refusals, words);
}
