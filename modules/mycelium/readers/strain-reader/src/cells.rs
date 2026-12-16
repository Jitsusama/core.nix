//! Which cells run on this machine, and which addresses are one cell's,
//! as a node lists its sessions (`mycelium sessions`).
//!
//! A machine's reader judges only the cells that run on it and stand
//! busy or idle there: one that ended, sleeps parked or can't be reached
//! takes nothing in, so what is put to it strains nobody yet. A session
//! goes by several addresses, its quest's and its own, and a message may
//! name any of them, so what each was sent is folded into one count
//! ([`Listed::fold`]): an address is the cell's that signs with it, and
//! otherwise the first listed cell's that keeps it as an older one.
//!
//! Everything read here is a session's own writing, passed on by its
//! node, so only what has the shape it should is kept: an address of an
//! address's shape, and a subject of a subject's.

use std::collections::BTreeMap;

use serde::Deserialize;

use crate::is_address;

/// The most subjects kept of a cell, and the longest one, in bytes.
const MOST_SUBJECTS: usize = 8;
const LONGEST_SUBJECT: usize = 100;

/// A cell of this machine that is busy or idle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cell {
    /// The address it signs with.
    pub address: String,
    /// What it says it works on, as its presence declares it.
    pub subjects: Vec<String>,
}

/// What a node's list of sessions says of this machine's cells and of
/// every cell's addresses.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Listed {
    /// This machine's live cells, in the order they were listed.
    pub own: Vec<Cell>,
    /// Each address a cell goes by, with the one it signs with.
    names: BTreeMap<String, String>,
}

#[derive(Deserialize)]
struct Answer {
    #[serde(rename = "Ok")]
    ok: Sessions,
}

#[derive(Deserialize)]
struct Sessions {
    #[serde(rename = "Sessions")]
    sessions: Vec<Session>,
}

#[derive(Deserialize)]
struct Session {
    #[serde(default)]
    address: String,
    #[serde(default)]
    machine: String,
    #[serde(default)]
    state: String,
    #[serde(default)]
    presence: Presence,
}

#[derive(Deserialize, Default)]
struct Presence {
    #[serde(default)]
    addresses: Vec<String>,
    #[serde(default)]
    subjects: Vec<String>,
}

/// Whether `said` is a subject as a cell declares one: a path of plain
/// letters, such as `tern:src/link`, and no sentence.
fn is_subject(said: &str) -> bool {
    !said.is_empty()
        && said.len() <= LONGEST_SUBJECT
        && said
            .bytes()
            .all(|each| each.is_ascii_alphanumeric() || b".:/_@-".contains(&each))
}

impl Listed {
    /// What `answer`, a node's list of its sessions as JSON, says, with
    /// `machine` this machine's name; or why it says nothing.
    pub fn read(answer: &[u8], machine: &str) -> Result<Self, String> {
        let answer: Answer = serde_json::from_slice(answer).map_err(|why| why.to_string())?;
        let sessions: Vec<Session> = answer
            .ok
            .sessions
            .into_iter()
            .filter(|session| is_address(&session.address))
            .collect();
        let mut listed = Self::default();
        // The address a cell signs with is its own before it is anyone's
        // older one, whichever is listed first.
        for session in &sessions {
            listed
                .names
                .entry(session.address.clone())
                .or_insert_with(|| session.address.clone());
        }
        for session in &sessions {
            for older in session.presence.addresses.iter().filter(|a| is_address(a)) {
                listed
                    .names
                    .entry(older.clone())
                    .or_insert_with(|| session.address.clone());
            }
        }
        for session in sessions {
            let live = matches!(session.state.as_str(), "busy" | "idle");
            let already = listed
                .own
                .iter()
                .any(|cell| cell.address == session.address);
            if live && session.machine == machine && !already {
                listed.own.push(Cell {
                    address: session.address,
                    subjects: session
                        .presence
                        .subjects
                        .into_iter()
                        .filter(|subject| is_subject(subject))
                        .take(MOST_SUBJECTS)
                        .collect(),
                });
            }
        }
        Ok(listed)
    }

    /// What each cell was sent, from what each address was: the counts
    /// of one cell's addresses summed under the one it signs with, and
    /// an address no listed cell goes by kept as a cell of its own.
    #[must_use]
    pub fn fold(&self, by: &BTreeMap<String, u32>) -> BTreeMap<String, u32> {
        let mut folded = BTreeMap::new();
        for (address, count) in by {
            let signs = self.names.get(address).unwrap_or(address);
            let sum: &mut u32 = folded.entry(signs.clone()).or_default();
            *sum = sum.saturating_add(*count);
        }
        folded
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SESSIONS: &str = r#"{"Ok": {"Sessions": [
        {"address": "HARBOR", "machine": "kestrel", "state": "busy", "title": "words",
         "presence": {"addresses": ["HARBOR", "0A1B2C3D"],
                      "subjects": ["tern:src/link", "a sentence, of words", "tern:docs"]}},
        {"address": "SKIFF1", "machine": "kestrel", "state": "idle",
         "presence": {"addresses": ["SKIFF1", "HARBOR", "OLDER1"]}},
        {"address": "ENDED1", "machine": "kestrel", "state": "ended",
         "presence": {"addresses": ["ENDED1"]}},
        {"address": "PARKED", "machine": "kestrel", "state": "parked"},
        {"address": "OSPREY", "machine": "osprey", "state": "busy"},
        {"address": "not an address", "machine": "kestrel", "state": "busy"}
    ]}}"#;

    fn listed() -> Listed {
        Listed::read(SESSIONS.as_bytes(), "kestrel").expect("the list is read")
    }

    #[test]
    fn this_machine_s_busy_and_idle_cells_are_its_own_and_no_others() {
        let own: Vec<String> = listed().own.into_iter().map(|cell| cell.address).collect();
        assert_eq!(own, ["HARBOR", "SKIFF1"]);
    }

    #[test]
    fn a_cell_s_subjects_are_kept_only_where_they_are_a_subject_s_shape() {
        assert_eq!(listed().own[0].subjects, ["tern:src/link", "tern:docs"]);
    }

    #[test]
    fn what_a_cell_s_addresses_were_sent_is_summed_under_the_one_it_signs_with() {
        let by = [
            ("HARBOR", 3),
            ("0A1B2C3D", 2),
            ("OLDER1", 4),
            ("SKIFF1", 1),
            ("GONE01", 5),
        ]
        .into_iter()
        .map(|(address, count)| (address.to_owned(), count))
        .collect();
        let folded = listed().fold(&by);
        let expected: BTreeMap<String, u32> = [("HARBOR", 5), ("SKIFF1", 5), ("GONE01", 5)]
            .into_iter()
            .map(|(address, count)| (address.to_owned(), count))
            .collect();
        // HARBOR is the cell's that signs with it, though SKIFF1 keeps
        // it as an older address; OLDER1 is SKIFF1's alone.
        assert_eq!(folded, expected);
    }

    #[test]
    fn a_cell_listed_twice_is_one_cell_as_it_was_first_listed() {
        let twice = Listed::read(
            br#"{"Ok": {"Sessions": [
                {"address": "HARBOR", "machine": "kestrel", "state": "idle",
                 "presence": {"subjects": ["tern:docs"]}},
                {"address": "HARBOR", "machine": "kestrel", "state": "busy",
                 "presence": {"subjects": ["other:thing"]}}
            ]}}"#,
            "kestrel",
        )
        .expect("the list is read");
        assert_eq!(twice.own.len(), 1, "{:?}", twice.own);
        assert_eq!(twice.own[0].subjects, ["tern:docs"]);
    }

    #[test]
    fn an_answer_that_lists_no_sessions_says_nothing_and_says_why() {
        for answer in ["", "{}", r#"{"Err": "no"}"#, r#"{"Ok": {"Sessions": 7}}"#] {
            let read = Listed::read(answer.as_bytes(), "kestrel");
            assert!(read.is_err(), "{answer:?} was read as {read:?}");
        }
    }
}
