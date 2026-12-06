//! The riders a train owes an ask before it cuts them.
//!
//! A change held by a run said in another checkout boards its own train
//! at its first ask and may wait hours of that run aboard. Told instead
//! to ask again once the ref was gone, it had gone through all of `ready`
//! then, and a critical finding filed meanwhile had held it. So each
//! rider aboard as its train yields is owed that ask once, before a cut
//! takes it, and one held falls, told why: off the train it asks `ready`
//! again, which judges it whole.
//!
//! The ask reads this machine's rounds by the pull request the rider's
//! turn already holds. It asks neither git nor GitHub: the train's unit
//! runs in its state folder, which is no checkout, and a rider GitHub
//! can't answer for waits aboard for its answer (`pulls::aboard`) rather
//! than fall for an outage. So a rider its turn doesn't know stays owed
//! its ask until a turn knows it.
//!
//! The heads owed are kept in `asks-owed`, beside the names the train
//! put up, so a train started again between the yield and the cut still
//! asks. A head is let go only once its rider was asked, so a train
//! stopped partway through its asking asks the rest when it starts
//! again. A rider that left is owed nothing, and one that boards after
//! the yield waited on no run, so it is asked nothing.

use std::collections::BTreeSet;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use super::{Fell, Merging, Rider, fall, riders};
use crate::earlier::critical::Aboard;

/// Why a rider no longer merges, asked again before a cut that follows
/// a yield.
pub(super) type Again<'a> = dyn Fn(&Merging) -> Aboard + 'a;

/// Why `rider`, pull request `slug`'s by the number its turn holds, no
/// longer merges, as `ready` asked before it boarded: a critical finding
/// nobody decided stands for it among the rounds kept under `rounds`,
/// filed since. What can't be read there is said in the train's log, and
/// holds nothing, as at `ready`.
pub(super) fn held_aboard(slug: &str, rounds: &Path, rider: &Merging) -> Aboard {
    let pull = (slug, rider.number);
    let (held, told) = crate::earlier::critical::held_as(&rider.head, pull, rounds);
    for line in told {
        say!("merge-net: {line}");
    }
    held
}

/// Where the train under `root` keeps the heads it owes an ask.
fn file(root: &Path) -> PathBuf {
    super::folder(root).join("asks-owed")
}

/// The heads the train under `root` keeps as owed an ask. Where what it
/// kept can't be read, each rider `aboard` is owed one: an ask too many
/// reads only this machine's rounds, and one too few cuts a rider a
/// finding holds.
fn kept(root: &Path, aboard: &[Rider]) -> BTreeSet<String> {
    // No file is no rider owed: the train takes it away once it has
    // asked of each, and writes none until it yields.
    match fs::read_to_string(file(root)) {
        Ok(kept) => kept.lines().map(str::to_owned).collect(),
        Err(unread) if unread.kind() == ErrorKind::NotFound => BTreeSet::new(),
        Err(_) => aboard.iter().map(|rider| rider.head.clone()).collect(),
    }
}

/// Keep `heads` as those the train under `root` owes an ask, none of
/// them taking the file away. What can't be kept is said: the train
/// that owes them still asks, and one started again asks by what the
/// file then holds.
fn keep(root: &Path, heads: &BTreeSet<String>) {
    let file = file(root);
    let kept = if heads.is_empty() {
        match fs::remove_file(&file) {
            Err(stays) if stays.kind() != ErrorKind::NotFound => {
                Err(format!("{}: {stays}", file.display()))
            }
            _ => Ok(()),
        }
    } else {
        let mut lines = heads.iter().cloned().collect::<Vec<_>>().join("\n");
        lines.push('\n');
        crate::whole::write(&file, &lines)
    };
    if let Err(why) = kept {
        say!(
            "merge-net: which riders the train owes an ask before their cut couldn't be \
             kept ({why}): it still asks of them, and a train started again asks by what \
             that file holds"
        );
    }
}

/// Forget each ask the train under `root` owes, as its ride ends with
/// nobody aboard to ask.
pub(super) fn forgotten(root: &Path) {
    keep(root, &BTreeSet::new());
}

/// Owe each rider aboard the train under `root` an ask, as the train
/// yields to a run said in another checkout: `owed` gains their heads,
/// and is kept where it isn't what the train kept before. A head kept
/// before whose rider left is owed nothing, so it isn't read here.
pub(super) fn owes(root: &Path, owed: &mut BTreeSet<String>) {
    let aboard = riders(root);
    let before = kept(root, &aboard);
    owed.extend(aboard.into_iter().map(|rider| rider.head));
    if *owed != before {
        keep(root, owed);
    }
}

/// Those of `takes` the train under `root` still cuts, once each rider
/// it owes an ask, in `owed` or kept from a train before it, is asked
/// `again` what `ready` asked before it boarded. Of `known`, the riders
/// the turn knows, each one owed is asked, those this cut leaves out
/// too: each waited as long. One held falls, told why, and one asked is
/// owed nothing more. A rider the turn doesn't know stays owed.
pub(super) fn asked(
    root: &Path,
    known: &[Merging],
    takes: &[Merging],
    owed: &mut BTreeSet<String>,
    again: &Again,
) -> Vec<Merging> {
    let aboard = riders(root);
    let before = kept(root, &aboard);
    owed.extend(before.iter().cloned());
    owed.retain(|head| aboard.iter().any(|rider| rider.head == *head));
    let mut held = Vec::new();
    for rider in known {
        if !owed.remove(&rider.head) {
            continue;
        }
        // A stand-in for the red: a rider whose rounds can't be read
        // falls as one a finding holds.
        let Some(why) = again(rider).unwrap_or_else(Some) else {
            continue;
        };
        let why = format!(
            "its train waited on a run said in another checkout with it aboard, and asked \
             of again before the cut it no longer merges: {why}"
        );
        let _ = fall(root, &rider.head, &why, Fell::of(known));
        held.push(&rider.head);
    }
    if *owed != before {
        keep(root, owed);
    }
    let cut = takes.iter().filter(|rider| !held.contains(&&rider.head));
    cut.cloned().collect()
}
