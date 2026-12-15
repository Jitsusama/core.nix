//! The portal: one terminal window into the mycelium. It shows one cell's
//! own terminal the full width and height, with one line under it saying
//! how many cells need Joel anywhere and, once he takes the keys from the
//! cell, the mode they're in, and nothing ever beside
//! the cell (Joel, 2026-12-05: "one
//! window, one TUI"; "terminals cannot have left bars").
//!
//! - `band`: the room kitty leaves under a window's last row, taken for it.
//! - `buffers`: the cells he opened, numbered as his editor's buffers.
//! - `cells`: the node's cells, which one a name means, and what joins it.
//! - `chords`: the portal's own keys, as the key map lists them.
//! - `node`: the node's socket, watched for its cells.
//! - `cell`: a cell joined, its screen held here.
//! - `watched`: that screen, and how it's left between looks at it.
//! - `pty`: the pseudo-terminal its join runs on, read to its last word.
//! - `journal`: what a window showed him, said to the login's journal.
//! - `keys`: a key as the cell's own terminal would send it.
//! - `language`: the key language's waits, read as it builds.
//! - `modes`: where a key goes, and what it does there.
//! - `mouse`: what the window's terminal is asked of the mouse, and how
//!   what it did is spelt for a cell.
//! - `frame`: every square of the window, and the strokes that draw it.
//! - `handed`: a frame's way to the terminal, on a thread of its own.
//! - `held`: an end kept on the screen until Return, where one was
//!   asked to be.
//! - `last`: the cell he was in last, kept for the next bare portal.
//! - `line`: the one line under the cell, and the row under it that
//!   a command is typed on.
//! - `lines`: what every cell says of itself, found across them all.
//! - `again`: the portal installed now, started in this one's place.
//! - `menu`: what could finish the command line, listed over it.
//! - `far`: what a cell with no log on this machine wrote, asked of
//!   the node.
//! - `door`: the socket by which his launcher has a window show a cell.
//! - `finder`: the float that finds a cell, and what it lists.
//! - `help`: every key the portal takes, as the finder lists them.
//! - `quests`: the quests those cells work on, as the finder lists them.
//! - `outline`: the parts a cell's screen falls into, as Vim's `gO` lists.
//! - `places`: where new work can begin, completed as he types one.
//! - `reach`: what the window asks the node of a cell while it's open.
//! - `record`: a session's own record, read into the lines of a page.
//! - `seek`: what Vim's search finds on a cell's screen, and lights.
//! - `seen`: the turn he last saw of each cell, by which one has changed.
//! - `select`: what Vim's `v` and `V` select on a cell's screen.
//! - `served`: the window's own record, served to programs that ask it.
//! - `shell`: the desktop shell's door that brings a closed cell back.
//! - `shows`: the cell a window shows, said to the shell while it's looked at.
//! - `sprout`: the node's command that starts new work in a cell.
//! - `theme`: the account's roles and marks.
//! - `verbs`: the float that names the leader's verbs.
//! - `view`: which rows of a cell's screen show, as Vim's `zt` sets them.
//! - `window`: the loop that hears the terminal, the cell and the node.
//! - `words`: where Vim's word keys take a cursor on a cell's screen.

pub mod again;
mod ascii;
mod band;
mod brackets;
pub mod buffers;
pub mod called;
pub mod cell;
pub mod cells;
pub mod chords;
pub mod clipboard;
pub mod coming;
pub mod crossing;
pub mod door;
pub mod far;
pub mod finder;
pub mod folders;
pub mod folds;
pub mod frame;
mod handed;
pub mod held;
pub mod help;
pub mod journal;
mod jumps;
pub mod keys;
pub mod language;
pub mod last;
mod letters;
pub mod line;
pub mod lines;
pub mod looks;
pub mod menu;
pub mod modes;
pub mod mouse;
pub mod newer;
pub mod node;
mod objects;
pub mod opener;
pub mod outline;
pub mod places;
#[cfg(test)]
mod pressed;
mod pty;
pub mod quests;
pub mod reach;
#[cfg(test)]
mod read_back;
pub mod receptors;
pub mod record;
pub mod seek;
pub mod seen;
pub mod select;
pub mod served;
pub mod shell;
pub mod shows;
pub mod sprout;
pub mod stands;
pub mod talks;
pub mod theme;
pub mod verbs;
mod view;
mod watched;
pub mod window;
mod words;
#[cfg(test)]
mod written;
pub mod wrote;
