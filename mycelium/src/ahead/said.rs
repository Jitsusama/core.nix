//! What `pi-carry ahead` said, read: the one line it answers a pass
//! asked on the machine its session runs on, and the one it answers
//! a pass kept as landed.
//!
//! The harness says everything on its output, a line of JSON, and
//! ends 0 where it answered the ask, 1 where a pass was due and none
//! was packed, and 64 where it was asked wrongly, as a harness from
//! before a pass ahead reads the ask. Its last line that is JSON and
//! names a `kind` is its answer; what it says beside is no answer.

use serde_json::Value;

/// What the harness answered a pass asked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Packed {
    /// It packed a pass: its number, how many parts the node is to
    /// send, and whether it names the session's trees alone,
    /// holding nothing of the scratch, which its line says as `bare`.
    Pass {
        /// The pass's number, from one.
        pass: u64,
        /// How many parts it lies in.
        parts: u64,
        /// Whether it holds nothing of the scratch.
        no_scratch: bool,
    },
    /// Nothing changed since a pass that stands whole at the
    /// landing: its number, and whether its file names the session's
    /// trees anew, so the landing reads it again.
    Stands {
        /// The number of the pass that stands.
        pass: u64,
        /// Whether its file was written anew.
        renamed: bool,
    },
    /// No pass is due, and why, in the harness's words.
    Not(String),
}

/// Why no pass was packed though one was due.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unpacked {
    /// Why, in the harness's words, or how it ended where it said
    /// none.
    pub why: String,
    /// Whether only a pass that holds the scratch whole can be
    /// packed next.
    pub whole_next: bool,
}

impl Unpacked {
    /// One that says nothing of a whole pass.
    #[must_use]
    pub const fn of(why: String) -> Self {
        Self {
            why,
            whole_next: false,
        }
    }
}

/// The most of a line that is no answer these words quote.
const QUOTED: usize = 120;

/// The last line of `output` that is JSON and names a `kind`.
fn answer(output: &[u8]) -> Option<Value> {
    String::from_utf8_lossy(output)
        .lines()
        .rev()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .find(|line| line.get("kind").is_some_and(Value::is_string))
}

/// A pass's number as a line says it under `key`: a whole number
/// from one up.
fn numbered(line: &Value, key: &str) -> Option<u64> {
    line.get(key)?.as_u64().filter(|pass| *pass >= 1)
}

/// How the harness ended, where its line says nothing of why: the
/// code it exited with, none where a signal ended it.
fn ended(code: Option<i32>) -> String {
    code.map_or_else(
        || "a signal ended it".to_owned(),
        |code| format!("it exited {code}"),
    )
}

/// What the harness said of why it failed, on a line of the kind
/// `failed`.
fn failed_why(line: &Value) -> Option<&str> {
    (line["kind"] == "failed")
        .then(|| line["why"].as_str())
        .flatten()
}

/// What `pi-carry ahead` answered a pass asked, from the `code` it
/// exited with, none where a signal ended it, and its `output`.
///
/// # Errors
///
/// Where no pass was packed though one was due: why, in the
/// harness's words, and whether it said only a whole pass can be
/// packed next; and where it answered nothing that reads as an
/// answer, how it ended.
pub fn packed(code: Option<i32>, output: &[u8]) -> Result<Packed, Unpacked> {
    let line = answer(output);
    if code != Some(0) {
        let said = line.as_ref().and_then(failed_why);
        let whole_next = line
            .as_ref()
            .is_some_and(|line| line["wholeNext"] == Value::Bool(true));
        let why = match (said, code) {
            (Some(said), _) => said.to_owned(),
            (None, Some(64)) => {
                "its harness takes no ask of a pass ahead: it exited 64, as one from before \
                 a pass does"
                    .to_owned()
            }
            (None, _) => format!("{}, saying nothing of why", ended(code)),
        };
        return Err(Unpacked {
            why,
            whole_next: whole_next && said.is_some(),
        });
    }
    let Some(line) = line.filter(|line| line["kind"] == "ahead") else {
        return Err(Unpacked::of(
            "it ended well and answered no line of a pass".to_owned(),
        ));
    };
    if let Some(why) = line.get("not").and_then(Value::as_str) {
        return Ok(Packed::Not(why.to_owned()));
    }
    if let Some(pass) = numbered(&line, "stands") {
        let renamed = line["renamed"] == Value::Bool(true);
        return Ok(Packed::Stands { pass, renamed });
    }
    let parts = line.get("parts").and_then(Value::as_u64);
    match (numbered(&line, "pass"), parts) {
        (Some(pass), Some(parts)) => Ok(Packed::Pass {
            pass,
            parts,
            no_scratch: line["bare"] == Value::Bool(true),
        }),
        _ => Err(Unpacked::of(format!(
            "its line names no pass, none that stands and no why: {}",
            crate::bulk::refusals::short(&line.to_string(), QUOTED)
        ))),
    }
}

/// Whether `pi-carry ahead --landed` kept pass `pass` as landed,
/// from the `code` it exited with and its `output`.
///
/// # Errors
///
/// Why it kept none, in the harness's words, or how it ended where
/// it said none.
pub fn kept(code: Option<i32>, output: &[u8], pass: u64) -> Result<(), String> {
    let line = answer(output);
    if code == Some(0) {
        let landed = line.as_ref().and_then(|line| numbered(line, "landed"));
        return if landed == Some(pass) {
            Ok(())
        } else {
            Err("it ended well and named no such pass as landed".to_owned())
        };
    }
    let said = line.as_ref().and_then(failed_why);
    Err(said.map_or_else(
        || format!("{}, saying nothing of why", ended(code)),
        str::to_owned,
    ))
}
