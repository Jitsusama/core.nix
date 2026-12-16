//! Whether a miss whose check merged is still held open by a measure the
//! check names: a merge closes a miss only once that measure judges it gone.

use super::asked::Seen;
use super::{Class, Measure, closed, first_owner, left_unfixed, lines, named_as};

/// The keys of the hour's measures a check can name to hold its miss.
/// Only a key with a hyphen is one, since a bare key such as broken is also
/// a word a check's prose uses. They are listed rather than read from the
/// hour, so a measure the hour didn't make still holds its miss.
const JUDGES: &[&str] = &[
    "cells-idle",
    "cells-parked-done",
    "commit-to-merge",
    "map-cells",
    "merge-to-on",
    "mycelium-to-lock",
    "pains-open",
    "quarantine-undated",
    "quests-cells-ended",
    "quests-parked-past-start",
    "quests-without-cells",
    "reports-unasked",
];

/// What a miss's card line carries after its owner once its check merged
/// and a measure still holds it open; the card and the owner's note read it.
pub const HELD: &str = ", though its check ";

/// Why a measure holds a miss when it couldn't look: the hour's own
/// blindness, which the miss's owner can't move, so it isn't counted.
pub const BLIND: [&str; 2] = ["wasn't read this hour", "can't judge it yet"];

/// Holds open each miss whose check names one of the hour's measures by
/// its key, until that measure is judged and within its target: a merged
/// check that can't judge yet, or still finds the fault, hasn't fixed it.
/// At 02:10 on 17 November the card told Joel his 20:37 miss was fixed on
/// core #5252's merge, while its map-cells read unjudged until the map's own
/// check merged. A key is one of `JUDGES`, or any hyphenated key the hour
/// made, so a new measure holds its miss before the list names it, named
/// whole in any case; one of `JUDGES` the hour didn't make, as on a look by
/// hand with no realm, holds it too. A zone's keys, `clean:repo:measure`,
/// are named by no check. Only a miss the `last` hour didn't judge gone is
/// held: one on its open lines, or one it neither told fixed nor held
/// caught, whose check so merged before any hour listed it open, which
/// #8246 held caught whatever its measure read (its round, F1, F12, F19).
/// One the last hour told fixed or held caught was judged gone, so a later
/// drift of its measure for another cause doesn't reopen it; nor is one
/// held, where it wasn't open last hour, that its owner said was none or
/// the listener closed on its fix. With nothing the last hour
/// kept to read, its record unread or not there, none says which were
/// judged gone, so only what this hour lists is open, and the hour keeps
/// each such miss caught so the next holds none either (see
/// [`caught`](super::asked::caught)). A hold counts only while its
/// measure still finds the fault; one `BLIND` stays on the card
/// uncounted, so the hour's own outage can't become the drag.
pub fn held(text: &str, measures: &mut [Measure], last: Option<Seen<'_>>) {
    let Some(last) = last else {
        return;
    };
    let words = |line: &str| line.rsplit_once(" · ").map_or(line, |(w, _)| w).to_owned();
    let was_open: Vec<String> = last.open.iter().map(|line| words(line)).collect();
    let judging = judging(measures);
    let Some(open) = measures.iter_mut().find(|m| m.class == Class::Miss) else {
        return;
    };
    for miss in lines(text) {
        let Some(check) = miss["check"].as_str() else {
            continue;
        };
        let what = named_as(&miss);
        // One named by nothing is no line of the card's: it couldn't be
        // told from another, nor told fixed (#8256's round, F23).
        if what.is_empty() {
            continue;
        }
        let judged_gone = !was_open.iter().any(|w| w == what)
            && (left_unfixed(&miss) || closed(&miss) || last.gone(&miss));
        let already = open.behind.iter().any(|line| words(line) == what) || judged_gone;
        let (false, Some((key, why))) = (already, holding(check, &judging)) else {
            continue;
        };
        let owner = first_owner(miss["owner"].as_str().unwrap_or_default());
        open.behind
            .push(format!("{what} · {owner}{HELD}{key} {why}"));
        if BLIND.contains(why) {
            continue;
        }
        open.now += 1.0;
        if open.owner.is_empty() {
            open.owner = owner;
        }
    }
}

/// Each key a check can name that holds its miss this hour, with why: one
/// of `JUDGES`, or any hyphenated key among `measures` that is no zone's,
/// which the hour didn't make, couldn't judge, or judged past its target.
pub(super) fn judging(measures: &[Measure]) -> Vec<(String, &'static str)> {
    let mut keys: Vec<String> = JUDGES.iter().map(|&key| key.to_owned()).collect();
    for m in measures {
        if m.key.contains('-') && !m.key.contains(':') && !keys.contains(&m.key) {
            keys.push(m.key.clone());
        }
    }
    keys.into_iter()
        .filter_map(|key| {
            let why = match measures.iter().find(|m| m.key == key) {
                None => BLIND[0],
                Some(m) => match m.target {
                    None => BLIND[1],
                    Some(target) if m.now > target => "still finds it",
                    Some(_) => return None,
                },
            };
            Some((key, why))
        })
        .collect()
}

/// The key of `judging` that `check` names whole, in any case, and why it
/// holds. A key that still finds the fault outranks one the hour couldn't
/// read, so a blind key named first doesn't mask the real hold.
pub(super) fn holding<'a>(
    check: &str,
    judging: &'a [(String, &'static str)],
) -> Option<&'a (String, &'static str)> {
    let check = check.to_lowercase();
    judging
        .iter()
        .filter(|(key, _)| names_whole(&check, key))
        .min_by_key(|(_, why)| BLIND.contains(why))
}

/// Whether `text` names `key` as a whole word, not inside a longer one.
fn names_whole(text: &str, key: &str) -> bool {
    let part = |c: char| c.is_alphanumeric() || c == '-' || c == '_';
    text.match_indices(key).any(|(at, _)| {
        !text[..at].chars().next_back().is_some_and(part)
            && !text[at + key.len()..].chars().next().is_some_and(part)
    })
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::super::misses;
    use super::super::tests::{change, miss, repos};
    use super::*;
    use crate::hour::measures::{cells, mapped, pains, unasked};

    /// Last hour's open misses, as the card kept them, with `miss`'s open.
    fn was_open() -> Vec<String> {
        vec!["the cat waits · XY9H5C".to_owned()]
    }

    /// What the last hour kept: its `open` misses, with none told fixed
    /// or held caught.
    fn last(open: &[String]) -> Seen<'_> {
        kept(open, &[], &[])
    }

    /// What the last hour kept: its `open` misses, those it `told` fixed
    /// and those it held `caught`.
    fn kept<'a>(open: &'a [String], told: &'a [String], caught: &'a [String]) -> Seen<'a> {
        Seen { open, told, caught }
    }

    fn judged(key: &str, now: f64, target: Option<f64>) -> Measure {
        Measure {
            key: key.to_owned(),
            class: Class::Cells,
            says: "cells the map draws wrongly".to_owned(),
            now,
            target,
            owner: "WCJQSG".to_owned(),
            behind: Vec::new(),
        }
    }

    /// At 02:10 on 17 November the card told Joel his 20:37 miss was fixed
    /// once core #5252 merged, while map-cells, the measure that would catch
    /// it, read unjudged until the map's own check merged.
    #[test]
    fn a_merged_check_whose_measure_cannot_judge_or_still_finds_it_keeps_its_miss_open() {
        let text = miss("core #5252 map-cells: each cell the map draws wrongly is a line");
        let merged = BTreeSet::from([change("core", 5252)]);
        // A measure blind for the hour's own reasons holds the miss on the
        // card but doesn't count it, so an outage can't become the drag.
        let cases = [
            (None, 0.0, "can't judge it yet", 0.0),
            (Some(0.0), 2.0, "still finds it", 1.0),
        ];
        for (target, now, why, counted) in cases {
            let mut hour = vec![
                misses(&text, &repos(), &merged, &BTreeSet::new()),
                judged("map-cells", now, target),
            ];
            held(&text, &mut hour, Some(last(&was_open())));
            assert_eq!(
                hour[0].behind,
                [format!(
                    "the cat waits · XY9H5C, though its check map-cells {why}"
                )],
                "a miss read fixed while the measure that catches it read {now} of {target:?}"
            );
            assert!(
                (hour[0].now - counted).abs() < 0.5,
                "a miss held because its measure {why} counted {} rather than {counted}",
                hour[0].now
            );
        }
        let mut hour = vec![
            misses(&text, &repos(), &merged, &BTreeSet::new()),
            judged("map-cells", 0.0, Some(0.0)),
        ];
        held(&text, &mut hour, Some(last(&was_open())));
        assert!(
            hour[0].behind.is_empty(),
            "a merged check whose measure judges and reads within target kept its miss: {:?}",
            hour[0].behind
        );
    }

    /// The loop's own measures are made after the misses are first held,
    /// so the hour holds them again once they are.
    #[test]
    fn a_measure_made_after_the_first_hold_holds_its_miss_when_held_again_and_only_once() {
        let text = miss("core #5252 red-lines-falling: the red lines fall each week");
        let merged = BTreeSet::from([change("core", 5252)]);
        let mut hour = vec![misses(&text, &repos(), &merged, &BTreeSet::new())];
        held(&text, &mut hour, Some(last(&was_open())));
        hour.push(judged("red-lines-falling", 2.0, Some(0.0)));
        held(&text, &mut hour, Some(last(&was_open())));
        held(&text, &mut hour, Some(last(&was_open())));
        assert_eq!(
            (hour[0].behind.clone(), hour[0].now),
            (
                vec![
                    "the cat waits · XY9H5C, though its check red-lines-falling still finds it"
                        .to_owned()
                ],
                1.0
            ),
            "a miss on a measure made late went unheld, or was held twice"
        );
    }

    #[test]
    fn a_measure_it_names_that_the_hour_never_read_keeps_its_miss_open() {
        // Row 38's check, as the orchestrator wrote it.
        let text = miss(
            "core #5252 (ebbfb6a3d617) reports-unasked: a report in draft or build of an \
             active hypha, 2 h to 3 d old, with no asking look naming it, is a line on the \
             hourly card; live from the next switch",
        );
        let merged = BTreeSet::from([change("core", 5252)]);
        let mut hour = vec![misses(&text, &repos(), &merged, &BTreeSet::new())];
        held(&text, &mut hour, Some(last(&was_open())));
        assert_eq!(
            hour[0].behind,
            ["the cat waits · XY9H5C, though its check reports-unasked wasn't read this hour"],
            "a miss read fixed though the measure it names wasn't on the card"
        );
        let shouted = miss("core #5252 Map-Cells");
        let mut hour = vec![
            misses(&shouted, &repos(), &merged, &BTreeSet::new()),
            judged("map-cells", 0.0, None),
        ];
        held(&shouted, &mut hour, Some(last(&was_open())));
        assert_eq!(
            hour[0].behind.len(),
            1,
            "a key written in capitals didn't hold its miss"
        );
    }

    #[test]
    fn a_measure_the_hour_makes_but_the_list_lacks_still_holds_its_miss() {
        let text = miss("core #5252 pains-untaken: a pain no owner took is a line");
        let merged = BTreeSet::from([change("core", 5252)]);
        let mut hour = vec![
            misses(&text, &repos(), &merged, &BTreeSet::new()),
            judged("pains-untaken", 2.0, Some(0.0)),
        ];
        held(&text, &mut hour, Some(last(&was_open())));
        assert_eq!(
            hour[0].behind,
            ["the cat waits · XY9H5C, though its check pains-untaken still finds it"],
            "a new measure's key, missing from the list, let its miss close on merge"
        );
    }

    /// A miss the last hour judged gone, telling it fixed or holding it
    /// caught by the check it names, stays closed when its measure drifts
    /// later for another cause. One it neither listed, told nor caught
    /// wasn't judged: its check merged before any hour listed it open,
    /// and #8246 held it caught whatever its measure read (its round, F1,
    /// F12, F19).
    #[test]
    fn a_miss_stays_closed_when_its_measure_drifts_only_if_the_last_hour_judged_it_gone() {
        let text = miss("core #5252 map-cells");
        let merged = BTreeSet::from([change("core", 5252)]);
        let other = ["another miss · WCJQSG".to_owned()];
        let told = ["the cat waits".to_owned()];
        let caught = ["the cat waits\tcore #5252 map-cells".to_owned()];
        let by_another = ["the cat waits\tcore #9".to_owned()];
        let held_line = "the cat waits · XY9H5C, though its check map-cells still finds it";
        let was_held = [held_line.to_owned()];
        let held_open = vec![held_line];
        for (what, seen, behind) in [
            ("told it fixed", Some(kept(&other, &told, &[])), vec![]),
            (
                "held it caught by its check",
                Some(kept(&other, &[], &caught)),
                vec![],
            ),
            ("kept nothing that reads", None, vec![]),
            (
                "neither listed, told nor caught it",
                Some(last(&other)),
                held_open.clone(),
            ),
            // As the hours before a caught miss named its check kept it.
            (
                "held it caught by its name alone",
                Some(kept(&other, &[], &told)),
                held_open.clone(),
            ),
            (
                "held it caught by another check",
                Some(kept(&other, &[], &by_another)),
                held_open.clone(),
            ),
            ("held it open", Some(last(&was_held)), held_open.clone()),
        ] {
            let mut hour = vec![
                misses(&text, &repos(), &merged, &BTreeSet::new()),
                judged("map-cells", 2.0, Some(0.0)),
            ];
            held(&text, &mut hour, seen);
            assert_eq!(
                hour[0].behind, behind,
                "where the last hour {what}, a miss it judged gone was reopened by its \
                 measure's drift, or one it never judged closed on its check's merge alone"
            );
            assert!(
                (hour[0].now - if behind.is_empty() { 0.0 } else { 1.0 }).abs() < 0.5,
                "where the last hour {what}, the open misses counted {}",
                hour[0].now
            );
        }
    }

    /// A miss its owner said was none, or the listener closed on its fix,
    /// that no hour listed open isn't held by the measure its check
    /// names: nothing of it is left to fix.
    #[test]
    fn a_miss_said_none_or_closed_that_no_hour_listed_is_not_held_by_its_measure() {
        let said_none = serde_json::json!({"at": "2026-11-14T17:34:00-05:00", "words": "w",
            "what": "the cat waits", "owner": "XY9H5C", "check": "core #5252 map-cells",
            "none": "a kindness", "none_at_ms": 1});
        let closed = serde_json::json!({"at": "2026-11-14T17:34:00-05:00", "words": "w",
            "what": "the cat waits", "owner": "XY9H5C", "check": "core #5252 map-cells",
            "heard_by": "pain-points", "closed_by": "255494bb414c"});
        let merged = BTreeSet::from([change("core", 5252)]);
        for line in [said_none, closed] {
            let text = line.to_string();
            let mut hour = vec![
                misses(&text, &repos(), &merged, &BTreeSet::new()),
                judged("map-cells", 2.0, Some(0.0)),
            ];
            held(&text, &mut hour, Some(last(&[])));
            assert!(
                hour[0].behind.is_empty(),
                "a miss said none or closed, which no hour listed open, was held: {:?}",
                hour[0].behind
            );
        }
    }

    /// A miss that says neither what went wrong nor his words goes by
    /// nothing, so it is no line of the card's (#8256's round, F23).
    #[test]
    fn a_miss_named_by_nothing_is_held_by_no_measure() {
        let text = serde_json::json!({"at": "2026-11-14T17:34:00-05:00", "owner": "XY9H5C",
            "check": "core #5252 map-cells"})
        .to_string();
        let merged = BTreeSet::from([change("core", 5252)]);
        let mut hour = vec![
            misses(&text, &repos(), &merged, &BTreeSet::new()),
            judged("map-cells", 2.0, Some(0.0)),
        ];
        held(&text, &mut hour, Some(last(&[])));
        assert!(
            hour[0].behind.is_empty(),
            "a miss named by nothing was held as a line of the card's: {:?}",
            hour[0].behind
        );
    }

    /// A check naming a measure the hour couldn't read and one that still
    /// finds the fault is held by the one that finds it, counted and owned.
    #[test]
    fn a_key_that_still_finds_the_fault_outranks_a_blind_one() {
        let text = miss("core #5252 cells-idle and map-cells");
        let merged = BTreeSet::from([change("core", 5252)]);
        let mut hour = vec![
            misses(&text, &repos(), &merged, &BTreeSet::new()),
            judged("cells-idle", 0.0, None),
            judged("map-cells", 2.0, Some(0.0)),
        ];
        held(&text, &mut hour, Some(last(&was_open())));
        assert_eq!(
            (hour[0].behind.clone(), hour[0].now),
            (
                vec![
                    "the cat waits · XY9H5C, though its check map-cells still finds it".to_owned()
                ],
                1.0
            ),
            "a blind key masked the one that still finds the fault"
        );
    }

    #[test]
    fn a_zones_key_holds_no_miss() {
        let text = miss("core #5252 clean:core-nix:long-files");
        let merged = BTreeSet::from([change("core", 5252)]);
        let mut hour = vec![
            misses(&text, &repos(), &merged, &BTreeSet::new()),
            judged("clean:core-nix:long-files", 9.0, Some(0.0)),
        ];
        held(&text, &mut hour, Some(last(&was_open())));
        assert!(
            hour[0].behind.is_empty(),
            "a zone's key, which no check names, held a miss: {:?}",
            hour[0].behind
        );
    }

    #[test]
    fn every_key_the_cell_and_pain_measures_make_is_one_a_check_can_name() {
        let made: Vec<Measure> = cells(&[], None, "", &jiff::tz::TimeZone::UTC, 0, "")
            .into_iter()
            .chain([
                mapped(None, "", ""),
                unasked(&[], None, None, 0, ""),
                pains(None, 0, ""),
            ])
            .collect();
        // The count of sessions by class is never judged, so no check is
        // held on it more than on any other measure the hour only shows.
        for m in made
            .into_iter()
            .filter(|m| m.key != crate::hour::measures::BY_CLASS)
        {
            assert!(
                JUDGES.contains(&m.key.as_str()),
                "{} is made by the hour but a check naming it wouldn't be held on an hour \
                 that couldn't make it",
                m.key
            );
        }
    }

    // On 15 December nobody was told the machines' sampler had stopped.
    // An hour that couldn't read spend-watch's collection made no
    // measure of the machines' list, so its key was in neither list of
    // those that hold a miss, and a miss whose check names it was told
    // fixed for good. The hour makes the measure, unjudged, and the key
    // holds (round 000541, F1, F14, F20).
    #[test]
    fn an_hour_that_cannot_read_the_collection_holds_a_miss_on_the_machines_list() {
        let listed = crate::hour::measures::listed::listed(None, None, 0, "WCJQSG");
        let hour: Vec<Measure> = listed.into_iter().collect();
        let mut holds = judging(&hour);
        holds.retain(|(key, _)| key == crate::hour::measures::listed::KEY);
        assert_eq!(
            holds,
            [("machines-list-stale".to_owned(), "can't judge it yet")],
            "an hour that couldn't read spend-watch's collection doesn't hold a miss whose \
             check names the machines' list"
        );
    }

    // A watch that stopped leaves its last collection standing. Where
    // that one held no rent the hour made no measure of the machines'
    // list, and a miss whose merged check names the key, open the hour
    // before, went unheld and was told fixed for good. The measure is
    // made there, unjudged, and the miss is held, uncounted (round
    // 000572). The watch's last heartbeat stands too, sixteen minutes
    // old at the read: a stopped watch leaves its status behind as it
    // leaves its collection (round 000585, F10).
    #[test]
    fn a_stopped_watch_whose_last_file_held_no_rent_holds_a_miss_on_the_machines_list() {
        let text = miss("core #12241 machines-list-stale: a list over an hour old is a line");
        let merged = BTreeSet::from([change("core", 12241)]);
        let rentless = Some(r#"{"findings": []}"#);
        let now = 1_795_089_600;
        let stopped = format!(r#"{{"v": 1, "heartbeat": {}.5}}"#, now - 16 * 60);
        let listed = crate::hour::measures::listed::listed(rentless, Some(&stopped), now, "WCJQSG");
        let mut hour = vec![misses(&text, &repos(), &merged, &BTreeSet::new())];
        hour.extend(listed);
        held(&text, &mut hour, Some(last(&was_open())));
        assert_eq!(
            (hour[0].behind.clone(), hour[0].now),
            (
                vec![
                    "the cat waits · XY9H5C, though its check machines-list-stale can't judge \
                     it yet"
                        .to_owned()
                ],
                0.0
            ),
            "a miss whose check names the machines' list went unheld under a stopped watch \
             whose last file held no rent, or was counted"
        );
    }

    #[test]
    fn only_a_key_with_a_hyphen_named_whole_holds_a_miss_and_an_open_one_once() {
        let words = miss(
            "core #5252 fixes what broken cells did; map-cellsx; xmap-cells; map-cells_; \
             reports-unasked:",
        );
        let merged = BTreeSet::from([change("core", 5252)]);
        let mut hour = vec![
            misses(&words, &repos(), &merged, &BTreeSet::new()),
            judged("broken", 3.0, Some(0.0)),
            judged("map-cells", 3.0, Some(0.0)),
            judged("reports-unasked", 0.0, Some(0.0)),
        ];
        held(&words, &mut hour, Some(last(&was_open())));
        assert!(
            hour[0].behind.is_empty(),
            "a plain word, a key inside a longer word, or a judged key held a miss: {:?}",
            hour[0].behind
        );
        let open = miss("core #9 map-cells");
        let mut hour = vec![
            misses(&open, &repos(), &BTreeSet::new(), &BTreeSet::new()),
            judged("map-cells", 0.0, None),
        ];
        held(&open, &mut hour, Some(last(&was_open())));
        assert_eq!(
            hour[0].behind,
            ["the cat waits · XY9H5C"],
            "a miss already open was held a second time"
        );
    }
}
