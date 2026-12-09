//! The words of a notice of a seat nothing said again: who the cells
//! told are, what became of the seat, and what is said of a cell its
//! own connection answered to. Whom and when are its parent's.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use super::super::holding::Holding;
use super::{Became, Closed, address};
use crate::forage;
use crate::node::ended::lost::plain_id;
use crate::node::stood;
use crate::record::Session;

/// The most characters of a session's title a notice repeats.
pub(super) const TITLE_MOST: usize = 80;

/// Whom the book of starts names for a seat's hold, beside the
/// orchestrator its last presence named.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Names {
    /// No cell.
    Nobody,
    /// That orchestrator and no other cell.
    Same,
    /// A cell that is not that orchestrator.
    Others,
}

impl Names {
    /// What the book's `cells` are beside `lead`.
    pub(super) fn beside(cells: &BTreeSet<String>, lead: &str) -> Self {
        if cells.iter().any(|cell| cell != lead) {
            Self::Others
        } else if cells.is_empty() {
            Self::Nobody
        } else {
            Self::Same
        }
    }
}

/// Who the cells told of a seat are ([`super::Present::led_by`]).
pub(super) enum By {
    /// The orchestrator its last presence named, which another
    /// session answers to, beside those the book of starts names
    /// for its hold, `book` saying whom.
    Lead { book: Names },
    /// That orchestrator and those the book of starts names for its
    /// hold, `book` saying whom: the reading came up short and no
    /// session it did read answers to the first, so whether one
    /// does is not known, which the notice says whomever the book
    /// names.
    Both { book: Names },
    /// Those the book names, or nobody where it names none;
    /// `unanswered` where its presence named an orchestrator that no
    /// other session this node reads of answers to.
    Book { unanswered: bool },
}

impl By {
    /// Why nobody is told of a seat whose presence last read as
    /// `last`, as the log says it. What it named is known only of a
    /// presence that reads as a session's.
    pub(super) fn nobody(&self, last: Option<&Session>) -> String {
        let lead = last.map(|last| last.orchestrated_by.as_deref());
        let unanswered = matches!(self, Self::Book { unanswered: true });
        let known = match lead {
            Some(Some(lead)) if !forage::is_address(lead) => {
                "its last presence names an orchestrator that reads as no address and the book"
            }
            Some(_) if unanswered => {
                "its last presence names an orchestrator no other session this node reads of \
                 answers to and the book"
            }
            Some(_) => "its last presence names no orchestrator but itself and the book",
            None => "this node can't read its last presence and the book names",
        };
        format!("{known} no starter or owner of its hold")
    }
}

/// A seat that stood, as a notice says it.
pub(super) struct Seat<'a> {
    pub(super) session: &'a str,
    pub(super) machine: &'a str,
    pub(super) held: &'a str,
    /// What its presence last said, where the store still reads one.
    pub(super) last: Option<&'a Session>,
    /// Who the cells told are.
    pub(super) by: &'a By,
    pub(super) closed: Closed,
}

impl Seat<'_> {
    /// What a cell is told became of it.
    pub(super) fn told(&self, became: &Became) -> String {
        let machine = forage::one_line(self.machine);
        let held = stood::repeated(self.held);
        let what = match became {
            Became::Unsaid => format!(
                "nothing in its hold has said itself as it since, though the hold has run a \
                 program for the last {} min, which may sit at a prompt nobody answers",
                self.closed.minutes()
            ),
            Became::Another(other) => format!(
                "another session, {}, has presented in its hold since, so this node holds it \
                 as ended",
                Some(*other)
                    .filter(|other| plain_id(other))
                    .unwrap_or("whose id is no plain word")
            ),
            Became::Parked => "its hold has parked with no word from it of a park, which a \
                               holder does to a program that quits unasked too often and \
                               this node can't tell from another park, so this node holds it \
                               as ended; a key in its window starts its hold's program again"
                .to_owned(),
        };
        let address = self.last.map(|last| last.address.as_str());
        let mut text = format!(
            "{} on {machine}, held {}, {}: the program that said it hung up at {}, and {what}",
            (address.filter(|address| forage::is_address(address))).unwrap_or("A session"),
            held.unwrap_or(stood::NO_ID),
            self.titled(),
            self.closed.at.strftime("%Y-%m-%dT%H:%M:%SZ"),
        );
        if plain_id(self.session) {
            text.push_str("; its session is ");
            text.push_str(self.session);
        } else {
            text.push_str("; its session's id is no plain word, so it isn't repeated");
        }
        text.push_str(
            ".\nThis node woke no program, started none and ended none by it, and says this \
             once.",
        );
        self.whose(&mut text);
        if let Some(held) = held {
            let _ = write!(
                text,
                " `mycelium attach {held}` on {machine} shows what its hold holds."
            );
        }
        text
    }

    /// Adds to `text` whose words a notice of it repeats, whom it is
    /// told and on what ground.
    fn whose(&self, text: &mut String) {
        let lead = (self.last)
            .and_then(|last| last.orchestrated_by.as_deref())
            .and_then(address)
            .unwrap_or_default();
        let book = "the starter and owner the book of starts names for its hold";
        // What the book's word of a cell rests on: each is a
        // session's word too, of itself or of another.
        let rests = "as its starter or owner, by the address the session that asked for its \
                     start went by or named";
        // Writing to a string can't fail.
        let _ = match (self.last.is_some(), self.by) {
            (
                true,
                By::Lead {
                    book: Names::Nobody,
                },
            ) => write!(
                text,
                " The address and title are the session's own words, and so is the \
                 orchestrator it named, whom this is told."
            ),
            (true, By::Lead { book: Names::Same }) => write!(
                text,
                " The address and title are the session's own words, and so is the \
                 orchestrator it named, {lead}, whom this is told; the book of starts, \
                 this node's own record, names {lead} for its hold too, {rests}."
            ),
            (
                true,
                By::Lead {
                    book: Names::Others,
                },
            ) => write!(
                text,
                " The address and title are the session's own words, and so is the \
                 orchestrator it named, {lead}. This is told to that orchestrator and, \
                 since the book of starts is this node's own record, to the starter and \
                 owner that book names for its hold."
            ),
            (
                true,
                By::Both {
                    book: Names::Others,
                },
            ) => write!(
                text,
                " The address and title are the session's own words, and so is the \
                 orchestrator it named, {lead}. This node could not read every presence, so \
                 it did not check that a session answers to that orchestrator. This is told \
                 to that orchestrator all the same and, since the book of starts is this \
                 node's own record, to the starter and owner that book names for its hold."
            ),
            (
                true,
                By::Both {
                    book: Names::Nobody,
                },
            ) => write!(
                text,
                " The address and title are the session's own words, and so is the \
                 orchestrator it named, {lead}. This node could not read every presence, so \
                 it did not check that a session answers to that orchestrator, whom alone \
                 this is told: the book of starts names no other cell to tell for its hold."
            ),
            (true, By::Both { book: Names::Same }) => write!(
                text,
                " The address and title are the session's own words, and so is the \
                 orchestrator it named, {lead}. This node could not read every presence, so \
                 it did not check that a session answers to that orchestrator, whom alone \
                 this is told: the book of starts, this node's own record, names {lead} \
                 alone for its hold, {rests}."
            ),
            (true, By::Book { unanswered: true }) => write!(
                text,
                " The address and title are the session's own words. It named an \
                 orchestrator, {lead}, that no other session this node reads of answers \
                 to, so this is told to {book}."
            ),
            (true, By::Book { unanswered: false }) => write!(
                text,
                " The address and title are the session's own words; this is told to {book}."
            ),
            (false, _) => write!(text, " This is told to {book}."),
        };
    }

    /// Its title as its presence last said it: no more than
    /// [`TITLE_MOST`] characters of it, on one line, its quotes and
    /// backticks turned so it closes no quote and opens no code, and
    /// that it is cut said outside its quotes, in the node's words.
    /// None where the store reads no presence of it, or one that
    /// reads as no session's.
    fn titled(&self) -> String {
        let Some(last) = self.last else {
            return "whose last presence this node can't read".to_owned();
        };
        let title = forage::one_line(last.title.as_deref().unwrap_or("untitled"));
        let bounded: String = title.chars().take(TITLE_MOST).collect();
        let cut = if bounded.len() < title.len() {
            format!(" (its first {TITLE_MOST} characters)")
        } else {
            String::new()
        };
        format!("titled \"{}\"{cut}", bounded.replace(['"', '`'], "'"))
    }

    /// What a notice of it told to `cells` says of each that the
    /// connection of `seat`, its own, answered to, by the presence
    /// it said last or by the first address it took, which the log
    /// says too: such a cell may be read by that session started
    /// again, which must not take the notice for another cell's.
    /// That it answered there is the session's word, so the notice
    /// says so, and tells the two readers apart by what no session
    /// shapes: the hold it ran in, which a hold's program started
    /// again runs in too and the cell an address is kept for does
    /// not. A hold is shared by each session its program makes, so
    /// a reader in that hold reads of a connection made from it,
    /// its own or another's there, which may be another cell's,
    /// and the notice says where a reader has its hold: in
    /// [`crate::hold::HELD_SAID`], where its holder told it; left
    /// none and named a worker socket, as a room's session is,
    /// which a fence passes no hold, of its node, by the record
    /// `mycelium holds` prints first; and left neither, in no hold
    /// it was told of, so it is any other reader. A reader that
    /// can't tell its own hold, as none can where the hold is no
    /// id the node repeats or where its node answered it none,
    /// which the command says, reads only that a session, which
    /// may be its own, answered to its address. Nothing where
    /// there is none.
    pub(super) fn itself(&self, seat: &Holding, cells: &BTreeSet<String>, of: &str) -> String {
        let names: BTreeSet<String> = (seat.names.iter())
            .chain(seat.first.iter())
            .filter_map(|name| address(name))
            .collect();
        let own: Vec<&str> = (cells.intersection(&names).map(String::as_str)).collect();
        if own.is_empty() {
            return String::new();
        }
        let own = own.join(", ");
        said!(
            "of the cells to be told that {of}, its own connection answered to {own}, by the \
             session's word"
        );
        let machine = forage::one_line(self.machine);
        let unknown = "reads only that a session, which may be its own earlier one, answered \
                       to its address.";
        let Some(held) = stood::repeated(self.held) else {
            return format!(
                " By the session's own word its connection answered to {own}. This node \
                 repeats no id of its hold, so no reader can tell by its own hold whether \
                 the connection was made from it: a reader at such an address {unknown}"
            );
        };
        format!(
            " By the session's own word its connection answered to {own}. A reader at such \
             an address whose own hold is {held} on {machine} reads here of a connection \
             made from its own hold, its own earlier one or that of another session its \
             hold ran, which may be another cell's; any other reader there reads of a \
             session that answered to its address, and one that can't tell its own hold \
             {unknown} A reader there reads its own hold in `{}`. One left none there and \
             named a worker socket in `{}`, as a room's session is, since a fence passes \
             it no hold, reads it as the id of the record `mycelium holds` prints first; \
             where that command says `the hold this runs in wasn't read of its node`, \
             the record it prints first is another hold's, and that reader can't tell \
             its own. One left neither runs in no hold it was told of and is any other \
             reader.",
            crate::hold::HELD_SAID,
            crate::hold::start::WORKER_SOCKET_SAID
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What a notice of a seat held as `held` on skiff says of the
    /// starter its connection answered to.
    fn of_itself(held: &str) -> String {
        let seat = Seat {
            session: "05f6",
            machine: "skiff",
            held,
            last: None,
            by: &By::Book { unanswered: false },
            closed: Closed::now(),
        };
        let answered = Holding {
            session: "05f6".to_owned(),
            names: vec!["05f6".to_owned(), "OAR001".to_owned()],
            first: None,
            quest: None,
            groups: Vec::new(),
        };
        let cells = BTreeSet::from(["OAR001".to_owned()]);
        seat.itself(&answered, &cells, "a seat was not said again")
    }

    // Council 000070 (F3, F15, F18 and F19): the notice told a
    // reader whose own hold is the seat's that it reads of its own
    // earlier connection. A hold is shared by each session its
    // program makes, so it may read of another's there; nothing
    // said how a reader learns its hold; and one that could not
    // was left to the doc's rule, which the notice never said (F2,
    // F14). It says each.
    #[test]
    fn a_reader_is_told_what_its_hold_shows_and_what_it_reads_without_one() {
        let said = of_itself("5e551011");

        for part in [
            "whose own hold is 5e551011 on skiff reads here of a connection made from its \
             own hold,",
            "its own earlier one or that of another session its hold ran",
            "one that can't tell its own hold reads only that a session, which may be its own \
             earlier one, answered to its address.",
        ] {
            assert!(said.contains(part), "it says {part:?}: {said}");
        }
    }

    // Council 000070 (F1, F6, F16 and F21): of a hold that is no id
    // the notice offered the reading by "that hold", which it never
    // named, and no test reached those words. No reader can tell by
    // a hold nothing names, so each reads as one that can't.
    #[test]
    fn a_hold_that_is_no_id_leaves_no_reader_to_tell_by_it() {
        let said = of_itself("no id/");

        assert_eq!(
            said,
            " By the session's own word its connection answered to OAR001. This node repeats \
             no id of its hold, so no reader can tell by its own hold whether the connection \
             was made from it: a reader at such an address reads only that a session, which \
             may be its own earlier one, answered to its address."
        );
    }

    // Council 000080 (F2, F8, F14 and F18): a fence passes a room's
    // session no `MYCELIUM_HELD`, read unset in a room's own
    // session, so the reader the hold tells apart there had nowhere
    // to read its hold: its node answers it, which the notice now
    // names. And it said such a reader reads of no other cell's
    // connection, more than a shared hold shows (F3, F13 and F19):
    // two cells one program runs share a hold.
    #[test]
    fn a_reader_on_a_room_is_told_where_its_node_says_its_hold() {
        let said = of_itself("5e551011");

        for part in [
            "its own earlier one or that of another session its hold ran, which may be \
             another cell's;",
            "A reader there reads its own hold in `MYCELIUM_HELD`. One left none there",
            "since a fence passes it no hold, reads it as the id of the record `mycelium \
             holds` prints first;",
        ] {
            assert!(said.contains(part), "it says {part:?}: {said}");
        }
    }

    // Council 000082 (F1, F7, F11 and F17): the record `mycelium
    // holds` prints first is a room's reader's own hold only where
    // its node answered it. Where it did not, the command says so,
    // still ends well and prints first a hold its account holds,
    // which the reader then took for its own. The notice names the
    // words the command says then: such a reader can't tell.
    #[test]
    fn a_reader_whose_node_answered_no_hold_is_told_it_cant_tell_its_own() {
        let said = of_itself("5e551011");

        assert!(
            said.contains(
                "where that command says `the hold this runs in wasn't read of its node`, \
                 the record it prints first is another hold's, and that reader can't tell \
                 its own."
            ),
            "it says what the command says then: {said}"
        );
    }

    // Council 000082 (F4 and F18): a reader in no hold, off a room,
    // finds no `MYCELIUM_HELD` either, and nothing said what tells
    // a session it is on a room, so it could take the room's
    // reading for itself: `mycelium holds` lists every hold there,
    // the seat's among them, which it then read as its own. A
    // room's session is named a worker socket, which the notice
    // says, and a reader left neither is any other reader.
    #[test]
    fn a_reader_left_no_hold_and_no_worker_socket_is_any_other_reader() {
        let said = of_itself("5e551011");

        for part in [
            "One left none there and named a worker socket in `MYCELIUM_WORKER_SOCKET`, as \
             a room's session is,",
            "One left neither runs in no hold it was told of and is any other reader.",
        ] {
            assert!(said.contains(part), "it says {part:?}: {said}");
        }
    }

    // Councils 000082 (F1, F7, F11 and F17) and 000085 (F3, F13 and
    // F21): the record `mycelium holds` prints first is a room's
    // reader's own only where its node answered it. Where it did
    // not, the command says so and still ends well, and the notice
    // said the record it then prints first is another hold's: it
    // prints none where the account holds nothing, and nothing said
    // its words come on the error output of a run that ends well.
    #[test]
    fn a_reader_is_told_where_the_command_says_its_hold_was_not_read_and_what_it_prints() {
        let said = of_itself("5e551011");

        assert!(
            said.contains(
                "where that command says `the hold this runs in wasn't read of its node`, \
                 which it says on its error output and still ends well, any record it \
                 prints is another hold's, and that reader can't tell its own."
            ),
            "it says where the words come and what is printed then: {said}"
        );
    }

    // Councils 000082 (F4 and F18) and 000085 (F15 and F20): a
    // reader in no hold it was told of, left neither variable, was
    // told it is any other reader, one that reads of another
    // session. A fence may have passed it neither, so the reading
    // that fails safe is the one that can't tell its own hold.
    #[test]
    fn a_reader_left_no_hold_and_no_worker_socket_is_told_it_cant_tell_its_own_hold() {
        let said = of_itself("5e551011");

        for part in [
            "One left none there and named a worker socket in `MYCELIUM_WORKER_SOCKET`, as \
             a room's session is,",
            "One left neither was told of no hold and can't tell its own either.",
        ] {
            assert!(said.contains(part), "it says {part:?}: {said}");
        }
    }
}
