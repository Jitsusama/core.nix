//! A make's release as the book keeps it: the line a release
//! writes, the name it takes off the lists of agents' machines, and
//! the reading of what was last released at a place.

use std::io;

use serde_json::json;

use super::{AGENTS, Book, Made, agent_machines, kept, named};

impl Book {
    /// Keeps that `made` was released, or let end, and why.
    ///
    /// # Errors
    ///
    /// When the book can't be written.
    pub fn released(&self, made: &Made, why: &str) -> io::Result<()> {
        self.keep(json!({
            "at": jiff::Timestamp::now(),
            "released": { "machine": made.machine, "place": made.place, "why": why },
        }))?;
        self.unname_released(&made.machine);
        Ok(())
    }

    /// Takes a released `machine` out of `agent-rooms` and of
    /// `agent-machines`, where either is there, so a name never outlives
    /// the make it was judged on: a machine made later under the same
    /// name is a room only once it is judged one too. Said in the
    /// journal where it can't be.
    fn unname_released(&self, machine: &str) {
        if !self.stands(AGENTS) && !self.stands(agent_machines::LATER) {
            return;
        }
        let said = named(machine);
        match self.unname_agent_machine(machine) {
            Ok(true) => said!("{said} is a room no longer, since it was released"),
            Ok(false) => {}
            Err(error) => said!("{said} was released, but stays named a room: {error}"),
        }
    }

    /// The machine this realm's node released at `place`, where the
    /// newest line the book keeps of that place in this realm is a
    /// release: none where a make stands there, where the book keeps
    /// no line of the place, and where there is no book. A line cut
    /// short by a crash is read by the last line kept within it, and
    /// what is left of it before that is no line.
    ///
    /// # Errors
    ///
    /// When the book is there but can't be read.
    pub fn released_at(&self, place: &str) -> io::Result<Option<String>> {
        let bytes = match std::fs::read(&self.path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error),
        };
        let mut last = None;
        for line in String::from_utf8_lossy(&bytes).lines() {
            let (Some(kept), _) = kept(line) else {
                continue;
            };
            if kept.realm != self.realm {
                continue;
            }
            if kept.made.is_some_and(|made| made.place == place) {
                last = None;
            } else if let Some(let_go) = kept.released.filter(|let_go| let_go.place == place) {
                last = Some(let_go.machine);
            }
        }
        Ok(last)
    }
}
