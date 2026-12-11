//! A machine's day: the tally its lends are counted in as a file keeps
//! it, and what one more request is weighed against, for the machine
//! itself and for a room beside it.

use std::collections::BTreeMap;
use std::io;
use std::path::Path;

use super::refusal::{Refusal, refused};
use super::spend::dollars;
use super::{BESIDE_PART, Limits, Tally, plain_file};

/// Counts one more request in `machine`'s `tally` of the day, and what
/// it reserves, or refuses it where that would pass its `limits`.
pub(super) fn within_its_day(
    machine: &str,
    limits: Limits,
    tally: &mut Tally,
) -> Result<(), Refusal> {
    if tally.requests >= limits.requests {
        return Err(refused(
            429,
            format!("{machine} has made its {} requests today", limits.requests),
        ));
    }
    if let Some(spending) = limits.spending {
        if tally.spent.saturating_add(spending.reserved) > spending.most {
            return Err(refused(
                429,
                format!(
                    "{machine} has spent ${} of its ${} today, too little left for \
                     this request's most, ${}",
                    dollars(tally.spent),
                    dollars(spending.most),
                    dollars(spending.reserved)
                ),
            ));
        }
        tally.spent += spending.reserved;
    }
    tally.requests += 1;
    Ok(())
}

/// Why `machine` lends `sibling`, a room beside it, no more of its
/// hand for now, where one more request, or what this one reserves,
/// would take its day's `tally` past one part in [`BESIDE_PART`] of
/// what its `limits` let it make or spend: the request is weighed
/// with what the day holds, so the rest stays whole for `machine`'s
/// own sessions. For now and not for the day, since what a day holds
/// falls as its lends settle or are given back.
pub(super) fn kept_from_beside(
    machine: &str,
    sibling: &str,
    limits: Limits,
    tally: &Tally,
) -> Option<String> {
    let passes = |used: u64, most: u64| used.saturating_mul(BESIDE_PART) > most;
    let lends = format!("would pass the one part in {BESIDE_PART} it lends the rooms beside it");
    if passes(tally.requests.saturating_add(1), limits.requests) {
        return Some(format!(
            "{machine} lends {sibling}, a room beside it, no more for now: {} of its {} \
             requests a day are made, and one more {lends}",
            tally.requests, limits.requests
        ));
    }
    let spending = limits.spending?;
    passes(tally.spent.saturating_add(spending.reserved), spending.most).then(|| {
        format!(
            "{machine} lends {sibling}, a room beside it, no more for now: ${} of its ${} a \
             day is spent or held, and this request at its most {lends}",
            dollars(tally.spent),
            dollars(spending.most)
        )
    })
}

/// A day's tally by machine, as `file` keeps it; none where there is no
/// file yet.
pub(super) fn kept(file: &Path) -> Result<BTreeMap<String, u64>, Refusal> {
    let unread = |why: String| refused(503, format!("the day's tally can't be read: {why}"));
    match plain_file::read(file) {
        Ok(text) => serde_json::from_slice(&text).map_err(|error| unread(error.to_string())),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(BTreeMap::new()),
        Err(error) => Err(unread(error.to_string())),
    }
}
