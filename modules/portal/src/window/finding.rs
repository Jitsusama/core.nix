//! The window's side of the finder: what it holds while one floats, the
//! node asked for the cell its choice rests on, and the cell chosen
//! opened in the window's place.

use std::io::{self, Write};
use std::time::Instant;

use crossterm::event::{Event, KeyCode, KeyEventKind};
use serde_json::Value;
use terminal_kit::layout::{cut, width};

use super::{By, Told, Window};
use crate::cell::Joined;
use crate::cells::{self, Cell, Order, Standing};
use crate::finder::{self, Choice, Found, Lists, Shows};
use crate::frame::{Caret, Frame};
use crate::modes::{Mode, Move, Step};
use crate::reach::Asked;

mod answers;
mod bringing;
mod ending;
mod levels;
mod rows;

/// What a window holds while its finder floats.
#[derive(Debug, Default)]
pub(super) struct Finding {
    /// Which list it shows: every cell as it floats, and another once
    /// he has gone out a level and in to it.
    lists: Lists,
    /// The quest whose cells it lists, by id and name, where it lists
    /// one's.
    quest: Option<(String, String)>,
    /// What was typed at each level out as he went in from it, the
    /// nearest last, which `-` goes out to.
    outer: Vec<String>,
    /// The node's sessions with the lines each keeps above its
    /// prompt, as it last listed them to this finder: what a search
    /// across the cells reads, kept through every level of it. None
    /// until it has listed them, which isn't that no cell says a
    /// thing.
    lines: Option<Vec<Value>>,
    /// The rows that answer what's typed, and how many the list holds
    /// with nothing typed.
    found: Vec<Found>,
    all: usize,
    /// When each cell had last taken a turn as the list was last laid
    /// for him, which is the order it keeps until he types: sixty cells
    /// take turns by the second, and a list laid again at each would
    /// move under his eye while he reads it. How a cell stands is read
    /// as the node says it now, so one that comes to need him moves up
    /// among those that do, placed there by the turn it had then, and
    /// one the node first names since, or that first says a turn, is
    /// placed as having said none. Since when each that needs him has
    /// is kept as the node last said it: a wait read after the list
    /// floated lays it again, as nothing else says where the cell
    /// that has waited longest is.
    order: Order,
    choice: Choice,
    /// The id of the session the node was last asked to watch, which
    /// is the chosen cell's: an answer that names another is of a
    /// session he no longer looks at.
    looked: Option<String>,
    /// That session by its id, once the node has said it.
    seen: Option<(String, Value)>,
    /// Whether the node gave nothing for that cell, which is asked for
    /// again when Joel next moves or types, and not as the node talks.
    unanswered: bool,
    /// The row a selection of rows began on, while one stands: kept
    /// as the choice is, by its row and not by where it stood, so a
    /// list the node lays again selects the rows he chose.
    picked: Option<Choice>,
    /// The first and last of the rows last copied, while they're lit.
    copied: Option<(usize, usize)>,
    /// What is held of cells he said to close (finding/ending.rs).
    ends: ending::Ends,
}

/// The most squares of a cell's name a note says, so the note's first
/// part fits a narrow line.
const NAMED: usize = 24;

/// The most squares of a cell's name the command line's right says
/// beside the address Tab wrote, where the name is the whole note.
const OFFERED: usize = 48;

/// The most squares the wait's note has for the awaited cell's name
/// and the chord that ends the wait together, so the whole note fits
/// the eighty squares a terminal opens at: the longer the chord the
/// terminal can deliver, the less of the name is said.
const AWAITED: usize = 30;

/// The most squares of a failure's own first words that stand as a
/// note's first part: what a line keeps when it sheds the rest.
const SHORT: usize = 40;

impl<Out: Write> Window<Out> {
    /// What's typed in the finder, while one floats: under a command
    /// line opened from its list it floats still.
    pub(super) fn sought(&self) -> Option<&str> {
        match &self.modes.mode {
            Mode::Find(typed) | Mode::Listed(typed) => Some(typed),
            _ => self.modes.under(),
        }
    }

    /// The cell the finder's choice rests on, where it rests on one.
    fn chosen(&self) -> Option<&Cell> {
        let chosen = self.finding.choice.row(&self.finding.found);
        chosen.and_then(Found::cell)
    }

    /// Moves the finder's choice, over what's now typed. A window with
    /// no room to float one says so and stands on the cell instead.
    pub(super) fn choose(&mut self, step: Step) {
        if !self.floats() {
            return;
        }
        // A list he moves along keeps its order under his hand; one
        // just floated or typed into is laid by the turns taken since.
        if matches!(step, Step::First | Step::Shown) {
            self.finding.order.clone_from(&self.order);
        }
        self.find();
        if std::mem::take(&mut self.finding.unanswered) {
            self.finding.looked = None;
        }
        let found = &self.finding.found;
        let choice = &mut self.finding.choice;
        match step {
            Step::First => choice.first(found),
            Step::By(rows) => choice.by(rows, found),
            Step::Shown => choice.rest_on(&self.cell.address, found),
            Step::Round(rows) => {
                // Every row answers what was typed, so going round an
                // end is said as his editor says a search went round.
                if choice.round(rows, found) {
                    let (hit, at) = if rows < 0 {
                        ("TOP", "BOTTOM")
                    } else {
                        ("BOTTOM", "TOP")
                    };
                    self.modes.note = Some(vec![format!("search hit {hit}, continuing at {at}")]);
                }
            }
            Step::Pages(halves) => {
                let page = finder::page(self.columns, self.rows.saturating_sub(1));
                let rows = (i32::from(page) * halves / 2).abs().max(1) * halves.signum();
                choice.by(rows, found);
            }
            Step::Row(nth) => {
                choice.first(found);
                choice.by(
                    i32::try_from(nth.saturating_sub(1)).unwrap_or(i32::MAX),
                    found,
                );
            }
        }
        self.look();
    }

    /// Whether the finder has room to float; where it hasn't, the keys
    /// go back to normal with a note to say why.
    pub(super) fn floats(&mut self) -> bool {
        if self.sought().is_none() {
            return false;
        }
        let fits = finder::fits(self.columns, self.rows.saturating_sub(1));
        if !fits {
            // The first part is all a narrow line has room to say.
            self.modes
                .stand(&["no room to find", "the window is too small"]);
        }
        fits
    }

    /// Keeps the choice on its cell as the node's cells change. What
    /// that cell keeps above its prompt is watched, so its record
    /// moving asks nothing; only where the cell comes to be another
    /// session is that one watched in the first's place, and where
    /// the cell goes and the choice rests on none, no session is.
    pub(super) fn found_again(&mut self) {
        if self.sought().is_none() {
            return;
        }
        self.find();
        self.finding.choice.settle(&self.finding.found);
        self.look();
    }

    /// Lays the list again by waits just read, where a finder floats,
    /// its choice staying on its cell.
    pub(super) fn laid_by_waits(&mut self) {
        self.finding.order.waits.clone_from(&self.order.waits);
        self.found_again();
    }

    /// Forgets what a finder held once none floats, so one floated
    /// again asks the node anew and shows nothing as old as the last.
    pub(super) fn settled(&mut self) {
        if self.sought().is_none() {
            self.forgets();
        }
    }

    /// Forgets what a finder held but the cells closed from it, which
    /// `u` brings back from any list of any finder floated here, and
    /// ends the watch of the session it looked at: with no list to
    /// show it beside, nobody reads it.
    fn forgets(&mut self) {
        if self.finding.looked.is_some() {
            // A thread that has gone watches nothing already.
            let _ = self.looks.send(None);
        }
        let shut = std::mem::take(&mut self.finding.ends.shut);
        self.finding = Finding::default();
        self.finding.ends.shut = shut;
    }

    /// Whether a key or a paste is nobody's. While a cell is being
    /// opened each is but Escape: what's typed ahead of the node's
    /// answer was meant for neither the cell being left nor one not
    /// yet read, so it reaches neither, and asks nothing new.
    /// Otherwise it's the key that gave a cell the keys or asked for
    /// one, still held, or what's typed on from before the answer.
    /// And each is nobody's that is typed at a cell he didn't name
    /// before it has drawn anything, however long that takes: the
    /// typing is counted as begun again at each, so it is nobody's to
    /// its end. Once he takes the keys from that cell they are his.
    pub(super) fn nobody_s(&mut self, event: &Event, at: Instant) -> bool {
        if self.unread && matches!(event, Event::Key(_) | Event::Paste(_)) {
            if self.modes.mode == Mode::Cell {
                self.modes.opened_unnamed(at);
            } else {
                self.unread = false;
            }
        }
        if self.opening.is_none() {
            return self.modes.still_held(event, at);
        }
        match event {
            Event::Key(key) if key.code == KeyCode::Esc && key.kind != KeyEventKind::Release => {
                self.modes.called_off();
                return false;
            }
            Event::Key(_) | Event::Paste(_) => self.modes.waited(event, at),
            _ => return false,
        }
        true
    }

    /// Leaves a cell that is being opened unopened once a key is
    /// pressed that isn't nobody's, which while one opens is Escape
    /// alone: it cancels, as it does everywhere. A key let go says
    /// nothing of the kind, nor does anything else the terminal says.
    pub(super) fn moved_on(&mut self, event: &Event) {
        if let Event::Key(key) = event
            && key.kind != KeyEventKind::Release
        {
            self.opening = None;
        }
    }

    /// Has the session of the cell the choice rests on watched, once
    /// for each session it comes to rest on: the watch of the one it
    /// rested on before ends as this one begins, and where it rests on
    /// none no session is watched.
    fn look(&mut self) {
        let chosen = self.chosen().cloned();
        let session = chosen.as_ref().map(|cell| cell.session.clone());
        if session == self.finding.looked {
            return;
        }
        self.finding.looked = session;
        // What was seen was another session's, or this one's before
        // its watch ended: neither is shown as what it says now.
        self.finding.seen = None;
        // A thread that has gone leaves the preview saying the lines
        // aren't read, which is still true.
        let _ = self.looks.send(chosen);
    }

    /// Opens the cell the choice rests on: the one already here by
    /// giving its keys back, and another by asking the node how it's
    /// joined, which the window hears as it's answered. From the list,
    /// where the keys are the list's own, Return on the cell already
    /// here puts the list away and no more: it's the key his hands
    /// press to get past the list `:ls` writes in his editor, and what
    /// he types next from habit is a command, which a cell given the
    /// keys would be sent. Where the choice rests on a list a level
    /// in, Return goes in to it. A receptor has no window to open and
    /// nothing a level in, which Return on one says, changing nothing.
    /// On something he said, Return opens the cell it went to, or
    /// says that the node holds that cell no more. On a part of the
    /// cell's screen, Return puts the list away and takes the
    /// window's own cursor to that part, the keys the window's still,
    /// and lists the parts anew where that one is there no more.
    pub(super) fn open_chosen(&mut self) {
        if self.finding.lists == Lists::Outline {
            // A cell goes on writing under its outline, and a screen
            // that keeps no more rows loses one at its top for each:
            // where a part is now is read as he goes to it. One that
            // isn't there now is gone to nowhere: the list is as the
            // screen is, for him to choose from again.
            let was = self.finding.choice.keyed(&self.finding.found);
            self.find();
            self.finding.choice.settle(&self.finding.found);
            if self.finding.choice.keyed(&self.finding.found) != was {
                let changed = "the screen changed: its parts as they are now";
                self.modes.note = Some(vec![changed.to_owned()]);
                return;
            }
        }
        let chosen = self.finding.choice.row(&self.finding.found);
        let cell = match chosen.cloned() {
            Some(Found::Cell(cell)) => cell,
            Some(Found::Line(line)) => line.cell,
            Some(Found::List(lists, _)) => {
                self.goes_in(lists, None);
                return;
            }
            Some(Found::Quest(quest)) => {
                self.goes_in(Lists::Quest, Some((quest.id, quest.name)));
                return;
            }
            Some(Found::Receptor(receptor)) => {
                // What happened leads, as in each note that names a
                // cell: a narrow line cuts a note from its end.
                let named = cut(&receptor.name, NAMED);
                self.modes.note = Some(vec![format!("nothing to open: {named} is a receptor")]);
                return;
            }
            Some(Found::Said(talk)) => {
                let Some(cell) = cells::at(&self.held, &talk.address) else {
                    let gone = cut(&talk.address, NAMED);
                    self.modes.note = Some(vec![format!("nothing to open: {gone} is gone")]);
                    return;
                };
                cell
            }
            Some(Found::Part(part)) => {
                let row = part.row(self.sought().unwrap_or_default());
                self.forgets();
                self.modes.stand(&[]);
                self.modes.note = None;
                self.joined.goes_to(row);
                return;
            }
            None => return,
        };
        let listed = matches!(self.modes.mode, Mode::Listed(_));
        self.forgets();
        if listed && cell.address == self.cell.address {
            self.modes.stand(&[]);
            self.modes.note = None;
            return;
        }
        if cell.address == self.cell.address {
            // Back at its newest, as every way back to the cell is.
            self.joined.scroll(Move::Bottom);
            self.modes.give_back(Some(KeyCode::Enter));
            return;
        }
        self.ask_to_open(cell, By::Return);
    }

    /// Floats the finder on the outline of the cell shown, as `gO`
    /// lists a page's headings in his editor: the choice rests on the
    /// part the window's own cursor stands in, so the list opens on
    /// where he is, and on the first part where he stands over it.
    pub(super) fn outlines(&mut self) {
        self.finding.lists = Lists::Outline;
        self.choose(Step::First);
        self.rests_where_he_stands();
    }

    /// Opens the cell this window showed before the one it shows now,
    /// so the same key goes between the two; where it has shown no
    /// other, or the node no longer holds that one, it says so. The
    /// keys stay the window's, as an editor's mode is kept from one
    /// buffer to the next.
    pub(super) fn back(&mut self) {
        let Some(before) = self.before.clone() else {
            self.modes.stand(&["no cell before this one"]);
            return;
        };
        if let Some(cell) = cells::at(&self.held, &before.address) {
            self.ask_to_open(cell, By::Back);
        } else {
            // What happened leads and the name follows, here and in
            // each note below that names a cell: a line too narrow
            // for the whole of a note cuts it from its end, and a
            // name left alone would read as the cell he had come to.
            let gone = format!("gone: {}", cut(&before.name, NAMED));
            self.modes.stand(&[&gone]);
        }
    }

    /// What the line says while a cell he didn't name has yet to show:
    /// that what he types is dropped, since nothing typed then is kept
    /// for the cell, and the cell awaited, since an empty screen names
    /// none; then the key that ends the wait for a join that draws
    /// only once typed at. The name is cut so both fit a window eighty
    /// squares wide, whatever the cell is called, and the first part,
    /// all a narrow line keeps, one of sixty.
    pub(super) fn joining(&self) -> Vec<String> {
        let chord = self.leaves.as_deref();
        let named = AWAITED.saturating_sub(chord.map_or(0, width));
        let awaited = cut(&self.cell.name, named);
        [format!("typing is dropped until {awaited} shows")]
            .into_iter()
            .chain(chord.map(|chord| format!("{chord} takes the keys")))
            .collect()
    }

    /// Opens the next cell that needs Joel: the first after this one's
    /// place in their ring (`finder::round`), the one that has waited
    /// longest first, round to the first again, so the key pressed
    /// over and over visits each, and from a cell that needs him no
    /// more it goes to the one that has waited longest. Pressed again
    /// with nothing
    /// of his done between, it goes on from a cell that couldn't be
    /// opened, so that one hides none after it, and round to none it
    /// has already asked for so: once each has been, it says that no
    /// other can be opened and asks the node nothing, while one of
    /// them needs him still. Where no other
    /// cell needs him it says so, or that the node isn't answering
    /// where it can't know. The keys stay the window's, so nothing
    /// typed reaches a cell before it's read.
    pub(super) fn next(&mut self) {
        // What `:bn` couldn't open is no place of this key's to go on
        // from, nor a cell it was refused.
        if self.by != By::Next {
            self.passed.clear();
        }
        let waits = &self.order.waits;
        let listed = finder::needing(&self.held, waits);
        let needing: Vec<&Cell> = listed
            .iter()
            .filter(|cell| cell.address != self.cell.address)
            .filter(|cell| !self.passed.contains(&cell.address))
            .collect();
        // From the cell it last couldn't open, as the node names it
        // now, while he has done nothing else since; else the cell
        // shown.
        let from = self
            .passed
            .last()
            .and_then(|address| cells::at(&self.held, address))
            .unwrap_or_else(|| self.cell.clone());
        let place = finder::round(&from, waits);
        // A cell that needs him no more goes on from its place by name
        // only while no cell says a time: where one does, next goes to
        // the one that has waited longest, which from that place it
        // would pass for a cell that says none and is named after
        // this one.
        let left = !listed.iter().any(|cell| cell.address == from.address);
        let longest = needing
            .first()
            .filter(|cell| left && waits.contains_key(&cell.address));
        let after = needing
            .iter()
            .find(|cell| finder::round(cell, waits) > place)
            .filter(|_| longest.is_none());
        match after.or(needing.first()).copied().cloned() {
            Some(cell) => self.ask_to_open(cell, By::Next),
            // What a silent node last said is no word on who needs him
            // now, as the line's counts have it.
            None if !self.answering => {
                let silent = ["no word on who needs you", "the node isn't answering"];
                self.modes.stand_on_the_counts(&silent);
            }
            None if listed
                .iter()
                .any(|cell| self.passed.contains(&cell.address)) =>
            {
                let shut = ["can't open any other cell that needs you"];
                self.modes.stand_on_the_counts(&shut);
            }
            None => self.modes.stand_on_the_counts(&["no other cell needs you"]),
        }
    }

    /// Opens the cell under this one in the finder's list, or the one
    /// over it, round to the other end, as `:bn` and `:bp` go round
    /// his buffers in the order `:ls` lists them: the one order every
    /// list of cells is in (`finder::place`; Joel's steward,
    /// 2026-12-09: "the ring and what :b offers go by the same one
    /// order"). That order is the one the list had at the first of a
    /// run of them (`ring`), since a cell that takes a turn moves to
    /// the list's top, and gone round by the list as it then stood he
    /// would meet that cell twice and another never: so the same
    /// command over and over visits every cell the node held. A cell
    /// that came since is met once the ring holds no other. Run again
    /// with nothing else of his done between, it goes on from a cell
    /// that couldn't be opened, so that one keeps him from none past
    /// it. The keys stay the window's, as his editor's mode is kept
    /// from one buffer to the next.
    pub(super) fn along(&mut self, back: bool) {
        // What the leader's n couldn't open is no place of this
        // command's to go on from: he is still on the cell shown.
        if self.by != By::Along {
            self.passed.clear();
        }
        if self.ring.is_empty() {
            self.ring = self.listed();
        }
        let next = self.beside(back).or_else(|| {
            self.ring = self.listed();
            self.beside(back)
        });
        match next {
            Some(cell) => self.ask_to_open(cell, By::Along),
            // What a silent node last said is no word on what cells
            // there are now.
            None if !self.answering => {
                self.modes
                    .stand(&["no word of the cells", "the node isn't answering"]);
            }
            None if self.passed.is_empty() => self.modes.stand(&["no other cell"]),
            None => self.modes.stand(&["can't open any other cell"]),
        }
    }

    /// The address of every cell the node holds, in the order the
    /// finder's list has them now with nothing typed.
    fn listed(&self) -> Vec<String> {
        finder::matching(&cells::sessions(&self.held), "", &self.order)
            .into_iter()
            .map(|cell| cell.address)
            .collect()
    }

    /// The cell after the one shown in the ring, or the one before,
    /// round either end: the first the node still holds that isn't
    /// one that couldn't be opened. Those are the cells next to the
    /// one shown, each asked for from the last, so going on from the
    /// cell shown past them is going on from the last of them. From
    /// a cell the ring doesn't hold, one the node has let go, on is
    /// the ring's first and back its last.
    fn beside(&self, back: bool) -> Option<Cell> {
        let many = self.ring.len();
        let shown = &self.cell.address;
        let at = self.ring.iter().position(|address| address == shown);
        (1..=many)
            .map(|step| match (at, back) {
                (Some(at), false) => (at + step) % many,
                (Some(at), true) => (at + many - step) % many,
                (None, false) => step - 1,
                (None, true) => many - step,
            })
            .map(|nth| &self.ring[nth])
            .filter(|address| *address != shown)
            .filter(|address| !self.passed.contains(address))
            .find_map(|address| cells::at(&self.held, address))
    }

    /// Offers the command line the cells that could finish its `:b`:
    /// those whose address starts with what was said, then those
    /// whose name starts with it, then those whose name holds it, as
    /// his editor's Tab takes a name's start before its inside, each
    /// lot in the order the finder's list has them (`finder::place`),
    /// as they stand when Tab is first pressed: the line holds them
    /// from then, so going through them moves none. So Tab's first is
    /// the cell Return alone would open wherever that's one cell, and
    /// no name that holds an address comes before the cell at it.
    /// With nothing said they are every cell as the list has them, as
    /// Tab after `:b` goes through every buffer.
    pub(super) fn completes(&mut self, said: &str, back: bool) {
        let all = finder::matching(&cells::sessions(&self.held), "", &self.order);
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
        let mut fitting: Vec<(u8, &Cell)> = all
            .iter()
            .filter_map(|cell| Some((rank(cell)?, cell)))
            .collect();
        // Each lot keeps the list's order: this sort moves no two of
        // one rank past each other.
        fitting.sort_by_key(|(rank, _)| *rank);
        if fitting.is_empty() {
            // What a silent node last said is no word on what cells
            // there are now.
            self.modes.note = Some(if self.answering {
                vec![format!("no cell matches {}", cut(said, NAMED))]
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

    /// Opens the cell a command named: the one at the address said,
    /// whatever its case, or else the one called what was said, or
    /// else the one cell whose name starts with it, or else the one
    /// whose name holds it, as `:b` takes a buffer's number, its
    /// name, or a part of its name no other has, a part at a name's
    /// start before one inside it. What names no cell, or more than
    /// one, is said so and opens nothing. The keys stay the window's.
    pub(super) fn named(&mut self, said: &str) {
        let all = cells::sessions(&self.held);
        let sought = said.to_lowercase();
        // A figure is a buffer's number in his editor and never a part
        // of its name, and the cells have no numbers: one typed from
        // habit opens no cell that happens to have it in its name.
        let figure = said.bytes().all(|byte| byte.is_ascii_digit());
        let rank = |cell: &Cell| {
            let name = cell.name.to_lowercase();
            if cell.address.eq_ignore_ascii_case(said) {
                Some(0)
            } else if figure {
                None
            } else if name == sought {
                Some(1)
            } else if name.starts_with(&sought) {
                Some(2)
            } else if name.contains(&sought) {
                Some(3)
            } else {
                None
            }
        };
        let ranked: Vec<(u8, &Cell)> = all
            .iter()
            .filter_map(|cell| Some((rank(cell)?, cell)))
            .collect();
        let best = ranked.iter().map(|(rank, _)| *rank).min();
        let matching: Vec<&Cell> = ranked
            .iter()
            .filter(|(rank, _)| Some(*rank) == best)
            .map(|(_, cell)| *cell)
            .collect();
        let said = cut(said, NAMED);
        match matching.as_slice() {
            // What a silent node last said is no word on what cells
            // there are now.
            [] if !self.answering => {
                self.modes
                    .stand(&["no word of the cells", "the node isn't answering"]);
            }
            [] if figure => {
                let numbered = format!("no cell is numbered {said}");
                self.modes.stand(&[&numbered, ":ls lists them"]);
            }
            [] => self.modes.stand(&[&format!("no cell matches {said}")]),
            // The cell he's in already, as `:b` of the buffer he's in.
            [cell] if cell.address == self.cell.address => {}
            [cell] => self.ask_to_open((*cell).clone(), By::Back),
            _ => {
                let many = format!("more than one cell matches {said}");
                self.modes.stand(&[&many, ":ls lists them"]);
            }
        }
    }

    /// Notes a cell that couldn't be opened: the line names the key to
    /// the next for it no more, and where next asked for it, next
    /// pressed again goes on from it.
    fn pass(&mut self, address: &str) {
        if !self.shut.iter().any(|shut| shut == address) {
            self.shut.push(address.to_owned());
        }
        if matches!(self.by, By::Next | By::Along) {
            self.passed.push(address.to_owned());
        }
    }

    /// Asks the node how a cell is joined, which the window hears as
    /// it's answered, and says on the line that it's being opened.
    /// `by` is what asked, which says whose the keys are once it's
    /// shown.
    fn ask_to_open(&mut self, cell: Cell, by: By) {
        // The one key that's heard while it opens is said beside it.
        let opening = format!("opening {}", cut(&cell.name, NAMED));
        self.modes.stand(&[&opening, "Esc leaves it"]);
        self.by = by;
        self.opening = Some(cell.address.clone());
        if self.asks.send(Asked::Join(cell)).is_err() {
            self.opening = None;
            self.modes.stand(&["nothing is left to ask the node"]);
        }
    }

    /// Joins another cell in this one's place. The join left hangs up
    /// as a closed terminal does and its cell runs on; whatever it says
    /// after that is of a join the window no longer holds, and is heard
    /// as nothing. The terminal's title follows the cell, until the
    /// cell's own program sets one.
    fn swap(&mut self, cell: Cell, words: &[String]) -> io::Result<()> {
        // The cell as the node holds it now, which may not be as the
        // finder listed it when it was chosen; one the node has let go
        // stands as nothing it last said.
        let cell = cells::at(&self.held, &cell.address).unwrap_or(Cell {
            standing: Standing::Unsaid,
            ..cell
        });
        let join = self.join + 1;
        let tell = self.tell.clone();
        let joined = Joined::start(words, self.joined.size(), move |said| {
            // A window that has closed hears nothing more.
            let _ = tell.send(Told::Cell(join, said));
        });
        match joined {
            Ok(joined) => {
                self.join = join;
                // What was last sought is his, not the cell's: `n`
                // goes on with it on whichever screen he stands on.
                joined.seeks_as(&self.joined);
                self.joined = joined;
                self.before = Some(std::mem::replace(&mut self.cell, cell));
                // Another cell is where his eyes are about to type.
                self.names_the_cell(Instant::now());
                self.sees();
                self.went = None;
                self.last = None;
                self.passed.clear();
                self.shut.retain(|shut| *shut != self.cell.address);
                // The keys that take the keys from a cell, both read
                // before this one had them, keep them from it.
                let took = self.modes.took_ahead();
                if self.by == By::Return && !took {
                    // Return, held past here, is still that Return.
                    self.modes.give_back(Some(KeyCode::Enter));
                } else {
                    self.modes.keep();
                }
                self.title_by_the_cell()?;
            }
            Err(why) => {
                // In two parts, so a narrow line still says the first.
                let failed = format!("couldn't join {}", cut(&cell.name, NAMED));
                self.modes.stand(&[&failed, &why.to_string()]);
                self.pass(&cell.address);
            }
        }
        Ok(())
    }

    /// Draws the finder over the cell where one floats, and says where
    /// its caret stands.
    pub(super) fn float(&self, frame: &mut Frame) -> Option<Caret> {
        let typed = self.sought()?;
        let chosen = self.chosen();
        let seen = self
            .finding
            .seen
            .as_ref()
            .filter(|(id, _)| chosen.is_some_and(|cell| cell.session == *id));
        // The list's order holds still under his eye, by the waits
        // and turns it was laid by; what a row says is by those held
        // now, so a cell whose wait ended since says none of it, and
        // one that took a turn since says so where it stands.
        let waited = finder::waited(
            self.finding.found.iter().filter_map(Found::cell),
            &self.order,
            self.unread_waits(),
            (self.clock)(),
        );
        // The list of the cells that need him says what each asks,
        // as the node says it now.
        let asks: Vec<(String, String)> = if self.finding.lists == Lists::Needing {
            let wants = cells::wants(&self.held).into_iter();
            wants.map(|want| (want.address, want.asks)).collect()
        } else {
            Vec::new()
        };
        let shows = Shows {
            lists: self.finding.lists,
            quest: self.finding.quest.as_ref().map(|(_, name)| name.as_str()),
            typed,
            found: &self.finding.found,
            all: self.finding.all,
            chosen: self.finding.choice.at(),
            seen: seen.map(|(_, session)| session),
            waited: &waited,
            asks: &asks,
            unread: self.finding.lines.is_none(),
            lit: self.rows_lit(),
            moving: matches!(self.modes.mode, Mode::Listed(_)),
        };
        finder::draw(frame, self.rows.saturating_sub(1), &shows, &self.theme)
    }
}
