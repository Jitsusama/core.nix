//! What a caller at the portal's door asked of the window (door.rs),
//! said to the journal with which process asked. The door takes a
//! line from any program of his account that reaches it, and the
//! window then shows a cell he may not have chosen: afterwards the
//! journal is where a cell that came up by no key of his is told
//! from one his launcher asked for.

use super::{Journal, Weight, kept};
use crate::door;

impl Journal {
    /// Says that the cell at `address` was asked for at the door by
    /// the process `by`, where the socket said which, and why it
    /// wasn't shown where the window `refused`. An ask the window
    /// heard too late refused nothing, and its caller was told the
    /// window didn't answer: it is said as unanswered here too.
    pub fn outside(&self, address: &str, by: Option<u32>, refused: Option<&door::Refusal>) {
        let address = kept(address);
        let name = by.and_then(door::called).unwrap_or_default();
        let who = match by {
            Some(pid) if name.is_empty() => format!("process {pid}"),
            Some(pid) => format!("{} ({pid})", kept(&name)),
            None => "a process the door didn't name".to_owned(),
        };
        let how = refused.map(|refusal| match refusal.code {
            door::Code::TooLate => "unanswered",
            door::Code::NoCell | door::Code::NodeSilent => "refused",
        });
        let why = refused.zip(how);
        let why = why.map(|(refusal, how)| format!(": {how}, {}", kept(&refusal.words)));
        let came = why.unwrap_or_default();
        let message = format!("asked from outside by {who} to show {address}{came}");
        let came = how.unwrap_or("shown");
        let fields = [
            ("PORTAL_ASKED", address),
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
    use crate::door::{Code, Refusal};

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
        let none = Refusal {
            code: Code::NoCell,
            words: "it holds no cell at NOPE01".to_owned(),
        };
        journal.outside("NOPE01", Some(u32::MAX), Some(&none));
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
        // One heard too late refused nothing: its caller was told
        // the window didn't answer, and the journal says the same.
        let late = Refusal {
            code: Code::TooLate,
            words: "its window heard too late to answer".to_owned(),
        };
        journal.outside("MIRROR", None, Some(&late));
        let entry = next(&heard).expect("an entry for one heard late");
        let unanswered = "MESSAGE=asked from outside by a process the door didn't name to show \
            MIRROR: unanswered, its window heard too late to answer\n";
        assert!(entry.starts_with(unanswered), "what it says: {entry}");
        let came = "PORTAL_ASKED_CAME=unanswered\n";
        assert!(entry.contains(came), "{came:?} unsaid: {entry}");
        gone(&folder);
    }
}
