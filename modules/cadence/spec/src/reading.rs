//! When a place's headline was read and until when that reading
//! stands, served as a record of kind `read` beside the headline, so
//! what judges by a headline can tell one this daemon stopped renewing
//! from a reading of now by its own clock.

use std::time::{Duration, SystemTime};

use ready_rows::kept::Kept;
use serde_json::{Value, json};

use super::{Made, PLACES, Place, Took, last_rows, took};

/// What a renewal may take over the fresh time and the deadlines, which
/// count none of it: the part of a second `made` drops, the poll that
/// sees a read ended and the least its output is waited for, at each
/// place, the stopping of what a read started, and the handing over.
/// Those come to a second or so (round 000389, F1); the rest is for a
/// machine too busy to wake the loop on time, which is when a reader
/// calling a well daemon hung is least wanted.
const OVER: Duration = Duration::from_secs(10);

/// The record saying when `place`'s reading was taken and until when it
/// stands, in whole seconds of the clock on the wall since the epoch:
/// `made`, the second its read began, and `until`, its fresh time,
/// every place's deadline and [`OVER`] on, since the places are read
/// one after the other and the read that renews it may wait out
/// another's. Past `until` by a reader's own clock the headline beside
/// it is no reading of now: this daemon hung, or the machine slept and
/// it hasn't looked yet. A reader takes one whose `made` is ahead of
/// its own clock as no reading either: a clock set back leaves both
/// seconds ahead, and a daemon that then hangs would be trusted for as
/// long as the clock went back. A clock behind the epoch has no second
/// to say, so both are nought, which reads as long over.
pub(super) fn reading(place: &Place, at: SystemTime) -> Value {
    let late: Duration = PLACES.iter().map(|place| place.deadline).sum();
    let stands = (place.fresh + late + OVER).as_secs();
    let made = at.duration_since(SystemTime::UNIX_EPOCH).ok();
    let made = made.map(|since| since.as_secs());
    let until = made.map_or(0, |made| made.saturating_add(stands));
    let key = format!("read:{}", place.name);
    json!({"key": key, "kind": "read",
        "read": {"key": key, "place": place.name, "made": made.unwrap_or(0), "until": until}})
}

/// Serves `place`'s reading, taken at `at`, beside the headline `kept`
/// holds and the rows as they stand, answering whether that moved
/// what's served; nothing where the headline says it is unread, or
/// there is none. A headline read keeps the last reading beside it as
/// it is taken ([`took`]), and this puts the new one in its place, so
/// one that isn't unread is never held without a reading.
fn stamped(kept: &mut Kept, place: &Place, at: SystemTime) -> bool {
    let head = kept.all().find(|record| record["kind"] == "head");
    let Some(head) = head.filter(|head| head["head"]["unread"] != true).cloned() else {
        return false;
    };
    let rows = last_rows(kept);
    !kept.take(rows, vec![head, reading(place, at)]).is_empty()
}

/// Takes into `kept` what a read of `place`, begun at `at`, made, and
/// serves its reading beside a headline read, saying what the read
/// came to: it moved what's served where the rows, the headline or the
/// second of the reading did. The reading bears the moment the read
/// began, as the rows' age does, and not one taken after it: a stamp
/// from the read's end would stand a read's length longer than said.
pub(super) fn served(
    kept: &mut Kept,
    made: Option<Made>,
    unread: impl FnOnce() -> Option<Value>,
    place: &Place,
    at: SystemTime,
) -> Took {
    let stopped = made.is_none();
    let headed = took(kept, made, unread, place.heads_rows);
    let renewed = stamped(kept, place, at);
    Took {
        moved: headed || renewed,
        stopped,
    }
}
