//! What a to-do's record says of his done while it is owed its session
//! and late: `owed`. It is weighed as the to-dos are told, beside
//! `resting` (acts/passed.rs) and `awaiting` (acts/turned.rs), for a
//! far to-do and for the folder's alike (acts/home.rs).

use std::sync::PoisonError;

use serde_json::{Value, json};

use super::{Acts, Afar, Sayer, home, passed, steady};
use crate::looked::iso;

impl Acts {
    /// Marks each record whose done is owed its session and late with
    /// `owed`: since when he gave it, and on which machine that session
    /// runs where the node says one. The launcher reads that as his
    /// done kept: its row stays away and History says it hasn't reached
    /// its session (WaitingAfar.js), so only the saying his done stands
    /// on, in the words it stands on, is marked. A done asked on that
    /// record all the same sends it anew. One whose session has ended
    /// is owed the session that has its hypha loaded (acts/passed.rs)
    /// and is marked while one has, with no machine, the ended
    /// session's not being where it goes; while none has, it rests and
    /// says that. One borne on to a saying he never pressed
    /// (acts/borne.rs) stands on that saying and is marked as any is:
    /// a done that reached no session is never read as plain done. A
    /// done marks only a to-do of its own kind, `afar` saying which
    /// are the folder's.
    pub(super) fn owing(&self, records: &mut [Value], afar: &Afar) {
        let late = self.late();
        if late.is_empty() {
            return;
        }
        let far = self.far.lock().unwrap_or_else(PoisonError::into_inner);
        let holds = self.holds.lock().unwrap_or_else(PoisonError::into_inner);
        for record in records {
            let key = record["key"]
                .as_str()
                .and_then(|key| key.strip_prefix("to-do:"));
            let (Some(key), Some(of)) = (key, home::of(record)) else {
                continue;
            };
            let passed = |says: &&Sayer| !says.gone || !passed::unheld(&holds, key);
            let Some(says) = afar.get(key).filter(|says| says.of == of).filter(passed) else {
                continue;
            };
            let at = (key.to_owned(), of);
            let word = far.get(&at).filter(|word| word.field == "done");
            let answered = word.filter(|word| {
                let same = steady(&says.said) == steady(&word.said);
                says.home == word.home && says.raised == word.raised && same
            });
            let Some(word) = answered.filter(|_| late.contains(&at)) else {
                continue;
            };
            let mut owed = json!({"since": iso(i64::try_from(word.at).unwrap_or(0))});
            let machine = record["item"]["owner"]["machine"].as_str();
            if let Some(machine) = machine.filter(|_| !says.gone) {
                owed["machine"] = json!(machine);
            }
            record["owed"] = owed;
        }
    }
}
