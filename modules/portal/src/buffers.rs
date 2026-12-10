//! The cells Joel is on, as his editor's buffer list. A cell he opens
//! is a buffer from then, under the next number, and stays one until
//! `:bd` takes it off: `:ls` lists these and no other cell, `:bn` and
//! `:bp` go round them in the order of their numbers, `:b` takes one
//! by its number or its name, and Ctrl+^ goes to the one he was in
//! before. A number is given once, as his editor's are: a cell taken
//! off and opened again has a new one, so `:b 3` never comes to mean
//! another cell than it did. Looking a cell over in the list of every
//! cell (`:Explore`) makes it no buffer; opening it from there does.
//!
//! A buffer is a cell's address and nothing of what the node says of
//! it, so one whose cell the node doesn't hold stays listed here, is
//! said gone and passed over wherever the cells are asked of, and is
//! found again where the node holds it once more. A buffer leaves
//! the list by `:bd` alone, as one of his editor's does.
//!
//! The list outlives the window: it's kept in a file of the realm's
//! under the state folder, written at each cell opened or taken off,
//! and the realm's next window opens with every cell it names,
//! numbered anew from one in the order kept, as his editor numbers
//! anew the buffers it kept from the last time it ran. Whether the
//! node holds each then is nothing the list is cut by: just after a
//! reboot it holds none of his, and each is found again as it's
//! started. Of two windows of one realm the one that changed its
//! list last is the one the next window reads.
//!
//! So does the cell before: beside the list the realm keeps the cell
//! its window shows and the one it showed before, written at each
//! cell opened, and the next window's Ctrl+^ goes back to the first
//! of the two that isn't the cell it opened on, where that is a
//! buffer still, as his editor's session keeps its alternate file.

use std::fmt::Write as _;
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};

use crate::last;

/// The most of the file that is read, in bytes: far past what the
/// cells he is on at once could fill.
const LONGEST: u64 = 32 * 1024;

/// The longest an address kept may be, as the node's own are far
/// under: a line longer names no cell.
const ADDRESS: usize = 96;

/// One buffer: a cell by its address, under the number it was given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Buffer {
    pub number: u32,
    pub address: String,
}

/// The buffers, in the order of their numbers.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Buffers {
    listed: Vec<Buffer>,
    /// The last number given, which none after it is given again.
    given: u32,
    /// The realm's file the list is kept in, or none where nothing
    /// names one: the list then lasts as long as the window does.
    kept: Option<PathBuf>,
}

/// The addresses a file of buffers names, a line each, in its order.
/// One that can't be read names none, and a line that couldn't be an
/// address is passed over.
fn read(file: &Path) -> Vec<String> {
    let mut kept = String::new();
    // What can't be read, or isn't text, leaves nothing read.
    let _ = File::open(file).and_then(|file| file.take(LONGEST).read_to_string(&mut kept));
    let word = |line: &&str| {
        let blank = |c: char| c.is_whitespace() || c.is_control();
        !line.is_empty() && line.len() <= ADDRESS && !line.contains(blank)
    };
    let lines = kept.lines().map(str::trim).filter(word);
    lines.map(str::to_owned).collect()
}

/// The cell to go back to from `shown` as a window opens on it, by
/// what the realm's last window kept in `file`: the cell that one
/// showed, or where this is that cell, the one it showed before.
pub fn before(file: Option<&Path>, shown: &str) -> Option<String> {
    read(file?).into_iter().find(|address| address != shown)
}

/// Keeps in `file` the cell a window shows and the one it showed
/// `before`, a line each, for the realm's next window to go back by.
pub fn shows(file: Option<&Path>, shown: &str, before: Option<&str>) {
    let Some(file) = file else { return };
    let before = before.map(|address| format!("{address}\n"));
    let lines = format!("{shown}\n{}", before.unwrap_or_default());
    last::write_whole(file, &lines);
}

impl Buffers {
    /// The buffers a window opens with: the cells the file names,
    /// numbered from one in the order kept, and kept there from now
    /// on. One the node holds no cell for is a buffer still, since a
    /// machine just started holds none of those he had open.
    pub fn kept(file: Option<PathBuf>) -> Self {
        let mut buffers = Self::default();
        let named = file.as_deref().map(read).unwrap_or_default();
        for address in &named {
            buffers.opened(address);
        }
        buffers.kept = file;
        buffers
    }

    /// Writes the list where it's kept, each address on a line.
    fn keep(&self) {
        let Some(file) = &self.kept else { return };
        let mut lines = String::new();
        for address in self.addresses() {
            // Writing to a string can't fail.
            let _ = writeln!(lines, "{address}");
        }
        last::write_whole(file, &lines);
    }

    /// Lists the cell at `address` as one he opened, under the next
    /// number, and says its number; one listed already keeps its own.
    pub fn opened(&mut self, address: &str) -> u32 {
        if let Some(number) = self.number(address) {
            return number;
        }
        self.given += 1;
        self.listed.push(Buffer {
            number: self.given,
            address: address.to_owned(),
        });
        self.keep();
        self.given
    }

    /// Takes the cell at `address` off the list, and says the number
    /// it had, where it was listed.
    pub fn deleted(&mut self, address: &str) -> Option<u32> {
        let number = self.number(address)?;
        self.listed.retain(|buffer| buffer.address != address);
        self.keep();
        Some(number)
    }

    /// The number the cell at `address` is listed under.
    pub fn number(&self, address: &str) -> Option<u32> {
        let listed = self.listed.iter();
        let mut numbered = listed.filter(|buffer| buffer.address == address);
        numbered.next().map(|buffer| buffer.number)
    }

    /// The address of the cell listed under `number`.
    pub fn numbered(&self, number: u32) -> Option<&str> {
        let mut listed = self.listed.iter();
        let buffer = listed.find(|buffer| buffer.number == number)?;
        Some(&buffer.address)
    }

    /// Each buffer's address, in the order of their numbers.
    pub fn addresses(&self) -> impl DoubleEndedIterator<Item = &str> {
        self.listed.iter().map(|buffer| buffer.address.as_str())
    }

    /// The buffers gone to from the cell at `shown` by `:bn`, or by
    /// `:bp` where `back`, the nearest first and round either end, the
    /// one shown left out. From a cell that is no buffer, on is the
    /// first of them and back the last.
    pub fn round(&self, shown: &str, back: bool) -> Vec<&str> {
        let many = self.listed.len();
        let at = self
            .listed
            .iter()
            .position(|buffer| buffer.address == shown);
        (1..=many)
            .map(|step| match (at, back) {
                (Some(at), false) => (at + step) % many,
                (Some(at), true) => (at + many - step) % many,
                (None, false) => step - 1,
                (None, true) => many - step,
            })
            .map(|nth| self.listed[nth].address.as_str())
            .filter(|address| *address != shown)
            .collect()
    }

    /// What `:ls` says before a buffer's name, as his editor does: its
    /// number, then `%a` on the one the window shows, `#` on the one
    /// shown before it, and `h` on each that isn't shown, a cell that
    /// runs on out of sight being a buffer hidden and still loaded.
    /// One that isn't `loaded`, its cell held by no node, has neither
    /// mark, as a buffer his editor lists and hasn't read in.
    pub fn says(&self, address: &str, shown: (&str, Option<&str>), loaded: bool) -> Option<String> {
        let number = self.number(address)?;
        let (shown, before) = shown;
        let marks = if address == shown {
            "%a"
        } else if !loaded {
            "  "
        } else if Some(address) == before {
            "#h"
        } else {
            " h"
        };
        Some(format!("{number} {marks}"))
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::last::{Last, State};

    #[test]
    fn the_buffers_are_kept_in_the_realm_s_file_for_its_next_window_to_open_with() {
        let state = State::of("buffers-kept");
        let file = |realm: &str| state.last(realm).beside("buffers");
        let mut buffers = Buffers::kept(file("home"));
        assert_eq!(buffers.addresses().count(), 0, "nothing was kept yet");
        for address in ["GATE01", "MIRROR", "ROOMS1"] {
            buffers.opened(address);
        }
        // Taken off and opened again, the gate is the last of them.
        buffers.deleted("GATE01");
        assert_eq!(buffers.opened("GATE01"), 4, "a number given again");
        // The next window's are every one kept, whatever the node
        // holds of them, in the order kept and numbered from one.
        let next = Buffers::kept(file("home"));
        let listed: Vec<&str> = next.addresses().collect();
        assert_eq!(listed, ["MIRROR", "ROOMS1", "GATE01"], "as it was kept");
        assert_eq!(next.number("MIRROR"), Some(1), "numbered from one");
        assert_eq!(next.number("GATE01"), Some(3), "in the order kept");
        let other = Buffers::kept(file("work"));
        assert_eq!(other.addresses().count(), 0, "another realm's buffers");
        let left: Vec<_> = fs::read_dir(state.0.join("portal/buffers"))
            .expect("the folder kept in")
            .map(|entry| entry.expect("an entry").file_name())
            .collect();
        assert_eq!(left, ["home"], "nothing written beside the file is left");
    }

    #[test]
    fn a_file_of_buffers_names_a_cell_by_each_line_that_could_be_an_address_and_no_other() {
        let state = State::of("buffers-odd");
        let file = state.last("home").beside("buffers").expect("a file");
        fs::create_dir_all(file.parent().expect("its folder")).expect("it's made");
        let long = "X".repeat(ADDRESS + 1);
        let lines = format!("\n  GATE01  \nno address\n{long}\nMIRROR\nGATE01\nbell\u{7}\n");
        fs::write(&file, lines).expect("it's written");
        let buffers = Buffers::kept(Some(file.clone()));
        let listed: Vec<&str> = buffers.addresses().collect();
        assert_eq!(listed, ["GATE01", "MIRROR"], "each address once");
        // No more is read than the cells he is on could fill.
        let many = usize::try_from(LONGEST).expect("it fits") / 8;
        // Each line is seven figures and its end.
        let lines = (0..many + 9).map(|nth| format!("{}\n", 1_000_000 + nth));
        let lines: String = lines.collect();
        fs::write(&file, lines).expect("it's written");
        let buffers = Buffers::kept(Some(file));
        assert_eq!(buffers.addresses().count(), many, "read to its end");
    }

    #[test]
    fn buffers_with_no_file_named_are_kept_nowhere_and_open_with_none() {
        let state = State::of("buffers-unnamed");
        let unnamed = Last::of(None, Some("home")).beside("buffers");
        assert_eq!(unnamed, None, "a file is named with no state folder");
        let mut buffers = Buffers::kept(unnamed);
        buffers.opened("GATE01");
        buffers.deleted("GATE01");
        assert!(!state.0.exists(), "something was written");
        // A folder where the realm's file would be is read as no
        // buffers, and can't be written over.
        let file = state.last("home").beside("buffers").expect("a file");
        fs::create_dir_all(file.join("held")).expect("a folder in its place");
        let mut buffers = Buffers::kept(Some(file.clone()));
        assert_eq!(buffers.addresses().count(), 0, "a folder read");
        assert_eq!(buffers.opened("GATE01"), 1, "it is a buffer all the same");
        assert!(file.is_dir(), "the folder was written over");
    }

    #[test]
    fn the_cell_before_is_kept_for_the_realm_s_next_window_to_go_back_to() {
        let state = State::of("buffers-before");
        let file = state.last("home").beside("alternate");
        let file = file.as_deref();
        assert_eq!(before(file, "GATE01"), None, "nothing was kept yet");
        shows(file, "GATE01", None);
        assert_eq!(before(file, "GATE01"), None, "the cell shown alone");
        let mirror = Some("MIRROR".to_owned());
        let gate = Some("GATE01".to_owned());
        // A window on another cell goes back to the one last shown.
        assert_eq!(before(file, "MIRROR"), gate, "the one last shown");
        shows(file, "MIRROR", Some("GATE01"));
        assert_eq!(before(file, "ROOMS1"), mirror, "the one last shown");
        // One on the cell last shown, to the one before that.
        assert_eq!(before(file, "MIRROR"), gate, "the one before it");
        shows(file, "MIRROR", Some("MIRROR"));
        assert_eq!(before(file, "MIRROR"), None, "the cell shown is its own");
        // Nothing is kept, or read, where no file is named.
        shows(None, "ROOMS1", Some("GATE01"));
        assert_eq!(before(None, "ROOMS1"), None, "read from no file");
        assert_eq!(before(file, "ROOMS1"), mirror, "written to another");
        let other = state.last("work").beside("alternate");
        assert_eq!(before(other.as_deref(), "ROOMS1"), None, "another realm's");
    }

    fn of(addresses: &[&str]) -> Buffers {
        let mut buffers = Buffers::default();
        for address in addresses {
            buffers.opened(address);
        }
        buffers
    }

    #[test]
    fn a_cell_opened_is_a_buffer_under_a_number_no_other_is_given_after() {
        let mut buffers = of(&["GATE01", "MIRROR"]);
        assert_eq!(buffers.opened("ROOMS1"), 3, "the next number");
        assert_eq!(buffers.opened("GATE01"), 1, "one listed keeps its own");
        assert_eq!(buffers.number("MIRROR"), Some(2), "by address");
        assert_eq!(buffers.numbered(2), Some("MIRROR"), "by number");
        assert_eq!(buffers.numbered(4), None, "a number not given");
        assert_eq!(buffers.deleted("MIRROR"), Some(2), "taken off");
        assert_eq!(buffers.deleted("MIRROR"), None, "one not listed");
        assert_eq!(buffers.numbered(2), None, "its number names none");
        let listed: Vec<&str> = buffers.addresses().collect();
        assert_eq!(listed, ["GATE01", "ROOMS1"], "the rest as they were");
        // Opened again it's a new buffer: 2 is never another cell's,
        // nor its own again.
        assert_eq!(buffers.opened("MIRROR"), 4, "a number is given once");
        let listed: Vec<&str> = buffers.addresses().collect();
        assert_eq!(listed, ["GATE01", "ROOMS1", "MIRROR"], "by number");
    }

    #[test]
    fn the_buffers_are_gone_round_by_number_from_the_one_shown() {
        let buffers = of(&["GATE01", "MIRROR", "ROOMS1", "NEARBY"]);
        assert_eq!(
            buffers.round("MIRROR", false),
            ["ROOMS1", "NEARBY", "GATE01"],
            "on, round the last to the first"
        );
        assert_eq!(
            buffers.round("MIRROR", true),
            ["GATE01", "NEARBY", "ROOMS1"],
            "back, round the first to the last"
        );
        // From a cell that is no buffer, on is the first and back
        // the last, and every buffer is gone to.
        assert_eq!(
            buffers.round("DRAWER", false),
            ["GATE01", "MIRROR", "ROOMS1", "NEARBY"],
            "on from no buffer"
        );
        assert_eq!(
            buffers.round("DRAWER", true),
            ["NEARBY", "ROOMS1", "MIRROR", "GATE01"],
            "back from no buffer"
        );
        assert_eq!(of(&["GATE01"]).round("GATE01", false), [""; 0], "alone");
        assert_eq!(Buffers::default().round("GATE01", true), [""; 0], "none");
    }

    #[test]
    fn a_buffer_is_said_by_its_number_and_how_it_stands_to_the_window() {
        let mut buffers = of(&["GATE01", "MIRROR", "ROOMS1"]);
        let shown = ("MIRROR", Some("GATE01"));
        let says = |buffers: &Buffers, address: &str| {
            let said = buffers.says(address, shown, true);
            said.unwrap_or_default()
        };
        assert_eq!(says(&buffers, "MIRROR"), "2 %a", "the one shown");
        assert_eq!(says(&buffers, "GATE01"), "1 #h", "the one before it");
        assert_eq!(says(&buffers, "ROOMS1"), "3  h", "any other");
        assert_eq!(says(&buffers, "DRAWER"), "", "no buffer says nothing");
        // One whose cell no node holds has no mark of a buffer
        // loaded, the one before it or not; the one shown is shown.
        let unloaded = |address: &str| buffers.says(address, shown, false);
        assert_eq!(unloaded("ROOMS1").as_deref(), Some("3   "), "not loaded");
        assert_eq!(unloaded("GATE01").as_deref(), Some("1   "), "nor before");
        assert_eq!(unloaded("MIRROR").as_deref(), Some("2 %a"), "the one shown");
        // The one shown is said so though it was shown before too.
        let shown = buffers.says("MIRROR", ("MIRROR", Some("MIRROR")), true);
        assert_eq!(shown.as_deref(), Some("2 %a"), "shown before all");
        for _ in 0..97 {
            buffers.deleted("ROOMS1");
            buffers.opened("ROOMS1");
        }
        assert_eq!(says(&buffers, "ROOMS1"), "100  h", "three figures");
    }
}
