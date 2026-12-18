//! `green.json` as it is read and written.
//!
//! The read is strict: a part that reads as anything but what `write`
//! writes is an error, so no misread part is taken for a head that
//! waits on nothing.

use std::fs;
use std::io::ErrorKind;

use serde_json::{Value, json};

use super::{ASIDE, Broke, Broken, Kept, UNHEARD, Wait, path, writing};
use crate::state::{State, now};

/// Each test kept as failed twice or as one nothing was heard of,
/// with the head it is kept at and whether it failed there. The
/// first round of a state no round was handed these in is handed
/// them (`watch/handed.rs`), the one read of what is kept here that
/// a round acts on. One that stalled twice or no longer evaluates
/// isn't among them: no round runs it before what it is built from
/// moves.
pub fn left_red(state: &State) -> Vec<(String, String, bool)> {
    let one = writing();
    let red = |broken: &Broken| {
        let failed = broken.how == Broke::Failed.word();
        let unsure = [UNHEARD, ASIDE].contains(&broken.how.as_str());
        (failed || unsure).then(|| (broken.test.clone(), broken.head.clone(), failed))
    };
    let of = |kept: &Kept| -> Vec<_> { kept.broken.iter().filter_map(&red).collect() };
    match one.get(&state.root) {
        Some((kept, _)) => of(kept),
        // No file is nothing kept. One that doesn't read is said by
        // the change that begins it again (`change`), and hands a
        // round nothing: what it held as broken is forgotten with it.
        None => Kept::read(state)
            .ok()
            .flatten()
            .map_or_else(Vec::new, |kept| of(&kept)),
    }
}

/// The words `kept` holds under `key`, where it holds a list of words
/// and nothing else there.
fn words(kept: &Value, key: &str) -> Result<Vec<String>, String> {
    let unread = || format!("`{key}` is no list of words");
    let listed = kept[key].as_array().ok_or_else(unread)?;
    let word = |word: &Value| word.as_str().map(str::to_owned).ok_or_else(unread);
    listed.iter().map(word).collect()
}

fn word(kept: &Value, key: &str) -> Result<String, String> {
    let held = kept[key].as_str().map(str::to_owned);
    held.ok_or_else(|| format!("`{key}` is no word"))
}

fn each<T>(
    kept: &Value,
    key: &str,
    read: impl Fn(&Value) -> Result<T, String>,
) -> Result<Vec<T>, String> {
    let listed = kept[key].as_array();
    let listed = listed.ok_or_else(|| format!("`{key}` is no list"))?;
    listed.iter().map(read).collect()
}

impl Kept {
    /// What the file holds: none where there is no file, and an error
    /// where a part of it reads as anything but what `write` writes.
    pub(super) fn read(state: &State) -> Result<Option<Self>, String> {
        let text = match fs::read_to_string(path(state)) {
            Ok(text) => text,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error.to_string()),
        };
        let kept: Value = serde_json::from_str(&text).map_err(|error| error.to_string())?;
        let green = match &kept["green"] {
            Value::Null => None,
            Value::String(head) => Some(head.clone()),
            _ => return Err("`green` is no commit".to_owned()),
        };
        let waits = each(&kept, "waits", |wait| {
            let flag = |key: &str| {
                wait[key]
                    .as_bool()
                    .ok_or(format!("`{key}` is no yes or no"))
            };
            Ok(Wait {
                head: word(wait, "head")?,
                behind: words(wait, "behind")?,
                left: words(wait, "left")?,
                kept_out: words(wait, "kept_out")?,
                own: words(wait, "own")?,
                round: flag("round")?,
                chain: flag("chain")?,
                dead: flag("dead")?,
            })
        })?;
        let broken = each(&kept, "broken", |broken| {
            Ok(Broken {
                test: word(broken, "test")?,
                head: word(broken, "head")?,
                how: word(broken, "how")?,
            })
        })?;
        Ok(Some(Self {
            green,
            waits,
            broken,
        }))
    }

    pub(super) fn write(&self, state: &State) -> Result<(), String> {
        let waits: Vec<Value> = self
            .waits
            .iter()
            .map(|wait| {
                json!({
                    "head": wait.head,
                    "behind": wait.behind,
                    "left": wait.left,
                    "kept_out": wait.kept_out,
                    "own": wait.own,
                    "round": wait.round,
                    "chain": wait.chain,
                    "dead": wait.dead,
                })
            })
            .collect();
        let broken: Vec<Value> = self
            .broken
            .iter()
            .map(|broken| json!({ "test": broken.test, "head": broken.head, "how": broken.how }))
            .collect();
        let kept = json!({
            "green": self.green,
            "waits": waits,
            "broken": broken,
            "at": now(),
        });
        let text = serde_json::to_string_pretty(&kept).map_err(|error| error.to_string())?;
        crate::whole::write(&path(state), &(text + "\n"))
    }
}
