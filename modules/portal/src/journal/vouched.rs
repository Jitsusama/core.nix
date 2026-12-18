//! Which road his answer to an approval took (looks/answer/
//! keyed.rs): through the agents daemon, with the surface its node
//! laid the answer as keyed on, or to the node where no daemon was
//! there to ask, with why. A guard's gate takes a pick only on that
//! surface, and turns one back in words that say no more than that
//! none was vouched, so these are what tell a window nothing
//! vouched from one its session refused all the same.

use super::{Journal, Weight, kept};

impl Journal {
    /// Says an approval's answer went through the agents daemon,
    /// and the `surface` its node laid it as keyed on, none where
    /// it laid none.
    pub fn answered_through_agents(&self, surface: Option<&str>) {
        let surface = kept(surface.unwrap_or("none"));
        let message = format!("an approval's answer went through agents: its surface, {surface}");
        let fields = [
            ("PORTAL_ANSWER_BY", "agents".to_owned()),
            ("PORTAL_ANSWER_SURFACE", surface),
        ];
        self.send(Weight::Said, &message, &fields);
    }

    /// Says an approval's answer went to the node, and `why` the
    /// agents daemon wasn't there to ask it of.
    pub fn answered_by_the_node(&self, why: &str) {
        let why = kept(why);
        let message = format!("an approval's answer went to the node, not through agents: {why}");
        let fields = [
            ("PORTAL_ANSWER_BY", "node".to_owned()),
            ("PORTAL_AGENTS", why),
        ];
        self.send(Weight::Said, &message, &fields);
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{gone, listening, next};

    #[test]
    fn each_road_an_approval_s_answer_took_is_an_entry_that_says_which_and_what_of_it() {
        let (heard, journal, folder) = listening("vouched");
        journal.answered_through_agents(Some("portal"));
        let entry = next(&heard).expect("an entry for the daemon's road");
        let said = "MESSAGE=an approval's answer went through agents: its surface, portal\n\
                    PRIORITY=6\nSYSLOG_IDENTIFIER=portal\nPORTAL_ANSWER_BY=agents\n\
                    PORTAL_ANSWER_SURFACE=portal\n";
        assert_eq!(entry, said, "what the journal is told of a surface laid");
        journal.answered_through_agents(None);
        let entry = next(&heard).expect("an entry for a steer unmarked");
        assert!(
            entry.contains(": its surface, none\n"),
            "none laid: {entry}"
        );
        assert!(entry.contains("\nPORTAL_ANSWER_SURFACE=none\n"), "{entry}");
        journal
            .answered_by_the_node("agents isn't at /run/user/1000/daemons/agents.sock:\nrefused");
        let entry = next(&heard).expect("an entry for the node's road");
        let why = "agents isn't at /run/user/1000/daemons/agents.sock:\\u{a}refused";
        let said = format!(
            "MESSAGE=an approval's answer went to the node, not through agents: {why}\n\
             PRIORITY=6\nSYSLOG_IDENTIFIER=portal\nPORTAL_ANSWER_BY=node\nPORTAL_AGENTS={why}\n"
        );
        assert_eq!(entry, said, "what the journal is told of the node's road");
        gone(&folder);
    }
}
