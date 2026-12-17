//! Why `pi-carry` failed, as a carry says it: what it said of that
//! itself, else its errors, else how it ended.

use std::os::unix::process::ExitStatusExt;
use std::process::ExitStatus;

use serde_json::Value;

use super::{ERRORS_SAID, LAST_SAID, WHY_SAID, escaped_and_cut, escaped_and_cut_between};

/// Why `pi-carry` failed: what its `{"kind": "failed", "why"}` lines said
/// on its output, since it says everything there, else what it wrote to
/// its errors, else how it `ended` and the last line it printed, so a
/// failure is never said with no why. Whichever it quotes goes through
/// [`escaped_and_cut`], since the node's log is where it goes.
pub(super) fn failed_why(output: &[u8], errors: &[u8], ended: ExitStatus) -> String {
    let output = String::from_utf8_lossy(output);
    let said: Vec<String> = output
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter(|line| line["kind"] == "failed")
        .filter_map(|line| line["why"].as_str().map(str::to_owned))
        .collect();
    if !said.is_empty() {
        // Joined as they came and escaped whole, which escapes each line
        // alike, since "; " holds nothing to escape.
        return escaped_and_cut(&said.join("; "), WHY_SAID);
    }
    let errors = String::from_utf8_lossy(errors);
    let errors = errors.trim();
    if !errors.is_empty() {
        return escaped_and_cut_between(errors, ERRORS_SAID);
    }
    let how = how_ended(ended);
    match output.lines().map(str::trim).rfind(|line| !line.is_empty()) {
        Some(last) => format!(
            "{how}, saying nothing of why; its last line was {}",
            escaped_and_cut(last, LAST_SAID)
        ),
        None => format!("{how}, saying nothing"),
    }
}

/// How `pi-carry` `ended`, where it failed: the code it exited with,
/// or the signal that ended it.
pub(super) fn how_ended(ended: ExitStatus) -> String {
    match (ended.code(), ended.signal()) {
        (Some(code), _) => format!("it exited {code}"),
        (None, Some(signal)) => format!("it was ended by signal {signal}"),
        (None, None) => "it ended".to_owned(),
    }
}
