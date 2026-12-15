//! What came of a line a caller asked the window to say on its
//! row, said to the journal with which process asked. The words
//! are the caller's to choose and are never an ask's entry: a line
//! that stood on the row is journalled as the row's note, as any
//! note is, and one that never stood there was never before him.
//! Its fields are its own, so a program that reads the shows asked
//! from outside reads none of these among them.

use super::super::{Journal, Weight, kept};
use super::who;

impl Journal {
    /// Says that the process `by` asked for a line and the window
    /// said it on its row.
    pub fn said(&self, by: Option<u32>) {
        self.asked_to_say(by, ("said", None));
    }

    /// Says that the process `by` asked for a line the window said
    /// nowhere, and `why`: one it heard too late refused nothing,
    /// and its caller was told the window didn't answer.
    pub fn say_unanswered(&self, by: Option<u32>, why: &str) {
        self.asked_to_say(by, ("unanswered", Some(why)));
    }

    /// Says that the process `by` asked for a line that was refused
    /// before any window heard it, and `why`.
    pub fn say_refused(&self, by: Option<u32>, why: &str) {
        self.asked_to_say(by, ("refused", Some(why)));
    }

    /// Says that the process `by` asked for a line and an ostiole
    /// that still waited for its cell said it, as `said`, where it
    /// says what it waits on. No window was there to journal it as
    /// its row's note, so this entry holds what was said, in the
    /// field a note is held in.
    pub fn said_waiting(&self, by: Option<u32>, said: &str) {
        let why = format!("where this ostiole says what it still waits for: {said}");
        self.line(by, ("said", Some(&why)), Some(said));
    }

    /// The entry of a line asked for from outside that no entry of
    /// a note holds the words of.
    fn asked_to_say(&self, by: Option<u32>, came: (&str, Option<&str>)) {
        self.line(by, came, None);
    }

    /// The entry of a line asked for from outside: what `came` of
    /// it in one word a program reads, why where it wasn't said on
    /// a row, and what was `said` where no note's entry holds it.
    fn line(&self, by: Option<u32>, came: (&str, Option<&str>), said: Option<&str>) {
        let (came, why) = came;
        let why = why.map_or_else(String::new, |why| format!(": {came}, {}", kept(why)));
        let message = format!("asked from outside by {} to say a line{why}", who(by));
        let by = by.map_or_else(String::new, |pid| pid.to_string());
        let mut fields = vec![("PORTAL_SAY_BY", by), ("PORTAL_SAY_CAME", came.to_owned())];
        fields.extend(said.map(|said| ("PORTAL_SAID", kept(said))));
        self.send(Weight::Said, &message, &fields);
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::tests::{gone, listening, next};

    #[test]
    fn a_line_asked_for_from_outside_is_an_entry_with_who_asked_and_what_came_of_it() {
        let (heard, journal, folder) = listening("said-from-outside");
        let asked = "MESSAGE=asked from outside by a process the door didn't name to say a line";
        journal.said(None);
        let entry = next(&heard).expect("an entry for a line said");
        let said = format!("{asked}\n");
        assert!(entry.starts_with(&said), "one said: {entry}");
        for field in ["\nPORTAL_SAY_BY=\n", "\nPORTAL_SAY_CAME=said\n"] {
            assert!(entry.contains(field), "{field:?} unsaid: {entry}");
        }
        // No field of a show: a program that counts the shows asked
        // from outside counts no line among them.
        assert!(!entry.contains("PORTAL_ASKED"), "said as a show: {entry}");
        journal.say_unanswered(None, "its window heard too late to answer");
        let entry = next(&heard).expect("an entry for one heard late");
        let late = format!("{asked}: unanswered, its window heard too late to answer\n");
        assert!(entry.starts_with(&late), "one heard late: {entry}");
        let came = "\nPORTAL_SAY_CAME=unanswered\n";
        assert!(entry.contains(came), "{came:?} unsaid: {entry}");
        // A process that has gone has no name to say: its number does.
        journal.say_refused(Some(u32::MAX), "it carries PI_BASH_CALL");
        let entry = next(&heard).expect("an entry for one refused");
        let refused = format!(
            "MESSAGE=asked from outside by process {} to say a line: refused, it carries \
            PI_BASH_CALL\n",
            u32::MAX
        );
        assert!(entry.starts_with(&refused), "one refused: {entry}");
        let by = format!("\nPORTAL_SAY_BY={}\n", u32::MAX);
        for field in [by.as_str(), "\nPORTAL_SAY_CAME=refused\n"] {
            assert!(entry.contains(field), "{field:?} unsaid: {entry}");
        }
        gone(&folder);
    }
}
