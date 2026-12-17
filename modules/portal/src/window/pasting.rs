//! Ctrl+V over a cell on another machine. pi pastes at Ctrl+V by
//! reading the clipboard of the machine it runs on, which for a
//! session on another machine is one Joel never copied to: the key
//! reached it and nothing was pasted, with nothing said (Joel,
//! 2026-12-12: "i'm noticing on some cells in the portal that I
//! cannot paste in screenshots, ctrl-v does nothing. we need this
//! to work regardless of where the cell is").
//!
//! So over such a cell the key is the window's: it reads the
//! clipboard of the desktop it runs on (clipboard.rs), on a thread
//! of its own, and hands the cell what pi would have put there.
//! Words go in as a paste. A picture is carried to the cell's
//! machine on another thread (crossing.rs), the row under the bar
//! saying so while it goes, and the path it lies at there goes in
//! as pi's own paste types one. Whatever it can't hand over is said
//! on the row under the bar, so the key never does nothing unsaid.
//!
//! Over a cell on this machine the key stays the cell's, as every
//! other key is: its own paste reads the clipboard he copied to.
//!
//! A portal that can read no clipboard still takes the key where
//! the cell's own paste would read a machine he isn't at, and says
//! on the row under the bar that nothing was pasted and why: over
//! a cell on another machine, and through ssh over any cell, the
//! cell beside it then running on a machine he isn't at too. Left
//! the cell's there, the key did nothing unsaid. Through ssh the
//! row says what puts words in all the same: his terminal's own
//! paste, which comes as words on the terminal's wire.
//!
//! A cell is on another machine where its own record, as the
//! node's watch of its cells says it, names a machine that isn't
//! the one the node runs on (crossing/here.rs). That watch is all
//! a window holds of the node: it holds no session's record, whose
//! `here` said this once and was never there to read, so the key
//! did nothing over every cell (Joel's portal, 2026-12-12).
//!
//! His editor's `p` in Normal goes the same road over any cell,
//! here or on another machine: in a terminal's buffer it types the
//! register into what runs there, and his register is the
//! clipboard where he is. So the clipboard is read and its words
//! go in as a paste, a count before the key that often as one
//! paste, as his editor sends them; a picture goes as Ctrl+V's
//! does to a cell on another machine, and a cell on this one is
//! handed Ctrl+V itself, the key its own paste reads the clipboard
//! at, since the clipboard is that machine's too. Over a record,
//! which is a page nothing changes, it says what his editor says
//! of a put there.

use std::io::Write;
use std::sync::mpsc::Sender;

use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use terminal_kit::layout::one_line;

use super::{Told, Window};
use crate::clipboard::{self, Held, Read, Unread};
use crate::crossing;
use crate::crossing::here::Known;
use crate::keys;
use crate::modes::Does;
use crate::node::keyed::Keyed;
use crate::reach::Reach;

/// What the row under the bar says a paste came to where it put
/// nothing in the cell, before why.
const NOTHING: &str = "nothing pasted";

/// What it says where the clipboard held nothing, in Neovim's own
/// words for `"+p` then (0.12.6), `+` being the register his
/// editor names the clipboard by.
const EMPTY: &str = "E353: Nothing in register +";

/// Why a put puts nothing in a portal on no Wayland desktop, which
/// has no program to read a clipboard by (clipboard.rs).
const UNREAD: &str = "the ostiole reads no clipboard where it runs";

/// Why one puts nothing in a portal run through ssh, where the
/// clipboard it could read is a machine's he isn't at, and what
/// puts words in all the same.
const OVER_SSH: [&str; 2] = [
    "over ssh the ostiole can't read the clipboard you copied to",
    "your terminal's own paste puts words in while the cell has the keys",
];

/// What it says while a picture is on its way to a cell's machine,
/// before that machine's name: which one takes a picture of his is
/// his to see, and a cell's name doesn't say it.
const SENDING: &str = "sending the picture to";

/// What it says of a picture put over a cell that runs beside the
/// portal, or whose record names no machine: pi's own paste reads
/// the clipboard there, so the cell is handed the key it pastes
/// at, and whether it pasted is the cell's to show.
const BESIDE: &str = "handed the cell its own Ctrl+V for the picture";

/// Why one goes nowhere before the node has said which machine it
/// runs on: no cell is yet told from one on another.
const UNSAID: &str = "the node hasn't said yet which machine this one is";

/// Why none ever goes where the node refuses to list its machines,
/// as one from before it kept them does.
const UNLISTED: &str = "the node doesn't say which machine this one is";

/// Where the session of the cell shown runs, as far as the node
/// has said.
enum Runs {
    /// On another machine than the node's, by its name on one line.
    Afar(String),
    /// On the node's own, or on none its record names.
    Beside,
    /// Nowhere known: the node hasn't said which machine is its own.
    Unsaid,
    /// Nowhere known, and the node won't say.
    Unlisted,
}

/// How a window reads the clipboard of the desktop it runs on.
pub(super) struct Clipboard {
    /// The program that reads it, or why this portal reads none
    /// where it runs (clipboard.rs).
    pub(super) with: Result<&'static str, Unread>,
    /// Where a read of it is asked, on a thread that waits on the
    /// program in the window's place.
    pub(super) asks: Sender<clipboard::Ask>,
    /// Where a picture read is sent to be carried to its cell's
    /// machine, on a thread that waits on the node's runs.
    pub(super) sends: Sender<crossing::Ask>,
    /// The machine the window's node runs on, once it has said.
    pub(super) here: crossing::here::Here,
    /// Where that node is told of a key of his that went to a
    /// cell (typing.rs), kept here beside the machine he sits at:
    /// the word names where the cell's session runs.
    pub(super) keyed: Keyed,
}

impl Clipboard {
    /// The clipboard here, read on a thread that has the window
    /// told what each read held, and a thread that carries a
    /// picture by runs asked of the node `reach` names and tells
    /// the window where it lies as a read of its own, and that node
    /// asked which machine it runs on. A window that has closed
    /// hears nothing more.
    pub(super) fn telling(tell: &Sender<Told>, reach: &Reach) -> Self {
        let pasted = |tell: Sender<Told>| {
            move |read| {
                let _ = tell.send(Told::Pasted(read));
            }
        };
        let runs = Box::new(crossing::ran);
        Self {
            with: clipboard::here(|name| std::env::var(name).ok()),
            asks: clipboard::reading(pasted(tell.clone())),
            sends: crossing::sending(reach.clone(), runs, pasted(tell.clone())),
            here: crossing::here::Here::asked(reach.node.clone(), crossing::here::AGAIN),
            keyed: Keyed::telling(reach.node.clone()),
        }
    }
}

/// What the row under the bar says of a paste in a portal that
/// reads no clipboard, by why it reads none.
fn unread(why: Unread) -> Vec<String> {
    let why: &[&str] = match why {
        Unread::Ssh => &OVER_SSH,
        Unread::Desk => &[UNREAD],
    };
    let said = [NOTHING].iter().chain(why);
    said.map(|part| (*part).to_owned()).collect()
}

impl<Out: Write> Window<Out> {
    /// Where the session of the cell shown runs: the machine its
    /// cell's record names, held against the node's own. The cell
    /// shown is read from that record at each word of the node's,
    /// so the record is its session's.
    fn runs(&self) -> Runs {
        let here = match self.clipboard.here.known() {
            Known::Named(here) => here,
            Known::Unsaid => return Runs::Unsaid,
            Known::Unlisted => return Runs::Unlisted,
        };
        let machine = self.machine();
        if machine.is_empty() || machine == here {
            Runs::Beside
        } else {
            Runs::Afar(machine)
        }
    }

    /// The machine the record of the cell shown names, on one line
    /// as the node's own is kept, and nothing where it names none.
    fn machine(&self) -> String {
        let record = self.held.get(&format!("cell:{}", self.cell.address));
        let machine = record.and_then(|cell| cell.get("machine")?.as_str());
        one_line(machine.unwrap_or_default()).trim().to_owned()
    }

    /// The machine the session of the cell shown runs on, as the
    /// node is told it of a key that went there: the one its cell's
    /// record names, or the node's own where the record names none
    /// and the node has said which that is. None where neither
    /// says.
    pub(super) fn runs_on(&self) -> Option<String> {
        let machine = self.machine();
        if !machine.is_empty() {
            return Some(machine);
        }
        match self.clipboard.here.known() {
            Known::Named(here) => Some(here.to_owned()),
            Known::Unsaid | Known::Unlisted => None,
        }
    }

    /// Takes Ctrl+V from a cell on another machine: pressed, it
    /// asks what the clipboard here holds, or says why this portal
    /// reads none, and held on or let go it does nothing more,
    /// since the cell never heard it pressed. A portal run through
    /// ssh takes it from any cell and says why. Anywhere else the
    /// key is the cell's and is sent on, as is anything `does` that
    /// is no such key.
    pub(super) fn pasting(&mut self, does: Does) -> Option<Does> {
        let Does::Pastes { sent, pressed } = does else {
            return Some(does);
        };
        let afar = matches!(self.runs(), Runs::Afar(_));
        match self.clipboard.with {
            Ok(with) if afar => {
                if pressed {
                    self.asks(with, 1);
                }
            }
            Err(why) if afar || why == Unread::Ssh => {
                if pressed {
                    self.modes.note = Some(unread(why));
                }
            }
            _ => return Some(Does::Send(sent)),
        }
        None
    }

    /// Asks what the clipboard here holds for the cell shown, its
    /// words `times` over, by the program that reads it. A session
    /// that ended is put nothing, which is said as of a key typed
    /// to it (rejoined.rs), and no clipboard is read for it; one
    /// whose wait keeps what he types is read for, as its wait
    /// keeps what is put too (rejoined/kept.rs).
    fn asks(&mut self, with: &'static str, times: u32) {
        if self.joins_nothing() && !self.keeps_typed() {
            self.says_it_ended();
            return;
        }
        let address = self.cell.address.clone();
        let ask = clipboard::Ask {
            with,
            address,
            times,
        };
        if self.clipboard.asks.send(ask).is_err() {
            // A thread that has gone reads nothing.
            let why = "the thread that reads the clipboard has gone".to_owned();
            self.modes.note = Some(vec![NOTHING.to_owned(), why]);
        }
    }

    /// Puts what is copied where he is into the cell shown, `times`
    /// over, as his editor's `p` puts a register into what runs in
    /// a terminal's buffer: the clipboard is asked, and what it
    /// held is handed over as Ctrl+V's is (`pasted`), wherever the
    /// cell runs. Over a record it says his editor's words for a
    /// put into a page that takes no change, and in a portal that
    /// reads no clipboard that nothing was pasted and why.
    pub(super) fn puts(&mut self, times: u32) {
        if self.reads_a_record() {
            self.modes.changes_nothing();
            return;
        }
        match self.clipboard.with {
            Ok(with) => self.asks(with, times),
            Err(why) => self.modes.note = Some(unread(why)),
        }
    }

    /// Sends a picture the clipboard held on its way to the machine
    /// of the cell shown, to lie in its session's folder there, and
    /// gives what the row says meanwhile, which names that machine.
    /// A cell beside the portal is handed Ctrl+V in its place, as
    /// its terminal would send it, and the row says that.
    fn sends(&mut self, ends: &'static str, bytes: Vec<u8>) -> Result<String, String> {
        // Once the node has said which machine is its own, the key
        // pressed again finds where the cell runs.
        let machine = match self.runs() {
            Runs::Afar(machine) => machine,
            Runs::Beside => {
                let key = KeyEvent::new(KeyCode::Char('v'), KeyModifiers::CONTROL);
                let typed = keys::typed(&Event::Key(key), self.joined.mode());
                self.joined.write(typed.unwrap_or_default());
                return Ok(BESIDE.to_owned());
            }
            Runs::Unsaid => return Err(format!("{UNSAID}; {}", crossing::AGAIN)),
            Runs::Unlisted => return Err(format!("{UNLISTED}; {}", crossing::UNMENDED)),
        };
        let said = format!("{SENDING} {machine}");
        let ask = crossing::Ask {
            address: self.cell.address.clone(),
            session: self.cell.session.clone(),
            machine,
            ends,
            bytes,
        };
        let sent = self.clipboard.sends.send(ask);
        let gone = |_| "the thread that sends a picture has gone; :restart starts it".to_owned();
        sent.map(|()| said).map_err(gone)
    }

    /// Hands the cell what the clipboard held when he pressed
    /// Ctrl+V over it: words, as a paste. A picture is sent on its
    /// way to the cell's machine, which the row under the bar says
    /// until the path it lies at there comes back as words of its
    /// own. Nothing at all, a clipboard that couldn't be read or a
    /// picture that couldn't be sent is said on the row under the
    /// bar, and so is a read that came back once another cell was
    /// shown, or this one's record, which is pasted nowhere: it was
    /// meant for the cell he pressed over, and what he can't see
    /// isn't typed into. Each is said after «nothing pasted». What
    /// was read for a session that has ended since goes nowhere
    /// either, a picture to no machine, and is said as a key is.
    /// Words read for a session whose wait keeps what he types are
    /// kept with it, as the paste its screen last asked for, behind
    /// what he typed before they came; a picture then goes nowhere.
    pub(super) fn pasted(&mut self, read: Read) {
        let moved = read.address != self.cell.address || self.reads_a_record();
        let keeps = !moved && self.keeps_typed();
        let picture = matches!(read.held, Ok(Held::Picture { .. }));
        let nowhere = if keeps { picture } else { self.joins_nothing() };
        if !moved && nowhere {
            self.says_it_ended();
            return;
        }
        let why = match read.held {
            _ if moved => format!("{} is no longer the cell shown", read.address),
            Ok(Held::Words(words)) => {
                let typed = keys::typed(&Event::Paste(words), self.joined.mode());
                let typed = typed.unwrap_or_default();
                if keeps {
                    self.keeps(typed);
                    return;
                }
                self.joined.write(typed);
                // A picture's path has come: it is on its way no more.
                let note = self.modes.note.as_deref();
                if matches!(note, Some([said]) if said.starts_with(SENDING)) {
                    self.modes.note = None;
                }
                return;
            }
            Ok(Held::Picture { ends, bytes }) => match self.sends(ends, bytes) {
                Ok(said) => {
                    self.modes.note = Some(vec![said]);
                    return;
                }
                Err(why) => why,
            },
            Ok(Held::Nothing) => {
                self.modes.note = Some(vec![EMPTY.to_owned()]);
                return;
            }
            Err(why) => why,
        };
        // What a why says after its last `; ` is what could be
        // done instead: a part of its own, which a row with no
        // room for it leaves out before it leaves out the why.
        // Only the last, as another's words passed on in a why may
        // hold one too.
        let (why, instead) = match why.rsplit_once("; ") {
            Some((why, instead)) => (why, Some(instead)),
            None => (&*why, None),
        };
        let said = [NOTHING, why].into_iter().chain(instead);
        self.modes.note = Some(said.map(str::to_owned).collect());
    }
}
