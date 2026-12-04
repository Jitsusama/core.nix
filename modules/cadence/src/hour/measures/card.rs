//! What the hour reads off the tick's card: whether it is fresh enough to
//! be the truth, the medians its lines print, and merge to on from them,
//! less the time a hold on core's switches kept merges off his machine.
//! The card changes with the tick's wording, not with any one measure.

use serde::{Deserialize, Serialize};

use super::{Class, Measure, median};

/// The key of the minutes merges waited while a hold on core's switches
/// stood, charged to whoever holds it.
pub const HELD_BY_A_HOLD: &str = "held-by-a-switch-hold";

/// How much of a hold's reason a measure's line says.
const WHY_AT_MOST: usize = 120;

/// A hold on core's switches, as the switches' owner writes it while it
/// stands: core kept at `rev` on purpose by `by`, for `why`, since
/// `since` in RFC 3339.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoreHold {
    pub rev: String,
    pub by: String,
    pub why: String,
    pub since: String,
}

impl CoreHold {
    /// The hold `text` writes, or none when it names no hold, or one whose
    /// holder doesn't read as an address or whose start doesn't read as a
    /// moment, since its time would be charged to nobody, or from nowhere.
    /// The merges then keep their whole wait, as before holds were read.
    #[must_use]
    pub fn read(text: &str) -> Option<Self> {
        let hold: Self = serde_json::from_str(text).ok()?;
        (crate::hour::owing::address(&hold.by) && hold.since_at().is_some()).then_some(hold)
    }

    /// When it began, in seconds.
    fn since_at(&self) -> Option<i64> {
        self.since
            .parse::<jiff::Timestamp>()
            .ok()
            .map(jiff::Timestamp::as_second)
    }

    /// What a measure's line says of it, its reason on one line and cut.
    fn said(&self) -> String {
        let why: String = self
            .why
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .replace(['"', '`'], "'")
            .chars()
            .take(WHY_AT_MOST)
            .collect();
        format!(
            "core held at {} by {} since {}: {why}",
            self.rev.chars().take(12).collect::<String>(),
            self.by,
            self.since
        )
    }
}

/// The hold on core's switches as the hour sees it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hold<'a> {
    /// None stands, and none ended since the last hour.
    None,
    /// One stands now.
    Standing(&'a CoreHold),
    /// One stood at the last hour and has lifted since, at the switch that
    /// carried core past it.
    Ended(&'a CoreHold),
}

/// How long a card stays the truth: three of the tick's five-minute runs.
pub const CARD_FRESH_FOR: i64 = 15 * 60;

/// The tick's `card`, drawn at `drawn` in seconds, if drawn within
/// [`CARD_FRESH_FOR`] of `now`, else nothing, so the hour leaves out what
/// it measures rather than repeat it. On 18 November, the tick stopped,
/// the hour said at 05:10 that three merges a 04:21 switch carried weren't on.
#[must_use]
pub fn card_if_fresh(card: String, drawn: Option<i64>, now: i64) -> String {
    match drawn {
        Some(at) if (0..=CARD_FRESH_FOR).contains(&(now - at)) => card,
        _ => String::new(),
    }
}

/// The median the tick's card gives on the line opening with `label`,
/// such as `Merge to on (target median 18): median 37.9, ...`, and the
/// target it names.
#[must_use]
pub fn card_median(card: &str, label: &str) -> Option<(f64, f64)> {
    let line = card.lines().find(|line| line.starts_with(label))?;
    Some((
        card_number(line, "): median ")?,
        card_number(line, "target median ")?,
    ))
}

/// The card's median minutes from a change's last commit to its merge,
/// held to the card's own target and owned by `owner`, or none when the
/// card has no such row.
#[must_use]
pub fn commit_to_merge(card: &str, owner: &str) -> Option<Measure> {
    let (median, target) = card_median(card, "Last commit to merge")?;
    Some(Measure {
        key: "commit-to-merge".to_owned(),
        class: Class::Ship,
        says: "median minutes from last commit to merge".to_owned(),
        now: median,
        target: Some(target),
        owner: owner.to_owned(),
        behind: Vec::new(),
    })
}

/// The number a card's `line` prints right after `after`.
fn card_number(line: &str, after: &str) -> Option<f64> {
    let rest = &line[line.find(after)? + after.len()..];
    let end = rest
        .find(|c: char| !(c.is_ascii_digit() || c == '.'))
        .unwrap_or(rest.len());
    rest[..end].parse().ok()
}

/// Merge to on from the card, as a measure owned by `owner`: the card's
/// median where a switch landed in its hour, else the median of the merges
/// not on yet, each at its wait so far, which each has taken at least; so
/// an hour with no switch reads its waits rather than nothing. The three
/// longest waits are named behind it either way.
///
/// A `hold` on core's switches is charged to its holder, not to `owner`,
/// as [`HELD_BY_A_HOLD`]: while one stands, each wait's minutes since it
/// began are held, and merge to on reads only the rest. Where the switch
/// that ended one landed in the hour, the card's median is of merges that
/// hold kept back, so it is the holder's, and merge to on reads the waits
/// still left. From 04:47 to past 08:00 on 4 December core was held at
/// 48cbfcc2 until mycelium's lock relanded, and merge to on read 75
/// against 18, asked of the net's owner, whose train had merged on time.
#[must_use]
#[expect(
    clippy::cast_precision_loss,
    reason = "a hold's minutes, far below 2^52"
)]
pub fn merge_to_on(card: &str, owner: &str, hold: Hold<'_>, now: i64) -> Vec<Measure> {
    let label = "Merge to on";
    let Some(line) = card.lines().find(|line| line.starts_with(label)) else {
        return Vec::new();
    };
    let Some(target) = card_number(line, "target median ") else {
        return Vec::new();
    };
    // The card prints `#4534 2 min, #4533 14 min, ...`, shortest first.
    let mut waits: Vec<(&str, f64)> = card
        .lines()
        .find_map(|line| line.trim_start().strip_prefix("not on yet: "))
        .into_iter()
        .flat_map(|list| list.split(", "))
        .filter_map(|wait| {
            let (pr, minutes) = wait.split_once(' ')?;
            Some((pr, minutes.strip_suffix(" min")?.parse().ok()?))
        })
        .collect();
    waits.sort_by(|a, b| b.1.total_cmp(&a.1));
    // Each wait's minutes since a standing hold began are the holder's.
    let held_for = match hold {
        Hold::Standing(hold) => hold
            .since_at()
            .map_or(0.0, |since| ((now - since) / 60).max(0) as f64),
        Hold::None | Hold::Ended(_) => 0.0,
    };
    let kept_back: Vec<(&str, f64)> = waits.iter().map(|(pr, m)| (*pr, m.min(held_for))).collect();
    let mut rest: Vec<(&str, f64)> = waits
        .iter()
        .map(|(pr, m)| (*pr, m - m.min(held_for)))
        .collect();
    rest.sort_by(|a, b| b.1.total_cmp(&a.1));
    let median_of = |waits: &[(&str, f64)]| {
        let mut minutes: Vec<f64> = waits.iter().map(|(_, m)| *m).collect();
        minutes.sort_by(f64::total_cmp);
        median(&minutes)
    };
    let switched = card_median(card, label).map(|(median_on, _)| median_on);
    let (on, carried_held) = match (switched, hold) {
        (Some(median_on), Hold::Ended(_)) => (None, Some(median_on)),
        (Some(median_on), _) => (Some(median_on), None),
        (None, _) => (None, None),
    };
    let mut measures = Vec::new();
    let now_on = match on {
        Some(median_on) => Some(median_on),
        None if rest.is_empty() => None,
        None => Some(median_of(&rest)),
    };
    if let Some(now_on) = now_on {
        measures.push(Measure {
            key: "merge-to-on".to_owned(),
            class: Class::Ship,
            says: "median minutes from merge to on his machine, those not on yet at their wait \
                   so far, less a switch hold's"
                .to_owned(),
            now: now_on,
            target: Some(target),
            owner: owner.to_owned(),
            behind: rest
                .iter()
                .take(3)
                .map(|(pr, minutes)| format!("{pr} waiting {minutes} min"))
                .collect(),
        });
    }
    let holder = match hold {
        Hold::Standing(hold) if held_for > 0.0 && !waits.is_empty() => hold,
        Hold::Ended(hold) if carried_held.is_some() => hold,
        _ => return measures,
    };
    // Only a standing hold's waits are split; the switch ending one is
    // charged its median whole.
    let mut most_held = if carried_held.is_some() {
        Vec::new()
    } else {
        kept_back.clone()
    };
    most_held.sort_by(|a, b| b.1.total_cmp(&a.1));
    measures.push(Measure {
        key: HELD_BY_A_HOLD.to_owned(),
        class: Class::Ship,
        says: "median minutes merges not on yet waited while a switch hold stood, or those \
               the switch ending one carried"
            .to_owned(),
        now: carried_held.unwrap_or_else(|| median_of(&kept_back)),
        target: Some(target),
        owner: holder.by.clone(),
        behind: std::iter::once(holder.said())
            .chain(
                most_held
                    .iter()
                    .take(3)
                    .map(|(pr, minutes)| format!("{pr} held {minutes} min")),
            )
            .collect(),
    });
    measures
}
