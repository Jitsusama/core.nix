//! What the window's own socket (served.rs) says of a caller it
//! hung up on, said to the journal. The library that serves the
//! socket says each on standard error, where a daemon's journal
//! reads it; a window's standard error is the terminal it draws
//! on, so a line said there is written across what he looks at.
//! It is sent here in its place.
//!
//! And what the window says of a daemon it watches that is away:
//! the agents daemon's watch of the asks he answered (reach/kept.rs),
//! by which a cell whose ask he answered is counted out. Away, every
//! cell is counted as the node says it, which is no pain of the
//! window's: a machine with no such daemon, and a daemon from before
//! the kind, are away for as long as they run.

use super::{Journal, Weight, kept};

impl Journal {
    /// Says `line`, what the socket's library wrote of a caller it
    /// hung up on: which process that was and what it left unread.
    pub fn hung_up(&self, line: &str) {
        self.send(Weight::Odd, &kept(line), &[]);
    }

    /// Says the agents daemon doesn't say which asks he answered,
    /// and `why`: a cell whose ask he answered is counted among
    /// those that need him until its session takes the answer.
    pub fn answers_unwatched(&self, why: &str) {
        let message = format!(
            "agents doesn't say which asks he answered, so each counts until its session takes \
             his answer: {}",
            kept(why)
        );
        self.send(
            Weight::Said,
            &message,
            &[("PORTAL_ANSWERS", "unwatched".to_owned())],
        );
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

    #[test]
    fn a_daemon_that_says_no_answered_asks_is_an_everyday_entry_that_says_why() {
        let (heard, journal, folder) = listening("unwatched");
        journal.answers_unwatched("the watch was refused: no kind\nanswer-held here");
        let entry = next(&heard).expect("an entry for the watch away");
        let said = "MESSAGE=agents doesn't say which asks he answered, so each counts until its \
                    session takes his answer: the watch was refused: no kind\\u{a}answer-held \
                    here\nPRIORITY=6\nSYSLOG_IDENTIFIER=portal\nPORTAL_ANSWERS=unwatched\n";
        assert_eq!(entry, said, "what it says");
        gone(&folder);
    }
}
