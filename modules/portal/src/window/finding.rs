//! The window's side of the finder: what it holds while one floats, the
//! node asked for the cell its choice rests on, and the cell chosen
//! opened in the window's place.

use std::io::{self, Write};
use std::time::Instant;

use crossterm::event::{Event, KeyCode, KeyEventKind, KeyModifiers};
use serde_json::Value;
use terminal_kit::layout::{cut, width};

use super::{By, UNDER, Window, hears};
use crate::cell::Joined;
use crate::cells::{self, Cell, Order, Standing};
use crate::finder::{self, Choice, Found, Lists, Shows};
use crate::frame::{Caret, Frame};
use crate::keys;
use crate::looks::offers::Offer;
use crate::looks::{self, Look, answer};
use crate::modes::{Mode, Step};
use crate::reach::Asked;

mod answers;
mod asking;
mod became;
mod bringing;
mod buffers;
mod ending;
mod following;
mod levels;
mod outside;
mod paging;
mod pointing;
mod rejoined;
mod rows;
mod saying;
mod sprouting;
mod taken;
mod turned;
mod untaken;

pub(super) use pointing::Beheld;
pub(super) use rejoined::Rejoins;
pub(super) use sprouting::Awaiting;

/// What a window holds while its finder floats.
#[derive(Debug, Default)]
pub(super) struct Finding {
    /// Which list it shows: every cell as it floats, and another once
    /// he has gone out a level and in to it.
    lists: Lists,
    /// The quest whose cells it lists, by id and name, where it lists
    /// one's.
    quest: Option<(String, String)>,
    /// The look whose answers it lists, as it was when he went in
    /// to it, where it lists one's: what he read, which a look the
    /// node lists since may not be.
    look: Option<Look>,
    /// What was typed at each level out as he went in from it, the
    /// nearest last, which `-` goes out to.
    outer: Vec<String>,
    /// The node's sessions with the lines each keeps above its
    /// prompt, as it last listed them to this finder: what a search
    /// across the cells reads, kept through every level of it. None
    /// until it has listed them, which isn't that no cell says a
    /// thing.
    lines: Option<Vec<Value>>,
    /// Whether those came through a list the node isn't asked
    /// them for, so they may be minutes old (finding/asking.rs).
    stale: bool,
    /// The rows that answer what's typed, and how many the list holds
    /// with nothing typed.
    found: Vec<Found>,
    all: usize,
    /// How many cells with no log on this machine what's typed wasn't
    /// looked for in, the node having answered for none of them
    /// (far.rs), as the list was last found.
    unsearched: usize,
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
    /// How far the chosen row's side is paged, where he has paged
    /// it and the choice hasn't moved since (finding/paging.rs).
    side: Option<paging::Paged>,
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
    /// The rows the last selection began and ended on, kept so too,
    /// which `g v` selects again (finding/rows.rs).
    repicks: Option<(Choice, Choice)>,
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
/// the eighty squares a terminal opens at beside the mode the line
/// names at its left: the longer the chord the terminal can deliver,
/// the less of the name is said.
const AWAITED: usize = 25;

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
        // The row he comes to is read from its top, this one too
        // where he comes back to it.
        self.finding.side = None;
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
                let under = self.rows.saturating_sub(UNDER);
                let page = finder::page(self.columns, under, self.finding.lists);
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
        let fits = finder::fits(self.columns, self.rows.saturating_sub(UNDER));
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
    /// yet read, so it reaches neither, and asks nothing new. And
    /// Escape is where it leaves a turn from a session that ended,
    /// which is all it does there.
    /// Otherwise it's the key that gave a cell the keys or asked for
    /// one, still held, or what's typed on from before the answer.
    /// And each is nobody's that is typed at a cell he didn't name
    /// before it has drawn anything, however long that takes: the
    /// typing is counted as begun again at each, so it is nobody's to
    /// its end. That holds though the keys are the window's as it
    /// opens: an i among them would give that cell what follows. Once
    /// he presses Escape at it, or Ctrl+N as the second of Vim's two
    /// keys out of a terminal, which the line names where the
    /// window's terminal can't tell Escape apart, or a key that is
    /// never nobody's, as the one that goes on to the next cell is,
    /// the keys are his.
    pub(super) fn nobody_s(&mut self, event: &Event, at: Instant) -> bool {
        let waits = self.unread && matches!(event, Event::Key(_) | Event::Paste(_));
        if waits {
            self.modes.opened_unnamed(at);
        }
        if self.opening.is_none() {
            let held = self.modes.still_held(event, at);
            let takes = matches!(event, Event::Key(key)
                if keys::ends_leaving(key)
                    || (key.code == KeyCode::Esc && key.kind != KeyEventKind::Release));
            if waits && (takes || !held) {
                // He knows the screen is empty, and nothing he types
                // from here waits on his having read it.
                self.unread = false;
                self.modes.called_off();
            }
            return held;
        }
        match event {
            Event::Key(key) if key.code == KeyCode::Esc && key.kind != KeyEventKind::Release => {
                self.modes.called_off();
                return self.leaves_the_turn();
            }
            Event::Key(_) | Event::Paste(_) => self.modes.waited(event, at),
            _ => return false,
        }
        true
    }

    /// Leaves a cell that is being opened unopened once a key is
    /// pressed that isn't nobody's, which while one opens is Escape
    /// alone: it cancels, as it does everywhere, and so calls off a
    /// buffer waited for until its cell is up (finding/buffers.rs).
    /// Not so an Escape pressed while the keys are the cell's, which
    /// is the cell's where the terminal can't tell it from the one
    /// with Shift and only gives Normal where it can, nor the one
    /// Shift sends on to the cell. A key let go says nothing of the
    /// kind, nor does anything else the terminal says.
    pub(super) fn moved_on(&mut self, event: &Event) {
        if let Event::Key(key) = event
            && key.kind != KeyEventKind::Release
        {
            self.opening = None;
            let cells =
                self.modes.mode == Mode::Cell || key.modifiers.contains(KeyModifiers::SHIFT);
            if key.code == KeyCode::Esc && !cells {
                self.buffers.unwants();
            }
        }
    }

    /// Has the session of the cell the choice rests on watched, once
    /// for each session it comes to rest on: the watch of the one it
    /// rested on before ends as this one begins, and where it rests on
    /// none no session is watched. A buffer the node holds no cell
    /// for has no session to watch, and the node is asked for none.
    fn look(&mut self) {
        let chosen = self
            .chosen()
            .filter(|cell| !cell.session.is_empty())
            .cloned();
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
    /// in, Return goes in to it, and so it does on a cell that needs
    /// him whose session asks a question answered from here, to its
    /// answers (asking.rs). A receptor has no window to open and
    /// nothing a level in, which Return on one says, changing nothing.
    /// On something he said, Return opens the cell it went to, or
    /// says that the node holds that cell no more. On a look, Return
    /// opens what it points at and the list stays, or opens the cell
    /// that points at it where nothing here opens it (pointing.rs). On a part of the
    /// cell's screen, Return puts the list away and takes the
    /// window's own cursor to that part, the keys the window's still,
    /// and lists the parts anew where that one is there no more. A
    /// row of the key list is only read, which Return on one says.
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
            // A buffer the node holds no cell for is listed still
            // and has nothing to join: the node is asked nothing.
            Some(Found::Cell(cell)) if cells::at(&self.held, &cell.address).is_none() => {
                let gone = cut(&cell.address, NAMED);
                let gone = vec![format!("nothing to open: {gone} is gone")];
                // By what it was called, where that's remembered.
                let was = self.asked_for(&cell.address);
                self.modes.note = Some(was.unwrap_or(gone));
                return;
            }
            // One that needs him and asks a question answered from
            // here lists its answers a level in (asking.rs).
            Some(Found::Cell(cell)) => {
                if self.goes_in_to_what_it_asks(&cell) {
                    return;
                }
                cell
            }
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
            Some(Found::Help(row)) => {
                self.modes.note = Some(vec![row.only_read()]);
                return;
            }
            // A look whose choices are answered from here lists
            // them a level in, under what Return did with it before.
            Some(Found::Look(look)) if answer::offered(&look) => {
                self.goes_in(Lists::Look, None);
                self.finding.look = Some(look);
                self.find();
                return;
            }
            Some(Found::Offer(Offer {
                look,
                pick: Some(nth),
            })) => {
                self.answers_with(&look, nth);
                return;
            }
            Some(Found::Look(look) | Found::Offer(Offer { look, pick: None })) => {
                // One nothing here opens leads to its session.
                let Some(cell) = self.led_by(&look) else {
                    self.points(&look);
                    return;
                };
                self.seen_there(&look);
                cell
            }
            None => return,
        };
        self.forgets();
        if cell.address == self.cell.address {
            // The cell he is on is chosen with nothing to open: the
            // list goes, and he stands where he stood before it,
            // or one whose session ended is asked for again.
            if !self.asks_for_it_again(&cell) {
                self.modes.stand(&[]);
                self.modes.note = None;
            }
            return;
        }
        self.ask_to_open(cell, By::Return);
    }

    /// Opens the cell this window showed before the one it shows now,
    /// so the same key goes between the two; where it has shown no
    /// other it says what his editor says of Ctrl+^ with no buffer
    /// before this one, and where the node no longer holds that one
    /// it says so. The
    /// keys stay the window's, as an editor's mode is kept from one
    /// buffer to the next.
    pub(super) fn back(&mut self) {
        let Some(before) = self.before.clone() else {
            self.opens_none(&["E23: No alternate file"]);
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
            self.opens_none(&[&gone]);
        }
    }

    /// Opens the cell shown before this one as `:e#` asks for it, and
    /// where the window has shown no other says what his editor says
    /// of a `#` that names no file, which isn't what it says of
    /// Ctrl+^.
    pub(super) fn alternate(&mut self) {
        if self.before.is_some() {
            self.back();
        } else {
            self.opens_none(&["E194: No alternate file name to substitute for '#'"]);
        }
    }

    /// Says why a key or a command that names a cell opened none.
    /// Over a list the list stays, and the keys with it, as his
    /// editor's list stays under an error; with none floating the
    /// note stands over the cell, as a finder that couldn't open
    /// leaves one.
    fn opens_none(&mut self, note: &[&str]) {
        if self.sought().is_some() {
            self.notes(note);
        } else {
            self.modes.stand(note);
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
    /// typed reaches a cell before it's read. A cell that wants him
    /// only to have seen a look that asks nothing is none of them
    /// (waiting.rs).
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
            .filter(|cell| !self.only_shows(&cell.address))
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
        self.modes.stand(&[&opening, buffers::ESC]);
        self.by = by;
        self.opening = Some(cell.address.clone());
        self.rejoins.lets_go();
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
        let joined = Joined::start(words, self.joined.size(), hears(&self.tell, join));
        match joined {
            Ok(joined) => {
                self.join = join;
                self.rejoins.made(Instant::now());
                // What was last sought is his, not the cell's: `n`
                // goes on with it on whichever screen he stands on.
                joined.seeks_as(&self.joined);
                self.joined = joined;
                self.before = Some(std::mem::replace(&mut self.cell, cell));
                // A cell opened is a buffer from here on, as a file
                // he edits is, whichever key opened it.
                self.buffers.opened(&self.cell.address);
                self.buffer_opened();
                self.keeps_the_cell_before();
                // Another cell is where his eyes are about to type.
                self.names_the_cell(Instant::now());
                self.sees();
                (self.went, self.cut, self.last) = (None, None, None);
                self.passed.clear();
                self.shut.retain(|shut| *shut != self.cell.address);
                // Every cell opens with the keys the window's, as a
                // terminal's buffer opens in Normal in his editor
                // (Joel, 2026-12-10: "i want buffers to start in
                // normal mode"): i, a or Return gives them to it.
                self.modes.keep();
                // A buffer shown in the place of one whose session
                // ended says so before anything its own cell asks.
                let ended = self.gone.take();
                let went = ended.is_none();
                match ended {
                    Some((_, says, _)) => self.modes.note = Some(says),
                    // One he opened himself is as any other again.
                    None => self.rejoins.opens(&self.cell.address),
                }
                self.says_its_ask();
                self.says_it_came_from_outside(!went);
                // Whatever key of his he went to it by, he is in
                // the cell and has seen what it shows. One shown
                // where a session ended is no going of his, and one
                // that comes once the node holds it, of work he
                // started or a buffer he asked for, comes at no key
                // of his, who may not be looking.
                if went && !matches!(self.by, By::Made | By::Up | By::Outside) {
                    self.comes_for_its_look();
                }
                if matches!(self.by, By::Return | By::Made) {
                    // A cell he chose from a list is where he is,
                    // and so is one of work he started.
                    self.where_he_was.keep(&self.cell.address);
                }
                self.title_by_the_cell()?;
            }
            Err(why) => {
                // In two parts, so a narrow line still says the first.
                let failed = format!("couldn't join {}", cut(&cell.name, NAMED));
                let why = why.to_string();
                let said = [failed.as_str(), why.as_str()];
                self.modes.stand(&said);
                self.pass(&cell.address);
                // A window that was turning from a session that
                // ended has its other buffers still.
                self.turns_on(&cell.address, &said);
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
        let mut waited = finder::waited(
            self.finding.found.iter().filter_map(Found::cell),
            &self.order,
            self.unread_waits(),
            (self.clock)(),
        );
        // A buffer the node holds no cell for has taken no turn to
        // say: its row says why there is none in that place.
        waited.extend(self.unheld_rows());
        // The list of the cells that need him says what each asks,
        // as the node says it now, and of one whose session is only
        // heard of here where that is answered (looks/elsewhere.rs).
        let asks: Vec<(String, String)> = if self.finding.lists == Lists::Needing {
            let said = self.finding.lines.as_deref().unwrap_or_default();
            let asked = |id: &str, asks| looks::elsewhere::asked(said, id, asks);
            let wants = cells::wants(&self.held).into_iter();
            let row = |want: cells::Want| (want.address, asked(&want.session, want.asks));
            wants.map(row).collect()
        } else {
            Vec::new()
        };
        let numbered = self.numbered_rows();
        let shows = Shows {
            lists: self.finding.lists,
            quest: self.titled(),
            typed,
            found: &self.finding.found,
            all: self.finding.all,
            chosen: self.finding.choice.at(),
            seen: seen.map(|(_, session)| session),
            waited: &waited,
            asks: &asks,
            numbered: &numbered,
            unread: self.finding.lines.is_none(),
            lit: self.rows_lit(),
            moving: matches!(self.modes.mode, Mode::Listed(_)),
            side: self.side(),
        };
        let rows = self.rows.saturating_sub(UNDER);
        let caret = finder::draw(frame, rows, &shows, &self.theme);
        finder::unsearched(frame, rows, &shows, self.finding.unsearched, &self.theme);
        caret
    }
}
