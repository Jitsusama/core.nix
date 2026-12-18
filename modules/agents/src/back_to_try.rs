//! Which landings came back to To Try after the daemon held them off
//! it, said once each in the journal, so the hour at home can count
//! returns and not only the held count falling (DM2UB0, 2026-12-18).
//!
//! A landing of core's that the system already carries is still held
//! off To Try while the harness installed lacks what its merge moved,
//! or while that can't be read (carried.rs). Before the daemon weighed
//! the install such a landing rose with the system's switch, so one
//! held off now may have stood in To Try already, and its rising is a
//! return. One only waiting for the system's switch never stood there,
//! and its rising is its first: it isn't kept here.
//!
//! - What is held is kept by the landing's key with what it lacked, in
//!   a file beside the daemon's reading (`FILE`), since what frees one
//!   is most often a switch, which starts the daemon again.
//! - A return is said only of one that then waits in To Try: one he
//!   read while it was held, one its session withdrew and one a day
//!   old rise nowhere, and are let go without a word.
//! - While nothing is told of the system's core, as where what says it
//!   can't be read, nothing of core's is held back and nothing is judged
//!   here: what was held is taken to have stayed so, since nothing came
//!   to hold it.
//! - The line says what the daemon did, not that it was right: a
//!   landing let through by a reading that was wrong, and held again
//!   by the next, is said to return each time.

use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use serde_json::{Map, Value, json};

use crate::carried::Lacks;

/// The file, beside the daemon's reading, that keeps what is held off.
pub const FILE: &str = "landings-held.json";

/// The word the file keeps for what a held landing lacks.
fn word(lacks: Lacks) -> &'static str {
    match lacks {
        Lacks::Install => "install",
        Lacks::Reading => "reading",
    }
}

/// What a held landing lacked, from the file's `word` for it.
fn lacked(word: &str) -> Option<Lacks> {
    match word {
        "install" => Some(Lacks::Install),
        "reading" => Some(Lacks::Reading),
        _ => None,
    }
}

/// What ended the wait of one that lacked `lacks`, as the journal says it.
fn ended(lacks: Lacks) -> &'static str {
    match lacks {
        Lacks::Install => "its install held it",
        Lacks::Reading => "what it waited on was read",
    }
}

/// The landings last held off To Try though the system carried them,
/// each by its key with what it lacked, and where that is kept.
#[derive(Debug, Default)]
pub struct Returns {
    held: BTreeMap<String, Lacks>,
    kept: Option<PathBuf>,
}

impl Returns {
    /// What `path` keeps as held, to keep there what is held from now
    /// on: nothing held where it isn't there or can't be read whole,
    /// which is said, since a return of one held before goes untold.
    pub fn kept_at(path: &Path) -> Self {
        // A file not there truly holds nothing: none is written until a
        // landing is first held off. One there that can't be read is said.
        let said = match fs::read(path) {
            Ok(bytes) => serde_json::from_slice::<Value>(&bytes)
                .ok()
                .and_then(|said| said["held"].as_object().cloned()),
            Err(why) if why.kind() == io::ErrorKind::NotFound => Some(Map::new()),
            Err(_) => None,
        };
        if said.is_none() {
            eprintln!(
                "agents: {} can't be read, so no landing held off before is said to return",
                path.display()
            );
        }
        let held = said
            .iter()
            .flatten()
            .filter_map(|(key, word)| Some((key.clone(), lacked(word.as_str()?)?)))
            .collect();
        Self {
            held,
            kept: Some(path.to_owned()),
        }
    }

    /// The journal's line for each landing held before that `held`
    /// holds no more and that waits in To Try among `records`, and
    /// takes `held` as what is held now, keeping it where it changed.
    pub fn lines<'a>(
        &mut self,
        held: BTreeMap<String, Lacks>,
        records: impl IntoIterator<Item = &'a Value>,
    ) -> Vec<String> {
        if self.held == held {
            return Vec::new();
        }
        // A `try` record with no reading is one waiting in To Try; a
        // record of another kind names no landing, so it is passed over.
        let waiting: HashSet<&str> = records
            .into_iter()
            .filter(|record| record["try"]["read"].is_null())
            .filter_map(|record| record["try"]["landing"].as_str())
            .collect();
        let lines = self
            .held
            .iter()
            .filter(|(key, _)| !held.contains_key(*key) && waiting.contains(key.as_str()))
            .map(|(key, lacks)| {
                format!(
                    "agents: a landing returned to To Try once {}: {key}",
                    ended(*lacks)
                )
            })
            .collect();
        self.held = held;
        if let Some(path) = &self.kept
            && let Err(why) = self.write(path)
        {
            eprintln!("agents: can't keep {}: {why}", path.display());
        }
        lines
    }

    /// Writes what is held to `path` whole, renamed into place.
    fn write(&self, path: &Path) -> io::Result<()> {
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        let held: BTreeMap<&str, &str> = self
            .held
            .iter()
            .map(|(key, lacks)| (key.as_str(), word(*lacks)))
            .collect();
        let writing = path.with_extension("json.new");
        fs::write(&writing, json!({"held": held}).to_string())?;
        fs::rename(&writing, path)
    }

    /// Has the daemon keep what it holds off beside its reading, the
    /// file `landed`, taking up what a daemon before it kept there.
    pub fn keep_beside(landed: &Path) {
        *KEPT.lock().unwrap_or_else(PoisonError::into_inner) =
            Self::kept_at(&landed.with_file_name(FILE));
    }

    /// Journals those lines for the daemon's own rows, against what it
    /// last held off.
    pub fn journal<'a>(
        held: BTreeMap<String, Lacks>,
        records: impl IntoIterator<Item = &'a Value>,
    ) {
        let mut kept = KEPT.lock().unwrap_or_else(PoisonError::into_inner);
        for line in kept.lines(held, records) {
            eprintln!("{line}");
        }
    }
}

/// What the daemon itself last held off: kept nowhere until its start
/// says where ([`Returns::keep_beside`]), as in a test of its rows.
static KEPT: Mutex<Returns> = Mutex::new(Returns {
    held: BTreeMap::new(),
    kept: None,
});

#[cfg(test)]
mod tests {
    use super::*;

    /// A landing's `try` record as landed.rs serves one, read at `read`.
    fn tries(key: &str, read: &Value) -> Value {
        json!({"key": format!("try:agents:{key}"), "kind": "try",
            "try": {"landing": key, "read": read}})
    }

    /// Those held, each by its key with what it lacks.
    fn held(each: &[(&str, Lacks)]) -> BTreeMap<String, Lacks> {
        each.iter()
            .map(|(key, lacks)| ((*key).to_owned(), *lacks))
            .collect()
    }

    // DM2UB0, 67d08adf: one journal line for each landing that returns
    // to To Try after being held off, so the hour counts returns.
    #[test]
    fn a_landing_held_off_is_journalled_once_as_it_comes_back_to_to_try() {
        let mut returns = Returns::default();
        let both = held(&[
            ("s core.nix#2 t", Lacks::Install),
            ("s core.nix#3 t", Lacks::Reading),
        ]);
        let waits = |keys: &[&str]| -> Vec<Value> {
            keys.iter().map(|key| tries(key, &Value::Null)).collect()
        };
        assert_eq!(
            returns.lines(both, &waits(&["s core.nix#1 t"])),
            Vec::<String>::new(),
            "a landing only now held off was said to have returned"
        );
        assert_eq!(
            returns.lines(
                held(&[("s core.nix#3 t", Lacks::Reading)]),
                &waits(&["s core.nix#1 t", "s core.nix#2 t"])
            ),
            vec!["agents: a landing returned to To Try once its install held it: s core.nix#2 t"],
            "one held for the install that now waits in To Try isn't said so, by its key"
        );
        let all = waits(&["s core.nix#1 t", "s core.nix#2 t", "s core.nix#3 t"]);
        assert_eq!(
            returns.lines(BTreeMap::new(), &all),
            vec![
                "agents: a landing returned to To Try once what it waited on was read: \
                 s core.nix#3 t"
            ],
            "one held for what couldn't be read isn't said so as it returns, or the one \
             said already is said again"
        );
        assert_eq!(
            returns.lines(BTreeMap::new(), &all),
            Vec::<String>::new(),
            "a return was said a second time"
        );
    }

    // A return is a row coming back under him: one he read while it
    // was held, or that left the day To Try keeps, comes back nowhere.
    #[test]
    fn a_landing_read_or_gone_while_held_off_returns_nowhere_and_says_nothing() {
        let mut returns = Returns::default();
        returns.lines(
            held(&[
                ("s core.nix#2 t", Lacks::Install),
                ("s core.nix#3 t", Lacks::Install),
            ]),
            &[],
        );
        assert_eq!(
            returns.lines(BTreeMap::new(), &[tries("s core.nix#2 t", &json!(1_000))]),
            Vec::<String>::new(),
            "one he read while it was held, served for History, or one no longer served \
             at all, was said to have returned to To Try"
        );
    }

    // What frees a held landing is most often a switch, which starts
    // the daemon again: what was held has to outlive the daemon.
    #[test]
    fn what_is_held_off_is_kept_so_a_return_is_told_past_a_restart() {
        let folder = std::env::temp_dir().join(format!("agents-held-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("the test's folder");
        let path = folder.join(FILE);
        let mut before = Returns::kept_at(&path);
        before.lines(held(&[("s core.nix#2 t", Lacks::Install)]), &[]);
        let kept = fs::read_to_string(&path);
        let mut after = Returns::kept_at(&path);
        let said = after.lines(BTreeMap::new(), &[tries("s core.nix#2 t", &Value::Null)]);
        let emptied = fs::read_to_string(&path);
        fs::remove_dir_all(&folder).expect("the test's folder gone");
        assert_eq!(
            kept.ok()
                .and_then(|kept| serde_json::from_str::<Value>(&kept).ok()),
            Some(json!({"held": {"s core.nix#2 t": "install"}})),
            "what is held isn't kept in the file as its key and what it lacks"
        );
        assert_eq!(
            said,
            vec!["agents: a landing returned to To Try once its install held it: s core.nix#2 t"],
            "a daemon started again didn't say the return of one held before it"
        );
        assert_eq!(
            emptied
                .ok()
                .and_then(|kept| serde_json::from_str::<Value>(&kept).ok()),
            Some(json!({"held": {}})),
            "one that returned is still kept as held"
        );
    }
}
