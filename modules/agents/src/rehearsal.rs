//! While a rehearsal's ask is weighed: what the journal is told then,
//! and what of the person's own is left alone.
//!
//! A rehearsal's ask (joels/rehearsed.rs) is kept, answered, owed and
//! given by the code that keeps a real ask of his, so that what it
//! shows is the true road. That code says lines of its own, and the
//! counts of his day read them by how they open: a rehearsal's ask
//! that left would count as a row of his lost. So for as long as that
//! code runs for a rehearsal, on the thread it runs on, each line it
//! says is said under an opening no count of his reads, ending on
//! what a rehearsal shows and what it doesn't, and no line is a pain
//! (pained.rs). The same mark tells that code which keep it holds, so
//! nothing of his is read, let go or written under a rehearsal
//! (sources.rs).
//!
//! The mark is this thread's alone and lasts one call (`during`): the
//! loop keeps what rehearsals ask after what he is asked, and a hand's
//! answer is taken on its connection's thread.

use std::cell::Cell;

thread_local! {
    /// Whether this thread is weighing a rehearsal's ask now.
    static ON: Cell<bool> = const { Cell::new(false) };
}

/// How every line of a rehearsal's ends: what it shows, the daemon's
/// serving, and what only a real ask of his does.
pub const ENDS: &str = "proved to the daemon's serving; the drawing and the bell by real asks";

/// How a line the keep says of a rehearsal's ask opens, in place of
/// the daemon's name alone. The keep's words stand as it says them of
/// a real ask, so the person they name is the hand that answers the
/// rehearsal.
const OPENS: &str = "agents: of a rehearsal's want, the person read as its hand: ";

/// The name every line of the daemon's opens on.
const NAMED: &str = "agents: ";

/// Puts the mark back as it was once a rehearsal's weighing ends,
/// however it ends.
struct Was(bool);

impl Drop for Was {
    fn drop(&mut self) {
        ON.set(self.0);
    }
}

/// Whether this thread is weighing a rehearsal's ask now.
#[must_use]
pub fn on() -> bool {
    ON.get()
}

/// Runs `weigh` as the weighing of a rehearsal's ask, and gives what
/// it gave: the mark stands for the call and is as it was after it.
pub fn during<R>(weigh: impl FnOnce() -> R) -> R {
    let _was = Was(ON.replace(true));
    weigh()
}

/// A sentence of a rehearsal's own, `said`, as the journal is told
/// it: under the daemon's name, ending as every such line does.
#[must_use]
pub fn sentence(said: &str) -> String {
    format!("{NAMED}{said}; {ENDS}")
}

/// `line` as the journal is told it now: as it is, or, while a
/// rehearsal's ask is weighed, under the opening of a rehearsal's and
/// with its ending. One that ends so already is a rehearsal's own
/// sentence and is said as it is.
#[must_use]
pub fn worded(line: &str) -> String {
    if !on() || line.ends_with(ENDS) {
        return line.to_owned();
    }
    let said = line.strip_prefix(NAMED).unwrap_or(line);
    format!("{OPENS}{said}; {ENDS}")
}

/// Says `line` to the journal as it is told now (`worded`).
pub fn say(line: &str) {
    told(&worded(line));
}

/// Says `line` on stderr, as every line of the daemon's goes.
#[cfg(not(test))]
fn told(line: &str) {
    eprintln!("{line}");
}

/// Keeps `line` for the case that reached it, in place of saying it.
#[cfg(test)]
fn told(line: &str) {
    SAID.with_borrow_mut(|said| said.push(line.to_owned()));
}

#[cfg(test)]
thread_local! {
    /// What the case on this thread has said, in the order it did.
    static SAID: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// What the case on this thread has said since it last asked, in
/// the order it did.
#[cfg(test)]
pub fn said() -> Vec<String> {
    SAID.with_borrow_mut(std::mem::take)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEFT: &str = "agents: SKIFF's question at 2026-12-18T12:00:00.000Z left: its session \
         asks it no more";

    #[test]
    fn a_line_is_said_as_it_is_but_while_a_rehearsals_ask_is_weighed() {
        assert_eq!(
            worded(LEFT),
            LEFT,
            "no rehearsal: the keep's line as it says it"
        );
        let (within, nested) = during(|| (worded(LEFT), during(on)));
        assert_eq!(
            within,
            "agents: of a rehearsal's want, the person read as its hand: SKIFF's question at \
             2026-12-18T12:00:00.000Z left: its session asks it no more; proved to the \
             daemon's serving; the drawing and the bell by real asks",
            "under an opening no count of his reads, ending as a rehearsal's lines do"
        );
        assert!(nested, "a weighing inside another is one still");
        assert_eq!(
            worded(LEFT),
            LEFT,
            "and as it is again once the weighing ends"
        );
    }

    #[test]
    fn what_is_said_reaches_the_journal_as_it_is_worded_then() {
        let _ = said();
        say(LEFT);
        during(|| say(LEFT));
        assert_eq!(
            said(),
            [LEFT.to_owned(), during(|| worded(LEFT))],
            "as (a line said with no rehearsal weighed, the same said while one is)"
        );
        assert_eq!(said(), Vec::<String>::new(), "a line is given a case once");
    }

    #[test]
    fn the_mark_is_as_it_was_after_a_weighing_inside_another() {
        let (inside, after) = during(|| {
            let inside = during(on);
            (inside, on())
        });
        assert!(
            inside && after,
            "the outer weighing stands once the inner ends"
        );
        assert!(!on(), "and none stands once both have");
    }

    #[test]
    fn a_weighing_that_panics_leaves_no_mark() {
        let ended = std::panic::catch_unwind(|| during(|| panic!("a keep that failed")));
        assert!(ended.is_err(), "the weighing failed");
        assert!(!on(), "a failed weighing left its mark on the thread");
    }

    #[test]
    fn another_thread_weighs_no_rehearsal() {
        let other = during(|| std::thread::spawn(on).join().unwrap_or(true));
        assert!(!other, "the mark is its own thread's alone");
    }

    #[test]
    fn a_rehearsals_own_sentence_is_said_once_with_its_ending() {
        let own = sentence("a rehearsal's want of SKIFF arrived");
        assert_eq!(
            own,
            "agents: a rehearsal's want of SKIFF arrived; proved to the daemon's serving; \
             the drawing and the bell by real asks"
        );
        assert_eq!(
            during(|| worded(&own)),
            own,
            "a rehearsal's own sentence is given no second opening or ending"
        );
        assert_eq!(
            during(|| worded("a line under no name")),
            "agents: of a rehearsal's want, the person read as its hand: a line under no \
             name; proved to the daemon's serving; the drawing and the bell by real asks",
            "a line that opens on no name is said whole"
        );
    }
}
