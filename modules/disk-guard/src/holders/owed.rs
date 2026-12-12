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
use crate::hours::Hours;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// How long a measure may be owed before the guard says so as a
/// warning, in seconds: two days, so a night the machine slept through
/// says nothing and a second does. Its log and its status warn from
/// the same.
pub const WAITED: f64 = 2.0 * super::RESTS;

/// How long a measure may be owed for a clear alone before the guard
/// says so, the once and plainly, in seconds: a week, which a machine
/// awake in its hours on any night of it never reaches where the
/// measure it begins ends whole.
pub const WEEK: f64 = 7.0 * super::RESTS;

/// How many folders cleared by hand are kept as sized before their
/// clear, those cleared last: a day of clears asked for one by one
/// keeps no more, and the one cleared longest ago past it reads as
/// sized since.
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
/// said is from before that clear. Where the measure owed for the
/// clear is `late`, it says what that one waits for and not that it
/// comes: on a machine asleep through its hours each night, «sized
/// again at the next measure» stood untrue for as long as the disks
/// stayed healthy, on the one line of it the account shows.
pub(super) fn cleared_since(said: String, on: Option<String>, late: Option<&str>) -> String {
    match (on, late) {
        (Some(on), Some(late)) => {
            format!("{said} A clear was asked of it on {on}, and it isn't sized since: {late}.")
        }
        (Some(on), None) => format!(
            "{said} A clear was asked of it on {on}, after it was sized: it's sized again at \
             the next measure."
        ),
        (None, _) => said,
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
    /// measure begun since ended whole, in the order each was first
    /// cleared, with when it last was: what status says each holds
    /// was sized before its clear.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cleared: Vec<Cleared>,
    /// Whether the guard said that the measure owed for a clear alone
    /// has waited a week (`WEEK`): said once for as long as it is
    /// owed and reads a week old, whatever restarts fall between. A
    /// memory keeps it as `aged`, the name a guard before this one
    /// reads it by.
    #[serde(default, rename = "aged", skip_serializing_if = "std::ops::Not::not")]
    pub week_said: bool,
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
        // wait for the clock to pass it before it warned, and be said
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
        // The week's line is kept as said only of a debt a week old
        // as the clock reads now. Said on a clock that ran ahead, or
        // of a debt dated again above, it stayed spent, and the week
        // that came after said nothing.
        let unsaid = self.week_said && self.since.is_none_or(|since| now - since < WEEK);
        self.week_said &= !unsaid;
        let changed = if pressed {
            self.presses(now)
        } else if self.asked && (self.since.is_none() || self.for_clear) {
            self.since.get_or_insert(now);
            (self.asked, self.for_clear) = (false, true);
            true
        } else {
            false
        };
        ahead || changed || unsaid
    }

    /// When the last measure tried since one was owed failed, and
    /// when the last begun since began, in wall seconds. The later
    /// of the two says how the last try went, so a failure older
    /// than the last begun is none.
    pub fn tried(&self) -> (Option<f64>, Option<f64>) {
        let since = self.since.unwrap_or(f64::NEG_INFINITY);
        let began = self.began.filter(|began| *began >= since);
        let failed = self.failed.filter(|failed| *failed >= since);
        let failed = failed.filter(|failed| began.is_none_or(|began| *failed >= began));
        (failed, began)
    }

    /// Notes that a disk is pressed at `now`, in wall seconds, and
    /// says whether that changed what is kept: a measure is owed from
    /// now where none was, or one was for a clear alone, which is
    /// owed for the disk from now.
    fn presses(&mut self, now: f64) -> bool {
        let first = self.since.is_none() || self.for_clear;
        if first {
            (self.since, self.for_clear, self.week_said) = (Some(now), false, false);
        }
        first
    }

    /// Notes that a clear someone asked for was made in `path` at
    /// `now`, in wall seconds: it asks for a measure, and the folder
    /// is kept as sized before it. One cleared again keeps its place
    /// among the kept, which the week's line reads for the folder
    /// that has waited longest; moved to the end, a folder cleared
    /// again minutes ago was named as the one a week unmeasured. Past
    /// the most kept, the one cleared longest ago before this one
    /// goes, and never this one: with the clock set back as a measure
    /// reads, every folder kept is dated ahead of it.
    pub fn clears(&mut self, path: &Path, now: f64) {
        self.asked = true;
        if let Some(kept) = self.cleared.iter_mut().find(|kept| kept.path == path) {
            kept.at = now;
            return;
        }
        if self.cleared.len() >= CLEARED {
            let kept = self.cleared.iter().enumerate();
            let longest_ago = kept.min_by(|one, other| one.1.at.total_cmp(&other.1.at));
            if let Some((longest_ago, _)) = longest_ago {
                self.cleared.remove(longest_ago);
            }
        }
        self.cleared.push(Cleared {
            path: path.to_owned(),
            at: now,
        });
    }

    /// Marks each of `holders` a clear was asked of, or of part of,
    /// since it was sized, with when the last was, and says it again:
    /// the same however often it's done, as `super::mark` is.
    ///
    /// A measure owed for a clear alone two days or more at `now`, in
    /// wall seconds, is late, and each holder marked keeps and says
    /// what it waits for by the `hours` the guard keeps its measures
    /// to: the hours, and nothing of a disk short of room, which
    /// begins none by day and owes its own. None begun in two days
    /// of them, it names what keeps one from beginning in its hours,
    /// the guard not up or a writers' hold: said only to wait for
    /// them, a machine awake each night under a hold was told of
    /// hours and nothing of the hold. A guard with no hours begins
    /// one at its first step up, and the least spacing between
    /// measures is twelve hours at most, so it is late with none
    /// begun only under a hold: named beside the spacing, the hold
    /// was one of two causes, and the other never the true one. Where one was
    /// tried since, begun or failed, it says that none ended whole:
    /// said to wait for its hours, a measure reading in them, or cut
    /// short each night, was told as one that never came. Under two
    /// days the night may yet come.
    pub fn marks(
        &self,
        holders: &mut [Holder],
        home: Option<&Path>,
        now: f64,
        hours: Option<Hours>,
    ) {
        let alone = self.since.filter(|_| self.for_clear);
        let late = alone.is_some_and(|since| now - since >= WAITED);
        let (failed, began) = self.tried();
        let late = late.then(|| match (failed.or(began), hours) {
            (Some(_), _) => "no measure tried since has ended whole".to_owned(),
            (None, Some(hours)) => format!(
                "for a clear alone it waits for the measure's hours, {hours}, and none \
                 began in them, the guard not up in them or a writers' hold lasting \
                 through them"
            ),
            (None, None) => {
                "its measure keeps to no hours and none began, kept by a writers' hold".to_owned()
            }
        });
        for holder in holders {
            holder.cleared = self
                .cleared
                .iter()
                .filter(|cleared| {
                    cleared.path.starts_with(&holder.path) || holder.path.starts_with(&cleared.path)
                })
                .map(|cleared| cleared.at)
                .reduce(f64::max);
            holder.late = late.clone().filter(|_| holder.cleared.is_some());
            holder.says = super::says(holder, home);
        }
    }

    /// Notes that the guard said at `now`, in wall seconds, that a
    /// measure waits (`waited`), and with it, of one owed for a clear
    /// alone a week or more, that it said so (`week_said`).
    pub fn waits_said(&mut self, now: f64) {
        self.waited = Some(now);
        self.week_said |= self.for_clear && self.since.is_some_and(|since| now - since >= WEEK);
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
    /// began. One kept so asks for the one more whether or not an
    /// ask stands: on healthy disks the step after a clear made as a
    /// measure reads ends its ask for the hours' one (`notes`), and
    /// taken only from what was asked, the measure's end let go of
    /// what the hours were owed and left its folder marked with no
    /// measure to come.
    pub fn ends(&mut self, now: f64, read: AsRead) {
        self.asked |= self.began.is_some_and(|began| {
            self.cleared.retain(|cleared| cleared.at >= began);
            !self.cleared.is_empty()
        });
        self.since = if self.asked { Some(now) } else { read.filled };
        self.for_clear = self.asked && !read.pressed;
        (self.began, self.failed, self.week_said) = (None, None, false);
    }

    /// Lets go of a measure owed since before the last whole one
    /// began, at `whole` in wall seconds, at a guard's first step: a
    /// guard from before this was kept carries it through its own nights
    /// untouched, each ending whole, and the guard brought forward
    /// again warned of a measure owed for days that was made every
    /// night. A clear's ask stands, none being lost for it: where it
    /// is as old, a disk pressed at the first step measures once by
    /// day, and on healthy disks it ends as any does. A folder
    /// cleared before that measure began was sized by it, and is
    /// kept as cleared no more.
    pub fn settles(&mut self, whole: f64) -> bool {
        self.cleared.retain(|cleared| cleared.at >= whole);
        let stale = self.since.is_some_and(|since| since <= whole);
        if stale {
            (self.since, self.waited, self.began, self.failed) = (None, None, None, None);
            (self.for_clear, self.week_said) = (false, false);
        }
        stale
    }

    /// Asks, at a guard's first step and after `settles` where a
    /// whole measure is known, for a folder that stays kept as
    /// cleared with nothing owed or asked for it, and says whether
    /// it did: a guard from before a staying ask was kept as made
    /// lowered the ask of a clear whose file stayed as a measure
    /// read, and stopped between that measure's end and its next
    /// step, it left the folder marked as sized again at the next
    /// measure with none to come until a disk was next pressed. It
    /// goes by no whole measure: asked only where the ledger gave
    /// one, a ledger lost since, or one dated ahead of a clock set
    /// back, left the mark standing as before.
    pub fn asks_for_kept(&mut self) -> bool {
        let unasked = !self.cleared.is_empty() && self.since.is_none() && !self.asked;
        self.asked |= unasked;
        unasked
    }

    /// Since when a measure is owed for a clear alone, in wall
    /// seconds, where one is: a measure begun before then hasn't read
    /// the clear, and one begun as it was owed, or since, has. A disk
    /// pressed since owes its own.
    pub fn clear_unread(&self) -> Option<f64> {
        self.since.filter(|_| self.for_clear)
    }

    /// When the newest clear kept was made, in wall seconds. A guard
    /// that keeps its measures to no hours goes by it: the clear is
    /// unread until a measure begins after it, whatever is owed
    /// since. Unread only while a measure was owed for it alone, a
    /// clear waiting on the spacing between measures counted as the
    /// disks having moved no more once a disk was pressed, which then
    /// kept the cleared folder's old size up to six hours, longer
    /// than had it stayed healthy. A measure begun at this very
    /// second hasn't read it:
    /// one cleared in the step a measure begins is cleared after it
    /// began (`ends` keeps it), and each made before is dated before
    /// it as it begins. One whose thread failed began after it too:
    /// the clear stands as read, its folder's mark kept, and the
    /// next measure goes by the disks or the hours as any does, since
    /// made again as the spacing ended, what felled it would again.
    pub fn clear_kept(&self) -> Option<f64> {
        self.cleared
            .iter()
            .map(|cleared| cleared.at)
            .reduce(f64::max)
    }
}

#[cfg(test)]
mod tests;
