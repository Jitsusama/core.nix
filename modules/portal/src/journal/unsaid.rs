//! How many lines a window's socket held back and never said. Each
//! kind of refusal and hang-up is said once a minute, and the next
//! of its kind says how many went unsaid since. A window that ends
//! says no next line, so it says the count as it ends: whoever
//! reads the journal after a flood then knows how large it was.

use super::{Journal, Weight};

impl Journal {
    /// Says that this window ended with `count` lines unsaid.
    pub fn unsaid(&self, count: u64) {
        let lines = if count == 1 { "line" } else { "lines" };
        let message = format!(
            "this window ended with {count} {lines} unsaid, of shows it refused or callers it \
             hung up on, each inside a minute of one like it that it said"
        );
        let fields = [("PORTAL_ASKED_UNSAID", count.to_string())];
        self.send(Weight::Odd, &message, &fields);
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{gone, listening, next};

    #[test]
    fn what_a_window_left_unsaid_is_an_entry_that_counts_it() {
        // A folder no other case of the crate listens in or removes.
        let (heard, journal, folder) = listening("left-unsaid");
        journal.unsaid(12);
        let entry = next(&heard).expect("an entry for what went unsaid");
        let said = "MESSAGE=this window ended with 12 lines unsaid, of shows it refused or \
            callers it hung up on, each inside a minute of one like it that it said\n\
            PRIORITY=4\n";
        assert!(entry.starts_with(said), "what it says: {entry}");
        let count = entry.contains("\nPORTAL_ASKED_UNSAID=12\n");
        assert!(count, "the count as a field: {entry}");
        journal.unsaid(1);
        let entry = next(&heard).expect("an entry for one unsaid");
        let said = "MESSAGE=this window ended with 1 line unsaid, of shows ";
        assert!(entry.starts_with(said), "what it says of one: {entry}");
        gone(&folder);
    }
}
