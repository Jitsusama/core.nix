//! What an ask's own line says of the groups under the user's service
//! it asked none of, though it didn't read them as holding too
//! little: where no group was looked at, a group the walk read no
//! further into than its share, one that refused a write for good,
//! and one whose files can't be read. Each is said once in a line of
//! its own too (`src/revive/once.rs`), which is long gone by a later
//! ask, so no ask's line reads as if a group it didn't weigh had
//! under a mebibyte to ask for. `src/revive/each.rs` finds them.

use super::asked::{JOBS, joined};
use super::floors::WIDEST;
use std::collections::BTreeSet;

/// What an ask's line says where no group was looked at, for `why`:
/// the floors over the groups left nothing to ask any of them for,
/// or more folders sit right under the user's service than one
/// ask's walk may look at.
pub(super) fn nothing(why: &str) -> String {
    format!("{why}, which leaves idle cache to be asked of the jobs slice by its own count")
}

/// What an ask's line says of the groups it calls `named`, into
/// which the walk read no further than what each may spend of
/// [`WIDEST`], begun «and»: so no line reads as if a group not read
/// to its end had held too little to ask for.
pub(super) fn cut_short(named: &[String]) -> String {
    let (their, each) = match named.len() {
        1 => ("its", "it"),
        _ => ("their", "each"),
    };
    format!(
        "and the look at the groups read no further into {} than {their} share of the \
         {WIDEST} one ask reads, which leaves {each} asked for none above its floors",
        joined(named, "and")
    )
}

/// When a group that refused a write for good is asked again, as an
/// ask's line says it after the group's name.
pub(super) const REFUSED: &str = " until the sorter starts again";

/// Why a group whose own files, or those of a group inside it,
/// can't be read is left out, as an ask's line says it after the
/// group's name: what it holds above its floors, or how often a
/// floor in it is taken from.
pub(super) const UNREAD: &str =
    ", whose idle cache above the floors or count of floors taken from can't be read";

/// The groups one ask leaves out for one reason, unweighed.
#[derive(Default)]
pub(super) struct Left {
    /// Each but the jobs slice, by name.
    others: BTreeSet<String>,
    /// Whether the jobs slice is one: its line is its own, since by
    /// its own count it is asked all the same.
    jobs: bool,
}

impl Left {
    /// Counts the group named `name` among them, which is the jobs
    /// slice or not (`of_jobs`).
    pub(super) fn add(&mut self, name: &str, of_jobs: bool) {
        if of_jobs {
            self.jobs = true;
        } else {
            self.others.insert(name.to_owned());
        }
    }

    /// What an ask's line says of them, each part begun «and»: that
    /// no ask is made of them, in the order of their names, and
    /// `why` or until when; and of the jobs slice that none is made
    /// of it as a group, and that it is asked by its own count all
    /// the same, as the line said once of it does.
    pub(super) fn leads(&self, why: &str) -> Vec<String> {
        let mut leads = Vec::new();
        if !self.others.is_empty() {
            let named: Vec<String> = self.others.iter().cloned().collect();
            leads.push(format!(
                "and no ask is made of {}{why}",
                joined(&named, "and")
            ));
        }
        if self.jobs {
            leads.push(format!(
                "and no ask is made of {JOBS} as a group{why}, and it is asked by its own \
                 count all the same"
            ));
        }
        leads
    }
}
