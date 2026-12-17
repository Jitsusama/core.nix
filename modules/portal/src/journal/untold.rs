//! That the node wasn't told of a key of his that went to a cell
//! (node/keyed.rs). A session on another machine is then refused
//! what it asks for on his screen, and nothing where that is
//! refused says the window's word never reached the node; so the
//! window says why once, for each run of words the node took none
//! of. It is no pain of the window's own: a node from before the
//! word, and one that proves no program, refuse every one.

use super::{Journal, Weight, kept};

impl Journal {
    /// Says the node wasn't told he typed to the cell at `address`,
    /// and `why`.
    pub fn untold(&self, address: &str, why: &str) {
        let (address, why) = (kept(address), kept(why));
        let message = format!("the node wasn't told he typed to {address}: {why}");
        self.send(Weight::Odd, &message, &[("PORTAL_CELL", address)]);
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
}
