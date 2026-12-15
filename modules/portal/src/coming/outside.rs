//! What a portal that still waits for its cell does with what a
//! caller asks of it from outside. A show is answered by [`Wait`]
//! on the thread that heard it, and one told to the wait's own
//! thread all the same is let go there.
//!
//! A line is the wait's own thread's to say. His press may have
//! raised this ostiole for a cell that never comes, and the line
//! his launcher asks for says why: with no row to say it on, the
//! wait says it where it says what it waits on, after the mark a
//! row says before one, and goes on waiting. No window is there to
//! journal it as a note, so what it tells holds what it said.

use std::sync::mpsc::Receiver;

use super::{Said, Wait};
use crate::door::{Code, MARK, Outside, PATIENCE, Refusal, TOO_LATE};
use crate::window::Told;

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
/// what came of what it did. A line is said through `says` and
/// its caller told so; one heard only once its caller was told
/// nothing answered is said nowhere and refused as a window
/// refuses it. A show is none of this thread's and is let go, its
/// answer dropped unsaid.
pub(super) fn heard(asked: Outside, says: &mut impl FnMut(&str), tells: &impl Fn(Said)) {
    let Outside::Say(line) = asked else {
        return;
    };
    let late = line.at.elapsed() > PATIENCE;
    let said = (!late).then(|| format!("{MARK} \u{b7} {}", line.words));
    let came = match &said {
        Some(said) => {
            says(said);
            Ok(())
        }
        None => Err(Refusal {
            code: Code::TooLate,
            words: TOO_LATE.to_owned(),
        }),
    };
    // A caller that has given up is told nothing.
    let _ = line.answer.send(came);
    tells(Said::Line { by: line.by, said });
}

/// Does what callers asked from outside so far, while the wait
/// has no watch to hear: its node isn't answering, so nothing
/// else is told to its thread yet, and anything else is let go.
pub(super) fn so_far(told: &Receiver<Told>, says: &mut impl FnMut(&str), tells: &impl Fn(Said)) {
    while let Ok(heard) = told.try_recv() {
        if let Told::Outside(asked) = heard {
            self::heard(asked, says, tells);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::sync::mpsc::{self, TryRecvError};
    use std::time::{Duration, Instant};

    use daemon_serve::watch::Held;
    use serde_json::json;
    use terminal_kit::{Exit, Failure};

    use super::super::tests::{cell, untold};
    use super::super::{Said, Wait, held};
    use crate::door::{Asked, Came, Code, Line, Outside, PATIENCE, Refusal, TOO_LATE};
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

    /// A line a caller asks of it from outside, with where its
    /// answer is waited for, asked at the moment `at`.
    fn line(words: &str, at: Instant) -> (Outside, mpsc::Receiver<Result<(), Refusal>>) {
        let (answer, answered) = mpsc::channel();
        let line = Line {
            words: words.to_owned(),
            by: Some(7),
            at,
            answer,
        };
        (Outside::Say(line), answered)
    }

    /// What a wait for the gate said and told once it was told
    /// each of `asked` from outside and then that its cell came.
    fn waited_through(asked: Vec<Outside>) -> (Vec<String>, Vec<Said>) {
        let (tell, told) = mpsc::channel();
        let gate = cell("GATE01", "π - Gate on a Room - core.nix");
        let came = Told::Node(Heard::Answer(json!({"changed": [gate]})));
        let asked = asked.into_iter().map(Told::Outside);
        for heard in asked.chain([came]) {
            tell.send(heard).expect("it's heard");
        }
        let said = RefCell::new(Vec::new());
        let says = |words: &str| said.borrow_mut().push(words.to_owned());
        let telling = RefCell::new(Vec::new());
        let tells = |did: Said| telling.borrow_mut().push(did);
        let nothing = || Ok(Held::default());
        let named = (true, Some("GATE01"));
        let ended = held(named, nothing, &told, says, || {}, untold(), tells);
        assert!(ended.is_ok(), "its cell came and the wait went on");
        (said.into_inner(), telling.into_inner())
    }

    /// What a wait for the gate says it waits on.
    const WAITS: &str = "no cell answers to GATE01 yet: waiting for it · Ctrl+C leaves";

    /// The press a line was made for raised an ostiole that waits
    /// for a cell that never comes: it has no row, so it says the
    /// line where it says what it waits on, after the mark a row
    /// says before one, and goes on waiting.
    #[test]
    fn a_line_asked_of_a_wait_is_said_where_it_says_what_it_waits_on() {
        let (asked, answered) = line("the session you reopened ended at once", Instant::now());
        let (said, told) = waited_through(vec![asked]);
        let marked = "said from outside · the session you reopened ended at once";
        assert_eq!(said, [WAITS, marked], "what the wait said");
        assert_eq!(answered.try_recv(), Ok(Ok(())), "what its caller was told");
        let line = Said::Line {
            by: Some(7),
            said: Some(marked.to_owned()),
        };
        assert_eq!(told, [line], "what it told of the line");
    }

    /// One heard only once its caller was told nothing answered is
    /// said nowhere, and told as unsaid.
    #[test]
    fn a_line_a_wait_hears_too_late_is_said_nowhere_and_its_caller_is_told_so() {
        let long = PATIENCE + Duration::from_secs(1);
        // A machine up less long than that has no instant so far back.
        let Some(since) = Instant::now().checked_sub(long) else {
            return;
        };
        let (asked, answered) = line("a line heard late", since);
        let (said, told) = waited_through(vec![asked]);
        assert_eq!(said, [WAITS], "what the wait said");
        let code = Code::TooLate;
        let words = TOO_LATE.to_owned();
        let late = Ok(Err(Refusal { code, words }));
        assert_eq!(answered.try_recv(), late, "what its caller was told");
        let unsaid = Said::Line {
            by: Some(7),
            said: None,
        };
        assert_eq!(told, [unsaid], "what it told of the line");
    }

    /// A node that isn't answering is no reason to keep a caller
    /// waiting: each line is said while the node is asked again,
    /// those asked before a pause and one asked in it.
    #[test]
    fn a_line_asked_while_its_node_is_silent_is_said_before_the_node_answers() {
        let (tell, told) = mpsc::channel();
        let now = Instant::now();
        let (asked, answered) = line("the session you reopened ended at once", now);
        let (next, then) = line("and so did the next", now);
        let (later, after) = line("one asked in the pause", now);
        for asked in [asked, next] {
            tell.send(Told::Outside(asked)).expect("it's heard");
        }
        let said = RefCell::new(Vec::new());
        let says = |words: &str| said.borrow_mut().push(words.to_owned());
        let (later, by_then) = (RefCell::new(Some(later)), RefCell::new(Vec::new()));
        let pause = || {
            by_then.borrow_mut().push(said.borrow().len());
            if let Some(later) = later.borrow_mut().take() {
                tell.send(Told::Outside(later)).expect("it's heard");
            }
        };
        let watched = || {
            if later.borrow().is_some() {
                return Err(Failure::new(Exit::Unavailable, "the node isn't answering"));
            }
            by_then.borrow_mut().push(said.borrow().len());
            let mut node = Held::default();
            let gate = cell("GATE01", "π - Gate on a Room - core.nix");
            drop(node.took(&json!({"records": [gate]})));
            Ok(node)
        };
        let named = (true, Some("GATE01"));
        let ended = held(named, watched, &told, says, pause, untold(), |_| {});
        assert!(ended.is_ok(), "its cell came and the wait went on");
        let silent = "the node isn't answering yet: waiting for it · Ctrl+C leaves";
        let lines = [
            "said from outside · the session you reopened ended at once",
            "said from outside · and so did the next",
            "said from outside · one asked in the pause",
        ];
        let whole = [silent, lines[0], lines[1], lines[2]];
        assert_eq!(*said.borrow(), whole, "what the wait said");
        // Two were said by the pause, and the third by the next ask.
        assert_eq!(*by_then.borrow(), [3, 4], "how much was said by then");
        for told in [answered, then, after] {
            assert_eq!(told.try_recv(), Ok(Ok(())), "what a caller was told");
        }
    }

    /// A line is the wait's own thread's while the wait lasts and
    /// its window's after: either way it is handed on, unanswered.
    #[test]
    fn a_line_is_handed_on_whether_or_not_the_wait_lasts() {
        let over = Wait::begun(true, Some("GATE01"));
        over.over();
        for wait in [Wait::begun(true, Some("GATE01")), over] {
            let (asked, answered) = line("a line", Instant::now());
            let handed = wait.takes(asked);
            assert!(
                matches!(handed, Some(Outside::Say(_))),
                "it wasn't handed on"
            );
            let unsaid = Err(TryRecvError::Empty);
            assert_eq!(answered.try_recv(), unsaid, "the wait answered it");
        }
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

    /// Once the wait is over a show is its window's: handed on,
    /// its answer still to come.
    #[test]
    fn a_show_taken_once_the_wait_is_over_is_handed_on_unanswered() {
        let wait = Wait::begun(true, Some("GATE01"));
        wait.over();
        let (asked, answered) = show("GATE01");
        let handed = wait.takes(Outside::Show(asked));
        let on = matches!(handed, Some(Outside::Show(_)));
        assert!(on, "it wasn't handed on");
        let unsaid = Err(TryRecvError::Empty);
        assert_eq!(answered.try_recv(), unsaid, "the wait answered it");
    }
}
