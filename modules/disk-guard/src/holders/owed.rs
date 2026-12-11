//! What a guard owes of measuring what holds the disks, kept in its
//! memory. A measure keeps to its hours, so what the day asked of the
//! night has to outlast both the day and the guard: a disk that filled
//! by day and was healthy again by night was never measured, a clear's
//! ask was lost where the guard was started again before the measure
//! began, and each guard started by day said anew that one waits.
//! A clear someone asked for on disks that owe nothing owes the night
//! one too, and until it ends status says which sizes are from before
//! a clear.

use super::Holder;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// How long a measure may be owed before the guard says so as a
/// warning, in seconds: two days, so a night the machine slept through
/// says nothing and a second does. Its log and its status warn from
/// the same.
pub const WAITED: f64 = 2.0 * super::RESTS;

/// How many folders cleared by hand are kept as sized before their
/// clear, the newest: a day of clears asked for one by one keeps no
/// more, and the oldest past it reads as sized since.
pub const CLEARED: usize = 64;

/// A folder a clear someone asked for was made in, and when, in wall
/// seconds.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Cleared {
    #[serde(with = "crate::state::paths::one")]
    pub path: PathBuf,
    pub at: f64,
}

/// What a holder `said`, and after it that a clear was asked of it
/// `on` a day and minute since it was sized, where one was: the size
/// said is from before that clear.
pub(super) fn cleared_since(said: String, on: Option<String>) -> String {
    match on {
        Some(on) => format!(
            "{said} A clear was asked of it on {on}, after it was sized: it's sized again at \
             the next measure."
        ),
        None => said,
    }
}

/// What the disks did at the steps a measure read through.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AsRead {
    /// Whether one was pressed at any of them, the step it began at
    /// among them.
    pub pressed: bool,
    /// When one was first pressed after a step that found none so, in
    /// wall seconds: it filled as the measure read, and was pressed
    /// at a step of it.
    pub filled: Option<f64>,
}

/// What a guard owes of measuring what holds the disks.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Owed {
    /// When a disk was first below healthy, or held more than its
    /// budget, with no measure ended whole since, in wall seconds. One
    /// is owed from then, in its hours, whatever the disks are by then.
    /// One owed for a clear alone (`for_clear`) is owed from the step
    /// its ask ended, and is said by its folder's mark and by no
    /// warning.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub since: Option<f64>,
    /// Whether a clear someone asked for wants one that hasn't begun:
    /// it begins at any hour.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub asked: bool,
    /// Whether the measure is owed for a clear alone, no disk pressed
    /// since the last whole one began: a clear asked for meanwhile
    /// owes no second, and none reads by day. A memory from before
    /// this was kept says nothing, and its measure is owed for a disk
    /// pressed, as each then was.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub for_clear: bool,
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
    /// The folders a clear someone asked for was made in with no
    /// measure begun since ended whole, oldest first: what status says
    /// each holds was sized before its clear.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cleared: Vec<Cleared>,
}

impl Owed {
    /// Whether nothing is owed, asked for or said: the memory then
    /// keeps no word of it.
    pub fn is_nothing(&self) -> bool {
        *self == Owed::default()
    }

    /// Notes whether a disk is `pressed` at `now`, in wall seconds, and
    /// says whether that changed what is kept. Pressed, a measure is
    /// owed from now where none was. Not pressed, with none pressed
    /// since the last whole measure began, a clear's ask ends and the
    /// night is owed one measure, from the first such clear, however
    /// many the day holds: nothing reads by day what a clear changed
    /// on disks that are healthy, and kept, the ask began a measure
    /// by day at the step a disk next filled, days on. Ended with
    /// nothing owed, as it was, status said the cleared folder's old
    /// size until a disk was next pressed.
    pub fn notes(&mut self, pressed: bool, now: f64) -> bool {
        // Kept from ahead of now, the clock set back since, it would
        // wait for the clock to pass it before it aged, and be said
        // as owed from a time yet to come, whatever the disks are by
        // now.
        let mut ahead = self.since.is_some_and(|since| since > now);
        if ahead {
            self.since = Some(now);
        }
        // A clear's date is held to the clock as that is: one noted
        // while the clock ran ahead said a time yet to come, and won
        // over each later clear of its holder. It is held one way,
        // as what is owed is: after a step on a clock that read
        // early the dates stay early, and a guard started before
        // the next measure lets go of the marks with what was owed
        // (`settles`), neither read.
        for cleared in &mut self.cleared {
            ahead |= cleared.at > now;
            cleared.at = cleared.at.min(now);
        }
        let changed = if pressed {
            self.presses(now)
        } else if self.asked && (self.since.is_none() || self.for_clear) {
            self.since.get_or_insert(now);
            (self.asked, self.for_clear) = (false, true);
            true
        } else {
            false
        };
        ahead || changed
    }

    /// Notes that a disk is pressed at `now`, in wall seconds, and
    /// says whether that changed what is kept: a measure is owed from
    /// now where none was, or one was for a clear alone, which is
    /// owed for the disk from now.
    fn presses(&mut self, now: f64) -> bool {
        let first = self.since.is_none() || self.for_clear;
        if first {
            (self.since, self.for_clear) = (Some(now), false);
        }
        first
    }

    /// Notes that a clear someone asked for was made in `path` at
    /// `now`, in wall seconds: it asks for a measure, and the folder
    /// is kept as sized before it.
    pub fn clears(&mut self, path: &Path, now: f64) {
        self.asked = true;
        self.cleared.retain(|cleared| cleared.path != path);
        self.cleared.push(Cleared {
            path: path.to_owned(),
            at: now,
        });
        let over = self.cleared.len().saturating_sub(CLEARED);
        self.cleared.drain(..over);
    }

    /// Marks each of `holders` a clear was asked of, or of part of,
    /// since it was sized, with when the last was, and says it again:
    /// the same however often it's done, as `super::mark` is.
    pub fn marks(&self, holders: &mut [Holder], home: Option<&Path>) {
        for holder in holders {
            holder.cleared = self
                .cleared
                .iter()
                .filter(|cleared| {
                    cleared.path.starts_with(&holder.path) || holder.path.starts_with(&cleared.path)
                })
                .map(|cleared| cleared.at)
                .reduce(f64::max);
            holder.says = super::says(holder, home);
        }
    }

    /// Notes at `now`, in wall seconds, that a clear's ask stays, its
    /// file not let go: a measure is `asked` for as it was before the
    /// clear, and the night is owed its one where none is owed; one
    /// taken as a measure reads is asked for again as that ends
    /// (`ends`), its folder kept as cleared since it began. The
    /// file is the ask by itself, taken again at each step: kept as
    /// asked, each step began a measure by day on a disk that owed
    /// one, and with nothing owed its folder's mark stood with no
    /// measure to come once the file went by another hand.
    pub fn stays(&mut self, asked: bool, now: f64) {
        self.asked = asked;
        if self.since.is_none() {
            (self.since, self.for_clear) = (Some(now), true);
        }
    }

    /// Notes that a measure begins at `now`, in wall seconds: the one
    /// a clear asked for, where one did, and nothing waits any more.
    /// Each folder kept was cleared before it began, a clear being
    /// noted later in a step than a measure begins, so one dated at
    /// or ahead of now, the clock set back since, is held to just
    /// before: kept as dated, it read as cleared while the measure
    /// read, and its mark outlived every whole measure until the
    /// clock passed it.
    pub fn begins(&mut self, now: f64) {
        (self.asked, self.waited, self.began) = (false, None, Some(now));
        for cleared in &mut self.cleared {
            cleared.at = cleared.at.min(now.next_down());
        }
    }

    /// Notes that a measure's thread wouldn't start at `now`, in wall
    /// seconds, or was found then to have ended without a word.
    pub fn fails(&mut self, now: f64) {
        self.failed = Some(now);
    }

    /// Notes that a measure ended whole at `now`, in wall seconds:
    /// none is owed until a disk is next pressed, with two exceptions.
    /// A clear asked for one while it read: that one is owed from
    /// now, since the measure that ended was handed the clears as
    /// they stood when it began, and may have sized the folder before
    /// the clear took from it. It is owed for the clear alone unless
    /// a disk was pressed at a step of the measure's, as `read` says,
    /// so the next step ends its ask on disks that were healthy
    /// throughout, for the night; on one pressed as it read, eased
    /// by that clear or not, the ask stands and reads at once, once
    /// however many clears were asked for meanwhile. And a disk that
    /// filled as it read, after a step that found none pressed: one
    /// is owed still, from then, each place walked before it sized
    /// before what filled the disk. A disk pressed from before it
    /// began and ever since is owed nothing by this, and one more by
    /// the step after. A folder cleared before the measure began is
    /// sized since; one cleared as it read may not be, and stays as
    /// it was, as each does where nothing kept says when the measure
    /// began. One kept so asks for the one more whether its ask's
    /// file went or stayed (`stays`), which lowered the ask: taken
    /// only from what was asked, an ask whose file stayed as the
    /// measure read left its folder marked with nothing owed.
    pub fn ends(&mut self, now: f64, read: AsRead) {
        self.asked |= self.began.is_some_and(|began| {
            self.cleared.retain(|cleared| cleared.at >= began);
            !self.cleared.is_empty()
        });
        self.since = if self.asked { Some(now) } else { read.filled };
        self.for_clear = self.asked && !read.pressed;
        (self.began, self.failed) = (None, None);
    }

    /// Lets go of a measure owed since before the last whole one
    /// began, at `whole` in wall seconds, at a guard's first step: a
    /// guard from before this was kept carries it through its own nights
    /// untouched, each ending whole, and the guard brought forward
    /// again warned of a measure owed for days that was made every
    /// night. A clear's ask stands, none being lost for it: where it
    /// is as old, a disk pressed at the first step measures once by
    /// day, and on healthy disks it ends as any does.
    pub fn settles(&mut self, whole: f64) -> bool {
        self.cleared.retain(|cleared| cleared.at >= whole);
        let stale = self.since.is_some_and(|since| since <= whole);
        if stale {
            (self.since, self.waited, self.began, self.failed) = (None, None, None, None);
            self.for_clear = false;
        }
        stale
    }
}

#[cfg(test)]
mod tests {
    use super::{AsRead, CLEARED, Cleared, Owed};
    use crate::holders::Holder;
    use std::path::{Path, PathBuf};

    /// Disks healthy at each step a measure read through.
    const HEALTHY: AsRead = AsRead {
        pressed: false,
        filled: None,
    };

    /// A disk pressed at a step of a measure's, none filling as it
    /// read.
    const PRESSED: AsRead = AsRead {
        pressed: true,
        filled: None,
    };

    /// A disk that filled at `at` as a measure read.
    fn filled(at: f64) -> AsRead {
        AsRead {
            pressed: true,
            filled: Some(at),
        }
    }

    /// A holder at `path`, as a status tells one no clear was asked of.
    fn holder(path: &str) -> Holder {
        serde_json::from_value(serde_json::json!({
            "path": path, "bytes": 4096, "owner": { "kind": "other", "name": "held" },
            "name": path, "clearable": true, "clears": 4096, "why": null, "kept": null,
            "says": ""
        }))
        .unwrap()
    }

    /// A folder cleared at `at`.
    fn cleared(path: &str, at: f64) -> Cleared {
        Cleared {
            path: PathBuf::from(path),
            at,
        }
    }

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
        owed.ends(500.0, PRESSED);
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
        owed.ends(500.0, HEALTHY);
        assert_eq!(
            (owed.since, owed.asked, owed.for_clear),
            (Some(500.0), true, true),
            "the measure that ended whole took with it the ask made while it read"
        );
        // On a disk pressed by the step after, it reads at once.
        let mut pressed = owed.clone();
        assert!(
            pressed.notes(true, 505.0) && pressed.asked && !pressed.for_clear,
            "the ask ended on a disk pressed by the step after"
        );
        // On disks healthy by then it is the night's.
        assert!(
            owed.notes(false, 505.0) && !owed.asked,
            "the ask stood on disks healthy by the step after, to read by day"
        );
        assert_eq!(owed.since, Some(500.0), "the night is owed nothing for it");
        owed.begins(510.0);
        owed.ends(900.0, HEALTHY);
        assert!(
            owed.is_nothing(),
            "the measure the clear asked for owes another"
        );
    }

    // A disk pressed by day begins a measure with a first clear; a
    // second, made as it reads, eases the disk. Owed for the clear
    // alone, since no disk filled after a step that found none
    // pressed, it waited for the night, minutes after a disk was
    // short of room, where fresh sizes are most wanted.
    #[test]
    fn a_clear_asked_for_as_a_measure_reads_on_a_pressed_disk_reads_at_once_and_once() {
        let mut owed = Owed::default();
        owed.notes(true, 200.0);
        owed.begins(300.0);
        owed.asked = true;
        owed.ends(500.0, PRESSED);
        assert_eq!(
            (owed.since, owed.asked, owed.for_clear),
            (Some(500.0), true, false),
            "a clear asked for as a measure read on a pressed disk is owed for the clear alone"
        );
        assert!(
            !owed.notes(false, 505.0) && owed.asked,
            "the ask ended for the night on a disk eased as the measure read"
        );
        // The one it asks for reads on disks healthy throughout: two
        // clears asked for as that one reads are the night's, and
        // the night is owed one for them both.
        owed.begins(510.0);
        owed.clears(Path::new("/a"), 600.0);
        owed.clears(Path::new("/b"), 700.0);
        owed.ends(900.0, HEALTHY);
        assert!(
            owed.notes(false, 905.0) && !owed.asked && owed.for_clear,
            "clears asked for as the second measure read began one more by day"
        );
        assert_eq!(
            owed.since,
            Some(900.0),
            "the night is owed nothing for them"
        );
    }

    // A measure's end let go of what was owed whatever the disks did
    // as it read: a disk that filled and was cleared back to healthy
    // inside a measure's run, half an hour of one, owed nothing, each
    // place walked before it filled sized before what filled it.
    #[test]
    fn a_disk_that_filled_as_a_measure_read_is_owed_one_from_then_as_it_ends_whole() {
        let mut owed = Owed {
            since: Some(200.0),
            ..Owed::default()
        };
        owed.begins(300.0);
        owed.ends(500.0, filled(400.0));
        assert_eq!(
            (owed.since, owed.began),
            (Some(400.0), None),
            "the measure that ended whole took with it the disk that filled as it read"
        );
        // None filling as the next reads, it pays what is owed.
        owed.begins(600.0);
        owed.ends(800.0, HEALTHY);
        assert!(
            owed.is_nothing(),
            "what was owed from before a measure outlives it"
        );
        // A clear asked for as it read is owed one from its end, the
        // later of the two.
        let mut asked = Owed {
            since: Some(200.0),
            asked: true,
            ..Owed::default()
        };
        asked.ends(500.0, filled(400.0));
        assert_eq!(
            (asked.since, asked.asked, asked.for_clear),
            (Some(500.0), true, false),
            "a disk that filled as a measure read ended a clear's ask, or dated what it owes, \
             or left it owed for the clear alone"
        );
        assert!(
            !asked.notes(false, 505.0) && asked.asked,
            "a clear asked for as a disk filled waits for the night on disks eased since"
        );
    }

    // A guard from before this was kept carried it through untouched,
    // measuring whole each night by its own rule, so the guard brought
    // forward again warned of a measure owed for a week.
    #[test]
    fn a_measure_owed_since_before_the_last_whole_one_began_is_let_go_at_a_guards_first_step() {
        let stale = Owed {
            since: Some(200.0),
            asked: true,
            for_clear: true,
            waited: Some(250.0),
            began: Some(260.0),
            failed: Some(270.0),
            cleared: vec![cleared("/a", 200.0)],
        };
        let mut owed = stale.clone();
        assert!(
            !owed.settles(199.0) && owed == stale,
            "one owed since after the last whole measure began is let go"
        );
        assert!(owed.settles(200.0), "one as old as the last whole stands");
        let ask = Owed {
            asked: true,
            cleared: vec![cleared("/a", 200.0)],
            ..Owed::default()
        };
        assert_eq!(
            owed, ask,
            "more than the clear's ask, and the folder cleared as it began, outlives a whole \
             measure"
        );
        owed.settles(201.0);
        assert!(
            owed.cleared.is_empty(),
            "a folder cleared before the last whole measure began is kept as sized before"
        );
    }

    // A clear on a healthy disk left its ask standing for as long as
    // the guard ran, and the step a disk next filled a measure began
    // by day, for a clear days old. Ended with nothing owed, the
    // folder cleared said its old size until a disk was next pressed.
    #[test]
    fn a_clears_ask_where_no_disk_has_been_pressed_owes_the_night_one_measure() {
        let mut owed = Owed::default();
        owed.clears(Path::new("/a"), 90.0);
        assert!(
            owed.notes(false, 100.0) && !owed.asked,
            "an ask on disks healthy since the last measure stands"
        );
        assert_eq!(
            (owed.since, owed.for_clear),
            (Some(100.0), true),
            "a clear on disks that owed nothing owes the night no measure"
        );
        // A second the same day owes no second, and reads none by day.
        owed.clears(Path::new("/b"), 190.0);
        assert!(
            owed.notes(false, 200.0) && !owed.asked,
            "a second clear's ask stands, the night owed one for the first alone"
        );
        assert_eq!(
            owed.since,
            Some(100.0),
            "the second clear moved what is owed"
        );
        // A disk pressed after is owed its own, and an ask then stands.
        assert!(
            owed.notes(true, 250.0),
            "a disk pressed changes nothing where a clear alone was owed for"
        );
        assert_eq!(
            (owed.since, owed.for_clear),
            (Some(250.0), false),
            "a disk pressed where a clear alone was owed for isn't owed its own from then"
        );
        owed.asked = true;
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

    // What a clear by day changed is read by night, so until then the
    // folder is kept as sized before it: the last clear of each, the
    // newest few, until a measure begun after its clear ends whole.
    #[test]
    fn a_folder_cleared_is_kept_until_a_measure_begun_after_ends_whole() {
        let mut owed = Owed::default();
        owed.clears(Path::new("/a"), 100.0);
        owed.clears(Path::new("/b"), 200.0);
        owed.clears(Path::new("/a"), 220.0);
        assert_eq!(
            owed.cleared,
            [cleared("/b", 200.0), cleared("/a", 220.0)],
            "a folder cleared twice is kept twice, or by its first clear"
        );
        // One cleared in the step a measure begins is cleared after
        // it began, and may have been sized before its clear.
        owed.begins(250.0);
        owed.clears(Path::new("/c"), 250.0);
        owed.clears(Path::new("/d"), 300.0);
        owed.ends(400.0, HEALTHY);
        assert_eq!(
            owed.cleared,
            [cleared("/c", 250.0), cleared("/d", 300.0)],
            "a measure let go of a folder cleared as it began or read, or kept one cleared \
             before it"
        );
        for nth in 0..=CLEARED {
            let at = 500.0 + f64::from(u8::try_from(nth).unwrap());
            owed.clears(Path::new(&format!("/many/{nth}")), at);
        }
        assert_eq!(
            (owed.cleared.len(), owed.cleared.first()),
            (CLEARED, Some(&cleared("/many/1", 501.0))),
            "more are kept than the most, or the newest were let go"
        );
    }

    // A clear noted while the clock ran ahead was dated above every
    // later measure's beginning: each ended whole and its mark stood,
    // saying a time yet to come, until the clock passed it.
    #[test]
    fn a_clear_dated_ahead_of_now_is_held_to_the_clock_and_sized_by_the_next_measure() {
        let ahead = Owed {
            cleared: vec![cleared("/a", 900.0)],
            ..Owed::default()
        };
        let mut owed = ahead.clone();
        assert!(
            owed.notes(false, 400.0),
            "a clear held to the clock changes nothing kept"
        );
        assert_eq!(
            owed.cleared,
            [cleared("/a", 400.0)],
            "a clear dated ahead of now says a time yet to come"
        );
        assert!(
            !owed.notes(false, 400.0),
            "a clear dated as of now is kept again at each step"
        );
        // With no step between, and where the step that held it to
        // the clock is the one a measure begins at.
        for mut owed in [ahead, owed] {
            owed.begins(400.0);
            owed.ends(600.0, HEALTHY);
            assert!(
                owed.cleared.is_empty(),
                "a folder cleared before a measure began outlived it, dated at its beginning \
                 or ahead of it: {owed:?}"
            );
        }
    }

    // A clear takes any folder: a tree's build beneath a holder, or a
    // folder holding several. Proven only for a clear of the holder's
    // own path, either arm could go, and the last clear be the first.
    #[test]
    fn a_holder_is_marked_by_the_last_clear_of_it_or_within_it_or_around_it() {
        let mut owed = Owed::default();
        owed.clears(Path::new("/a/b"), 100.0);
        owed.clears(Path::new("/a/b/c/d"), 300.0);
        owed.clears(Path::new("/elsewhere"), 400.0);
        owed.clears(Path::new("/a/b/e"), 200.0);
        let paths = ["/a", "/a/b/e/f", "/a/bc", "/z"];
        let mut holders = paths.map(holder);
        owed.marks(&mut holders, None);
        assert_eq!(
            holders.each_ref().map(|holder| holder.cleared),
            [Some(300.0), Some(200.0), None, None],
            "a holder isn't marked by the last clear within it or around it, or one beside \
             it is"
        );
        assert!(
            holders[0].says.contains("A clear was asked of it on") && !holders[3].says.is_empty(),
            "a holder marked doesn't say so, or one unmarked says nothing: {holders:?}"
        );
        assert!(
            !holders[3].says.contains("A clear was asked of it"),
            "a holder no clear was asked of says one was"
        );
    }

    // An ask whose file can't be let go is taken again at each step.
    // Asked for as before, with nothing owed, its folder's mark stood
    // with no measure to come once the file went by another hand.
    #[test]
    fn a_clears_ask_that_stays_owes_the_night_one_measure_where_none_is_owed() {
        let mut owed = Owed::default();
        owed.clears(Path::new("/a"), 100.0);
        owed.stays(false, 100.0);
        assert_eq!(
            (owed.asked, owed.since, owed.for_clear),
            (false, Some(100.0), true),
            "an ask that stays asks for a measure by day, or owes the night none"
        );
        assert!(
            !owed.notes(false, 105.0),
            "the step after changed what an ask that stays owes"
        );
        // On disks that owe one for a disk pressed, it is that one.
        let mut pressed = Owed::default();
        pressed.notes(true, 50.0);
        pressed.clears(Path::new("/a"), 100.0);
        pressed.stays(false, 100.0);
        assert_eq!(
            (pressed.asked, pressed.since, pressed.for_clear),
            (false, Some(50.0), false),
            "an ask that stays moved what a pressed disk is owed, or made it a clear's alone"
        );
    }

    // An ask whose file stayed as a measure read was lowered as it
    // was before the clear, and the measure's end took what was owed
    // from the ask alone: its folder stood marked with nothing owed
    // once the file went by another hand, where the same clear with
    // its file let go was owed one more.
    #[test]
    fn a_clears_ask_that_stays_as_a_measure_reads_is_owed_one_as_it_ends_whole() {
        let mut owed = Owed::default();
        owed.notes(true, 200.0);
        owed.begins(300.0);
        owed.clears(Path::new("/a"), 400.0);
        owed.stays(false, 400.0);
        let mut healthy = owed.clone();
        healthy.ends(500.0, HEALTHY);
        assert_eq!(
            (healthy.since, healthy.asked, healthy.for_clear),
            (Some(500.0), true, true),
            "an ask whose file stayed as a measure read on healthy disks is owed none"
        );
        owed.ends(500.0, PRESSED);
        assert_eq!(
            (owed.since, owed.asked, owed.for_clear),
            (Some(500.0), true, false),
            "an ask whose file stayed as a measure read on a pressed disk doesn't stand"
        );
        // One cleared before the measure began, its file staying, is
        // sized by it and asks for nothing more.
        let mut before = Owed::default();
        before.clears(Path::new("/a"), 100.0);
        before.stays(false, 100.0);
        before.begins(300.0);
        before.ends(500.0, HEALTHY);
        assert!(
            before.is_nothing(),
            "a measure begun after a clear whose file stayed owes another"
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
