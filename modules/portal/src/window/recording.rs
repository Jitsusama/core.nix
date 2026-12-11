//! The window's side of a session's record: `:Record` shows, in the
//! place of the cell shown, all that was said in its session from
//! the talk's first word (`crate::record`), and going back shows the
//! cell again as it was left.
//!
//! The record is joined as a cell is: the program that writes it
//! (`src/bin/portal-record.rs`) runs on a pseudo-terminal of the
//! window's own, and its screen takes the cell's screen's place. So
//! every key that moves over a cell's screen, searches it, selects
//! and copies from it moves over the record, with no key of its own
//! and nothing here that moves a cursor. The cell stays joined under
//! it, and what it says meanwhile is answered as ever.
//!
//! A record is read from its first word, where a cell is read at
//! its newest, so its screen keeps more lines than a cell's does
//! (`KEPT`), and the program is told how many: a record longer
//! still is written as its newest rows under a first row that says
//! how many came before, so `gg` never lands on a start that isn't
//! the talk's with nothing said.
//!
//! A long record's screen holds far more than a cell's: forty
//! thousand rows were measured at some hundred and thirty megabytes.
//! The allocator keeps that for the next record once this one is
//! let go, and the machine never has it back, so the window hands
//! it back itself a moment after (`given_back`).
//!
//! The program reads the log of a session on this machine, and asks
//! the window's own node for a session with no log here, at the
//! socket it's named. A record nobody gave goes back to its cell at
//! once, and the line says why in what the program said last: the
//! node's refusal, in the node's words.

use std::io::{self, Write};
use std::path::Path;
use std::time::{Duration, Instant};

use terminal_kit::Exit;
use terminal_kit::layout::cut;

use super::{Ended, Said, Told, Window};
use crate::cell::Joined;
use crate::modes::{Does, Mode};

/// The program that writes a session's record, as it's named beside
/// the portal's own.
const PROGRAM: &str = "portal-record";

/// The rows a record's screen keeps once they've scrolled off its
/// top, ten times a cell's: a long session's record ran to forty
/// thousand rows at a hundred and thirty-nine squares. A row is
/// held only once it's written, so a short record costs no more
/// for it.
const KEPT: usize = 100_000;

/// How long a record let go is given before what it held is handed
/// back: its program is hung up on and its screen is freed by the
/// thread that read it as that ends, which nothing here waits for.
const ENDS: Duration = Duration::from_secs(2);

/// The most squares of a cell's name a note says, so the note's first
/// part fits a narrow line, as a note that names a cell it couldn't
/// join is cut.
const NAMED: usize = 24;

/// What the window holds of the record it can show.
pub(super) struct Recorded {
    /// The words that run the program that writes a record, before
    /// the session's id.
    pub(super) program: Vec<String>,
    /// The record shown, while one is.
    shown: Option<Shown>,
    /// How many records the window has shown.
    count: u64,
    /// When a record was let go whose rows are still to be handed
    /// back.
    pub(super) owed: Option<Instant>,
    /// How long after it was let go they are.
    pub(super) ends: Duration,
}

/// A record that stands in its cell's place.
struct Shown {
    /// Which join its screen says what it says as: counted down from
    /// the greatest, as the cells' joins are counted up from none,
    /// so neither is ever heard as the other.
    join: u64,
    /// The cell's own join, kept while the record is over it.
    under: Joined,
    /// Which of the window's joins that is.
    cell: u64,
    /// The code the program ended with, once it has.
    ended: Option<i32>,
    /// What the line says while nothing else is said on it.
    says: Vec<String>,
}

impl Recorded {
    /// The program is the one beside the portal's own, as the two
    /// are installed, so the record is read by the code the window
    /// was built with, whatever his path names. It is named the
    /// socket of the node the window's cells are read from, to ask
    /// for a session whose log isn't on this machine: a socket whose
    /// path is no text can't be named in words, and none is. It is
    /// told the rows its screen keeps, to cut a longer record by.
    pub(super) fn of(socket: &Path) -> Self {
        let beside = std::env::current_exe().ok().and_then(|portal| {
            let program = portal.with_file_name(PROGRAM);
            program.to_str().map(str::to_owned)
        });
        let mut program = vec![beside.unwrap_or_else(|| PROGRAM.to_owned())];
        program.extend(["--keeps".to_owned(), KEPT.to_string()]);
        if let Some(socket) = socket.to_str() {
            program.extend(["--socket".to_owned(), socket.to_owned()]);
        }
        Self {
            program,
            shown: None,
            count: 0,
            owed: None,
            ends: ENDS,
        }
    }

    /// Has what the record let go now held handed back once it has
    /// ended.
    fn let_go(&mut self) {
        self.owed = Some(Instant::now());
    }

    /// Hands back what a record let go held, once it has had its
    /// time to end.
    fn gives_back(&mut self) {
        if self
            .owed
            .is_some_and(|let_go| let_go.elapsed() >= self.ends)
        {
            self.owed = None;
            given_back();
        }
    }
}

/// Hands the machine back the memory the allocator holds free. A
/// record let go frees its screen's rows to the allocator, which
/// keeps them for the process: measured, a window that had shown
/// one long record stayed a hundred and thirty megabytes larger
/// until it closed, and was back to its size a moment after this.
#[cfg(target_env = "gnu")]
fn given_back() {
    // SAFETY: it takes no pointer and touches no memory in use; it
    // gives back whole pages the allocator holds free.
    unsafe {
        libc::malloc_trim(0);
    }
}

/// Another allocator than glibc's hands back what it frees itself.
#[cfg(not(target_env = "gnu"))]
fn given_back() {}

impl<Out: Write> Window<Out> {
    /// Does what a key or a command asked of the record, and gives
    /// the rest to be done as ever. While a record is shown, what
    /// closes the window and what goes to the cell before this one
    /// go back to the cell instead: `:q` closes what he's in, as it
    /// closes the finder, and the cell is what he was in before.
    ///
    /// What is sent goes to the cell under the record: its Escape
    /// cancels what pi is doing though the record is what he reads,
    /// and the record's program takes nothing typed, so its terminal
    /// would only write the bytes back over the page. They are spelt
    /// as the record's screen asks, which is as a terminal asked for
    /// nothing is sent them.
    pub(super) fn recording(&mut self, does: Vec<Does>) -> Vec<Does> {
        let mut rest = Vec::with_capacity(does.len());
        for does in does {
            match does {
                Does::Record => self.records(),
                Does::Leave | Does::Back if self.recorded.shown.is_some() => self.unrecords(),
                Does::Send(bytes) => match &self.recorded.shown {
                    Some(shown) => shown.under.write(bytes),
                    None => rest.push(Does::Send(bytes)),
                },
                other => rest.push(other),
            }
        }
        rest
    }

    /// Shows the record of the session shown in its cell's place.
    fn records(&mut self) {
        if self.recorded.shown.is_some() {
            return;
        }
        let name = cut(&self.cell.name, NAMED);
        if self.cell.session.is_empty() {
            self.modes
                .stand(&[&format!("{name} has no session to read")]);
            return;
        }
        let join = u64::MAX - self.recorded.count;
        let tell = self.tell.clone();
        let mut words = self.recorded.program.clone();
        words.push(self.cell.session.clone());
        let joined = Joined::start_keeping(&words, self.joined.size(), KEPT, move |said| {
            // A window that has closed hears nothing more.
            let _ = tell.send(Told::Cell(join, said));
        });
        match joined {
            Ok(joined) => {
                self.recorded.count += 1;
                // What was last sought is his, not the cell's.
                joined.seeks_as(&self.joined);
                let says = vec![format!("record of {name}"), ":q goes back".to_owned()];
                let parts: Vec<&str> = says.iter().map(String::as_str).collect();
                self.modes.stand(&parts);
                self.recorded.shown = Some(Shown {
                    join,
                    under: std::mem::replace(&mut self.joined, joined),
                    cell: self.join,
                    ended: None,
                    says,
                });
                self.last = None;
            }
            Err(why) => {
                let failed = format!("couldn't read the record of {name}");
                self.modes.stand(&[&failed, &why.to_string()]);
            }
        }
    }

    /// Shows the cell again, as it is now, in the place of its
    /// record. The record's program is hung up on, as a cell left
    /// is, and ends.
    fn unrecords(&mut self) {
        let Some(shown) = self.recorded.shown.take() else {
            return;
        };
        self.recorded.let_go();
        let mut cell = shown.under;
        // The window may have changed its size over the record.
        cell.resize(self.joined.size());
        cell.seeks_as(&self.joined);
        self.joined = cell;
        self.last = None;
        self.names_the_cell(Instant::now());
    }

    /// Whether a join's screen is one a record shown has the window
    /// hear apart: the record's own, or the cell's under it.
    pub(super) fn in_record(&self, join: u64) -> bool {
        let shown = self.recorded.shown.as_ref();
        shown.is_some_and(|shown| join == shown.join || join == self.join)
    }

    /// Hears what a screen said while a record is shown. The cell
    /// under it is answered as ever, on its own screen, and one that
    /// ends is shown again first, since its end is the window's. The
    /// record asks nothing of its terminal; its end goes back to the
    /// cell and says why it ended.
    pub(super) fn record_said(&mut self, join: u64, said: Said) -> io::Result<Option<Ended>> {
        let Some(shown) = self.recorded.shown.as_mut() else {
            return Ok(None);
        };
        if join != shown.join {
            if matches!(said, Said::Exit) {
                self.unrecords();
            }
            self.under();
            self.first_drawn(&said);
            let ended = self.said(said);
            self.under();
            return ended;
        }
        match said {
            Said::ChildExit(status) => shown.ended = status.code(),
            Said::Exit => {
                let ended = shown.ended;
                let name = cut(&self.cell.name, NAMED);
                // The program ends so for a session with no log here
                // whose node gave none, having written why last: the
                // node's own sentence where it refused, which names
                // the machine the session runs on.
                let note = if ended == Some(i32::from(Exit::NotFound.code())) {
                    format!("{name}'s record isn't on this machine")
                } else {
                    format!("the record of {name} ended")
                };
                let mut note = vec![note, self.last_said()];
                note.retain(|part| !part.is_empty());
                self.unrecords();
                let parts: Vec<&str> = note.iter().map(String::as_str).collect();
                self.modes.stand(&parts);
            }
            _ => {}
        }
        Ok(None)
    }

    /// Puts the cell's own screen in the record's place, or back
    /// under it, while a record is shown: asked twice about what the
    /// cell said, so it's answered on its own screen.
    fn under(&mut self) {
        if let Some(shown) = self.recorded.shown.as_mut() {
            std::mem::swap(&mut self.joined, &mut shown.under);
        }
    }

    /// Keeps the record to the cell it's of and to the keys being
    /// the window's, asked after anything the window hears. Another
    /// cell opened took its place, and the cell it was over is left
    /// as any cell left is. Keys given back are given to the cell,
    /// since a record takes none, so the cell is shown again at its
    /// newest, as giving it the keys always shows it. With no record
    /// shown, what the last one let go held is handed back once it
    /// has ended.
    pub(super) fn record_kept(&mut self) {
        let Some(shown) = self.recorded.shown.as_ref() else {
            self.recorded.gives_back();
            return;
        };
        if shown.cell != self.join {
            self.recorded.shown = None;
            self.recorded.let_go();
        } else if self.modes.mode == Mode::Cell {
            self.unrecords();
            self.joined.newest();
        }
    }

    /// Whether what he looks at is a record and not the cell under
    /// it: one is shown over the cell the window is on, and the keys
    /// are the window's. The shell is then told no cell is looked
    /// at, so a cell that comes to want him under its record rings
    /// as one he can't see does. Keys given back show the cell as
    /// the same key is heard, so it's said looked at from that key.
    pub(super) fn reads_a_record(&self) -> bool {
        let shown = self.recorded.shown.as_ref();
        shown.is_some_and(|shown| shown.cell == self.join) && self.modes.mode != Mode::Cell
    }

    /// What the line says of the record shown, while it says nothing
    /// else: that it is one, of which cell, and what goes back.
    pub(super) fn record_says(&self) -> Option<&[String]> {
        let shown = self.recorded.shown.as_ref()?;
        Some(shown.says.as_slice())
    }
}

#[cfg(test)]
mod tests {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;

    use super::*;

    #[test]
    fn the_program_is_named_the_socket_of_the_window_s_own_node() {
        let socket = "/run/user/1000/mycelium/home.sock";
        let program = Recorded::of(Path::new(socket)).program;
        assert!(program[0].ends_with(PROGRAM), "the program: {program:?}");
        let keeps = KEPT.to_string();
        let told = ["--keeps", keeps.as_str(), "--socket", socket];
        assert_eq!(program[1..], told, "its rows and its node's socket");
        // A path that is no text can't be a word of the program's.
        let odd = Path::new(OsStr::from_bytes(b"/run/\xff.sock"));
        assert_eq!(Recorded::of(odd).program.len(), 3, "no socket named");
    }
}
