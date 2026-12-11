//! What the net owes a folder's own gate, kept across rounds.
//!
//! A round's head is the next round's base whether it passed or failed,
//! so a round after one that refused a head would compare with that
//! head, find the folder unmoved since, and owe nothing. What is owed is
//! kept here from the round that first saw the folder moved until a head
//! passes it all (`watch/folded.rs`).

use serde_json::json;

use super::{State, now, read_json, write_json};

/// The file that says a folder's gate is owed.
const OWED: &str = "gate-owed.json";

impl State {
    /// The base the folder's gate has been owed since, if it is owed:
    /// the commit whose list names what is owed.
    pub fn gate_owed(&self) -> Option<String> {
        read_json(&self.root.join(OWED)).and_then(|owed| owed["since"].as_str().map(str::to_owned))
    }

    /// Write down that the folder's gate is owed since `base`.
    pub fn owe_gate(&self, base: &str) -> Result<(), String> {
        write_json(
            &self.root.join(OWED),
            &json!({ "since": base, "at": now() }),
        )
    }

    /// Write down that a head passed all the folder's gate was owed.
    pub fn gate_passed(&self) -> Result<(), String> {
        match std::fs::remove_file(self.root.join(OWED)) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(format!(
                "forgetting that the folder's gate was owed: {error}"
            )),
        }
    }
}
