//! Telling the cell whose closing didn't hold. A pain he says again goes
//! to its own owner, as every pain does. The cell the pain told mended
//! had gone to was only counted, in the hour's `again_of`: it learnt
//! that its fix hadn't held from cadence's card, if it read one, and the
//! hour asks no one of that row (round 000591, F16). So as such a pain
//! goes to its owner, that cell is told too, once, where it is another.
//!
//! It is told what the owner is: his words, when and where. A pain the
//! keeper may not hear is told to no one here, as it counts in nothing
//! said again. No cell is told that takes no other's pain: one that has
//! ended, one kept apart, the person's own window, and one the routes
//! say never to send to. The closer is told at the address its cell has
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
use super::{Ears, FRESH_MS, SEND_TRIES, Sent, keep};
use std::collections::BTreeMap;
use std::path::Path;

/// Whether a cell at `address` may be told another's pain: a live one is
/// there, none live there is the person's own window, where it would
/// start a turn at his prompt, and the routes don't keep it apart.
fn takes(address: &str, cells: &BTreeMap<String, Cell>, routes: &Routes) -> bool {
    let mut live = cells
        .values()
        .filter(|cell| cell.live && cell.address.eq_ignore_ascii_case(address))
        .peekable();
    live.peek().is_some() && live.all(|cell| !cell.his_own) && !routes.keeps_apart(address)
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
/// went to `owner`.
fn word(
    pain: &Heard,
    earlier: &Heard,
    owner: &str,
    cells: &BTreeMap<String, Cell>,
    offset_s: i64,
) -> String {
    // A landing's commit is said as it is kept; an owner's own account
    // of a fix is another's words, quoted on to no one.
    let closed = match earlier.closed_by.as_deref() {
        Some(commit) if commit.bytes().all(|b| b.is_ascii_hexdigit()) => {
            format!("by the landing {commit}")
        }
        Some(_) => "by a landing".to_owned(),
        None => "by its owner's word that it was fixed".to_owned(),
    };
    let owner = route::flat(owner);
    format!(
        "Joel said again a pain that went to you and was told mended, as pain-points hear \
         heard it: its closing didn't hold. The earlier one, of {}, was closed {closed}. \
         What he said now went to {owner}, which answers it. Say to {owner} what the fix \
         missed, or take the pain up by answering this; nothing else is asked of you.\n\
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
/// the hour's count has it. Each is told once: a send that failed is
/// tried again on a later run, [`SEND_TRIES`] times at most, and one
/// that ran past its limit may have gone, so it isn't said twice.
pub(super) fn tell(
    ears: &Ears,
    (routes, cells, renamed): (&Routes, &BTreeMap<String, Cell>, &BTreeMap<String, String>),
    kept: &mut [Heard],
    told: Told<'_>,
    send: &mut dyn FnMut(&str, &str) -> Sent,
    heard_at: &Path,
) {
    if !routes.sends() {
        return;
    }
    let owed = |pain: &Heard| {
        let owner = pain.to.as_deref()?;
        let fresh = pain.routed_at.is_some_and(|at| at >= ears.at - FRESH_MS);
        if !fresh || pain.closed() || pain.closer_told.is_some() || pain.closer_tries >= SEND_TRIES
        {
            return None;
        }
        let earlier = again::fell(pain, kept, told)?;
        let closer = now_of(earlier.to.as_deref()?, cells, renamed)?;
        let its_own = closer.eq_ignore_ascii_case(route::now_at(owner, renamed));
        if its_own || !takes(&closer, cells, routes) {
            return None;
        }
        let word = word(pain, earlier, owner, cells, ears.offset_s);
        Some((closer, word))
    };
    let waiting: Vec<(usize, String, String)> = kept
        .iter()
        .enumerate()
        .filter_map(|(n, pain)| owed(pain).map(|(closer, word)| (n, closer, word)))
        .collect();
    for (n, closer, word) in waiting {
        match send(&closer, &word) {
            Sent::Went | Sent::Late => kept[n].closer_told = Some(closer),
            Sent::Failed => kept[n].closer_tries += 1,
            // Not tried, so its tries stand for the next run.
            Sent::Held | Sent::OutOfTime | Sent::Unstarted => {}
        }
        let _ = keep(heard_at, kept);
    }
}
