//! What a holder tells the program it starts of who began the start.
//!
//! A start the node began runs through the node's login shell, and no
//! terminal of the person's began it: nobody is sure to be joined as
//! the program starts, so a question it asks then may wait on nobody.
//! A pi resuming a session found among another folder's records asks
//! whether to fork it into the folder it stands in, and one whose
//! folder is gone asks whether to go on where it stands; a pi that
//! waited so on a worker machine held its session for half an hour
//! (16 December 2026). So such a start is told, in the word pi reads
//! ([`UNATTENDED_SAID`]), and a pi built to read it asks neither: it
//! opens the session where it was made, or ends with a code and a
//! line of its own where that folder can't be entered. A program that
//! reads no such word starts as it did.
//!
//! Two starts this can't tell apart from what a holder holds, since a
//! holder knows who began a hold and nothing, as a program starts, of
//! who is joined to it. A hold a terminal began that parks and is
//! woken starts again with nobody sure to be there, and is not told.
//! A start a person's launcher asked of the node is told, though the
//! person joins it at once: there a pi that would have asked goes on
//! as its session was made, or ends saying why, in place of asking.

use std::ffi::OsString;

/// The variable a held program is told in that no terminal of the
/// person's began its start: `1`, and nothing at all where one did,
/// whatever the person's environment holds under the name. It is pi's
/// own name for it, read by a pi built with core.nix's patch of its
/// start, which takes it out of its environment once read, so nothing
/// pi starts is told so in its turn.
pub(super) const UNATTENDED_SAID: &str = "PI_STARTS_UNATTENDED";

/// What a start says of who began it, as [`super::agents`] says of
/// agents: the variable with its value where the node began it
/// (`by_the_node`, a start that runs through the node's login shell),
/// and none, to take it away, where a terminal did.
pub(super) fn said(by_the_node: bool) -> (&'static str, Option<OsString>) {
    (UNATTENDED_SAID, by_the_node.then(|| OsString::from("1")))
}
