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
//! What carries them owes a gate three things. It lays each file under
//! another name and renames it into place, as the keep lays it in the
//! folder: a gate that waits and finds a record it can't read whole
//! waits on for one it can, and at its wait's end takes away what stands
//! and evaluates, as a gate that begins on such a record always did
//! (`checks::read_kept`). It lays a mark once, dated the moment it first
//! arrives and never again, not as the far file was, so the mark's own
//! age here bounds a clock ahead of this one; a carrier that dated it
//! anew each pass would keep it fresh for as long as that clock is
//! ahead. And it takes a mark away where the keep took its own away, as
//! a keep that failed does: a gate that waits looks at its mark at each
//! look and stops the moment it is gone. The folder is the carrier's to
//! empty, and the keep's account alone writes it: a record is taken at
//! its word by every machine it reaches. This program removes nothing
//! from it but that mark.
//!
//! A keep that shares still gives way to the gates on its own machine
//! (`gating.rs`), one chunk at a time while one runs there, so it is for
//! a machine that takes none: beside gates its record can come after the
//! gates elsewhere stopped waiting, and they evaluate as well.
//!
//! A record that comes after a gate began was no use to it: of 171 gates
//! in two days on one of those machines, 38 began within three minutes of
//! their base landing on main and 60 within five, sooner than a keep of it
//! ends, and none of the 38 found it kept. So a gate whose base has no
//! record here, and whose record folder holds the mark of a keep begun
//! elsewhere, waits for that record rather than evaluating the base. On a
//! builder it waits beside its tree's evaluation (`beside.rs`), holding
//! none of the places a base evaluated there takes from the tree, so the
//! wait costs the gate nothing until it outlasts the tree, 421 s that
//! day for a tree evaluated whole; a tree that carries most of its
//! checks ends sooner and then waits on the keep, which a run's line
//! says as the tree's wait beside what was awaited. A tree that fails
//! ends the wait at once. Off a builder, and where the base is got
//! before the tree on any machine (`beside::in_turn`), nothing would be
//! evaluated meanwhile and a wait off a builder would hold every run
//! behind it: there no mark is read and nothing is waited for. It
//! waits no longer than a keep takes, counted from when the mark says the
//! keep began, since a keep that died leaves its mark standing: then, or
//! with no mark, it evaluates the base as it always did, and says which.
//! That bound is a guess until runs' lines hold waits: a keep that
//! carries lays its derivations early, and one that evaluates whole
//! (`carry.rs`) only once its VM tests are traced, a median of 560 s
//! when every keep was whole, so gates begun early in such a keep wait
//! their time out and evaluate.
//! It waits though a record of an earlier head stands here to carry from
//! (`alone::past`): on the machine measured, a base a record 10 to 26
//! files behind spared took 158 to 269 s, where a record that comes
//! takes none.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crate::checks::Derivations;
use crate::runs::Run;
use crate::{alone, by_tree, checks, gating, reads, whole};

/// The variable naming the folder a keep lays its mark and records in.
const SHARE_TO: &str = "CHANGED_CHECKS_SHARE_TO";

/// How long after a keep began its record is waited for, unless
/// `CHANGED_CHECKS_COMING_WITHIN` gives it in seconds, 0 for no wait at
/// all: on 16 December a base evaluated whole in 381 s at a gate's eight
/// chunks on an idle machine, and the rest is for its carrying.
const COMING_WITHIN: Duration = Duration::from_mins(8);

/// How long after a keep began its record is waited for.
fn coming_within() -> Duration {
    // Unset is the usual case, and reads as the bound above.
    let told = std::env::var("CHANGED_CHECKS_COMING_WITHIN").ok();
    within(told.as_deref())
}

/// The bound `told` in seconds, or the usual one where none is told or
/// what is told is no number of seconds, which is said: a bound mistyped
/// would else read as the longest wait there is.
fn within(told: Option<&str>) -> Duration {
    match told.map(|told| (told, told.trim().parse())) {
        None => COMING_WITHIN,
        Some((_, Ok(seconds))) => Duration::from_secs(seconds),
        Some((told, Err(_))) => {
            eprintln!(
                "changed-checks: CHANGED_CHECKS_COMING_WITHIN is «{told}», no number of \
                 seconds, so a keep's record is waited for {} s as if it were unset",
                COMING_WITHIN.as_secs()
            );
            COMING_WITHIN
        }
    }
}

/// How far ahead of this machine's clock a keep may say it began and
/// still be waited for, as one begun now: machines kept to one clock
/// differ by less, and a mark dated further ahead would stay fresh for as
/// long as it is ahead, every gate on its base waiting its time out.
const AHEAD: u64 = 60;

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

/// Take away the mark of a keep of `base` that failed, where the keep was
/// told a folder to share in, so whatever carries it takes it from each
/// machine and no gate waits for a record that isn't coming. A keep that
/// is killed takes nothing away, which is what the wait's bound is for.
pub fn gone(base: &str, system: &str) {
    let Some(folder) = share() else {
        return;
    };
    // A mark that was never laid, or is gone already, is as gone.
    let _ = std::fs::remove_file(folder.join(format!("{base}-{system}.coming")));
}

/// Lay each record of `base` that stands here, where the keep was told a
/// folder to share in: its derivations, what its VM tests read and what
/// each check read alone. A keep calls this as its derivations stand and
/// again once its reads are recorded. What the folder holds under a
/// record's name already stands only where it reads the same: another
/// keep's leavings there would else win over this keep's own, unsaid.
pub fn kept(base: &str, system: &str) {
    let Some(folder) = share() else {
        return;
    };
    let cache = crate::cache();
    let records = [
        (checks::keeping(&cache, base, system), true),
        (reads::keeping(&cache, base, system), false),
        (alone::keeping(&cache, base, system), false),
    ];
    for (record, awaited) in records {
        let Some(named) = record.file_name().map(|name| name.to_string_lossy()) else {
            continue;
        };
        // A record not kept, as when tracing failed, is simply not shared.
        let Ok(text) = std::fs::read_to_string(&record) else {
            continue;
        };
        // One that can't be read there is laid anew, as one not there is.
        let shared = std::fs::read_to_string(folder.join(&*named)).ok();
        if shared.as_deref() == Some(&*text) {
            continue;
        }
        if let Err(why) = laid(&folder, &named, &text) {
            eprintln!("changed-checks: couldn't share {named}: {why}");
            // The derivations are what a gate waits for: where they
            // can't be shared the mark promises nothing, and goes.
            if awaited {
                gone(base, system);
            }
        }
    }
}

/// Put `text` in `folder` as `named`, whole or not at all (`whole.rs`),
/// making the folder.
fn laid(folder: &Path, named: &str, text: &str) -> Result<(), String> {
    let failed = |error: std::io::Error| format!("{}: {error}", folder.join(named).display());
    std::fs::create_dir_all(folder).map_err(failed)?;
    // Named by this process, so two keeps sharing one folder write no
    // file of each other's, and whatever stands under the name is taken
    // away first rather than written through, were it a link.
    let writing = folder.join(format!("{named}.{}.sharing", std::process::id()));
    let _ = std::fs::remove_file(&writing);
    whole::written(&folder.join(named), &writing, text).map_err(failed)
}

/// What a gate found of its base's record before it got the base.
pub enum Coming {
    /// It is kept here already.
    Kept,
    /// This run is on no builder made for it, so it read no mark.
    Unasked,
    /// A keep's mark stands, dated this many seconds ahead of this
    /// machine's clock: more than clocks differ by, so it wasn't waited
    /// for.
    Ahead(u64),
    /// No machine said it keeps the base.
    Unmarked,
    /// A keep's mark stands, begun this many seconds ago: longer than a
    /// keep takes, so it wasn't waited for.
    Stale(u64),
    /// The record came while it was waited for: carried here, or
    /// evaluated by another gate on this machine meanwhile.
    Came,
    /// The record didn't come in the time left, waited out.
    Overdue(Duration),
    /// The mark was taken away after this long a wait: its keep failed.
    Withdrawn(Duration),
    /// The tree's evaluation failed after this long a wait, so the run
    /// compares nothing and waits no longer.
    Unwanted(Duration),
}

impl Coming {
    /// Say why no record of `base` came from another machine, as a gate
    /// about to get the base itself, which may yet carry it from a
    /// record of an earlier head and evaluate little (`alone::past`).
    /// None of it reads «the base» and a figure, which is how a run's
    /// line times its phases and what their readers look for.
    pub fn unkept(&self, base: &str) {
        let base = short(base);
        match self {
            Self::Kept | Self::Unasked => {}
            Self::Ahead(ahead) => eprintln!(
                "changed-checks: the keep of {base} on another machine says it began {ahead} s \
                 from now, by this machine's clock, so its record isn't waited for"
            ),
            Self::Unmarked => eprintln!(
                "changed-checks: no machine has said here that it keeps {base}, this run's \
                 base, so no record of it is waited for"
            ),
            Self::Stale(ago) => eprintln!(
                "changed-checks: the keep of {base} on another machine began {ago} s ago, \
                 longer than a keep takes, so its record isn't waited for"
            ),
            Self::Came => eprintln!(
                "changed-checks: the record of {base} that came from another machine is \
                 gone again, so it isn't used"
            ),
            Self::Overdue(waited) => eprintln!(
                "changed-checks: the record of {base} another machine keeps was waited for \
                 {:.0} s and didn't come",
                waited.as_secs_f64()
            ),
            Self::Withdrawn(waited) => eprintln!(
                "changed-checks: the keep of {base} on another machine took its mark away \
                 after this waited {:.0} s for its record, so that isn't coming",
                waited.as_secs_f64()
            ),
            Self::Unwanted(waited) => eprintln!(
                "changed-checks: the tree's evaluation failed after this waited {:.0} s for \
                 the record of {base}, so it is waited for no longer",
                waited.as_secs_f64()
            ),
        }
    }
}

/// Wait for `base`'s record where another machine keeps it, as the mark in
/// this machine's record folder says, and say what was found, noting a
/// wait in `noted`. Nothing is waited for off a builder made for the run
/// or where the base isn't got `beside` the tree, where the base is kept
/// here, by its commit or its tree, where no mark stands, or where the
/// mark's keep began longer ago than a keep takes or further ahead than
/// clocks differ. A wait ends as the record comes, as its time ends, as
/// the mark is taken away, or as the tree's evaluation `failed`.
pub fn awaited(
    (root, base, system): (&str, &str, &str),
    (beside, failed): (bool, &AtomicBool),
    noted: &mut Run,
) -> Coming {
    if !beside || std::env::var_os(crate::HERE).is_none() {
        return Coming::Unasked;
    }
    if by_tree::has(root, base, system) {
        return Coming::Kept;
    }
    let cache = crate::cache();
    let marked = mark(&cache, base, system);
    // No mark is the usual case, a base no machine is keeping, and one
    // that can't be read promises as little: the base is evaluated here.
    let said = std::fs::read_to_string(&marked).ok();
    let Some(said) = said.and_then(|said| said.trim().parse::<u64>().ok()) else {
        return Coming::Unmarked;
    };
    // A mark whose own age can't be read is taken at its word.
    let laid = std::fs::metadata(&marked)
        .and_then(|mark| mark.modified())
        .ok()
        .and_then(|laid| laid.duration_since(UNIX_EPOCH).ok())
        .map(|laid| laid.as_secs());
    let now = now();
    let began = began(said, laid);
    if let Some(ahead) = ahead(began, now) {
        return Coming::Ahead(ahead);
    }
    let (ago, left) = left_to_wait(began, now, coming_within());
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
    let ended: fn(Duration) -> Coming = loop {
        // The record first: a carrier may lay it and then take the mark.
        if reads_whole(&record) {
            break |_| Coming::Came;
        }
        // Only a mark surely gone ends the wait; one that can't be
        // looked at this once is looked at again.
        if marked.try_exists().is_ok_and(|stands| !stands) {
            break Coming::Withdrawn;
        }
        if failed.load(Ordering::Relaxed) {
            break Coming::Unwanted;
        }
        if waiting.elapsed() >= left {
            break Coming::Overdue;
        }
        // Polls: a record another program lays has no event to wait on.
        std::thread::sleep(LOOKED_EVERY);
    };
    let waited = waiting.elapsed();
    let coming = ended(waited);
    noted.awaited(waited, matches!(coming, Coming::Came));
    coming
}

/// How many seconds ahead of `now` a keep says it `began`, where that is
/// further than clocks differ, both in seconds since 1970.
fn ahead(began: u64, now: u64) -> Option<u64> {
    (began > now.saturating_add(AHEAD)).then(|| began - now)
}

/// Whether the record at `path` stands and reads as derivations. One
/// being laid by something that doesn't rename it into place reads as
/// none yet, and is left as it is: the run that then evaluates takes it
/// away (`checks::read_kept`), which a look every 200 ms mustn't.
fn reads_whole(path: &Path) -> bool {
    // A record not there yet is the wait itself.
    std::fs::read(path)
        .ok()
        .is_some_and(|text| serde_json::from_slice::<Derivations>(&text).is_ok())
}

/// When a keep began, in seconds since 1970: what its mark `said`, or
/// when the mark was `laid` here where that is sooner, since no mark is
/// laid before its keep begins. A keeper's clock an hour ahead thus
/// reads as a keep begun when its mark arrived, stale a keep's time
/// after, and not one fresh for the hour.
fn began(said: u64, laid: Option<u64>) -> u64 {
    laid.map_or(said, |laid| said.min(laid))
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
