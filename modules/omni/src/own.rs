//! What the command a leaf runs says of itself, so the leaf's help can
//! draw that command's own options and not only its name (Joel,
//! 2026-12-01: "useful help is vital"). Every command of ours on the
//! terminal kit answers `--help --format json` with a help/1 record
//! (docs/commands.md, Help), which reads no state and starts nothing, so
//! omni asks the command for it as the help is drawn.
//!
//! A command that isn't on this machine, answers no help/1, or doesn't
//! answer inside the second is passed over: the leaf's help is then what
//! it was before any command was asked, saying which command it runs and
//! how to ask that command's own help.

use std::io::Read as _;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use serde_json::Value;

/// How long a command has to answer its help: the second a leaf has to
/// answer in (docs/commands.md, Quick), which a help that reads no state
/// keeps many times over, so only a command that hangs is cut off.
const WITHIN: Duration = Duration::from_secs(1);

/// The long names of the flags every command takes, which omni's own
/// help lists once, at its root, and a leaf's help so leaves out.
const SHARED: [&str; 6] = [
    "--json",
    "--format",
    "--color",
    "--verbose",
    "--help",
    "--version",
];

/// A name in a command's help and the words beside it.
pub type Entry = (String, String);

/// What a command's help/1 record holds that a leaf's help draws.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Own {
    /// The route's words, the command asked: a leaf running just these
    /// draws this.
    pub runs: Vec<String>,
    /// Whether the route is the command and no more, as `eero devices`
    /// is and `launcher show now for-you` isn't: only then are the
    /// command's arguments, examples and commands still the leaf's to
    /// take, since a route's further words have filled some in already.
    pub whole: bool,
    /// The command's name, as its help spells it.
    pub name: String,
    /// The flags of its own, the ones every command takes left out.
    pub options: Vec<Entry>,
    /// The words it takes, in order.
    pub arguments: Vec<Entry>,
    /// The lines its help gives to copy.
    pub examples: Vec<Entry>,
    /// The commands under it.
    pub commands: Vec<Entry>,
}

/// What the command `runs` names says of itself, asked now: None where
/// it can't be started, hangs, fails or answers something other than a
/// help/1 record.
pub fn asked(runs: &[String]) -> Option<Own> {
    asked_within(runs, WITHIN)
}

fn asked_within(runs: &[String], within: Duration) -> Option<Own> {
    let (program, words) = runs.split_first()?;
    let mut child = Command::new(program)
        .args(words)
        .args(["--help", "--format", "json"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let mut answer = child.stdout.take()?;
    let (says, hears) = mpsc::channel();
    // Read on a thread of its own, so a command that never ends its
    // answer holds the help up no longer than `within`.
    thread::spawn(move || {
        let mut record = String::new();
        let read = answer.read_to_string(&mut record).map(|_| record);
        // The help may have given up waiting, which is no one's loss.
        let _gone = says.send(read);
    });
    let record = hears.recv_timeout(within);
    if record.is_err() {
        // Already ended is the only way this fails, which is as good.
        let _ended = child.kill();
    }
    let ended = child.wait().ok()?;
    let record = record.ok()?.ok()?;
    ended.success().then(|| read(runs, &record)).flatten()
}

/// What a help/1 `record` holds of the command `runs` names; None where
/// the record isn't one.
pub fn read(runs: &[String], record: &str) -> Option<Own> {
    let record: Value = serde_json::from_str(record).ok()?;
    if record["schema"] != "help/1" {
        return None;
    }
    let name = record["name"].as_str()?.to_owned();
    let whole = name == runs.join(" ");
    let entries = |key: &str| -> Vec<Entry> {
        record[key]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|entry| {
                Some((
                    entry["name"].as_str()?.to_owned(),
                    entry["words"].as_str()?.to_owned(),
                ))
            })
            .collect()
    };
    let taken = |key: &str| if whole { entries(key) } else { Vec::new() };
    Some(Own {
        runs: runs.to_vec(),
        whole,
        options: entries("options")
            .into_iter()
            .filter(|(name, _)| !is_shared(name))
            .collect(),
        arguments: taken("arguments"),
        examples: taken("examples"),
        commands: taken("commands"),
        name,
    })
}

/// Whether an option, named as help draws it, `-v, --verbose` or
/// `--format FORMAT`, is one every command takes.
fn is_shared(name: &str) -> bool {
    name.split([',', ' ']).any(|word| SHARED.contains(&word))
}

#[cfg(test)]
mod tests;
