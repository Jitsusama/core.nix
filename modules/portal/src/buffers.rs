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
//! it, so one whose cell the node has let go stays listed here and is
//! passed over wherever the cells are asked of, and is found again
//! where the node holds it once more.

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
}

impl Buffers {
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
        self.given
    }

    /// Takes the cell at `address` off the list, and says the number
    /// it had, where it was listed.
    pub fn deleted(&mut self, address: &str) -> Option<u32> {
        let number = self.number(address)?;
        self.listed.retain(|buffer| buffer.address != address);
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
    pub fn says(&self, address: &str, shown: &str, before: Option<&str>) -> Option<String> {
        let number = self.number(address)?;
        let marks = if address == shown {
            "%a"
        } else if Some(address) == before {
            "#h"
        } else {
            " h"
        };
        Some(format!("{number:>3} {marks}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        let says = |buffers: &Buffers, address: &str| {
            let said = buffers.says(address, "MIRROR", Some("GATE01"));
            said.unwrap_or_default()
        };
        assert_eq!(says(&buffers, "MIRROR"), "  2 %a", "the one shown");
        assert_eq!(says(&buffers, "GATE01"), "  1 #h", "the one before it");
        assert_eq!(says(&buffers, "ROOMS1"), "  3  h", "any other");
        assert_eq!(says(&buffers, "DRAWER"), "", "no buffer says nothing");
        // The one shown is said so though it was shown before too.
        let shown = buffers.says("MIRROR", "MIRROR", Some("MIRROR"));
        assert_eq!(shown.as_deref(), Some("  2 %a"), "shown before all");
        for _ in 0..97 {
            buffers.deleted("ROOMS1");
            buffers.opened("ROOMS1");
        }
        assert_eq!(says(&buffers, "ROOMS1"), "100  h", "three figures");
    }
}
