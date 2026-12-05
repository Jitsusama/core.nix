//! The hour as cadence's card counts it, from every pain kept.

use super::heard::Heard;
use super::{DAY_MS, HOUR_MS, Hour, stalled};
use std::collections::BTreeMap;

/// How many of `pains` went to each cell, by its address: one sent to no
/// cell counts for none.
fn by_cell<'a>(pains: impl Iterator<Item = &'a Heard>) -> BTreeMap<String, usize> {
    let mut count = BTreeMap::new();
    for to in pains.filter_map(|pain| pain.to.clone()) {
        *count.entry(to).or_default() += 1;
    }
    count
}

/// The hour as cadence's card says it. A pain said in the void counts in
/// none: no cell was asked of it. One not yet fixed counts however old,
/// until its fix or its owner's word closes it; one sent past a day that nobody took up,
/// whose question's thread was never seen, counts as lost rather than
/// open. One closed, by its fix or by its owner's word it was none,
/// counts with the day it closed in, however old. The keeper is sent no
/// note of a pain an owner was sent, so the hour counts, for the card,
/// which cells its pains went to, and which were sent one over an hour
/// ago that is still open.
pub(super) fn hour_of(kept: &[Heard], at: i64) -> Hour {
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
    let worst = standing.iter().filter(open).max_by_key(|h| (h.hits, h.at));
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
        taken: standing
            .iter()
            .filter(|h| !h.closed() && h.taken_by.is_some())
            .count(),
        closed: said.iter().filter(closed_today).count(),
        sent_to: by_cell(said.iter().copied().filter(|h| in_hour(h.at))),
        unanswered: by_cell(
            standing
                .iter()
                .filter(open)
                .copied()
                .filter(|h| h.routed_at.is_some_and(|sent| sent < at - HOUR_MS)),
        ),
        troubles: Vec::new(),
        cellless_since: None,
        hubless_since: None,
        hubless: None,
        unclosed: None,
        unkept: None,
    }
}
