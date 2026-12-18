//! A make's release as the book keeps it: the line a release
//! writes, the name it takes off the lists of agents' machines, the
//! reading of what was last released at a place, and that of each
//! name's newest make, released or not. And the release of a
//! machine made beside the book, which kept no make of it.

use std::collections::BTreeMap;
use std::io;

use serde::Deserialize;
use serde_json::json;

use super::{AGENTS, Book, Made, Torn, agent_machines, kept, named, pieces, torn};

/// Which machine a release let go, and where.
#[derive(Deserialize)]
pub(super) struct Released {
    pub(super) machine: String,
    pub(super) place: String,
    /// Whether the machine was made beside the book, which kept no
    /// make of it ([`Book::released_beside`]). A line kept by a
    /// node from before this says nothing of it, and so none was.
    #[serde(default)]
    pub(super) beside: bool,
}

impl Book {
    /// Keeps that `machine` was released at `place`, and why,
    /// where the book kept no make of it: a machine made beside
    /// the node, which a way the node was given reached. Its line
    /// says so, `"beside": true`, and by that alone the book lets
    /// the machine go for good ([`Book::standing`]), as it does a
    /// make released, until a make of its name stands. A node from
    /// before this reads the line as a release of no make.
    ///
    /// # Errors
    ///
    /// When the book can't be written.
    pub fn released_beside(&self, machine: &str, place: &str, why: &str) -> io::Result<()> {
        let released = json!({ "machine": machine, "place": place, "why": why, "beside": true });
        self.keep(json!({ "at": jiff::Timestamp::now(), "released": released }))?;
        self.unname_released(machine);
        Ok(())
    }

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
    /// name is an agents' machine only once it is judged one too. Said in
    /// the journal where it can't be.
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
    /// and none may: none where a make stands at the place,
    /// whatever was released there under it, where a line cut short
    /// may hide a make there, where the book keeps no release of
    /// the place, and where there is no book. A line cut short may
    /// hide one there where it names the place, where it was cut
    /// before its place, till that machine's release at the place
    /// is kept whole, and where it was cut before its machine,
    /// from then on. The doubt is of the place: a make or a
    /// release of the machine elsewhere leaves it, where
    /// [`Book::standing`]'s, of when a machine ends, lets go. So
    /// a make cut before its place is doubted at every place but
    /// the one its machine is released at, for as long as the book
    /// keeps its line. A release lets go every make of its
    /// machine's name at the place, cut short or whole: a name at
    /// a place is one make, as [`Book::standing`] reads it. A line
    /// cut before it says its realm may be this realm's, so it is
    /// doubted here whichever realm wrote it, and another realm's
    /// release, no line of this realm's, ends none of it.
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
        // Each machine that stands at the place or, its make cut
        // short, may; and whether a make of any machine may.
        let (mut standing, mut any, mut last) = (Vec::new(), false, None);
        for line in String::from_utf8_lossy(&bytes).lines() {
            let (kept, left) = kept(line);
            for piece in left.into_iter().flat_map(pieces) {
                match torn(piece, self.realm.as_deref()) {
                    Torn::Any => any = true,
                    Torn::Machine {
                        machine,
                        place: cut,
                    } if cut.as_deref().is_none_or(|cut| cut == place) => standing.push(machine),
                    Torn::Machine { .. } | Torn::Nothing => {}
                }
            }
            let Some(kept) = kept.filter(|kept| kept.realm == self.realm) else {
                continue;
            };
            if let Some(made) = kept.made {
                if made.place == place {
                    standing.push(made.machine);
                }
            } else if let Some(let_go) = kept.released
                && let_go.place == place
            {
                standing.retain(|machine| *machine != let_go.machine);
                last = Some(let_go.machine);
            }
        }
        Ok(last.filter(|_| !any && standing.is_empty()))
    }

    /// The newest make of each machine this realm's node made, by
    /// its name, whether or not it was released since: what a
    /// machine long let go was booked with, which
    /// [`Book::standing`] keeps no longer. A line of another
    /// realm, or of none, is no make of this realm's. A make whose
    /// line was cut short is read past, so the make before it of
    /// that name is answered.
    ///
    /// # Errors
    ///
    /// When the book is there but can't be read.
    pub fn newest_made(&self) -> io::Result<BTreeMap<String, Made>> {
        let bytes = match std::fs::read(&self.path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(BTreeMap::new()),
            Err(error) => return Err(error),
        };
        let mut newest = BTreeMap::new();
        for line in String::from_utf8_lossy(&bytes).lines() {
            let kept = kept(line).0.filter(|kept| kept.realm == self.realm);
            if let Some(made) = kept.and_then(|kept| kept.made) {
                newest.insert(made.machine.clone(), made);
            }
        }
        Ok(newest)
    }
}
