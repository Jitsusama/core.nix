//! What the reviver says once of the groups under the user's service,
//! each in a line of its own, for as long as the sorter runs: a group
//! that can't be read or asked, and why no group is asked. Each ask's
//! own line says the rest. A line said of the folder that is the
//! jobs slice says it is not asked as a group, since by its own
//! count it is asked all the same. `src/revive.rs` says why each is
//! so, and `src/revive/each.rs` finds them.

use super::floors::{DEEPEST, WIDEST};
use std::collections::BTreeSet;
use std::io;

/// How a line begins that says where an ask's walk stopped: with
/// what the walk is held to, the groups it weighs.
fn weighs() -> String {
    format!(
        "The look at the groups under the user's service weighs no more than {WIDEST} at \
         one ask"
    )
}

/// What has been said once already, each by what it is of.
pub(super) struct Once {
    told: BTreeSet<String>,
    /// The name of the group that is the jobs slice. A line that
    /// says a group is not asked says so of that one as a group
    /// alone: by its own count it is asked at that very ask and
    /// each after, and a line that said none of its idle cache is
    /// asked for would be followed by one that says it gave some.
    jobs: String,
}

impl Once {
    /// Nothing said yet, of groups of which the one named `jobs` is
    /// the jobs slice.
    pub(super) fn new(jobs: &str) -> Once {
        Once {
            told: BTreeSet::new(),
            jobs: jobs.to_owned(),
        }
    }

    /// What a line says is not asked of the group named `name`:
    /// `other`, or, of the jobs slice, that it is not asked as a
    /// group, with `at` before that and `till` after it for when,
    /// and is by its own count.
    fn spared(&self, name: &str, (at, till): (&str, &str), other: &str) -> String {
        if self.jobs == name {
            format!(
                "{at}it is not asked as a group above its floors{till}, and is asked by its \
                 own count all the same"
            )
        } else {
            other.to_owned()
        }
    }

    /// Adds `line` to `said` unless a line of this `kind` was said of
    /// `name` before, while this sorter ran. A line of what may
    /// clear and come back says it is said once: the journal gets no
    /// second line when it does, and none when it ends.
    fn once(&mut self, kind: &str, name: &str, line: String, said: &mut Vec<String>) {
        if self.told.insert(format!("{kind} {name}")) {
            said.push(line);
        }
    }

    /// Says once that the groups can't be listed, and `why`, where
    /// that may pass.
    pub(super) fn unlisted(&mut self, why: &io::Error, said: &mut Vec<String>) {
        self.once(
            "unlisted",
            "",
            format!(
                "The groups under the user's service can't be listed ({why}), so idle cache \
                 is asked of the jobs slice alone while that is so, which is said once."
            ),
            said,
        );
    }

    /// Says once that no group may be asked, where each is kept from
    /// the asking by what lasts as long as the sorter runs.
    pub(super) fn none(&mut self, said: &mut Vec<String>) {
        self.once(
            "none",
            "",
            "No group under the user's service may be asked for idle cache above its floors, \
             so it is asked of the jobs slice, by what its own memory.stat counts as idle."
                .to_owned(),
            said,
        );
    }

    /// Says once that what the group a line calls `whose`, the
    /// user's service or the one over it named `name`, holds above
    /// its own floors can't be read, and `why`.
    pub(super) fn over(&mut self, name: &str, whose: &str, why: &str, said: &mut Vec<String>) {
        self.once(
            "headroom",
            name,
            format!(
                "What {whose} holds above its own floors can't be read ({why}), so no group \
                 under it is asked for idle cache while that is so, which is said once."
            ),
            said,
        );
    }

    /// Says once that the groups inside the group named `name` go
    /// deeper than the walk does.
    pub(super) fn deeper(&mut self, name: &str, said: &mut Vec<String>) {
        // The jobs slice may still be asked as a group for what it
        // holds outside them.
        let spared = if self.jobs == name {
            format!(
                ": as a group above its floors {name} is asked for none of it, and is asked \
                 by its own count all the same"
            )
        } else {
            " and none of it is asked for".to_owned()
        };
        self.once(
            "deeper",
            name,
            format!(
                "The groups inside {name} go more than {DEEPEST} deep, so the idle cache of \
                 those past that counts as kept by a floor{spared}."
            ),
            said,
        );
    }

    /// Says once that an ask's walk read no further into the group
    /// named `name` than its share of the groups it may weigh.
    pub(super) fn wider(&mut self, name: &str, said: &mut Vec<String>) {
        let spared = self.spared(
            name,
            ("at such an ask ", ""),
            "at such an ask its idle cache counts as kept by a floor and none of it is asked \
             for",
        );
        self.once(
            "wider",
            name,
            format!(
                "{}, and inside each group right under it no more than half of what is \
                 then left of that: {name} holds more inside it, so {spared}, which is said \
                 once.",
                weighs()
            ),
            said,
        );
    }

    /// Says once that more folders sit right under the user's
    /// service than an ask's walk may look at.
    pub(super) fn crowded(&mut self, said: &mut Vec<String>) {
        self.once(
            "crowded",
            "",
            format!(
                "{}, and more folders than that sit right under it, so at such an ask no \
                 group is asked for idle cache above its floors and the jobs slice is asked \
                 by its own count, which is said once.",
                weighs()
            ),
            said,
        );
    }

    /// Says once that what the group named `name` holds above its
    /// floors can't be read, and `why`.
    pub(super) fn unread(&mut self, name: &str, why: &str, said: &mut Vec<String>) {
        self.once(
            "unread",
            name,
            format!(
                "The idle cache {name} holds above its floors can't be read ({why}), so none \
                 of it is asked for while that is so, which is said once."
            ),
            said,
        );
    }

    /// Says once that the group named `name` doesn't count its floor
    /// taken from, and `why`.
    pub(super) fn mute(&mut self, name: &str, why: &str, said: &mut Vec<String>) {
        let spared = self.spared(
            name,
            ("", " while that is so"),
            "none of its idle cache is asked for while that is so",
        );
        self.once(
            "mute",
            name,
            format!(
                "{name} doesn't say how often a floor in it is taken from ({why}), so \
                 {spared}, which is said once."
            ),
            said,
        );
    }

    /// Says once that the group named `name` refused a write for so
    /// many mebibytes with an `error` that doesn't pass.
    pub(super) fn refused(
        &mut self,
        name: &str,
        size: u64,
        error: &io::Error,
        said: &mut Vec<String>,
    ) {
        let spared = self.spared(
            name,
            ("", " until the sorter starts again"),
            "it is asked for none until the sorter starts again",
        );
        self.once(
            "refused",
            name,
            format!("{name} took no ask for {size} MiB of idle cache ({error}), so {spared}."),
            said,
        );
    }

    /// Says once that a write to the group named `name` for so many
    /// mebibytes failed with an `error` that may pass.
    pub(super) fn failed(
        &mut self,
        name: &str,
        size: u64,
        error: &io::Error,
        said: &mut Vec<String>,
    ) {
        self.once(
            "failed",
            name,
            format!(
                "{name} took no ask for {size} MiB of idle cache ({error}), which is said \
                 once: it is asked again at the next ask."
            ),
            said,
        );
    }
}
