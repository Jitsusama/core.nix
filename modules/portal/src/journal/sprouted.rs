//! Which road new work was asked by, said to the journal where it
//! was the node's command (sprout/agents.rs). The line under the
//! cell says that it was; why the agents daemon wasn't there to ask
//! is longer than a line and is read by whoever mends it, so it is
//! kept here, once for each start so asked.

use super::{Journal, Weight, kept};

impl Journal {
    /// Says that new work is asked by the node's command, and `why`
    /// the agents daemon wasn't there to ask it of.
    pub fn sprouted_by_command(&self, why: &str) {
        let why = kept(why);
        let message = format!("new work is asked by the node's command, not through agents: {why}");
        let fields = [
            ("PORTAL_SPROUT_BY", "command".to_owned()),
            ("PORTAL_AGENTS", why),
        ];
        self.send(Weight::Said, &message, &fields);
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{gone, listening, next};

    #[test]
    fn work_asked_by_the_command_is_an_entry_with_why_the_daemon_wasn_t_asked() {
        let (heard, journal, folder) = listening("sprouted");
        journal.sprouted_by_command("agents answered unproved: its program is\n/usr/bin/python3");
        let entry = next(&heard).expect("an entry for work asked by the command");
        let why = "agents answered unproved: its program is\\u{a}/usr/bin/python3";
        let said = format!(
            "MESSAGE=new work is asked by the node's command, not through agents: {why}\n\
             PRIORITY=6\nSYSLOG_IDENTIFIER=portal\nPORTAL_SPROUT_BY=command\n\
             PORTAL_AGENTS={why}\n"
        );
        assert_eq!(entry, said, "what the journal is told of the road");
        gone(&folder);
    }
}
