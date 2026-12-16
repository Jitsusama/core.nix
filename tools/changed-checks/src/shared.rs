//! A base's record shared between the machines gates run on, so a base one
//! machine keeps is evaluated by none of the others.
//!
//! A kept record is a file on the machine that evaluated it, and gates go
//! to whichever machine has room. On 16 December, with gates spread over
//! nineteen machines and main moving 36 times an hour, 37 of 48 gates
//! found their base unkept where they ran: one alone on an idle machine
//! took 850.6 s with its base unkept, 381.4 s of it the base's, and
//! 492.8 s with it kept. nix-offload copies a keep's record between the
//! builders it lends (`keep.rs`), which reaches no machine it didn't lend.
//!
//! So a keep told a folder by `CHANGED_CHECKS_SHARE_TO` lays there what
//! it keeps, for whatever carries records between those machines to take
//! to each one's record folder: a mark the moment it begins, saying when,
//! and each record whole the moment it stands, the derivations first.
//! This program names no machine and carries nothing itself: what reaches
//! every machine differs from one set of them to the next, and a file in
//! the record folder is all a gate reads (`checks::kept`).
//!
//! A record that comes after a gate began was no use to it: of 171 gates
//! in two days on one of those machines, 38 began within three minutes of
//! their base landing on main and 60 within five, sooner than a keep of it
//! ends, and none of the 38 found it kept. So a gate whose base has no
//! record here, and whose record folder holds the mark of a keep begun
//! elsewhere, waits for that record rather than evaluating the base. On a
//! builder it waits beside its tree's evaluation (`beside.rs`), holding
//! none of the places a base evaluated there takes from the tree. It
//! waits no longer than a keep takes, counted from when the mark says the
//! keep began, since a keep that died leaves its mark standing: then, or
//! with no mark, it evaluates the base as it always did, and says which.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crate::runs::Run;
use crate::{alone, by_tree, checks, gating, reads, whole};

/// The variable naming the folder a keep lays its mark and records in.
const SHARE_TO: &str = "CHANGED_CHECKS_SHARE_TO";

/// How long after a keep began its record is waited for, unless
/// `CHANGED_CHECKS_COMING_WITHIN` gives it in seconds: on 16 December a
/// base evaluated whole in 381 s at a gate's eight chunks on an idle
/// machine, and the rest is for its carrying.
const COMING_WITHIN: Duration = Duration::from_mins(8);

/// How long after a keep began its record is waited for.
fn coming_within() -> Duration {
    std::env::var("CHANGED_CHECKS_COMING_WITHIN")
        .ok()
        .and_then(|seconds| seconds.parse().ok())
        .map_or(COMING_WITHIN, Duration::from_secs)
}

/// How often a gate looks for the record it waits for.
const LOOKED_EVERY: Duration = Duration::from_millis(200);

/// The mark of a keep of `base` begun on another machine, in the record
/// folder under `cache`, as whatever carries records lays it there.
pub fn mark(cache: &Path, base: &str, system: &str) -> PathBuf {
    cache
        .join("changed-checks")
        .join(format!("{base}-{system}.coming"))
}

/// The seconds since 1970 now, or none on a clock set before then.
fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}

/// The folder a keep shares in, where it was told one.
fn share() -> Option<PathBuf> {
    std::env::var_os(SHARE_TO)
        .filter(|folder| !folder.is_empty())
        .map(PathBuf::from)
}

/// Lay the mark of a keep of `base` that begins now, where the keep was
/// told a folder to share in. A mark that can't be laid is said and costs
/// the keep nothing: gates elsewhere evaluate as they did.
pub fn coming(base: &str, system: &str) {
    let Some(folder) = share() else {
        return;
    };
    let named = format!("{base}-{system}.coming");
    if let Err(why) = laid(&folder, &named, &format!("{}\n", now())) {
        eprintln!(
            "changed-checks: couldn't mark the keep of {}: {why}",
            short(base)
        );
    }
}

/// Lay each record of `base` that stands here and isn't shared yet, where
/// the keep was told a folder to share in: its derivations, what its VM
/// tests read and what each check read alone. A keep calls this as its
/// derivations stand and again once its reads are recorded.
pub fn kept(base: &str, system: &str) {
    let Some(folder) = share() else {
        return;
    };
    let cache = crate::cache();
    let records = [
        checks::keeping(&cache, base, system),
        reads::keeping(&cache, base, system),
        alone::keeping(&cache, base, system),
    ];
    for record in records {
        let Some(named) = record.file_name().map(|name| name.to_string_lossy()) else {
            continue;
        };
        if folder.join(&*named).exists() {
            continue;
        }
        // A record not kept, as when tracing failed, is simply not shared.
        let Ok(text) = std::fs::read_to_string(&record) else {
            continue;
        };
        if let Err(why) = laid(&folder, &named, &text) {
            eprintln!("changed-checks: couldn't share {named}: {why}");
        }
    }
}

/// Put `text` in `folder` as `named`, whole or not at all (`whole.rs`),
/// making the folder.
fn laid(folder: &Path, named: &str, text: &str) -> Result<(), String> {
    let failed = |error: std::io::Error| format!("{}: {error}", folder.join(named).display());
    std::fs::create_dir_all(folder).map_err(failed)?;
    let writing = folder.join(format!("{named}.sharing"));
    whole::written(&folder.join(named), &writing, text).map_err(failed)
}

/// What a gate found of its base's record before it got the base.
pub enum Coming {
    /// It is kept here already.
    Kept,
    /// No machine said it keeps the base.
    Unmarked,
    /// A keep's mark stands, begun this many seconds ago: longer than a
    /// keep takes, so it wasn't waited for.
    Stale(u64),
    /// The record came while it was waited for.
    Came,
    /// The record didn't come in the time left, waited out.
    Overdue(Duration),
}

impl Coming {
    /// Say why `base` is evaluated here, as a gate about to evaluate it.
    /// None of it reads «the base» and a figure, which is how a run's
    /// line times its phases and what their readers look for.
    pub fn unkept(&self, base: &str) {
        let base = short(base);
        match self {
            Self::Kept => {}
            Self::Unmarked => eprintln!(
                "changed-checks: the base's record isn't kept here and none is coming, so \
                 {base} is evaluated here"
            ),
            Self::Stale(ago) => eprintln!(
                "changed-checks: the keep of {base} on another machine began {ago} s ago, \
                 longer than a keep takes, so its record isn't waited for and it's evaluated \
                 here"
            ),
            Self::Came => eprintln!(
                "changed-checks: the record of {base} that came from another machine isn't \
                 one that reads, so it's evaluated here"
            ),
            Self::Overdue(waited) => eprintln!(
                "changed-checks: the record of {base} another machine keeps was waited for \
                 {:.0} s and didn't come, so it's evaluated here",
                waited.as_secs_f64()
            ),
        }
    }
}

/// Wait for `base`'s record where another machine keeps it, as the mark in
/// this machine's record folder says, and say what was found, noting a
/// wait in `noted`. Nothing is waited for where the base is kept here, by
/// its commit or its tree, no mark stands, or the mark's keep began longer
/// ago than a keep takes.
pub fn awaited(root: &str, base: &str, system: &str, noted: &mut Run) -> Coming {
    if by_tree::has(root, base, system) {
        return Coming::Kept;
    }
    let cache = crate::cache();
    // No mark is the usual case, a base no machine is keeping, and one
    // that can't be read promises as little: the base is evaluated here.
    let said = std::fs::read_to_string(mark(&cache, base, system)).ok();
    let Some(began) = said.and_then(|said| said.trim().parse::<u64>().ok()) else {
        return Coming::Unmarked;
    };
    let (ago, left) = left_to_wait(began, now(), coming_within());
    let Some(left) = left else {
        return Coming::Stale(ago);
    };
    eprintln!(
        "changed-checks: another machine keeps {}, this run's base, begun {ago} s ago, so \
         this waits up to {} s for its record rather than evaluating it",
        short(base),
        left.as_secs()
    );
    let record = checks::keeping(&cache, base, system);
    // Said beside the record for as long as this waits, as a run that
    // waits on another's evaluation here says it (`gating::awaits`).
    let _awaited = gating::awaits(&record);
    let waiting = Instant::now();
    let came = loop {
        if record.exists() {
            break true;
        }
        if waiting.elapsed() >= left {
            break false;
        }
        // Polls: a record another program lays has no event to wait on.
        std::thread::sleep(LOOKED_EVERY);
    };
    let waited = waiting.elapsed();
    noted.awaited(waited, came);
    if came {
        Coming::Came
    } else {
        Coming::Overdue(waited)
    }
}

/// How long ago a keep that `began` then began, as of `now`, both in
/// seconds since 1970, and how much of `within` is left to wait for its
/// record, or none once that long has passed. A mark from a clock ahead
/// of this one reads as begun now.
fn left_to_wait(began: u64, now: u64, within: Duration) -> (u64, Option<Duration>) {
    let ago = now.saturating_sub(began);
    let left = within
        .checked_sub(Duration::from_secs(ago))
        .filter(|left| !left.is_zero());
    (ago, left)
}

/// A commit by its first 12 characters, as changed-checks names one.
fn short(commit: &str) -> &str {
    commit.get(..12).unwrap_or(commit)
}

#[cfg(test)]
mod tests;
