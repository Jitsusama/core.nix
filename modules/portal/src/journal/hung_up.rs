//! What the window's own socket (served.rs) says of a caller it
//! hung up on, said to the journal. The library that serves the
//! socket says each on standard error, where a daemon's journal
//! reads it; a window's standard error is the terminal it draws
//! on, so a line said there is written across what he looks at.
//! It is sent here in its place.

use super::{Journal, Weight, kept};

impl Journal {
    /// Says `line`, what the socket's library wrote of a caller it
    /// hung up on: which process that was and what it left unread.
    pub fn hung_up(&self, line: &str) {
        self.send(Weight::Odd, &kept(line), &[]);
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{gone, listening, next};

    #[test]
    fn a_caller_hung_up_on_is_an_entry_that_says_the_line_on_one_line() {
        let (heard, journal, folder) = listening("hung");
        let line = "ostiole-window: hung up on connection 3 (pid 77, watch\ner), which left 256 \
                    lines unread";
        journal.hung_up(line);
        let entry = next(&heard).expect("an entry for a caller hung up on");
        let said = "MESSAGE=ostiole-window: hung up on connection 3 (pid 77, watch\\u{a}er), \
                    which left 256 lines unread\nPRIORITY=4\nSYSLOG_IDENTIFIER=portal\n";
        assert_eq!(entry, said, "what it says");
        gone(&folder);
    }
}
