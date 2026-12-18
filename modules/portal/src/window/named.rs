//! The cell's name said large across its screen for a moment, as the
//! window opens on a cell, each time it comes to show another and
//! each time he comes back to the window from another. The window's
//! title and the line's "opening" both name the cell he is put into,
//! and he typed into the wrong one all the same: neither is where his
//! eyes are as he begins to type. So the name is drawn over the middle of
//! the cell's screen in the accent, its letters set apart where the
//! window has the room, with the cell's address small beneath it, and
//! is gone by itself. No key puts it out sooner, since the keys he
//! types then are the ones it is there for. Under a float it isn't
//! drawn, which would leave its ends showing at either side: the keys
//! are the finder's there, whose list names each cell, or the leader's.
//!
//! A cell that needs him says what it asks on the line as it comes to
//! be shown, too. What it asked may be an hour of its own output up
//! its screen by the time he comes, and he had to ask it what it
//! wanted (Joel, 2026-12-11, typed into a session that had waited on
//! him 55 minutes: "You needed me for somtehing?"). It is said once,
//! as a note, in the cell's own words alone: the name is over the
//! screen and the mark of what waits on him is the counts', and the
//! ask's words lead since a long one is cut at a whole word. As any
//! note it is gone at his next key, which every cell opens with the
//! window having, so the key that gives the cell the keys has read it.
//! That key is named after the ask ([`TYPES`]): twice in a quarter
//! of an hour he came to a cell that waited on him and typed his
//! answer to the window, its first letters lost to chords that are
//! not here (his journal of 2026-12-14). Both asks were longer than
//! the row, so it is the ask that is cut to leave the key its room
//! ([`LEAST`]), as the row is drawn and to the window of that frame
//! ([`noted`]). The note keeps more of the ask than any row says,
//! its first [`KEPT`] squares, and no more: `:messages` and the
//! journal each keep a note's start alone, and an ask longer than
//! they keep lost the key from both. A cell the node holds no words
//! for says nothing, as it did, and what a key refused says stays
//! as his editor says it, with nothing after it.
//!
//! A cell that asks him to pick has each answer named between the
//! ask and that key, by the key that gives it ([`PICKS`]), once the
//! node has said what its session asks (finding/picks.rs): he read
//! that an act was held for his word with only the key that types
//! after it, typed his yes twice, and neither was the pick (18
//! December 2026). The ask gives way to them as it does to the one
//! key, and where they are more than have keys, or than the row has
//! room for beside [`LEAST`] squares of the ask, the row says what
//! lists them.

use std::io::Write;
use std::time::{Duration, Instant};

use terminal_kit::layout::{cut, one_line, shortened, width};

use super::{Ended, UNDER, Window};

/// What his editor's Ctrl+G says of a buffer, said of a cell: its
/// name between quotes, how many lines it holds and how far down
/// them the cursor's `line` is, in whole hundredths as his editor
/// counts them. The cell's address stands in square brackets where
/// his editor says what kind a buffer is, and a cell of no name is
/// said as a buffer of none.
fn which(name: &str, address: &str, line: usize, lines: usize) -> String {
    let name = one_line(name);
    let name = if name.is_empty() { "[No Name]" } else { &*name };
    let along = line.saturating_mul(100) / lines.max(1);
    let counted = if lines == 1 { "line" } else { "lines" };
    format!("\"{name}\" [{address}] {lines} {counted} --{along}%--")
}
use crate::ascii;
use crate::cells;
use crate::frame::{Frame, Looks};
use crate::line::{self, separator};
use crate::theme::Theme;

/// How long the name stands over a cell the window has just come to
/// show, or he has just come back to: long enough to be read by an eye that wasn't looking for it,
/// and gone before he has read what the cell last said.
const NAMED_FOR: Duration = Duration::from_millis(1500);

/// The key that gives the keys to the cell shown, as the row under
/// the line names it after what a cell asks of him as he comes to
/// the cell, the keys being the window's then.
const TYPES: &str = "i types to the cell";

/// What each answer's key opens with on the row: the figure after
/// it counts the answers from one, and the key is the two held
/// together (modes/between.rs).
const PICKS: &str = "Alt+";

/// The most answers the row names: one for each figure but 0.
const KEYED: usize = 9;

/// The most squares of an answer's label the row says after its
/// key, so three answers leave a row of his room for the ask.
const LABEL: usize = 20;

/// What the row opens with after an ask whose answers it doesn't
/// name, and what follows how many they are.
const LISTS: (&str, &str) = (":Answer lists its ", " answers");

/// Whether `keys`, what a note says after its first part, are the
/// keys that answer the ask that part is: the one that types, the
/// ones that pick, or what lists the answers.
fn keyed(keys: &[String]) -> bool {
    let key = |key: &String| key == TYPES || key.starts_with(PICKS) || key.starts_with(LISTS.0);
    keys.first().is_some_and(key)
}

/// The fewest squares of an ask worth saying beside the key's name.
/// In a window with room for fewer the ask stands alone, as it did:
/// what the cell wants of him came first, and so cut says nothing.
/// It bounds what is said as well as the room: whole words that
/// leave fewer with as many standing empty are joined by the word
/// that had no room, shortened ([`asked`]).
const LEAST: usize = 16;

/// The mark that more of an ask follows what the row says of it.
const MORE: &str = "\u{2026}";

/// The most squares of an ask the note keeps: more than a row of
/// his says, and with the key's name after it fewer than the 240
/// `:messages` keeps of a note.
const KEPT: usize = 200;

/// The most letters of an ask that are read for the note, a
/// letter that takes no square among them: with the key's name
/// after them fewer than the 512 the journal keeps of a note.
const READ: usize = 480;

/// A cell's ask as the note keeps it: on one line, and its first
/// [`KEPT`] squares of its first [`READ`] letters, cut as the row
/// cuts it and marked as going on wherever any of it is left out.
fn kept(asks: &str) -> String {
    let asks = one_line(asks);
    let asks = asks.trim();
    let read: String = asks.chars().take(READ).collect();
    let said = asked(&read, KEPT);
    if read.len() < asks.len() && !said.ends_with(MORE) {
        return format!("{said}{MORE}");
    }
    said
}

/// A cell's ask on one line in `room` squares: whole where it fits,
/// or cut at the last whole word with room and marked as going on.
/// An ask is a sentence, so it is cut after a small word as after
/// any, where a name never is. One that opens on a word too long
/// for the room, as a link, says that word shortened as a path is,
/// and the mark still: the word alone read as the whole ask. So
/// does one whose whole words stop short of [`LEAST`] squares at
/// a word too long for what is left, where as many are left: "See"
/// before a link said nothing, and the row stood mostly empty. Its
/// squares are counted as the frame writes them ([`Frame::wide`]).
fn asked(asks: &str, room: usize) -> String {
    if Frame::wide(asks) <= room {
        return asks.to_owned();
    }
    let most = room.saturating_sub(Frame::wide(MORE));
    let ends = asks.match_indices(' ').map(|(at, _)| at);
    let fits = |at: &usize| Frame::wide(&asks[..*at]) <= most;
    let kept = ends.take_while(fits).last().map_or("", |at| &asks[..at]);
    let kept = kept.trim_end();
    let after = asks[kept.len()..].trim_start();
    let next = after.split(' ').next().unwrap_or_default();
    let left = most.saturating_sub(Frame::wide(kept) + 1);
    let kept = if kept.is_empty() {
        shortened(next, most)
    } else if Frame::wide(kept) < LEAST && left >= LEAST {
        format!("{kept} {}", shortened(next, left))
    } else {
        kept.to_owned()
    };
    format!("{kept}{MORE}")
}

/// Says `note` on the row under the line, as the line says any
/// ([`line::noted`]), but for one that ends in the key that types.
/// There the ask before the key is cut to the room this frame has
/// beside the key's name, so the key is named at whatever width the
/// window comes to and the note keeps what it kept of the ask. With
/// room for under [`LEAST`] squares of the ask the key is given up
/// and the ask is said alone, cut to the row as an ask is. What is
/// said `whole` or not at all is the leader's verbs, of one part,
/// and never an ask.
pub(super) fn noted(frame: &mut Frame, row: u16, note: &[String], whole: bool, theme: &Theme) {
    let between = Frame::wide(&separator(theme));
    let columns = usize::from(frame.columns);
    match note {
        [asks, keys @ ..] if keyed(keys) => {
            let named: usize = keys.iter().map(|key| between + Frame::wide(key)).sum();
            let room = columns.saturating_sub(named);
            if room < LEAST {
                line::noted(frame, row, &[asked(asks, columns)], whole, theme);
                return;
            }
            let fitted: Vec<String> = [asked(asks, room)]
                .into_iter()
                .chain(keys.to_vec())
                .collect();
            line::noted(frame, row, &fitted, whole, theme);
        }
        _ => line::noted(frame, row, note, whole, theme),
    }
}

/// A name with its letters set apart, its words further apart still,
/// which is as large as a terminal's one size of letter reads.
fn apart(name: &str) -> String {
    let letters = |word: &str| {
        let letters: Vec<String> = word.chars().map(String::from).collect();
        letters.join(" ")
    };
    let words: Vec<String> = name.split_whitespace().map(letters).collect();
    words.join("   ")
}

impl<Out: Write> Window<Out> {
    /// Has the name of the cell shown stand over it from `now`.
    pub(super) fn names_the_cell(&mut self, now: Instant) {
        self.named = Some(now + NAMED_FOR);
    }

    /// Says on the line what the cell shown asks of Joel, where it
    /// needs him and the node holds words for it, as the window comes
    /// to show it. A note that stands already is what a key of his
    /// wrote since, and stays, and under the finder the line says
    /// nothing of the cell beneath, which he hasn't chosen. After the
    /// ask it names the key that types to the cell, the keys being
    /// the window's wherever this is said, as a cell opens, is
    /// turned to or first draws. A note too long for the row gives
    /// up its last part first, which is the key, so the row cuts an
    /// ask that leaves it no room ([`noted`]); the note holds the
    /// cell's words on one line, as many as are kept ([`kept`]).
    pub(super) fn says_its_ask(&mut self) {
        if self.modes.note.is_some() || self.sought().is_some() {
            return;
        }
        if let Some(asks) = self.its_ask() {
            self.modes.note = Some(vec![asks, TYPES.to_owned()]);
            self.asks_its_picks(false);
        }
    }

    /// What the cell shown asks of him, as the note keeps it,
    /// where it needs him and the node holds words for it.
    fn its_ask(&self) -> Option<String> {
        let mut wants = cells::wants(&self.held).into_iter();
        let ask = wants.find(|want| want.address == self.cell.address)?;
        Some(kept(&ask.asks)).filter(|asks| !asks.is_empty())
    }

    /// Whether the note that stands is what the cell shown asks,
    /// said as he came to it, or none stands: what the answers to
    /// a question may be named over, and no note of anything else.
    pub(super) fn says_only_its_ask(&self) -> bool {
        let said = self.modes.note.as_deref();
        said.is_none_or(|note| matches!(note, [_, keys @ ..] if keyed(keys)))
    }

    /// Says on the row what the cell shown asks, which its session
    /// words as `asked` where the node holds no words of the cell's,
    /// and after it each answer of `labels` by the key that gives
    /// it, with the key that types where it takes `words` of his.
    /// Gives whether the answers were named: where they are more
    /// than have keys, or than the window has room for beside the
    /// least of the ask, the row says what lists them and no key
    /// is named for one.
    pub(super) fn names_its_answers(&mut self, asked: &str, labels: &[&str], words: bool) -> bool {
        let asks = self.its_ask().unwrap_or_else(|| kept(asked));
        let key = |(nth, label): (usize, &&str)| {
            let label = one_line(label);
            format!("{PICKS}{} {}", nth + 1, cut(label.trim(), LABEL))
        };
        let types = words.then(|| TYPES.to_owned());
        let keys = labels.iter().enumerate().map(key).chain(types);
        let keys: Vec<String> = keys.collect();
        let between = Frame::wide(&separator(&self.theme));
        let taken: usize = keys.iter().map(|key| between + Frame::wide(key)).sum();
        let named = labels.len() <= KEYED && LEAST + taken <= usize::from(self.columns);
        let after = if named {
            keys
        } else {
            vec![format!("{}{}{}", LISTS.0, labels.len(), LISTS.1)]
        };
        self.modes.note = Some([asks].into_iter().chain(after).collect());
        named
    }

    /// Says which cell is shown, at his Ctrl+G, as his editor says
    /// which file he is in: so he knows it wherever the bar names
    /// none. Under a record it is still the cell that is said.
    pub(super) fn says_which(&mut self) {
        let (line, lines) = self.joined.placed();
        let said = which(&self.cell.name, &self.cell.address, line, lines);
        self.modes.note = Some(vec![said]);
    }

    /// Says the letter under his cursor and its number, at his `g a`,
    /// as his editor says them: of the page he reads, a record's
    /// where one is shown over the cell.
    pub(super) fn says_the_letter(&mut self) {
        let said = ascii::says(&self.joined.beneath());
        self.modes.note = Some(vec![said]);
    }

    /// When the window is to be woken with nothing else heard: for
    /// what it counts on, or to look at whether a newer portal is to
    /// take its place while he is away from it (focus.rs), which a
    /// window always has a time for, or to draw a record's page
    /// once it has come (recording/pouring.rs), or to look at the
    /// wait for the session shown (finding/rejoined.rs), or to say
    /// he looks at it once a focus gained has stood (focus.rs), or
    /// to say a buffer's end that has stood (finding/buffers/ended).
    pub fn wakes(&self) -> Option<Instant> {
        let looks = Some(self.focus.looks()).into_iter();
        let looks = looks.chain(self.focus.settles());
        let comes = self.record_comes(Instant::now());
        let waits = self.rejoins.wakes().into_iter().chain(self.counts_on());
        let ends = self.rejoins.ends.wakes();
        waits.chain(looks).chain(comes).chain(ends).min()
    }

    /// When the window next does something of its own that he'd
    /// see: when its modes ask, once the cell's name has stood its
    /// moment, or as work asked of the node is counted on a second.
    pub(super) fn counts_on(&self) -> Option<Instant> {
        let named = self.named.into_iter().chain(self.awaited.ticks());
        self.modes.wakes().into_iter().chain(named).min()
    }

    /// Takes down, at a wake-up come at `at`, what stood for a
    /// moment that has passed: the line's note and the cell's name.
    /// What counts on is counted on, a buffer's end that has stood
    /// is said, and the wait for the session shown is looked at,
    /// which may end the window as its join's end would have.
    pub(super) fn woke(&mut self, at: Instant) -> Option<Ended> {
        self.modes.woke(at);
        self.named_until(at);
        self.sprouts_counted(at);
        self.says_ends_stood(at);
        self.waits_to_rejoin(at)
    }

    /// Takes the cell's name down once its moment has passed by `now`.
    pub(super) fn named_until(&mut self, now: Instant) {
        if self.named.is_some_and(|until| now >= until) {
            self.named = None;
        }
    }

    /// Draws the cell's name over the middle of its screen while it
    /// stands: a band the window's width in the accent, the name in
    /// it and the address beneath, with a row of the band above and
    /// below where the screen has four rows for it. Nothing is drawn
    /// while the finder floats over the cell, a command line over its
    /// list or not, or while the leader's verbs are named.
    pub(super) fn name_over(&self, frame: &mut Frame) {
        let floats = self.sought().is_some() || self.modes.lists();
        if self.named.is_none() || floats {
            return;
        }
        // The window's last rows are the line's and the one under
        // it, never the cell's.
        let screen = self.rows.saturating_sub(UNDER);
        let band = screen.min(4);
        let top = (screen - band) / 2;
        let style = self.over("on_accent", "accent");
        for row in top..top + band {
            frame.fill(0, row, self.columns, style);
        }
        let name = if band == 4 { top + 1 } else { top };
        let room = usize::from(self.columns.saturating_sub(4));
        let whole = one_line(&self.cell.name);
        let large = apart(&whole);
        let said = if width(&large) <= room {
            large
        } else {
            cut(&whole, room)
        };
        let middle = |words: &str| {
            let across = u16::try_from(width(words)).unwrap_or(self.columns);
            self.columns.saturating_sub(across) / 2
        };
        let bold = style.looking(Looks::BOLD);
        if band > 0 {
            frame.write(middle(&said), name, &said, bold, self.columns);
        }
        if band > 1 {
            let address = one_line(&self.cell.address);
            let at = middle(&address);
            frame.write(at, name + 1, &address, style, self.columns);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::which;

    #[test]
    fn a_cell_is_said_as_his_editor_says_a_buffer_at_ctrl_g() {
        // His editor, of a terminal's buffer of 22 lines, said
        // `"NAME" 22 lines --4%--` on its first line and 9% on its
        // second (Neovim 0.12.6): hundredths, cut down.
        let gate = |line, lines| which("Gate on a Room", "GATE01", line, lines);
        assert_eq!(gate(1, 22), "\"Gate on a Room\" [GATE01] 22 lines --4%--");
        assert_eq!(gate(2, 22), "\"Gate on a Room\" [GATE01] 22 lines --9%--");
        assert_eq!(
            gate(22, 22),
            "\"Gate on a Room\" [GATE01] 22 lines --100%--"
        );
        assert_eq!(gate(1, 1), "\"Gate on a Room\" [GATE01] 1 line --100%--");
        // A cell of no name is said as his editor says a buffer of
        // none, and a name of two lines is said on one.
        assert_eq!(
            which("", "GATE01", 3, 4),
            "\"[No Name]\" [GATE01] 4 lines --75%--"
        );
        let split = which("Gate\non a Room", "GATE01", 3, 4);
        assert_eq!(split.lines().count(), 1, "{split:?}");
        // Nothing held, as a cell not yet drawn, divides by nothing.
        assert_eq!(gate(0, 0), "\"Gate on a Room\" [GATE01] 0 lines --0%--");
    }
}
