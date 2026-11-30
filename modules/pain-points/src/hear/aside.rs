//! Sets a pain aside with why, by its entry, when no line of the misses
//! ledger holds it. A pain sent before the ledger began, on 24 November
//! 2026, has no line there for `pain-points test --none`, so nothing but a
//! landing naming its entry could close it, and the hour counted it lost
//! for good: on 30 November the hour counted 16 such, all status asks,
//! nudges and a wake-up from 16 and 17 November, which its keeper said
//! were no pains to land. The reason is kept in the listener's own
//! `aside.jsonl`, beside what it heard, and each run closes the pain as
//! one its owner said was none (hear.rs). A pain with a misses line is
//! set aside on that line, which cadence reads too, so it is refused here.

use super::heard::Heard;
use super::missed::{PAIN, held};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use terminal_kit::{Exit, Failure, Help};

/// The flags `aside` takes, each with a value.
pub const FLAGS: [&str; 5] = ["--pain", "--why", "--state", "--ledgers", "--at"];

/// The file in the listener's folder holding each pain set aside, a line
/// each: its key, why, and when it was said.
pub const FILE: &str = "aside.jsonl";

/// What `pain-points aside --help` says.
#[must_use]
pub fn help() -> Help {
    Help::new("aside", "sets aside a pain no misses line holds, with why")
        .example(
            "pain-points aside --pain caa41713 --why \"a status ask, answered then\"",
            "as a pain's keeper sets aside one sent before the misses ledger began",
        )
        .option(
            "--pain ENTRY",
            "the pain's entry, or its key, as heard.jsonl has it",
        )
        .option("--why WHY", "why it is no pain to land")
        .option("--state DIR", "the listener's folder, or its own")
        .option(
            "--ledgers DIR",
            "the misses ledger's folder, or the mission's",
        )
        .option("--at MILLIS", "when it was said, or now")
        .exit(
            Exit::Usage,
            "no pain or no why, or a pain its misses line sets aside",
        )
        .exit(Exit::NotFound, "no pains heard, or not one by that entry")
        .exit(
            Exit::TryAgain,
            "its file stayed locked, or changed as it was written",
        )
        .exit(
            Exit::Failed,
            "what it heard, the misses ledger or its file couldn't be read or written",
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
    let state = given
        .get("--state")
        .map_or_else(|| crate::state_home().join("pain-points"), PathBuf::from);
    let ledgers = given
        .get("--ledgers")
        .map_or_else(|| crate::state_home().join("mission"), PathBuf::from);
    // main.rs refuses an --at that isn't a number before this runs.
    let at = given
        .get("--at")
        .and_then(|at| at.parse::<i64>().ok())
        .unwrap_or_else(now_ms);
    let key = kept_key(&state.join("heard.jsonl"), pain)?;
    if let Some(at) = misses_line(&ledgers.join("misses.jsonl"), &key)? {
        return Err(wrongly(&format!(
            "{key} has a line in the misses ledger, so it is set aside there"
        ))
        .try_this(format!("pain-points test --miss {at} --none \"{why}\"")));
    }
    written(&state.join(FILE), &key, why, at)
}

/// Why each pain `text` sets aside was set aside, by its key.
pub fn said(text: &str) -> Vec<(String, String)> {
    text.lines()
        // A line torn by a hand's edit sets nothing aside, as its why
        // can't be read; the rest still do.
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter_map(|line| {
            let key = line.get(PAIN)?.as_str()?;
            let why = line.get("why")?.as_str()?.trim();
            (!why.is_empty()).then(|| (key.to_owned(), why.to_owned()))
        })
        .collect()
}

/// The key of the one pain kept in `heard_at` whose entry or key is
/// `pain`.
fn kept_key(heard_at: &Path, pain: &str) -> Result<String, Failure> {
    let text = fs::read_to_string(heard_at).map_err(|e| {
        let exit = if e.kind() == ErrorKind::NotFound {
            Exit::NotFound
        } else {
            Exit::Failed
        };
        Failure::new(exit, "what the listener heard couldn't be read")
            .because(format!("{}: {e}", heard_at.display()))
    })?;
    let keys: Vec<String> = text
        .lines()
        // A line that isn't a pain names none, as the listener reads it.
        .filter_map(|line| serde_json::from_str::<Heard>(line).ok())
        .filter(|h| h.key == pain || h.entry == pain)
        .map(|h| h.key)
        .collect();
    match &keys[..] {
        [key] => Ok(key.clone()),
        _ => Err(Failure::new(
            Exit::NotFound,
            format!("{} pains heard are {pain}, not one", keys.len()),
        )
        .try_this("its key, as heard.jsonl has it")),
    }
}

/// The time of the misses ledger's line of the pain `key`, if it has one.
fn misses_line(misses: &Path, key: &str) -> Result<Option<String>, Failure> {
    let text = match fs::read_to_string(misses) {
        Ok(text) => text,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Err(e) => {
            return Err(
                Failure::new(Exit::Failed, "the misses ledger couldn't be read")
                    .because(format!("{}: {e}", misses.display())),
            );
        }
    };
    Ok(text
        .lines()
        // A torn line holds no pain's key, as cadence reads it.
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .find(|line| line.get(PAIN).and_then(Value::as_str) == Some(key))
        .map(|line| line["at"].as_str().unwrap_or_default().to_owned()))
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
