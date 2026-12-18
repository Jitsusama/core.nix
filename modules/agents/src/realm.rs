//! The realm as the mycelium's places read it in one making: what every
//! source last said, what the rows are made knowing, and each cell
//! judged once by the one rule of standing (standing.rs). Every place
//! made in a making reads the same judgement, so a count on one row can
//! never disagree with the rows it steps in to.

use std::cell::OnceCell;
use std::collections::{HashMap, HashSet};
use std::time::Instant;

use crate::address::capitals;
use crate::answered::{Answer, Waiting};
use crate::called::Called;
use crate::cell_spend;
use crate::desk::Desk;
use crate::inputs::Inputs;
use crate::mycelium::Part;
use crate::row::Known;
use crate::session::Session;
use crate::standing::{self, Beside, Standing, Stands, Stuck, stood};
use crate::survey::Hold;
use crate::uses::{self, Uses};

/// A cell: a session as the node tells of it, and how it stands.
#[derive(Clone, Copy)]
pub struct Cell<'a> {
    pub session: Session<'a>,
    pub stands: Standing,
}

/// What a place is made from.
pub struct Realm<'a> {
    /// What every source last said.
    pub inputs: &'a Inputs,
    /// What the rows are made knowing beyond a session's own record.
    pub known: &'a Known<'a>,
    /// The moment it's judged at, in milliseconds.
    pub now_ms: i64,
    /// When it was made, by the clock a reading's age is judged on, so
    /// every place made of it judges one reading the same.
    made: Instant,
    /// What this desk alone knows: the cells he starred and was with.
    pub desk: &'a Desk,
    /// The realm's name, as its node's socket is named, or "" on a
    /// machine that runs no node.
    pub named: &'a str,
    cells: Vec<Cell<'a>>,
    /// The node's carries that failed, which a cell may be stuck on.
    failed: Vec<&'a serde_json::Value>,
    /// What live cells answered of his talks, read or not, each while
    /// its talk is its cell's newest (answered.rs). Read from the talks
    /// when first asked for, so a place that says no answer reads none.
    answers: OnceCell<Vec<Answer>>,
    /// His talks to live cells still on their way to an answer, read
    /// as the answers are.
    waiting: OnceCell<Vec<Waiting>>,
    /// The sessions the spend watch is trusted to have left out for
    /// having spent nothing, by pi's id (`cell_spend.rs`'s `quiet`):
    /// read of every cell when first asked for, so a list of a
    /// thousand rows reads it once. Each id is kept as its own text:
    /// a cell that borrows the realm's would make the realm invariant,
    /// and no reader could pass it a cell of a shorter borrow.
    quiet: OnceCell<HashSet<String>>,
    /// The top's seven parts (mycelium.rs), made when first asked for,
    /// so the top's rows, Home's row and each part's drawer made in one
    /// making read the realm for them once between them.
    top: OnceCell<Vec<Part>>,
    /// What each machine is said as (called.rs), read of them all when
    /// first asked for.
    called: OnceCell<Called>,
    /// Landed's records, read when a page first lists a thing's
    /// landings: every page and drawer made of one realm lists from the
    /// one reading.
    landed: OnceCell<std::sync::Arc<Vec<serde_json::Value>>>,
    /// Where each cell is in `cells`, by each address it goes by in
    /// capitals, so a network of a thousand cells finds each at once.
    found: HashMap<String, usize>,
}

/// The desk of a realm made with none: it knows of no cell.
static NO_DESK: Desk = Desk::new();

impl<'a> Realm<'a> {
    /// The realm as `inputs` holds it, judged knowing `known` at `now_ms`
    /// (`Inputs::knowing` hands both).
    pub fn of(inputs: &'a Inputs, known: &'a Known<'a>, now_ms: i64) -> Self {
        let failed = standing::failed(inputs.carries.records().map(|(_, carry)| carry));
        let beside = Beside {
            now_ms,
            failed: &failed,
        };
        let mut cells: Vec<Cell<'a>> = inputs
            .sessions
            .records()
            .map(|(_, record)| Session(record))
            // A record that says no address is no cell: nothing keys
            // it, so its row would be a step in to no place.
            .filter(|session| !session.address().is_empty())
            .map(|session| Cell {
                session,
                stands: stood(
                    session,
                    known.joel_can,
                    known.jobs,
                    (known.put_off)(session),
                    &beside,
                ),
            })
            .collect();
        // Stable, so cells standing alike keep the node's order until a
        // list orders them further by what it shows.
        cells.sort_by_key(|cell| cell.stands);
        // The first kept, so a live cell is found before an ended one
        // that went by the same address; and each by its own address
        // before any by one it only lists after, which is a weaker
        // claim and may be another cell's own (session.rs).
        let mut found = HashMap::new();
        for (at, cell) in cells.iter().enumerate() {
            found.entry(capitals(cell.session.address())).or_insert(at);
        }
        for (at, cell) in cells.iter().enumerate() {
            for address in cell.session.addresses() {
                found.entry(capitals(address)).or_insert(at);
            }
        }
        Self {
            inputs,
            known,
            now_ms,
            made: Instant::now(),
            desk: &NO_DESK,
            named: "",
            cells,
            failed,
            answers: OnceCell::new(),
            waiting: OnceCell::new(),
            quiet: OnceCell::new(),
            top: OnceCell::new(),
            called: OnceCell::new(),
            landed: OnceCell::new(),
            found,
        }
    }

    /// Landed's records as this realm reads them, once for all it
    /// makes (`its_landings.rs`).
    pub fn landed(&self) -> std::sync::Arc<Vec<serde_json::Value>> {
        let landed = self.landed.get_or_init(|| self.inputs.landed().0);
        std::sync::Arc::clone(landed)
    }

    /// What the machine going by `name` is said as: the name its node
    /// says a person can say, where that names it alone (called.rs).
    pub fn called<'n>(&'n self, name: &'n str) -> &'n str {
        self.names().said(name)
    }

    /// What the machine going by `name` is called, said so or not,
    /// which a cell on it is found by: "" where it is called nothing
    /// but its whole name.
    pub fn goes_by(&self, name: &str) -> &str {
        self.names().goes_by(name).unwrap_or_default()
    }

    fn names(&self) -> &Called {
        self.called.get_or_init(|| self.inputs.called())
    }

    /// What the cell at `address` answered of his newest talk to it,
    /// read or not, or none.
    pub fn answer(&self, address: &str) -> Option<&Answer> {
        self.answers().iter().find(|one| one.address == address)
    }

    /// The top's parts, which `make` makes the first time they are
    /// asked for and nothing makes again while this realm stands.
    pub fn top(&self, make: impl FnOnce() -> Vec<Part>) -> &[Part] {
        self.top.get_or_init(make)
    }

    /// Every answer the realm holds, read from the talks once.
    fn answers(&self) -> &[Answer] {
        self.answers.get_or_init(|| self.inputs.answers())
    }

    /// His newest talk to the cell at `address` while it is still on
    /// its way to an answer, which its row and its drawer say the stage
    /// of, or none.
    pub fn waiting(&self, address: &str) -> Option<&Waiting> {
        let waiting = self.waiting.get_or_init(|| self.inputs.waiting());
        waiting.iter().find(|one| one.address == address)
    }

    /// Whether the session pi calls `id` is one the spend watch is
    /// trusted to have left out for having spent nothing: what a
    /// cell's page, its row and its drawer each read a day the watch
    /// says nothing of by.
    pub fn quiet(&self, id: &str) -> bool {
        let read = || cell_spend::quiet(self).into_iter().map(str::to_owned);
        self.quiet.get_or_init(|| read().collect()).contains(id)
    }

    /// Its answer where he hasn't read it, which its row says and its
    /// drawer leads with.
    pub fn unread(&self, address: &str) -> Option<&Answer> {
        self.answer(address).filter(|one| !one.read)
    }

    /// The answers he hasn't read, the newest first, one with no time
    /// last: what Home counts and Lately leads with. A time is the
    /// answering session's own word, so one stamped ahead of now leads
    /// the others until he reads it, and no longer: nothing here could
    /// tell a fast clock from an answer just given.
    pub fn unread_all(&self) -> Vec<&Answer> {
        let mut unread: Vec<&Answer> = self.answers().iter().filter(|one| !one.read).collect();
        unread.sort_by_key(|one| std::cmp::Reverse(one.at));
        unread
    }

    /// The same realm as `desk` knows it.
    #[must_use]
    pub fn at(self, desk: &'a Desk) -> Self {
        Self { desk, ..self }
    }

    /// The same realm, going by `named`.
    #[must_use]
    pub fn named(self, named: &'a str) -> Self {
        Self { named, ..self }
    }

    /// Every cell the node holds, ended ones too, in the order of the
    /// standings.
    pub fn cells(&self) -> &[Cell<'a>] {
        &self.cells
    }

    /// The cells standing as `stands`.
    pub fn standing(&self, stands: Standing) -> impl Iterator<Item = &Cell<'a>> {
        self.cells.iter().filter(move |cell| cell.stands == stands)
    }

    /// What holds `cell` stuck, as the rule that judged it read it, or
    /// none: what its row notes and since when.
    pub fn stuck(&self, cell: &Cell<'a>) -> Option<Stuck<'_>> {
        let beside = Beside {
            now_ms: self.now_ms,
            failed: &self.failed,
        };
        standing::stuck(cell.session, &beside)
    }

    /// Whether `cell` asks something of Joel that he put off, so it
    /// stands as it would wanting nothing while its ask still waits.
    pub fn put_off(&self, cell: &Cell<'a>) -> bool {
        let (can, jobs) = (self.known.joel_can, self.known.jobs);
        (self.known.put_off)(cell.session)
            && cell.session.stands_to_joel(can, jobs) == Stands::Needs
    }

    /// The cells that haven't ended, which every count of the live is of.
    pub fn live(&self) -> impl Iterator<Item = &Cell<'a>> {
        self.cells.iter().filter(|cell| cell.stands.lives())
    }

    /// What can be said of what `cell` uses of its machine, as its own
    /// machine's node last said it (uses.rs): the one reading every
    /// place that says it reads.
    pub fn uses(&self, cell: &Cell) -> Uses {
        let measured = &self.inputs.measured;
        // One ended shares no process any more.
        let shares = || uses::sharing(cell.session, self.live().map(|cell| cell.session));
        let mac = || (measured.here()).is_some_and(|here| here["system"] == "macos");
        (measured.uses).of(cell.session, shares, mac, self.made)
    }

    /// What `cell` holds of its machine, processors busy and memory,
    /// as the places sum it, where a reading says both.
    pub fn hold(&self, cell: &Cell) -> Option<Hold> {
        self.uses(cell).hold()
    }

    /// Since when the node hasn't answered, in the wall's milliseconds,
    /// while it doesn't: what it last said still stands in every place,
    /// and each head says beside its line that it is old (page.rs's
    /// `hushed`).
    pub fn away(&self) -> Option<i64> {
        self.inputs.measured.away
    }

    /// The cell that goes by `address`, a live one before an ended one.
    /// No address is no cell's: a session that says none is in the
    /// realm, and a record naming nobody would else be matched to it.
    pub fn cell(&self, address: &str) -> Option<&Cell<'a>> {
        let named = Some(capitals(address)).filter(|address| !address.is_empty())?;
        self.found.get(&named).and_then(|at| self.cells.get(*at))
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use serde_json::json;

    use super::*;

    /// Inputs holding these session records, each `(id, record)`.
    pub fn holding(sessions: &[(&str, serde_json::Value)]) -> Inputs {
        let mut inputs = Inputs::default();
        let records: Vec<_> = sessions
            .iter()
            .map(|(id, record)| {
                let mut record = record.clone();
                record["key"] = json!(format!("session:{id}"));
                record
            })
            .collect();
        inputs.sessions.took(&json!({ "records": records }));
        inputs
    }

    #[test]
    fn no_cell_goes_by_no_address() {
        let inputs = crate::contract::inputs_but(|realm| {
            let skiff = &mut realm["session"]["s-skif01"];
            skiff["presence"]["addresses"] = json!([]);
            skiff["address"] = json!("");
        });
        inputs.knowing(0, |known| {
            let realm = Realm::of(&inputs, known, crate::contract::now_ms());
            let skiff = (realm.cells().iter()).any(|cell| cell.session.id() == "s-skif01");
            assert!(
                !skiff,
                "a session that says no address is no cell of the realm"
            );
            assert!(
                realm.cell("").is_none(),
                "and asking by no address finds no cell"
            );
        });
    }

    #[test]
    fn every_cell_is_judged_once_and_kept_in_the_order_of_the_standings() {
        let live = |presence: serde_json::Value| {
            let mut record = json!({"standing": "running", "state": "idle", "here": true});
            record["presence"] = presence;
            record
        };
        let inputs = holding(&[
            (
                "s-a",
                json!({"standing": "closed", "presence": {"addresses": ["ENDED1"]}}),
            ),
            ("s-b", live(json!({"addresses": ["QUIET1"], "busy": false}))),
            ("s-c", live(json!({"addresses": ["MOVES1"], "busy": true}))),
            (
                "s-d",
                live(json!({"addresses": ["NEEDS1"], "wants": {"kind": "approval"}})),
            ),
            (
                "s-e",
                live(json!({"addresses": ["NEEDS2", "MOVES1"], "wants": {"kind": "approval"}})),
            ),
        ]);
        inputs.knowing(0, |known| {
            let realm = Realm::of(&inputs, known, 0);
            let said: Vec<&str> = realm.cells().iter().map(|cell| cell.stands.id()).collect();
            assert_eq!(
                said,
                ["needs", "needs", "moving", "quiet", "ended"],
                "the cells, ended ones too, in the order of the standings"
            );
            assert_eq!(realm.live().count(), 4, "an ended cell isn't live");
            assert_eq!(
                realm.cell("MOVES1").map(|cell| cell.stands),
                Some(Standing::Moving),
                "a cell is found by its own address, ahead of one that lists it after its own"
            );
            assert_eq!(realm.standing(Standing::Quiet).count(), 1);
        });
    }
}
