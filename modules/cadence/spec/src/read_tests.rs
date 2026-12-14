//! The record of kind `read`: when a place's reading was taken and
//! until when it stands, served beside a headline read and never
//! beside one said unread.

use std::time::UNIX_EPOCH;

use daemon_serve::asks::Ask;

use super::reading::reading;
use super::*;

/// A headline cadence made, read or saying itself unread.
fn headed(unread: bool) -> Made {
    let mut head = json!({"key": "head:spec", "place": "spec", "said": "1 due"});
    if unread {
        head["unread"] = json!(true);
        head["why"] = json!("none read");
    }
    Made {
        rows: Some(vec![
            json!({"key": "row:spec:a"}),
            json!({"key": "row:spec:b"}),
        ]),
        head: json!({"key": "head:spec", "kind": "head", "head": head}),
    }
}

/// Takes into `kept` what a read of Spec made, or, where it made
/// nothing, the launcher's words for Spec unread, as the loop does.
fn taken(kept: &mut Kept, made: Option<Made>) {
    let unread = || {
        Some(json!({"key": "head:spec", "kind": "head",
        "head": {"key": "head:spec", "place": "spec", "said": "can't read what's in spec now",
            "glyph": "failed", "unread": true, "why": "failed"}}))
    };
    took(kept, made, unread, false);
}

/// The keys `kept` serves, in key order.
fn keys(kept: &Kept) -> Vec<&str> {
    kept.all()
        .filter_map(|record| record["key"].as_str())
        .collect()
}

// A place's reading stands for its fresh time and then for as long as
// the next read may take to come: the places are read one after the
// other, so every place's deadline, not its own alone. Whole seconds,
// the part of one dropped, so it never says a second not yet come.
#[test]
fn a_reading_says_when_it_was_taken_and_until_when_it_stands() {
    let [asked, spec] = &PLACES;
    let at = UNIX_EPOCH + Duration::from_millis(1_000_900);
    assert_eq!(
        [reading(asked, at), reading(spec, at)],
        [
            json!({"key": "read:asked", "kind": "read", "read": {"key": "read:asked",
                "place": "asked", "made": 1000, "until": 1130}}),
            json!({"key": "read:spec", "kind": "read", "read": {"key": "read:spec",
                "place": "spec", "made": 1000, "until": 1370}}),
        ],
        "a reading wasn't said as its place, the second it was taken and the second it \
         stands until: its fresh time and every place's deadline on"
    );
}

// A clock behind the epoch has no second to say, so the reading says
// none it stands until either: what reads it takes it as long over.
#[test]
fn a_reading_taken_by_a_clock_behind_the_epoch_stands_until_nothing() {
    let at = UNIX_EPOCH - Duration::from_secs(5);
    assert_eq!(
        reading(&PLACES[1], at)["read"],
        json!({"key": "read:spec", "place": "spec", "made": 0, "until": 0}),
        "a reading with no second to say was said to stand past the epoch"
    );
}

// The reading is served beside a headline read, with the rows in the
// order they had, and goes with every way a headline comes to say it is
// unread: a read that stopped, cadence's own unread headline, and rows
// gone stale with nobody watching. So what holds a headline that isn't
// unread holds its reading too.
#[test]
fn a_reading_is_served_beside_a_headline_read_and_never_beside_one_unread() {
    let spec = &PLACES[1];
    let at = UNIX_EPOCH + Duration::from_secs(1000);
    let mut kept = Kept::default();
    taken(&mut kept, Some(headed(false)));
    let orders = |kept: &Kept| {
        ["row:spec:a", "row:spec:b"].map(|key| kept.get(key).map(|row| row["row"]["order"].clone()))
    };
    let before = orders(&kept);
    let read = stamped(&mut kept, spec, at);
    let beside = (keys(&kept).join(" "), orders(&kept) == before);
    taken(&mut kept, None);
    let stopped = (keys(&kept).join(" "), stamped(&mut kept, spec, at));
    taken(&mut kept, Some(headed(true)));
    let none_read = (
        stamped(&mut kept, spec, at),
        kept.get("read:spec").is_none(),
    );
    taken(&mut kept, Some(headed(false)));
    let again = stamped(&mut kept, spec, at);
    let stale = (
        unread_kept(&mut kept, "stale"),
        kept.get("read:spec").is_none(),
    );
    assert_eq!(
        (read, beside, stopped, none_read, again, stale),
        (
            true,
            ("head:spec read:spec row:spec:a row:spec:b".to_owned(), true),
            ("head:spec".to_owned(), false),
            (false, true),
            true,
            (true, true)
        ),
        "a reading wasn't served beside a headline read with its rows as they stood, or \
         stayed beside one said unread: by a stopped read, by cadence, or gone stale"
    );
}

// The reading moves only when a reading is taken: served again for the
// same second it moves nothing, and a second on it does, so what
// watches it is told once a read and no more.
#[test]
fn a_reading_moves_what_is_served_only_when_it_is_taken_anew() {
    let spec = &PLACES[1];
    let at = UNIX_EPOCH + Duration::from_secs(1000);
    let mut kept = Kept::default();
    taken(&mut kept, Some(headed(false)));
    let moved = [
        stamped(&mut kept, spec, at),
        stamped(&mut kept, spec, at + Duration::from_millis(900)),
        stamped(&mut kept, spec, at + Duration::from_secs(1)),
    ];
    assert_eq!(
        (
            moved,
            &kept.get("read:spec").expect("its reading")["read"]["made"]
        ),
        ([true, false, true], &json!(1001)),
        "a reading served again for the same second moved what's served, or one taken a \
         second on didn't"
    );
}

// A watch that names no kind is told the rows and the headlines, as
// before the reading was served: it moves at every read, a minute apart
// for Asked For, and would wake every such watch. One that names it
// with the headline gets both.
#[test]
fn the_reading_is_told_only_to_a_watch_that_names_its_kind() {
    let kinds = |line: &str| match DOMAIN.ask(line) {
        Ask::Watch { kinds, .. } => Some(kinds.join(" ")),
        _ => None,
    };
    assert_eq!(
        [
            kinds(r#"{"id":1,"ask":"watch"}"#),
            kinds(r#"{"id":1,"ask":"watch","kind":["head","read"],"place":"spec"}"#),
        ],
        [Some("row head".to_owned()), Some("head read".to_owned())],
        "a watch naming no kind was told the readings, or one naming them was refused"
    );
}
