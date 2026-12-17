//! The hour as cadence's card counts it, from every pain kept.

use super::heard::Heard;
use super::{DAY_MS, HOUR_MS, Hour, again, stalled};
use std::collections::BTreeMap;

/// How many of `pains` went to each cell, by its address in capitals,
/// since the node and a routes file may spell one cell in two cases: one
/// sent to no cell counts for none.
fn by_cell<'a>(pains: impl Iterator<Item = &'a Heard>) -> BTreeMap<String, usize> {
    let mut count = BTreeMap::new();
    for to in pains.filter_map(|pain| pain.to.as_deref()) {
        *count.entry(to.to_uppercase()).or_default() += 1;
    }
    count
}

/// `hour` with each cell it counts by under the address it has now:
/// `renamed` gives it by each address a live cell went by before
/// (route.rs), in capitals. A pain keeps the address it was sent to, so
/// a cell that changed its address since would be named on the card by
/// one nobody answers at, and twice once it was sent another.
pub(super) fn at_addresses_now(mut hour: Hour, renamed: &BTreeMap<String, String>) -> Hour {
    for count in [&mut hour.sent_to, &mut hour.unanswered, &mut hour.again_of] {
        let mut now = BTreeMap::new();
        for (cell, pains) in std::mem::take(count) {
            let at = renamed.get(&cell).map_or(cell, |at| at.to_uppercase());
            *now.entry(at).or_default() += pains;
        }
        *count = now;
    }
    hour
}

/// `hour` as a run says it under routes that send nothing on a listener
/// that was set up: such routes may have lost the cells they keep apart,
/// so his words are quoted nowhere and no cell is named. Its counts
/// stay, the pains said again among them: blanked with the rest, a day
/// he repeated himself in read to cadence as a clean one (round
/// 20261216T035852, F4).
pub(super) fn hushed(mut hour: Hour) -> Hour {
    hour.worst = None;
    hour.worst_hits = 0;
    hour.again_latest = None;
    hour.again_of.clear();
    hour.sent_to.clear();
    hour.unanswered.clear();
    hour
}

/// The hour as cadence's card says it. A pain said in the void counts in
/// none: no cell was asked of it. One not yet fixed counts however old,
/// until its fix or its owner's word closes it; one sent past a day that nobody took up,
/// whose question's thread was never seen, counts as lost rather than
/// open. One closed, by its fix or by its owner's word it was none,
/// counts with the day it closed in, however old. The keeper is sent no
/// note of a pain an owner was sent, so the hour counts, for the card,
/// which cells a pain was sent to within it, and which were sent one over
/// an hour ago that nobody has taken up or closed. Those two count the
/// void's pains too, since one put to a hub's holder or the fallback is
/// seen nowhere else once sent, and such a one stays unanswered however
/// old, where another's past a day counts as lost. Neither counts a pain
/// marked as said in a cell kept apart, since the card goes to the keeper
/// and the keeper never hears of one, its cell's address included. His
/// words go on the card twice, as the worst open and as the latest said
/// again. Neither those nor the two counts by cell take a pain so marked
/// or one the run's `tellable` keeps from the keeper: the mark lags a
/// pain said while the node didn't name its session, and never comes to
/// a void one sent to a cell since kept apart, each of which the run
/// withholds from the ledger (rounds 000574 and 000587).
pub(super) fn hour_of(kept: &[Heard], at: i64, tellable: again::Told<'_>) -> Hour {
    let in_hour = |t: i64| t >= at - HOUR_MS;
    let said: Vec<&Heard> = kept.iter().filter(|h| !stalled::is(h)).collect();
    let standing: Vec<&Heard> = said
        .iter()
        .copied()
        .filter(|h| !h.carried && !h.void && (h.at >= at - DAY_MS || !h.closed()))
        .collect();
    let lost = |h: &&&Heard| {
        h.at < at - DAY_MS
            && h.to.is_some()
            && !h.closed()
            && h.taken_by.is_none()
            && h.thread.is_empty()
    };
    // One closed before runs said when counts by when it was said.
    let closed_today = |h: &&&Heard| {
        h.closed() && h.closed_at.unwrap_or(h.at) >= at - DAY_MS && !h.carried && !h.void
    };
    let open = |h: &&&Heard| !h.closed() && h.taken_by.is_none() && !lost(h);
    let unmarked = |h: &&&Heard| h.apart_at.is_none();
    let quotable = |h: &&&Heard| unmarked(h) && tellable(h);
    let unanswered = |h: &&&Heard| {
        !h.carried
            && quotable(h)
            && !h.closed()
            && h.taken_by.is_none()
            && (h.void || !lost(h))
            && h.routed_at.is_some_and(|sent| sent < at - HOUR_MS)
    };
    let worst = standing
        .iter()
        .filter(open)
        .filter(quotable)
        .max_by_key(|h| (h.hits, h.at));
    let again = again::again(kept, at, tellable);
    Hour {
        at,
        heard: said.iter().filter(|h| in_hour(h.at)).count(),
        stalled: kept
            .iter()
            .filter(|h| stalled::is(h) && in_hour(h.at))
            .count(),
        routed: kept
            .iter()
            .filter(|h| h.routed_at.is_some_and(in_hour))
            .count(),
        open: standing.iter().filter(open).count(),
        lost: standing.iter().filter(lost).count(),
        worst: worst.map(|h| h.words.clone()),
        worst_hits: worst.map_or(0, |h| h.hits),
        again: again.day,
        again_week: again.week,
        again_latest: again.latest,
        again_of: again.of,
        taken: standing
            .iter()
            .filter(|h| !h.closed() && h.taken_by.is_some())
            .count(),
        closed: said.iter().filter(closed_today).count(),
        sent_to: by_cell(
            said.iter()
                .filter(quotable)
                .copied()
                .filter(|h| h.routed_at.is_some_and(in_hour)),
        ),
        unanswered: by_cell(said.iter().filter(unanswered).copied()),
        troubles: Vec::new(),
        cellless_since: None,
        hubless_since: None,
        hubless: None,
        unclosed: None,
        unkept: None,
    }
}
