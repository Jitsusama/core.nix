//! What each group was asked for at one of the reviver's asks, or over
//! a give-up, and the words a line says it in, with the line of the
//! groups never asked. `src/revive.rs` says what is counted and why.

use super::asks::Gave;
use super::mib;

/// What every line calls the jobs slice, whichever way it was asked:
/// as a group under the user's service, by its own count, or the plain
/// way. It is one cgroup, so a line has one name for it.
pub(super) const JOBS: &str = "the jobs slice";

/// `parts` as a line lists them: commas between, and `last` before
/// the last of them.
pub(super) fn joined(parts: &[String], last: &str) -> String {
    match parts {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., end] => format!("{} {last} {end}", rest.join(", ")),
    }
}

/// The line that says the groups named `never` are never asked for
/// their idle cache, where any is.
pub(super) fn unasked(never: &[String]) -> Option<String> {
    (!never.is_empty()).then(|| {
        format!(
            "No idle cache is asked of {} when kswapd gives up: the sorter is told never to \
             ask them, and their share is left to the kernel's own reclaim.",
            joined(never, "or")
        )
    })
}

/// What each group was asked for, in bytes.
#[derive(Clone, Default)]
pub(super) struct Asked {
    /// Each group under the user's service that gave idle cache
    /// alone, by the name a line has for it, with what it gave, in
    /// the order first asked.
    pub(super) groups: Vec<(String, u64)>,
    /// The jobs slice: what its idle cache gave by its own count, and
    /// what it was asked the plain way.
    pub(super) jobs: u64,
}

impl Asked {
    /// What `gave` says each group was asked for at one ask.
    pub(super) fn at(gave: &Gave) -> Asked {
        let gave_all = gave.groups.iter().filter(|of| of.gave);
        Asked {
            groups: gave_all.map(|of| (of.name.clone(), of.bytes)).collect(),
            jobs: gave
                .of_cache
                .saturating_sub(gave.of_groups)
                .saturating_add(gave.plainly),
        }
    }

    /// Counts what `more` says each group was asked for besides.
    pub(super) fn add(&mut self, more: &Asked) {
        for (name, bytes) in &more.groups {
            match self.groups.iter_mut().find(|(group, _)| group == name) {
                Some((_, sum)) => *sum = sum.saturating_add(*bytes),
                None => self.groups.push((name.clone(), *bytes)),
            }
        }
        self.jobs = self.jobs.saturating_add(more.jobs);
    }

    /// What the groups under the user's service gave, all told.
    pub(super) fn of_groups(&self) -> u64 {
        self.groups.iter().map(|(_, bytes)| bytes).sum()
    }

    /// Who was asked for how much, for a line, with `was` after the
    /// first group's name where the line wants it: each group under
    /// the user's service that gave, then the jobs slice, which is
    /// named once, for all it was asked, where it gave as a group too.
    pub(super) fn said(&self, was: &str) -> String {
        let mut each: Vec<(&str, u64)> = self
            .groups
            .iter()
            .map(|(name, bytes)| (name.as_str(), *bytes))
            .collect();
        match each.iter().position(|(name, _)| *name == JOBS) {
            Some(at) => each[at].1 = each[at].1.saturating_add(self.jobs),
            None if self.jobs > 0 || each.is_empty() => each.push((JOBS, self.jobs)),
            None => {}
        }
        let each: Vec<String> = each
            .iter()
            .enumerate()
            .map(|(at, (name, bytes))| match at {
                0 => format!("{name}{was} asked for {} MiB", mib(*bytes)),
                _ => format!("{name} for {} MiB", mib(*bytes)),
            })
            .collect();
        joined(&each, "and")
    }
}
