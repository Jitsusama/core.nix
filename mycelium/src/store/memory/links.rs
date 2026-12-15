//! How each machine's links fared, as a memory store keeps it: when
//! each ended, and why the last was refused with when that was
//! kept, until a link is admitted.

use std::collections::BTreeMap;

/// What a memory store keeps of every machine's links.
#[derive(Default)]
pub(super) struct Links {
    /// When each machine's links ended, every one kept.
    ended: BTreeMap<String, Vec<i64>>,
    /// Why each machine's last link was refused and when that was
    /// kept, in whole seconds since the epoch, until one was
    /// admitted.
    refused: BTreeMap<String, (String, i64)>,
}

impl Links {
    /// Keeps that a link with `machine` ended at `at`.
    pub(super) fn ended(&mut self, machine: &str, at: i64) {
        self.ended.entry(machine.to_owned()).or_default().push(at);
    }

    /// How many links with `machine` ended at `since` or later.
    pub(super) fn endings(&self, machine: &str, since: i64) -> usize {
        self.ended
            .get(machine)
            .map_or(0, |ended| ended.iter().filter(|at| **at >= since).count())
    }

    /// Keeps why a link with `machine` was refused, as of now by
    /// the clock, over any kept before: the folders date theirs by
    /// the writing of a file, which is the same moment.
    pub(super) fn refuse(&mut self, machine: &str, why: &str) {
        let at = jiff::Timestamp::now().as_second();
        self.refused
            .insert(machine.to_owned(), (why.to_owned(), at));
    }

    /// Why a link with `machine` was last refused and when that was
    /// kept, if none was admitted since.
    pub(super) fn refused(&self, machine: &str) -> Option<(String, i64)> {
        self.refused.get(machine).cloned()
    }

    /// Dates the refusal kept of `machine`'s link as one kept at
    /// `at`, as a test of the folders dates the file that keeps one;
    /// nothing where none is kept.
    pub(super) fn date(&mut self, machine: &str, at: i64) {
        if let Some((_, kept)) = self.refused.get_mut(machine) {
            *kept = at;
        }
    }

    /// Forgets why a link with `machine` was refused.
    pub(super) fn admit(&mut self, machine: &str) {
        self.refused.remove(machine);
    }
}

impl super::Memory {
    /// Dates the refusal this keeps of `machine`'s link as one kept
    /// at `at`, whole seconds since the epoch: a case sets the time
    /// of one kept before it keeps another, where it could only wait
    /// for the clock.
    pub fn date_refusal(&self, machine: &str, at: i64) {
        self.held().links.date(machine, at);
    }
}
