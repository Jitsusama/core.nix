//! The claims a run of the node before this one laid, as the node
//! started again finds them.
//!
//! A claim is lifted by the node that laid it, and what that node
//! knew of it, the session and what it would have been told, was in
//! its memory. A node started again reads only the mark: the carry
//! it names, the word its run was laid under and a claimer that runs
//! no more. No clock lifts a mark, so but for this the hold would
//! start nothing for good. A look takes each such mark by where its
//! carry stands: a pack that runs is asked to end and looked at
//! again; a session that left no done file was never sent, so the
//! claim is lifted and the carry kept as failed at its `tell` step,
//! told as any carry a stopped run left; one that left its done
//! file stays claimed for the look that keeps its carry as failed
//! ([`Shared::end_unended`]), which lifts the claim once the failed
//! word is said beside that file.

use std::fs;
use std::path::Path;

use super::super::super::Shared;
use super::super::unended::UNPACKED;
use crate::carry::{kept, settle, through};
use crate::hold::holder::claimed::{self, Claim};
use crate::run::laid;
use crate::store::Store;

/// Asks the end of each run kept in `journal` that runs on `machine`
/// laid under `word`, answering whether any does: a node started
/// again knows the word a pack was laid under, by its claim, and
/// never read its name.
fn ends_under(journal: &Path, machine: &str, word: &str) -> bool {
    let Ok(entries) = fs::read_dir(journal) else {
        return false;
    };
    let mut runs = false;
    for entry in entries.filter_map(Result::ok) {
        let name = entry.file_name();
        let Some(letters) = name.to_str().and_then(|name| name.strip_suffix(".json")) else {
            continue;
        };
        let record = laid::record(journal, letters);
        let under = record.is_some_and(|one| one.word.as_deref() == Some(word));
        let stands = laid::stands(journal, machine, letters);
        if under && stands.is_some_and(|run| run.state == "runs") {
            laid::end(journal, letters);
            runs = true;
        }
    }
    runs
}

impl<S: Store> Shared<S> {
    /// Takes each claim here whose claimer runs no more, as a look
    /// at `now` finds it (the module's opening). A mark that names
    /// no carry this node keeps from here, or can't be read, is
    /// nobody's, and is lifted, the log saying so. Where the record
    /// of carries can't be read nothing is done, and the look after
    /// reads it again.
    pub(in crate::node) fn claims_left(&self, now: jiff::Timestamp) {
        let left: Vec<(String, Option<Claim>)> = crate::hold::held(&self.held)
            .into_iter()
            .filter(|one| claimed::stands(&self.held, &one.id))
            .map(|one| {
                let claim = claimed::laid(&self.held, &one.id);
                (one.id, claim)
            })
            .filter(|(_, claim)| !claim.as_ref().is_some_and(Claim::lives))
            .collect();
        if left.is_empty() {
            return;
        }
        let since = now.checked_sub(settle::LOOKED_FOR).unwrap_or(now);
        let Ok(carries) = kept::read(&self.carries, since) else {
            return;
        };
        for (hold, claim) in left {
            let its = |carry: &&kept::Kept| {
                let named = claim.as_ref().is_some_and(|claim| claim.carry == carry.id);
                named && carry.said("from") == self.machine
            };
            if let (Some(claim), Some(carry)) = (claim.as_ref(), carries.iter().find(its)) {
                self.claim_left(&hold, claim, carry, now);
            } else {
                said!(
                    "the claim on {hold}, held here, names no carry this node keeps and \
                     no process that runs, so it is lifted"
                );
                self.claim_lifted(&hold);
            }
        }
    }

    /// Takes the claim `claim` on `hold`, which a run of this node
    /// that stopped laid for `carry`. One whose carry has an end
    /// kept is left to what that end does of it.
    fn claim_left(&self, hold: &str, claim: &Claim, carry: &kept::Kept, now: jiff::Timestamp) {
        if kept::failed_at(carry).is_some() || carry.line.get("settle").is_some() {
            return;
        }
        let journal = laid::kept_in(&self.runs.journal);
        if ends_under(&journal, &self.machine, &claim.run) {
            return;
        }
        let Some(scratch) = self.scratch.as_ref() else {
            return;
        };
        let handover = through::handover(scratch, carry.said("quest"), &self.machine);
        if through::left(&handover, carry.said("session"), carry.at) {
            return;
        }
        self.claim_lifted(hold);
        self.keep_unended(carry, UNPACKED, now);
    }
}
