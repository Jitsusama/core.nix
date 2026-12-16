//! Which of this machine's cells are overloaded: sent far more in the
//! hour than their share.
//!
//! The design's aim is a busiest cell that hears under 15 messages an
//! hour. On 15 December the busiest heard 212 an hour all day, and in
//! one hour read on a worker machine the median cell heard 5 while two
//! heard 66 and 67. So a cell is overloaded once it was sent at least
//! [`Bars::floor`] in the hour, four times the aim, and at least
//! [`Bars::times`] what the median cell was. Both, so a quiet realm's
//! busiest cell is no strain and a loud realm's ordinary one isn't
//! either.
//!
//! It stays overloaded until it was sent under half the floor, so a cell
//! at the bar doesn't stand and ease by turns, each a need. A cell that
//! is no longer this machine's, having ended, parked or moved, eases
//! here: where it went, that machine's reader judges it.

use std::collections::BTreeMap;

/// The bars a cell's hour is held to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bars {
    /// The fewest messages an overloaded cell was sent in the hour.
    pub floor: u32,
    /// How many times what the median cell was sent it was sent, at
    /// least.
    pub times: u32,
}

impl Default for Bars {
    fn default() -> Self {
        Self {
            floor: 60,
            times: 4,
        }
    }
}

/// The most cells of one machine that stand overloaded at once, the
/// most sent first; one more is left unjudged until another eases.
pub const MOST: usize = 16;

/// Why a cell that stood overloaded no longer does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Eased {
    /// It was sent under half the floor in the hour.
    Fell,
    /// It is no longer a live cell of this machine.
    Gone,
}

/// A cell that stands overloaded: since when, and its last hour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stands {
    /// When it first stood so, in seconds since the epoch.
    pub since: u64,
    /// How many messages it was sent in the hour last read.
    pub heard: u32,
    /// What the median cell was sent in that hour.
    pub median: u32,
}

/// What one reading changed.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Judged {
    /// Every cell that stands overloaded now, by its address.
    pub stands: BTreeMap<String, Stands>,
    /// Those of them that didn't before.
    pub newly: Vec<String>,
    /// Those that did before and don't now, with why and what each was
    /// sent in the hour.
    pub eased: Vec<(String, Eased, u32)>,
}

/// What the median cell was sent, among the cells sent anything: the
/// upper of the two middle ones where they are even, and none where no
/// cell was sent anything.
#[must_use]
pub fn median(folded: &BTreeMap<String, u32>) -> u32 {
    let mut sent: Vec<u32> = folded
        .values()
        .copied()
        .filter(|&count| count > 0)
        .collect();
    sent.sort_unstable();
    sent.get(sent.len() / 2).copied().unwrap_or_default()
}

/// Judges this machine's cells, `own`, by what each cell was sent in
/// the hour, `folded`, against those that stood overloaded before,
/// `was`, as of `now` in seconds since the epoch.
#[must_use]
pub fn judge(
    bars: Bars,
    own: &[String],
    folded: &BTreeMap<String, u32>,
    was: &BTreeMap<String, Stands>,
    now: u64,
) -> Judged {
    let median = median(folded);
    let sent = |address: &str| folded.get(address).copied().unwrap_or_default();
    let mut judged = Judged::default();
    for (address, stood) in was {
        let heard = sent(address);
        if !own.contains(address) {
            judged.eased.push((address.clone(), Eased::Gone, heard));
        } else if heard.saturating_mul(2) < bars.floor {
            judged.eased.push((address.clone(), Eased::Fell, heard));
        } else {
            let stands = Stands {
                heard,
                median,
                ..*stood
            };
            judged.stands.insert(address.clone(), stands);
        }
    }
    let mut over: Vec<(&String, u32)> = own
        .iter()
        .filter(|address| !was.contains_key(*address))
        .map(|address| (address, sent(address)))
        .filter(|&(_, heard)| {
            heard >= bars.floor && heard >= bars.times.saturating_mul(median.max(1))
        })
        .collect();
    // The most sent first, and by address among those sent alike, so
    // which are left past the bound is the same however they were listed.
    over.sort_by(|one, other| other.1.cmp(&one.1).then(one.0.cmp(other.0)));
    for (address, heard) in over {
        if judged.stands.len() >= MOST {
            break;
        }
        let stands = Stands {
            since: now,
            heard,
            median,
        };
        judged.stands.insert(address.clone(), stands);
        judged.newly.push(address.clone());
    }
    judged
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::counts as sent;

    const NOW: u64 = 1_797_395_400;

    fn own(addresses: &[&str]) -> Vec<String> {
        addresses
            .iter()
            .map(|&address| address.to_owned())
            .collect()
    }

    /// An hour like the one read on a worker machine: most cells sent a
    /// few, two sent ten times that.
    fn hour() -> BTreeMap<String, u32> {
        sent(&[
            ("HARBOR", 66),
            ("SKIFF1", 67),
            ("TERN01", 48),
            ("QUIET1", 5),
            ("QUIET2", 5),
            ("QUIET3", 6),
            ("QUIET4", 2),
        ])
    }

    fn judged(own_cells: &[&str], folded: &BTreeMap<String, u32>) -> Judged {
        judge(
            Bars::default(),
            &own(own_cells),
            folded,
            &BTreeMap::new(),
            NOW,
        )
    }

    #[test]
    fn the_median_is_of_the_cells_sent_anything() {
        assert_eq!(median(&hour()), 6, "of 2 5 5 6 48 66 67");
        assert_eq!(median(&sent(&[("HARBOR", 0), ("SKIFF1", 9)])), 9);
        assert_eq!(median(&sent(&[("HARBOR", 2), ("SKIFF1", 9)])), 9);
        assert_eq!(median(&sent(&[])), 0);
    }

    #[test]
    fn a_cell_of_this_machine_sent_far_more_than_its_share_newly_stands() {
        let judged = judged(&["HARBOR", "TERN01", "QUIET1"], &hour());
        assert_eq!(judged.newly, ["HARBOR"]);
        assert_eq!(
            judged.stands["HARBOR"],
            Stands {
                since: NOW,
                heard: 66,
                median: 6
            }
        );
        assert!(judged.eased.is_empty(), "nothing stood before");
    }

    #[test]
    fn a_cell_of_another_machine_is_never_judged_here() {
        let judged = judged(&["QUIET1"], &hour());
        assert!(
            judged.stands.is_empty(),
            "SKIFF1 runs elsewhere: {judged:?}"
        );
    }

    #[test]
    fn a_cell_under_the_floor_or_within_a_few_times_the_median_is_no_strain() {
        // Sent 59 where the median is 2: far over its share, under the
        // floor.
        let quiet = sent(&[("HARBOR", 59), ("QUIET1", 2), ("QUIET2", 2)]);
        assert!(
            judged(&["HARBOR"], &quiet).stands.is_empty(),
            "a cell sent under the floor stands overloaded"
        );
        // Sent 90 where the median is 30: over the floor, three times
        // its share.
        let loud = sent(&[("HARBOR", 90), ("QUIET1", 30), ("QUIET2", 30)]);
        assert!(
            judged(&["HARBOR"], &loud).stands.is_empty(),
            "a cell sent three times the median stands overloaded"
        );
        // At both bars to the message.
        let at = sent(&[("HARBOR", 60), ("QUIET1", 15), ("QUIET2", 15)]);
        assert_eq!(judged(&["HARBOR"], &at).newly, ["HARBOR"]);
    }

    #[test]
    fn a_cell_that_stood_stays_until_it_is_sent_under_half_the_floor() {
        let before = Stands {
            since: NOW - 600,
            heard: 66,
            median: 6,
        };
        let was: BTreeMap<String, Stands> = [("HARBOR".to_owned(), before)].into();
        let own = own(&["HARBOR"]);
        // Under the floor and under four times the median, and still
        // at half the floor.
        let easing = sent(&[("HARBOR", 30), ("QUIET1", 20), ("QUIET2", 20)]);
        let stays = judge(Bars::default(), &own, &easing, &was, NOW);
        assert_eq!(
            stays.stands["HARBOR"],
            Stands {
                since: NOW - 600,
                heard: 30,
                median: 20
            },
            "it keeps when it first stood and takes the hour's counts"
        );
        assert!(
            stays.newly.is_empty() && stays.eased.is_empty(),
            "{stays:?}"
        );
        let eased = sent(&[("HARBOR", 29), ("QUIET1", 20)]);
        let falls = judge(Bars::default(), &own, &eased, &was, NOW);
        assert!(falls.stands.is_empty(), "{falls:?}");
        assert_eq!(falls.eased, [("HARBOR".to_owned(), Eased::Fell, 29)]);
    }

    #[test]
    fn a_cell_that_stood_and_is_no_longer_this_machine_s_eases_as_gone() {
        let before = Stands {
            since: NOW - 600,
            heard: 66,
            median: 6,
        };
        let was: BTreeMap<String, Stands> = [("HARBOR".to_owned(), before)].into();
        let goes = judge(Bars::default(), &own(&["QUIET1"]), &hour(), &was, NOW);
        assert!(goes.stands.is_empty(), "{goes:?}");
        assert_eq!(goes.eased, [("HARBOR".to_owned(), Eased::Gone, 66)]);
    }

    #[test]
    fn no_more_than_the_bound_stand_at_once_and_the_most_sent_stand_first() {
        let names: Vec<String> = (0..20).map(|each| format!("CELL{each:02}")).collect();
        let mut folded: BTreeMap<String, u32> = names
            .iter()
            .enumerate()
            .map(|(each, name)| (name.clone(), 100 + u32::try_from(each).unwrap_or_default()))
            .collect();
        // Enough quiet cells that the median is theirs.
        for each in 0..30 {
            folded.insert(format!("QUIET{each:02}"), 1);
        }
        let judged = judge(Bars::default(), &names, &folded, &BTreeMap::new(), NOW);
        assert_eq!(judged.stands.len(), MOST);
        assert_eq!(judged.newly.first().map(String::as_str), Some("CELL19"));
        assert!(
            !judged.stands.contains_key("CELL03"),
            "the four sent least wait: {:?}",
            judged.newly
        );
    }
}
