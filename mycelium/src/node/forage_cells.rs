//! The cells of a machine that work on a quest, each with what its
//! forage is made of ([`forage::Cell`]), made of the sessions a node
//! holds and of its book of starts, and kept while neither moved in
//! anything a cell is made of.
//!
//! The forages' keeper asks for them each time a session says a
//! word, several times a second on a machine at rest, and nearly
//! every such word is one no cell is made of. Making them anew at
//! each asking stood in 112 of the 5,843 samples a minute's profile
//! took of a laptop's node at rest.
//!
//! What a cell is made of is told by construction and not by a list
//! beside the code. The cells are made of [`Read`]s, all this file
//! reads of a session, and never of the sessions; and the cells kept
//! stand while the book's reading is the very one they were made of
//! and each session reads as it did. So a word a cell comes to be
//! made of is first a field of [`Read`], which the standing compares.

use std::sync::{Arc, Mutex, PoisonError};

use serde_json::Value;

use super::{Inner, hub, starts};
use crate::forage;
use crate::record::Session;

/// All that the cells are made of, of one session.
#[derive(Debug, PartialEq)]
struct Read<'a> {
    machine: &'a str,
    id: &'a str,
    address: &'a str,
    held: Option<&'a str>,
    quest: Option<&'a str>,
    orchestrated_by: Option<&'a str>,
    /// Whether it lives ([`crate::state::lives`]), which makes it
    /// one of a quest's double.
    lives: bool,
    /// Whether it is a holder ([`hub::holds`]), which a double's
    /// holder is picked by.
    holds: bool,
    lineage: &'a Value,
    serves: &'a Value,
    relies: &'a Value,
}

impl<'a> Read<'a> {
    fn of(session: &'a Session) -> Self {
        let presence = &session.presence;
        Self {
            machine: &session.machine,
            id: &session.id,
            address: &session.address,
            held: session.held.as_deref(),
            quest: session.quest.as_deref(),
            orchestrated_by: session.orchestrated_by.as_deref(),
            lives: crate::state::lives(session),
            holds: hub::holds(session),
            lineage: &presence["lineage"],
            serves: &presence["serves"],
            relies: &presence["relies"],
        }
    }
}

/// The cells last made, with what they were made of.
#[derive(Debug)]
struct Made {
    machine: String,
    /// The book's reading, held to no claim, as the book handed it
    /// out.
    booked: starts::Starters,
    sessions: Vec<Arc<Session>>,
    cells: Arc<Vec<forage::Cell>>,
}

impl Made {
    /// Whether the cells made stand for `machine`, `booked` and
    /// `sessions`: the reading is the very one they were made of,
    /// and each session is the very one, or reads as it did.
    fn stands(&self, machine: &str, booked: &starts::Starters, sessions: &[Arc<Session>]) -> bool {
        let as_read = |(was, is): (&Arc<Session>, &Arc<Session>)| {
            Arc::ptr_eq(was, is) || Read::of(was) == Read::of(is)
        };
        self.machine == machine
            && self.booked.is(booked)
            && self.sessions.len() == sessions.len()
            && self.sessions.iter().zip(sessions).all(as_read)
    }
}

/// The cells a node last made for its forages, until they are made
/// anew.
#[derive(Debug, Default)]
pub(super) struct Kept(Mutex<Option<Made>>);

/// The cells of `machine` that work on a quest, each with what its forage
/// is made of, ordered by address. A cell was started by the cell this
/// node's book of `starts` says asked for its hold, by the session that
/// claimed the asker as it started it or, of a start relayed here, by
/// the cell its line keeps as asking ([`starts::Starts::said`]), else
/// by the orchestrator its presence names, and the forage says which. It split from and into the
/// cells its presence names, and serves and relies on the needs it lists,
/// each kept only where it reads. It names the other living sessions of
/// its quest, of any machine, and the one whose forage says the quest's
/// purpose in its place where another holds it ([`hub::doubles`]). They
/// are the cells made at the asking before where nothing they are made
/// of moved since, and no copy of them.
pub(super) fn forage_cells(
    inner: &Inner,
    machine: &str,
    starts: &starts::Starts,
) -> Arc<Vec<forage::Cell>> {
    let sessions = inner.state.shared_sessions();
    let booked = starts.starters();
    let mut kept = (inner.forage_cells.0.lock()).unwrap_or_else(PoisonError::into_inner);
    if let Some(made) = kept.as_mut()
        && made.stands(machine, &booked, &sessions)
    {
        // The sessions asked of now take the place of those alike,
        // so the next asking knows most by where they are held and
        // reads none, and none replaced is held on to.
        made.sessions = sessions;
        return Arc::clone(&made.cells);
    }
    let read: Vec<Read<'_>> = sessions.iter().map(|session| Read::of(session)).collect();
    let cells = Arc::new(made(&read, machine, &booked, starts.said()));
    drop(read);
    *kept = Some(Made {
        machine: machine.to_owned(),
        booked,
        sessions,
        cells: Arc::clone(&cells),
    });
    cells
}

/// The cells of `machine` among `sessions`, by the book's reading
/// `booked`, each naming the starter `said` says of its hold. Which
/// of a quest's sessions holds its purpose is judged by `booked`
/// alone: `said` names, past those, a cell another machine's node
/// said asked, which nothing weighs.
fn made(
    sessions: &[Read<'_>],
    machine: &str,
    booked: &starts::Starters,
    said: starts::Said,
) -> Vec<forage::Cell> {
    // The book names a hold's starter only where one living session
    // claims it, as each reader of it that judges an end or a
    // reopening does.
    let claims = || {
        sessions
            .iter()
            .filter_map(|one| Some((one.machine, one.held?)))
    };
    let starters = booked.clone().but_shared(claims());
    let said = said.but_shared(claims());
    let started = |one: &Read<'_>| one.held.and_then(|held| starters.of(one.machine, held));
    let named = |one: &Read<'_>| one.held.and_then(|held| said.of(one.machine, held));
    // Judged of every session held, whatever machine runs it, so a
    // cell here is told of its double elsewhere, and the one the book
    // started holds the quest's purpose. Only a living one is of a
    // double: one parked or ended keeps its own purpose and names
    // none.
    let working = sessions.iter().filter(|one| one.lives).filter_map(|one| {
        Some(hub::Working {
            quest: one.quest?,
            machine: one.machine,
            id: one.id,
            address: one.address,
            booked: started(one).is_some(),
            holds: one.holds,
        })
    });
    let doubled = hub::doubles(working);
    let mut cells: Vec<forage::Cell> = sessions
        .iter()
        .filter(|one| one.machine == machine)
        .filter_map(|one| {
            let started = named(one).map(str::to_owned);
            let split_from = one.lineage["split_from"]
                .as_str()
                .filter(|address| forage::is_address(address))
                .map(str::to_owned);
            let quest = one.quest?.to_owned();
            let double = doubled
                .get(&quest)
                .filter(|double| double.ids.iter().any(|id| id == one.id));
            Some(forage::Cell {
                doubles: double
                    .map(|double| double.others(one.id))
                    .unwrap_or_default(),
                borrows: double
                    .filter(|double| double.holder != one.id)
                    .map(|double| double.holder_address.clone()),
                quest,
                address: one.address.to_owned(),
                session: one.id.to_owned(),
                started_by_book: started.is_some(),
                started_by: started.or_else(|| {
                    let by = one.orchestrated_by;
                    by.filter(|address| forage::is_address(address))
                        .map(str::to_owned)
                }),
                split_from,
                split_into: forage::addresses(&one.lineage["split_into"]),
                serves: forage::joins(one.serves),
                relies: forage::joins(one.relies),
            })
        })
        .collect();
    cells.sort_by(|one, other| one.address.cmp(&other.address));
    cells
}
