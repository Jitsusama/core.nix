//! Whether the list of rented machines spend-watch prices rent from is
//! within the hour. A sampler outside cadence writes that list and
//! spend-watch reads it; once it is over an hour old spend-watch says no
//! rate, as it's built to, and tells nobody. On 15 December the sampler
//! took no list from 08:05 to 13:48 UTC, its timer's guard comparing a
//! clock time to an epoch, and the stretch was found by a session that
//! happened to read the rate. A list should be within the hour, so the
//! target is none stale.
//!
//! The measure is made only where spend-watch's collection holds rent:
//! a config that rents nothing has no list to go stale, and a line
//! unjudged every hour there would leave the hour's fall measure
//! unjudged for the week after it first showed (round 000526, F14, F22).

use serde_json::{Map, Value};

use super::Measure;
use super::unbilled::{beating, of_watch};

/// The measure's key, from one hour to the next.
pub const KEY: &str = "machines-list-stale";

/// How old the last list may be, in seconds: the hour past which
/// spend-watch itself says no rate, its `UNSEEN`.
const WITHIN: i64 = 3600;

/// How far ahead of the clock a list's stamp may be and still date it,
/// in seconds: spend-watch's own `AHEAD`, past which it writes no stamp
/// at all, and the bound the agents daemon's reader holds.
const AHEAD: i64 = 300;

/// The key of the one finding a spend-watch on hold writes.
const HELD: &str = "held";

/// What the measure says.
const SAYS: &str = "lists of rented machines over an hour old (by spend-watch)";

/// What the measure says when rent is there and can't be judged.
const UNREAD: &str = " (spend-watch stopped, on hold, or its rent unread)";

/// What is behind where rent is read and nothing dates its last list.
/// spend-watch leaves the stamp empty before a first sample, while the
/// last sample kept is ahead of its clock, where that sample doesn't
/// read, and where none is kept though hours are: its notes say which,
/// and only the first is a list never taken (round 000526, F2, F11,
/// F16, F24).
const UNDATED: &str = "spend-watch dates no list of the rented machines";

/// Whether the list spend-watch last read of the rented machines is
/// over an hour old at `now`, in seconds, by the line that says how old,
/// or can't be dated. `collection` and `status` are spend-watch's
/// `collection.json` and `status.json`. None, no measure at all, where
/// the collection doesn't read or holds no rent. A heartbeat stale or
/// missing, a watch on hold and rent unread leave it unjudged rather
/// than in.
#[must_use]
pub fn listed(
    collection: Option<&str>,
    status: Option<&str>,
    now: i64,
    owner: &str,
) -> Option<Measure> {
    let read = serde_json::from_str::<Value>(collection?).ok()?;
    let rent = read.get("rent")?.as_object()?;
    let judged = beating(status, now) && !held(&read) && summed(rent);
    let behind = judged.then(|| match age(rent, now) {
        Age::Undated => vec![UNDATED.to_owned()],
        Age::Seconds(age) if age > WITHIN => vec![format!(
            "the rented machines were last listed {} ago",
            span(age / 60)
        )],
        Age::Seconds(_) => Vec::new(),
    });
    Some(of_watch(KEY, (SAYS, UNREAD), owner, behind))
}

/// Whether a collection is a watch on hold's: by the key of its own, or
/// by the finding a build from before that key writes alone.
fn held(read: &Value) -> bool {
    let findings = read.get("findings").and_then(Value::as_array);
    let finding = |one: &Value| one.get("key").and_then(Value::as_str) == Some(HELD);
    read.get("hold").and_then(Value::as_bool) == Some(true)
        || findings.is_some_and(|findings| findings.iter().any(finding))
}

/// Whether rent is read: not marked unread, and saying its hours, which
/// rent that is read always does. A build from before the mark writes
/// unread rent without it, so spend-watch's guide binds a reader to the
/// hours too (round 000526, F1).
fn summed(rent: &Map<String, Value>) -> bool {
    let hours = rent.get("hours").and_then(Value::as_array);
    rent.get("unread").and_then(Value::as_bool) != Some(true)
        && hours.is_some_and(|hours| !hours.is_empty())
}

/// How old the last list rent saw is.
enum Age {
    /// Nothing dates it: no stamp, one that reads as no time, or one
    /// over [`AHEAD`] ahead of the clock.
    Undated,
    /// Seen this many seconds before the read; under nought where its
    /// stamp is a little ahead of the clock.
    Seconds(i64),
}

/// How long before `now`, in seconds, `rent` last saw a list. The check
/// `cadence-reads-the-keys-spend-watch-writes` finds each key in
/// spend-watch's source.
fn age(rent: &Map<String, Value>, now: i64) -> Age {
    let seen = rent.get("seen").and_then(Value::as_str);
    let seen = seen.and_then(|seen| seen.parse::<jiff::Timestamp>().ok());
    match seen.map(|seen| now - seen.as_second()) {
        Some(age) if age >= -AHEAD => Age::Seconds(age),
        _ => Age::Undated,
    }
}

/// `minutes` as a person reads them: minutes alone under two hours, and
/// hours with what is left past them, since «4320 minutes» places
/// nothing (round 000526, F26).
fn span(minutes: i64) -> String {
    if minutes < 120 {
        format!("{minutes} minutes")
    } else {
        format!("{} hours {} minutes", minutes / 60, minutes % 60)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// The moment the tests read at, 07:00 on 19 November.
    const NOW: i64 = 1_795_089_600;

    /// A status whose heartbeat is thirty seconds before `NOW`.
    fn beat() -> String {
        format!(r#"{{"v": 1, "heartbeat": {}.5}}"#, NOW - 30)
    }

    /// The twenty hours rent that is read always says.
    fn hours() -> Vec<f64> {
        vec![0.0; 20]
    }

    /// A pass's collection whose rent is read, as spend-watch writes it,
    /// twenty hours said, under the stamp `seen`.
    fn dated(seen: &str) -> String {
        let rent = json!({"rate": null, "hours": hours(), "seen": seen});
        json!({"findings": [], "rent": rent}).to_string()
    }

    /// Such a collection whose rent last saw a list `ago` seconds before
    /// `NOW`.
    fn seen(ago: i64) -> String {
        let at = jiff::Timestamp::from_second(NOW - ago).expect("a time");
        dated(&at.to_string())
    }

    /// The measure made of `collection` under a watch that beats.
    fn made(collection: &str) -> Measure {
        let listed = listed(Some(collection), Some(&beat()), NOW, "WCJQSG");
        listed.expect("a collection that holds rent makes the measure")
    }

    // As at home on 15 December: the last list five hours and 43 minutes
    // old, and the watch still beating. The minutes are whole ones gone
    // by, never rounded up.
    #[test]
    fn a_list_over_an_hour_old_is_past_its_target_and_says_how_old() {
        let m = made(&seen(343 * 60 + 59));
        assert_eq!(
            (m.now, m.target, m.past().is_some()),
            (1.0, Some(0.0), true),
            "a list 343 minutes old wasn't past the target of none"
        );
        assert_eq!(
            (m.behind, made(&seen(61 * 60)).behind),
            (
                vec!["the rented machines were last listed 5 hours 43 minutes ago".to_owned()],
                vec!["the rented machines were last listed 61 minutes ago".to_owned()]
            ),
            "the line didn't say how old the list is, in hours once past two"
        );
        assert_eq!(
            (m.says.as_str(), m.owner.as_str()),
            (SAYS, "WCJQSG"),
            "a judged measure said it couldn't be judged, or wasn't its owner's"
        );
    }

    // The hour itself is in, as spend-watch still says a rate at it; a
    // second past it is out. A list stamped up to five minutes ahead of
    // the clock is in, as spend-watch and the agents daemon's reader
    // take it.
    #[test]
    fn a_list_within_the_hour_is_in() {
        for (ago, stale) in [
            (17 * 60, false),
            (3600, false),
            (3601, true),
            (-60, false),
            (-300, false),
        ] {
            let m = made(&seen(ago));
            assert_eq!(
                (m.target, m.past().is_some()),
                (Some(0.0), stale),
                "a list {ago} seconds old was judged wrongly: {:?}",
                m.behind
            );
        }
    }

    // Rent that is read and holds no stamp that dates its last list is
    // asked about, in words true of each state spend-watch leaves it
    // so: before a first sample, a last sample ahead of its clock, one
    // that doesn't read. A stamp that is no time, and one over five
    // minutes ahead, date nothing either, and are said, not passed over
    // as rent nobody could judge (round 000526, F20, F25).
    #[test]
    fn rent_read_that_dates_no_list_is_past_its_target() {
        let listless = json!({"findings": [], "rent": {"rate": null, "hours": hours()}});
        for undated in [
            dated(""),
            dated("five past three"),
            seen(-301),
            listless.to_string(),
        ] {
            let m = made(&undated);
            assert_eq!(
                (m.target, m.behind),
                (Some(0.0), vec![UNDATED.to_owned()]),
                "{undated} wasn't asked about as rent that dates no list"
            );
        }
    }

    // A watch on hold says so by `hold`, or, built before that key, by
    // the finding keyed `held` alone; rent unread says so by its mark,
    // or, built before the mark, by saying no hours. None of them says
    // how old the list is, whatever stamp stands there. A watch that
    // stopped beating is another measure's to say. The first is the
    // shape of spend-watch's own example of a hold over a config that
    // rents (its `contract/collection/hold-renting.json`).
    #[test]
    fn a_hold_a_stopped_watch_and_rent_unread_leave_it_unjudged() {
        let stale = jiff::Timestamp::from_second(NOW - 343 * 60).expect("a time");
        let unread = json!({"unread": true, "rate": null, "hours": [], "seen": ""});
        let read = json!({"rate": null, "hours": hours(), "seen": stale.to_string()});
        let held = json!([{"key": "held", "name": "Watch on hold"}]);
        let stopped = format!(r#"{{"v": 1, "heartbeat": {}.5}}"#, NOW - 16 * 60);
        let beating = beat();
        for (collection, status) in [
            (
                json!({"findings": held, "hold": true, "rents": true, "rent": unread}),
                Some(beating.as_str()),
            ),
            (
                json!({"findings": held, "rent": {"rate": null, "hours": [], "seen": ""}}),
                Some(beating.as_str()),
            ),
            (
                json!({"findings": [], "hold": true, "rent": read}),
                Some(beating.as_str()),
            ),
            (
                json!({"findings": held, "rent": read}),
                Some(beating.as_str()),
            ),
            (
                json!({"findings": [], "rent": unread}),
                Some(beating.as_str()),
            ),
            (
                json!({"findings": [], "rent": {"rate": null, "hours": [], "seen": ""}}),
                Some(beating.as_str()),
            ),
            (
                json!({"findings": [], "rent": {"rate": null, "seen": ""}}),
                Some(beating.as_str()),
            ),
            (
                json!({"findings": [], "rent": read}),
                Some(stopped.as_str()),
            ),
            (json!({"findings": [], "rent": read}), None),
        ] {
            let m = listed(Some(&collection.to_string()), status, NOW, "WCJQSG");
            let m = m.expect("a collection that holds rent makes the measure");
            assert_eq!(
                (m.target, m.behind.len()),
                (None, 0),
                "{collection} under {status:?} was judged"
            );
            assert!(
                m.says.ends_with(UNREAD),
                "{collection} didn't say why it wasn't judged: {}",
                m.says
            );
        }
    }

    // No rent is a config that rents nothing, or a hold over one, and a
    // collection that doesn't read says nothing of rent: no list can go
    // stale there, and no measure is made, where one unjudged each hour
    // would leave the hour's fall measure unjudged for a week.
    #[test]
    fn a_collection_that_holds_no_rent_makes_no_measure() {
        let beating = beat();
        for collection in [
            None,
            Some("not json"),
            Some("{}"),
            Some(r#"{"findings": [], "rent": null}"#),
            Some(r#"{"findings": [{"key": "held"}], "hold": true, "rents": false}"#),
        ] {
            let m = listed(collection, Some(&beating), NOW, "WCJQSG");
            assert_eq!(
                m.map(|m| m.key),
                None,
                "{collection:?} made the measure of a list it holds no rent from"
            );
        }
    }
}
