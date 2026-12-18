//! Who started each session a node's book of starts names, and what
//! the newest start of each named of it, as the book is read for
//! them; and what a cell the book doesn't name a hold's starter is
//! told of who ends it; and the strictest fence the book says a hold
//! or a session began in; and which holds a machine keeps as
//! sprouted, and the lanes one cell sprouted from one hold, read
//! under a single hold of the book.

use std::collections::BTreeMap;
use std::sync::Arc;

use super::{Admitted, Book, Kept, Starts};
use crate::declared::Kind;
use crate::placement::FenceFrom;
use crate::wire::By;

#[cfg(test)]
thread_local! {
    /// How many times this thread took hold of a book of starts.
    pub(super) static BOOK_HELD: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[cfg(test)]
impl Starts {
    /// How many times this thread has taken hold of a book of starts,
    /// whichever book: a case counts what one ask costs by it.
    pub(in crate::node) fn held_by_this_thread() -> usize {
        BOOK_HELD.get()
    }
}

/// Who started each session a node's book of starts names, as
/// [`super::Starts::starters`] read it: the book's own reading,
/// shared with whoever else asked since a line last changed, and
/// copied only where a hold is taken from it ([`Self::but_shared`]).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Starters(pub(super) Arc<BTreeMap<(String, String), String>>);

/// A lane a cell sprouted, as the book's newest lines keep it
/// ([`Starts::sprouted_by`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SproutedLane {
    /// The machine its start landed on.
    pub machine: String,
    /// The hold it landed as there, the id its sprout was answered.
    pub held: String,
    /// The sessions that named that hold ([`Kept::session`]), by
    /// which the lane is found where a carry moved it.
    pub session: Vec<String>,
}

impl Starts {
    /// The lanes the cell `starter` sprouted from the hold `below`, as
    /// the book's newest lines say, each by its machine and its hold,
    /// in the order of their machines and then their holds: every
    /// hold they name it the starter of ([`Self::starters`]), in
    /// whatever case its letters are, and keep as sprouted from that
    /// hold ([`Self::sprouted`]), on the machine the newest start held
    /// so landed on ([`Self::landed_on`]), with the sessions that
    /// start's line keeps as naming its hold ([`Self::started`]).
    /// Read under one hold of the book, so a cell with many starts
    /// costs its node one reading of it, and what it is told is the
    /// book at one moment.
    #[must_use]
    pub fn sprouted_by(&self, starter: &str, below: &str) -> Vec<SproutedLane> {
        let book = self.lock();
        let starters = self.starters_held(&book);
        let mut sprouted: BTreeMap<&str, BTreeMap<String, String>> = BTreeMap::new();
        let mut lanes = Vec::new();
        for (machine, held) in starters.started_by(starter) {
            let from = sprouted
                .entry(machine)
                .or_insert_with(|| sprouted_on(&book, machine));
            let landed = book.newest_as(held).and_then(|one| one.machine.as_deref());
            if from.get(held).map(String::as_str) == Some(below) && landed == Some(machine) {
                let start = book.newest_on(machine, held);
                let start = start.filter(|one| one.refused.is_none());
                lanes.push(SproutedLane {
                    machine: machine.to_owned(),
                    held: held.to_owned(),
                    session: start.map(|one| one.session.clone()).unwrap_or_default(),
                });
            }
        }
        lanes
    }

    /// The session this node itself brought back in the hold `held`
    /// on `here`, as the newest start the book keeps landed so says:
    /// one it let go ahead that is its own return of a session
    /// ([`Kept::returns_by_the_node`]), a mark the node sets of the
    /// start it asks itself, after a boot or as a regrow asks, and
    /// never on an asker's word, with the session that start resumed.
    /// None for a hold any other start began, whatever session its
    /// words name.
    ///
    /// What it gives: which session stands in a hold is said by the
    /// node's own book, where a presence would say it of itself.
    #[must_use]
    pub fn returned_in(&self, held: &str, here: &str) -> Option<String> {
        let book = self.lock();
        let own = |one: &&Kept| one.refused.is_none() && one.returns_by_the_node();
        let start = book.newest_on(here, held).filter(own)?;
        start.resumes.clone()
    }
}

/// Each hold on `machine` that `book` keeps as sprouted below another,
/// as [`Starts::sprouted`] says it, of a book already held.
pub(super) fn sprouted_on(book: &Book, machine: &str) -> BTreeMap<String, String> {
    let mut sprouted = BTreeMap::new();
    for one in book.lines() {
        let Some(held) = one.held.as_ref().filter(|_| one.refused.is_none()) else {
            continue;
        };
        if one.machine.as_deref() != Some(machine) {
            continue;
        }
        match &one.sprouted_from {
            Some(parent) => sprouted.insert(held.clone(), parent.clone()),
            None => sprouted.remove(held),
        };
    }
    sprouted
}

impl Starters {
    /// The cell that started the session held as `held` on `machine`, if
    /// the book names one.
    #[must_use]
    pub fn of(&self, machine: &str, held: &str) -> Option<&str> {
        self.0
            .get(&(machine.to_owned(), held.to_owned()))
            .map(String::as_str)
    }

    /// The machine and the hold of each session these name `starter`
    /// the starter of, whatever case its letters are in, in the order
    /// of their machines and then their holds.
    pub fn started_by<'a>(&'a self, starter: &'a str) -> impl Iterator<Item = (&'a str, &'a str)> {
        (self.0.iter())
            .filter(move |(_, by)| by.eq_ignore_ascii_case(starter))
            .map(|((machine, held), _)| (machine.as_str(), held.as_str()))
    }

    /// Whether these are the very reading `other` is, and no copy of
    /// it: so whoever made something of a reading knows, reading no
    /// start, that it is still what the book says.
    #[must_use]
    pub fn is(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }

    /// These starters but for each hold that more than one of `claims`,
    /// each a living session's machine and hold, names, since the book
    /// can't say which of its claimants it started.
    #[must_use]
    pub fn but_shared<'a>(mut self, claims: impl IntoIterator<Item = (&'a str, &'a str)>) -> Self {
        unshared(&mut self.0, claims);
        self
    }

    /// What the cell `address` is told where it asks this node to end
    /// the session held as `held` on `machine` and the book doesn't
    /// name it that hold's starter: what the cell can do now, which is
    /// to tell the hold's session to end its own or to end the hypha,
    /// and that the person ends it too. The book names another or
    /// names none, and the cell is sent to no starter either way: it
    /// is never told which cell that is, and one that has ended, or
    /// whose hold two sessions claim, ends nothing. The words are the
    /// same of every such hold: a cell that isn't the starter is told
    /// nothing of who claims this one.
    /// `by_book` says no session shows the hold there, so where it is
    /// said to be is where the book says it was started, and the cell
    /// is sent to no session of it: there is none it could tell.
    #[must_use]
    pub fn names_another(
        &self,
        (machine, held): (&str, &str),
        address: &str,
        by_book: bool,
    ) -> String {
        let named = match self.of(machine, held) {
            Some(_) => format!("doesn't name {address} its starter"),
            None => "names no starter of it".to_owned(),
        };
        let stands = if by_book {
            format!("This node's book says {held} was started on {machine}, and {named}: ")
        } else {
            format!(
                "{held} is held on {machine}, and this node's book {named}: tell its session \
                 to end its own, or "
            )
        };
        format!("{stands}end the hypha, whose end ends its holds; the person ends it too")
    }
}

/// Who a node says started each session its book of starts keeps a
/// hold of, as [`super::Starts::said`] read it: the starter the book
/// names ([`Starters`]), and of a hold it names none of, the cell
/// its line keeps as asking a start relayed here
/// ([`Kept::relayed_for`]). That cell runs on the machine that
/// relayed the start and is that machine's node's word, so this
/// answers who is said and nothing else: it lists no cell's holds
/// and is no [`Starters`], which alone say whose end, return or
/// count a hold is. A carry's line keeps the cell said as the
/// starter its session leaves with, and the start that lands that
/// session names it among the [`Starters`] of the book it lands in.
#[derive(Debug, Clone, Default)]
pub struct Said(pub(super) Starters);

impl Said {
    /// The cell said to have started the session held as `held` on
    /// `machine`, if the book's line says one.
    #[must_use]
    pub fn of(&self, machine: &str, held: &str) -> Option<&str> {
        self.0.of(machine, held)
    }

    /// These but for each hold that more than one of `claims` names,
    /// as [`Starters::but_shared`] holds starters.
    #[must_use]
    pub fn but_shared<'a>(self, claims: impl IntoIterator<Item = (&'a str, &'a str)>) -> Self {
        Self(self.0.but_shared(claims))
    }
}

/// What the newest start of a session named of it, as its node's book
/// keeps it: what it is called on the map, whose work it does as its
/// asker said, and the quest its proven starter worked on.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Naming {
    /// What its cell is called in place of its window's name.
    pub title: Option<String>,
    /// The cell its asker named as owning the work.
    pub owner: Option<String>,
    /// The quest its starter worked on as it asked.
    pub quest: Option<String>,
    /// Who its asker said asked for its cell.
    pub made_by: Option<crate::wire::Maker>,
    /// Who the node that counted it found asking it, apart from what
    /// its asker said: this node's own judgement of a start it
    /// counted, and of one relayed here what its maker's node said.
    pub asked_by: Option<crate::wire::Maker>,
    /// Whether it is kept as a rehearsal's
    /// ([`super::Kept::rehearsal`]): what the session's row says
    /// of it, by this book alone.
    pub rehearsal: bool,
}

/// Who a node that judged a start's asker `by` at its own socket
/// found asking it: the person, or the cell `started_by` an agent's
/// start counted toward, where that could be an address
/// ([`crate::wire::Maker::fit`]); nobody for an agent's no session
/// claimed. A claim proves nothing, and the person is what a node
/// takes its asker for where nothing says otherwise, so this is a
/// reading to count and draw by and never a proof.
pub(in crate::node) fn found_asking(
    by: By,
    started_by: Option<&str>,
) -> Option<crate::wire::Maker> {
    use crate::wire::Maker;
    match (by, started_by) {
        (By::Person, _) => Some(Maker::Person),
        (By::Agent(_), Some(cell)) => Maker::Cell(cell.to_owned()).fit(),
        (By::Agent(_), None) => None,
    }
}

impl Admitted {
    /// `started`, what the start was answered, saying whether this
    /// node's book names no starter of it
    /// ([`crate::wire::Started::no_starter`]): an agent asked it at
    /// this node's own socket, no session is proved to have, and it
    /// brings none that left one behind. The book's own reading,
    /// whatever the machine that began it said. Of a start relayed
    /// here it leaves the word out, since the node that counted it
    /// reads its own book and says.
    #[must_use]
    pub fn says_its_starter(&self, mut started: crate::wire::Started) -> crate::wire::Started {
        let asked = &self.asked;
        let named = asked.started_by.is_some() || asked.left_started_by.is_some();
        let counted_here = asked.relayed_from.is_none();
        started.no_starter = counted_here && !named && asked.by != By::Person;
        started
    }
}

/// What each session a node's book of starts names, as
/// [`super::Starts::named`] read it, shared as [`Starters`] are.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Named(pub(super) Arc<BTreeMap<(String, String), Naming>>);

impl Named {
    /// What the start of the session held as `held` on `machine` named of
    /// it, if the book keeps anything.
    #[must_use]
    pub fn of(&self, machine: &str, held: &str) -> Option<&Naming> {
        self.0.get(&(machine.to_owned(), held.to_owned()))
    }

    /// These but for each hold that more than one of `claims` names, as
    /// [`Starters::but_shared`] holds starters, since the book can't say
    /// which of its claimants it started.
    #[must_use]
    pub fn but_shared<'a>(mut self, claims: impl IntoIterator<Item = (&'a str, &'a str)>) -> Self {
        unshared(&mut self.0, claims);
        self
    }
}

/// `booked` but for each hold that more than one of `claims`, each a
/// living session's machine and hold, names. The reading is the
/// book's own, which others hold too, so it is copied, and only
/// then, where it names such a hold: none is taken from the book's.
fn unshared<'a, V: Clone>(
    booked: &mut Arc<BTreeMap<(String, String), V>>,
    claims: impl IntoIterator<Item = (&'a str, &'a str)>,
) {
    let mut claimed: BTreeMap<(&str, &str), usize> = BTreeMap::new();
    for claim in claims {
        *claimed.entry(claim).or_default() += 1;
    }
    let shared: Vec<(String, String)> = (claimed.into_iter())
        .filter(|(_, claimants)| *claimants > 1)
        .map(|((machine, held), _)| (machine.to_owned(), held.to_owned()))
        .filter(|hold| booked.contains_key(hold))
        .collect();
    if shared.is_empty() {
        return;
    }
    let booked = Arc::make_mut(booked);
    for hold in &shared {
        booked.remove(hold);
    }
}

impl Kept {
    /// The fence the session it started was to run in, as the machine
    /// that took the start was told: its asker's own, which is none
    /// where the person asked it, or the one it declared where that
    /// is stricter. A declared fence this build couldn't read is none
    /// declared.
    pub(in crate::node::starts) fn began_in(&self) -> Kind {
        let asked = match self.by {
            By::Agent(kind) => kind,
            By::Person => Kind::None,
        };
        (self.declared).map_or(asked, |declared| asked.max(declared.kind.into()))
    }

    /// Whether its line says it began new work: it brought no
    /// session back ([`Kept::resumes`], [`Kept::reopens`]), has no
    /// arrival's shape ([`Kept::moved_here`]), and says nothing
    /// that has the book name no starter of it
    /// ([`Kept::says_no_starter`]). It reads the line's marks and
    /// no more.
    pub(in crate::node::starts) fn began_anew(&self) -> bool {
        let back = self.resumes.is_some() || self.reopens.is_some();
        !(back || self.moved_here() || self.says_no_starter())
    }

    /// Whether its line has an arrival's shape, a carried session
    /// landing here: [`Kept::arrives`], and on an older line
    /// [`Kept::carried`] or [`Kept::left_started_by`]. A carry
    /// moves a cell and asks for none, so whoever its line names
    /// asked for no cell by it.
    pub(in crate::node) fn moved_here(&self) -> bool {
        self.arrives || self.carried.is_some() || self.left_started_by.is_some()
    }

    /// The cell its line keeps as asking a start relayed here that
    /// began new work ([`Self::began_anew`]), where the line holds
    /// that word proven as what the session it began is told is
    /// ([`Self::asked_told_its_session`]): of its maker's relay the
    /// cell that node said asked, and of a worker beside's the cell
    /// alone, where a link's key proved the relay. None of a start
    /// asked here, of one the person asked, or of one that brought
    /// a session back or in, which asked for no cell.
    pub(in crate::node::starts) fn relayed_for(&self) -> Option<&String> {
        self.relayed_from.as_ref()?;
        match &self.asked_told_its_session()?.by {
            crate::wire::Maker::Cell(cell) if self.began_anew() => Some(cell),
            _ => None,
        }
    }

    /// What its line keeps of who asked that a record is drawn by
    /// and a session is told whole: all it keeps, but of a relay
    /// taken as an agent's. That line says which session asked on
    /// the relaying node's word, and of it the session the start
    /// began is told the cell alone ([`Self::asked_told_its_session`]).
    pub(in crate::node) fn asked_to_tell(&self) -> Option<&crate::wire::Asked> {
        let an_agents_relay = self.relayed_from.is_some() && self.by != By::Person;
        self.asked.as_ref().filter(|_| !an_agents_relay)
    }

    /// What its line keeps of who asked that the session its start
    /// began is told: what a record is drawn by
    /// ([`Self::asked_to_tell`]), and of a relay taken as an agent's
    /// what the line keeps where a link's key proved the relay as
    /// its own end's ([`Kept::relay_proven`]) and it names a cell
    /// and the session that asked. A node writes such a line only of
    /// a session it listed on the relaying machine, answering to
    /// that cell, as it counted the start; so the cell is the word
    /// of that machine's node, a worker beside, and never the
    /// person.
    pub(in crate::node) fn asked_told_its_session(&self) -> Option<&crate::wire::Asked> {
        let a_cells = |asked: &&crate::wire::Asked| {
            let named = matches!(asked.by, crate::wire::Maker::Cell(_));
            self.relay_proven && named && asked.asking_session.is_some()
        };
        self.asked_to_tell()
            .or_else(|| self.asked.as_ref().filter(a_cells))
    }
}

impl Starts {
    /// The machine other than `here` that the newest start the book
    /// keeps of the session `named` landed on, where it keeps one:
    /// `named` is the id of a session that named the start's hold,
    /// or the address the first of them went by. Each is that
    /// session's own word of itself, so it says where to ask after
    /// it and proves nothing of who is there.
    #[must_use]
    pub fn session_elsewhere(&self, named: &str, here: &str) -> Option<String> {
        let its = |one: &&Kept| {
            let first = one.first_session.as_ref();
            one.session.iter().any(|id| id == named)
                || first.is_some_and(|first| first.address.eq_ignore_ascii_case(named))
        };
        let book = self.lock();
        let newest = book.lines().filter(its).max_by_key(|one| one.at)?;
        newest.machine.clone().filter(|machine| machine != here)
    }

    /// The strictest fence of the starts the book holds that began as
    /// `held` on `machine`, and of those that began anywhere and say
    /// they brought `session` in or back, or keep it as one that
    /// named their hold ([`Kept::began_in`]): none
    /// where the book holds no such start. A start that failed or
    /// was refused began no hold, so it is none of them, whatever
    /// session it names. The strictest and not the newest: a session
    /// one of its starts began strict stays so, whatever a later one
    /// says.
    #[must_use]
    pub fn strictest(&self, machine: &str, held: &str, session: Option<&str>) -> Option<Kind> {
        let landed = |one: &Kept| {
            one.machine.as_deref() == Some(machine) && one.held.as_deref() == Some(held)
        };
        let brought = |one: &Kept| {
            let names = |named: Option<&str>| named.is_some() && named == session;
            let said = [&one.carried, &one.resumes, &one.reopens];
            let began = (one.session.iter()).any(|named| names(Some(named.as_str())));
            one.held.is_some() && (began || said.into_iter().any(|named| names(named.as_deref())))
        };
        let book = self.lock();
        book.lines()
            .filter(|one| landed(one) || brought(one))
            .map(Kept::began_in)
            .max()
    }

    /// The source of a fence somebody wrote down for `session`, where
    /// a start the book holds that began a hold on `machine` and
    /// brought the session in or back, or keeps it as one that named
    /// its hold, declared one: a hypha's README, or else a source
    /// this build doesn't know, which may be as much. A fence a
    /// spawn named is none, since an asker's harness says so of the
    /// one it lays by default too; and a start that failed or was
    /// refused began no hold.
    #[must_use]
    pub fn fence_written_of(&self, machine: &str, session: &str) -> Option<FenceFrom> {
        let its = |one: &&Kept| {
            let said = [&one.carried, &one.resumes, &one.reopens];
            let began = one.session.iter().any(|named| named == session);
            let named = said
                .into_iter()
                .any(|named| named.as_deref() == Some(session));
            one.machine.as_deref() == Some(machine) && one.held.is_some() && (began || named)
        };
        let written = |one: &Kept| match one.declared?.from {
            from @ (FenceFrom::Quest | FenceFrom::Unknown) => Some(from),
            FenceFrom::Spawn | FenceFrom::Default => None,
        };
        (self.lock().lines().filter(its).filter_map(written))
            .max_by_key(|from| *from == FenceFrom::Quest)
    }
}
