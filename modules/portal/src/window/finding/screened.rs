//! A session with no screen of pi's asked to take one (`:Pi`). Such
//! a session is shown as its own record (record/unscreened.rs),
//! which reads well and takes his line, and takes nothing else: no
//! key of pi's, no command of its own. So he asks for pi's screen
//! for it from the window, by a command he types to its end and
//! never by a key that sends by itself.
//!
//! The node is asked on a thread of its own (node/moved.rs), and
//! the line says it is being asked, then that it was or why not in
//! the node's words. The session moves once nothing of its own is
//! out, which the node's answer doesn't wait for: that thread
//! follows the session's record from then, and the line says what
//! the session says holds its move, or that it called the move off
//! and why. One whose node never saw his own login ask doesn't
//! move at all and says nothing of it, so nothing more is said of
//! it here either.
//!
//! Once the session says it runs on pi's screen, the window joins
//! that screen where its record was, with no key of his: the node
//! is asked how the cell is joined, as it is for any cell, and the
//! join is made in the record's place, the cell before it and
//! whose the keys are left as they were. It does so only while
//! that cell is shown as its record with no page over it and no
//! other cell is being opened. Shown elsewhere he is told it has
//! pi's screen, which its cell opens on from then. Where the node
//! refuses the join or its words can't be run, the record stays
//! and the line says why.
//!
//! A cell shown as pi's own screen is asked nothing, nor is the
//! session of a record shown over another cell, whose own screen
//! the window hasn't read.

use std::io::{self, Write};
use std::time::Instant;

use terminal_kit::Failure;
use terminal_kit::layout::cut;

use super::super::Window;
use super::super::recording::Whose;
use super::rejoined::told;
use crate::cells::Cell;
use crate::node::moved::{Move, Moved, Screen};
use crate::reach::Asked;

/// The most squares of a cell's name a note of its move says.
const NAMED: usize = 24;

/// What the line opens with where the node is asked nothing.
const UNASKED: &str = "nothing asked";

/// What shows pi's screen where the window doesn't join it itself.
const RESTART: &str = ":restart shows it";

/// The words that join a cell, or why nothing joins it.
type Joins = Result<Vec<String>, Failure>;

/// What a note of a cell's move calls it: its name, cut, or its
/// address where the node gave it none.
fn called(cell: &Cell) -> String {
    match cell.name.as_str() {
        "" => cell.address.clone(),
        name => cut(name, NAMED),
    }
}

impl<Out: Write> Window<Out> {
    /// Asks the node to give the session of the cell shown pi's
    /// screen, where that cell is its own record, and says so; or
    /// says why nothing is asked.
    pub(in crate::window) fn gives_it_pi_s_screen(&mut self) {
        let why = match self.page_is() {
            Some(Whose::TheWindow) => Some("these are the ostiole's messages"),
            Some(Whose::Another) => Some("open its session's own cell first"),
            None | Some(Whose::TheCell) if !self.is_its_record() => {
                Some("this cell is pi's own screen already")
            }
            None | Some(Whose::TheCell) => None,
        };
        if let Some(why) = why {
            self.modes.note = Some(vec![UNASKED.to_owned(), why.to_owned()]);
            return;
        }
        let by = called(&self.cell);
        let asking = format!("asking for pi's screen for {by}");
        let asked = Move {
            address: self.cell.address.clone(),
            by,
            session: self.cell.session.clone(),
        };
        // A thread that has gone asks nothing: he is told so.
        let moves = self.beheld.moves.as_ref();
        let note = if moves.is_some_and(|moves| moves.send(asked).is_ok()) {
            vec![asking]
        } else {
            vec![
                UNASKED.to_owned(),
                "nothing here can ask its node".to_owned(),
            ]
        };
        self.modes.note = Some(note);
    }

    /// Says what came of asking: that the node handed the ask on
    /// or why it didn't, in the node's words, and from then what
    /// the session says of its move. One that has pi's screen is
    /// joined (`has_pi_s_screen`). The journal is told what the
    /// node made of the ask and how the move ended.
    pub(super) fn move_went(&mut self, went: Moved) {
        let Moved { address, by, went } = went;
        let note = match went {
            Ok(Screen::Asked) => {
                self.journal.screen_asked(&by, None);
                let asked = format!("{by} is asked to take pi's screen");
                vec![asked, "shown here once it has it".to_owned()]
            }
            Ok(Screen::Waits(Some(holds))) => {
                let waits = format!("{by} takes pi's screen once free");
                vec![waits, format!("held: {holds}")]
            }
            Ok(Screen::Waits(None)) => vec![format!("{by} is taking pi's screen")],
            Ok(Screen::Off(why)) => {
                self.journal.screen_came(&by, Some(&why));
                let off = format!("{by} didn't take pi's screen");
                let why = Some(why).filter(|why| !why.is_empty());
                std::iter::once(off).chain(why).collect()
            }
            Ok(Screen::Unsaid) => {
                let unsaid = format!("the node says nothing of {by} now");
                vec![unsaid, format!("once it has pi's screen, {RESTART}")]
            }
            Ok(Screen::Given) => self.has_pi_s_screen(&address, &by),
            Err(why) => {
                self.journal.screen_asked(&by, Some(&why));
                vec![format!("couldn't ask {by} to take pi's screen: {why}")]
            }
        };
        self.modes.note = Some(note);
    }

    /// Asks the node how the cell at `address`, called `by`, is
    /// joined now its session has pi's screen, where that cell is
    /// shown as its record with nothing over it and no other cell
    /// is being opened; and gives what the line says of it.
    fn has_pi_s_screen(&mut self, address: &str, by: &str) -> Vec<String> {
        self.journal.screen_came(by, None);
        let has = format!("{by} has pi's screen");
        if self.cell.address != address {
            return vec![has, "its cell opens on it".to_owned()];
        }
        if !self.is_its_record() {
            return vec![has];
        }
        let free = self.page_is().is_none() && self.opening.is_none();
        if free && self.asks.send(Asked::Join(self.cell.clone())).is_ok() {
            self.recorded.screen = Some(address.to_owned());
            return vec![has, "joining it".to_owned()];
        }
        vec![has, RESTART.to_owned()]
    }

    /// Joins pi's screen in the place of the record of `cell`,
    /// where `words` answer the window's asking how it is joined
    /// now its session has one, and says so or why it isn't
    /// joined. Any other answer is given back to be read as ever:
    /// one of a cell not asked for so, and one that comes once the
    /// cell is shown no more or is its record no longer.
    ///
    /// # Errors
    ///
    /// The window's terminal couldn't be written to.
    pub(super) fn joins_pi_s_screen(
        &mut self,
        cell: &Cell,
        words: Joins,
    ) -> io::Result<Option<Joins>> {
        if self.recorded.screen.as_deref() != Some(cell.address.as_str()) {
            return Ok(Some(words));
        }
        self.recorded.screen = None;
        let shown = cell.address == self.cell.address && self.is_its_record();
        if !shown || self.page_is().is_some() {
            return Ok(Some(words));
        }
        let has = format!("{} has pi's screen", called(cell));
        let join = self.join + 1;
        let joined = words.map_err(|refused| told(&refused)).and_then(|words| {
            // Words that open its record again join no screen.
            let program = words.split_last().map(|(_session, program)| program);
            if program == Some(self.recorded.program.as_slice()) {
                return Err(vec!["its node says it has none still".to_owned()]);
            }
            let size = self.joined.size();
            let joined = self.recorded.joins(join, &words, size, &self.tell);
            joined.map_err(|why| vec![why.to_string()])
        });
        match joined {
            Ok(joined) => {
                self.join = join;
                self.rejoins.made(Instant::now());
                // What was last sought is his, not the screen's.
                joined.seeks_as(&self.joined);
                self.joined = joined;
                (self.went, self.cut, self.last) = (None, None, None);
                self.modes.note = Some(vec![has]);
                self.title_by_the_cell()?;
            }
            Err(why) => {
                let unjoined = format!("{has}, and nothing joined it");
                self.modes.note = Some(std::iter::once(unjoined).chain(why).collect());
            }
        }
        Ok(None)
    }
}
