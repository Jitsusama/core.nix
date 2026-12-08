//! How a whole survey that walked long spaces the next, and when a pass
//! it held off could first go.

use super::Guard;
use super::passes::pressed;
use crate::band::Thresholds;
use crate::clock::Tick;
use crate::decide::Decision;

/// How many times its own length a whole survey waits before the next,
/// while no disk is worse than filling, and the longest that wait may be.
/// On 27 November surveys reading 15 GB apiece walked for 32 of 50 minutes,
/// each for a reach that ended waiting or an upkeep that freed nothing,
/// and kept the disk busy beside everything Joel ran. Spaced three times
/// their walk, at most half an hour, seven from 05:58 to 09:26 still read
/// 136 GB, walking 15 to 30 minutes each, and none freed more than 1.3 GB.
/// The walk's length stands for what it read, so a survey slowed by a busy
/// disk waits the longer for it and one that read little waits little. A
/// filling disk has a tenth of its room or more, and a worse band, or a
/// forecast of one, waits for none.
pub(super) const SURVEY_SPACING: f64 = 12.0;

/// The longest a survey waits for the one before, however long it walked.
pub(super) const SURVEY_SPACING_LONGEST: f64 = 3.0 * 3600.0;

/// The shortest walk that spaces the next survey at all: one shorter read
/// too little to be worth a wait, and twelve times it is within the minute
/// a guard looks again anyway.
pub(super) const SURVEY_SPACED_FROM: f64 = 5.0;

/// How long after a whole survey that walked `seconds` the next waits, as
/// `SURVEY_SPACING` says.
pub(super) fn survey_spacing(seconds: f64) -> f64 {
    if seconds < SURVEY_SPACED_FROM {
        return 0.0;
    }
    (SURVEY_SPACING * seconds).min(SURVEY_SPACING_LONGEST)
}

/// The spacing after a whole survey, from the survey's end to its own,
/// on the monotonic clock.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Spaced {
    pub from: f64,
    pub until: f64,
}

/// The spacing after the whole survey `surveyed`, its end on the wall
/// clock and its walk's length, once it has ended, on `tick`'s monotonic
/// clock: none while it lasts, where the survey walked too little to
/// space any, or where it is dated after `tick`, as a clock set back
/// leaves it, which spaces nothing.
pub(super) fn spacing_ended(surveyed: Option<(f64, f64)>, tick: &Tick) -> Option<Spaced> {
    let (ended, seconds) = surveyed?;
    let spacing = survey_spacing(seconds);
    let since = tick.wall - ended - spacing;
    let until = tick.monotonic - since;
    (spacing > 0.0 && tick.wall >= ended && since >= 0.0).then_some(Spaced {
        from: until - spacing,
        until,
    })
}

/// Whether a pass begun at `now` follows in a row the one whose rest ended
/// at `rested`: within `longest` of when it could first go, which is the
/// rest's end, or the end of the survey's spacing that `held` it past
/// that. Only a spacing that stood as the rest ended held the pass: one
/// whose survey came later, another disk's that went while a writers'
/// hold kept this one waiting, began after hours this pass must judge
/// afresh. All on the monotonic clock.
///
/// On 8 December a filling disk's surveys walked about five minutes
/// each, so each spaced the next an hour off, four times the quarter hour
/// a pass may follow its rest by. Counted from the rest's end alone no
/// pass followed in a row, no rest waited for what ripens, and 17 surveys
/// an hour apart read 170 GB to free 7.
pub(super) fn in_a_row(rested: f64, held: Option<Spaced>, now: f64, longest: f64) -> bool {
    let could_go = held
        .filter(|spaced| spaced.from <= rested)
        .map_or(rested, |spaced| spaced.until.max(rested));
    now - could_go <= longest
}

impl Guard {
    /// Puts off, at `now`, every pass `due` that walks every source while
    /// the last whole survey's spacing lasts, unless a disk is worse than
    /// filling, or forecast to be within a pass, whose pass walks for them
    /// all: a forecast's pass starts early so it's done before the band
    /// arrives, which a wait would undo. Nor does any wait while one due
    /// holds spent builds no pass has judged. Each is due again at the next
    /// step. The spacing is kept across restarts, as a switch restarts the
    /// guard, and a wall clock set back ends it.
    pub(super) fn space_surveys(&self, now: f64, due: &mut Vec<(u64, Decision, Thresholds)>) {
        let Some((ended, seconds)) = self.memory.surveyed else {
            return;
        };
        if !(0.0..survey_spacing(seconds)).contains(&(now - ended)) {
            return;
        }
        // Builds an owner left go within a minute, however soon after the
        // last survey, so a pass due on a disk holding them unjudged goes,
        // and the survey it brings serves every disk due beside it; only
        // upkeep that's merely due again waits.
        if due
            .iter()
            .any(|(device, ..)| self.spent_on.contains(device))
        {
            return;
        }
        let pressing = due.iter().any(|&(device, decision, _)| {
            self.watched
                .get(&device)
                .is_some_and(|watched| pressed(decision, watched.band))
        });
        if !pressing {
            due.retain(|&(_, decision, _)| decision == Decision::Collect);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Spaced, in_a_row, spacing_ended, survey_spacing};

    #[test]
    fn a_survey_shorter_than_five_seconds_spaces_nothing() {
        let spaced: Vec<f64> = [4.9, 5.0, 600.0, 1800.0]
            .into_iter()
            .map(survey_spacing)
            .collect();
        assert_eq!(
            spaced,
            [0.0, 60.0, 7200.0, 10800.0],
            "a survey was spaced other than not at all under five seconds, then twelve \
             times its walk up to three hours"
        );
    }

    #[test]
    fn a_pass_follows_in_a_row_from_when_the_spacing_let_it_go() {
        // A rest that ended at 1,000 s, with a quarter hour to follow it
        // in, and a spacing of an hour.
        let follows = |held: Option<(f64, f64)>, now: f64| {
            let held = held.map(|(from, until)| Spaced { from, until });
            in_a_row(1000.0, held, now, 900.0)
        };
        assert!(
            follows(None, 1900.0) && !follows(None, 1901.0),
            "a pass nothing held off didn't count from its rest's end"
        );
        let held = Some((1000.0, 4600.0));
        assert!(
            follows(held, 5500.0) && !follows(held, 5501.0),
            "a pass the spacing held off didn't count from the spacing's end"
        );
        assert!(
            !follows(Some((-3200.0, 400.0)), 1901.0),
            "a spacing that ended before the rest moved when the pass could go"
        );
        // Another disk's survey, while a hold kept this one waiting.
        assert!(
            !follows(Some((1001.0, 4601.0)), 4700.0),
            "a spacing whose survey came after the rest ended counted as what held the pass"
        );
    }

    #[test]
    fn a_spacing_has_ended_only_once_its_survey_is_behind_the_clock_by_it() {
        let tick = |wall: f64| crate::clock::Tick {
            wall,
            monotonic: 50_000.0,
            suspended: 0.0,
            boot: String::new(),
        };
        // A walk of 300 s that ended at 10,000 s spaces until 13,600 s.
        let surveyed = Some((10_000.0, 300.0));
        let ended: Vec<Option<(f64, f64)>> = [9000.0, 13_599.0, 13_600.0, 13_700.0]
            .into_iter()
            .map(|wall| spacing_ended(surveyed, &tick(wall)))
            .map(|spaced| spaced.map(|spaced| (spaced.from, spaced.until)))
            .collect();
        assert_eq!(
            ended,
            [
                None,
                None,
                Some((46_400.0, 50_000.0)),
                Some((46_300.0, 49_900.0))
            ],
            "a spacing ran other than twelve walks from a survey behind the clock"
        );
        assert_eq!(
            spacing_ended(Some((10_000.0, 4.0)), &tick(13_700.0)),
            None,
            "a survey too short to space any held a pass off"
        );
        assert_eq!(spacing_ended(None, &tick(13_700.0)), None);
    }
}
