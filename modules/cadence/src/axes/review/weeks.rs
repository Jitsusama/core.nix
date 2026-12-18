//! Week on week: the newest day cadence kept, each of its figures against
//! the day kept a week before it, by the same fifth and floor the day is
//! judged by against its median. A figure only one of them has is left
//! out, since a week can't move what wasn't read, and so is one either
//! day's stood on too few (`Day::thin`) or that is held to no days
//! (`day::unheld`), as the day leaves each unjudged.

use crate::DAY;
use crate::day::{Day, measures, unheld};
use crate::judge::round;

/// The newest day against the one a week before it.
#[derive(Debug, Default, PartialEq)]
pub struct Weeks {
    /// The newest day's date.
    pub newest: String,
    /// The date of the day a week before it, when one was kept.
    pub before: Option<String>,
    /// The oldest day kept, to say when a comparison first can be.
    pub oldest: String,
    pub worse: Vec<String>,
    pub better: Vec<String>,
    /// How many figures both days read.
    pub held: usize,
}

/// The newest of `days` against the one that ended a week before it, give
/// or take half a day; `None` with no day kept at all.
pub fn weeks(days: &[Day]) -> Option<Weeks> {
    let newest = days.iter().max_by_key(|d| d.to)?;
    let oldest = days.iter().min_by_key(|d| d.to)?;
    let before = days
        .iter()
        .find(|d| (d.to - (newest.to - 7 * DAY)).abs() <= DAY / 2);
    let mut weeks = Weeks {
        newest: newest.date.clone(),
        before: before.map(|d| d.date.clone()),
        oldest: oldest.date.clone(),
        ..Weeks::default()
    };
    let Some(before) = before else {
        return Some(weeks);
    };
    for measure in measures() {
        for (key, now) in measure.read(&newest.figures) {
            let Some(&then) = before.figures.get(key) else {
                continue;
            };
            if newest.thin(key).or(before.thin(key)).is_some() || unheld(key).is_some() {
                continue;
            }
            weeks.held += 1;
            let says = measure.said(key);
            let unit = measure.unit;
            let words = format!(
                "{says} went from {}{unit} to {}{unit}",
                round(then),
                round(now)
            );
            let worse = measure.worse();
            if now > then * worse && now - then >= measure.floor {
                weeks.worse.push(words);
            } else if now * worse < then && then - now >= measure.floor {
                weeks.better.push(words);
            }
        }
    }
    Some(weeks)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TO: i64 = 1_794_610_800;

    fn day(date: &str, to: i64, figures: &[(&str, f64)]) -> Day {
        Day {
            date: date.to_owned(),
            from: to - DAY,
            to,
            figures: figures.iter().map(|(k, v)| ((*k).to_owned(), *v)).collect(),
            ..Day::default()
        }
    }

    #[test]
    fn each_figure_is_held_against_the_day_a_week_before() {
        let days = [
            day(
                "2026-11-06",
                TO - 7 * DAY + 600,
                &[
                    ("oom.cgroup", 2.0),
                    ("pressure.cpu.jobs", 35.0),
                    ("pressure.cpu.app", 0.5),
                ],
            ),
            day("2026-11-12", TO - DAY, &[("oom.cgroup", 40.0)]),
            day(
                "2026-11-13",
                TO,
                &[
                    ("oom.cgroup", 10.0),
                    ("pressure.cpu.jobs", 20.0),
                    ("pressure.cpu.app", 0.5),
                    ("oom.machine", 0.0),
                ],
            ),
        ];
        assert_eq!(
            weeks(&days),
            Some(Weeks {
                newest: "2026-11-13".to_owned(),
                before: Some("2026-11-06".to_owned()),
                oldest: "2026-11-06".to_owned(),
                worse: vec!["kills inside a slice's own memory limit went from 2 to 10".to_owned()],
                better: vec!["the agents' jobs' CPU pressure went from 35% to 20%".to_owned()],
                held: 3,
            }),
            "the newest day is held against the week before it, not the day before; \
             a figure only one of them read is left out"
        );
    }

    #[test]
    fn a_figure_either_day_kept_on_too_few_is_left_out() {
        // 78 drawers at 37 ms a week after 300 at 26, and 300 a week
        // after 78: neither week moved the launcher.
        let key = "launcher.drawers.presented";
        let drawers = |date: &str, to: i64, ms: f64, count: u32| {
            let mut day = day(date, to, &[(key, ms)]);
            day.counted.insert(key.to_owned(), count);
            day
        };
        let held = |then: u32, now: u32| {
            let days = [
                drawers("2026-12-10", TO - 7 * DAY, 26.0, then),
                drawers("2026-12-17", TO, 37.0, now),
            ];
            weeks(&days).map(|weeks| (weeks.worse.len(), weeks.held))
        };
        assert_eq!(
            [held(300, 78), held(78, 300), held(300, 300)],
            [Some((0, 0)), Some((0, 0)), Some((1, 1))],
            "a day of too few was held against a week before, or a day to one, or two \
             days of enough weren't"
        );
    }

    #[test]
    fn a_figure_held_to_no_days_is_left_out() {
        // 17 December's changes read 41 ms on 84, and the panel's 31 on
        // 48: which places changed moved them, not the week.
        let changes = "launcher.changes.presented";
        let panel = "launcher.changes.presented.on.eDP-1@120Hz";
        let days = [
            day(
                "2026-12-10",
                TO - 7 * DAY,
                &[(changes, 22.0), (panel, 22.0)],
            ),
            day("2026-12-17", TO, &[(changes, 41.0), (panel, 31.0)]),
        ];
        assert_eq!(
            weeks(&days).map(|weeks| (weeks.worse, weeks.held)),
            Some((vec![], 0)),
            "a daemon's changes, the day's or a screen's, were held against a week before"
        );
    }

    #[test]
    fn with_no_day_a_week_before_nothing_is_compared() {
        let days = [
            day("2026-11-11", TO - 2 * DAY, &[("oom.cgroup", 2.0)]),
            day("2026-11-13", TO, &[("oom.cgroup", 10.0)]),
        ];
        assert_eq!(
            weeks(&days),
            Some(Weeks {
                newest: "2026-11-13".to_owned(),
                before: None,
                oldest: "2026-11-11".to_owned(),
                ..Weeks::default()
            }),
            "two days apart is no week"
        );
        assert_eq!(weeks(&[]), None, "no day kept is no comparison");
    }
}
