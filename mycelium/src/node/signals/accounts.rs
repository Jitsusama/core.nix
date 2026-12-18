//! Which account of this machine says under which program's label,
//! as the machine's declaration says it under `programs`.
//!
//! A program's line goes under the node's own name, which every far
//! end takes, so who may have one said is the machine's to declare
//! and never an asker's to claim. A row names an account, by the
//! number the kernel names a connecting process by, and the labels
//! that account alone says under:
//!
//! ```json
//! {"programs": [{"account": 1003, "labels": ["run-placer"]}]}
//! ```
//!
//! The worker socket answers such an account two asks, a line under
//! one of its labels and a watch of what answers them, and the node's
//! own socket says no line under a label a row names. A machine that
//! declares no `programs` has no such account, and answers as one
//! did before the key.
//!
//! A row is left out, with the rows beside it kept, where it would
//! let a session say as a program or says what can't be read: one
//! that names the node's own account, which says at the node's own
//! socket, or the account sessions run as; one that holds a key no
//! row does; and one whose account is no number or whose labels are
//! no list. A label that is none is left out of its row alone, and
//! one two accounts name is left out of both, since it would be
//! neither's alone. The node's log says each once for what it holds
//! and again when that changes, as it says an act's row left out.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use serde::Deserialize;
use serde_json::Value;

use crate::wire::Saying;

/// How many rows a declaration's `programs` holds at most; those
/// past them are left out.
pub(in crate::node) const ROWS_MOST: usize = 16;

/// How many labels a row holds at most; those past them are left
/// out.
pub(in crate::node) const LABELS_MOST: usize = 64;

/// How much of a key or a label that is none the log quotes.
const SHOWN: usize = 32;

/// What a machine's declaration says of the accounts its programs
/// run as, as its node reads it ([`Rows::read`]).
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(in crate::node) struct Rows {
    /// The labels each account says under, by the account.
    says: BTreeMap<u32, BTreeSet<String>>,
    /// Each label a row names for an account that is not the node's
    /// own, with the first such account, whether or not that row is
    /// kept: the node's own socket says no line under one.
    named: BTreeMap<String, u32>,
    /// What is left out, each in the words the log says it by.
    left: BTreeSet<String>,
}

impl Rows {
    /// The rows `said`, what a machine's declaration holds under
    /// `programs` and null where it holds none, where its node runs
    /// as the account `node` and its worker socket answers the
    /// sessions of the account `sessions`: none where the socket's
    /// account isn't known, as at the node's own socket, where a row
    /// that names it is kept.
    pub(in crate::node) fn read(said: &Value, node: u32, sessions: Option<u32>) -> Self {
        let mut rows = Self::default();
        if said.is_null() {
            return rows;
        }
        let Some(list) = said.as_array() else {
            rows.leave("\"programs\" is no list of rows, so it declares none".to_owned());
            return rows;
        };
        if list.len() > ROWS_MOST {
            rows.leave(format!(
                "\"programs\" holds {} rows, and each past the first {ROWS_MOST} is left out",
                list.len()
            ));
        }
        let mut twice = BTreeSet::new();
        for (at, row) in list.iter().take(ROWS_MOST).enumerate() {
            let row = match Row::of(row, node, sessions) {
                Ok(row) => row,
                Err(Unkept { why, labels }) => {
                    rows.leave(format!("row {} of \"programs\" is left out: {why}", at + 1));
                    let Some((account, labels)) = labels else {
                        continue;
                    };
                    for label in labels {
                        rows.named.entry(label).or_insert(account);
                    }
                    continue;
                }
            };
            for why in row.left {
                rows.leave(format!("row {} of \"programs\" {why}", at + 1));
            }
            for label in row.labels {
                match rows.named.get(&label) {
                    Some(other) if *other != row.account => {
                        twice.insert(label);
                    }
                    _ => {
                        rows.named.insert(label.clone(), row.account);
                        rows.says.entry(row.account).or_default().insert(label);
                    }
                }
            }
        }
        for label in twice {
            for labels in rows.says.values_mut() {
                labels.remove(&label);
            }
            rows.leave(format!(
                "the label {label:?} of \"programs\" is named for two accounts, so it is left \
                 out of both"
            ));
        }
        rows.says.retain(|_, labels| !labels.is_empty());
        rows
    }

    /// Keeps `why` among what is left out.
    fn leave(&mut self, why: String) {
        self.left.insert(why);
    }

    /// The labels `account` says under, where the declaration gives
    /// it any.
    pub(in crate::node) fn labels_of(&self, account: u32) -> Option<&BTreeSet<String>> {
        self.says.get(&account)
    }

    /// The first account a row names `label` for, where one does.
    pub(in crate::node) fn named_for(&self, label: &str) -> Option<u32> {
        self.named.get(label).copied()
    }

    /// What is left out, each in the words the log says it by, as
    /// they sort: what a test reads of a read that tells no log.
    #[cfg(test)]
    fn left_out(&self) -> impl Iterator<Item = &str> {
        self.left.iter().map(String::as_str)
    }
}

/// A row that is kept: its account, its labels that are labels, and
/// why each of the others is left out of it.
struct Row {
    account: u32,
    labels: Vec<String>,
    left: Vec<String>,
}

/// A row that is left out: why, and where its account and labels
/// could still be read, those, since the node's own socket says no
/// line under a label a row names for another account.
struct Unkept {
    why: String,
    labels: Option<(u32, Vec<String>)>,
}

impl Row {
    /// `said` as a row, or why it is left out.
    fn of(said: &Value, node: u32, sessions: Option<u32>) -> Result<Self, Unkept> {
        let unkept = |why: String| Unkept { why, labels: None };
        let Some(row) = said.as_object() else {
            return Err(unkept("it is no row of keys".to_owned()));
        };
        let stray = row
            .keys()
            .filter(|key| !["account", "labels"].contains(&key.as_str()));
        if let Some(key) = stray.min() {
            let shown: String = key.chars().take(SHOWN).collect();
            return Err(unkept(format!(
                "it holds the key {shown:?}, and a row holds \"account\" and \"labels\" and no \
                 other"
            )));
        }
        let account = row.get("account").and_then(Value::as_u64);
        let Some(account) = account.and_then(|account| u32::try_from(account).ok()) else {
            return Err(unkept(
                "its \"account\" is no account's number, as the kernel names one".to_owned(),
            ));
        };
        let Some(labels) = row.get("labels").and_then(Value::as_array) else {
            return Err(unkept("its \"labels\" is no list of labels".to_owned()));
        };
        let mut kept = Self {
            account,
            labels: Vec::new(),
            left: Vec::new(),
        };
        if labels.len() > LABELS_MOST {
            kept.left.push(format!(
                "holds {} labels, and each past the first {LABELS_MOST} is left out",
                labels.len()
            ));
        }
        for label in labels.iter().take(LABELS_MOST) {
            match label.as_str().map(Saying::label) {
                Some(Ok(label)) => kept.labels.push(label.to_owned()),
                Some(Err(why)) => kept.left.push(format!("has a label left out: {why}")),
                None => kept
                    .left
                    .push("has a label left out: it is no text".to_owned()),
            }
        }
        if account == node {
            return Err(unkept(format!(
                "it names account {account}, the node's own, which says a program's line at \
                 the node's own socket"
            )));
        }
        if sessions == Some(account) {
            return Err(Unkept {
                why: format!(
                    "it names account {account}, which this machine's sessions run as, and no \
                     session says as a program"
                ),
                labels: Some((account, kept.labels)),
            });
        }
        Ok(kept)
    }
}

/// The one key of a machine's declaration this reads, beside all a
/// [`crate::declared::Declared`] holds, which it leaves unread: null
/// where the declaration holds none, taken by the crate's one reader
/// of a heard word.
#[derive(Deserialize)]
struct Said {
    #[serde(default, deserialize_with = "crate::heard::word")]
    programs: Value,
}

/// What this node's log was last told is left out of each declaration
/// it read, by the file. A node reads one file, so it holds as much
/// as that file leaves out; nothing of it is kept past the node, so
/// one started again says each once more.
static TOLD: Mutex<BTreeMap<PathBuf, BTreeSet<String>>> = Mutex::new(BTreeMap::new());

/// Says on the node's log each thing `rows` leaves out of `file`
/// that it didn't say at the read before, and keeps what it leaves
/// out as what was last said of `file`.
fn told(file: &Path, rows: &Rows) {
    let mut told = TOLD.lock().unwrap_or_else(PoisonError::into_inner);
    let before = told.entry(file.to_owned()).or_default();
    for why in rows.left.difference(before) {
        said!("the accounts that programs run as, as this machine declares them: {why}");
    }
    before.clone_from(&rows.left);
}

/// The rows the declaration at `file` says under `programs`
/// ([`Rows::read`]), and none where it isn't sealed by `declarers`,
/// can't be read or has given the node no answer yet. What it leaves
/// out is said on the node's log where the worker socket's account is
/// known, `sessions`, and not at the read before ([`told`]): a read
/// that doesn't know it keeps a row the other leaves out, and the two
/// would say each other's lines anew at every ask.
pub(in crate::node) fn rows(
    file: &Path,
    declarers: &[u32],
    node: u32,
    sessions: Option<u32>,
) -> Rows {
    let text = crate::declared::text_sealed(file, declarers);
    let said = text
        .ok()
        .and_then(|text| serde_json::from_slice::<Said>(&text).ok());
    let rows = said.map_or_else(Rows::default, |said| {
        Rows::read(&said.programs, node, sessions)
    });
    if sessions.is_some() {
        told(file, &rows);
    }
    rows
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    /// The account a test's node runs as.
    const NODE: u32 = 990;

    /// The account a test's sessions run as.
    const SESSIONS: u32 = 1001;

    /// The rows `programs` declares, read as the worker socket reads
    /// them.
    fn read(programs: &Value) -> Rows {
        Rows::read(programs, NODE, Some(SESSIONS))
    }

    /// The labels `rows` gives `account`, as they sort.
    fn labels(rows: &Rows, account: u32) -> Vec<&str> {
        let labels = rows.labels_of(account).into_iter().flatten();
        labels.map(String::as_str).collect()
    }

    // A machine that declares no programs has no account that says
    // as one, and its log has nothing to say of it: every machine
    // from before the key is one, and none of them is at fault.
    #[test]
    fn a_declaration_that_names_no_programs_declares_none_and_leaves_nothing_out() {
        let none = read(&Value::Null);

        assert_eq!(none, Rows::default());
        assert_eq!(none.labels_of(1003), None);
        assert_eq!(none.named_for("run-placer"), None);
        assert_eq!(none.left_out().count(), 0, "nothing is said of none");
    }

    // The row is the whole of who says under a label: the account by
    // the number the kernel names it by, and the labels it alone says
    // under. Two rows of one account are that account's labels all.
    #[test]
    fn a_row_gives_its_account_its_labels_and_two_rows_of_one_account_are_one() {
        let rows = read(&json!([
            {"account": 1003, "labels": ["run-placer", "teller"]},
            {"account": 1004, "labels": ["backup"]},
            {"account": 1003, "labels": ["sweeper"]},
        ]));

        assert_eq!(labels(&rows, 1003), ["run-placer", "sweeper", "teller"]);
        assert_eq!(labels(&rows, 1004), ["backup"]);
        assert_eq!(rows.named_for("teller"), Some(1003));
        assert_eq!(rows.labels_of(SESSIONS), None);
        assert_eq!(rows.left_out().count(), 0, "all of it is read");
    }

    // A session's line is said under its own name. A row that named
    // the account sessions run as would let any of them say as the
    // program, and one that named the node's own would say what the
    // node's own socket already does, so each is left out and said,
    // and the rows beside them are kept.
    #[test]
    fn a_row_of_the_nodes_account_or_of_the_sessions_is_left_out_and_said() {
        let rows = read(&json!([
            {"account": SESSIONS, "labels": ["run-placer"]},
            {"account": NODE, "labels": ["backup"]},
            {"account": 1003, "labels": ["teller"]},
        ]));

        assert_eq!(rows.labels_of(SESSIONS), None, "no session says as one");
        assert_eq!(rows.labels_of(NODE), None);
        assert_eq!(
            labels(&rows, 1003),
            ["teller"],
            "the row beside them is kept"
        );
        let left: Vec<&str> = rows.left_out().collect();
        assert_eq!(
            left,
            [
                "row 1 of \"programs\" is left out: it names account 1001, which this \
                 machine's sessions run as, and no session says as a program",
                "row 2 of \"programs\" is left out: it names account 990, the node's own, \
                 which says a program's line at the node's own socket",
            ]
        );
        // The node's own socket says no line under a label a row
        // names for another account, kept or not: the label is that
        // account's to say under once its row is mended.
        assert_eq!(rows.named_for("run-placer"), Some(SESSIONS));
        assert_eq!(rows.named_for("backup"), None, "the node's own is its own");
        // Read where the socket's account isn't known, the row stands.
        let row = json!([{"account": SESSIONS, "labels": ["run-placer"]}]);
        let unknown = Rows::read(&row, NODE, None);
        assert_eq!(labels(&unknown, SESSIONS), ["run-placer"]);
    }

    // A row with a key no row holds may be a row of a newer shape
    // that says less than it seems to, so it gives nothing. A label
    // that is none is left out alone: the labels beside it are the
    // account's still.
    #[test]
    fn a_row_with_a_stray_key_is_left_out_and_a_label_that_is_none_alone() {
        let rows = read(&json!([
            {"account": 1003, "labels": ["teller"], "sudo": true},
            {"account": "hub", "labels": ["teller"]},
            {"account": 1004, "labels": "teller"},
            {"account": 1005, "labels": ["backup", "Back Up", 7]},
            "run-placer",
        ]));

        assert_eq!(rows.labels_of(1003), None);
        assert_eq!(rows.labels_of(1004), None);
        assert_eq!(labels(&rows, 1005), ["backup"], "its other labels stand");
        assert_eq!(rows.named_for("teller"), None);
        let left: Vec<&str> = rows.left_out().collect();
        assert_eq!(
            left,
            [
                "row 1 of \"programs\" is left out: it holds the key \"sudo\", and a row \
                 holds \"account\" and \"labels\" and no other",
                "row 2 of \"programs\" is left out: its \"account\" is no account's number, \
                 as the kernel names one",
                "row 3 of \"programs\" is left out: its \"labels\" is no list of labels",
                "row 4 of \"programs\" has a label left out: a program's label is 1 to 32 \
                 of a-z, 0-9 and -, which \"Back Up\" isn't; say one that is",
                "row 4 of \"programs\" has a label left out: it is no text",
                "row 5 of \"programs\" is left out: it is no row of keys",
            ]
        );
        let unlisted = read(&json!({"account": 1003, "labels": ["teller"]}));
        assert_eq!(unlisted.labels_of(1003), None);
        let left: Vec<&str> = unlisted.left_out().collect();
        assert_eq!(
            left,
            ["\"programs\" is no list of rows, so it declares none"]
        );
    }

    // A label is one account's alone, or the name it goes under says
    // nothing of who said it. One two accounts name is neither's.
    #[test]
    fn a_label_two_accounts_name_is_left_out_of_both() {
        let rows = read(&json!([
            {"account": 1003, "labels": ["run-placer", "teller"]},
            {"account": 1004, "labels": ["teller", "backup"]},
        ]));

        assert_eq!(labels(&rows, 1003), ["run-placer"]);
        assert_eq!(labels(&rows, 1004), ["backup"]);
        assert_eq!(
            rows.named_for("teller"),
            Some(1003),
            "the node says none as it"
        );
        let left: Vec<&str> = rows.left_out().collect();
        assert_eq!(
            left,
            [
                "the label \"teller\" of \"programs\" is named for two accounts, so it is left \
              out of both"
            ]
        );
        // An account whose every label is so is no program's account.
        let both = read(&json!([
            {"account": 1003, "labels": ["teller"]},
            {"account": 1004, "labels": ["teller"]},
        ]));
        assert_eq!(both.labels_of(1003), None);
        assert_eq!(both.labels_of(1004), None);
    }

    // The declaration is read at each connection, so what it may
    // hold is bounded: sixteen rows, and sixty-four labels a row.
    #[test]
    fn no_more_than_16_rows_and_64_labels_a_row_are_read() {
        let row = |n: u32| json!({"account": 2000 + n, "labels": [format!("p{n}")]});
        let many: Vec<Value> = (0..17).map(row).collect();
        let rows = read(&json!(many));
        assert_eq!(labels(&rows, 2015), ["p15"], "the sixteenth is read");
        assert_eq!(rows.labels_of(2016), None, "the seventeenth isn't");
        let left: Vec<&str> = rows.left_out().collect();
        assert_eq!(
            left,
            ["\"programs\" holds 17 rows, and each past the first 16 is left out"]
        );

        let labelled: Vec<String> = (0..65).map(|n| format!("l{n:02}")).collect();
        let rows = read(&json!([{"account": 1003, "labels": labelled}]));
        assert_eq!(rows.labels_of(1003).map(BTreeSet::len), Some(64));
        assert_eq!(rows.named_for("l64"), None, "the sixty-fifth isn't read");
        let left: Vec<&str> = rows.left_out().collect();
        assert_eq!(
            left,
            [
                "row 1 of \"programs\" holds 65 labels, and each past the first 64 is left \
                 out"
            ]
        );
    }

    // A node built before the key reads past it: what a declaration
    // held before is read as it was with the key beside it, by the
    // reader of a machine's declaration and by the reader of its
    // acts, so a machine may declare programs before every node that
    // reads its declaration knows the key.
    #[test]
    fn what_a_declaration_held_before_is_read_as_it_was_beside_the_key() {
        let before = json!({
            "reach": ["home"],
            "outlives": [],
            "costs_money": true,
            "taints": [],
            "acts": {"sweep": {"runs": ["sweep"], "does": "sweeps"}},
        });
        let mut with = before.clone();
        with["programs"] = json!([{"account": 1003, "labels": ["run-placer"]}]);
        let dir = tempfile::tempdir().expect("a temporary folder");
        let declarers = [0, 65534, rustix::process::geteuid().as_raw()];
        let read_at = |name: &str, declared: &Value| {
            let file = dir.path().join(name);
            std::fs::write(&file, declared.to_string()).expect("a declaration is written");
            let text = crate::declared::text_sealed(&file, &declarers).expect("sealed");
            let whole: crate::declared::Declared =
                serde_json::from_slice(&text).expect("a declaration");
            let acts = crate::acts::declared(&file, &declarers).expect("its acts");
            (
                serde_json::to_value(whole).expect("as it was read"),
                acts.keys().cloned().collect::<Vec<String>>(),
                rows(&file, &declarers, NODE, Some(SESSIONS)),
            )
        };

        let (whole, acts, none) = read_at("before.json", &before);
        let (whole_with, acts_with, some) = read_at("with.json", &with);

        assert_eq!(whole_with, whole, "the declaration reads as before");
        assert_eq!(acts_with, acts, "and so do its acts");
        assert_eq!(acts, ["sweep"]);
        assert_eq!(none, Rows::default(), "a file with no key declares none");
        assert_eq!(labels(&some, 1003), ["run-placer"]);
    }
}
