//! Which road new work was asked by, said to the journal where it
//! was the node's command (sprout/agents.rs). The line under the
//! cell says that it was; why the agents daemon wasn't there to ask
//! is longer than a line and is read by whoever mends it, so it is
//! kept here, once for each start so asked.
//!
//! How each start ended at the window is said too, once, with the
//! seconds from his ask: refused and why, or the cell it stands as
//! and how that came to him. The journal hears a note of the line
//! only as a frame is drawn with it, so a start whose cell came
//! before the next frame left no line of its own, and a day of his
//! starts couldn't be counted by how they ended (his own words of
//! 10 and 11 December 2026 say they failed him; a count from this
//! journal couldn't say how four of thirty had ended). A start
//! whose cell hadn't come at the window's bound is an end of its
//! own, `unseen`; the cell coming after is a second entry.
//!
//! Work asked a second time with no need for a cloud machine is
//! said as well, with the node's words for why no cloud machine
//! took it: the line says only where it began. So is work asked a
//! second time without the word that its words were typed at the
//! window's line, with the words it was refused in for saying so:
//! it starts with nothing vouching its words, which no line says.

use super::{Journal, PARTED, Weight, kept};

/// How the cell of new work he asked for came to him.
#[derive(Debug, Clone, Copy)]
pub enum Came {
    /// The window asked for it where he was.
    Opening,
    /// The line said its address, he elsewhere by then or typing.
    Said,
    /// He had opened it himself by then.
    His,
}

impl Came {
    /// The journal's word for it and what its line says of it.
    fn said(self) -> (&'static str, &'static str) {
        match self {
            Self::Opening => ("opening", "its cell is opened where he is"),
            Self::Said => ("said", "its address is said, nothing moved under him"),
            Self::His => ("his", "he had opened its cell himself"),
        }
    }
}

impl Journal {
    /// Says that new work he asked `seconds` before wasn't started,
    /// and `why` as the line said it.
    pub fn sprout_refused(&self, seconds: i64, why: &[&str]) {
        let why = kept(&why.join(PARTED));
        let message = format!("new work asked {seconds} s before wasn't started: {why}");
        let fields = [
            ("PORTAL_SPROUT_END", "refused".to_owned()),
            ("PORTAL_SPROUT_SECONDS", seconds.to_string()),
            ("PORTAL_SPROUT_WHY", why),
        ];
        self.send(Weight::Said, &message, &fields);
    }

    /// Says that new work he asked `seconds` before stands as the
    /// cell at that address on that machine, and how it `came` to
    /// him.
    pub fn sprout_came(&self, seconds: i64, (machine, address): (&str, &str), came: Came) {
        let (end, how) = came.said();
        let (machine, address) = (kept(machine), kept(address));
        let message = format!("new work asked {seconds} s before is {address} on {machine}: {how}");
        let fields = [
            ("PORTAL_SPROUT_END", end.to_owned()),
            ("PORTAL_SPROUT_SECONDS", seconds.to_string()),
            ("PORTAL_SPROUT_MACHINE", machine),
            ("PORTAL_SPROUT_ADDRESS", address),
        ];
        self.send(Weight::Said, &message, &fields);
    }

    /// Says that new work he asked `seconds` before started on that
    /// machine and that its cell hasn't come to the window since.
    pub fn sprout_unseen(&self, seconds: i64, machine: &str) {
        let machine = kept(machine);
        let message =
            format!("new work asked {seconds} s before started on {machine}: its cell hasn't come");
        let fields = [
            ("PORTAL_SPROUT_END", "unseen".to_owned()),
            ("PORTAL_SPROUT_SECONDS", seconds.to_string()),
            ("PORTAL_SPROUT_MACHINE", machine),
        ];
        self.send(Weight::Said, &message, &fields);
    }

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

    /// Says that new work is asked again with no need for a cloud
    /// machine, and `why` the node said none took it.
    pub fn sprouted_with_no_cloud(&self, why: &str) {
        let why = kept(why);
        let message = format!("new work is asked again with no need for a cloud machine: {why}");
        let fields = [
            ("PORTAL_SPROUT_NEED", "none".to_owned()),
            ("PORTAL_SPROUT_CLOUDLESS", why),
        ];
        self.send(Weight::Said, &message, &fields);
    }

    /// Says that new work is asked again without saying its words
    /// were typed at the window's line, and `why` it was refused
    /// for saying so.
    pub fn sprouted_unvouched(&self, why: &str) {
        let why = kept(why);
        let message =
            format!("new work is asked again without saying its words were typed here: {why}");
        let fields = [
            ("PORTAL_SPROUT_TYPED", "unsaid".to_owned()),
            ("PORTAL_SPROUT_UNVOUCHED", why),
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
