//! The ground of a landing end whose machine's node is told as a
//! session's last part lands. Named here, it tells nobody yet.

use std::io;
use std::path::Path;

use super::ground::{Disk, Ground};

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
}
