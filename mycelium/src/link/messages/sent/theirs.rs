//! The lines a sending leaves to the machines their senders live
//! on: which lines kept here were said under a name only another
//! machine's session holds, the count of those left, and what the
//! log is told of them; and who holds a name, for the node that
//! judges a line as a client says it. Those names are made once for
//! each reading of presence rather than once by each link that sends
//! a line, and kept for the last reading asked of.

use crate::link::{End, answers_to, cut, id_said, kept_standing, names, stands};
use crate::store;
use crate::store::{Reading, Store};
use serde_json::Value;
use std::cell::RefCell;
use std::collections::BTreeSet;
use std::sync::Arc;

thread_local! {
    /// The names this thread last made of a reading
    /// ([`held_elsewhere_alone`]), and that reading's id. A node's
    /// links share one thread with what the node asks of a line a
    /// client says ([`holder`]), so they share this; a link on a
    /// thread of its own makes its own, which costs it only the
    /// making. A reading's id is never another's in its process, so
    /// the names of one are never given for another.
    static MADE: RefCell<Option<(u64, Arc<BTreeSet<String>>)>> = const { RefCell::new(None) };
}

/// What one sending left to other machines of the lines kept here
/// with no word of a link ([`End::said_by_anothers`]).
#[derive(Debug, Default)]
pub(in crate::link) struct LeftToTheirs {
    /// The names a session of another machine holds and none here
    /// answers to ([`held_elsewhere_alone`]), each in lower case,
    /// once a line of the sending was judged by them:
    /// none where the reading of presence came up short.
    names: Option<Arc<BTreeSet<String>>>,
    /// How many lines were left.
    pub(in crate::link) many: usize,
    /// The first left, by its id, and the name it was said under:
    /// the least id among them, the oldest by its stamp, whatever
    /// order they were left in, since a catch-up sends what is within
    /// its reach ahead of what the link held back from before it.
    pub(in crate::link) first: Option<(String, String)>,
}

impl LeftToTheirs {
    /// Counts the line `id`, which says `body`, as one left.
    pub(in crate::link) fn leave(&mut self, id: &str, body: &Value) {
        let from = body.get("from").and_then(Value::as_str);
        self.many += 1;
        if (self.first.as_ref()).is_none_or(|(first, _)| id < first.as_str()) {
            self.first = Some((id.to_owned(), from.unwrap_or_default().to_owned()));
        }
    }
}

/// The names a session of another machine holds, as `reading` has
/// them, each in lower case, and that no presence of this machine's
/// answers to ([`names`]): what [`said_elsewhere_alone`] gives
/// where nothing was let go, less each name no presence held as
/// another machine's holds still ([`holds_by_its_word`]). A line
/// said under one of those is refused as one a session living
/// elsewhere answers to by no end that holds what this one does of
/// those sessions, so it is this machine's to say. An end reads the
/// presences it holds itself ([`End::speaks_as`]): one yet to hear
/// an end this machine has heard refuses the line still, for as
/// long as that session holds the name there ([`holds_name`];
/// council 000010: F3).
///
/// They are made by the first on this thread to ask them of that
/// reading and shared with each that asks after, until the store
/// reads presence anew: each link of a machine sends the line a
/// session there says, and each would else walk every presence held
/// for it, one after another on the node's one thread. Both that ask
/// them ask of a reading that is whole and leaves no file out, so
/// none are kept of one that came up short.
///
/// [`said_elsewhere_alone`]: crate::link::messages::sent::read_back::said_elsewhere_alone
/// [`holds_name`]: crate::link::presence::heard::names::holds_name
fn held_elsewhere_alone(reading: &Reading) -> Arc<BTreeSet<String>> {
    MADE.with_borrow_mut(|made| {
        if let Some((id, names)) = made
            && *id == reading.id
        {
            return Arc::clone(names);
        }
        let names = Arc::new(elsewhere_alone(&reading.presences));
        *made = Some((reading.id, Arc::clone(&names)));
        names
    })
}

/// The names [`held_elsewhere_alone`] gives of `presences`, by one
/// walk of them.
fn elsewhere_alone(presences: &[store::Presence]) -> BTreeSet<String> {
    let (mut here, mut elsewhere) = (BTreeSet::new(), BTreeSet::new());
    for presence in presences {
        let names = names(&presence.session, &presence.body);
        if presence.elsewhere.is_some() {
            let held = names
                .iter()
                .filter(|name| holds_by_its_word(presence, name));
            elsewhere.extend(held.map(|name| name.to_ascii_lowercase()));
        } else {
            here.extend(names.iter().map(|name| name.to_ascii_lowercase()));
        }
    }
    elsewhere.difference(&here).cloned().collect()
}

/// Who holds a name a line is said under, as one reading of the
/// presences held here has it, by the rule an end leaves a line by
/// ([`End::said_by_anothers`]): what a node asks of a line a client
/// says before it keeps it, so its answer and its links judge the
/// name alike.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Holder {
    /// A session of this machine answers to it.
    Here,
    /// Only sessions of other machines hold it
    /// ([`held_elsewhere_alone`]).
    Elsewhere,
    /// No session holds it: no presence held answers to it, or only
    /// those of other machines that hold it no longer.
    Nobody,
}

/// Who holds `name` as `reading` has it; none where the reading came
/// up short, which tells no more of a name than one that failed.
pub(crate) fn holder(reading: &Reading, name: &str) -> Option<Holder> {
    if !reading.whole || reading.left_out {
        return None;
    }
    if held_elsewhere_alone(reading).contains(&name.to_ascii_lowercase()) {
        return Some(Holder::Elsewhere);
    }
    let here = (reading.presences.iter())
        .any(|presence| presence.elsewhere.is_none() && answers_to(presence, name));
    Some(if here { Holder::Here } else { Holder::Nobody })
}

/// The sessions of this machine that answer to `name`, as `reading`
/// has them, each by its id: those a node asks its judge of what
/// leaves of, for a line said under the name ([`Holder::Here`]).
pub(crate) fn answering_here<'a>(reading: &'a Reading, name: &str) -> Vec<&'a str> {
    (reading.presences.iter())
        .filter(|presence| presence.elsewhere.is_none() && answers_to(presence, name))
        .map(|presence| presence.session.as_str())
        .collect()
}

/// Whether `presence` holds `name`, one it answers to, by its own
/// word and what the store keeps of it: its id for as long as the
/// store keeps it standing ([`kept_standing`]), another name while
/// it stands ([`stands`]). A store reads each presence it holds as
/// another machine's as living for as long as it holds it, so such
/// a session is kept standing, and holds its id, until its presence
/// is let go. It is [`holds_name`] less how long its
/// machine has been out of reach, which each end reads of its own
/// links: an end that says a line can't read it for the end it says
/// to, and one that weighed its own would say a line again, at each
/// opening of a link, to an end that refuses it.
///
/// [`holds_name`]: crate::link::presence::heard::names::holds_name
pub(in crate::link) fn holds_by_its_word(presence: &store::Presence, name: &str) -> bool {
    if name.eq_ignore_ascii_case(&presence.session) {
        kept_standing(presence)
    } else {
        stands(presence)
    }
}

impl<S: Store> End<S> {
    /// Whether `body`, kept here with no word of a link it was heard
    /// over, was said under a name a session of another machine
    /// holds and none of this machine's answers to, as the presences
    /// held here say ([`held_elsewhere_alone`]), read once for the
    /// lines sent together and kept in `left`. On 11 December 2026 a
    /// room refused about 110 lines in one burst that a room beside it
    /// said as its own, each as one a session living elsewhere
    /// answers to, and wrote nothing back; the one read on the
    /// sayer was kept there with no word of a link, as rooms of an
    /// older build kept such lines on 8 December, and each opening
    /// of the two rooms' link said it again. Such a line
    /// is its sender's machine's to say, as a day's reading leaves it
    /// ([`Self::its_own_between`]), so an end that passes on no word
    /// it heard is said none of them, and one yet to settle what it
    /// passes on holds each back until it has. A line that names no
    /// sender is this machine's own, and so is one whose sender a
    /// session here answers to as well, or no presence held at all,
    /// or none on another machine that holds the name still: the end
    /// it goes to refuses a line only for a session that holds its
    /// name ([`Self::speaks_as`]), so one whose every other answerer
    /// ended was left, as this rule was first written, to a machine
    /// with no session to say it (KP0L6A's row, 6f6327c4).
    /// A reading that came up short tells no more of a sender than
    /// one that failed, so it judges none and each goes as before.
    pub(super) fn said_by_anothers(&self, body: &Value, left: &mut LeftToTheirs) -> bool {
        let Some(from) = body.get("from").and_then(Value::as_str) else {
            return false;
        };
        let names = left.names.get_or_insert_with(|| {
            let reading = self.store.reading();
            if reading.whole && !reading.left_out {
                held_elsewhere_alone(&reading)
            } else {
                Arc::default()
            }
        });
        names.contains(&from.to_ascii_lowercase())
    }

    /// Says how many lines one sending left to the machines their
    /// senders live on ([`Self::said_by_anothers`]), and the first of
    /// them, where it left any. Each is left once a link while its
    /// id is noted, so a link says of each once, and again only of
    /// one that changes after the link forgot its id, as it does
    /// one sent over a week before or that says no time; a sending
    /// whose write fails says none, and the link after it says of
    /// them.
    pub(super) fn says_left(&self, left: &LeftToTheirs) {
        let Some((id, from)) = &left.first else {
            return;
        };
        said!(
            "{} said {} none of {} lines kept here with no word of a link they were heard \
             over: only sessions of other machines answer to the names they were said under, \
             as the presences held here say, so each is its sender's machine's to say; the \
             first is {} as {}",
            self.here,
            self.other,
            left.many,
            id_said(id),
            cut(from)
        );
    }
}

#[cfg(test)]
mod tests {
    use std::borrow::Borrow;
    use std::sync::Arc;

    use serde_json::json;

    use super::*;
    use crate::store::Presence;

    /// A presence of `session`, living, as `machine` said it, or this
    /// machine's own where it names none.
    fn presence(session: &str, machine: Option<&str>) -> Presence {
        Presence {
            session: session.to_owned(),
            body: Arc::new(json!({ "session": session })),
            elsewhere: machine.map(str::to_owned),
            lives: true,
            unreachable_since: None,
        }
    }

    /// The names `said`, each owned, as a set.
    fn names_of(said: &[&str]) -> BTreeSet<String> {
        said.iter().map(|&name| name.to_owned()).collect()
    }

    // Proves the names only other machines' sessions hold are made
    // once for a reading, whoever judges by them after: a node's
    // links each send a line a session here said, and each judged
    // every presence held for it, one after another on the node's one
    // thread. Each asking is read as the set it borrows, so the case
    // asks only whether the two were given one set. The next
    // reading's names are made of its own presences.
    #[test]
    fn the_names_held_elsewhere_alone_are_made_once_for_all_that_judge_by_a_reading() {
        let first = Reading::new(vec![presence("k1", Some("kestrel")), presence("s1", None)]);

        let (one, other) = (held_elsewhere_alone(&first), held_elsewhere_alone(&first));
        let (made, given): (&BTreeSet<String>, &BTreeSet<String>) = (one.borrow(), other.borrow());

        assert_eq!(
            made,
            &names_of(&["k1"]),
            "only the session kestrel said holds a name no session here answers to"
        );
        assert!(
            std::ptr::eq(made, given),
            "two judged by one reading and each was made a set of the names held elsewhere \
             alone, where the second is given the set the first was made"
        );

        let next = Reading::new(vec![
            presence("k1", Some("kestrel")),
            presence("s1", None),
            presence("t1", Some("tern")),
        ]);
        let moved = held_elsewhere_alone(&next);
        let moved: &BTreeSet<String> = moved.borrow();
        assert_eq!(
            moved,
            &names_of(&["k1", "t1"]),
            "the next reading's names are made of its own presences, so they hold the \
             session tern said since"
        );
    }

    // Pins who holds a name as one reading of presence has it, which
    // a node asks of a line a client says: only a living session of
    // another machine, a session here whoever else lists the name, or
    // nobody, where no presence answers to it or the one that does
    // lives no more on another machine; and that a reading that came
    // up short, or left a file out, says nothing of any name.
    #[test]
    fn who_holds_a_name_is_here_elsewhere_or_nobody_and_unsaid_by_a_reading_short() {
        let listing = |session: &str, machine: Option<&str>| Presence {
            body: Arc::new(json!({ "session": session, "addresses": ["ab12cd"] })),
            ..presence(session, machine)
        };
        let presences = || {
            vec![
                presence("k1", Some("kestrel")),
                presence("s1", None),
                listing("k2", Some("kestrel")),
                listing("s2", None),
                Presence {
                    lives: false,
                    ..presence("g1", Some("tern"))
                },
            ]
        };

        let whole = Reading::new(presences());
        let held = ["K1", "s1", "AB12CD", "g1", "n1"].map(|name| holder(&whole, name));

        assert_eq!(
            held,
            [
                Some(Holder::Elsewhere),
                Some(Holder::Here),
                Some(Holder::Here),
                Some(Holder::Nobody),
                Some(Holder::Nobody)
            ],
            "a name is held elsewhere by a living session of another machine alone, here \
             by a session of this one whoever else lists it, and by nobody else"
        );

        let short = Reading::short(presences());
        let left_out = Reading {
            left_out: true,
            ..Reading::new(presences())
        };
        assert_eq!(
            [holder(&short, "k1"), holder(&left_out, "k1")],
            [None, None],
            "a reading that came up short, or left a file out, says who holds no name"
        );
    }
}
