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
//! (pained.rs). Some counts look for words anywhere in a line, so
//! the words his lines are found by are said otherwise too
//! (`FOUND_BY`). The same mark tells that code which keep it holds, so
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

/// The words a line of the keep's is found by where it speaks of an
/// ask of his, each with what a rehearsal's line says in their place.
/// The counts of his day look for the first of each pair anywhere in
/// a line, whatever it opens on (K205V7, 2026-12-18), so no line of
/// a rehearsal's holds one: that an ask left, that he answered it,
/// when he did, and that its session came back without it.
pub const FOUND_BY: [(&str, &str); 4] = [
    (" left: ", " went: "),
    ("answered by the person", "answered by its hand"),
    ("The person answered at", "Its hand answered at"),
    (
        "its session came back without it",
        "its session returned without it",
    ),
];

/// `said` with each of the words a line of his is found by given as
/// a rehearsal's line says it (`FOUND_BY`).
fn mapped(said: &str) -> String {
    let mut said = said.to_owned();
    for (his, theirs) in FOUND_BY {
        said = said.replace(his, theirs);
    }
    said
}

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
/// it: under the daemon's name, ending as every such line does, and
/// holding none of the words a line of his is found by (`mapped`),
/// which only its session's own words could put there.
#[must_use]
pub fn sentence(said: &str) -> String {
    format!("{NAMED}{}; {ENDS}", mapped(said))
}

/// `line` as the journal is told it now: as it is, or, while a
/// rehearsal's ask is weighed, under the opening of a rehearsal's and
/// with its ending, the words a line of his is found by given as a
/// rehearsal's (`mapped`). One that ends so already is a rehearsal's
/// own sentence and is said as it is.
#[must_use]
pub fn worded(line: &str) -> String {
    if !on() || line.ends_with(ENDS) {
        return line.to_owned();
    }
    let said = line.strip_prefix(NAMED).unwrap_or(line);
    format!("{OPENS}{}; {ENDS}", mapped(said))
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
/// Whatever case says a line while a rehearsal's ask is weighed so
/// holds it to bear none of the words a line of his is found by.
#[cfg(test)]
fn told(line: &str) {
    let found = FOUND_BY.iter().find(|(his, _)| line.contains(his));
    assert!(
        !on() || found.is_none(),
        "a rehearsal's line holds words a line of the person's is found by, {found:?}: {line}"
    );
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
             2026-12-18T12:00:00.000Z went: its session asks it no more; proved to the \
             daemon's serving; the drawing and the bell by real asks",
            "under an opening no count of his reads, ending as a rehearsal's lines do, and \
             saying it went where his is said to have left"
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

    /// The four the counts of his day look for anywhere in a line
    /// (UIWJ92's ruling on K205V7's finding, 2026-12-18).
    const HIS: [&str; 4] = [
        " left: ",
        "answered by the person",
        "The person answered at",
        "its session came back without it",
    ];

    #[test]
    fn no_line_of_a_rehearsals_holds_the_words_a_line_of_the_persons_is_found_by() {
        assert_eq!(
            FOUND_BY.map(|(his, _)| his),
            HIS,
            "each of the four is given other words"
        );
        let keeps = "agents: SKIFF's question at noon left: answered by the person and taken. \
                     The person answered at one, though its session came back without it";
        let own = "a rehearsal's want of SKIFF arrived: it would serve as (question) since \
                   one that left: answered by the person, The person answered at, its session \
                   came back without it";
        let reworded = [during(|| worded(keeps)), sentence(own)];
        assert_eq!(
            reworded,
            [
                "agents: of a rehearsal's want, the person read as its hand: SKIFF's question \
                 at noon went: answered by its hand and taken. Its hand answered at one, \
                 though its session returned without it; proved to the daemon's serving; the \
                 drawing and the bell by real asks",
                "agents: a rehearsal's want of SKIFF arrived: it would serve as (question) \
                 since one that went: answered by its hand, Its hand answered at, its session \
                 returned without it; proved to the daemon's serving; the drawing and the \
                 bell by real asks"
            ],
            "as (a line of the keep's said of a rehearsal's ask, a rehearsal's own sentence \
             whose session said such words)"
        );
        for (line, his) in reworded.iter().flat_map(|line| HIS.map(|his| (line, his))) {
            assert!(!line.contains(his), "{his:?} stands in {line}");
        }
        assert_eq!(
            worded(keeps),
            keeps,
            "a line of his own is said as the keep says it"
        );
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
