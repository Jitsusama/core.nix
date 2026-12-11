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
            (true, None) => self.since = Some(now),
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

    /// Notes that a measure begins: the one a clear asked for, where
    /// one did, and nothing waits any more.
    pub fn begins(&mut self) {
        (self.asked, self.waited) = (false, None);
    }

    /// Notes that a measure ended whole at `now`, in wall seconds:
    /// none is owed until a disk is next pressed, unless a clear asked
    /// for one while it read. That one is owed from now, and begins at
    /// the next step: the measure that ended was handed the clears as
    /// they stood when it began, and may have sized the folder before
    /// the clear took from it.
    pub fn ends(&mut self, now: f64) {
        self.since = self.asked.then_some(now);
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
        owed.begins();
        assert_eq!(
            owed.since,
            Some(200.0),
            "one begun, and not ended, is owed no more"
        );
        owed.ends(500.0);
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
        owed.begins();
        owed.asked = true;
        owed.ends(500.0);
        assert_eq!(
            (owed.since, owed.asked),
            (Some(500.0), true),
            "the measure that ended whole took with it the ask made while it read"
        );
        assert!(
            !owed.notes(false, 505.0) && owed.asked,
            "the ask ended on disks healthy by the step after"
        );
        owed.begins();
        owed.ends(900.0);
        assert!(
            owed.is_nothing(),
            "the measure the clear asked for owes another"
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
        owed.begins();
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
            waited: None,
        };
        let kept = serde_json::to_value(&owed).unwrap();
        assert_eq!(kept, serde_json::json!({"since": 200.0, "asked": true}));
        assert_eq!(serde_json::from_value::<Owed>(kept).unwrap(), owed);
        let none: Owed = serde_json::from_value(serde_json::json!({})).unwrap();
        assert!(none.is_nothing(), "nothing kept reads as something owed");
    }
}
