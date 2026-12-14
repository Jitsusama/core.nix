//! The lines a pass leaves in the guard's log, and how its seconds
//! were spent, apart from the pass itself so neither file passes 800
//! lines.

use super::{Outcome, Report, while_band};
use crate::pace::Paced;

/// How long a pass took, and what its pacer did meanwhile: how long it
/// rested, after each batch of unlinks and on while the disk was
/// strained, how many rests and unlinks that was, and how its probe's
/// syncs went.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Spent {
    pub seconds: f64,
    pub paced: Paced,
}

/// The line a pass leaves in the guard's log once it has tried to take
/// something, said at `when`; a pass that only judged and kept says nothing.
/// It says where its seconds went beside its takes, resting and settling,
/// once the two come to a second, as its row does, since a pass in a
/// hurry would say nothing of each every few minutes; and what it took
/// and never measured, since a gentle pass of one take ran nine minutes
/// and its line read as nine minutes of deleting.
pub fn told(report: &Report, spent: &Spent, when: &str) -> Option<String> {
    let tried = report
        .actions
        .iter()
        .filter(|acted| !matches!(acted.outcome, Outcome::Kept(_)))
        .count();
    let took = report
        .actions
        .iter()
        .filter(|acted| acted.outcome == Outcome::Reclaimed)
        .count();
    let band = while_band(report.band);
    let Spent { seconds, paced } = *spent;
    let rested = paced.rested;
    let waited = if rested + report.settled < 1.0 {
        String::new()
    } else {
        // A routine pass settles once for many batches of takes, and one
        // ended before it measured settled never.
        let settling = match report.settles {
            0 => String::new(),
            1 => format!(", {:.1} s settling once", report.settled),
            times => format!(", {:.1} s settling {times} times", report.settled),
        };
        let rests = paced.said(|seconds| format!("{seconds:.1} s"));
        format!(": {rested:.1} s resting{rests}{settling}")
    };
    let unmeasured = if report.unmeasured == 0 {
        String::new()
    } else {
        // Why, where a pass that kept its end couldn't measure.
        let why = report
            .unmeasured_for
            .as_ref()
            .map_or_else(String::new, |why| format!(": {why}"));
        format!(
            ", and {} as listed taken and never measured{why}",
            crate::units::shown(report.unmeasured)
        )
    };
    (tried > 0).then(|| {
        format!(
            "disk-guard: at {when} a pass {band} took {took} of the {tried} it tried, \
             freeing {} in {seconds:.1} s{waited}{unmeasured}",
            crate::units::shown(report.freed),
        )
    })
}

/// The line a pass on a nearly full disk leaves, said at `when`, when its
/// deletes took only garbage the listing sized at `listed`, the last in
/// `took` seconds, so the next delete waits at least `rest` seconds, and
/// then for no other process to be writing Nix's database. It says only
/// what is known, that Nix's garbage frees too little to delete back to
/// back: the pass may have taken much else, caches beside it, so what
/// fills the disk is no part of it.
pub fn unpaid_line(listed: u64, took: f64, rest: f64, when: &str) -> String {
    format!(
        "disk-guard: at {when} a pass's deletes while nearly full took only {} of garbage \
         as listed, the last in {took:.1} s, under the {} that pays for one, so the next \
         waits at least {rest:.0} s: Nix's garbage frees too little to delete back to back",
        crate::units::shown(listed),
        crate::units::shown(crate::band::DELETE_PAYS)
    )
}

/// The line a pass leaves when the system daemon couldn't be asked about
/// the processes this account can't read, for `why`, said at `when`: what
/// they might use was kept, and until 14 November nothing said so.
pub fn unheard_line(why: Option<&str>, when: &str) -> String {
    let why = why.map_or_else(String::new, |why| format!(" ({why})"));
    format!(
        "disk-guard: at {when} the system daemon couldn't be asked about the processes \
         this account can't read{why}, so what they might use was kept"
    )
}
