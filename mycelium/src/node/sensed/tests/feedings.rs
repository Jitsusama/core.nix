//! The day's feedings kept across a start: a node that starts again
//! within a UTC day says what the node before it counted that day, one
//! that starts past midnight counts from none, and so does one whose
//! file is none a node keeps, saying why; the file written as a
//! feeding counts and once a minute at the most, for the node's
//! account alone, holding no cell's address and no more than a day of
//! minutes and hours; and a find at a node keeping what it counted.

use super::*;
use crate::node::sensed::tied::Tied;

/// When these cases stand: 16 December 2026, 12:00 UTC.
const NOON: i64 = 1_797_422_400_000;

/// A minute and an hour, in milliseconds.
const MINUTE: i64 = 60 * 1000;
const HOUR: i64 = 60 * MINUTE;

/// What a node that starts at `now` holds of the feedings kept under
/// `dir`, beside its receptors' folder, and why it took none up.
fn started(dir: &Path, now: i64) -> (Tied, Option<String>) {
    Tied::at(Some(&dir.join("receptors")), now)
}

/// The file a node keeps its feedings in under `dir`.
fn file(dir: &Path) -> PathBuf {
    dir.join("sensed").join("fed.json")
}

#[test]
fn a_node_that_starts_again_says_what_was_fed_that_day_before_it() {
    let dir = tempfile::tempdir().expect("a folder");
    let (tied, why) = started(dir.path(), NOON);
    assert_eq!(
        (why, tied.fed_of("slack", NOON)),
        (None, (0, 0)),
        "nothing kept there is no failure"
    );
    assert!(
        tied.fed("slack", ["AAAAAA", "BBBBBB"], NOON) && tied.fed("mail", ["AAAAAA"], NOON),
        "each feeding counts"
    );
    tied.keep(NOON).expect("kept");
    let kept = fs::read_to_string(file(dir.path())).expect("read");
    assert!(
        !kept.contains("AAAAAA") && !kept.contains("BBBBBB"),
        "no cell's address is kept: {kept}"
    );
    let mode = |path: &Path| {
        let said = fs::metadata(path).expect("it is there");
        said.permissions().mode() & 0o777
    };
    assert_eq!(
        (mode(&file(dir.path())), mode(&dir.path().join("sensed"))),
        (0o600, 0o700),
        "for this account alone"
    );
    let later = NOON + 5 * MINUTE;
    let (again, why) = started(dir.path(), later);
    assert_eq!(why, None, "what a node kept is taken up");
    assert_eq!(
        (again.fed_of("slack", later), again.fed_of("mail", later)),
        ((2, 2), (1, 1)),
        "each source's feedings of the day stand through the start"
    );
    assert!(
        again.records("harbour", later).is_empty(),
        "which cells were fed isn't kept, so no tie is said until a find next feeds one"
    );
    assert!(
        again.fed("slack", ["AAAAAA"], later + MINUTE),
        "a cell the node started again feeds counts"
    );
    again.keep(later + MINUTE).expect("kept");
    let last = NOON + 90 * MINUTE;
    let (third, _) = started(dir.path(), last);
    assert_eq!(
        third.fed_of("slack", last),
        (0, 3),
        "what both nodes counted is said together, and leaves its hour as it would have"
    );
}

#[test]
fn a_node_that_starts_past_midnight_counts_from_none() {
    let dir = tempfile::tempdir().expect("a folder");
    let (tied, _) = started(dir.path(), NOON);
    assert!(tied.fed("slack", ["AAAAAA"], NOON), "a feeding counts");
    tied.keep(NOON).expect("kept");
    let midnight = NOON + 12 * HOUR;
    let (before, why) = started(dir.path(), midnight - 1000);
    assert_eq!(
        (why, before.fed_of("slack", midnight - 1000)),
        (None, (0, 1)),
        "a second before midnight the day is still the file's"
    );
    let (after, why) = started(dir.path(), midnight);
    assert_eq!(
        (why, after.fed_of("slack", midnight)),
        (None, (0, 0)),
        "a file of the day before is dropped, which is no failure"
    );
    assert!(
        after.fed("slack", ["AAAAAA"], midnight),
        "the new day's first feeding counts"
    );
    after.keep(midnight).expect("kept");
    let (next, _) = started(dir.path(), midnight + MINUTE);
    assert_eq!(
        next.fed_of("slack", midnight + MINUTE),
        (1, 1),
        "and the new day's is written over it"
    );
}

#[test]
fn a_file_no_node_keeps_starts_the_count_from_none_and_says_why() {
    let dir = tempfile::tempdir().expect("a folder");
    let folder = dir.path().join("sensed");
    fs::create_dir_all(&folder).expect("its folder");
    for planted in ["[1, 2", "{\"day\": \"2026-12-16\", \"fed\": 3}", "{}"] {
        fs::write(file(dir.path()), planted).expect("planted");
        let (tied, why) = started(dir.path(), NOON);
        let why = why.expect("it says why");
        assert!(why.contains("isn't what a node keeps there"), "{why}");
        assert!(!why.contains(planted), "and nothing the file holds: {why}");
        assert_eq!(tied.fed_of("slack", NOON), (0, 0), "{planted}");
    }
    // Of a file a node could have written, only what is sound is
    // taken: a minute or an hour of the day behind, with a count a
    // receptor could reach, of a source a table could say.
    let planted = json!({"day": "2026-12-16", "fed": {
        "slack": [
            [NOON - MINUTE, 2], [NOON + MINUTE, 5], [NOON - 25 * HOUR, 1],
            [NOON - 2 * MINUTE, 0], [NOON - 3 * MINUTE, 1_000_000], "no", [NOON],
        ],
        "Not A Source": [[NOON - MINUTE, 1]],
    }});
    fs::write(file(dir.path()), planted.to_string()).expect("planted");
    let (tied, why) = started(dir.path(), NOON);
    assert_eq!(
        (why, tied.fed_of("slack", NOON)),
        (None, (2, 2)),
        "one ahead, one a day old, one of none, one past any receptor and two that are no \
         count are left out"
    );
    assert_eq!(tied.fed_of("Not A Source", NOON), (0, 0));
    // Neither read nor written through a link: the count starts from
    // none, and what is kept next takes the link's place.
    let elsewhere = dir.path().join("elsewhere.json");
    let sound = json!({"day": "2026-12-16", "fed": {"slack": [[NOON - MINUTE, 2]]}}).to_string();
    fs::write(&elsewhere, &sound).expect("written");
    fs::remove_file(file(dir.path())).expect("removed");
    std::os::unix::fs::symlink(&elsewhere, file(dir.path())).expect("linked");
    let (tied, why) = started(dir.path(), NOON);
    let why = why.expect("it says why");
    assert!(why.contains("is no file of its own"), "{why}");
    assert_eq!(tied.fed_of("slack", NOON), (0, 0));
    assert!(
        tied.fed("slack", ["AAAAAA"], NOON),
        "a feeding counts beside the link"
    );
    tied.keep(NOON).expect("kept");
    assert_eq!(
        fs::read_to_string(&elsewhere).expect("read"),
        sound,
        "nothing is written through the link"
    );
    assert!(
        fs::symlink_metadata(file(dir.path()))
            .expect("it is there")
            .is_file(),
        "and a file of the node's own stands in its place"
    );
}

#[test]
fn feedings_are_kept_as_one_counts_and_once_a_minute_at_the_most() {
    let dir = tempfile::tempdir().expect("a folder");
    let (tied, _) = started(dir.path(), NOON);
    tied.keep(NOON).expect("nothing to keep");
    assert!(
        !file(dir.path()).exists(),
        "a node that fed no cell writes nothing"
    );
    assert!(tied.fed("slack", ["AAAAAA"], NOON), "a feeding counts");
    tied.keep(NOON).expect("kept");
    let first = fs::read_to_string(file(dir.path())).expect("read");
    assert!(
        tied.fed("slack", ["BBBBBB"], NOON + 1000),
        "another cell's counts a second on"
    );
    tied.keep(NOON + 1000).expect("left");
    assert_eq!(
        fs::read_to_string(file(dir.path())).expect("read"),
        first,
        "a feeding counted within a minute of the last write waits"
    );
    tied.keep(NOON + MINUTE).expect("kept");
    let (again, _) = started(dir.path(), NOON + MINUTE);
    assert_eq!(
        again.fed_of("slack", NOON + MINUTE),
        (2, 2),
        "and is written a minute on"
    );
    let nowhere = Tied::default();
    assert!(
        nowhere.fed("slack", ["AAAAAA"], NOON),
        "a node with no folder counts all the same"
    );
    nowhere
        .keep(NOON)
        .expect("a node with no folder keeps none");
}

#[test]
fn what_is_kept_of_a_day_is_a_minute_of_its_last_hour_and_an_hour_before() {
    let dir = tempfile::tempdir().expect("a folder");
    let (tied, _) = started(dir.path(), NOON);
    for minute in 0..180 {
        assert!(
            tied.fed("slack", ["AAAAAA"], NOON + minute * MINUTE),
            "a cell fed a minute on counts again: {minute}"
        );
    }
    let now = NOON + 179 * MINUTE;
    tied.keep(now).expect("kept");
    let kept: Value =
        serde_json::from_str(&fs::read_to_string(file(dir.path())).expect("read")).expect("JSON");
    assert_eq!(
        kept["fed"]["slack"].as_array().map(Vec::len),
        Some(62),
        "sixty minutes of the last hour and the two hours before it: {kept}"
    );
    let (again, _) = started(dir.path(), now);
    assert_eq!(
        again.fed_of("slack", now),
        (60, 180),
        "and nothing of the count is lost by it"
    );
}

#[tokio::test]
async fn a_find_at_a_node_keeps_the_feeding_it_counts_for_the_node_that_starts_next() {
    let dir = tempfile::tempdir().expect("a folder");
    let mut shared = node(dir.path());
    shared.client = i32::try_from(std::process::id()).ok();
    shared.sensing.tray.stand(&one(&[TERN]), 1_000);
    runs_as(dir.path(), "reader");
    let lines = vec![line(12, json!({"draft": "no"}))];
    let taken = shared.found("changes".to_owned(), lines).await;
    assert!(taken.is_ok(), "{taken:?}");
    let kept = fs::read_to_string(file(dir.path())).expect("the feeding is kept as it counts");
    assert!(kept.contains("\"changes\""), "{kept}");
    let again = node(dir.path());
    let now = jiff::Timestamp::now().as_millisecond();
    assert_eq!(
        again.sensing.tied.fed_of("changes", now),
        (1, 1),
        "a node that starts there says it"
    );
}

// A machine's node stops at each update of the machine, seventeen
// times on one day, as seen: a minute's feedings lost at each would
// leave the day's count short by as many as were fed in them.
#[tokio::test]
async fn a_node_that_stops_keeps_a_feeding_it_counted_inside_the_minute() {
    let dir = tempfile::tempdir().expect("a folder");
    let shared = node(dir.path());
    let now = jiff::Timestamp::now().as_millisecond();
    let tied = &shared.sensing.tied;
    assert!(tied.fed("slack", ["AAAAAA"], now), "a feeding counts");
    shared.keep_fed().await;
    assert!(
        tied.fed("mail", ["AAAAAA"], now),
        "and so does another source's, that second"
    );
    shared.keep_fed().await;
    let (running, _) = started(dir.path(), now);
    assert_eq!(
        (running.fed_of("slack", now), running.fed_of("mail", now)),
        ((1, 1), (0, 0)),
        "while the node runs the minute holds the second back"
    );

    let gathering = tokio::spawn(std::future::pending::<()>());
    shared.stop_sensing(&gathering);

    let (again, why) = started(dir.path(), now);
    assert_eq!(why, None, "what the node kept as it stopped is taken up");
    assert_eq!(
        (again.fed_of("slack", now), again.fed_of("mail", now)),
        ((1, 1), (1, 1)),
        "a node that starts there says both, whatever the minute"
    );
}
