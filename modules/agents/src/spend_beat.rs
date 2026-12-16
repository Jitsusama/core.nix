//! Spend-watch's collection, held back from the places once its watch
//! has stopped. The collection is no word of whether its watch runs:
//! it is written only when its text differs, so one a stopped watch
//! left behind read as today for as long as the file lay there. What says
//! the watch runs is the status it writes beside the collection, whose
//! heartbeat moves at each write: as a pass begins, as each of its
//! steps ends half a minute after the last beat, and every half minute
//! between passes (spend-watch's guide, Rent). The status says too when
//! the watch last read every log (`logsReadAt`), which a collection of
//! 15 December said instead and so was written again at every pass:
//! the status's is the one read (`logs_read_at`), and the only one.
//!
//! The watch runs while a status with another heartbeat has landed
//! within the two minutes, counted on the machine's running time from
//! the read that heard it: a suspend stops that clock as it stops the
//! watch, so waking gives the watch as long again, and a step of the
//! wall's clock moves nothing. The shell's piece weighs every stamp
//! against the wall's clock instead, so after a step of that clock
//! the two can say otherwise until the next heartbeat. Here the stamp
//! is weighed against the wall's clock only while no heartbeat is held
//! and no look has found the status absent: such a status may have
//! lain there since before this daemon started. One that lands after
//! a look found none was written since, and counts from its read
//! whatever its stamp says. Nothing beats
//! inside a step of a pass, so one step of over two minutes reads as
//! a stop until it ends; so does a watch that is starting, until its
//! first status. A watch whose passes fail, or whose pass is still at
//! work eleven minutes after the last that worked, beats no more, and
//! is vouched for as long as it does.
//!
//! The journal is told as the watch is judged stopped and as it is
//! judged running again, once each.
//!
//! Once stopped, the collection is not shown, and the places say of
//! spend what they say of one not written. Rent is the one figure that
//! tells a collection never written, where nothing is said of rent,
//! from one that is no reading of now, where rent is unread: so what
//! the stopped watch left is still handed to rent's readers (`left`).
//!
//! A collection beside which this daemon has never read a status is
//! shown: a running watch writes both in the one folder, so that is no
//! state it leaves, and it is how every case that lays a collection by
//! hand lays it. A case that lays a status too must lay it again with
//! another heartbeat within each two minutes, stamped near the
//! machine's clock, or its collection is held back.

use std::time::{Duration, Instant};

use serde_json::Value;

/// How long no status may land and the watch still be taken as
/// running: four of its half minutes, the allowance the shell gives it.
const SILENT: Duration = Duration::from_mins(2);

/// How far ahead of this daemon's clock the first heartbeat read may
/// be stamped and still be current, the watch's own allowance for a
/// clock.
const AHEAD_MS: i64 = 5 * 60 * 1000;

/// The heartbeat `status` bears, in milliseconds on the wall's clock:
/// seconds since the epoch, as the watch writes them.
fn stamp(status: Option<&Value>) -> Option<i64> {
    let secs = status?["heartbeat"].as_f64()?;
    let beat = Duration::try_from_secs_f64(secs).ok()?;
    i64::try_from(beat.as_millis()).ok()
}

/// How old a heartbeat stamped `beat` is at `wall_ms`, where that says
/// the watch ran within its allowance: none of one older, or further
/// ahead than a clock may be.
fn age(beat: i64, wall_ms: i64) -> Option<Duration> {
    let silent = wall_ms.checked_sub(beat)?;
    let within = i64::try_from(SILENT.as_millis()).unwrap_or(i64::MAX);
    let aged = (-AHEAD_MS..=within).contains(&silent);
    aged.then(|| Duration::from_millis(u64::try_from(silent).unwrap_or(0)))
}

/// What this daemon's looks have found of the status beside the
/// collection.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
enum Found {
    /// No look yet.
    #[default]
    Unlooked,
    /// No status at any look so far.
    Absent,
    /// A status at the first look: it may have lain there since before
    /// this daemon started.
    Lain,
    /// One found at the first look and gone at a later one: nothing
    /// vouches for the collection, and the next to land was written
    /// since.
    Gone,
    /// A status after a look that found none: it was written since this
    /// daemon began to watch.
    Landed,
}

/// The collection and the status's heartbeat as each was last read
/// from its file.
#[derive(Debug, Default)]
pub struct Watch {
    collection: Option<Value>,
    /// Whether a status has ever been found beside the collection, and
    /// how: once one has, the collection is shown only while a
    /// heartbeat vouches for it. One gone vouches for nothing; one
    /// there that doesn't read is no word either way.
    found: Found,
    /// The heartbeat last read, to tell a status written again from
    /// one read again as it lay. It stands while the status is gone, so
    /// the same one put back is still no word.
    beat: Option<i64>,
    /// The moment the watch was last known to run, on the machine's
    /// running time: the read that heard another heartbeat, or the
    /// first read less the age its stamp then had.
    ran: Option<Instant>,
    /// When the watch last read every log, as the status last read
    /// says it in text: none from a watch that says it in its
    /// collection alone, or that has read no day whole yet.
    logs_read_at: Option<Value>,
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

    /// Hears the status as its file reads at `now`, the wall's clock
    /// then at `wall_ms`, and whether a file is `there` at all. One
    /// with another heartbeat than the last read was written since, so
    /// the watch runs as of this read, and so does the first to land
    /// after a look found none. The first heartbeat read of a status
    /// that may have lain there before this daemon looked is as old as
    /// its stamp says. One read again as it lay, or one there that
    /// doesn't read, is no word of the watch either way, and one gone
    /// after it was read is a watch that no longer vouches for
    /// anything.
    pub fn beat(&mut self, status: Option<&Value>, there: bool, (now, wall_ms): (Instant, i64)) {
        self.found = match (self.found, there) {
            (Found::Unlooked, false) => Found::Absent,
            (Found::Unlooked, true) => Found::Lain,
            (Found::Lain, false) => Found::Gone,
            (Found::Absent | Found::Gone, true) => Found::Landed,
            (found, _) => found,
        };
        if !there {
            self.ran = None;
            return;
        }
        // Carried by each beat between passes, so read at every one.
        if let Some(status) = status {
            let read = status.get("logsReadAt").filter(|read| read.is_string());
            self.logs_read_at = read.cloned();
        }
        let Some(beat) = stamp(status).filter(|beat| self.beat != Some(*beat)) else {
            return;
        };
        let lain = self.beat.is_none() && self.found == Found::Lain;
        self.beat = Some(beat);
        self.ran = if lain {
            age(beat, wall_ms).map(|age| now.checked_sub(age).unwrap_or(now))
        } else {
            Some(now)
        };
    }

    /// Puts in `shown` the collection, or none where its watch has
    /// stopped by `now`, saying whether that reads otherwise than what
    /// stood there. The two are compared whole only where the file was
    /// read again or the watch stopped or ran again, so a wake that
    /// moved neither costs nothing.
    pub fn show(&mut self, shown: &mut Option<Value>, now: Instant) -> bool {
        let silent = |ran: Instant| now.saturating_duration_since(ran) > SILENT;
        let known = !matches!(self.found, Found::Unlooked | Found::Absent);
        let stopped = known && self.ran.is_none_or(silent);
        let read = std::mem::take(&mut self.read);
        if !read && stopped == self.stopped {
            return false;
        }
        if stopped != self.stopped {
            let judged = if stopped {
                "has no heartbeat of the last two minutes to vouch for it, so its figures \
                 are held back"
            } else {
                "has landed a heartbeat again, so its figures are shown"
            };
            eprintln!("agents: spend-watch {judged}");
        }
        self.stopped = stopped;
        let now = self.collection.as_ref().filter(|_| !stopped);
        if shown.as_ref() == now {
            return false;
        }
        *shown = now.cloned();
        true
    }

    /// Whether a heartbeat vouches for the collection, as `show` last
    /// judged it: one beside which no status was ever read is shown
    /// and vouched for by nothing.
    #[must_use]
    pub fn vouched(&self) -> bool {
        matches!(self.found, Found::Lain | Found::Landed) && !self.stopped
    }

    /// When the watch last read every log, where its status says so in
    /// text: nothing else says it, the collection's own key gone.
    #[must_use]
    pub fn logs_read_at(&self) -> Option<&Value> {
        self.logs_read_at.as_ref()
    }

    /// The collection a stopped watch left, held back from `show`:
    /// none while the watch runs, or where there is no collection.
    /// Rent's readers take it as rent that is no reading of now.
    #[must_use]
    pub fn left(&self) -> Option<&Value> {
        self.collection.as_ref().filter(|_| self.stopped)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    /// A moment of the wall's clock, in milliseconds.
    const NOON: i64 = 1_794_312_000_000;

    /// A status as the watch writes it, its heartbeat `secs` after
    /// noon, in the fractions of a second it stamps.
    fn status(secs: f64) -> Value {
        // Exact: a count of seconds this size is well within a float.
        let noon = Duration::from_millis(u64::try_from(NOON).expect("a time")).as_secs_f64();
        json!({"v": 1, "heartbeat": noon + secs, "title": "AI spend"})
    }

    // Nothing but the status says when the watch last read every log,
    // so what the last status read says of it is what stands.
    #[test]
    fn the_last_whole_read_is_what_the_last_status_read_says_in_text() {
        let now = Instant::now();
        let saying = |stamp: Value| {
            let mut status = status(0.0);
            status["logsReadAt"] = stamp;
            Some(status)
        };
        let (first, later) = (json!("2026-11-10T12:00:00Z"), json!("2026-11-10T12:05:00Z"));
        let beats = [
            (saying(first.clone()), true),
            (None, true),
            (saying(later.clone()), false),
            (saying(json!(1_794_312_000)), true),
            (saying(later.clone()), true),
            (Some(status(30.0)), true),
        ];
        let mut watch = Watch::default();
        let read = beats.map(|(status, there)| {
            watch.beat(status.as_ref(), there, (now, NOON));
            watch.logs_read_at().cloned()
        });
        assert_eq!(
            read,
            [
                Some(first.clone()),
                Some(first.clone()),
                Some(first),
                None,
                Some(later),
                None
            ],
            "kept while no status is read or none is there; a number is no moment said; \
             and a status that says none takes back the last"
        );
    }

    #[test]
    fn the_first_heartbeat_read_is_as_old_as_its_stamp_says() {
        let started = Instant::now() + Duration::from_hours(1);
        let shown_at = |secs: f64, later: u64| {
            let (mut watch, mut shown) = (Watch::default(), None);
            watch.collected(Some(json!({"agentsToday": "$4"})));
            watch.beat(Some(&status(secs)), true, (started, NOON));
            let _ = watch.show(&mut shown, started + Duration::from_secs(later));
            shown.is_some()
        };
        assert_eq!(
            [
                shown_at(0.0, 0),
                shown_at(0.0, 120),
                shown_at(0.0, 121),
                shown_at(-90.0, 30),
                shown_at(-90.0, 31),
                shown_at(-120.0, 0),
                shown_at(-120.5, 0),
                shown_at(300.0, 120),
                shown_at(300.5, 0),
            ],
            [true, true, false, true, false, true, false, true, false],
            "a stamp of now is good for the two minutes and not a second more; one a \
             minute and a half old for the half minute left; one two minutes old is \
             current and one older isn't; one up to five minutes ahead counts from the \
             read, and one further ahead is no clock's"
        );
    }

    // A collection shown may still be vouched for by nothing: one no
    // status was ever read beside. A reader that trusts what the watch
    // left out needs to tell the two.
    #[test]
    fn a_heartbeat_vouches_only_where_a_status_was_read_and_the_watch_runs() {
        let started = Instant::now() + Duration::from_hours(1);
        let vouched = |status: Option<Value>, there: bool, later: u64| {
            let (mut watch, mut shown) = (Watch::default(), None);
            watch.collected(Some(json!({"agentsToday": "$4"})));
            watch.beat(status.as_ref(), there, (started, NOON));
            let _ = watch.show(&mut shown, started + Duration::from_secs(later));
            (shown.is_some(), watch.vouched())
        };
        assert_eq!(
            [
                (Watch::default().vouched(), false),
                vouched(None, false, 0),
                vouched(Some(status(0.0)), true, 0),
                vouched(Some(status(0.0)), true, 121),
            ],
            [(false, false), (true, false), (true, true), (false, false)],
            "none before a look; a look that found no status shows the collection and \
             vouches for nothing; a heartbeat of now vouches, and one gone silent doesn't"
        );
        let later = |first: Option<Value>, second: Option<Value>| {
            let (mut watch, mut shown) = (Watch::default(), None);
            watch.collected(Some(json!({"agentsToday": "$4"})));
            watch.beat(first.as_ref(), first.is_some(), (started, NOON));
            watch.beat(second.as_ref(), second.is_some(), (started, NOON));
            let _ = watch.show(&mut shown, started);
            watch.vouched()
        };
        assert_eq!(
            [
                later(None, Some(status(0.0))),
                later(Some(status(0.0)), None),
            ],
            [true, false],
            "a status that lands after a look found none vouches, and one gone since \
             the first look vouches for nothing"
        );
    }

    #[test]
    fn a_status_written_again_says_the_watch_runs_as_of_its_read() {
        let started = Instant::now() + Duration::from_hours(1);
        let after = |secs: u64| started + Duration::from_secs(secs);
        let day = json!({"agentsToday": "$4"});
        let (mut watch, mut shown) = (Watch::default(), None);
        watch.collected(Some(day.clone()));
        let moved = watch.show(&mut shown, started);
        assert_eq!(
            (moved, shown.as_ref()),
            (true, Some(&day)),
            "a collection beside which no status was ever read is shown, as one laid by \
             hand is"
        );
        // A status lying there since long before this daemon started.
        watch.beat(Some(&status(-900.0)), true, (started, NOON));
        let moved = watch.show(&mut shown, started);
        assert_eq!(
            (moved, shown.as_ref(), watch.left()),
            (true, None, Some(&day)),
            "what a watch stopped before this daemon started left is held back, and \
             kept for rent's readers"
        );
        // The same file read again, as a landing of its neighbour may.
        watch.beat(Some(&status(-900.0)), true, (after(1), NOON + 1_000));
        assert!(
            !watch.show(&mut shown, after(1)) && shown.is_none(),
            "a status read again as it lay is no word that the watch runs"
        );
        // A status stamped four minutes back, as a build that stamped a
        // pass as it began wrote one, the wall's clock stepped an hour on.
        watch.beat(Some(&status(-240.0)), true, (after(2), NOON + 3_600_000));
        let moved = watch.show(&mut shown, after(2));
        assert_eq!(
            (moved, shown.as_ref(), watch.left()),
            (true, Some(&day), None),
            "a status with another heartbeat was written since, whatever its stamp says \
             against the wall's clock: the watch runs as of the read"
        );
        assert!(
            !watch.show(&mut shown, after(122)) && shown.is_some(),
            "and for two minutes of the machine's running time from that read"
        );
        let moved = watch.show(&mut shown, after(123));
        assert_eq!(
            (moved, shown.as_ref()),
            (true, None),
            "no status landing within them, the watch has stopped"
        );
        assert!(!watch.show(&mut shown, after(124)), "said once");
    }

    #[test]
    fn a_status_gone_or_unread_after_one_was_read_vouches_for_nothing() {
        let started = Instant::now() + Duration::from_hours(1);
        let day = json!({"agentsToday": "$4"});
        let running = || {
            let (mut watch, mut shown) = (Watch::default(), None);
            watch.collected(Some(day.clone()));
            watch.beat(Some(&status(0.0)), true, (started, NOON));
            assert!(watch.show(&mut shown, started), "shown while it runs");
            (watch, shown)
        };
        let (mut watch, mut shown) = running();
        watch.beat(None, false, (started, NOON));
        let moved = watch.show(&mut shown, started);
        assert_eq!(
            (moved, shown.as_ref()),
            (true, None),
            "the status taken away, nothing says the watch runs: a collection is shown \
             without one only where none was ever read"
        );
        let (mut watch, mut shown) = running();
        watch.beat(None, true, (started, NOON));
        let later = started + Duration::from_mins(1);
        assert!(
            !watch.show(&mut shown, later) && shown.is_some(),
            "a status there that doesn't read takes nothing from the last heartbeat heard"
        );
        let later = started + Duration::from_secs(121);
        assert!(
            watch.show(&mut shown, later) && shown.is_none(),
            "nor adds to it: the two minutes run out as they would"
        );
        let (mut watch, mut shown) = (Watch::default(), Some(day.clone()));
        watch.beat(None, true, (started, NOON));
        watch.collected(Some(day.clone()));
        assert!(
            watch.show(&mut shown, started) && shown.is_none(),
            "and the first status read being one that doesn't read, no heartbeat was \
             ever heard"
        );
        // The stamp that then reads may have lain there as long.
        watch.beat(Some(&status(-900.0)), true, (started, NOON));
        assert!(
            !watch.show(&mut shown, started) && shown.is_none(),
            "so the first heartbeat read after it is still as old as its stamp says"
        );
        // Found at the first look with no heartbeat, then gone at a look.
        let (mut watch, mut shown) = (Watch::default(), None);
        watch.collected(Some(day.clone()));
        watch.beat(None, true, (started, NOON));
        watch.beat(None, false, (started, NOON));
        let gone = watch.show(&mut shown, started) || shown.is_some();
        watch.beat(Some(&status(-130.0)), true, (started, NOON));
        assert!(
            !gone && watch.show(&mut shown, started) && shown.is_some(),
            "one found and then gone vouches for nothing, and the next to land was \
             written since that look, so it too counts from its read"
        );
        // A look that found no status, then a slow first pass's.
        let (mut watch, mut shown) = (Watch::default(), None);
        watch.collected(Some(day.clone()));
        watch.beat(None, false, (started, NOON));
        watch.beat(Some(&status(-130.0)), true, (started, NOON));
        assert!(
            watch.show(&mut shown, started) && shown.is_some(),
            "while one that lands after a look found none was written since, and counts \
             from its read though its pass began over two minutes before"
        );
        // Taken away and put back as it lay, a status is the one read.
        watch.beat(None, false, (started, NOON));
        watch.beat(Some(&status(-130.0)), true, (started, NOON));
        assert!(
            watch.show(&mut shown, started) && shown.is_none(),
            "and one gone and put back with the heartbeat it had is no word that the \
             watch runs"
        );
        // A collection put there by another hand is left as it stands.
        let (mut idle, mut laid) = (Watch::default(), Some(day.clone()));
        assert!(
            !idle.show(&mut laid, started) && laid == Some(day),
            "a watch that has read no file moves nothing"
        );
    }
}
