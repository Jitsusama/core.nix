//! A make's release as the book keeps it: the line a release
//! writes, the name it takes off the lists of agents' machines, and
//! the reading of what was last released at a place.

use std::io;

use serde_json::json;

use super::{AGENTS, Book, Doubt, Made, agent_machines, kept, named, pieces, torn};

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

    /// The machine this realm's node last released at `place`,
    /// where the book says none of the realm's makes stands there
    /// and doubts none: none where a make stands at the place,
    /// whatever was released there under it, where a line cut short
    /// may hide a make there, as [`Book::standing`] doubts one,
    /// where the book keeps no release of the place, and where
    /// there is no book.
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
        let (mut standing, mut doubt, mut last) = (Vec::new(), Doubt::default(), None);
        for (at, line) in String::from_utf8_lossy(&bytes).lines().enumerate() {
            let (kept, left) = kept(line);
            for piece in left.into_iter().flat_map(pieces) {
                doubt.torn(at + 1, torn(piece, self.realm.as_deref()));
            }
            let Some(kept) = kept.filter(|kept| kept.realm == self.realm) else {
                continue;
            };
            if let Some(made) = kept.made {
                doubt.made(&made.machine);
                if made.place == place {
                    standing.push(made.machine);
                }
            } else if let Some(let_go) = kept.released {
                doubt.released(&let_go.machine, &let_go.place);
                if let_go.place == place {
                    standing.retain(|machine| *machine != let_go.machine);
                    last = Some(let_go.machine);
                }
            }
        }
        let known = standing.is_empty() && !may_hide_at(&doubt, place);
        Ok(last.filter(|_| known))
    }
}

/// Whether `doubt` says a line cut short may hide a make at `place`:
/// one of any machine, or one of a machine it still names whose
/// place is this one or was cut off.
fn may_hide_at(doubt: &Doubt, place: &str) -> bool {
    match doubt {
        Doubt::None => false,
        Doubt::Any(_) => true,
        Doubt::Of { machines, .. } => machines
            .values()
            .flatten()
            .any(|cut| cut.as_deref().is_none_or(|cut| cut == place)),
    }
}
