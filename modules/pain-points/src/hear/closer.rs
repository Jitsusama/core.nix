//! Telling the cell whose closing didn't hold. A pain he says again goes
//! to its own owner, as every pain does. The cell the pain told mended
//! had gone to was only counted, in the hour's `again_of`: it learnt
//! that its fix hadn't held from cadence's card, if it read one, and the
//! hour asks no one of that row (round 000591, F16). So as such a pain
//! goes to its owner, that cell is told too, once, where it is another.
//!
//! It is told what the owner is: his words, when and where. A pain the
//! keeper may not hear is told to no one here, as it counts in nothing
//! said again, and so is one he said to the void. No cell is told that
//! takes no other's pain: one that has ended, one kept apart, the
//! person's own window, and one the routes say never to send to. Nor
//! are the fallback and the ledgers' keeper, which are sent the pains no
//! owner has and would be given a turn for one an owner answers. A
//! closer is told once of a closing, however many pains say it again:
//! each asked it a question of its own (round 20261216T044800, F2, F7).
//!
//! Its word joins no pain's thread (landed.rs), though it names the pain
//! and goes as the listener's own: the closer's answer to it took the
//! pain from its owner, and one saying where the earlier fix merged
//! closed the pain by the landing that hadn't held (the same round, F15,
//! F20). The closer is told at the address its cell has
//! now, and not at all where the address the pain went to is another
//! cell's since: found by the address the pain kept, a cell that took
//! that address over was sent his words of a pain it never held, and one
//! that left it was told nothing (round 20261216T044800, F8).
//!
//! Still wrong, each a cell not told: a pain a ledger line carries goes
//! to no owner, so its closer is told nothing; and the closer is the
//! cell the earlier pain went to, as `again_of` names it, which may have
//! passed it on to the one that fixed it.

use super::again::{self, Told};
use super::heard::Heard;
use super::route::{self, Cell, Routes};
use super::{Ears, FRESH_MS, SEND_TRIES, Sent, keep, landed};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// How the closer's word opens, by which it is known among the
/// listener's own messages.
const OPENS: &str = "Joel said again a pain that went to you and was told mended";

/// Whether `text` is the closer's word, told by its first line alone,
/// which the listener wrote; the line after quotes his words, which may
/// say anything, those words too.
pub(super) fn is_word(text: &str) -> bool {
    text.lines()
        .next()
        .is_some_and(|first| first.starts_with(OPENS))
}

/// Whether a cell at `address` may be told another's pain: a live one is
/// there, none live there is the person's own window, where it would
/// start a turn at his prompt, the routes don't keep it apart, and it
/// is neither the fallback nor the ledgers' keeper, each sent the pains
/// no owner has.
fn takes(address: &str, cells: &BTreeMap<String, Cell>, routes: &Routes) -> bool {
    let mut live = cells
        .values()
        .filter(|cell| cell.live && cell.address.eq_ignore_ascii_case(address))
        .peekable();
    let keeps = [&routes.fallback, &routes.ledgers]
        .into_iter()
        .flatten()
        .any(|keeper| keeper.eq_ignore_ascii_case(address));
    live.peek().is_some()
        && live.all(|cell| !cell.his_own)
        && !routes.keeps_apart(address)
        && !keeps
}

/// The address now of the cell a pain went `to`, as `renamed` gives it,
/// or none where that address is one a cell has now and another went by
/// before: nothing kept says which of the two the pain went to.
fn now_of(
    to: &str,
    cells: &BTreeMap<String, Cell>,
    renamed: &BTreeMap<String, String>,
) -> Option<String> {
    let now = route::now_at(to, renamed);
    let left_by_another = cells.values().any(|cell| {
        !cell.address.eq_ignore_ascii_case(now)
            && cell.before.iter().any(|was| was.eq_ignore_ascii_case(now))
    });
    (!left_by_another).then(|| now.to_owned())
}

/// What the closer is told of `pain`, which says `earlier` again and
/// went to `owner`, named by the address it has now.
pub(super) fn word(
    pain: &Heard,
    earlier: &Heard,
    owner: &str,
    cells: &BTreeMap<String, Cell>,
    offset_s: i64,
) -> String {
    // A landing's commit is said as it is kept; an owner's own account
    // of a fix is another's words, quoted on to no one.
    let closed = match earlier.closed_by.as_deref() {
        Some(commit) if landed::commit_like(commit) => format!("by the landing {commit}"),
        Some(_) => "by a landing".to_owned(),
        None => "by its owner's word that it was fixed".to_owned(),
    };
    let owner = route::flat(owner);
    format!(
        "{OPENS}, as pain-points hear heard it: its closing didn't hold. The earlier one, \
         of {}, was closed {closed}. What he said now went to {owner}, which answers it. \
         Say to {owner} what the fix missed; nothing else is asked of you.\n\
         1. {}, {}, {}: {}.",
        route::when(earlier, offset_s),
        route::when(pain, offset_s),
        route::place(pain, cells),
        pain.kinds.join(", "),
        route::quoted(&pain.words)
    )
}

/// Tells the cell whose closing didn't hold, of each pain of `kept` sent
/// to its owner within [`FRESH_MS`] that says again one told mended: the
/// cell that one went to, where it is another than the pain's own and
/// takes another's pain. `told` says which pains the keeper may hear, as
/// the hour's count has it. Each is told once, and a closer once of each
/// closing: a send that failed is tried again on a later run,
/// [`SEND_TRIES`] times at most, and one that ran past its limit may
/// have gone, so it isn't said twice. Says how many it gave up telling
/// on this run, their last try spent, where any.
pub(super) fn tell(
    ears: &Ears,
    (routes, cells, renamed): (&Routes, &BTreeMap<String, Cell>, &BTreeMap<String, String>),
    kept: &mut [Heard],
    told: Told<'_>,
    send: &mut dyn FnMut(&str, &str) -> Sent,
    heard_at: &Path,
) -> Option<String> {
    if !routes.sends() {
        return None;
    }
    // Whether `closer` was told already that `earlier`'s closing didn't
    // hold, by another pain saying it again, at whatever address it had.
    let told_already = |pain: &Heard, earlier: &Heard, closer: &str| {
        kept.iter().any(|other| {
            other.key != pain.key
                && other
                    .closer_told
                    .as_deref()
                    .is_some_and(|at| route::now_at(at, renamed).eq_ignore_ascii_case(closer))
                && again::fell(other, kept, told).is_some_and(|fallen| fallen.key == earlier.key)
        })
    };
    let owed = |pain: &Heard| {
        let owner = pain.to.as_deref()?;
        let fresh = pain.routed_at.is_some_and(|at| at >= ears.at - FRESH_MS);
        if !fresh || pain.closed() || pain.closer_told.is_some() || pain.closer_tries >= SEND_TRIES
        {
            return None;
        }
        let earlier = again::fell(pain, kept, told)?;
        let closer = now_of(earlier.to.as_deref()?, cells, renamed)?;
        let owner = route::now_at(owner, renamed);
        let its_own = closer.eq_ignore_ascii_case(owner);
        if its_own || !takes(&closer, cells, routes) || told_already(pain, earlier, &closer) {
            return None;
        }
        let word = word(pain, earlier, owner, cells, ears.offset_s);
        Some((closer, earlier.key.clone(), word))
    };
    // The first pain kept that says a closing again tells its closer on
    // this run; the others saying it wait on how that send comes out.
    let mut closings = BTreeSet::new();
    let waiting: Vec<(usize, String, String)> = kept
        .iter()
        .enumerate()
        .filter_map(|(n, pain)| owed(pain).map(|owed| (n, owed)))
        .filter(|(_, (closer, fallen, _))| closings.insert((closer.to_uppercase(), fallen.clone())))
        .map(|(n, (closer, _, word))| (n, closer, word))
        .collect();
    let mut gave_up = 0;
    for (n, closer, word) in waiting {
        match send(&closer, &word) {
            Sent::Went | Sent::Late => kept[n].closer_told = Some(closer),
            Sent::Failed => {
                kept[n].closer_tries += 1;
                gave_up += usize::from(kept[n].closer_tries >= SEND_TRIES);
            }
            // Not tried, so its tries stand for the next run.
            Sent::Held | Sent::OutOfTime | Sent::Unstarted => {}
        }
        let _ = keep(heard_at, kept);
    }
    (gave_up > 0).then(|| {
        format!(
            "gave up telling {gave_up} cells their closing didn't hold, as the node never took \
             it after {SEND_TRIES} sends each"
        )
    })
}
