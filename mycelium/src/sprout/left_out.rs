//! What a sprout's seed leaves out, and what is said of it once its
//! start has answered.

use std::io::{self, Write};

use crate::wire::{Reply, Response};

/// What a sprout's seed leaves out, kept to be said once its start has
/// answered, since only then is the session it is about known.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeftOut {
    /// The sprout's own id, which its seed carries where one is sent.
    pub(super) id: String,
    /// Each thing left out, with why.
    pub(super) reasons: Vec<String>,
}

impl LeftOut {
    /// What is said of it, given what its start answered: each reason
    /// once a session started, naming the sprout by its id, the machine
    /// it started on and the session holding it, since a seed too long
    /// for its session goes with its id, which then names nothing else;
    /// and nothing where none started, since then no quest is made at
    /// all. A start whose answer was lost on its way back from another
    /// machine counts as none, though it may have started there, and one
    /// that started counts even where its guard then ends it for
    /// beginning in home, which no answer says.
    #[must_use]
    pub fn told(&self, reply: &Reply) -> Vec<String> {
        let Ok(Response::Started(started)) = reply else {
            return Vec::new();
        };
        self.reasons
            .iter()
            .map(|why| {
                format!(
                    "sprout {} on {}, held as {}: {why}",
                    self.id, started.machine, started.held
                )
            })
            .collect()
    }

    /// Writes to `log` what [`Self::told`] says, a line each, as the node
    /// logs it once its start has answered. Each is escaped before it is
    /// written, since the machine and the held are a far node's words and
    /// a log takes a newline as a line's end.
    ///
    /// # Errors
    ///
    /// Where `log` can't be written.
    pub fn tell(&self, reply: &Reply, log: &mut (impl Write + ?Sized)) -> io::Result<()> {
        for said in self.told(reply) {
            writeln!(log, "{}", crate::declared::controls_escaped(&said))?;
        }
        Ok(())
    }
}
