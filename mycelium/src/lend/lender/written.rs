//! What is lent, as it is written: the sealed lend file read, what a
//! lender was handed read as a lend, and why either doesn't parse, said
//! without a word of what was found there.

use std::collections::BTreeMap;
use std::path::Path;

use crate::lend::Hands;
use crate::plain_file;

use super::allowed::spoken;
use super::named::Vm;
use super::refusal::{Refusal, refused, refused_elsewhere};
use super::{Budget, Lender, Source};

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

/// What may be lent, as its file says it, each of its lends held to a
/// prefix or a name ([`Written::of`]).
#[derive(Debug)]
pub(super) struct Written {
    /// The machines lent to.
    pub(super) vms: Vec<Vm>,
    /// The budgets they may be lent through, by name.
    pub(super) budgets: BTreeMap<String, Budget>,
}

impl Lender {
    /// What may be lent, as the file says now. Why it isn't taken goes to
    /// this machine's log alone, since the asker is another machine's
    /// agent, and says where it doesn't parse but never what it found.
    pub(super) fn written(&self) -> Result<Written, Refusal> {
        let Source::File(file, _) = &self.source else {
            let Some(hands) = self.held() else {
                return Err(refused_elsewhere(
                    503,
                    "this machine holds no lend handed it now",
                ));
            };
            // Checked as it was handed, so this fails only as no lend.
            return handed_written(&hands, self.runtime.as_deref())
                .map_err(|why| refused(503, why));
        };
        self.read().map_err(|why| {
            said!(
                "mycelium: this machine's lend, {}, isn't taken: {why}",
                file.display()
            );
            refused(
                503,
                "this machine's lend isn't taken; its node's log says why".to_owned(),
            )
        })
    }

    /// What may be lent, as the file says now, or why it isn't taken: where
    /// it doesn't parse, only what kind of fault and where, never what it
    /// found, so it may be said beyond the log. Only a plain file is
    /// read, so a pipe put in its place can't hold the node's health. A
    /// lender handed its lend reads no file, and says so.
    pub(super) fn read(&self) -> Result<Written, String> {
        let Source::File(file, declarers) = &self.source else {
            return Err("this machine lends what it is handed, and reads no file".to_owned());
        };
        lend_of(file, declarers).map(|(_, written)| written)
    }
}
