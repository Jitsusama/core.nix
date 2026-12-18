//! The words of a notice of a session nothing said again: who the cells
//! told are, what became of the session, and what is said of a cell its own
//! connection answered to. Whom and when are its parent's.
//!
//! A session judged not presenting is said in one short notice
//! ([`SessionStood::not_presenting`]), under [`MOST`] characters and
//! ending on a way: it goes to a session's whole web, and who reads
//! it acts on it. What the longer notices say of whose word each
//! name is, it keeps in a few words where that bears: of an
//! orchestrator the session itself named, and of a cell told by a
//! name the session goes by. The log keeps the rest.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use super::super::holding::Holding;
use super::judge::MACHINE_MOST;
use super::works::Found;
use super::{Closed, address};
use crate::forage;
use crate::node::ended::lost::plain_id;
use crate::node::stood;
use crate::record::Session;

/// The most characters of a session's title a notice repeats.
pub(super) const TITLE_MOST: usize = 80;

/// The most characters of a notice of a session judged not
/// presenting, as it is written: under 240.
pub(super) const MOST: usize = 239;

/// The most of a session's own names such a notice repeats.
const OWN_MOST: usize = 2;

/// Whom the book of starts names for a session's hold, beside the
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

/// Who the cells told of a session are ([`super::Present::led_by`]).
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
    /// Why nobody is told of a session whose presence last read as `last`,
    /// as the log says it. What it named is known only of a presence that
    /// reads as a session's.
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

/// A session that stood, as a notice says it.
pub(super) struct SessionStood<'a> {
    pub(super) session: &'a str,
    pub(super) machine: &'a str,
    pub(super) held: &'a str,
    /// What its presence last said, where the store still reads one.
    pub(super) last: Option<&'a Session>,
    /// Who the cells told are.
    pub(super) by: &'a By,
    pub(super) closed: Closed,
}

impl SessionStood<'_> {
    /// What a cell is told of it as it is judged not presenting,
    /// `hang` living sessions hanging on it and `own` the cells told
    /// that its own connection answered to: who and where it is, its
    /// hold and how long that has run a program with no session,
    /// whether that program has used no processor or works still
    /// where the judge read it ([`super::works`]), how
    /// many hang on it, that an orchestrator among the cells told is
    /// one it named itself, and a way to see what it waits at, in
    /// [`MOST`] characters at the most. Where that is too few, of
    /// a notice that says what its program uses «a program» goes
    /// first; then how many hang on it goes, which its record says too, and then its
    /// machine's name is cut; the way, the word of an orchestrator
    /// and the word of its own names stay, two of those names at the
    /// most and how many more: a reader at one may be that session
    /// started again, which must not take the notice for another
    /// cell's. A hold that is no id to repeat is named by none, and
    /// no way is said.
    pub(super) fn not_presenting(&self, hang: usize, own: Option<&str>) -> String {
        let said = self.last.map(|last| last.address.as_str());
        let who = (said.filter(|said| forage::is_address(said))).unwrap_or("A session");
        let held = stood::repeated(self.held);
        let id = held.map_or_else(String::new, |held| format!(" {held}"));
        let ran = self.closed.seconds();
        let found = self.closed.found();
        let mut runs = match found {
            Some(Found::Working) => format!("is still working after {ran} s"),
            _ => format!("has run a program {ran} s"),
        };
        let still = match found {
            Some(Found::Still(still)) => format!(", the last {still} s using no processor"),
            _ => String::new(),
        };
        let lead = (self.last)
            .and_then(|last| last.orchestrated_by.as_deref())
            .and_then(address)
            .filter(|_| matches!(self.by, By::Lead { .. } | By::Both { .. }));
        let named = lead.map_or_else(String::new, |lead| {
            format!(" {lead}: named by it, unchecked.")
        });
        let way = held.map_or_else(String::new, |held| {
            format!(" `mycelium attach {held}` there shows what it waits at.")
        });
        let mut hangs = match hang {
            0 => String::new(),
            1 => " 1 live session hangs on it.".to_owned(),
            many => format!(" {many} live sessions hang on it."),
        };
        let own = own.map_or_else(String::new, |own| {
            let each: Vec<&str> = own.split(", ").collect();
            let more = match each.len().saturating_sub(OWN_MOST) {
                0 => String::new(),
                more => format!(" (+{more})"),
            };
            let first: Vec<&str> = each.iter().take(OWN_MOST).copied().collect();
            let first = first.join(", ");
            format!(" {first}{more}: its own name.")
        });
        let mut machine: String = forage::one_line(self.machine)
            .chars()
            .take(MACHINE_MOST)
            .collect();
        loop {
            let text = format!(
                "{who} on {machine} is not presenting: its hold{id} {runs} with no \
                 session{still}.{hangs}{named}{own}{way}"
            );
            let over = text.chars().count().saturating_sub(MOST);
            if over == 0 || machine.is_empty() {
                return text;
            }
            // What the program uses is said before what it is.
            if !still.is_empty() && runs.contains(" a program") {
                runs = format!("has run {ran} s");
            } else if hangs.is_empty() {
                let kept = machine.chars().count().saturating_sub(over);
                machine = machine.chars().take(kept).collect();
            } else {
                hangs.clear();
            }
        }
    }

    /// What a cell is told of it as `other`, another session,
    /// presents in its hold.
    pub(super) fn another(&self, other: &str) -> String {
        self.ended(&format!(
            "another session, {}, has presented in its hold since, so this node holds it as \
             ended",
            Some(other)
                .filter(|other| plain_id(other))
                .unwrap_or("whose id is no plain word")
        ))
    }

    /// What a cell is told of it as its hold parks with no word of
    /// a park from it: that the node can't tell the park from
    /// another, or, where the hold keeps what its holder couldn't
    /// start, `tried` saying that ([`super::unstarted`]).
    pub(super) fn parked(&self, tried: Option<&str>) -> String {
        let Some((tried, held)) = tried.zip(stood::repeated(self.held)) else {
            return self.ended(
                "its hold has parked with no word from it of a park, which a holder does to \
                 a program that quits unasked too often and this node can't tell from \
                 another park, so this node holds it as ended; a key in its window starts \
                 its hold's program again",
            );
        };
        self.ended(&format!(
            "its hold has parked with no word from it of a park, so this node holds it as \
             ended; {tried}; `mycelium holds {held}` there says what it tried, and a key in \
             its window tries that start again"
        ))
    }

    /// What a cell is told of it as it is let go, `what` saying what
    /// became of it.
    fn ended(&self, what: &str) -> String {
        let hung = self.closed.at.strftime("%Y-%m-%dT%H:%M:%SZ");
        let what = format!("the program that said it hung up at {hung}, and {what}");
        self.told(&what, false, |held, machine| {
            format!(" `mycelium attach {held}` on {machine} shows what its hold holds.")
        })
    }

    /// What a cell is told of it as its hold's holder couldn't start
    /// a command and the session is not let go for it, `what` saying
    /// which start and what its hold does ([`super::unstarted`]).
    pub(super) fn unstarted(&self, what: &str, asked: bool) -> String {
        self.told(what, asked, |held, machine| {
            format!(" `mycelium holds {held}` on {machine} says what it tried.")
        })
    }

    /// What a cell is told of it, `what` saying what the node found:
    /// who and where it is, that the node did nothing by it, whose
    /// words the notice repeats, and the `way` to more of its hold
    /// there, given its id and its machine. Each way is a call
    /// written out whole, so the table of calls reads which it is.
    fn told(&self, what: &str, asked: bool, way: impl FnOnce(&str, &str) -> String) -> String {
        let machine = forage::one_line(self.machine);
        let held = stood::repeated(self.held);
        let address = self.last.map(|last| last.address.as_str());
        let mut text = format!(
            "{} on {machine}, held {}, {}: {what}",
            (address.filter(|address| forage::is_address(address))).unwrap_or("A session"),
            held.unwrap_or(stood::NO_ID),
            self.titled(),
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
        if asked {
            text.push_str(
                " This node tells whoever asked a question it woke the hold for, the starter \
                 and owner its book of starts names and, where it knows one, the session's \
                 orchestrator. The address, title and orchestrator are the session's own words.",
            );
        } else {
            self.whose(&mut text);
        }
        if let Some(held) = held {
            text.push_str(&way(held, &machine));
        }
        text
    }

    /// What the log keeps of whom a notice of it judged not
    /// presenting is told and on what ground, which that notice is
    /// too short to say and the longer ones say whole: whose words
    /// it repeats ([`Self::whose`]), and what a reader at an address
    /// of its own reads ([`Self::itself`]).
    pub(super) fn grounds(&self, own: Option<&str>) -> String {
        let mut text = String::new();
        self.whose(&mut text);
        text + &self.itself(own)
    }

    /// Adds to `text` whose words a notice of it repeats, whom it is
    /// told and on what ground.
    fn whose(&self, text: &mut String) {
        let lead = (self.last)
            .and_then(|last| last.orchestrated_by.as_deref())
            .and_then(address)
            .unwrap_or_default();
        let book = "the starter and owner the book of starts names for its hold";
        // What the book's word of a cell rests on: a starter is who
        // asked, or what a carry of the session kept of one, and an
        // owner whom the asker named, the person as much as a
        // session. None is this node's own finding.
        let rests = "as its starter or owner, on the word of whoever asked for its start, a \
                     session or the person, or on what a carry of its session kept";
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
    /// none and named a worker socket, as a worker's session is, which a
    /// fence passes no hold, of its node, by the record `mycelium holds`
    /// prints first; and left neither, told of no hold, so it can't tell
    /// its own. A reader that can't, as none can where the hold is no id
    /// the node repeats or where its node was asked none or answered it
    /// none, which the command says on its error output, ending well, what
    /// it then prints being other holds or, where the account that asks is
    /// its node's own, its own among them unmarked, reads only that
    /// a session, which may be
    /// its own, answered to its address. Nothing where there is
    /// none: `own` is those cells ([`Self::own`]).
    pub(super) fn itself(&self, own: Option<&str>) -> String {
        let Some(own) = own else {
            return String::new();
        };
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
             which it says on its error output, any record it prints may be another \
             hold's, and that reader can't tell its own. One left neither \
             was told of no hold and can't tell its own either.",
            crate::hold::HELD_SAID,
            crate::hold::start::WORKER_SOCKET_SAID
        )
    }
}

/// Which of `cells`, to be told that `of`, the connection of
/// `session` itself answered to, by the presence it said last or by
/// the first address it took, joined in their order, which the log
/// says too; none where there is none.
pub(super) fn own(session: &Holding, cells: &BTreeSet<String>, of: &str) -> Option<String> {
    let names: BTreeSet<String> = (session.names.iter())
        .chain(session.first.iter())
        .filter_map(|name| address(name))
        .collect();
    let own: Vec<&str> = (cells.intersection(&names).map(String::as_str)).collect();
    if own.is_empty() {
        return None;
    }
    let own = own.join(", ");
    said!(
        "of the cells to be told that {of}, its own connection answered to {own}, by the \
         session's word"
    );
    Some(own)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What a notice of a session held as `held` on skiff says of the
    /// starter its connection answered to.
    fn of_itself(held: &str) -> String {
        let stood = SessionStood {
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
        stood.itself(own(&answered, &cells, "a seat was not said again").as_deref())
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
    fn a_reader_on_a_machine_is_told_where_its_node_says_its_hold() {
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

    // Councils 000082 (F1, F7, F11 and F17) and 000085 (F3, F13 and
    // F21): the record `mycelium holds` prints first is a room's
    // reader's own only where its node answered it. Where it did
    // not, the command says so, and the notice said the first
    // record it then prints is another's: it prints none where the
    // account holds nothing, and nothing said its words come on the
    // error output. How that run ends is A Held Session's to say,
    // and the notice says nothing of it.
    // It said after that each record then printed is another's,
    // which our council on it (000088) found untrue off a room.
    #[test]
    fn a_reader_is_told_where_the_command_says_its_hold_was_not_read_and_what_it_prints() {
        let said = of_itself("5e551011");

        assert!(
            said.contains(
                "where that command says `the hold this runs in wasn't read of its node`, \
                 which it says on its error output, any record it prints may be another \
                 hold's, and that reader can't tell its own."
            ),
            "it says where the words come and what is printed then: {said}"
        );
        // Off a room the folder listed holds the reader's own hold,
        // so the notice says of none that it is another's (000088,
        // F1, F15 and F17). A test of that alone held one spelling
        // and failed only after this one had (000092, F4, F7, F14
        // and F19), so it is asked here. Our council on that fold
        // (000094, F4, F9, F16 and F24): it named two spellings and
        // any third passed, so another hold is counted, once, in
        // the sentence held above.
        assert_eq!(
            said.matches("another hold").count(),
            1,
            "and of no record that it is another's: {said}"
        );
    }

    // Councils 000082 (F4 and F18) and 000085 (F15 and F20): a
    // reader left neither variable, told of no hold, was told it
    // reads as one in no hold does, one that reads of another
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
