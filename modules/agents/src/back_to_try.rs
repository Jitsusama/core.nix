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
//! - A reading of what runs that fails for a moment lets a held landing
//!   through and holds it again at the next, which is said as a return
//!   each time: the line says what the daemon did, not that it was right.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::carried::Lacks;

/// The file, beside the daemon's reading, that keeps what is held off.
pub const FILE: &str = "landings-held.json";

/// The landings last held off To Try though the system carried them,
/// each by its key with what it lacked, and where that is kept.
#[derive(Debug, Default)]
pub struct Returns {
    held: BTreeMap<String, Lacks>,
    kept: Option<PathBuf>,
}

impl Returns {
    /// What `path` keeps as held, to keep there what is held from now
    /// on: nothing held where it isn't there or can't be read whole.
    pub fn kept_at(path: &Path) -> Self {
        let _ = path;
        Self::default()
    }

    /// The journal's line for each landing held before that `held`
    /// holds no more and that waits in To Try among `records`, and
    /// takes `held` as what is held now, keeping it where it changed.
    pub fn lines(&mut self, held: BTreeMap<String, Lacks>, records: &[Value]) -> Vec<String> {
        let _ = (held, records, &self.kept);
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use serde_json::json;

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
