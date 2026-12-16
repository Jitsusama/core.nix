//! A buffer whose session ended, as the window learns of it: said
//! on the row under the line once, whichever buffer he is on, once
//! the end has stood (`stood.rs`), and told the journal as it
//! comes, as is a buffer taken off the list. The list
//! keeps such a buffer and its row says how long ago it ended, but
//! he was told of an end only where he was looking at that very
//! buffer: of the 17 cells he had looked at that lived no more (his
//! portal's journal, 2026-12-11 to 14), 13 were last named as he
//! left them for another, and nothing after said that they ended
//! or which buffers came and went (Joel, 2026-12-14: "i had a
//! number of cells that left ostiole … and i have no clue why").
//!
//! A session said to have ended that the node holds again is said
//! the same way, to the row and to the journal: one ends and
//! begins again each time its harness is loaded anew, and the word
//! of its end stood on the row over a session that ran, the
//! journal reading as a buffer lost (read in his portal's journal,
//! 2026-12-15).

use std::io::Write;
use std::time::Instant;

use crate::buffers::Became;
use crate::cells;
use crate::window::Window;

mod stood;

pub(in crate::window::finding) use stood::Stood;

/// What the journal is told of a buffer whose session ended.
const ENDED: &str = "its session ended";

/// What it is told of one said so that the node holds again.
const BEGAN: &str = "its session began again";

/// What a note of one buffer's end closes with, after its number.
const WAS: &str = " says what it was";

/// What a note of several buffers' ends closes with.
const LISTS: &str = ":ls lists them";

/// Whether a `note` on the row is one of a buffer's end, or of
/// several, as [`Window::says_ended`] words it.
fn says_an_end(note: &[String]) -> bool {
    let [ended, more] = note else { return false };
    ended.ends_with(" ended") && (more == LISTS || more.ends_with(WAS))
}

/// What the journal is told of a buffer taken off the list.
const UNLISTED: &str = "taken off the list";

/// How many seconds ahead of this machine's clock a node's may run
/// and the end it says still be the one he watched. Chosen, not
/// measured.
const AHEAD: i64 = 30;

impl<Out: Write> Window<Out> {
    /// The buffers whose sessions the node says ended, by their
    /// addresses. One whose cell the node holds again is none: what
    /// became of it is forgotten as it is seen held. Nor is one the
    /// node says is to come: a machine that starts again ends every
    /// session it ran, and its node says of each it brings back
    /// both that it ended and that it waits or was asked for.
    pub(in crate::window::finding) fn ended(&self) -> Vec<String> {
        let ended = |address: &&str| {
            let became = self.buffers.was(address).and_then(|was| was.became);
            matches!(became, Some(Became::Ended(_))) && !self.comes_back(address)
        };
        let listed = self.buffers.addresses().filter(ended);
        listed.map(str::to_owned).collect()
    }

    /// Whether he watched the session of the buffer at `address`
    /// end: its join ended under this window, which turned from it
    /// since or shows it still, waiting for it to begin again. The
    /// node's word of the end comes on either side of that turn.
    /// An end the node puts later than the join the window turned
    /// from is another: its session began again after, held by
    /// the node though the window had given it up. And while a
    /// join lost is made again the row says that the join ended
    /// and of the session nothing, so that is no end watched.
    fn watched(&self, address: &str) -> bool {
        let became = self.buffers.was(address).and_then(|was| was.became);
        let Some(Became::Ended(at)) = became else {
            return false;
        };
        let waits = self.cell.address == address && !self.rejoins.joins_lost(address);
        let turned = self.rejoins.fell(address);
        waits || turned.is_some_and(|fell| at <= fell + AHEAD)
    }

    /// Tells the journal of each buffer that ended since those
    /// `before` did, and holds its end for the row to say once it
    /// has stood ([`says_ends_stood`]). One he watched end
    /// ([`watched`]) was said as its join ended, which was his
    /// look at it; a look at one that ended `before` and stands so
    /// no more is forgotten.
    ///
    /// [`says_ends_stood`]: Self::says_ends_stood
    /// [`watched`]: Self::watched
    pub(in crate::window::finding) fn says_ended(&mut self, before: &[String]) {
        self.rejoins.looked.keeps(before);
        let since = |address: &String| !before.contains(address);
        let ended: Vec<String> = self.ended().into_iter().filter(since).collect();
        for address in &ended {
            self.tells_of_buffer(address, ENDED);
            if self.watched(address) {
                self.rejoins.looked.looks(address);
            }
        }
        let unsaid = |address: &&String| !self.watched(address);
        let unsaid: Vec<&String> = ended.iter().filter(unsaid).collect();
        let heard = Instant::now();
        for address in unsaid {
            self.rejoins.ends.holds(address, heard);
        }
    }

    /// Says the ends that have stood by `at` on the row under the
    /// line, where no note stands there: one by its name and the
    /// number that says what it was, more by how many. One taken
    /// off the list since, or that he has looked at or is on, is
    /// said no more.
    pub(in crate::window) fn says_ends_stood(&mut self, at: Instant) {
        let stood = self.rejoins.ends.stood(at);
        let ended = self.ended();
        let unsaid = |address: &&String| {
            let looked = self.rejoins.looked.has(address);
            ended.contains(address) && !looked && **address != self.cell.address
        };
        let unsaid: Vec<&String> = stood.iter().filter(unsaid).collect();
        if self.modes.note.is_some() {
            return;
        }
        match unsaid.as_slice() {
            [] => {}
            [address] => {
                let ended = format!("{} ended", self.called(address));
                let number = self.buffers.number(address).unwrap_or_default();
                self.notes(&[&ended, &format!(":b {number}{WAS}")]);
            }
            several => {
                let ended = format!("{} buffers ended", several.len());
                self.notes(&[&ended, LISTS]);
            }
        }
    }

    /// Says which of the buffers that had `ended` the node holds
    /// again: each to the journal, and those he isn't on to the
    /// row, one by its name and more by how many, where no note
    /// stands there or the one that does says an end, which is
    /// old by now. One whose end the row is yet to say is said
    /// there not at all: it was loaded anew, and never gone. The
    /// cell shown says its own (rejoined.rs).
    pub(in crate::window::finding) fn says_began_again(&mut self, ended: &[String]) {
        let held = |address: &&String| cells::at(&self.held, address).is_some();
        let back: Vec<&String> = ended.iter().filter(held).collect();
        for address in &back {
            self.tells_of_buffer(address, BEGAN);
        }
        let mut behind = Vec::new();
        for back in back {
            let unsaid = self.rejoins.ends.lets_go(back);
            if !unsaid && *back != self.cell.address {
                behind.push(back);
            }
        }
        let his = |note: &[String]| !says_an_end(note);
        if self.modes.note.as_deref().is_some_and(his) {
            return;
        }
        match behind.as_slice() {
            [] => {}
            [address] => self.notes(&[&format!("{} began again", self.called(address))]),
            several => self.notes(&[&format!("{} buffers began again", several.len())]),
        }
    }

    /// Takes the buffer at `address` off the list, the journal told
    /// which, and says the number it had, where it was listed.
    pub(super) fn takes_off(&mut self, address: &str) -> Option<u32> {
        self.tells_of_buffer(address, UNLISTED);
        self.buffers.deleted(address)
    }

    /// Tells the journal what became of the buffer at `address`, by
    /// its number and what it was called, while it is listed.
    fn tells_of_buffer(&self, address: &str, how: &str) {
        if let Some(number) = self.buffers.number(address) {
            let was = self.buffers.was(address);
            let name = was.map_or("", |was| was.name.as_str());
            self.journal.buffer(number, (address, name), how);
        }
    }
}
