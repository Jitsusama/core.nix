//! What the journal keeps of whether a run is meant to stay up: a restart
//! its manager scheduled, as for one started with `Restart=`, or a timer
//! of its name, whose turns it is. A run with neither is a one-off, read
//! at its own end by whoever started it. On 17 December the day told one
//! session nineteen failures, none of them news to it: five were one-offs
//! held only by the name it gave them, each of which had written its end
//! to its own log. How long a run lasted and the words of its name say
//! nothing here: an hourly that loops inside a one-off's start reads as a
//! one-off, and its starter is the one to start it as what it is.

use std::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;

use super::STARTED;
use crate::units::RESTART_SCHEDULED;

/// What the journal keeps of the runs it was asked of.
#[derive(Debug, Default)]
pub struct Standing {
    /// The units the journal was asked of. One it wasn't is no one-off.
    asked: BTreeSet<String>,
    /// Each unit a restart was scheduled for, by the boot it was in.
    restarted: BTreeSet<(String, String)>,
    /// When the timer of each unit's name first started in a boot, in
    /// microseconds since 1970.
    timers: BTreeMap<(String, String), i64>,
}

impl Standing {
    /// What the journal keeps of `asked`, from `journalctl -o json` of
    /// the restarts scheduled for each and the starts of the timer of
    /// each one's name. A line is believed whoever wrote it: one more
    /// can only have a failure told, never hide one.
    #[must_use]
    pub fn read(asked: BTreeSet<String>, json_lines: &str) -> Self {
        #[derive(Deserialize)]
        struct Entry {
            #[serde(rename = "MESSAGE_ID")]
            message: String,
            #[serde(rename = "UNIT")]
            unit: Option<String>,
            #[serde(rename = "USER_UNIT")]
            user_unit: Option<String>,
            #[serde(rename = "_BOOT_ID")]
            boot: String,
            #[serde(rename = "__REALTIME_TIMESTAMP")]
            at: String,
        }
        let mut standing = Self {
            asked,
            ..Self::default()
        };
        for entry in json_lines
            .lines()
            .filter_map(|l| serde_json::from_str::<Entry>(l).ok())
        {
            let Some(unit) = entry.user_unit.or(entry.unit) else {
                continue;
            };
            if entry.message == RESTART_SCHEDULED {
                standing.restarted.insert((entry.boot, unit));
            } else if let (STARTED, Some(stem), Ok(at)) = (
                entry.message.as_str(),
                unit.strip_suffix(".timer"),
                entry.at.parse::<i64>(),
            ) {
                let first = standing
                    .timers
                    .entry((entry.boot, format!("{stem}.service")))
                    .or_insert(at);
                *first = at.min(*first);
            }
        }
        standing
    }

    /// What `journalctl` matches to read what [`Standing::read`] is
    /// given of `asked`: for each manager's field, the restarts scheduled
    /// for each unit and the starts of the timer of its name.
    #[must_use]
    pub fn matches(asked: &BTreeSet<String>) -> Vec<String> {
        let timer = |unit: &String| {
            let stem = unit
                .rsplit_once('.')
                .map_or(unit.as_str(), |(stem, _)| stem);
            format!("{stem}.timer")
        };
        let mut matches = Vec::new();
        for field in ["USER_UNIT", "UNIT"] {
            for (message, units) in [
                (RESTART_SCHEDULED, asked.iter().cloned().collect::<Vec<_>>()),
                (STARTED, asked.iter().map(timer).collect()),
            ] {
                if !matches.is_empty() {
                    matches.push("+".to_owned());
                }
                matches.push(format!("MESSAGE_ID={message}"));
                matches.extend(units.iter().map(|unit| format!("{field}={unit}")));
            }
        }
        matches
    }

    /// Whether `unit`'s failure at `at`, in microseconds since 1970, in
    /// the boot `boot`, is a one-off run's: the journal was asked of it
    /// and keeps no restart scheduled for it in that boot and no timer
    /// of its name started there by then. A failure that says no boot or
    /// no time is none, so what can't be placed is told.
    #[must_use]
    pub fn one_off(&self, unit: &str, boot: Option<&str>, at: Option<i64>) -> bool {
        let (Some(boot), Some(at)) = (boot, at) else {
            return false;
        };
        let here = (boot.to_owned(), unit.to_owned());
        self.asked.contains(unit)
            && !self.restarted.contains(&here)
            && self.timers.get(&here).is_none_or(|first| *first > at)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A line of the journal's as [`Standing::read`] is given it.
    fn kept(message: &str, field: &str, unit: &str, boot: &str, at: i64) -> String {
        format!(
            "{{\"MESSAGE_ID\":\"{message}\",\"{field}\":\"{unit}\",\"_BOOT_ID\":\"{boot}\",\
             \"__REALTIME_TIMESTAMP\":\"{at}\"}}\n"
        )
    }

    #[test]
    fn a_run_is_a_one_off_with_no_restart_scheduled_and_no_timer_of_its_name() {
        let asked: BTreeSet<String> = ["tell", "keep", "turn", "late", "other", "gone"]
            .map(|stem| format!("x-{stem}.service"))
            .into();
        let lines = [
            kept(RESTART_SCHEDULED, "USER_UNIT", "x-keep.service", "b1", 900),
            kept(STARTED, "USER_UNIT", "x-turn.timer", "b1", 70),
            kept(STARTED, "USER_UNIT", "x-turn.timer", "b1", 50),
            // The system's manager names its units in its own field.
            kept(STARTED, "UNIT", "x-late.timer", "b1", 101),
            // Another boot's restart and timer say nothing of this one.
            kept(RESTART_SCHEDULED, "USER_UNIT", "x-other.service", "b0", 900),
            kept(STARTED, "USER_UNIT", "x-other.timer", "b0", 50),
            // A service's own start, or a timer's other message, is no timer.
            kept(STARTED, "USER_UNIT", "x-tell.service", "b1", 50),
            kept(
                "9d1aaa27d60140bd96365438aad20286",
                "USER_UNIT",
                "x-tell.timer",
                "b1",
                50,
            ),
            "not json\n".to_owned(),
        ]
        .concat();
        let standing = Standing::read(asked, &lines);
        let one_off = |stem: &str, boot: Option<&str>, at: Option<i64>| {
            standing.one_off(&format!("x-{stem}.service"), boot, at)
        };
        let at = |stem: &str, at: i64| one_off(stem, Some("b1"), Some(at));
        assert_eq!(
            ["tell", "gone", "other", "late"].map(|stem| at(stem, 100)),
            [true; 4],
            "a run with no restart and no timer in its boot before it failed, or one \
             whose timer started only after, wasn't a one-off"
        );
        assert_eq!(
            [
                at("keep", 100),
                at("turn", 100),
                at("turn", 50),
                at("late", 101)
            ],
            [false; 4],
            "a run a restart was scheduled for, or a turn of a timer started by the \
             time it failed, was taken for a one-off"
        );
        assert!(
            at("turn", 49),
            "a failure before its name's timer first started was that timer's turn"
        );
        assert_eq!(
            [
                at("unasked", 100),
                one_off("tell", None, Some(100)),
                one_off("tell", Some("b1"), None),
                Standing::default().one_off("x-tell.service", Some("b1"), Some(100)),
            ],
            [false; 4],
            "a run the journal wasn't asked of, or a failure that says no boot or no \
             time, was taken for a one-off"
        );
    }

    #[test]
    fn the_journal_is_asked_of_each_runs_restarts_and_its_names_timer() {
        let asked = BTreeSet::from(["a-1.service".to_owned(), "b.service".to_owned()]);
        let restart = format!("MESSAGE_ID={RESTART_SCHEDULED}");
        let start = format!("MESSAGE_ID={STARTED}");
        assert_eq!(
            Standing::matches(&asked),
            [
                restart.as_str(),
                "USER_UNIT=a-1.service",
                "USER_UNIT=b.service",
                "+",
                start.as_str(),
                "USER_UNIT=a-1.timer",
                "USER_UNIT=b.timer",
                "+",
                restart.as_str(),
                "UNIT=a-1.service",
                "UNIT=b.service",
                "+",
                start.as_str(),
                "UNIT=a-1.timer",
                "UNIT=b.timer",
            ],
            "the matches weren't each unit's restarts and its timer's starts, in each \
             manager's field, one group or the other"
        );
    }
}
