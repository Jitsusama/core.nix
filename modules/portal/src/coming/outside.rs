//! What a portal that still waits for its cell does with what a
//! caller asks of it from outside. A show is answered by [`Wait`]
//! on the thread that heard it, and one told to the wait's own
//! thread all the same is let go there.

use super::{Said, Wait};
use crate::door::Outside;

impl Wait {
    /// Does with a show what [`Wait::hears`] does, and hands on
    /// anything else a caller asked from outside: the wait's own
    /// thread's while the wait lasts, and its window's after.
    #[must_use]
    pub fn takes(&self, asked: Outside) -> Option<Outside> {
        match asked {
            Outside::Show(show) => self.hears(show).map(Outside::Show),
            line @ Outside::Say(_) => Some(line),
        }
    }
}

/// Does what a caller `asked` from outside of the wait's own
/// thread, which says what it waits on through `says` and `tells`
/// what came of what it did. Every ask is let go, its answer
/// dropped unsaid: a show is none of this thread's, and the wait
/// says no line yet.
pub(super) fn heard(asked: Outside, _says: &mut impl FnMut(&str), _tells: &impl Fn(Said)) {
    drop(asked);
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::{self, TryRecvError};
    use std::time::Instant;

    use daemon_serve::watch::Held;
    use serde_json::json;

    use super::super::tests::{cell, untold};
    use super::super::{Wait, held};
    use crate::door::{Asked, Came, Outside, Refusal};
    use crate::node::Heard;
    use crate::window::Told;

    /// A show asked of it from outside, with where its answer is
    /// waited for.
    fn show(address: &str) -> (Asked, mpsc::Receiver<Result<Came, Refusal>>) {
        let (answer, answered) = mpsc::channel();
        let asked = Asked {
            address: address.to_owned(),
            by: Some(7),
            at: Instant::now(),
            answer,
        };
        (asked, answered)
    }

    /// What a caller whose show was let go finds where its answer
    /// was to come: nothing, and nobody left to say anything.
    const LET_GO: Result<Result<Came, Refusal>, TryRecvError> = Err(TryRecvError::Disconnected);

    /// A show asked of it while it waits is answered where it is
    /// heard, before anything else is: one of the very cell it
    /// waits for is told that cell is opening here, whether or not
    /// it ever comes and whatever the case of its letters, and any
    /// other is let go, so its caller asks elsewhere at once.
    #[test]
    fn a_show_asked_while_it_waits_is_answered_where_it_is_heard_and_none_is_kept() {
        let wait = Wait::begun(true, Some("gate01"));
        let (asked, answered) = show("GATE01");
        assert!(wait.hears(asked).is_none(), "its own cell was kept");
        let said = answered.try_recv();
        assert_eq!(said, Ok(Ok(Came::Opening)), "a show of the cell waited for");
        let (asked, answered) = show("MIRROR");
        assert!(wait.hears(asked).is_none(), "another cell was kept");
        assert_eq!(answered.try_recv(), LET_GO, "a show of another cell");
    }

    /// One that waits for whichever session comes names no cell to
    /// say is opening, and one started on a cell's name can't tell
    /// which address that will be: each lets every show go.
    #[test]
    fn a_wait_that_names_no_address_lets_every_show_go() {
        for named in [None, Some("gate")] {
            let wait = Wait::begun(true, named);
            let (asked, answered) = show("GATE01");
            assert!(wait.hears(asked).is_none(), "{named:?}: it was kept");
            assert_eq!(answered.try_recv(), LET_GO, "a wait for {named:?}");
        }
    }

    /// A show heard once the wait is over, or by a portal that
    /// never waited, is handed back unanswered: its window's.
    #[test]
    fn a_show_asked_once_the_wait_is_over_is_its_windows_to_answer() {
        let waited = Wait::begun(true, Some("GATE01"));
        waited.over();
        for wait in [waited, Wait::begun(false, Some("GATE01"))] {
            let (asked, answered) = show("GATE01");
            let handed = wait.hears(asked);
            let address = handed.as_ref().map(|asked| asked.address.as_str());
            assert_eq!(address, Some("GATE01"), "it wasn't handed on");
            let unsaid = Err(TryRecvError::Empty);
            assert_eq!(answered.try_recv(), unsaid, "the wait answered it");
        }
    }

    /// The wait's own thread hears no show: one told to it all the
    /// same is let go, and the wait goes on to its cell.
    #[test]
    fn a_show_told_to_the_waits_own_thread_is_let_go_and_the_wait_goes_on() {
        let (tell, told) = mpsc::channel();
        let (asked, answered) = show("GATE01");
        let gate = cell("GATE01", "π - Gate on a Room - core.nix");
        let came = Told::Node(Heard::Answer(json!({"changed": [gate]})));
        for heard in [Told::Outside(Outside::Show(asked)), came] {
            tell.send(heard).expect("it's heard");
        }
        let nothing = || Ok(Held::default());
        let named = (true, Some("GATE01"));
        let ended = held(named, nothing, &told, |_: &str| {}, || {}, untold(), |_| {});
        assert!(ended.is_ok(), "its cell came and the wait went on");
        assert_eq!(answered.try_recv(), LET_GO, "what its caller was told");
    }

    /// A show among what is asked from outside is the wait's to
    /// answer while it lasts, as where it is heard as a show alone.
    #[test]
    fn a_show_taken_while_the_wait_lasts_is_answered_and_not_handed_on() {
        let wait = Wait::begun(true, Some("GATE01"));
        let (asked, answered) = show("MIRROR");
        let handed = wait.takes(Outside::Show(asked));
        assert!(handed.is_none(), "a show of another cell was handed on");
        assert_eq!(answered.try_recv(), LET_GO, "what its caller was told");
    }
}
