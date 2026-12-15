//! That the window's own process carries a name only a pi
//! session's commands carry. A show is refused to what carries
//! one, and a login whose environment took a session's names
//! hands them to everything it starts after: his launcher, the
//! daemons and each window. Every show is then refused, his own
//! press too, and each refusal says only where it was asked from.
//! The window's own environment is the one sign of it the window
//! can read, so it says what it carries once, as it starts.

use super::{Journal, Weight, kept};

impl Journal {
    /// Says that this window's own process carries `mark`, and what
    /// follows where the person began it.
    pub fn carries(&self, mark: &str) {
        let mark = kept(mark);
        let message = format!(
            "this window's own process carries {mark}, as one begun by a pi session's command \
             does; if the person began it, their login's environment holds a session's names, \
             and every show asked from that login is refused, the person's own press too, \
             until what asks is begun from a login without them"
        );
        self.send(Weight::Odd, &message, &[]);
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{gone, listening, next};

    #[test]
    fn a_window_that_carries_a_session_s_name_is_an_entry_that_names_it() {
        let (heard, journal, folder) = listening("carried");
        journal.carries("SUBAGENT_RUN_ID");
        let entry = next(&heard).expect("an entry for what it carries");
        let said = "MESSAGE=this window's own process carries SUBAGENT_RUN_ID, as one begun by \
            a pi session's command does; if the person began it, their login's environment \
            holds a session's names, and every show asked from that login is refused, the \
            person's own press too, until what asks is begun from a login without them\n\
            PRIORITY=4\n";
        assert!(entry.starts_with(said), "what it says: {entry}");
        gone(&folder);
    }
}
