//! What a caller at the portal's door asked of the window (door.rs),
//! said to the journal with which process asked. The door takes a
//! line from any program of his account that reaches it, and the
//! window then shows a cell he may not have chosen: afterwards the
//! journal is where a cell that came up by no key of his is told
//! from one his launcher asked for.

use super::{Journal, Weight, kept};
use crate::door;

mod said;

/// The process `by` as an entry says it: by what it is called and
/// its number, by its number alone once it has gone, and as one
/// the door didn't name where the socket said none.
fn who(by: Option<u32>) -> String {
    let name = by.and_then(door::called).unwrap_or_default();
    match by {
        Some(pid) if name.is_empty() => format!("process {pid}"),
        Some(pid) => format!("{} ({pid})", kept(&name)),
        None => "a process the door didn't name".to_owned(),
    }
}

impl Journal {
    /// Says that the cell at `address` was asked for at the door by
    /// the process `by`, where the socket said which, and why it
    /// wasn't shown where it `refused`.
    pub fn outside(&self, address: &str, by: Option<u32>, refused: Option<&str>) {
        let came = refused.map_or(("shown", None), |why| ("refused", Some(why)));
        self.asked(Some(address), by, came);
    }

    /// Says that the cell at `address` was asked for at the door by
    /// the process `by` and isn't shown yet: its window has begun
    /// to open it, for this ask or before it, as its socket tells
    /// the caller.
    pub fn opening(&self, address: &str, by: Option<u32>) {
        let why = "its window has begun to open it";
        self.asked(Some(address), by, ("opening", Some(why)));
    }

    /// Says that the process `by` asked for a show that named no
    /// cell as a cell is named, and `why` it was refused. What it
    /// said in a cell's place is not said, and the field a program
    /// reads as an address is left empty.
    pub fn no_cell(&self, by: Option<u32>, why: &str) {
        self.asked(None, by, ("refused", Some(why)));
    }

    /// Says that the cell at `address` was asked for at the door by
    /// the process `by` and that nothing was said of it, and `why`:
    /// an ask the window heard too late refused nothing, and its
    /// caller was told the window didn't answer.
    pub fn unanswered(&self, address: &str, by: Option<u32>, why: &str) {
        self.asked(Some(address), by, ("unanswered", Some(why)));
    }

    /// The entry of an ask from outside: what `came` of it in one
    /// word a program reads, and why where it wasn't shown; of no
    /// cell where it named no `address`.
    pub(super) fn asked(&self, address: Option<&str>, by: Option<u32>, came: (&str, Option<&str>)) {
        let address = address.map(kept);
        let cell = address.as_deref().unwrap_or("no cell");
        let who = who(by);
        let (came, why) = came;
        let why = why.map_or_else(String::new, |why| format!(": {came}, {}", kept(why)));
        let message = format!("asked from outside by {who} to show {cell}{why}");
        let fields = [
            ("PORTAL_ASKED", address.unwrap_or_default()),
            (
                "PORTAL_ASKED_BY",
                by.map_or_else(String::new, |pid| pid.to_string()),
            ),
            ("PORTAL_ASKED_CAME", came.to_owned()),
        ];
        self.send(Weight::Said, &message, &fields);
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{gone, listening, next};

    #[test]
    fn an_ask_from_outside_is_an_entry_with_who_asked_and_what_came_of_it() {
        let (heard, journal, folder) = listening("outside");
        journal.outside("GATE01", None, None);
        let entry = next(&heard).expect("an entry for a cell shown");
        let unnamed =
            "MESSAGE=asked from outside by a process the door didn't name to show GATE01\n";
        assert!(entry.starts_with(unnamed), "what it says: {entry}");
        for field in [
            "PORTAL_ASKED=GATE01\n",
            "PORTAL_ASKED_BY=\n",
            "PORTAL_ASKED_CAME=shown\n",
        ] {
            assert!(entry.contains(field), "{field:?} unsaid: {entry}");
        }
        // A process that has gone has no name to say: its number does.
        let none = "it holds no cell at NOPE01";
        journal.outside("NOPE01", Some(u32::MAX), Some(none));
        let entry = next(&heard).expect("an entry for one refused");
        let refused = format!(
            "MESSAGE=asked from outside by process {} to show NOPE01: refused, it holds no cell at NOPE01\n",
            u32::MAX
        );
        assert!(entry.starts_with(&refused), "what it says: {entry}");
        let by = format!("PORTAL_ASKED_BY={}\n", u32::MAX);
        for field in [by.as_str(), "PORTAL_ASKED_CAME=refused\n"] {
            assert!(entry.contains(field), "{field:?} unsaid: {entry}");
        }
        // One it began to open isn't shown yet, and is said so.
        journal.opening("MIRROR", None);
        let entry = next(&heard).expect("an entry for a cell opening");
        let opening = "MESSAGE=asked from outside by a process the door didn't name to show \
            MIRROR: opening, its window has begun to open it\n";
        assert!(entry.starts_with(opening), "what it says: {entry}");
        let came = "PORTAL_ASKED_CAME=opening\n";
        assert!(entry.contains(came), "{came:?} unsaid: {entry}");
        // One heard too late refused nothing: its caller was told
        // the window didn't answer, and the journal says the same.
        journal.unanswered("MIRROR", None, "its window heard too late to answer");
        let entry = next(&heard).expect("an entry for one heard late");
        let unanswered = "MESSAGE=asked from outside by a process the door didn't name to show \
            MIRROR: unanswered, its window heard too late to answer\n";
        assert!(entry.starts_with(unanswered), "what it says: {entry}");
        let came = "PORTAL_ASKED_CAME=unanswered\n";
        assert!(entry.contains(came), "{came:?} unsaid: {entry}");
        // One that named no cell names none in the field a program
        // reads as an address, and is said so in words.
        journal.no_cell(None, "it carries PI_BASH_CALL");
        let entry = next(&heard).expect("an entry for one that named no cell");
        let none = "MESSAGE=asked from outside by a process the door didn't name to show \
            no cell: refused, it carries PI_BASH_CALL\n";
        assert!(entry.starts_with(none), "what it says: {entry}");
        for field in ["\nPORTAL_ASKED=\n", "\nPORTAL_ASKED_CAME=refused\n"] {
            assert!(entry.contains(field), "{field:?} unsaid: {entry}");
        }
        gone(&folder);
    }
}
