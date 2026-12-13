//! What a sprout's seed leaves out, and what is said of the sprout by
//! its id: where its start went, what its seed left out once that
//! start has answered, and how the proof of its session ended.

use std::io::{self, Write};

use crate::wire::{Reply, Response, Started};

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
            .map(|why| format!("{}: {why}", self.on(started)))
            .collect()
    }

    /// The words each line of a sprout that started begins with: its
    /// id, the machine it started on and the hold it is held as there.
    fn on(&self, started: &Started) -> String {
        format!(
            "sprout {} on {}, held as {}",
            self.id, started.machine, started.held
        )
    }

    /// What is said of where its start went, whatever it answered:
    /// the machine it started on and its hold there, the words each
    /// later line of it begins with, or that it began nowhere and why,
    /// in its refusal's own words. Every sprout whose start is asked
    /// says one, a refused start too, so a search of the node's log by
    /// the sprout's id finds where each went; one refused as it is
    /// judged, before any start is asked, says none. A start whose answer
    /// was lost on its way back from another machine says it began
    /// nowhere, though it may have started there, since the node holds
    /// no machine and no hold to say of it.
    #[must_use]
    pub fn began(&self, reply: &Reply) -> String {
        match reply {
            Ok(Response::Started(started)) => self.on(started),
            Ok(_) => format!(
                "sprout {} began nowhere: its start answered with no session",
                self.id
            ),
            Err(why) => format!("sprout {} began nowhere: {why}", self.id),
        }
    }

    /// What is said of the taints `keys` it said its work tolerates,
    /// by its id, each key as it said it; and nothing of one that
    /// said none. A machine tainted to keep work off it takes a
    /// sprout that names the taint, so whoever keeps the machine
    /// reads here which sprout named which.
    #[must_use]
    pub fn tolerating(&self, keys: &[String]) -> Option<String> {
        let keys = (!keys.is_empty()).then(|| keys.join(", "))?;
        Some(format!(
            "sprout {} is asked as work tolerating {keys}",
            self.id
        ))
    }

    /// What is said as the proof of `started`'s session ends, whichever
    /// way it ends, under the words its start's line said
    /// ([`Self::began`]): that a session of it is present, or why none
    /// is, in the words its asker is answered. Of a session present it
    /// says no address and no session, which the sessions listed under
    /// its hold say.
    #[must_use]
    pub fn proved(&self, started: &Started, proved: &Reply) -> String {
        let how = match proved {
            Ok(_) => "a session of it is present",
            Err(why) => why,
        };
        format!("{}: {how}", self.on(started))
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
            line(&said, log)?;
        }
        Ok(())
    }

    /// Writes to `log` what it said its work tolerates
    /// ([`Self::tolerating`]), where it said anything.
    ///
    /// # Errors
    ///
    /// Where `log` can't be written.
    pub fn tell_tolerating(
        &self,
        keys: &[String],
        log: &mut (impl Write + ?Sized),
    ) -> io::Result<()> {
        self.tolerating(keys)
            .map_or(Ok(()), |said| line(&said, log))
    }

    /// Writes to `log` where its start went ([`Self::began`]) and,
    /// after it, what [`Self::tell`] writes.
    ///
    /// # Errors
    ///
    /// Where `log` can't be written.
    pub fn tell_began(&self, reply: &Reply, log: &mut (impl Write + ?Sized)) -> io::Result<()> {
        line(&self.began(reply), log)?;
        self.tell(reply, log)
    }

    /// Writes to `log` how the proof of `started`'s session ended
    /// ([`Self::proved`]).
    ///
    /// # Errors
    ///
    /// Where `log` can't be written.
    pub fn tell_proved(
        &self,
        started: &Started,
        proved: &Reply,
        log: &mut (impl Write + ?Sized),
    ) -> io::Result<()> {
        line(&self.proved(started, proved), log)
    }
}

/// Writes `said` to `log` as one line, escaped first, since a far
/// node's words and a refusal's are in it and a log takes a newline as
/// a line's end.
fn line(said: &str, log: &mut (impl Write + ?Sized)) -> io::Result<()> {
    writeln!(log, "{}", crate::declared::controls_escaped(said))
}
