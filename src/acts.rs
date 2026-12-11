//! The acts a machine declares: fixed commands, each by a name, that
//! its node runs for whoever asks the name. The person, 11 December
//! 2026: "we need to support running commands across machines
//! connected to the mycelium", having just run one by hand as root
//! on a machine of his to let a cell use it. A run already crosses machines, as an
//! account; what it could not do is what only root may, and no
//! asker's word may ever reach root. So an act is a
//! name and nothing else: the words it runs are the machine's own,
//! read from the declaration only root writes
//! ([`crate::declared::sealed`]), their first a program by its whole
//! path, and how they reach root is theirs to hold, as the machine's
//! configuration lays it. The node knows no such road: it runs the
//! words exactly, as its own account, through no shell.
//!
//! The words are believed as the rest of that file is: whoever may
//! write it may write anything the node does, so the node looks at no
//! program it names. One in a system's profile, which root alone
//! writes, stays the same word across builds, so a switch that
//! changes nothing of an act leaves the declaration as it was and
//! starts no node again; root's reach from there is bound by what the
//! configuration grants the account, never by the node.
//!
//! One act of a name runs on a machine at a time ([`Going`]): twenty
//! cells that meet one deaf watcher must not end it twenty times.
//! Nothing is queued and nothing is asked again, here or anywhere.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};

use serde::Deserialize;

/// The most letters an act's name holds.
pub const NAME_MOST: usize = 64;

/// The most names a refusal says of the acts a machine declares.
const SAID_MOST: usize = 16;

/// What refuses a name that is none an act goes by ([`named`]).
pub const UNNAMED: &str = "an act's name is one to 64 small letters, digits and dashes";

/// What refuses a run that says it is an act and names a command too:
/// neither is run, since which was meant is not the node's to choose.
pub const NAMES_A_COMMAND: &str = "an act runs the words its machine declares and no others: \
                                   this ask names a command too, so nothing is run";

/// Whether `name` is one an act goes by: one to [`NAME_MOST`] small
/// letters, digits and dashes. It is said in refusals and kept in
/// records, so it holds nothing that breaks a line.
#[must_use]
pub fn named(name: &str) -> bool {
    let letter = |one: u8| one.is_ascii_lowercase() || one.is_ascii_digit() || one == b'-';
    !name.is_empty() && name.len() <= NAME_MOST && name.bytes().all(letter)
}

/// Whether `said` could say who asks an act, as another machine's
/// node carries it: a cell's address or a session's id, one to
/// [`NAME_MOST`] letters, digits and dashes. It is kept in records
/// and said in refusals a model may read, so a carried asker in any
/// other shape is kept as none.
#[must_use]
pub fn asker_said(said: &str) -> bool {
    let letter = |one: u8| one.is_ascii_alphanumeric() || one == b'-';
    !said.is_empty() && said.len() <= NAME_MOST && said.bytes().all(letter)
}

/// An act as a machine declares it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Act {
    /// The words it runs, the first a program by its whole path.
    pub runs: Vec<String>,
    /// What it does, in a line, for whoever lists the acts.
    #[serde(default)]
    pub does: Option<String>,
}

/// The one key of a machine's declaration this reads, beside all a
/// [`crate::declared::Declared`] holds, which it leaves unread.
#[derive(Deserialize)]
struct Said {
    #[serde(default)]
    acts: BTreeMap<String, serde_json::Value>,
}

/// The acts the configuration at `file` declares, by name: its `acts`,
/// each `{"runs": [words], "does": "a line"}`. They are taken only
/// from a file no account but `declarers` can change, as a fence's
/// launcher is ([`crate::declared::launcher`]), and no program they
/// name is looked at. A row whose name is
/// none ([`named`]), that isn't in this shape or that runs no words is
/// left out, never the others; a file that says no `acts`, or isn't
/// JSON, declares none.
///
/// # Errors
///
/// When the file isn't sealed so, or can't be read.
pub fn declared(file: &Path, declarers: &[u32]) -> Result<BTreeMap<String, Act>, String> {
    let unfit = |why: String| format!("what {} declares can't name an act: {why}", file.display());
    crate::declared::sealed(file, declarers).map_err(unfit)?;
    let text = fs::read(file).map_err(|error| unfit(format!("it can't be read: {error}")))?;
    let said =
        serde_json::from_slice::<Said>(&text).map_or_else(|_| BTreeMap::new(), |said| said.acts);
    Ok(said
        .into_iter()
        .filter(|(name, _)| named(name))
        .filter_map(|(name, row)| Some((name, serde_json::from_value::<Act>(row).ok()?)))
        .filter(|(_, act)| !act.runs.is_empty())
        .collect())
}

/// The words `machine` runs for the act `name`, as the configuration
/// at `file` declares them ([`declared`]): exactly those, with nothing
/// of an asker's among them.
///
/// # Errors
///
/// When the name is none an act goes by, the file isn't sealed, it
/// declares no act of that name, saying those it does, or the act's
/// first word is no whole path, which would be found by where the
/// node happens to stand.
pub fn words(
    file: &Path,
    name: &str,
    declarers: &[u32],
    machine: &str,
) -> Result<Vec<String>, String> {
    if !named(name) {
        return Err(UNNAMED.to_owned());
    }
    let all = declared(file, declarers)?;
    let Some(act) = all.get(name) else {
        return Err(undeclared(machine, name, &all));
    };
    let program = act.runs.first().map_or("", String::as_str);
    if !Path::new(program).is_absolute() {
        return Err(format!(
            "{machine}'s act {name} runs {program}, which is no whole path, so it isn't run"
        ));
    }
    Ok(act.runs.clone())
}

/// What refuses the act `name` on `machine`, which declares `all` and
/// none of that name: the names it does declare, the first
/// [`SAID_MOST`] as they sort, so whoever asked reads what to ask.
fn undeclared(machine: &str, name: &str, all: &BTreeMap<String, Act>) -> String {
    if all.is_empty() {
        return format!("{machine} declares no act named {name}; it declares none");
    }
    let names: Vec<&str> = all.keys().take(SAID_MOST).map(String::as_str).collect();
    let more = match all.len() - names.len() {
        0 => String::new(),
        more => format!(", and {more} more"),
    };
    format!(
        "{machine} declares no act named {name}; it declares: {}{more}",
        names.join(", ")
    )
}

/// The acts running on this machine now, each by its name with who
/// asked it: what holds a machine to one act of a name at a time.
#[derive(Debug, Default)]
pub struct Going(Mutex<BTreeMap<String, String>>);

impl Going {
    /// Takes the act `name` as running here on `machine`, asked by
    /// `asker`, as a refusal says who asked: a cell's address, or the
    /// person. It runs until what this answers is dropped.
    ///
    /// # Errors
    ///
    /// When an act of that name runs here now, saying who asked that
    /// one: it is never queued and never begun twice.
    pub fn begin(self: &Arc<Self>, name: &str, asker: &str, machine: &str) -> Result<Held, String> {
        let mut going = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(first) = going.get(name) {
            return Err(format!("{machine} runs {name} now, asked by {first}"));
        }
        going.insert(name.to_owned(), asker.to_owned());
        Ok(Held {
            going: Arc::clone(self),
            name: name.to_owned(),
        })
    }
}

/// An act taken as running ([`Going::begin`]), until this is dropped.
#[derive(Debug)]
pub struct Held {
    going: Arc<Going>,
    name: String,
}

impl Drop for Held {
    fn drop(&mut self) {
        let mut going = self.going.0.lock().unwrap_or_else(PoisonError::into_inner);
        going.remove(&self.name);
    }
}
