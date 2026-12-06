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
//!
//! Two riders asked stay owed. One whose rounds can't be read, as a
//! round files what it found while the rider is aboard, is left out
//! of the cut and asked at the next: fallen, its head was barred from
//! the train for a file read as it was written. It waits so as long
//! as a rider waits for GitHub's answer (`UNREAD_FOR`) and then
//! falls, told what couldn't be read. And one a finding holds is let
//! go once it is off the train: a fall that leaves no trace leaves
//! it aboard, and a train started again asks of it once more.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use super::{Fell, Merging, Rider, fall, riders};
use crate::earlier::critical::Aboard;

/// Why a rider no longer merges, asked again before a cut that follows
/// a yield.
pub(super) type Again<'a> = dyn Fn(&Merging) -> Aboard + 'a;

/// How long a rider whose rounds can't be read waits aboard for them
/// to read before it falls: as long as one waits for GitHub's answer.
const UNREAD_FOR: u64 = super::UNTAKEN_FOR;

/// What a train owes its riders: the heads owed an ask, and since
/// when what a round kept for each of them couldn't be read.
#[derive(Default)]
pub(super) struct Owed {
    heads: BTreeSet<String>,
    unread: BTreeMap<String, u64>,
}

impl Owed {
    /// Whether a rider waits aboard for its rounds to read, left out
    /// of each cut meanwhile.
    pub(super) fn waits_unread(&self) -> bool {
        !self.unread.is_empty()
    }

    /// Owe the rider at `head` nothing more.
    fn lets_go(&mut self, head: &str) {
        self.heads.remove(head);
        self.unread.remove(head);
    }
}

/// What a ride says as it begins of the review rounds under `rounds`,
/// which it asks of a rider again by: the folder, and that it isn't
/// there where it isn't. The train's unit reads the folder its own
/// environment names, and one that isn't there holds no rider, so a
/// log that said nothing read alike whether its riders were clear or
/// it had looked nowhere.
pub(super) fn asks_by(rounds: &Path) -> String {
    let there = if rounds.is_dir() {
        ""
    } else {
        ", which isn't there now, so no round holds a rider: its unit reads the folder \
         its own environment names"
    };
    format!(
        "the train asks of a rider again by the review rounds at {}{there}",
        rounds.display()
    )
}

/// Why `rider`, pull request `slug`'s by the number its turn holds, no
/// longer merges, as `ready` asked before it boarded: a critical finding
/// nobody decided stands for it among the rounds kept under `rounds`,
/// filed since. A record of its change that can't be read is the
/// error, which holds it out of a cut and fells it only once that has
/// lasted (`asked`). What else can't be read there holds nothing, as
/// at `ready`, and is said in the train's log, as a folder that isn't
/// there is.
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
/// finding holds. So too where it holds what the train never wrote: it
/// writes each head whole on a line of its own and takes the file away
/// rather than leave it empty, so one that is empty, ends in no new
/// line or holds a line that is no head lost its words, as a rename
/// that outlived a crash without them does.
fn kept(root: &Path, aboard: &[Rider]) -> BTreeSet<String> {
    let head = |line: &str| line.len() == 40 && line.bytes().all(|byte| byte.is_ascii_hexdigit());
    // No file is no rider owed: the train takes it away once it has
    // asked of each, and writes none until it yields.
    match fs::read_to_string(file(root)) {
        Ok(kept) if kept.ends_with('\n') && kept.lines().all(head) => {
            kept.lines().map(str::to_owned).collect()
        }
        Err(unread) if unread.kind() == ErrorKind::NotFound => BTreeSet::new(),
        _ => aboard.iter().map(|rider| rider.head.clone()).collect(),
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
pub(super) fn owes(root: &Path, owed: &mut Owed) {
    let aboard = riders(root);
    let before = kept(root, &aboard);
    owed.heads
        .extend(aboard.into_iter().map(|rider| rider.head));
    if owed.heads != before {
        keep(root, &owed.heads);
    }
}

/// Those of `takes` the train under `root` still cuts, once each rider
/// it owes an ask, in `owed` or kept from a train before it, is asked
/// `again` at `now` what `ready` asked before it boarded. Of `known`,
/// the riders the turn knows, each one owed is asked, those this cut
/// leaves out too: each waited as long. One nothing holds is owed
/// nothing more. One held falls, told why, and is owed nothing more
/// once it is off the train. One whose rounds can't be read is left
/// out of this cut, still owed, and falls once that has lasted
/// `UNREAD_FOR`. A rider the turn doesn't know stays owed.
pub(super) fn asked(
    root: &Path,
    (known, takes): (&[Merging], &[Merging]),
    owed: &mut Owed,
    now: u64,
    again: &Again,
) -> Vec<Merging> {
    let aboard = riders(root);
    let before = kept(root, &aboard);
    owed.heads.extend(before.iter().cloned());
    let rides = |head: &String| aboard.iter().any(|rider| rider.head == *head);
    owed.heads.retain(rides);
    // A stand-in for the red: a rider that left keeps its wait.
    let waited = "its train waited on a run said in another checkout with it aboard, and";
    let mut uncut = Vec::new();
    for rider in known {
        if !owed.heads.contains(&rider.head) {
            continue;
        }
        let why = match again(rider) {
            Ok(None) => {
                owed.lets_go(&rider.head);
                continue;
            }
            Ok(Some(why)) => {
                format!("{waited} asked of again before the cut it no longer merges: {why}")
            }
            Err(why) => {
                uncut.push(&rider.head);
                let since = *owed.unread.entry(rider.head.clone()).or_insert(now);
                if now.saturating_sub(since) < UNREAD_FOR {
                    say!(
                        "merge-net: {} stays aboard, out of this cut and still owed its \
                         ask, as what a review round kept for it can't be read: {why}",
                        crate::short(&rider.head)
                    );
                    continue;
                }
                format!(
                    "{waited} what a review round kept for it couldn't be read for {} \
                     minutes, so nothing says whether a critical finding stands for it: \
                     {why}",
                    UNREAD_FOR / 60
                )
            }
        };
        let _ = fall(root, &rider.head, &why, Fell::of(known));
        // A fall that left no trace leaves its rider aboard, known to
        // this ride alone: it stays owed, so a train started again asks.
        if super::rider_at(root, &rider.head).is_none() {
            owed.lets_go(&rider.head);
        }
        uncut.push(&rider.head);
    }
    if owed.heads != before {
        keep(root, &owed.heads);
    }
    let cut = takes.iter().filter(|rider| !uncut.contains(&&rider.head));
    cut.cloned().collect()
}
