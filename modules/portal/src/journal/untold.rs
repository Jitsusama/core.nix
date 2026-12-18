//! That the node wasn't told of a key of his that went to a cell
//! (node/keyed.rs). A session on another machine is then refused
//! what it asks for on his screen, and nothing where that is
//! refused says the window's word never reached the node; so the
//! window says why once, for each run of words the node took none
//! of. It is no pain of the window's own: a node from before the
//! word, and one that proves no program, refuse every one.
//!
//! And what the node made of a line he said to a session from the
//! window (node/line.rs): that it handed it on, or why it didn't,
//! and never a word of his. Whoever reads a desk's journal then
//! counts the lines he said so and the ones the node refused.

use super::{Journal, Weight, kept};

impl Journal {
    /// Says the node wasn't told he typed to the cell at `address`,
    /// and `why`.
    pub fn untold(&self, address: &str, why: &str) {
        let (address, why) = (kept(address), kept(why));
        let message = format!("the node wasn't told he typed to {address}: {why}");
        self.send(Weight::Odd, &message, &[("PORTAL_CELL", address)]);
    }

    /// Says the node handed the session of the cell called `by` a
    /// line he said from the window, or `refused` it and why.
    pub fn line_said(&self, by: &str, refused: Option<&str>) {
        let by = kept(by);
        let (weight, went, message) = match refused.map(kept) {
            None => {
                let handed = format!("a line he said here was handed to {by}'s session");
                (Weight::Said, "handed", handed)
            }
            Some(why) => {
                let refused = format!("a line he said here wasn't handed to {by}'s session: {why}");
                (Weight::Odd, "refused", refused)
            }
        };
        let fields = [("PORTAL_SAID", went.to_owned()), ("PORTAL_NAME", by)];
        self.send(weight, &message, &fields);
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{gone, listening, next};

    #[test]
    fn a_node_not_told_of_his_keys_is_an_entry_that_names_the_cell_and_says_why() {
        let (heard, journal, folder) = listening("untold");
        journal.untold("GATE01", "not an ask of the worker socket");
        let entry = next(&heard).expect("an entry for the word not taken");
        let said = "MESSAGE=the node wasn't told he typed to GATE01: not an ask of the \
            worker socket\nPRIORITY=4\n";
        assert!(entry.starts_with(said), "what it says: {entry}");
        let cell = entry.contains("\nPORTAL_CELL=GATE01\n");
        assert!(cell, "the cell as a field: {entry}");
        gone(&folder);
    }

    #[test]
    fn a_line_he_said_here_is_an_entry_that_says_how_it_went_and_none_of_his_words() {
        let (heard, journal, folder) = listening("said-here");
        journal.line_said("Gate on a Room", None);
        let entry = next(&heard).expect("an entry for a line handed on");
        let said = "MESSAGE=a line he said here was handed to Gate on a Room's session\n\
                    PRIORITY=6\nSYSLOG_IDENTIFIER=portal\nPORTAL_SAID=handed\n\
                    PORTAL_NAME=Gate on a Room\n";
        assert_eq!(entry, said, "what the journal is told of a line handed on");
        journal.line_said(
            "Gate on a Room",
            Some("this node didn't see\nhis login say it"),
        );
        let entry = next(&heard).expect("an entry for a line refused");
        let said = "MESSAGE=a line he said here wasn't handed to Gate on a Room's session: \
                    this node didn't see\\u{a}his login say it\nPRIORITY=4\n\
                    SYSLOG_IDENTIFIER=portal\nPORTAL_SAID=refused\nPORTAL_NAME=Gate on a Room\n";
        assert_eq!(entry, said, "what the journal is told of a line refused");
        gone(&folder);
    }
}
