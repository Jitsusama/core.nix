//! A session's ahead file bound to the machine it will land on: the
//! two calls a node makes of it, standing here before what they do.

use std::fs;
use std::io;

use super::{Exchange, HANDOVER, Places, Say};
use crate::carry::through::short_host;
use crate::share::tree::content;

impl Places {
    /// Writes beside the ahead file of `session`, of hypha `id`, in
    /// the own folder of this machine, `machine`, of the hypha's
    /// handover, the mark that names `to`: a line each for the
    /// session, `to` and the hash of what stands at the file's name.
    ///
    /// # Errors
    ///
    /// Where the mark can't be written.
    pub fn bind_ahead(&self, machine: &str, id: &str, session: &str, to: &str) -> io::Result<()> {
        let folder = short_host(machine);
        let handover = self.scratch.join(id).join(HANDOVER).join(folder);
        let read = fs::read(handover.join(format!("{session}.ahead.json")));
        let hash = content(&read.unwrap_or_default()).hash;
        let mark = handover.join(format!("{session}.ahead.bound"));
        fs::write(mark, format!("{session}\n{to}\n{hash}\n"))
    }

    /// Whether this machine takes the ahead file a session on `from`
    /// binds to it of hypha `id`: it says so of every one whose
    /// mark of that machine's own word it can look for.
    ///
    /// # Errors
    ///
    /// Where that mark can't be looked for.
    pub fn hold_for_a_pass(&self, from: &str, id: &str) -> Result<(), String> {
        let held = self.held_on_its_word(from, id);
        held.map(|_| ()).map_err(|error| error.to_string())
    }
}

impl Exchange {
    /// What of `says` leaves for the other end: all of it where that
    /// is no worker beside this one, and else what a carry's
    /// handover and a hypha's record let leave
    /// ([`Self::said_to_sibling`]).
    pub(super) fn said_beside(&self, says: Vec<Say>) -> Vec<Say> {
        if self.sibling() {
            self.said_to_sibling(says)
        } else {
            says
        }
    }

    /// What of `say` this end hears: all of it where the other end
    /// is no worker beside this one, and else what a carry's
    /// handover and a hypha's record let in
    /// ([`Self::heard_of_sibling`]).
    pub(super) fn heard_beside(&mut self, say: Say) -> Option<Say> {
        if self.sibling() {
            self.heard_of_sibling(say)
        } else {
            Some(say)
        }
    }
}
