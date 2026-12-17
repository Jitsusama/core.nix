//! What a holder tells the program it starts of who began the start.
//!
//! A pi resuming a session found among another folder's records asks
//! whether to fork it into the folder it stands in, and one whose
//! folder is gone asks whether to go on where it stands. Asked of a
//! terminal nobody is at, either waits on nobody: a pi that waited so
//! on a worker machine held its session for half an hour (16 December
//! 2026). So a start nobody is sure to watch is told, in the word pi
//! reads ([`UNATTENDED_SAID`]), and a pi built to read it asks
//! neither: it opens the session where it was made, or ends with a
//! code and a line of its own where that folder can't be entered.
//!
//! A holder can't see who is at a window, so it goes by what began
//! the start ([`said`]). A key typed in a joined window is a person
//! there, and a word sent to a parked program needs nobody there. A
//! start neither woke, the hold's first and one its program asked for
//! by quitting, is as its hold began: the node began it, running it
//! through the person's login shell, or a terminal did. Only a
//! command that resumes a session is ever told, since pi asks of no
//! other, and a shell or a wrapper told so would hand the word to
//! all it starts: only a pi built to read it takes it out of its
//! environment.
//!
//! What this leaves wrong. A start a person's launcher asked of the
//! node is told, though the person joins it at once: there a pi that
//! would have asked goes on as its session was made, or ends saying
//! why. A program quitting to start again in a hold a terminal began
//! is not told, though the terminal may have left since. And a pi
//! from before the word, or a wrapper that resumes a session, keeps
//! the word for whatever it starts.

use std::ffi::OsString;

use super::Woke;

/// The variable a held program is told in that nobody is sure to
/// watch its start: `1`, and nothing at all where somebody is or the
/// start resumes no session, whatever the person's environment or
/// the holder's own holds under the name. It is pi's own name for it,
/// read by a pi built with core.nix's patch of its start. It is not
/// the `unattended` a start is asked with, which says whether anybody
/// attends the session, and is said whatever that says.
pub(super) const UNATTENDED_SAID: &str = "PI_STARTS_UNATTENDED";

/// What a start says of who began it, as [`super::agents`] says of
/// agents: the variable with its value where the start `resumes` a
/// session and nobody is sure to watch it, and none, to take it
/// away, otherwise. Nobody is sure to where a word `woke` it, or
/// where nothing woke it and the node began its hold (`by_the_node`);
/// somebody is where a key woke it.
pub(super) fn said(
    by_the_node: bool,
    woke: Option<Woke>,
    resumes: bool,
) -> (&'static str, Option<OsString>) {
    let unwatched = match woke {
        Some(Woke::Key) => false,
        Some(Woke::Word) => true,
        None => by_the_node,
    };
    let told = resumes && unwatched;
    (UNATTENDED_SAID, told.then(|| OsString::from("1")))
}
