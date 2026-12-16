//! What a portal that still waits for its cell did with a show asked
//! of it from outside (coming.rs). No window is there to say on its
//! line that a cell was asked for, so the journal alone tells a
//! second window his launcher opened, or an ask that went nowhere,
//! from one no program caused: which process asked, for which cell,
//! and whether it heard that the cell is opening here or was let go
//! to ask elsewhere. The wait tells of one show a minute at most,
//! so each entry says how many like it went unsaid before it, and
//! the wait's end says how many it never came to say.

use super::{ELSEWHERE, Journal, Weight, kept};
use crate::coming::Said;
use crate::door;

impl Journal {
    /// Says what a wait did, where it waits for the cell `named`,
    /// or for whichever session comes first where it names none.
    pub fn waited(&self, named: Option<&str>, said: &Said) {
        let (address, by, opening, unsaid) = match said {
            Said::Show {
                address,
                by,
                opening,
                unsaid,
            } => (address, *by, *opening, *unsaid),
            Said::Left(count) => return self.left(*count),
            Said::Line {
                by,
                said: Some(said),
            } => return self.said_waiting(*by, said),
            Said::Line { by, said: None } => {
                return self.say_unanswered(*by, door::TOO_LATE);
            }
        };
        let more = match unsaid {
            0 => String::new(),
            more => format!("; {more} more like it went unsaid since the last"),
        };
        if opening {
            let why = format!("this ostiole still waits for it to come{more}");
            return self.asked(Some(address), by, ("opening", Some(&why)));
        }
        let whom = named.map_or_else(|| "whichever session comes first".to_owned(), kept);
        let why = format!("this ostiole still waits for {whom} and let the ask go{more}");
        self.asked(Some(address), by, ("unanswered", Some(&why)));
    }

    /// Says that a wait ended with `count` shows unsaid, in a
    /// field of its own: a window's end counts its unsaid lines in
    /// another, and a reader of either reads no other's count.
    fn left(&self, count: u64) {
        let shows = if count == 1 { "show" } else { "shows" };
        let message = format!(
            "the wait of this ostiole ended with {count} {shows} asked of it from outside \
             unsaid, each inside a minute of one like it that it said"
        );
        let fields = [("PORTAL_WAITED_UNSAID", count.to_string())];
        self.send(Weight::Odd, &message, &fields);
    }
}

/// What a wait for the cell `named` is given to tell: the login's
/// journal, of each thing it says.
pub fn told(named: Option<String>) -> impl Fn(Said) + Send + Sync + 'static {
    move |said| {
        let journal = Journal::login(std::env::var_os(ELSEWHERE));
        journal.waited(named.as_deref(), &said);
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{gone, listening, next};
    use super::*;

    /// A show of `address`, with `unsaid` like it before, asked by
    /// a process that has gone and so has no name to say.
    fn show(address: &str, opening: bool, unsaid: u64) -> Said {
        Said::Show {
            address: address.to_owned(),
            by: Some(u32::MAX),
            opening,
            unsaid,
        }
    }

    #[test]
    fn a_show_answered_in_a_wait_is_an_entry_with_who_asked_and_what_it_heard() {
        let (heard, journal, folder) = listening("waited");
        let by = format!("process {}", u32::MAX);
        journal.waited(Some("GATE01"), &show("GATE01", true, 0));
        let entry = next(&heard).expect("an entry for the cell waited for");
        let opening = format!(
            "MESSAGE=asked from outside by {by} to show GATE01: opening, this ostiole still \
             waits for it to come\n"
        );
        assert!(entry.starts_with(&opening), "what it says: {entry}");
        let came = "\nPORTAL_ASKED_CAME=opening\n";
        assert!(entry.contains(came), "{came:?} unsaid: {entry}");
        journal.waited(Some("GATE01"), &show("MIRROR", false, 0));
        let entry = next(&heard).expect("an entry for another cell");
        let let_go = format!(
            "MESSAGE=asked from outside by {by} to show MIRROR: unanswered, this ostiole \
             still waits for GATE01 and let the ask go\n"
        );
        assert!(entry.starts_with(&let_go), "what it says: {entry}");
        let came = "\nPORTAL_ASKED_CAME=unanswered\n";
        assert!(entry.contains(came), "{came:?} unsaid: {entry}");
        // One that waits for whichever session comes names no cell.
        journal.waited(None, &show("MIRROR", false, 12));
        let entry = next(&heard).expect("an entry of a wait that names none");
        let any = format!(
            "MESSAGE=asked from outside by {by} to show MIRROR: unanswered, this ostiole \
             still waits for whichever session comes first and let the ask go; 12 more \
             like it went unsaid since the last\n"
        );
        assert!(entry.starts_with(&any), "what it says: {entry}");
        journal.waited(Some("GATE01"), &show("GATE01", true, 1));
        let entry = next(&heard).expect("an entry that counts one unsaid");
        let counted = "to come; 1 more like it went unsaid since the last\n";
        assert!(entry.contains(counted), "what it says: {entry}");
        gone(&folder);
    }

    #[test]
    fn a_line_asked_of_a_wait_is_an_entry_that_holds_what_it_said_or_that_it_said_nothing() {
        let (heard, journal, folder) = listening("wait-said");
        let asked = "MESSAGE=asked from outside by a process the door didn't name to say a line";
        let line = "said from outside \u{b7} the session you reopened ended at once";
        let said = Some(line.to_owned());
        journal.waited(Some("GATE01"), &Said::Line { by: None, said });
        let entry = next(&heard).expect("an entry for a line it said");
        // No window was there to journal the line as its row's note,
        // so this entry is the one place the words are kept.
        let whole =
            format!("{asked}: said, where this ostiole says what it still waits for: {line}\n");
        assert!(entry.starts_with(&whole), "one it said: {entry}");
        let kept = format!("\nPORTAL_SAID={line}\n");
        for field in ["\nPORTAL_SAY_CAME=said\n", kept.as_str()] {
            assert!(entry.contains(field), "{field:?} unsaid: {entry}");
        }
        journal.waited(
            None,
            &Said::Line {
                by: None,
                said: None,
            },
        );
        let entry = next(&heard).expect("an entry for a line heard late");
        let late = format!("{asked}: unanswered, its window heard too late to answer\n");
        assert!(entry.starts_with(&late), "one heard late: {entry}");
        assert!(
            !entry.contains("PORTAL_SAID"),
            "words it never said: {entry}"
        );
        gone(&folder);
    }

    #[test]
    fn what_a_wait_left_unsaid_is_an_entry_that_counts_it() {
        let (heard, journal, folder) = listening("wait-left");
        journal.waited(Some("GATE01"), &Said::Left(3));
        let entry = next(&heard).expect("an entry for what went unsaid");
        let said = "MESSAGE=the wait of this ostiole ended with 3 shows asked of it from \
            outside unsaid, each inside a minute of one like it that it said\nPRIORITY=4\n";
        assert!(entry.starts_with(said), "what it says: {entry}");
        let count = "\nPORTAL_WAITED_UNSAID=3\n";
        assert!(entry.contains(count), "the count as a field: {entry}");
        let a_windows = "\nPORTAL_ASKED_UNSAID=";
        assert!(!entry.contains(a_windows), "a window's field: {entry}");
        journal.waited(None, &Said::Left(1));
        let entry = next(&heard).expect("an entry for one unsaid");
        let one = "MESSAGE=the wait of this ostiole ended with 1 show asked ";
        assert!(entry.starts_with(one), "what it says of one: {entry}");
        gone(&folder);
    }
}
