//! Sets a pain aside with why, by its entry, when the misses ledger will
//! never hold a line of it. A pain sent before the ledger began, on 24
//! November 2026, has no line there for `pain-points test --none`, so
//! nothing but a landing naming its entry could close it, and the hour
//! counted it lost for good: on 30 November the hour counted 16 such, all
//! status asks, nudges and a wake-up from 16 and 17 November, which its
//! keeper said were no pains to land. The reason is kept in the
//! listener's own `aside.jsonl`, beside what it heard, and each run closes
//! the pain as one its owner said was none (hear.rs). A pain the ledger
//! holds a line of, or will, is set aside on that line, which cadence
//! reads too, so it is refused here: one sent since the ledger began, or
//! not yet sent, as `missed::owner` reads who is owed a line. That is read
//! from the pain itself, not the ledger, so no ledger read can let one
//! through (#7704's round, A and B).

use super::heard::Heard;
use super::missed::{FROM_MS, PAIN, held};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use terminal_kit::{Exit, Failure, Help};

/// The flags `aside` takes, each with a value.
pub const FLAGS: [&str; 4] = ["--pain", "--why", "--state", "--at"];

/// The file in the listener's folder holding each pain set aside, a line
/// each: its key, why, and when it was said.
pub const FILE: &str = "aside.jsonl";

/// What `pain-points aside --help` says.
#[must_use]
pub fn help() -> Help {
    Help::new(
        "aside",
        "sets aside a pain sent before the misses ledger began, with why",
    )
    .example(
        "pain-points aside --pain caa41713 --why \"a status ask, answered then\"",
        "as a pain's keeper sets aside one no misses line will hold",
    )
    .option(
        "--pain ENTRY",
        "the pain's entry, or its key, as heard.jsonl has it",
    )
    .option("--why WHY", "why it is no pain to land, on one line")
    .option("--state DIR", "the listener's folder, or its own")
    .option("--at MILLIS", "when it was said, or now")
    .exit(
        Exit::Usage,
        "no pain, no why or one of several lines, or a pain a misses line holds or will",
    )
    .exit(Exit::NotFound, "no pains heard, or not one by that entry")
    .exit(
        Exit::TryAgain,
        "its file stayed locked, or changed as it was written",
    )
    .exit(
        Exit::Failed,
        "what it heard or its file couldn't be read or written",
    )
}

/// Sets aside the pain `--pain` names with `--why`, and says so: the
/// line it held is reworded, so the newest why is the one kept.
///
/// # Errors
///
/// As `help` says of each exit.
pub fn set(given: &BTreeMap<&str, String>) -> Result<String, Failure> {
    let wrongly = |what: &str| Failure::new(Exit::Usage, what).try_this("pain-points aside --help");
    let pain = given
        .get("--pain")
        .map(|pain| pain.trim().trim_start_matches('#'))
        .filter(|pain| !pain.is_empty())
        .ok_or_else(|| wrongly("--pain names the pain, by its entry"))?;
    let why = given
        .get("--why")
        .map(|why| why.trim())
        .filter(|why| !why.is_empty())
        .ok_or_else(|| wrongly("--why says why it is no pain to land"))?;
    if why.contains(['\n', '\r']) {
        return Err(wrongly("--why is said on one line, as the hour shows it"));
    }
    let state = given
        .get("--state")
        .map_or_else(|| crate::state_home().join("pain-points"), PathBuf::from);
    // main.rs refuses an --at that isn't a number before this runs.
    let at = given
        .get("--at")
        .and_then(|at| at.parse::<i64>().ok())
        .unwrap_or_else(now_ms);
    let heard = kept(&state.join("heard.jsonl"), pain)?;
    if !unledgered(&heard) {
        return Err(Failure::new(
            Exit::Usage,
            format!(
                "{} was sent since the misses ledger began, or isn't sent yet, so its line \
                 there sets it aside",
                heard.key
            ),
        )
        .try_this("pain-points test --miss AT --none WHY, AT as its misses line has it"));
    }
    written(&state.join(FILE), &heard.key, why, at)
}

/// Whether the misses ledger will never hold a line of `pain`: sent,
/// before the ledger began, as `missed::owner` writes a line only of one
/// sent since, or carried unsent since.
pub(super) fn unledgered(pain: &Heard) -> bool {
    pain.to.is_some() && pain.routed_at.is_none_or(|at| at < FROM_MS)
}

/// How many lines of `text` won't read as a pain set aside, torn by a
/// hand's edit or a writer stopped, so its pain's aside can't be read.
pub fn torn(text: &str) -> usize {
    text.lines()
        .filter(|line| !line.trim().is_empty())
        .filter(|line| serde_json::from_str::<Value>(line).is_err())
        .count()
}

/// Why each pain `text` sets aside was set aside, by its key.
pub fn said(text: &str) -> Vec<(String, String)> {
    text.lines()
        // A line torn by a hand's edit sets nothing aside, as its why
        // can't be read; the rest still do, and `torn` counts it.
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter_map(|line| {
            let key = line.get(PAIN)?.as_str()?;
            let why = line.get("why")?.as_str()?.trim();
            (!why.is_empty()).then(|| (key.to_owned(), why.to_owned()))
        })
        .collect()
}

/// The one pain kept in `heard_at` whose entry or key is `pain`.
fn kept(heard_at: &Path, pain: &str) -> Result<Heard, Failure> {
    let text = fs::read_to_string(heard_at).map_err(|e| {
        let exit = if e.kind() == ErrorKind::NotFound {
            Exit::NotFound
        } else {
            Exit::Failed
        };
        Failure::new(exit, "what the listener heard couldn't be read")
            .because(format!("{}: {e}", heard_at.display()))
    })?;
    let mut found: Vec<Heard> = text
        .lines()
        // A line that isn't a pain names none, as the listener reads it.
        .filter_map(|line| serde_json::from_str::<Heard>(line).ok())
        .filter(|h| h.key == pain || h.entry == pain)
        .collect();
    if found.len() == 1 {
        return Ok(found.remove(0));
    }
    Err(Failure::new(
        Exit::NotFound,
        format!("{} pains heard are {pain}, not one", found.len()),
    )
    .try_this("its key, as heard.jsonl has it"))
}

/// Writes `key` set aside with `why` into `file`, under its lock, in
/// place of the line it held before, and says so.
fn written(file: &Path, key: &str, why: &str, at: i64) -> Result<String, Failure> {
    let (_lock, name) = held(file).map_err(|why| {
        Failure::new(Exit::TryAgain, "the pains set aside couldn't be held").because(why)
    })?;
    let failed = |why: String| Failure::new(Exit::Failed, "the pains set aside").because(why);
    let read = || match fs::read_to_string(file) {
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(String::new()),
        read => read.map_err(|e| failed(format!("{name}: {e}"))),
    };
    let before = read()?;
    if said(&before)
        .iter()
        .any(|(was, said)| was == key && said == why)
    {
        return Ok(format!("pain-points: {key} is already set aside, as {why}"));
    }
    let mut lines: Vec<String> = before
        .lines()
        // A torn line is kept as it stands, as no key of it is read.
        .filter(|line| {
            !serde_json::from_str::<Value>(line)
                .is_ok_and(|line| line.get(PAIN).and_then(Value::as_str) == Some(key))
        })
        .map(str::to_owned)
        .collect();
    lines.push(json!({PAIN: key, "why": why, "at_ms": at}).to_string());
    lines.push(String::new());
    if read()? != before {
        let what = format!("{name} changed as its pain was set aside");
        return Err(Failure::new(Exit::TryAgain, what).try_this("pain-points aside again"));
    }
    crate::write_whole(file, &lines.join("\n")).map_err(failed)?;
    Ok(format!(
        "pain-points: {key} set aside, as {why}; the listener's next run closes it"
    ))
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| {
            i64::try_from(since.as_millis()).unwrap_or(i64::MAX)
        })
}
