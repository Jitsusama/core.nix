//! What a guard owes of measuring what holds the disks, kept in its
//! memory. A measure keeps to its hours, so what the day asked of the
//! night has to outlast both the day and the guard: a disk that filled
//! by day and was healthy again by night was never measured, a clear's
//! ask was lost where the guard was started again before the measure
//! began, and each guard started by day said anew that one waits.

use serde::{Deserialize, Serialize};

/// How long a measure may be owed before the guard says so as a
/// warning, in seconds: two days, so a night the machine slept through
/// says nothing and a second does. Its log and its status warn from
/// the same.
pub const WAITED: f64 = 2.0 * super::RESTS;

/// What a guard owes of measuring what holds the disks.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Owed {
    /// When a disk was first below healthy, or held more than its
    /// budget, with no measure ended whole since, in wall seconds. One
    /// is owed from then, in its hours, whatever the disks are by then.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub since: Option<f64>,
    /// Whether a clear someone asked for wants one that hasn't begun:
    /// it begins at any hour.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub asked: bool,
    /// When the guard last said that a measure waits, in wall seconds,
    /// so it says so once a day whatever restarts fall between.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub waited: Option<f64>,
    /// When the last measure begun began, whole or not, in wall
    /// seconds, until one ends whole: kept here and not read from the
    /// last begun, which a guard started again takes out of its memory
    /// where it was cut short, so the guard after that one said that
    /// none began.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub began: Option<f64>,
    /// When a measure's thread last wouldn't start, or ended without
    /// a word, in wall seconds, until one ends whole.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub failed: Option<f64>,
}

impl Owed {
    /// Whether nothing is owed, asked for or said: the memory then
    /// keeps no word of it.
    pub fn is_nothing(&self) -> bool {
        *self == Owed::default()
    }

    /// Notes whether a disk is `pressed` at `now`, in wall seconds, and
    /// says whether that changed what is kept. Pressed, a measure is
    /// owed from now where none was. Not pressed, and none owed, a
    /// clear's ask ends: the disks healthy since the last whole
    /// measure, nothing reads what the clear changed, and kept, the
    /// ask began a measure by day at the step a disk next filled,
    /// days on.
    pub fn notes(&mut self, pressed: bool, now: f64) -> bool {
        match (pressed, self.since) {
            (true, None) => return self.presses(now),
            // Kept from ahead of now, the clock set back since, it
            // would wait for the clock to pass it before it aged, and
            // be said as owed from a time yet to come, whatever the
            // disks are by now.
            (_, Some(since)) if since > now => self.since = Some(now),
            (false, None) if self.asked => self.asked = false,
            _ => return false,
        }
        true
    }

    /// Notes that a disk is pressed at `now`, in wall seconds, and
    /// says whether that changed what is kept: a measure is owed from
    /// now where none was. It is all a step notes while a measure
    /// reads, where a clear's ask stands whatever the disks are.
    pub fn presses(&mut self, now: f64) -> bool {
        let first = self.since.is_none();
        self.since.get_or_insert(now);
        first
    }

    /// Notes that a measure begins at `now`, in wall seconds: the one
    /// a clear asked for, where one did, and nothing waits any more.
    pub fn begins(&mut self, now: f64) {
        (self.asked, self.waited, self.began) = (false, None, Some(now));
    }

    /// Notes that a measure's thread wouldn't start at `now`, in wall
    /// seconds, or was found then to have ended without a word.
    pub fn fails(&mut self, now: f64) {
        self.failed = Some(now);
    }

    /// Notes that the measure begun at `began` ended whole at `now`,
    /// both in wall seconds: none is owed until a disk is next
    /// pressed, with two exceptions. A clear asked for one while it
    /// read: that one is owed from now, and begins in the same step,
    /// since the measure that ended was handed the clears as they
    /// stood when it began, and may have sized the folder before the
    /// clear took from it. And a disk first pressed while it read is
    /// owed one still, from then: each place it walked before the
    /// press was sized before what filled the disk.
    pub fn ends(&mut self, began: f64, now: f64) {
        self.since = match self.since {
            _ if self.asked => Some(now),
            Some(since) if since > began => Some(since),
            _ => None,
        };
        (self.began, self.failed) = (None, None);
    }

    /// Lets go of a measure owed since before the last whole one
    /// began, at `whole` in wall seconds, as a guard starts: a guard
    /// from before this was kept carries it through its own nights
    /// untouched, each ending whole, and the guard brought forward
    /// again warned of a measure owed for days that was made every
    /// night. A clear's ask stands, none being lost for it: where it
    /// is as old, a disk pressed at the first step measures once by
    /// day, and on healthy disks it ends as any does.
    pub fn settles(&mut self, whole: f64) -> bool {
        let stale = self.since.is_some_and(|since| since <= whole);
        if stale {
            (self.since, self.waited, self.began, self.failed) = (None, None, None, None);
        }
        stale
    }
}

#[cfg(test)]
mod tests {
    use super::Owed;

    // A disk that filled by day and that the guard's passes brought
    // back to healthy before its hours was pressed outside them and
    // not inside, so no measure ever began.
    #[test]
    fn a_disk_pressed_at_any_step_is_owed_a_measure_until_one_ends_whole() {
        let mut owed = Owed::default();
        assert!(
            !owed.notes(false, 100.0) && owed.is_nothing(),
            "a healthy disk is owed a measure"
        );
        assert!(
            owed.notes(true, 200.0),
            "a disk first pressed changes nothing"
        );
        assert!(
            !owed.notes(true, 300.0) && !owed.notes(false, 400.0),
            "a measure owed already is noted again"
        );
        assert_eq!(
            owed.since,
            Some(200.0),
            "one is owed from when a disk was first pressed, healthy since or not"
        );
        owed.begins(450.0);
        assert_eq!(
            (owed.since, owed.began),
            (Some(200.0), Some(450.0)),
            "one begun, and not ended, is owed no more, or isn't kept as begun"
        );
        owed.fails(460.0);
        owed.ends(450.0, 500.0);
        assert!(owed.is_nothing(), "one ended whole is owed still");
    }

    // The measure under way was handed the clears as of its beginning:
    // ended whole on disks healthy by then, it took the ask with it,
    // and status said the cleared folder's old size until a disk was
    // next pressed.
    #[test]
    fn a_clear_asked_for_while_a_measure_reads_is_owed_one_as_it_ends_whole() {
        let mut owed = Owed::default();
        owed.notes(true, 200.0);
        owed.begins(300.0);
        owed.asked = true;
        owed.ends(300.0, 500.0);
        assert_eq!(
            (owed.since, owed.asked),
            (Some(500.0), true),
            "the measure that ended whole took with it the ask made while it read"
        );
        assert!(
            !owed.notes(false, 505.0) && owed.asked,
            "the ask ended on disks healthy by the step after"
        );
        owed.begins(510.0);
        owed.ends(510.0, 900.0);
        assert!(
            owed.is_nothing(),
            "the measure the clear asked for owes another"
        );
    }

    // A step taken while a measure read noted nothing, and the
    // measure's end let go of what was owed: a disk that filled and
    // was cleared back to healthy inside a measure's run, half an hour
    // of one, owed nothing, each place walked before the press sized
    // before it.
    #[test]
    fn a_disk_first_pressed_while_a_measure_reads_is_owed_one_as_it_ends_whole() {
        // One a clear asked for, on disks that owed nothing.
        let mut owed = Owed::default();
        owed.begins(300.0);
        assert!(
            owed.presses(400.0) && !owed.presses(450.0),
            "a first press changes nothing, or a second does"
        );
        owed.ends(300.0, 500.0);
        assert_eq!(
            owed.since,
            Some(400.0),
            "the measure that ended whole took with it a press made while it read"
        );
        // Pressed before it began, the measure pays what is owed.
        owed.begins(600.0);
        owed.presses(700.0);
        owed.ends(600.0, 800.0);
        assert!(
            owed.is_nothing(),
            "a press from before a measure outlives it"
        );
        // A clear's ask made while one reads stands on healthy disks,
        // which `notes` would end.
        let mut asked = Owed {
            asked: true,
            ..Owed::default()
        };
        assert!(
            !asked.presses(100.0) || asked.asked,
            "a press ended a clear's ask"
        );
    }

    // A guard from before this was kept carried it through untouched,
    // measuring whole each night by its own rule, so the guard brought
    // forward again warned of a measure owed for a week.
    #[test]
    fn a_measure_owed_since_before_the_last_whole_one_began_is_let_go_as_a_guard_starts() {
        let stale = Owed {
            since: Some(200.0),
            asked: true,
            waited: Some(250.0),
            began: Some(260.0),
            failed: Some(270.0),
        };
        let mut owed = stale.clone();
        assert!(
            !owed.settles(199.0) && owed == stale,
            "one owed since after the last whole measure began is let go"
        );
        assert!(owed.settles(200.0), "one as old as the last whole stands");
        let ask = Owed {
            asked: true,
            ..Owed::default()
        };
        assert_eq!(
            owed, ask,
            "more than the clear's ask outlives a whole measure"
        );
    }

    // A clear on a healthy disk left its ask standing for as long as
    // the guard ran, and the step a disk next filled a measure began
    // by day, for a clear days old.
    #[test]
    fn a_clears_ask_ends_where_no_disk_has_been_pressed_and_stands_where_one_has() {
        let mut owed = Owed {
            asked: true,
            ..Owed::default()
        };
        assert!(
            owed.notes(false, 100.0) && !owed.asked,
            "an ask on disks healthy since the last measure stands"
        );
        owed.asked = true;
        owed.notes(true, 200.0);
        owed.notes(false, 300.0);
        assert!(
            owed.asked,
            "an ask ended on a disk pressed since the last whole measure"
        );
        owed.waited = Some(250.0);
        owed.begins(260.0);
        assert_eq!(
            (owed.asked, owed.waited),
            (false, None),
            "a measure begun is asked for still, or said to wait"
        );
    }

    #[test]
    fn a_measure_owed_from_ahead_of_now_is_owed_from_now() {
        let mut owed = Owed {
            since: Some(900.0),
            ..Owed::default()
        };
        assert!(
            owed.notes(true, 500.0),
            "the clock set back changes nothing"
        );
        assert_eq!(owed.since, Some(500.0), "it waits for the clock to pass it");
        // Healthy by then, as a disk pressed by day is by night.
        owed.since = Some(900.0);
        assert!(
            owed.notes(false, 500.0),
            "the clock set back changes nothing on disks healthy since"
        );
        assert_eq!(
            owed.since,
            Some(500.0),
            "on healthy disks it waits for the clock to pass it"
        );
    }

    // The memory of a guard that owes nothing says no word of it, and
    // one written before it was kept reads as owing nothing.
    #[test]
    fn what_is_owed_is_kept_only_where_there_is_any() {
        let owed = Owed {
            since: Some(200.0),
            asked: true,
            ..Owed::default()
        };
        let kept = serde_json::to_value(&owed).unwrap();
        assert_eq!(kept, serde_json::json!({"since": 200.0, "asked": true}));
        assert_eq!(serde_json::from_value::<Owed>(kept).unwrap(), owed);
        let none: Owed = serde_json::from_value(serde_json::json!({})).unwrap();
        assert!(none.is_nothing(), "nothing kept reads as something owed");
    }
}
