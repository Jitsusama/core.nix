//! Whether the card's red lines fall: the measures past their targets this
//! hour against the same hour a week before. On 26 November Joel asked
//! that "we have various self improvement loops built in"; a loop that
//! only counts can show the same red lines every hour for a week, so the
//! loop itself is judged by its red lines falling, and its keeper is asked
//! when they haven't.

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use super::measures::{
    BY_CLASS, Class, HELD_BY_A_HOLD, Measure, count, idle_asked, rounds, to_see, uncarried, wear,
};
use crate::DAY;

/// The measure's key, from one hour to the next.
pub const KEY: &str = "red-lines-falling";

/// Who answers for the loop's own cadence.
const KEEPER: &str = crate::KEEPER;

/// How far back the hour it is held against lies.
const WEEK: i64 = 7 * DAY;

/// How far from a week back a kept hour may lie and still stand for it,
/// so a timer firing late or an hour missed doesn't leave it unjudged.
const NEAR: i64 = 90 * 60;

/// How long a kept hour is kept: a week, and the slack beside it.
const KEPT_FOR: i64 = WEEK + NEAR;

/// One hour's count, kept a week so a later hour is held against it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hour {
    /// When, in seconds.
    pub at: i64,
    /// How many measures were past their targets.
    pub red: usize,
    /// How many were unjudged, as one whose figure couldn't be read is,
    /// so a line gone unread isn't taken for a line fixed.
    pub unjudged: usize,
    /// How many measures there were at all, so a source that made none
    /// this hour, as code health's file unread, isn't taken for its red
    /// lines fixed. Those made only while red, one for each merge whose
    /// rounds past five caught nothing, aren't counted, since one gone is
    /// one fixed. An hour kept before this was counted reads nought.
    #[serde(default)]
    pub seen: usize,
}

/// The measures made only while they are red, so their going is a fall.
const ONLY_RED: [&str; 1] = [rounds::FRUITLESS];

/// The measures shown and never judged that came after the hours were
/// first kept: none can be a red line, so none gone unjudged is a red
/// line gone unread. Counted, each would leave this measure unjudged for
/// the week after it first shows, with one more unjudged than the hour a
/// week back, as the count of sessions by class would have. Those shown
/// so from the start were in every kept hour's count and stay in it. The
/// page's test holds each line it lists as never judged to this list or
/// to those; one made by a reader of its own it doesn't see.
pub(super) const SHOWN_ONLY: [&str; 6] = [
    BY_CLASS,
    idle_asked::KEY,
    uncarried::OPEN_WORK,
    uncarried::ASKS,
    to_see::UNSAID,
    to_see::named::KEY,
];

/// This hour's count at `now`, in seconds, of `measures`, this one left
/// out, since it can't count itself, and a worn drive left out, since it
/// stays red until it's replaced and would keep the count from ever
/// reaching none. A switch hold's holder's line left unjudged is left out
/// too: it keeps its holder's ask open while the hold charges nothing, so
/// it was read, and is no line gone unread. Those [`SHOWN_ONLY`] are
/// left out as well, and so is the line of a hand's hour told nothing of
/// the open work's counts ([`uncarried::untold`]): no timer's hour makes
/// it, so counted it was one more unjudged than any hour a week back.
#[must_use]
pub fn hour(measures: &[Measure], now: i64) -> Hour {
    let others = || {
        measures.iter().filter(|m| {
            m.key != KEY
                && m.key != wear::WORN
                && !SHOWN_ONLY.contains(&m.key.as_str())
                && !(m.key == HELD_BY_A_HOLD && m.target.is_none())
                && !uncarried::untold(m)
        })
    };
    Hour {
        at: now,
        red: others().filter(|m| m.past().is_some()).count(),
        unjudged: others().filter(|m| m.target.is_none()).count(),
        seen: others()
            .filter(|m| !ONLY_RED.iter().any(|key| m.key.starts_with(key)))
            .count(),
    }
}

/// The measure for `this` hour, against the hours `kept`. It must hold
/// fewer red lines than the hour nearest a week back, or none where none
/// were. With no hour kept near enough a week back it's shown unjudged
/// until one is, and so it is while more measures go unjudged than then,
/// or fewer are made at all, since a line that couldn't be read, or whose
/// source made none, leaves the red ones and would read as falling while
/// nothing was looked at.
#[must_use]
pub fn falling(kept: &[Hour], this: Hour) -> Measure {
    let now = this.at;
    let then = kept
        .iter()
        .filter(|h| (h.at - (now - WEEK)).abs() <= NEAR)
        .min_by_key(|h| (h.at - (now - WEEK)).abs());
    let since = kept.iter().map(|h| h.at).min();
    let unread = |then: &Hour| this.unjudged + then.seen.saturating_sub(this.seen);
    let (target, behind) = match (then, since) {
        (Some(then), _) if unread(then) > then.unjudged => (
            None,
            vec![format!(
                "unjudged while more measures go unjudged or unmade than a week back, at {}: \
                 {} then, {} this hour",
                when(then.at),
                then.unjudged,
                unread(then)
            )],
        ),
        (Some(then), _) => (
            Some(count(then.red.saturating_sub(1))),
            vec![format!(
                "a week back, at {}: {}; this hour: {}",
                when(then.at),
                then.red,
                this.red
            )],
        ),
        (None, Some(since)) => (
            None,
            vec![format!(
                "unjudged until a week is kept; kept since {}",
                when(since)
            )],
        ),
        (None, None) => (None, vec!["unjudged until a week is kept".to_owned()]),
    };
    Measure {
        key: KEY.to_owned(),
        class: Class::Functional,
        says: "measures past their targets this hour, which must be fewer than a week back"
            .to_owned(),
        now: count(this.red),
        target,
        owner: KEEPER.to_owned(),
        behind,
    }
}

/// Why the fall of a hand's hour handed no named work goes unjudged.
const BY_HAND: &str = "unjudged in a hand's hour handed no named work: his rule on landings, \
                       which the timer's hour judges, is in none of its counts, so it is held \
                       against no hour and isn't kept";

/// Whether `measures` are those of a hand's hour that sends and was
/// handed no named work ([`to_see::untold`]): his rule on landings,
/// which every timer's hour judges, red or not, is left unjudged.
fn by_hand(measures: &[Measure]) -> bool {
    measures.iter().any(to_see::untold)
}

/// The fall's measure for the hour at `now` whose `measures` these are,
/// against the hours `before`, and the hours to keep after it. A hand's
/// hour handed no named work ([`by_hand`]) counts one red line fewer
/// wherever his rule is red, with nothing fixed: judged on that count
/// it read as a fall and marked the keeper's ask back in, which the
/// next timed hour ended as fallen (its round, F14), and kept it held a
/// later hour to a count one short, or one unjudged line too many. So
/// its fall goes unjudged, saying why, and it isn't kept.
#[must_use]
pub fn judged(before: &[Hour], measures: &[Measure], now: i64) -> (Measure, Vec<Hour>) {
    let this = hour(measures, now);
    let fall = falling(before, this);
    if by_hand(measures) {
        let unjudged = Measure {
            target: None,
            behind: vec![BY_HAND.to_owned()],
            ..fall
        };
        return (unjudged, before.to_vec());
    }
    (fall, kept(before, this))
}

/// When `at`, in seconds, was, as a moment in UTC, since it lies a week
/// back, where the card's local clock alone would leave the day unsaid.
fn when(at: i64) -> String {
    Timestamp::from_second(at).map_or_else(|_| at.to_string(), |t| t.to_string())
}

/// The hours to keep after `this` one: those `kept` within a week and its
/// slack before it, and this one.
#[must_use]
pub fn kept(kept: &[Hour], this: Hour) -> Vec<Hour> {
    let mut next: Vec<Hour> = kept
        .iter()
        .copied()
        .filter(|h| h.at > this.at - KEPT_FOR && h.at < this.at)
        .collect();
    next.push(this);
    next
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: i64 = 1_800_000_000;

    fn past(key: &str) -> Measure {
        Measure {
            key: key.to_owned(),
            class: Class::Ship,
            says: String::new(),
            now: 2.0,
            target: Some(0.0),
            owner: "OWNER".to_owned(),
            behind: Vec::new(),
        }
    }

    const fn at(at: i64, red: usize) -> Hour {
        Hour {
            at,
            red,
            unjudged: 0,
            seen: 20,
        }
    }

    #[test]
    fn the_lines_must_fall_below_the_hour_a_week_back_or_their_keeper_is_asked() {
        let week = [at(NOW - WEEK - 600, 5), at(NOW - DAY, 9)];
        let same = falling(&week, at(NOW, 5));
        assert!(
            same.past().is_some() && same.owner == KEEPER,
            "as many red lines as a week back read as falling: {same:?}"
        );
        let fewer = falling(&week, at(NOW, 4));
        assert_eq!(
            fewer.past(),
            None,
            "fewer red lines than a week back read as not falling"
        );
        let none = falling(&[at(NOW - WEEK, 0)], at(NOW, 0));
        assert_eq!(
            none.past(),
            None,
            "no red lines a week back and none now read as past"
        );
    }

    #[test]
    fn the_hour_nearest_a_week_back_stands_for_it_within_its_slack() {
        let hours = [
            at(NOW - WEEK - NEAR, 1),
            at(NOW - WEEK + 300, 9),
            at(NOW - WEEK + NEAR, 1),
        ];
        let judged = falling(&hours, at(NOW, 5));
        assert_eq!(
            judged.target,
            Some(8.0),
            "an hour further from a week back stood for it: {judged:?}"
        );
        let edge = falling(&[at(NOW - WEEK - NEAR, 2)], at(NOW, 5));
        assert_eq!(
            edge.target,
            Some(1.0),
            "an hour at the edge of the slack didn't stand for a week back"
        );
    }

    #[test]
    fn with_no_hour_kept_near_a_week_back_it_is_shown_unjudged() {
        let young = falling(&[at(NOW - DAY, 3)], at(NOW, 7));
        assert!(
            young.target.is_none() && young.behind[0].contains("kept since"),
            "a measure with no week kept was judged: {young:?}"
        );
        let far = falling(&[at(NOW - WEEK - 3 * 3600, 3)], at(NOW, 7));
        assert!(
            far.target.is_none(),
            "an hour three hours off a week back stood for it"
        );
    }

    #[test]
    fn lines_gone_unread_since_a_week_back_leave_it_unjudged_not_falling() {
        let then = Hour {
            at: NOW - WEEK,
            red: 9,
            unjudged: 2,
            seen: 20,
        };
        let unread = Hour {
            at: NOW,
            red: 3,
            unjudged: 8,
            seen: 20,
        };
        let judged = falling(&[then], unread);
        assert!(
            judged.target.is_none() && judged.behind[0].contains("more measures go unjudged"),
            "red lines gone unread read as falling: {judged:?}"
        );
        let read = Hour {
            unjudged: 2,
            ..unread
        };
        assert_eq!(
            falling(&[then], read).target,
            Some(8.0),
            "as many unjudged as a week back left it unjudged"
        );
        let unmade = Hour {
            unjudged: 2,
            seen: 14,
            ..unread
        };
        let judged = falling(&[then], unmade);
        assert!(
            judged.target.is_none() && judged.behind[0].contains("2 then, 8 this hour"),
            "red lines whose source made no measures read as falling: {judged:?}"
        );
        let before = Hour { seen: 0, ..then };
        assert_eq!(
            falling(&[before], unmade).target,
            Some(8.0),
            "an hour kept before measures were counted left it unjudged"
        );
    }

    #[test]
    fn a_worn_drive_counts_in_none_of_the_hours_counts() {
        let mut unread = past(wear::WORN);
        unread.target = None;
        let this = hour(&[past(wear::WORN), unread], NOW);
        assert_eq!(
            (this.red, this.unjudged, this.seen),
            (0, 0, 0),
            "a worn drive, red until it's replaced, counted as a red line to fall, an \
             unjudged one or one seen"
        );
    }

    /// A hold's holder's line left unjudged was read, so it counts as no
    /// line gone unread, while the same line charged counts as any other.
    #[test]
    fn a_holders_unjudged_line_counts_as_no_line_unread() {
        let mut held = past(HELD_BY_A_HOLD);
        let charged = hour(&[past("a"), held.clone()], NOW);
        held.target = None;
        assert_eq!(
            (hour(&[past("a"), held], NOW), charged.red, charged.seen),
            (hour(&[past("a")], NOW), 2, 2),
            "a hold's line kept unjudged was counted as one unread or seen, or its charge \
             went uncounted"
        );
    }

    /// The count of sessions by class first showed on 7 December: every
    /// hour of the week after held one more unjudged than its hour a week
    /// back, which would have left the red lines unjudged all that week.
    #[test]
    fn a_line_only_ever_shown_leaves_the_fall_judged_the_week_it_first_shows() {
        // Named here, not taken from the list: one dropped from it fails.
        let shown = [
            BY_CLASS,
            uncarried::OPEN_WORK,
            uncarried::ASKS,
            to_see::UNSAID,
            to_see::named::KEY,
        ]
        .map(|key| Measure::unjudged(key, Class::Cells, String::new(), "O"));
        let before = hour(&[past("a")], NOW - WEEK);
        let mut measures = vec![past("a")];
        measures.extend(shown);
        // The open-work lines as the hour makes them, read and unread.
        let counts = r#"{"at": "1970-01-01T00:00:00Z", "open_work_no_live_owner": {"count": 3}}"#;
        let read = uncarried::lines(Ok(counts), 60, "O");
        assert!(
            read.len() == 3
                && read[..2]
                    .iter()
                    .all(|m| SHOWN_ONLY.contains(&m.key.as_str()))
                && read[2].target.is_some(),
            "the open-work lines the hour makes go by keys the fall still counts, or the \
             one saying they were read is judged no more: {read:?}"
        );
        let this = hour(&measures, NOW);
        assert_eq!(
            (this.red, this.unjudged, this.seen),
            (before.red, before.unjudged, before.seen),
            "a line shown and never judged was counted as one unread or one made"
        );
        assert_eq!(
            falling(&[before], this).target,
            Some(0.0),
            "the week a shown-only line first showed, the red lines went unjudged"
        );
        // Nor is the line of a hand's hour told nothing of the counts.
        let mut by_hand = uncarried::read(&uncarried::Source::Untold, true, NOW, "O");
        assert_eq!(by_hand.len(), 1, "an hour told nothing made no line");
        by_hand.push(past("a"));
        let counted = hour(&by_hand, NOW);
        assert_eq!(
            (counted.red, counted.unjudged, counted.seen),
            (before.red, before.unjudged, before.seen),
            "the line of an hour told nothing of the counts was counted"
        );
        // Any other line gone unjudged since still leaves it unjudged.
        let mut unread = past("b");
        unread.target = None;
        measures.push(unread);
        assert_eq!(
            falling(&[before], hour(&measures, NOW)).target,
            None,
            "a line gone unread beside a shown-only one was taken for a line fixed"
        );
    }

    /// His rule on landings is judged by every timer's hour. A hand's
    /// hour that sends, handed no named work, leaves it unjudged, so
    /// where the rule is red it counts one red line fewer with nothing
    /// fixed. Against a week back that held as many unjudged, it was
    /// judged on that count and read as a fall. Its fall goes unjudged,
    /// saying why, and it isn't kept. An hour whose file of named work
    /// didn't read is the timer's own: the file's line is red in it,
    /// and it is judged and kept as one told of a file that reads is.
    #[test]
    fn a_hands_hour_handed_no_named_work_is_neither_judged_nor_kept() {
        use to_see::tests::{HOUR, TEN, mesh, put};
        let dir = tempfile::tempdir().expect("the test's folder");
        for nth in 1..=3 {
            let said = mesh("WRITER1", &format!("core.nix#{nth}"), Some("none"), false);
            put(dir.path(), "2026-12-06", TEN + nth * HOUR, "WRITER1", &said);
        }
        let there = crate::mesh::Mesh {
            root: dir.path().to_owned(),
        };
        let now = (TEN + 4 * HOUR) / 1000;
        let none = dir.path().join("named.json");
        std::fs::write(&none, "{}").expect("a file naming no work");
        let none = none.to_string_lossy().into_owned();
        // A week back two lines were red and one went unjudged.
        let then = Hour {
            at: now - WEEK,
            red: 2,
            unjudged: 1,
            seen: 2,
        };
        let fell = |told: Option<&str>| {
            let told = |_: &str| told.map(str::to_owned);
            let unknown = &to_see::tests::unknown;
            let (lines, file) = to_see::measures(&there, now, "O", true, told, unknown);
            let mut all = vec![past("a")];
            all.extend(lines);
            all.extend(file);
            let (fall, keeps) = judged(&[then], &all, now);
            (fall.now, fall.target, fall.behind == [BY_HAND], keeps.len())
        };
        assert_eq!(
            [fell(Some(&none)), fell(None), fell(Some(""))],
            [
                (2.0, Some(1.0), false, 2),
                (1.0, None, true, 1),
                (2.0, Some(1.0), false, 2)
            ],
            "a hand's hour handed no named work was judged on one red line fewer or kept, \
             or a timer's hour, its file read or unread, wasn't judged and kept"
        );
    }

    /// An hour the open-work counts say nothing holds a red line for it,
    /// which the hour they are read again still makes, within its target:
    /// a line fixed, and no measure unmade.
    #[test]
    fn the_open_work_counts_read_again_is_a_line_fixed_and_none_unmade() {
        let with = |counts: Vec<Measure>| {
            let mut all = vec![past("a")];
            all.extend(counts);
            all
        };
        let stopped = with(uncarried::lines(
            Err("the sweep stopped".to_owned()),
            NOW,
            "O",
        ));
        let then = hour(&stopped, NOW - WEEK);
        let counts = r#"{"at": "1970-01-01T00:00:00Z", "open_work_no_live_owner": {"count": 3}}"#;
        let this = hour(&with(uncarried::lines(Ok(counts), 60, "O")), NOW);
        assert_eq!(
            [
                (then.red, then.unjudged, then.seen),
                (this.red, this.unjudged, this.seen)
            ],
            [(2, 0, 2), (1, 0, 2)],
            "the line saying the counts were read wasn't counted the same read or not"
        );
        assert_eq!(
            falling(&[then], this).target,
            Some(1.0),
            "the counts read again left the fall unjudged, as a measure unmade would"
        );
    }

    #[test]
    fn it_counts_every_measure_but_itself_and_keeps_a_week_of_hours() {
        let mut unjudged = past("c");
        unjudged.target = None;
        let fruitless = past(&format!("{}core.nix#1", rounds::FRUITLESS));
        let measures = [past("a"), past("b"), past(KEY), unjudged, fruitless];
        let this = hour(&measures, NOW);
        assert_eq!(
            (this.red, this.unjudged, this.seen),
            (3, 1, 3),
            "the measure counted itself, missed one past or unjudged, or counted one made \
             only while red as made"
        );
        // Three such lines a week back, all fixed and so gone: a fall.
        let then = Hour {
            at: NOW - WEEK,
            red: 5,
            unjudged: 1,
            seen: 3,
        };
        let fixed = hour(&measures[..4], NOW);
        assert_eq!(
            falling(&[then], fixed).target,
            Some(4.0),
            "red lines made only while red, gone once fixed, left the fall unjudged"
        );
        let old = [at(NOW - KEPT_FOR - 1, 1), at(NOW - DAY, 2), at(NOW + 60, 3)];
        assert_eq!(
            kept(&old, at(NOW, 4)),
            [at(NOW - DAY, 2), at(NOW, 4)],
            "an hour past a week and its slack, or one after now, was kept"
        );
    }
}
