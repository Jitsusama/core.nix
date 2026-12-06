//! A red that names no failed build, only a derivation nix couldn't
//! obtain, says nothing of its riders, so the train runs them once more
//! before any falls.
//!
//! On 6 December #8259 rode alone on candidate f3f0d656. Its gate ended
//! red after 1438 s: nix planned 152 derivations, said of one, the tree's
//! `formatting`, "don't know how to build these paths", built the other
//! 151, and ended "error: failed to obtain derivation of" that path. No
//! build failed. The train read it as an error no failed build explains,
//! which is its riders', and the rider fell; it merged later on a green
//! gate of its own. A derivation an evaluation named and the store didn't
//! hold is no check failing, since nothing of it was built to fail.
//!
//! Such a red leaves its riders aboard, and the next turn cuts them
//! again. Once only for the same riders in a ride: their second red is
//! judged as any red is, so a path that never comes costs one run more
//! and the train never runs it for ever. A red in which a build failed,
//! or nix or changed-checks said an error of another kind, is judged as
//! before, since a rider may have broken what failed.

use std::collections::BTreeSet;
use std::path::Path;

use super::gated::CHANGED_FAILED;

/// How nix opens the line naming a derivation it was asked to build and
/// couldn't get, the path following in quotes.
const UNOBTAINED: &str = "error: failed to obtain derivation of '";

/// The derivations the gate's `words` say nix couldn't obtain, where
/// that is all they say failed: none when no line names one, when nix
/// said a build failed or an error of another kind, or when
/// changed-checks or nix-offload gave up with a `✕` of their own. A
/// build's own words come under its name, so one printing nix's line
/// names nothing here.
pub(super) fn unobtained(words: &str) -> Vec<String> {
    let mut paths: Vec<String> = Vec::new();
    for line in words.lines() {
        let named = line
            .strip_prefix(UNOBTAINED)
            .and_then(|rest| rest.strip_suffix('\''));
        if let Some(path) = named {
            if !paths.iter().any(|known| known == path) {
                paths.push(path.to_owned());
            }
            continue;
        }
        let another_error = line.starts_with("error:") || line.contains("Cannot build '");
        if another_error || (line.starts_with('\u{2715}') && line != CHANGED_FAILED) {
            return Vec::new();
        }
    }
    paths
}

/// The riders a ride ran once more for a derivation nix couldn't obtain.
#[derive(Default)]
pub(super) struct Again {
    ran: BTreeSet<Vec<String>>,
}

impl Again {
    /// Whether the riders at `merged` haven't run once more yet in this
    /// ride, whatever order they were merged in; they have from now.
    pub(super) fn first(&mut self, merged: &[String]) -> bool {
        let mut riders = merged.to_vec();
        riders.sort();
        self.ran.insert(riders)
    }
}

/// What the train says as it keeps the riders of `candidate` aboard to
/// run once more, its gate's words in `log` naming no failed build but
/// the derivations `lacked`, each named whole so it can be looked for.
pub(super) fn said(candidate: &str, lacked: &[String], log: &Path) -> String {
    format!(
        "the candidate {candidate}'s red names no failed build: nix couldn't obtain {}, which \
         its evaluation named and the store didn't hold, so no rider falls for it and the \
         train runs its riders once more; its words are in {}",
        lacked.join(" and "),
        log.display()
    )
}

/// What the train says when riders it ran once more end red the same
/// way at `candidate`, before their red is judged as any other.
pub(super) fn said_again(candidate: &str, lacked: &[String]) -> String {
    format!(
        "the candidate {candidate}'s red again names no failed build, only {}, which nix \
         couldn't obtain; its riders ran once more for that already, so this red is judged \
         as any other",
        lacked.join(" and ")
    )
}

#[cfg(test)]
#[path = "unobtained_tests.rs"]
mod tests;
