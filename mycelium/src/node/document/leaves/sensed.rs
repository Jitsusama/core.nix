//! Whether a worker machine may be told of a unit its source says
//! stays on this machine
//! ([`Sources::stays`](crate::sense::Sources::stays)), as that the
//! person typed a line to a session here: the judge asked of a
//! sense ([`Road::Sense`]).
//!
//! Such a unit names a session by its address, the part after the
//! word that stays, and a line of it says when the person typed to
//! that session and how long the line was, never a word of it. That
//! is no word the session wrote, but it is a fact of a session this
//! node keeps, and a node keeps sessions that are none of its
//! realm's work, a person's own among them. So the line is told a
//! worker only where the session is shown to be the realm's work,
//! as its words would be sent ([`Shared::shown_to_leave`]).
//!
//! An address is the end of a session's id, so two sessions may go
//! by one, and a unit may name an address no session of this
//! machine goes by: a line is told only where a session goes by its
//! address and each that does is shown. On a machine made to work
//! nothing is asked, as of a carry
//! ([`Shared::session_may_be_carried`]).
//!
//! The answers are read before the node's tray is locked, of every
//! session of this machine at once ([`Shared::staying_judged`]),
//! and live the one telling they are read for, so the judge is
//! asked anew at each. Those a line was held to are kept by their
//! day and said in the log once the tray is let go
//! ([`Shared::staying_said`]), once a day for each session and
//! answer, naming the first worker that asked.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use super::{Road, Stays};
use crate::node::Shared;
use crate::node::document::judged::{self, Shown};
use crate::record::own_address;
use crate::sense::Unit;
use crate::store::Store;

/// What the judge answered of one session: its id, and how it is
/// shown to be the realm's work or why it is not.
type Answered = (String, Result<Shown, Stays>);

/// What the judge answers of each session of this machine, for one
/// telling of a worker machine, by the address a unit that stays
/// names a session by.
#[derive(Debug)]
pub(in crate::node) struct Staying {
    /// Each session's answer, by its address in capitals. None on
    /// a machine made to work, where nothing is asked and every
    /// line is told.
    by: Option<BTreeMap<String, Vec<Answered>>>,
    /// The addresses a line was held to this telling.
    asked: RefCell<BTreeSet<String>>,
}

impl Staying {
    /// Whether a line of `unit`, one that stays, is told the worker
    /// machine: its second part is an address a session of this
    /// machine goes by, and each that does is shown to be the
    /// realm's work. A unit of any other shape names no session,
    /// so nothing shows it.
    pub(in crate::node) fn leaves(&self, unit: &Unit) -> bool {
        let Some(by) = &self.by else {
            return true;
        };
        let [_, address] = unit.parts() else {
            return false;
        };
        self.asked.borrow_mut().insert(address.clone());
        by.get(address)
            .is_some_and(|each| each.iter().all(|(_, answered)| answered.is_ok()))
    }
}

impl<S: Store> Shared<S> {
    /// What the judge answers of each session of this machine
    /// ([`Self::shown_to_leave`]), by the address a unit names it
    /// by ([`own_address`]): read now, for one telling of a worker
    /// machine. Nothing is read where `reached` says the ask
    /// reaches no unit that stays, and nothing is asked on a
    /// machine made to work ([`Self::is_made`]).
    pub(in crate::node) fn staying_judged(&self, reached: bool) -> Staying {
        let by = (!self.is_made()).then(|| {
            let mut by: BTreeMap<String, Vec<Answered>> = BTreeMap::new();
            let here = if reached {
                self.sessions_here()
            } else {
                Vec::new()
            };
            for id in here {
                let answered = self.shown_to_leave(&id);
                let address = own_address(&id).to_ascii_uppercase();
                by.entry(address).or_default().push((id, answered));
            }
            by
        });
        let asked = RefCell::default();
        Staying { by, asked }
    }

    /// The id of each session this node's record lists on this
    /// machine.
    fn sessions_here(&self) -> Vec<String> {
        let node = self.lock();
        let here = (node.state.each_session()).filter(|one| one.machine == self.machine);
        here.map(|one| one.id.clone()).collect()
    }

    /// Keeps what `staying` answered of each address a line was held
    /// to as `machine` was told, as a line of the day's record, and
    /// says it in the log: once a day for each session and answer,
    /// as a road's answer is ([`Self::judged_once`]), naming the
    /// first worker machine that asked. An address no session of
    /// this machine goes by is kept under no session.
    pub(in crate::node) fn staying_said(&self, machine: &str, staying: &Staying) {
        let Some(by) = &staying.by else {
            return;
        };
        let day = judged::day_of(jiff::Timestamp::now());
        let machine = machine.escape_debug();
        for address in staying.asked.take() {
            let each = by.get(&address).map(Vec::as_slice).unwrap_or_default();
            if each.is_empty() {
                let answer = Stays::NoQuest.name();
                let once = format!("{day} sense of {address}: {answer}");
                if self.untold.first(&once) {
                    said!(
                        "leaves: {machine} asked after the lines typed to {address}, an \
                         address no session of this machine goes by, so it is told nothing \
                         of them; said once a day"
                    );
                    self.keep_answer((Road::Sense, "", answer), None);
                }
            }
            for (session, answered) in each {
                let answer = answered.err().map_or(judged::MAY_LEAVE, Stays::name);
                let once = format!("{day} sense of session {session}: {answer}");
                if !self.untold.first(&once) {
                    continue;
                }
                match answered {
                    Ok(shown) => said!(
                        "leaves: that the person typed to session {session} may be told to \
                         {machine}, which senses it: {}; said once a day",
                        shown.why()
                    ),
                    Err(stays) => said!(
                        "leaves: that the person typed to session {session} isn't told to \
                         {machine}, which senses it: {}; said once a day",
                        stays.why()
                    ),
                }
                self.keep_answer((Road::Sense, session, answer), None);
            }
        }
    }
}
