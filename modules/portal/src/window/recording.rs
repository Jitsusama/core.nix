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
//! `:Record 3` shows the record of the third buffer's session over
//! the cell shown, whatever cell that is: a buffer keeps its
//! session's id once its cell is gone, and the record outlives the
//! session, so what was said in one that ended can still be read.
//! The row under the bar says whose record it is for as long as it
//! is shown, his own cell's and another's alike: a record's words
//! are not its cell's screen, and nothing on the page says which
//! session they are of. The cell under it is not the one he
//! reads then, so nothing he sends goes to it: an Escape meant for
//! the words before him would cancel a session he can't see. The
//! keys that begin typing over another session's record open his
//! line to that session instead (`recording/session.rs`).
//!
//! The program reads the log of a session on this machine, and asks
//! the window's own node for a session with no log here, at the
//! socket it's named. A record the node gave none of is a page
//! that says so and why, in the node's words, and stays until he
//! leaves it as he leaves any. One with no node to ask goes back
//! to its cell at once, and the line says why in what the program
//! said last.
//!
//! What the window told him is shown the same way, as a page the
//! same program writes (`messages`): it is of no session, and
//! nothing typed over it goes to the cell under it.
//!
//! A cell whose session has no screen of pi's is joined by the
//! program itself (`crate::record::unscreened`): its screen is its
//! record, with no page over it and nothing under. The program
//! takes no key, so the keys that begin typing open his line to
//! that session, and anything else sent it goes nowhere and is
//! said to (`Recorded::joins`).
//!
//! No frame is drawn of a page while its screen still says it
//! changes (`pouring`): a long one would come down the window
//! from its first row before he could read where the talk is.

use std::io::{self, Write};
use std::path::Path;
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};

use terminal_kit::Exit;
use terminal_kit::layout::cut;

use super::messages::Messages;
use super::{Ended, Said, Told, Window, hears};
use crate::cell::{Joined, Size};
use crate::cells::{self, Standing};
use crate::modes::{Does, Mode};
use crate::record::Inks;
use crate::record::unscreened::{self, KEPT};

mod pouring;
mod session;

use pouring::{Pouring, Reads};

/// How long a record let go is given before what it held is handed
/// back: its program is hung up on and its screen is freed by the
/// thread that read it as that ends, which nothing here waits for.
const ENDS: Duration = Duration::from_secs(2);

/// The most squares of a cell's name a note says, so the note's first
/// part fits a narrow line, as a note that names a cell it couldn't
/// join is cut.
const NAMED: usize = 24;

/// The most squares of a session's name the row under the bar says
/// while its record is shown: a name he gave a session, whole as
/// often as not, since its name is what he knows it by.
const WHOSE: usize = 60;

/// What the row under the bar says of a record shown after whose
/// it is, while it says nothing else: what goes back.
const BACK: &str = ":q goes back";

/// What the row under the bar says a record shown is, while it says
/// nothing else: that it is one, which nothing else on the screen
/// tells from the session itself, and whose, by the name its cell
/// has or had.
fn named(name: &str) -> String {
    match cut(name, WHOSE) {
        name if name.is_empty() => "record".to_owned(),
        name => format!("record of {name}"),
    }
}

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
    /// What the row under the bar has told him, which is a page
    /// the same program writes (`messages`).
    pub(super) told: Messages,
    /// The page the record's screen is taking, which no frame is
    /// drawn of until it has come.
    pub(super) pours: Pouring,
    /// The window's join whose cell is its own record, where the
    /// newest is (`joins`).
    own: Option<u64>,
    /// What the row under the line says of such a cell.
    owned: Vec<String>,
    /// The address of such a cell whose session has pi's screen
    /// now, while the node is asked how it is joined
    /// (`finding/screened.rs`).
    pub(super) screen: Option<String>,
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
    /// The session it is of, by id.
    session: String,
    /// What that session's cell is or was called.
    name: String,
    whose: Whose,
    /// The reads its screen said, and those the window heard.
    reads: Reads,
}

/// Whose words a page shown in a cell's place holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Whose {
    /// The session's of the cell under it.
    TheCell,
    /// Another buffer's session's.
    Another,
    /// The window's own: what it told him (`messages`).
    TheWindow,
}

impl Recorded {
    /// The program is the one that opens a session with no screen
    /// of pi's, named the socket of the node the window's cells are
    /// read from (`unscreened::program`).
    pub(super) fn of(socket: &Path) -> Self {
        Self {
            program: unscreened::program(socket),
            shown: None,
            count: 0,
            owed: None,
            ends: ENDS,
            told: Messages::default(),
            pours: Pouring::default(),
            own: None,
            owned: session::OWN.map(str::to_owned).to_vec(),
            screen: None,
        }
    }

    /// Joins a cell by `words` as the window's join `join`, and
    /// keeps whether that cell is its own record: one joined by
    /// this program and a session's id, as a session with no screen
    /// of pi's is opened (`crate::record::unscreened`). Its screen
    /// keeps a record's rows and is no viewer of a session. What
    /// its screen says is told `tell` as that join's.
    ///
    /// # Errors
    ///
    /// The words couldn't be run, and what is kept stands.
    pub(super) fn joins(
        &mut self,
        join: u64,
        words: &[String],
        size: Size,
        tell: &Sender<Told>,
    ) -> io::Result<Joined> {
        let program = words.split_last().map(|(_session, program)| program);
        let record = program == Some(self.program.as_slice());
        let hear = hears(tell, join);
        let joined = if record {
            Joined::start_keeping(words, size, KEPT, hear)
        } else {
            Joined::start(words, size, hear)
        }?;
        self.own = record.then_some(join);
        Ok(joined)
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

/// Whether what is sent is the cell's Escape, which cancels what pi
/// is doing: Escape alone, or as a terminal asked to tell its keys
/// apart spells it, pressed, held or let go. One spelt with another
/// key beside it, a colon after its number, is read as anything
/// else sent is: no terminal the window asks spells Escape so.
fn cancels(sent: &[u8]) -> bool {
    match sent {
        [0x1b] => true,
        [0x1b, b'[', b'2', b'7', told @ .., b'u'] => told.first().is_none_or(|next| *next == b';'),
        _ => false,
    }
}

impl<Out: Write> Window<Out> {
    /// Does what a key or a command asked of the record, and gives
    /// the rest to be done as ever. While a record is shown, what
    /// closes the window and what goes to the cell before this one
    /// go back to the cell instead: `:q` closes what he's in, as it
    /// closes the finder, and the cell is what he was in before.
    ///
    /// What is sent goes to the cell under the record where the
    /// record is that cell's own: its Escape cancels what pi is
    /// doing though the record is what he reads, and the record's
    /// program takes nothing typed, so its terminal would only write
    /// the bytes back over the page. They are spelt as the record's
    /// screen asks, which is as a terminal asked for nothing is sent
    /// them. Over the record of another session they go nowhere,
    /// and the line says so and why: the cell under is one he can't
    /// see, and the key was meant for what he reads; words are told
    /// what says them to that session. So it is over
    /// what the window told him, which is no cell's.
    /// It says nothing was cancelled only of the Escape that would
    /// have cancelled, and of anything else that nothing was sent.
    /// So it is at a cell that is its own record, with a page of
    /// its session over it or none: nothing is under it to hear.
    ///
    /// What asks which cell is shown is answered here too, and of
    /// the cell whether a record is shown over it or none.
    pub(super) fn recording(&mut self, does: Vec<Does>) -> Vec<Does> {
        // Keys just given over another's record open his line to it.
        self.opens_his_line();
        let mut rest = Vec::with_capacity(does.len());
        for does in does {
            // Ctrl+V is sent on like any key, or taken (`pasting`).
            let Some(does) = self.pasting(does) else {
                continue;
            };
            let (ended, own) = (self.joins_nothing(), self.is_its_record());
            match does {
                Does::Record(of) => self.records(of),
                Does::Say(words) => self.says_his_line(&words),
                Does::Screen => self.gives_it_pi_s_screen(),
                Does::Messages { clear, newest } => self.messages(clear, newest),
                Does::Names => self.says_which(),
                Does::Numbers => self.says_the_letter(),
                // A frame drawn over no frame before it is drawn whole.
                Does::Redraws => self.last = None,
                Does::Puts(times) => self.puts(times),
                Does::Leave | Does::Back | Does::Alternate if self.recorded.shown.is_some() => {
                    self.unrecords();
                }
                Does::Send(bytes) => match &self.recorded.shown {
                    // A session that ended hears nothing, on its
                    // screen or under its own record (rejoined.rs).
                    Some(shown) if shown.whose == Whose::TheCell && ended => self.says_it_ended(),
                    Some(shown) if shown.whose == Whose::TheCell && !own => {
                        shown.under.write(bytes);
                    }
                    // A wait keeps it, and it goes behind what
                    // one kept (rejoined/kept.rs).
                    None if self.keeps_typed() => self.keeps(bytes),
                    None if ended => self.says_it_ended(),
                    None if !own => {
                        self.sends_kept();
                        rest.push(Does::Send(bytes));
                    }
                    shown => {
                        let whose = shown.as_ref().map(|shown| shown.whose);
                        let cancels = cancels(&bytes);
                        let kept = if cancels { "cancelled" } else { "sent" };
                        let why = match whose {
                            Some(Whose::TheWindow) => "these are the ostiole's messages",
                            Some(Whose::Another) => "the record is another session's",
                            // Its own record, which takes no key.
                            _ => "this session has no screen of pi's",
                        };
                        let mut note = vec![format!("nothing {kept}"), why.to_owned()];
                        // Words for the session he reads have a road
                        // of their own (finding/saying.rs).
                        if whose != Some(Whose::TheWindow) && !cancels {
                            note.push(":Say tells it your words".to_owned());
                        }
                        self.modes.note = Some(note);
                    }
                },
                other => rest.push(other),
            }
        }
        rest
    }

    /// The session a record is asked of, what its cell is or was
    /// called, and whether that is the cell shown: the session
    /// shown with no number, and the session of the buffer numbered
    /// `of` with one, as the node's cell says it or, with no cell,
    /// as the buffer kept it. A buffer nothing is known of is named
    /// by its address and has no session. None, and said in his
    /// editor's words for it, where no buffer has the number.
    fn asked_of(&mut self, of: Option<u32>) -> Option<(String, String, bool)> {
        let shown = |window: &Self| {
            let cell = &window.cell;
            (cell.session.clone(), cell.name.clone(), true)
        };
        let Some(number) = of else {
            return Some(shown(self));
        };
        let Some(address) = self.buffers.numbered(number).map(str::to_owned) else {
            self.modes
                .stand(&[&format!("E86: Buffer {number} does not exist")]);
            return None;
        };
        if address == self.cell.address {
            return Some(shown(self));
        }
        let held = cells::at(&self.held, &address).map(|cell| (cell.session, cell.name));
        let was = self.buffers.was(&address);
        let kept = || was.map(|was| (was.session.clone(), was.name.clone()));
        let (session, name) = held.or_else(kept).unwrap_or_default();
        let name = if name.is_empty() { address } else { name };
        Some((session, name, false))
    }

    /// Shows a session's record in the place of the cell shown: the
    /// session shown's, or that of the buffer numbered `of`. Over a
    /// record of another session it takes that one's place, and
    /// over one of the same session nothing changes.
    fn records(&mut self, of: Option<u32>) {
        let Some((session, name, own)) = self.asked_of(of) else {
            return;
        };
        let noted = cut(&name, NAMED);
        if session.is_empty() {
            self.modes
                .stand(&[&format!("{noted} has no session to read")]);
            return;
        }
        let shown = self.recorded.shown.as_ref();
        if shown.is_some_and(|shown| shown.session == session) {
            return;
        }
        let mut words = self.recorded.program.clone();
        words.push(session.clone());
        let whose = if own { Whose::TheCell } else { Whose::Another };
        let says = [&*named(&name), BACK];
        if let Err(why) = self.covers(&words, says, whose, &session, &name) {
            let failed = format!("couldn't read the record of {noted}");
            self.modes.stand(&[&failed, &why.to_string()]);
        }
    }

    /// Runs `words` on a screen of the window's own, and shows that
    /// in the place of the cell shown, or of the page already over
    /// it: a page of `whose` words, of `session` where it is one's
    /// record and of the cell called `name`. The row under the bar
    /// `says` what it is while it says nothing else.
    ///
    /// # Errors
    ///
    /// The program couldn't be started, and the cell is shown.
    pub(super) fn covers(
        &mut self,
        words: &[String],
        says: [&str; 2],
        whose: Whose,
        session: &str,
        name: &str,
    ) -> io::Result<()> {
        self.uncovers();
        let join = u64::MAX - self.recorded.count;
        let reads = Reads::default();
        let heard = reads.counted(hears(&self.tell, join));
        let mut joined = Joined::start_keeping(words, self.joined.size(), KEPT, heard)?;
        // A session's record is headed by what he typed, which its
        // page draws on a ground of its own: the list of its parts
        // is of those, and the keys from part to part go by them.
        let his = Inks::of(&self.theme).his();
        if let Some(ground) = his.filter(|_| whose != Whose::TheWindow) {
            joined.heads(ground);
        }
        self.recorded.count += 1;
        // What was last sought is his, not the cell's.
        joined.seeks_as(&self.joined);
        self.modes.stand(&says);
        self.recorded.shown = Some(Shown {
            join,
            under: std::mem::replace(&mut self.joined, joined),
            cell: self.join,
            ended: None,
            says: says.map(str::to_owned).to_vec(),
            session: session.to_owned(),
            name: name.to_owned(),
            whose,
            reads,
        });
        self.last = None;
        Ok(())
    }

    /// Shows the cell again, as it is now, in the place of the
    /// record over it, and names it over its screen where the record
    /// was another session's: that session is what he read last and
    /// what the row under the bar named. Back from the cell's own
    /// record nothing is said over it, since the row named that
    /// cell's session all the while and he went to no other.
    fn unrecords(&mut self) {
        if self.uncovers() == Some(false) {
            self.names_the_cell(Instant::now());
        }
    }

    /// Puts the cell's own screen back in the place of the record
    /// over it, where one is, and says whether the record was that
    /// cell's own, which the record of another session isn't. The
    /// page's program is hung up on, as a cell left is, and ends.
    fn uncovers(&mut self) -> Option<bool> {
        let shown = self.recorded.shown.take()?;
        self.recorded.let_go();
        let mut cell = shown.under;
        // The window may have changed its size over the record.
        cell.resize(self.joined.size());
        cell.seeks_as(&self.joined);
        self.joined = cell;
        self.last = None;
        Some(shown.whose != Whose::Another)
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
            Said::Wakeup => {
                shown.reads.heard();
                self.recorded.pours.came(Instant::now());
            }
            Said::ChildExit(status) => shown.ended = status.code(),
            Said::Exit => {
                let ended = shown.ended;
                let name = cut(&shown.name, NAMED);
                // The program ends so for a session with no log here
                // and no node it could name to ask, having written
                // why last. A node's refusal never ends it: that is
                // a page of the program's, which stays.
                let nowhere = ended == Some(i32::from(Exit::NotFound.code()));
                let note = match shown.whose {
                    Whose::TheWindow => "the messages ended".to_owned(),
                    _ if nowhere => format!("{name}'s record isn't on this machine"),
                    _ => format!("the record of {name} ended"),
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

    /// When a frame may next be drawn, while the record shown is
    /// still taking a page at `now`: none where no record is shown
    /// or its page has come.
    pub(super) fn record_comes(&self, now: Instant) -> Option<Instant> {
        self.recorded.shown.as_ref()?;
        let pours = &self.recorded.pours;
        if self.read_is_unheard() {
            pours.until_heard(now)
        } else {
            pours.until(now)
        }
    }

    /// Whether the screen of the record shown has said a read the
    /// window is yet to hear.
    pub(super) fn read_is_unheard(&self) -> bool {
        let shown = self.recorded.shown.as_ref();
        shown.is_some_and(|shown| shown.reads.waits())
    }

    /// Whether a frame may be drawn now: any where no record is
    /// shown, and of a record only once its page has come.
    pub(super) fn record_came(&self) -> bool {
        if self.recorded.shown.is_some() {
            // A screen says a read while it still holds itself, so
            // once it was had here every read it took before has
            // been said, heard or not, and none is half taken.
            let _had = self.joined.mode();
        }
        self.record_comes(Instant::now()).is_none()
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
    /// newest, as giving it the keys always shows it; over another
    /// session's record they open his line to it and are never the
    /// cell's (`opens_his_line`), as they do once a cell that is
    /// its own record is shown. With no record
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
            // A cell that is its own record takes none either.
            self.opens_his_line();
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

    /// Whether what he looks at is the screen of the cell shown: no
    /// record is read over it, and it isn't its own record. A look
    /// silences a bell only for what is in front of him (ruled 18
    /// December 2026), and a record's page writes nothing its
    /// session asks him. So a cell shown as its record is said
    /// looked at for nothing, his line to it open or not, and what
    /// its session comes to ask rings as from a cell he can't see.
    fn looks_at_its_screen(&self) -> bool {
        !self.reads_a_record() && !self.is_its_record()
    }

    /// Says which cell the window is on, looked at or not, and
    /// that he looks at it where `looks` and its screen is what is
    /// in front of him; else that he looks at none. Gives whether
    /// what is said of his look changed by it.
    pub(super) fn says_his_look(&mut self, looks: bool) -> bool {
        self.shows.runs_on(&self.cell.address);
        if looks && self.looks_at_its_screen() {
            self.shows.keep(&self.cell.address)
        } else {
            self.shows.gone()
        }
    }

    /// What the line says of the record shown, while it says nothing
    /// else: that it is one, and what goes back.
    pub(super) fn record_says(&self) -> Option<&[String]> {
        let shown = self.recorded.shown.as_ref()?;
        Some(shown.says.as_slice())
    }

    /// Whether the cell shown is its own record: its session has no
    /// screen of pi's, and the window joined it by the program that
    /// writes one (`Recorded::joins`).
    pub(super) fn is_its_record(&self) -> bool {
        self.recorded.own == Some(self.join)
    }

    /// What the row under the line says of a cell that is its own
    /// record. A page over it says its own first (`rests`).
    pub(super) fn own_says(&self) -> Option<&[String]> {
        let own = self.is_its_record();
        own.then_some(self.recorded.owned.as_slice())
    }

    /// How what's shown stands, as the bar's counts are told it. A
    /// cell shown says how it stands on its own screen, so the bar
    /// leaves it out of those that need him; a record says how no
    /// cell stands, its own included, so under one none is left out
    /// and the cell under it is counted with the rest.
    pub(super) fn shown_stands(&self) -> Standing {
        match self.recorded.shown {
            Some(_) => Standing::Unsaid,
            None => self.shown_standing(),
        }
    }

    /// How many cells need Joel and how many are stuck, as the node
    /// last said; none while it isn't answering. A cell elsewhere
    /// that wants him only to have seen a look that asks nothing
    /// is counted out, as next passes it (waiting.rs).
    pub(super) fn counts(&self) -> Option<(usize, usize)> {
        let (needs, stuck) = cells::wanting(&self.held);
        self.answering
            .then(|| (needs.saturating_sub(self.counted_out()), stuck))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_program_is_the_one_that_opens_a_session_with_no_screen_of_pi_s() {
        let socket = Path::new("/run/user/1000/mycelium/home.sock");
        let program = Recorded::of(socket).program;
        assert_eq!(program, unscreened::program(socket), "the window's own");
    }

    #[test]
    fn a_record_is_said_by_its_session_s_name_cut_at_a_word_and_alone_with_none() {
        assert_eq!(named("Gate on a Room"), "record of Gate on a Room");
        assert_eq!(named(""), "record", "a session nothing names");
        let long = named(&"mirror ".repeat(20));
        let whole = format!("record of {}mirror\u{2026}", "mirror ".repeat(7));
        assert_eq!(long, whole, "a long name, cut at a word");
        // A name is its session's own words, another's as often
        // as not: nothing in it acts on the terminal or ends the row.
        let acts = named("Gate\u{1b}[2J on\na Room");
        assert_eq!(acts, "record of Gate[2J on a Room", "a name that acts");
    }
}
