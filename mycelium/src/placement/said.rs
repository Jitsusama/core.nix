//! Why work went to no machine, in the words whoever asked reads.

use std::collections::BTreeSet;

use super::{
    Because, DISK_FULL, LACKS, LACKS_FOLDER, LIFTS_FENCE, LOOSER_GROUND, LOW_BATTERY, Miss, Need,
    RUNS_NOTHING, WORKER, Work,
};

/// Each machine's reasons, in words a person reads: `skiff lacks system
/// macos; tern is out of reach`.
#[must_use]
pub fn said(misses: &[Miss]) -> String {
    if misses.is_empty() {
        return "the realm knows no machine".to_owned();
    }
    misses
        .iter()
        .map(|miss| {
            let reasons: Vec<String> = miss.because.iter().map(ToString::to_string).collect();
            format!("{} {}", miss.machine, reasons.join(", "))
        })
        .collect::<Vec<_>>()
        .join("; ")
}

/// The keys of the refusals no toleration lifts: a judge lays each on
/// a machine whatever the work tolerates, where every other refusal
/// is a taint the work was asked whether it minds.
const NEVER_LIFTED: [&str; 5] = [
    WORKER,
    LOOSER_GROUND,
    RUNS_NOTHING,
    LIFTS_FENCE,
    LACKS_FOLDER,
];

/// The keys of the conditions a toleration lifts and no flag is
/// told for: a battery so low its machine is let sleep, and a disk
/// so full that what starts there fails to write. A session told
/// the flag follows it, and would land where its work is put to
/// sleep or fails; work that is to tolerate one is told so by the
/// condition's own why.
const WOULD_FAIL: [&str; 2] = [LOW_BATTERY, DISK_FULL];

/// Whether no flag is told for the refusal keyed `key`. One no
/// toleration lifts has none, since a flag would change nothing.
/// The rest a toleration does lift, and a session told the flag
/// follows it: what a room says a session started there would
/// lack, where it would land to fail in its first minute, so its
/// key is named, as its why names it, and nothing is urged; a
/// condition its work would fail under ([`WOULD_FAIL`]); and a
/// key that isn't one plain word ([`one_word`]), which after the
/// flag would read as more of the call than a key.
fn unurged(key: &str) -> bool {
    NEVER_LIFTED.contains(&key) || rooms_lack(key) || WOULD_FAIL.contains(&key) || !one_word(key)
}

/// Whether `key` is letters, digits and hyphens alone and opens
/// with no hyphen: one word of a call wherever it is said, and no
/// flag of it. Nothing holds the key a machine's own node says to
/// that shape.
fn one_word(key: &str) -> bool {
    let plain = |letter: char| letter.is_ascii_alphanumeric() || letter == '-';
    key.chars().all(plain) && key.starts_with(|first: char| first.is_ascii_alphanumeric())
}

/// Whether `key` is of what a room says a session started there
/// would lack: one that opens as those do and isn't the node's own
/// of a folder, which no name a room says makes.
fn rooms_lack(key: &str) -> bool {
    key.starts_with(LACKS) && key != LACKS_FOLDER
}

/// How the why of a taint laid for what a session started on its
/// machine would lack opens ([`super::lacked`]). A machine may
/// declare a taint, or be given one, under a key that opens as
/// those do, and its why is its own: this is what tells the two
/// apart.
pub(super) const LACK_SAID: &str = "its room says a session there would lack";

/// What the refusal of a start ends with where what `machine`'s
/// room lacks is among its reasons: no flag, and no ask of that
/// machine, mends a lack, so it says whose it is to mend, the start
/// that is taken meanwhile, and who is told.
fn lack_ending(machine: &str) -> String {
    format!(
        "; what its room lacks is for whoever keeps {machine} to mend, and a start that \
         names no machine goes wherever one takes it: {}",
        crate::acts::TELLS
    )
}

/// As [`said`], to whoever asked for `work`, where nothing follows
/// it: [`reasons_to`], then [`ending_to`].
#[must_use]
pub fn said_to(work: &Work, misses: &[Miss]) -> String {
    let (reasons, ending) = told(work, misses);
    reasons + &ending
}

/// As [`said`], to whoever asked for `work`. Work that names one
/// machine was weighed against that machine alone, and every other
/// machine's reason is that it isn't the one named, which tells its
/// asker nothing: such work is told the named machine's reasons and
/// no other's, and where no machine is the one named, that the realm
/// knows none of that name. Work naming no machine, or two, which no
/// machine is, is told every machine's reasons. A refusal that says
/// more after these ends with [`ending_to`].
#[must_use]
pub fn reasons_to(work: &Work, misses: &[Miss]) -> String {
    told(work, misses).0
}

/// What a refusal of `work` ends with, after [`reasons_to`] and
/// whatever else it says: the flags that ask again, where taints the
/// work could tolerate are all that refuses on the machine it names;
/// whose it is to mend and who is told, where what that machine's
/// room lacks is among its reasons ([`lack_ending`]); or the call
/// that lists the realm's machines, where none is the one named;
/// and nothing for any other work.
#[must_use]
pub fn ending_to(work: &Work, misses: &[Miss]) -> String {
    told(work, misses).1
}

/// What `work` is told of `misses`, and what its refusal ends with.
fn told(work: &Work, misses: &[Miss]) -> (String, String) {
    let named: BTreeSet<&String> = (work.needs.iter())
        .filter_map(|need| match need {
            Need::Machine(name) => Some(name),
            _ => None,
        })
        .collect();
    let mut named = named.into_iter();
    let (Some(name), None) = (named.next(), named.next()) else {
        return (said(misses), String::new());
    };
    let another = Because::Lacks(Need::Machine(name.clone()));
    let mut its = (misses.iter()).filter(|miss| !miss.because.contains(&another));
    match (its.next(), its.next()) {
        (None, _) => (
            format!(
                "the realm knows no machine {}",
                crate::sprout::said_back(name)
            ),
            "; `mycelium machines` lists each one it knows".to_owned(),
        ),
        (Some(miss), None) => its_own(miss),
        // No two machines go by one name; were two said to, each
        // is told as it was and no flag is, which names one machine.
        (Some(_), Some(_)) => (said(misses), String::new()),
    }
}

/// The reasons of the machine work named, as its asker reads them,
/// and what its refusal ends with. Each taint the work could say it
/// tolerates, but one no flag is told for ([`unurged`]), is said by
/// its key and its why. Where those are all that refuses, the
/// refusal ends with the flags that ask again past them, since
/// saying so is the one thing that changes the answer; beside any
/// other reason they follow it and no flag does, since asked again
/// with one the work is refused again. Where one of those other
/// reasons is what its room lacks, the refusal ends as a lack's
/// does ([`lack_ending`]).
fn its_own(miss: &Miss) -> (String, String) {
    let lacking = |because: &Because| match because {
        Because::Refuses(taint) => rooms_lack(&taint.key),
        _ => false,
    };
    let unflagged = if miss.because.iter().any(lacking) {
        lack_ending(&miss.machine)
    } else {
        String::new()
    };
    let lifted = |because: &&Because| match because {
        Because::Refuses(taint) => !unurged(&taint.key),
        _ => false,
    };
    let (minds, flags): (Vec<String>, Vec<String>) = (miss.because.iter())
        .filter(lifted)
        .filter_map(|because| match because {
            Because::Refuses(taint) => Some((
                format!("{}, since {}", taint.key, taint.why),
                format!(" --tolerate {}", taint.key),
            )),
            _ => None,
        })
        .unzip();
    if minds.is_empty() {
        return (said(std::slice::from_ref(miss)), unflagged);
    }
    let tolerating = format!("takes only work that tolerates {}", minds.join(", and "));
    let others: Vec<String> = (miss.because.iter())
        .filter(|because| !lifted(because))
        .map(ToString::to_string)
        .collect();
    if others.is_empty() {
        return (
            format!("{} {tolerating}", miss.machine),
            format!(": ask again with{}", flags.concat()),
        );
    }
    (
        format!("{} {}, and {tolerating}", miss.machine, others.join(", ")),
        unflagged,
    )
}
