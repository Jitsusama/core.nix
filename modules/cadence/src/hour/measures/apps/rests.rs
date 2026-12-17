//! The cases of a rest on battery beside his apps' hour, apart from
//! `apps.rs` so that file stays one a reader can hold.

use super::tests::{NOW, hour};
use super::*;

const NO_HOUR: &str =
    "his apps under load, unread: no hour in 2 h, a call or a fault; hours since one";

/// What's kept of the rests, said as how long before [`NOW`] the last
/// rest and the last read were, and the seconds unrested.
fn ago(at: i64, read: i64, unrested: i64) -> Rest {
    Rest {
        at: NOW - at,
        read: NOW - read,
        unrested,
    }
}

/// A rest `at` seconds ago, as a run that rested then keeps it with
/// nothing unrested before it.
fn rested(at: i64) -> Rest {
    ago(at, at, 0)
}

/// A row of the rests' table: its case, the hour read, what's kept of
/// the rests, what the line says, its hours, whether a fault.
type Row<'a> = (&'a str, Option<&'a str>, Option<Rest>, &'a str, f64, bool);

const RESTING: &str = "his apps under load, resting: this machine was on battery at 23:16Z, so \
                       no test call ran and none of the hour's figures was read; hours with no \
                       hour read, rests left out";

/// The line of an hour unread since a rest at `at`, older than two.
fn since(at: &str) -> String {
    format!(
        "his apps under load, unread: no hour since this machine rested on battery at {at}, a \
         call or a fault; hours with no hour read, rests left out"
    )
}

/// What each row of a rests' table reads as, against what it gives.
fn each_reads(rows: &[Row]) {
    for &(case, text, rest, says, hours, fault) in rows {
        let (read, kept) = anew(text, rest, NOW, Some(7));
        assert_eq!(read.len(), 1, "{case}: one line, {read:?}");
        assert_eq!(read[0].key, UNREAD, "{case}: its key");
        assert_eq!(read[0].says, says, "{case}: what it says");
        assert_eq!(
            (read[0].now, read[0].target),
            (hours, Some(LOST)),
            "{case}: the hours it counts, against six"
        );
        assert_eq!(
            read[0].past().is_some(),
            fault,
            "{case}: whether it's a fault"
        );
        assert_eq!(kept, Some(7), "{case}: an hour unread forgot the last read");
    }
}

// A machine on battery makes no test call (call-under-load's
// src/power.rs), so its hours with no hour are meant: with the rest
// unread, six of them filed a fault with the figures' keeper.
#[test]
fn hours_with_no_hour_count_from_a_rest_on_battery_after_the_last_hour() {
    let (nine, three, ahead) = (hour(NOW - 9 * 3600), hour(NOW - 3 * 3600), hour(NOW + 600));
    let (at_2, at_3, at_7) = (since("21:46Z"), since("20:46Z"), since("16:46Z"));
    let under_2 = RESTING.replace("23:16Z", "21:46Z");
    let half = Some(rested(1800));
    // Each: the hour read, what's kept of the rests, then what the line
    // says, its hours and whether it's a fault.
    each_reads(&[
        (
            "a rest half an hour old",
            Some(&nine),
            half,
            RESTING,
            0.5,
            false,
        ),
        (
            "a rest a second under two hours old",
            Some(&nine),
            Some(rested(STALE - 1)),
            &under_2,
            7199.0 / 3600.0,
            false,
        ),
        (
            "a rest two hours old",
            Some(&nine),
            Some(rested(STALE)),
            &at_2,
            2.0,
            false,
        ),
        (
            "a rest three hours old",
            Some(&nine),
            Some(rested(10800)),
            &at_3,
            3.0,
            false,
        ),
        (
            "a rest seven hours old",
            Some(&nine),
            Some(rested(25200)),
            &at_7,
            7.0,
            true,
        ),
        ("a rest with no hour ever", None, half, RESTING, 0.5, false),
        (
            "a rest before the hour",
            Some(&three),
            Some(rested(14400)),
            NO_HOUR,
            3.0,
            false,
        ),
        (
            "a rest ahead of the clock",
            Some(&nine),
            Some(rested(-60)),
            NO_HOUR,
            9.0,
            true,
        ),
        ("no rest", Some(&nine), None, NO_HOUR, 9.0, true),
        (
            "an hour ahead of the clock",
            Some(&ahead),
            half,
            RESTING,
            0.5,
            false,
        ),
    ]);
}

// One rest started the six hours again, so a call broken off the
// battery was never filed while a rest came inside each six (#12728's
// round).
#[test]
fn the_hours_off_the_battery_count_on_through_the_rests_between() {
    let (nine, three) = (hour(NOW - 9 * 3600), hour(NOW - 3 * 3600));
    let at_3 = since("20:46Z");
    each_reads(&[
        (
            "a rest after five hours unrested",
            Some(&nine),
            Some(ago(1800, 1800, 5 * 3600)),
            RESTING,
            5.5,
            false,
        ),
        (
            "a rest after six hours unrested",
            Some(&nine),
            Some(ago(1800, 1800, 6 * 3600)),
            RESTING,
            6.5,
            true,
        ),
        (
            "a run off the battery since the rest",
            Some(&nine),
            Some(ago(10800, 600, 3 * 3600)),
            &at_3,
            11400.0 / 3600.0,
            false,
        ),
        (
            "runs stopped since the rest",
            None,
            Some(ago(10800, 10800, 4 * 3600)),
            &at_3,
            7.0,
            true,
        ),
        (
            "a count past the hours since the last hour",
            Some(&three),
            Some(ago(1800, 1800, 40000)),
            RESTING,
            3.0,
            false,
        ),
        (
            "a read ahead of the clock",
            Some(&nine),
            Some(ago(1800, -60, 3600)),
            RESTING,
            1.0,
            false,
        ),
    ]);
}

#[test]
fn a_fresh_hour_with_no_figure_says_so_and_counts_from_the_later_of_it_and_a_rest() {
    let empty = serde_json::json!({"at": NOW - 600, "measures": []}).to_string();
    for (case, rest, seconds) in [
        ("no rest", None, 600),
        ("a rest before it", Some(rested(900)), 600),
        ("a rest after it", Some(rested(300)), 300),
    ] {
        let (read, kept) = anew(Some(&empty), rest, NOW, Some(7));
        assert_eq!(read.len(), 1, "{case}: one line, {read:?}");
        assert_eq!(
            read[0].says, "his apps under load, unread: this hour holds no figure to read",
            "{case}: a fresh hour with nothing in it is laid to a rest or its age"
        );
        assert_eq!(
            (read[0].now, read[0].target),
            (super::super::hours_of(seconds), Some(LOST)),
            "{case}: the hours it counts, against six"
        );
        assert_eq!(kept, Some(NOW - 600), "{case}: the hour read isn't kept");
    }
}

#[test]
fn a_rest_leaves_a_new_hour_s_figures_be_and_says_why_one_wasn_t_written_again() {
    let (new, _) = anew(Some(&hour(NOW - 600)), Some(rested(300)), NOW, None);
    assert_eq!(
        new.len(),
        5,
        "a rest added a line to an hour newly read: {new:?}"
    );
    let written = NOW - 5820;
    let read_again = |rest| anew(Some(&hour(written)), Some(rest), NOW, Some(written));
    let (again, kept) = read_again(rested(1800));
    assert_eq!(
        again.len(),
        6,
        "the figures last known and one line: {again:?}"
    );
    assert_eq!(
        again[5].says,
        "his apps under load, no new reading: the hour written at 22:09Z wasn't written \
         again, this machine on battery at 23:16Z; hours with no hour read, rests left out",
        "an hour unwritten for a rest is laid to a call or a fault"
    );
    assert_eq!(
        (again[5].now, again[5].target),
        (0.5, Some(LOST)),
        "counted from the rest"
    );
    assert!(
        read_before(&again),
        "the card isn't told it was read before"
    );
    assert_eq!(kept, Some(written), "the hour read before is forgotten");
    // A rest from before the hour is of a count that hour ended.
    let (older, _) = read_again(rested(7200));
    assert_eq!(
        older[5].says,
        "his apps under load, no new reading: the hour written at 22:09Z wasn't written \
         again, a call or a fault; hours since it",
        "an hour read again is laid to a rest older than it"
    );
    assert_eq!(
        (older[5].now, older[5].target),
        (super::super::hours_of(5820), Some(LOST)),
        "counted from the hour, not from a rest before it"
    );
}

#[test]
fn a_rest_is_read_with_its_count_and_one_first_written_as_read_at_its_rest() {
    let of = |kept: Value| Rest::of(&kept);
    let rest = |at, read, unrested| Some(Rest { at, read, unrested });
    assert_eq!(
        of(serde_json::json!({"at": 100, "read": 160, "unrested": 40})),
        rest(100, 160, 40),
        "a rest kept with its count"
    );
    assert_eq!(
        of(serde_json::json!({"at": 100})),
        rest(100, 100, 0),
        "a rest as it was first written, holding when it rested alone"
    );
    assert_eq!(
        of(serde_json::json!({"at": 100, "unrested": -5})),
        rest(100, 100, 0),
        "a count below nought"
    );
    assert_eq!(
        of(serde_json::json!({"read": 160, "unrested": 40})),
        None,
        "a file that doesn't say when the machine rested"
    );
}

#[test]
fn the_rest_is_read_from_beside_the_hour_and_one_torn_is_none() {
    let home = tempfile::tempdir().expect("a state home");
    let now = crate::now_ms() / 1000;
    let at = home.path().join(FILE);
    std::fs::create_dir_all(at.parent().expect("its folder")).expect("its folder");
    std::fs::write(&at, hour(now - 9 * 3600)).expect("an hour nine old");
    let rest = home.path().join("apps-under-load/on-battery.json");
    std::fs::write(&rest, format!(r#"{{"at":{}}}"#, now - 1800)).expect("a rest");
    let (read, _) = super::read(home.path(), None);
    assert!(
        read.len() == 1
            && read[0]
                .says
                .contains("resting: this machine was on battery"),
        "a rest written beside the hour went unread: {read:?}"
    );
    assert_eq!(read[0].past(), None, "a night on battery is a fault");
    // Six hours off the battery before the rest, and ten minutes since a
    // run last read the power: the rest doesn't start them again.
    let counted = format!(
        r#"{{"at":{},"read":{},"unrested":21600}}"#,
        now - 1800,
        now - 600
    );
    std::fs::write(&rest, counted).expect("a rest with its count");
    let (read, _) = super::read(home.path(), None);
    assert!(
        read[0].says.contains("resting: this machine") && read[0].past().is_some(),
        "the hours unrested, kept beside the rest, went unread: {read:?}"
    );
    std::fs::write(&rest, "{").expect("a rest torn");
    let (read, _) = super::read(home.path(), None);
    assert_eq!(read[0].says, NO_HOUR, "a rest torn was taken as one");
    assert!(
        read[0].past().is_some(),
        "nine hours with no rest is no fault"
    );
}
