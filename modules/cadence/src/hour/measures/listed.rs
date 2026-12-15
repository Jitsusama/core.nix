//! Whether the list of rented machines spend-watch prices rent from is
//! within the hour. A sampler outside cadence writes that list and
//! spend-watch reads it; once it is over an hour old spend-watch says no
//! rate, as it's built to, and tells nobody. On 15 December the sampler
//! took no list from 08:05 to 13:48 UTC, its timer's guard comparing a
//! clock time to an epoch, and the stretch was found by a session that
//! happened to read the rate. A list should be within the hour, so the
//! target is none stale.

use serde_json::Value;

use super::Measure;
use super::unbilled::{current, of_watch};

/// The measure's key, from one hour to the next.
pub const KEY: &str = "machines-list-stale";

/// How old the last list may be, in seconds: the hour past which
/// spend-watch itself says no rate, its `UNSEEN`.
const WITHIN: i64 = 3600;

/// What the measure says.
const SAYS: &str = "lists of rented machines over an hour old (by spend-watch)";

/// What the measure says when there is no rent to read.
const UNREAD: &str = " (spend-watch unread, stopped, on hold, or renting nothing)";

/// Whether the list spend-watch last read of the rented machines is
/// over an hour old at `now`, in seconds, by the line that says how old,
/// or was never read. `collection` and `status` are spend-watch's
/// `collection.json` and `status.json`. A collection unread, a heartbeat
/// stale or missing, a collection with no rent, as one whose config
/// rents nothing, or rent unread, as a watch on hold's, leaves the
/// measure unjudged rather than in.
#[must_use]
pub fn listed(collection: Option<&str>, status: Option<&str>, now: i64, owner: &str) -> Measure {
    let read = current(collection, status, now);
    let age = read.as_ref().and_then(|read| age(read, now));
    let behind = age.map(|age| match age {
        Age::Never => vec!["the rented machines have never been listed".to_owned()],
        Age::Seconds(age) if age > WITHIN => vec![format!(
            "the rented machines were last listed {} minutes ago",
            age / 60
        )],
        Age::Seconds(_) => Vec::new(),
    });
    of_watch(KEY, (SAYS, UNREAD), owner, behind)
}

/// How old the last list rent saw is.
enum Age {
    /// Rent has seen no list yet.
    Never,
    /// Seen this many seconds before the read; under nought where its
    /// stamp is ahead of the clock.
    Seconds(i64),
}

/// How long before `now`, in seconds, the rent a collection holds last
/// saw a list; none where the collection holds no rent, rent unread, or
/// a time that doesn't read. The check
/// `cadence-reads-the-keys-spend-watch-writes` finds each key in
/// spend-watch's source.
fn age(read: &Value, now: i64) -> Option<Age> {
    let rent = read.get("rent")?.as_object()?;
    if rent.get("unread").and_then(Value::as_bool) == Some(true) {
        return None;
    }
    let seen = rent.get("seen")?.as_str()?;
    if seen.is_empty() {
        return Some(Age::Never);
    }
    let seen = seen.parse::<jiff::Timestamp>().ok()?.as_second();
    Some(Age::Seconds(now - seen))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The moment the tests read at, 07:00 on 19 November.
    const NOW: i64 = 1_795_089_600;

    /// A status whose heartbeat is thirty seconds before `NOW`.
    fn beat() -> String {
        format!(r#"{{"v": 1, "heartbeat": {}.5}}"#, NOW - 30)
    }

    /// A collection whose rent last saw a list `ago` seconds before `NOW`.
    fn seen(ago: i64) -> String {
        let at = jiff::Timestamp::from_second(NOW - ago).expect("a time");
        format!(r#"{{"findings": [], "rent": {{"rate": null, "seen": "{at}"}}}}"#)
    }

    // As at home on 15 December: the last list five hours and 43 minutes
    // old, and the watch still beating.
    #[test]
    fn a_list_over_an_hour_old_is_past_its_target_and_says_how_old() {
        let m = listed(Some(&seen(343 * 60)), Some(&beat()), NOW, "WCJQSG");
        assert_eq!(
            (m.now, m.target, m.past().is_some()),
            (1.0, Some(0.0), true),
            "a list 343 minutes old wasn't past the target of none"
        );
        assert_eq!(
            m.behind,
            ["the rented machines were last listed 343 minutes ago"],
            "the line didn't say how old the list is"
        );
    }

    // The hour itself is in, as spend-watch still says a rate at it; a
    // second past it is out. A list stamped ahead of the clock is in.
    #[test]
    fn a_list_within_the_hour_is_in() {
        for (ago, stale) in [(17 * 60, false), (3600, false), (3601, true), (-60, false)] {
            let m = listed(Some(&seen(ago)), Some(&beat()), NOW, "WCJQSG");
            assert_eq!(
                (m.target, m.past().is_some()),
                (Some(0.0), stale),
                "a list {ago} seconds old was judged wrongly: {:?}",
                m.behind
            );
        }
    }

    // Rent kept and no list ever read is the sampler never having
    // written, which is asked about as a stale list is.
    #[test]
    fn rent_that_never_saw_a_list_is_past_its_target() {
        let never = r#"{"findings": [], "rent": {"rate": null, "seen": ""}}"#;
        let m = listed(Some(never), Some(&beat()), NOW, "WCJQSG");
        assert_eq!(
            m.behind,
            ["the rented machines have never been listed"],
            "rent with no list seen wasn't said as never listed"
        );
    }

    // No rent is a config that rents nothing; rent unread is a watch on
    // hold, or hours that wouldn't sum; a time that doesn't read says
    // nothing of how old the list is. A watch that stopped beating is
    // another measure's to say.
    #[test]
    fn no_rent_to_read_leaves_it_unjudged() {
        let unread = r#"{"rent": {"unread": true, "rate": null, "seen": ""}}"#;
        let odd = r#"{"rent": {"rate": null, "seen": "five past three"}}"#;
        let listless = r#"{"rent": {"rate": null}}"#;
        let stale = seen(343 * 60);
        let beating = beat();
        let stopped = format!(r#"{{"v": 1, "heartbeat": {}.5}}"#, NOW - 16 * 60);
        for (collection, status) in [
            (None, beating.as_str()),
            (Some("not json"), beating.as_str()),
            (Some("{}"), beating.as_str()),
            (Some(r#"{"rent": null}"#), beating.as_str()),
            (Some(unread), beating.as_str()),
            (Some(odd), beating.as_str()),
            (Some(listless), beating.as_str()),
            (Some(stale.as_str()), stopped.as_str()),
        ] {
            let m = listed(collection, Some(status), NOW, "WCJQSG");
            assert_eq!(
                (m.target, m.behind.len()),
                (None, 0),
                "{collection:?} was judged"
            );
            assert!(
                m.says.ends_with(UNREAD),
                "{collection:?} didn't say why it wasn't judged: {}",
                m.says
            );
        }
    }
}
