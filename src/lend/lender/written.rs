//! What is lent, as it is written: the sealed lend file read, what a
//! lender was handed read as a lend, and why either doesn't parse, said
//! without a word of what was found there.

use std::path::Path;

use crate::lend::Hands;

use super::allowed::spoken;
use super::{Written, plain_file};

/// What the sealed `file` lends, beside the JSON it says it as.
pub(super) fn lend_of(
    file: &Path,
    declarers: &[u32],
) -> Result<(serde_json::Value, Written), String> {
    text_of(file, declarers).and_then(|text| Written::of_text(&text))
}

/// The sealed `file`'s text. Only a plain file is read, so a pipe put
/// in its place can't hold the node.
pub(super) fn text_of(file: &Path, declarers: &[u32]) -> Result<Vec<u8>, String> {
    crate::declared::sealed(file, declarers)
        .and_then(|()| plain_file::read(file).map_err(|error| error.to_string()))
}

/// What `hands` lends, its key in each budget, where it is a lend whose
/// budgets run no command of their own for a key, each reaching an
/// upstream within `runtime`, this login's runtime folder, and whose key
/// can stand in a request's head.
pub(super) fn handed_written(hands: &Hands, runtime: Option<&Path>) -> Result<Written, String> {
    let mut written = Written::of(&hands.lend).map_err(|why| {
        format!(
            "what was handed {}",
            why.strip_prefix("it ").unwrap_or(&why)
        )
    })?;
    if hands.key.0.is_empty() || !spoken(&hands.key.0) {
        return Err("the key handed can't stand in a request".to_owned());
    }
    for (name, budget) in &mut written.budgets {
        if budget.key.is_some() {
            return Err(format!("the budget {name} handed runs a key command"));
        }
        if !within_runtime(&budget.upstream, runtime) {
            return Err(format!(
                "the budget {name} handed reaches an upstream outside this login's runtime \
                 folder, where another account's process could read its key"
            ));
        }
        budget.handed = Some(hands.key.clone());
    }
    Ok(written)
}

/// Whether `upstream` lies within `runtime`: named within it by plain
/// names alone, or whole below it, but never by `.` or `..`, which could
/// reach past it, and never whole where there is no runtime folder.
fn within_runtime(upstream: &Path, runtime: Option<&Path>) -> bool {
    use std::path::Component;

    let below = if upstream.is_absolute() {
        let Some(rest) = runtime.and_then(|runtime| upstream.strip_prefix(runtime).ok()) else {
            return false;
        };
        rest
    } else {
        upstream
    };
    below.components().next().is_some()
        && below
            .components()
            .all(|component| matches!(component, Component::Normal(_)))
}

/// Why a lend file doesn't parse, as the log may keep it: what kind of
/// fault and where, never the words found there, which may be a key
/// pasted in the wrong place.
pub(super) fn unparsed(error: &serde_json::Error) -> String {
    unparsed_as(error, "a lend")
}

/// Why a file meant to hold `what` doesn't parse, as [`unparsed`] says it.
/// What is read of JSON parsed already has no place in any text, and is
/// said with none rather than at a line 0 that no file has.
pub(super) fn unparsed_as(error: &serde_json::Error, what: &str) -> String {
    let kind = match error.classify() {
        serde_json::error::Category::Io => "couldn't be read".to_owned(),
        serde_json::error::Category::Syntax => "isn't JSON".to_owned(),
        serde_json::error::Category::Data => format!("isn't {what}"),
        serde_json::error::Category::Eof => "ends early".to_owned(),
    };
    if error.line() == 0 {
        return format!("it {kind}");
    }
    format!(
        "it {kind} at line {}, column {}",
        error.line(),
        error.column()
    )
}
