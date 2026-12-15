//! Spend-watch's collection, held back from the places once its watch
//! has stopped. The collection bears no stamp of its pass, since it is
//! written only when its text differs, so one a stopped watch left
//! behind read as today for as long as the file lay there. What says
//! the watch runs is the heartbeat its status bears, written beside
//! the collection each half minute while a pass worked within eleven
//! (spend-watch's guide, Rent): where a status is there and doesn't
//! read, or its heartbeat is too old or too far ahead of this daemon's
//! clock, the collection is not shown, and every place says of it what
//! it says of one not written.
//!
//! A collection with no status beside it at all is shown: a running
//! watch writes both in the one folder, so that is no state it leaves,
//! and it is how every case that lays a collection by hand lays it.
//! Holding those back would have each such case keep a clock fresh for
//! as long as it runs.

use std::time::Duration;

use serde_json::Value;

/// How long a heartbeat may be silent and the watch still be taken as
/// running: four of its half minutes, the allowance the shell gives it.
const SILENT_MS: i64 = 2 * 60 * 1000;

/// How far ahead of this daemon's clock a heartbeat may be stamped and
/// still be current, the watch's own allowance for a clock.
const AHEAD_MS: i64 = 5 * 60 * 1000;

/// Whether `status` bears a heartbeat that says the watch runs at
/// `now_ms`: seconds on the wall's clock since the epoch, as the watch
/// writes them.
#[must_use]
pub fn current(status: Option<&Value>, now_ms: i64) -> bool {
    let beat = || {
        let secs = status?["heartbeat"].as_f64()?;
        let beat = Duration::try_from_secs_f64(secs).ok()?;
        i64::try_from(beat.as_millis()).ok()
    };
    let silent = beat().and_then(|beat| now_ms.checked_sub(beat));
    silent.is_some_and(|silent| (-AHEAD_MS..=SILENT_MS).contains(&silent))
}

/// The collection and the status as each was last read from its file.
#[derive(Debug, Default)]
pub struct Watch {
    collection: Option<Value>,
    status: Option<Value>,
    /// Whether a status file was there as it was last read.
    there: bool,
    /// Whether the collection was read again since it was last shown.
    read: bool,
    /// Whether the watch had stopped as the collection was last shown
    /// or held back: this alone, never what stands shown, says a wake
    /// has nothing to do, so a collection put there by another hand,
    /// as a case's is, is left as it stands.
    stopped: bool,
}

impl Watch {
    /// Holds the collection as its file reads now.
    pub fn collected(&mut self, collection: Option<Value>) {
        self.collection = collection;
        self.read = true;
    }

    /// Holds the status as its file reads now, and whether a file is
    /// `there` at all: one there that doesn't read is no heartbeat.
    pub fn beat(&mut self, status: Option<Value>, there: bool) {
        self.status = status;
        self.there = there;
    }

    /// Puts in `shown` the collection, or none where its watch has
    /// stopped by `now_ms`, saying whether that reads otherwise than
    /// what stood there. The two are compared whole only where the
    /// file was read again or the watch stopped or ran again, so a
    /// wake that moved neither costs nothing.
    pub fn show(&mut self, shown: &mut Option<Value>, now_ms: i64) -> bool {
        let stopped = self.there && !current(self.status.as_ref(), now_ms);
        let read = std::mem::take(&mut self.read);
        if !read && stopped == self.stopped {
            return false;
        }
        self.stopped = stopped;
        let now = self.collection.as_ref().filter(|_| !stopped);
        if shown.as_ref() == now {
            return false;
        }
        *shown = now.cloned();
        true
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    const NOON: i64 = 1_797_249_600_000;

    #[test]
    fn a_heartbeat_is_current_only_near_this_daemons_clock() {
        let beat = |secs: f64| json!({"heartbeat": secs, "rows": []});
        let at = |status: Value| current(Some(&status), NOON);
        assert_eq!(
            [
                at(beat(1_797_249_600.25)),
                at(beat(1_797_249_480.5)),
                at(beat(1_797_249_479.0)),
                at(beat(1_797_249_900.0)),
                at(beat(1_797_249_901.0)),
                at(beat(-1.0)),
                at(json!({"heartbeat": "now"})),
                at(json!({"rows": []})),
                current(None, NOON),
            ],
            [true, true, false, true, false, false, false, false, false],
            "one of now, and one two minutes old, say the watch runs; one older doesn't, \
             nor one over five minutes ahead, nor one that is no time, nor no status"
        );
    }

    #[test]
    fn the_collection_is_shown_only_while_its_watch_runs() {
        let mut watch = Watch::default();
        let mut shown = None;
        let day = json!({"agentsToday": "$4"});
        watch.collected(Some(day.clone()));
        assert!(
            watch.show(&mut shown, NOON) && shown.as_ref() == Some(&day),
            "a collection with no status beside it is shown, as one laid by hand is"
        );
        watch.beat(None, true);
        assert!(
            watch.show(&mut shown, NOON) && shown.is_none(),
            "a status there that doesn't read is no heartbeat, and vouches for nothing"
        );
        watch.beat(Some(json!({"heartbeat": NOON / 1000})), true);
        assert!(
            watch.show(&mut shown, NOON) && shown.as_ref() == Some(&day),
            "its heartbeat current, the collection is shown"
        );
        assert!(
            !watch.show(&mut shown, NOON + 60_000),
            "and nothing moves while both stand"
        );
        let more = json!({"agentsToday": "$5"});
        watch.collected(Some(more.clone()));
        assert!(
            watch.show(&mut shown, NOON + 60_000) && shown.as_ref() == Some(&more),
            "a pass that writes it again is shown"
        );
        assert!(
            watch.show(&mut shown, NOON + 121_000) && shown.is_none(),
            "the heartbeat two minutes silent, the watch has stopped: what it left is no \
             reading of today"
        );
        assert!(!watch.show(&mut shown, NOON + 180_000), "said once");
        watch.beat(Some(json!({"heartbeat": NOON / 1000 + 180})), true);
        assert!(
            watch.show(&mut shown, NOON + 181_000) && shown.as_ref() == Some(&more),
            "and shown again as the watch runs again"
        );
        // A collection put there by another hand is left as it stands.
        let (mut idle, mut laid) = (Watch::default(), Some(day.clone()));
        assert!(
            !idle.show(&mut laid, NOON) && laid == Some(day),
            "a watch that has read no file moves nothing"
        );
    }
}
