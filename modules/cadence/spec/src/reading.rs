//! When a place's headline was read and until when that reading
//! stands, served as a record of kind `read` beside the headline, so
//! what judges by a headline can tell one this daemon stopped renewing
//! from a reading of now by its own clock.

use std::time::{Duration, SystemTime};

use ready_rows::kept::Kept;
use serde_json::{Value, json};

use super::{PLACES, Place, last_rows};

/// The record saying when `place`'s reading was taken and until when it
/// stands, in whole seconds of the clock on the wall since the epoch:
/// `made`, the second its read began, and `until`, its fresh time and
/// every place's deadline on, since the places are read one after the
/// other and the read that renews it may wait out another's. Past
/// `until` by a reader's own clock the headline beside it is no reading
/// of now: this daemon hung, or the machine slept and it hasn't looked
/// yet. A clock behind the epoch has no second to say, so both are
/// nought, which reads as long over.
pub(super) fn reading(place: &Place, at: SystemTime) -> Value {
    let late: Duration = PLACES.iter().map(|place| place.deadline).sum();
    let stands = (place.fresh + late).as_secs();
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
/// there is none, since every taking of an unread headline leaves the
/// reading out and so lets it go. So a headline that isn't unread is
/// never served without its reading, by the same handing over.
pub(super) fn stamped(kept: &mut Kept, place: &Place, at: SystemTime) -> bool {
    let head = kept.all().find(|record| record["kind"] == "head");
    let Some(head) = head.filter(|head| head["head"]["unread"] != true).cloned() else {
        return false;
    };
    let rows = last_rows(kept);
    !kept.take(rows, vec![head, reading(place, at)]).is_empty()
}
