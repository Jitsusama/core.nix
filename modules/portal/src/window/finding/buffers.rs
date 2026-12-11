//! The window's buffers, as his editor's: the cells he opened, which
//! the commands that list buffers and go from one to another list
//! and go between (`crate::buffers`), apart from the list of every
//! cell, which is the portal's `:Explore` and is where a cell is
//! opened from. `:e` opens any cell by what it goes by, as it opens
//! any file; `:b` takes a buffer alone.

use std::collections::HashMap;
use std::io::Write;

use serde_json::Value;
use terminal_kit::layout::cut;

use super::{NAMED, OFFERED};
use crate::buffers::{self, Became, Buffers, Was};
use crate::cells::{self, Cell, Standing};
use crate::finder::{self, Found, Lists};
use crate::modes::{Does, Mode, Step};
use crate::reach::Asked;
use crate::window::{By, Window};

/// What a cell's place among those that fit what was said goes by:
/// its address, the address its session began as, its whole name,
/// its name's start, then its name's inside, as `:b` takes a buffer's
/// name before a part of one, and a start before an inside.
fn rank(cell: &Cell, said: &str) -> Option<u8> {
    let sought = said.to_lowercase();
    let name = cell.name.to_lowercase();
    if cell.address.eq_ignore_ascii_case(said) {
        Some(0)
    } else if cell.was_present_as(said) {
        Some(1)
    } else if name == sought {
        Some(2)
    } else if name.starts_with(&sought) {
        Some(3)
    } else if name.contains(&sought) {
        Some(4)
    } else {
        None
    }
}

/// The cells of `among` that what was said names best: every one of
/// the best rank any of them has.
fn meant<'a>(among: &'a [Cell], said: &str) -> Vec<&'a Cell> {
    let ranked: Vec<(u8, &Cell)> = among
        .iter()
        .filter_map(|cell| Some((rank(cell, said)?, cell)))
        .collect();
    let best = ranked.iter().map(|(rank, _)| *rank).min();
    let fits = ranked.iter().filter(|(rank, _)| Some(*rank) == best);
    fits.map(|(_, cell)| *cell).collect()
}

/// How long after the node answers again a cell it doesn't hold may
/// only be one it has yet to hear of, in seconds: its links to other
/// machines form over the first minutes, two of them on 10 December
/// 2026, and until they have it holds no cell of theirs.
const LINKING: i64 = 300;

/// What the node says became of a session, from its record cut to
/// how it stands (`node::states`), with the machine it runs on: its
/// id, then that it ended, as of when its record last changed, or
/// that its machine isn't reached, since when the node says, or
/// neither where it lives yet. None for a record that is no
/// session's, or one that says an end or a machine out of reach at
/// no time that can be read, which is as a session not listed.
fn became(record: &Value) -> Option<(String, (Option<Became>, String))> {
    let text = |field: &str| record.get(field).and_then(Value::as_str);
    let id = text("key")?.strip_prefix("session:")?;
    let changed = || cells::seconds(text("at")?);
    let became = match text("state") {
        Some("ended") => Some(Became::Ended(changed()?)),
        Some("unreachable") => {
            // The node says since when in thousandths of a second.
            let since = record.pointer("/presence/unreachableSince");
            let since = since.and_then(Value::as_i64).map(|since| since / 1000);
            Some(Became::Unreached(since.or_else(changed)?))
        }
        _ => None,
    };
    let machine = text("machine").unwrap_or_default().to_owned();
    Some((id.to_owned(), (became, machine)))
}

/// The number a figure names, where what was said is figures alone:
/// a buffer's number to his hands, and never a part of a name.
fn figure(said: &str) -> Option<u32> {
    let figures = !said.is_empty() && said.bytes().all(|byte| byte.is_ascii_digit());
    // One past any number given names no buffer, as none so long does.
    figures.then(|| said.parse().unwrap_or(u32::MAX))
}

impl<Out: Write> Window<Out> {
    /// Does what a key or a command asked of the buffers, or of the
    /// cells a buffer is made from.
    pub(in crate::window) fn buffer(&mut self, does: Does) {
        match does {
            Does::Along { back } => self.along(back),
            Does::Edge { last } => self.edge(last),
            Does::Named(said) => self.named(&said),
            Does::Numbered(number) => self.numbered(number),
            Does::Edit(said) => self.edits(&said),
            Does::Delete(said) => self.deletes(&said),
            Does::Buffers => self.lists_buffers(),
            Does::Browse => self.browses(),
            Does::Complete { said, back, every } => self.completes(&said, back, every),
            Does::Sprout { words, place } => self.sprouts(words, place),
            Does::Places { typed, back } => self.places(typed, back),
            // Every other is done where the keys are heard, and
            // never comes here.
            _ => {}
        }
    }

    /// Takes up the buffers the realm's last window kept, each one,
    /// whether the node holds a cell for it or not, and lists the
    /// cell this window opens on among them: the last of them where
    /// it wasn't one already, as a file his editor is started on
    /// joins the buffers it kept. The cell before this one is the
    /// one that window left him to go back to, where it's a buffer
    /// the node holds still: so Ctrl+^ in a window just opened is
    /// the cell he was last in, as it would be had the last window
    /// stayed.
    pub(in crate::window) fn takes_up_buffers(&mut self) {
        self.buffers = Buffers::kept(self.where_he_was.beside("buffers"));
        self.buffers.opened(&self.cell.address);
        self.buffer_opened();
        let left = self.where_he_was.beside("alternate");
        let before = buffers::before(left.as_deref(), &self.cell.address);
        let listed = before.filter(|address| self.buffers.number(address).is_some());
        self.before = listed.and_then(|address| cells::at(&self.held, &address));
        self.keeps_the_cell_before();
    }

    /// Notes what the node says of each buffer's cell at each thing
    /// it says, so a buffer the node lets go still says what it was
    /// (`crate::buffers`). Asked before the node is said to answer
    /// again: one that was silent until now is noted as just back.
    pub(in crate::window) fn buffers_heard(&mut self) {
        if !self.answering {
            self.buffers.came_back((self.clock)());
        }
        self.follows_sessions();
        self.notes_buffers();
        self.asks_what_became(false);
        self.opens_wanted();
    }

    /// Whether a cell the node doesn't hold may only be yet to come
    /// up: while the node is silent, and for five minutes after it
    /// answers again, as its sessions and its links to other
    /// machines come back to it.
    fn coming_up(&self) -> bool {
        let now = (self.clock)();
        let lately = |back: i64| now - back < LINKING;
        !self.answering || self.buffers.back().is_some_and(lately)
    }

    /// What a buffer goes by on the line: what its cell was last
    /// called, cut to fit, or its address where nothing is
    /// remembered of it.
    fn called(&self, address: &str) -> String {
        let name = self.buffers.was(address).map(|was| was.name.as_str());
        cut(
            name.filter(|name| !name.is_empty()).unwrap_or(address),
            NAMED,
        )
    }

    /// Opens the buffer he asked for before its cell was up, once
    /// the node holds it, as a cell he started opens once it's here
    /// (sprouting.rs): by itself only while he is where he asked
    /// from with the keys the window's, nothing selected and no
    /// other cell being opened, and else said by the number that
    /// opens it, so nothing moves under his hands, as one is that
    /// comes up only once the node has been back five minutes. One
    /// still not up by then, as far as the node has said, is waited
    /// for no more, and the line says why it has no cell.
    fn opens_wanted(&mut self) {
        let Some((address, from)) = self.buffers.wanted() else {
            return;
        };
        let (address, from) = (address.to_owned(), from.to_owned());
        let Some(cell) = cells::at(&self.held, &address) else {
            if !self.coming_up() {
                self.buffers.unwants();
                if let Some([none, why]) = self.no_cell(&address) {
                    self.notes(&[&none, &why]);
                }
            }
            return;
        };
        self.buffers.unwants();
        if cell.address == self.cell.address {
            return;
        }
        let his = matches!(self.modes.mode, Mode::Normal | Mode::Listed(_));
        let stayed = self.cell.address == from && self.modes.selects().is_none();
        if his && stayed && self.opening.is_none() && self.coming_up() {
            self.ask_to_open(cell, By::Back);
        } else {
            // A cell may say no name: its address is what it goes by.
            let name = if cell.name.is_empty() {
                &address
            } else {
                &cell.name
            };
            let up = format!("{} is up", cut(name, NAMED));
            let number = self.buffers.number(&address).unwrap_or_default();
            self.notes(&[&up, &format!(":b {number} opens it")]);
        }
    }

    /// Asks the node what became of the sessions of the buffers it
    /// holds no cell for, where that isn't known as of now: as which
    /// those are changes, each ten minutes while there are any, and
    /// once a minute as he comes to their list, where he `looked`.
    /// Asked on a thread of its own, so neither the lines nor the
    /// waits give way to it.
    fn asks_what_became(&mut self, looked: bool) {
        if self.buffers.asks((self.clock)(), looked) {
            // A thread that has gone leaves what was last said.
            let _ = self.states.send(Asked::States);
        }
    }

    /// Takes the node's answer: its sessions, each with how it
    /// stands, by which a buffer with no cell says that its session
    /// ended apart from that its machine isn't reached. A node that
    /// didn't say leaves what it last said.
    pub(in crate::window) fn buffers_states(&mut self, sessions: Option<Vec<Value>>) {
        let Some(sessions) = sessions else { return };
        let said: HashMap<String, _> = sessions.iter().filter_map(became).collect();
        let now = (self.clock)();
        self.buffers.told(|session| said.get(session).cloned(), now);
    }

    /// Notes what the node says of the buffers as a cell comes to
    /// be one, the window's first or one he opened, so it says what
    /// it was though the node lets it go before saying anything
    /// more. What a silent node last said is no word on what cells
    /// there are now, and is noted as nothing.
    pub(in crate::window) fn buffer_opened(&mut self) {
        if self.answering {
            self.notes_buffers();
        }
    }

    /// Notes what each buffer's cell is called, its quest and its
    /// session, where the node holds it, as of now.
    fn notes_buffers(&mut self) {
        let now = (self.clock)();
        let held = &self.held;
        let says = |address: &str| {
            let cell = cells::at(held, address)?;
            Some(Was {
                name: cell.name,
                quest: cell.quest,
                session: cell.session,
                ..Was::default()
            })
        };
        self.buffers.heard(says, now);
    }

    /// Why the node holds no cell for the buffer at `address`, as
    /// far as the window knows, in the few words a row ends in; none
    /// where it holds one, or nothing is known. A silent node says
    /// nothing of what cells there are. One that says what became
    /// of the buffer's session is taken at its word: it ended, or
    /// its machine isn't reached, which he can't tell apart by one
    /// word for both. Else one back from a silence
    /// under five minutes may only be yet to hear of the cell, as
    /// every cell of another machine is until its link forms; else
    /// the cell is gone since a window watched the node let it go,
    /// or where none did was last seen when one last saw it held.
    fn unheld(&self, address: &str) -> Option<String> {
        if cells::at(&self.held, address).is_some() {
            return None;
        }
        if !self.answering {
            return Some("node silent".to_owned());
        }
        let now = (self.clock)();
        let was = self.buffers.was(address);
        match was.and_then(|was| was.became) {
            Some(Became::Ended(at)) => {
                return Some(format!("ended {}", cells::span(now - at)));
            }
            Some(Became::Unreached(since)) => {
                return Some(format!("not reached {}", cells::span(now - since)));
            }
            None => {}
        }
        let back = self.buffers.back().map(|back| now - back);
        if let Some(back) = back.filter(|back| *back < LINKING) {
            return Some(format!("node back {}", cells::span(back)));
        }
        let was = was?;
        let gone = was.gone.map(|at| format!("gone {}", cells::span(now - at)));
        let seen = || Some(format!("last seen {}", cells::span(now - was.seen?)));
        gone.or_else(seen)
    }

    /// What the row of each buffer the node holds no cell for says
    /// of why, by its address, where the list of buffers floats.
    pub(in crate::window) fn unheld_rows(&self) -> Vec<(String, String)> {
        if self.finding.lists != Lists::Buffers {
            return Vec::new();
        }
        let why = |address: &str| Some((address.to_owned(), self.unheld(address)?));
        self.buffers.addresses().filter_map(why).collect()
    }

    /// Keeps the cell shown and the one shown before it for the
    /// realm's next window to go back by.
    pub(in crate::window) fn keeps_the_cell_before(&self) {
        let file = self.where_he_was.beside("alternate");
        let before = self.before.as_ref().map(|cell| cell.address.as_str());
        buffers::shows(file.as_deref(), &self.cell.address, before);
    }

    /// The buffer on the chosen row of the list of buffers, where
    /// that's the list floating: once none floats, what a finder
    /// held is forgotten (`settled`), its list and rows with it.
    fn chosen_buffer(&self) -> Option<String> {
        let floats = self.finding.lists == Lists::Buffers;
        let chosen = self.finding.found.get(self.finding.choice.at());
        let cell = chosen.filter(|_| floats)?.cell()?;
        Some(cell.address.clone())
    }

    /// The buffers the node holds a cell for, in the order of their
    /// numbers.
    pub(super) fn buffered(&self) -> Vec<Cell> {
        let listed = self.buffers.addresses();
        listed
            .filter_map(|address| cells::at(&self.held, address))
            .collect()
    }

    /// Every buffer, in the order of their numbers, as `:ls` lists
    /// them: one the node holds no cell for stands under what its
    /// cell was last called, so he needn't remember what an address
    /// stood for, as a buffer his editor lists and hasn't read in is
    /// listed by its file's name still; one no window ever saw held
    /// is called gone. It has no session to watch. It's found again
    /// as what the node says of it once the node holds it.
    fn listed(&self) -> Vec<Cell> {
        let gone = |address: &str| {
            let was = self.buffers.was(address);
            let name = was.map(|was| was.name.clone());
            Cell {
                address: address.to_owned(),
                name: name
                    .filter(|name| !name.is_empty())
                    .unwrap_or_else(|| "gone".to_owned()),
                session: String::new(),
                standing: Standing::Unsaid,
                quest: was.map(|was| was.quest.clone()).unwrap_or_default(),
            }
        };
        let held = |address| cells::at(&self.held, address).unwrap_or_else(|| gone(address));
        self.buffers.addresses().map(held).collect()
    }

    /// The buffers a name said to a command is sought among: each by
    /// what `:ls` lists it as, so one the node holds no cell for is
    /// named by what it was called, which is all he has of it, and
    /// one nothing is remembered of by its address alone.
    fn nameable(&self) -> Vec<Cell> {
        let called = |address: &str| {
            self.buffers
                .was(address)
                .is_some_and(|was| !was.name.is_empty())
        };
        let known =
            |cell: &Cell| cells::at(&self.held, &cell.address).is_some() || called(&cell.address);
        self.listed().into_iter().filter(known).collect()
    }

    /// The buffers that answer what's typed over their list, in the
    /// order of their numbers, as `:ls` lists them: no turn a cell
    /// takes moves one, so a number is where his eye left it.
    pub(super) fn buffers_answering(&self, typed: &str) -> Vec<Found> {
        let buffered = self.listed();
        let answering = finder::matching(&buffered, typed, &self.finding.order);
        let answers = |cell: &Cell| answering.iter().any(|found| found.address == cell.address);
        let listed = buffered.into_iter().filter(answers);
        listed.map(Found::Cell).collect()
    }

    /// What `:ls` says before each buffer's name, by its address.
    pub(super) fn numbered_rows(&self) -> Vec<(String, String)> {
        if self.finding.lists != Lists::Buffers {
            return Vec::new();
        }
        let shown = &self.cell.address;
        let before = self.before.as_ref().map(|cell| cell.address.as_str());
        let says = |address: &str| {
            let loaded = cells::at(&self.held, address).is_some();
            let said = self.buffers.says(address, (shown, before), loaded)?;
            Some((address.to_owned(), said))
        };
        self.buffers.addresses().filter_map(says).collect()
    }

    /// Floats the finder on the buffers, as `:ls` lists them in his
    /// editor: the choice on the one shown, the keys the list's own,
    /// in the place of whatever list was floating.
    fn lists_buffers(&mut self) {
        // A silent node is asked nothing.
        if self.answering {
            self.asks_what_became(true);
        }
        self.finding.lists = Lists::Buffers;
        self.finding.repicks = None;
        self.choose(Step::Shown);
    }

    /// Floats the finder on every cell the node holds, as `:Explore`
    /// lists a folder in his editor: the choice on the cell shown,
    /// the keys the list's own. Moving through it makes no cell a
    /// buffer; Return on one opens it, and so does.
    fn browses(&mut self) {
        self.finding.lists = Lists::Cells;
        self.finding.repicks = None;
        self.choose(Step::Shown);
    }

    /// Opens the buffer after the one shown, or the one before, round
    /// to the other end, as `:bn` and `:bp` go round his buffers by
    /// their numbers. A buffer whose cell the node has let go is
    /// passed over. Run again with nothing else of his done between,
    /// it goes on from a buffer that couldn't be opened, so that one
    /// keeps him from none past it. The keys stay the window's, as
    /// his editor's mode is kept from one buffer to the next.
    fn along(&mut self, back: bool) {
        // What the leader's n couldn't open is no place of this
        // command's to go on from: he is still on the cell shown.
        if self.by != By::Along {
            self.passed.clear();
        }
        let round = self.buffers.round(&self.cell.address, back);
        let next = round
            .into_iter()
            .filter(|address| !self.passed.iter().any(|passed| passed == address))
            .find_map(|address| cells::at(&self.held, address));
        // With none of the others up, the next of them is waited
        // for where it may only be yet to come up.
        let round = self.buffers.round(&self.cell.address, back);
        let waited = round.first().filter(|_| next.is_none() && self.coming_up());
        let waited = waited.map(|address| (*address).to_owned());
        if let Some([waits, opens]) = waited.and_then(|address| self.no_cell(&address)) {
            self.opens_none(&[&waits, &opens]);
            return;
        }
        match next {
            Some(cell) => self.ask_to_open(cell, By::Along),
            // What a silent node last said is no word on what cells
            // there are now.
            None if !self.answering => {
                self.opens_none(&["no word of the cells", "the node isn't answering"]);
            }
            None if self.passed.is_empty() => {
                self.opens_none(&["no other buffer", ":e opens a cell"]);
            }
            None => self.opens_none(&["can't open any other buffer"]),
        }
    }

    /// Opens the first buffer, or the last, as `:bf` and `:bl` do.
    fn edge(&mut self, last: bool) {
        let mut buffered = self.buffered();
        let cell = if last {
            buffered.pop()
        } else {
            buffered.into_iter().next()
        };
        match cell {
            Some(cell) => self.turns_to(cell),
            None => self.opens_none(&["no buffer", ":e opens a cell"]),
        }
    }

    /// Opens a cell he named, where it isn't the one shown already,
    /// as `:b` of the buffer he's in stays in it; over a list that
    /// is to leave the list for it, as his editor leaves one for the
    /// buffer it was listed over. The keys stay the window's.
    fn turns_to(&mut self, cell: Cell) {
        if cell.address != self.cell.address {
            self.ask_to_open(cell, By::Back);
        } else if self.sought().is_some() {
            self.modes.stand(&[]);
            self.modes.note = None;
        }
    }

    /// Opens the buffer of a number, as `:b 3` and `3 Ctrl+^` do; a
    /// number no buffer has is said in his editor's words for it, and
    /// one the node holds no cell for is said by what it was called
    /// and why there is none, or gone where nothing is known of it.
    fn numbered(&mut self, number: u32) {
        let Some(address) = self.buffers.numbered(number).map(str::to_owned) else {
            let none = format!("buffer {number} does not exist");
            self.opens_none(&[&none, ":ls lists them"]);
            return;
        };
        if let Some(cell) = cells::at(&self.held, &address) {
            self.turns_to(cell);
            return;
        }
        match self.no_cell(&address) {
            Some([none, why]) => self.opens_none(&[&none, &why]),
            None => self.opens_none(&[&format!("gone: {address}")]),
        }
    }

    /// What the line says of a buffer the node holds no cell for,
    /// asked for by any key: what it was called, and why there is
    /// no cell. None where nothing is known of it but its address.
    /// One that may only be yet to come up is remembered as wanted
    /// and said so, by its address where that is all that's known:
    /// the window opens it once the node holds it. Since it
    /// remembers, it is for a key of his that asks for the buffer
    /// and never for drawing a row.
    pub(in crate::window) fn no_cell(&mut self, address: &str) -> Option<[String; 2]> {
        if self.coming_up() && self.buffers.number(address).is_some() {
            let from = self.cell.address.clone();
            self.buffers.wants(address, &from);
            let waits = format!("{} isn't up yet", self.called(address));
            return Some([waits, "opens when it is".to_owned()]);
        }
        let was = self.buffers.was(address)?;
        let name = cut(&was.name, NAMED);
        let why = self.unheld(address)?;
        // A machine not reached is named, since which it is says
        // whether it's one he expects away.
        let away = matches!(was.became, Some(Became::Unreached(_))) && self.answering;
        let why = if away && !was.machine.is_empty() {
            format!("{why} on {}", was.machine)
        } else {
            why
        };
        (!name.is_empty()).then_some([format!("no cell: {name}"), why])
    }

    /// Opens the buffer a command named: the one of the number said,
    /// or the one at the address said, whatever its case, or else the
    /// one called what was said, or else the one buffer whose name
    /// starts with it, or else the one whose name holds it, as `:b`
    /// takes a buffer's number, its name, or a part of its name no
    /// other has. What names no buffer, or more than one, is said so
    /// and opens nothing: a cell that is no buffer is `:e`'s to open.
    fn named(&mut self, said: &str) {
        if let Some(number) = figure(said) {
            self.numbered(number);
            return;
        }
        // The address a buffer is listed under names it as its
        // number does, so no name that holds an address is opened
        // for the buffer at it.
        let listed = |address: &&str| address.eq_ignore_ascii_case(said);
        let listed = self.buffers.addresses().find(listed);
        if let Some(number) = listed.and_then(|address| self.buffers.number(address)) {
            self.numbered(number);
            return;
        }
        let buffered = self.nameable();
        let said_short = cut(said, NAMED);
        match meant(&buffered, said).as_slice() {
            [] if !self.answering => {
                self.opens_none(&["no word of the cells", "the node isn't answering"]);
            }
            [] => {
                let none = format!("no buffer matches {said_short}");
                self.opens_none(&[&none, ":e opens any cell"]);
            }
            // By its number, so one with no cell says why, or is
            // waited for, as it is by any other key. Each of these
            // is listed; were one not, no number is said to exist.
            [cell] => {
                let number = self.buffers.number(&cell.address);
                self.numbered(number.unwrap_or_default());
            }
            _ => {
                let many = format!("more than one buffer matches {said_short}");
                self.opens_none(&[&many, ":ls lists them"]);
            }
        }
    }

    /// Opens the cell a command named, a buffer or not, as `:e` opens
    /// any file: the one at the address said, or the one cell what
    /// was said names best. What names no cell, or more than one, is
    /// said so and opens nothing.
    fn edits(&mut self, said: &str) {
        let all = cells::sessions(&self.held);
        let said_short = cut(said, NAMED);
        match meant(&all, said).as_slice() {
            // What a silent node last said is no word on what cells
            // there are now.
            [] if !self.answering => {
                self.opens_none(&["no word of the cells", "the node isn't answering"]);
            }
            [] => self.opens_none(&[&format!("no cell matches {said_short}")]),
            [cell] => self.turns_to((*cell).clone()),
            _ => {
                let many = format!("more than one cell matches {said_short}");
                self.opens_none(&[&many, ":Ex lists them"]);
            }
        }
    }

    /// Takes a buffer off the list and leaves its cell running, as
    /// `:bd` leaves a file on the disk: the one of the number or the
    /// name said, or where nothing is said the one on the chosen row
    /// of the list of buffers, as a command named over a list is the
    /// list's, or else the one shown.
    fn deletes(&mut self, said: &str) {
        if let Some(address) = self.deleted(said) {
            self.unlists(&address);
        }
    }

    /// Takes the buffers on rows of their list off it, as `dd`
    /// deletes a line of a buffer and `d` the lines selected: the
    /// chosen row and those after it that make `count`, or the rows
    /// `V` selected. Nothing is asked first, since nothing is lost:
    /// each cell runs on, and `:e` or the list of every cell opens it
    /// again.
    pub(super) fn unlists_rows(&mut self, count: u32) {
        let taken = self.rows_taken(count);
        let cells = taken.map_or_else(Vec::new, |rows| self.cells_on(rows));
        if let [cell] = cells.as_slice() {
            self.unlists(&cell.address);
            return;
        }
        let shown = self.cell.address.clone();
        let others = cells.iter().filter(|cell| cell.address != shown);
        let others: Vec<&Cell> = others.collect();
        // Said before any is taken off: whether a cell of theirs
        // runs on, which none the node holds no cell for does.
        let runs = cells
            .iter()
            .any(|cell| cells::at(&self.held, &cell.address).is_some());
        let unlisted = |cell: &&&Cell| self.buffers.deleted(&cell.address).is_some();
        let mut deleted = others.iter().filter(unlisted).count();
        if others.len() < cells.len() {
            // The one shown goes last, so the window turns to a
            // buffer that is still one.
            self.unlists(&shown);
            deleted += 1;
        }
        self.found_again();
        if deleted == 0 {
            self.notes(&["no buffer on this row"]);
        } else if runs {
            let deleted = format!("{deleted} buffers deleted");
            self.notes(&[&deleted, "their cells run on"]);
        } else {
            self.notes(&[&format!("{deleted} buffers deleted")]);
        }
    }

    /// Takes the buffer at an address off the list. Where it was the
    /// one shown the window goes to the buffer shown before it, or
    /// else the first of the others, as his editor shows another
    /// buffer in its place; with no other, the cell stays shown and
    /// is a buffer no more. What it says, it says with the keys left
    /// whose they are, so over the list of buffers the list stays
    /// up, a buffer the fewer.
    fn unlists(&mut self, address: &str) {
        let Some(number) = self.buffers.deleted(address) else {
            let unlisted = format!("no buffer: {}", cut(&self.cell.name, NAMED));
            self.notes(&[&unlisted, ":ls lists them"]);
            return;
        };
        self.found_again();
        let deleted = format!("buffer {number} deleted");
        if address != self.cell.address {
            // Nothing runs on that the node holds no cell for.
            if cells::at(&self.held, address).is_some() {
                self.notes(&[&deleted, "its cell runs on"]);
            } else {
                self.notes(&[&deleted]);
            }
            return;
        }
        let listed = |cell: &&Cell| self.buffers.number(&cell.address).is_some();
        let before = self.before.as_ref().filter(listed);
        let before = before.and_then(|cell| cells::at(&self.held, &cell.address));
        match before.or_else(|| self.buffered().into_iter().next()) {
            Some(cell) => self.ask_to_open(cell, By::Back),
            None => self.notes(&[&deleted, "no other buffer to show"]),
        }
    }

    /// Says a note on the line and leaves the keys whose they are.
    pub(super) fn notes(&mut self, note: &[&str]) {
        let parts = note.iter().map(|part| (*part).to_owned());
        self.modes.note = Some(parts.collect());
    }

    /// The address of the buffer `:bd` was said of, or none once the
    /// line has said why it names none.
    fn deleted(&mut self, said: &str) -> Option<String> {
        if said.is_empty() {
            let chosen = self.chosen_buffer();
            return Some(chosen.unwrap_or_else(|| self.cell.address.clone()));
        }
        if let Some(number) = figure(said) {
            let address = self.buffers.numbered(number).map(str::to_owned);
            if address.is_none() {
                let none = format!("buffer {number} does not exist");
                self.notes(&[&none, ":ls lists them"]);
            }
            return address;
        }
        // A buffer whose cell the node let go is still his to take
        // off, by the address it is listed under.
        let gone = self.buffers.addresses();
        let gone = gone.filter(|address| address.eq_ignore_ascii_case(said));
        if let Some(address) = gone.map(str::to_owned).next() {
            return Some(address);
        }
        let buffered = self.nameable();
        let said_short = cut(said, NAMED);
        match meant(&buffered, said).as_slice() {
            [cell] => return Some(cell.address.clone()),
            [] => self.notes(&[&format!("no buffer matches {said_short}")]),
            _ => {
                let many = format!("more than one buffer matches {said_short}");
                self.notes(&[&many, ":ls lists them"]);
            }
        }
        None
    }

    /// Offers the command line what could finish the name after its
    /// command: the buffers for `:b` and `:bd`, by number, as Tab
    /// after `:b` goes through his buffers, and for `:e` every cell
    /// as the list of them has it (`finder::place`). Those whose
    /// address starts with what was said come first, then those whose
    /// name starts with it, then those whose name holds it, as his
    /// editor's Tab takes a name's start before its inside, each lot
    /// in its list's order as it stands when Tab is first pressed:
    /// the line holds them from then, so going through them moves
    /// none. So Tab's first is the cell Return alone would open
    /// wherever that's one cell, and no name that holds an address
    /// comes before the cell at it.
    fn completes(&mut self, said: &str, back: bool, every: bool) {
        let among = if every {
            finder::matching(&cells::sessions(&self.held), "", &self.order)
        } else {
            self.nameable()
        };
        let sought = said.to_lowercase();
        let rank = |cell: &Cell| {
            let name = cell.name.to_lowercase();
            if cell.address.to_lowercase().starts_with(&sought) {
                Some(0)
            } else if name.starts_with(&sought) {
                Some(1)
            } else if name.contains(&sought) {
                Some(2)
            } else {
                None
            }
        };
        let mut fitting: Vec<(u8, &Cell)> = among
            .iter()
            .filter_map(|cell| Some((rank(cell)?, cell)))
            .collect();
        // Each lot keeps the list's order: this sort moves no two of
        // one rank past each other.
        fitting.sort_by_key(|(rank, _)| *rank);
        if fitting.is_empty() {
            let what = if every { "cell" } else { "buffer" };
            // What a silent node last said is no word on what cells
            // there are now.
            self.modes.note = Some(if self.answering {
                vec![format!("no {what} matches {}", cut(said, NAMED))]
            } else {
                let silent = ["no word of the cells", "the node isn't answering"];
                silent.map(str::to_owned).to_vec()
            });
        }
        let offered = fitting
            .iter()
            .map(|(_, cell)| (cell.address.clone(), cut(&cell.name, OFFERED)))
            .collect();
        self.modes.offered(offered, back);
    }
}
