//! Whether the list of rented machines spend-watch prices rent from is
//! within the hour. A sampler outside cadence writes that list and
//! spend-watch reads it; once it is over an hour old spend-watch says no
//! rate, as it's built to, and tells nobody. On 15 December the sampler
//! took no list from 08:05 to 13:48 UTC, its timer's guard comparing a
//! clock time to an epoch, and the stretch was found by a session that
//! happened to read the rate. A list should be within the hour, so the
//! target is none stale.
//!
//! No measure is made where a pass of spend-watch's, under a watch that
//! beats, says it rents nothing: a config that rents nothing has no
//! list to go stale, and a line unjudged every hour there would leave
//! the hour's fall measure unjudged for the week after it first showed
//! (round 000526, F14, F22). Nothing else says so. A collection that
//! didn't read, one that isn't spend-watch's writing, one no beating
//! watch stands behind and any hold's make the measure, unjudged, so a
//! miss whose check names it stays held and an ask about it stays open
//! until a list is read within the hour (rounds 000541 and 000572):
//! unmade, the miss was told fixed for good on a file's word that the
//! other measures of this read wouldn't take.
//!
//! Still wrong: a machine with cadence and no spend-watch at all gives
//! no collection either, so it carries the line unjudged each hour and
//! holds a miss or an ask on this key until one is closed by hand.
//! Telling it from a watch whose file didn't read needs a word that
//! outlives the runtime folder, which nothing hands the hour yet.

use serde_json::{Map, Value};

use super::Measure;
use super::unbilled::{current, of_watch};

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

/// What the measure says when it can't be judged: the collection
/// didn't read, the watch stopped or holds, or its rent is unread. The
/// budgets' line opens the same way, so the two agree on a machine
/// where both go unjudged for one cause.
const UNREAD: &str = " (spend-watch unread, stopped, on hold, or its rent unread)";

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
/// a pass's collection under a heartbeat of now says it rents nothing.
/// A collection that doesn't read, a heartbeat stale or missing, a
/// watch on hold and rent unread leave it unjudged rather than in, and
/// rather than unmade.
#[must_use]
pub fn listed(
    collection: Option<&str>,
    status: Option<&str>,
    now: i64,
    owner: &str,
) -> Option<Measure> {
    let read = current(collection, status, now);
    if read.as_ref().is_some_and(rentless) {
        return None;
    }
    let rent = read.as_ref().filter(|read| !held(read)).and_then(rent_of);
    let behind = rent
        .filter(|rent| summed(rent))
        .map(|rent| match age(rent, now) {
            Age::Undated => vec![UNDATED.to_owned()],
            Age::Seconds(age) if age > WITHIN => vec![format!(
                "the rented machines were last listed {} ago",
                span(age / 60)
            )],
            Age::Seconds(_) => Vec::new(),
        });
    Some(of_watch(KEY, (SAYS, UNREAD), owner, behind))
}

/// The rent a collection holds, none where it holds none.
fn rent_of(read: &Value) -> Option<&Map<String, Value>> {
    let rent = read.get("rent")?.as_object()?;
    Some(rent)
}

/// Whether a collection is a pass's that says its config rents nothing:
/// spend-watch's own writing, which always lists its `findings`, with
/// no `rent` key at all and no hold. A `rent` there of any type is rent
/// that didn't read, and a `hold` that is no plain false is no pass's.
/// A hold says nothing here whatever its `rents`: that key is the held
/// watch's own config speaking, which may be older than the account's
/// renting (spend-watch's guide), and unmade on its word a miss was
/// told fixed for good where the agents daemon's reader, which takes
/// it, only draws a figure that recovers.
///
/// Still wrong: the heartbeat vouches for a watch, not for this file.
/// Until a run's first pass that works has written, the last run's
/// collection stands under the last run's heartbeat, which is taken
/// for a quarter hour: a run whose config newly rents leaves the
/// measure unmade that long, whether its first pass fails or only
/// waits its turn at the history. The cure is spend-watch's, taking
/// the last run's files away as a run starts (round 000585, F13).
/// And a pass whose hours couldn't be summed, written by a watch built
/// before unread rent was written at all, holds no `rent` either and
/// reads here as renting nothing. Nothing in that collection tells the
/// two apart, and no build since writes it, so it is out of reach
/// except where such a watch runs beside this cadence.
fn rentless(read: &Value) -> bool {
    let hold = read.get("hold");
    let pass = hold.is_none_or(|hold| hold.as_bool() == Some(false));
    let findings = read.get("findings");
    findings.is_some_and(Value::is_array) && read.get("rent").is_none() && pass && !held(read)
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
/// nothing (round 000526, F26). No minutes are said where none are
/// left, and one is said as one.
fn span(minutes: i64) -> String {
    let said = |count: i64, of: &str| match count {
        1 => format!("1 {of}"),
        _ => format!("{count} {of}s"),
    };
    match (minutes / 60, minutes % 60) {
        _ if minutes < 120 => said(minutes, "minute"),
        (hours, 0) => said(hours, "hour"),
        (hours, left) => format!("{} {}", said(hours, "hour"), said(left, "minute")),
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
        // The line goes to a person: hours from two on, no minutes
        // said where none are left, and one said as one (round
        // 000541, F5, F12, F25).
        let ago = |minutes: i64| made(&seen(minutes * 60)).behind.join("; ");
        assert_eq!(
            [ago(119), ago(120), ago(121), ago(182)],
            [
                "the rented machines were last listed 119 minutes ago",
                "the rented machines were last listed 2 hours ago",
                "the rented machines were last listed 2 hours 1 minute ago",
                "the rented machines were last listed 3 hours 2 minutes ago",
            ],
            "a list's age wasn't said in minutes under two hours and in hours from two, \
             or said no minutes as some, or one as many"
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
                (m.target, m.behind.join("; ").as_str()),
                (
                    Some(0.0),
                    "spend-watch dates no list of the rented machines"
                ),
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
            // The mark alone, over hours said and a stale stamp: a
            // build that marks rent unread and still says its hours
            // (round 000541, F3, F7, F17, F23).
            (
                json!({"findings": [], "rent": {"unread": true, "rate": null,
                    "hours": hours(), "seen": stale.to_string()}}),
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
                m.says
                    .ends_with(" (spend-watch unread, stopped, on hold, or its rent unread)"),
                "{collection} didn't say why it wasn't judged: {}",
                m.says
            );
        }
    }

    // «Rents nothing» is the one answer that unmakes the measure, and a
    // miss whose check names the key is then told fixed for good, so it
    // is taken only from a pass's own collection under a watch that
    // beats. The last run's rent-less file stands until this run's
    // first pass writes (spend-watch's guide), so under a stale beat or
    // none it says nothing of now. A hold's `rents` false is the held
    // watch's own config speaking, which may be older than the
    // account's renting. And an object that holds no `findings` list is
    // no collection of spend-watch's, as a `rent` or a `hold` of
    // another type is not its writing: none of them says the config
    // rents nothing (round 000572).
    #[test]
    fn rents_nothing_is_taken_only_from_a_pass_under_a_watch_that_beats() {
        let beating = beat();
        let stopped = format!(r#"{{"v": 1, "heartbeat": {}.5}}"#, NOW - 16 * 60);
        let rentless = r#"{"findings": []}"#;
        for (collection, status) in [
            (rentless, None),
            (rentless, Some(stopped.as_str())),
            (
                r#"{"findings": [{"key": "held"}], "hold": true, "rents": false}"#,
                Some(beating.as_str()),
            ),
            ("{}", Some(beating.as_str())),
            (r#"{"error": "x"}"#, Some(beating.as_str())),
            (r#"{"findings": {}}"#, Some(beating.as_str())),
            (r#"{"findings": [], "rent": null}"#, Some(beating.as_str())),
            (r#"{"findings": [], "rent": []}"#, Some(beating.as_str())),
            (
                r#"{"findings": [], "rent": "unread"}"#,
                Some(beating.as_str()),
            ),
            (
                r#"{"findings": [], "hold": "true"}"#,
                Some(beating.as_str()),
            ),
            (r#"{"findings": [], "hold": 1}"#, Some(beating.as_str())),
        ] {
            let m = listed(Some(collection), status, NOW, "WCJQSG");
            assert_eq!(
                m.map(|m| (m.key, m.target, m.behind.len())),
                Some((KEY.to_owned(), None, 0)),
                "{collection} under {status:?} was taken to say the config rents nothing, \
                 or was judged"
            );
        }
    }

    // A collection that didn't read says nothing of whether the config
    // rents, and neither does a hold that writes no rent, whatever it
    // says of `rents`, as a watch built before unread rent writes one
    // (spend-watch's guide; the agents daemon's reader says rent unread
    // there). Taken as renting nothing, the hour made no measure: a miss
    // whose check names the key was then told fixed, and an ask with a
    // fix named closed a day on, the list never seen fresh. They make
    // the measure, unjudged (round 000541, F1, F6, F14, F15, F16, F20,
    // F21). Each hold lists its findings as spend-watch's own writing
    // does, so it is the hold that keeps it from a pass's word and not
    // the want of a list (round 000585, F9).
    #[test]
    fn a_collection_unread_and_a_hold_that_holds_no_rent_are_unjudged() {
        let beating = beat();
        for collection in [
            None,
            Some("not json"),
            Some("[]"),
            Some(r#"{"findings": [{"key": "held"}]}"#),
            Some(r#"{"hold": true}"#),
            Some(r#"{"findings": [], "hold": true}"#),
            Some(r#"{"findings": [], "hold": true, "rents": true}"#),
            Some(r#"{"findings": [], "hold": true, "rents": "no"}"#),
            Some(r#"{"findings": [], "hold": true, "rents": false}"#),
        ] {
            let m = listed(collection, Some(&beating), NOW, "WCJQSG");
            let m = m.map(|m| (m.key, m.target, m.behind.len(), m.says));
            let says = format!("{SAYS} (spend-watch unread, stopped, on hold, or its rent unread)");
            assert_eq!(
                m,
                Some((KEY.to_owned(), None, 0, says)),
                "{collection:?} says nothing of whether the config rents, and wasn't made \
                 the measure, unjudged"
            );
        }
    }

    // A pass's collection that holds no rent, under a watch that beats,
    // is a config that rents nothing: no list can go stale there, and no
    // measure is made, where one unjudged each hour would leave the
    // hour's fall measure unjudged for a week. A pass leaves `hold`
    // out, since spend-watch writes the key only where it is true; one
    // that says it false is taken the same.
    #[test]
    fn a_pass_that_holds_no_rent_under_a_beat_makes_no_measure() {
        let beating = beat();
        for collection in [
            Some(r#"{"findings": []}"#),
            Some(r#"{"v": 1, "findings": [{"key": "burn"}], "hold": false}"#),
        ] {
            let m = listed(collection, Some(&beating), NOW, "WCJQSG");
            assert_eq!(
                m.map(|m| m.key),
                None,
                "{collection:?} made the measure of a list it holds no rent from"
            );
        }
    }

    // The heartbeat vouches to the quarter hour behind the clock and no
    // further, whether it is written with a fraction or as whole
    // seconds, and ahead of it only as far as a list's stamp may be:
    // taken a quarter hour either side, a beat vouched across half an
    // hour, where every word here says a quarter. At the bound a pass
    // that holds no rent unmakes the measure; a second past it, behind
    // or ahead, the measure is made, unjudged, as it is under a beat
    // that is no number (round 000585, F3, F11; round 20261216T041313,
    // F7, F12, F17).
    #[test]
    fn a_beat_vouches_for_a_pass_to_the_quarter_hour_and_not_a_second_past() {
        let quarter = 15 * 60;
        for (beat, vouched) in [
            (NOW.to_string(), true),
            ((NOW - quarter).to_string(), true),
            (format!("{}.0", NOW - quarter), true),
            ((NOW - quarter - 1).to_string(), false),
            ((NOW + AHEAD).to_string(), true),
            ((NOW + AHEAD + 1).to_string(), false),
            ((NOW + quarter).to_string(), false),
            ("null".to_owned(), false),
            (format!("\"{NOW}\""), false),
        ] {
            let status = format!(r#"{{"v": 1, "heartbeat": {beat}}}"#);
            let m = listed(Some(r#"{"findings": []}"#), Some(&status), NOW, "WCJQSG");
            assert_eq!(
                m.map(|m| (m.key, m.target)),
                (!vouched).then(|| (KEY.to_owned(), None)),
                "a heartbeat of {beat}, read at {NOW}, vouched for a pass where none \
                 does, or didn't within its bounds"
            );
        }
    }
}
