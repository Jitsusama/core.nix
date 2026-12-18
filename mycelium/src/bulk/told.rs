//! The ground of a landing end whose machine's node is told as a
//! session's last part lands, so the node asks the session's lay
//! and no turn of the session's has to: a session at rest has none.
//!
//! The landing end is a process of its own and lays no scratch. It
//! says the word once every part a done file names lies whole
//! ([`super::whole::landed`]), and what it is answered changes
//! nothing of the stream: a node from before the word, one that
//! refuses it or none there is said in the log, and the session's
//! own turn lays its scratch as it did before the word was.

use std::io;
use std::path::Path;

use super::ground::{Disk, Ground};
use super::unlaid;

/// A machine landed on, with what tells its node.
#[derive(Debug, Clone)]
pub struct Telling<G, Asks> {
    /// The machine landed on.
    pub ground: G,
    /// What says to that machine's node that every part of a
    /// session's scratch landed, by the hypha, the session and the
    /// machine the parts came from, or why the node didn't take the
    /// word.
    pub asks: Asks,
}

impl<G, Asks> Ground for Telling<G, Asks>
where
    G: Ground,
    Asks: Fn(&str, &str, &str) -> Result<(), String>,
{
    fn here(&self) -> &str {
        self.ground.here()
    }

    fn scratch(&self) -> &Path {
        self.ground.scratch()
    }

    fn state(&self) -> &Path {
        self.ground.state()
    }

    fn disk(&self) -> io::Result<Disk> {
        self.ground.disk()
    }

    fn account(&self) -> u32 {
        self.ground.account()
    }

    fn whole_landed(&self, quest: &str, session: &str, from: &str) {
        if let Err(why) = (self.asks)(quest, session, from) {
            said!("{}", unlaid::untaken(session, from, &why));
        }
    }
}
