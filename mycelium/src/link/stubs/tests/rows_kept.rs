//! What a making of stubs keeps of the one before it, and that it
//! makes of any reading the stubs a making with nothing kept makes:
//! a presence whose very body stands where it stood is given the stub
//! made of it, so only what the keeping costs may differ, never what
//! is told.
//!
//! A module of `../../stubs.rs`'s tests, kept apart since that file
//! is past the length a file may have.

use std::cell::Cell;

use super::super::super::built;
use super::*;

/// The quest these cases keep home once its mark is turned.
const HOME: &str = "QEST-20260101-HOMEQ1";

/// The lane of kestrel's numbered `nth`, going by one name of its own.
fn row(nth: usize) -> Presence {
    lane(&format!("ROW-k{nth}"), "kestrel", &[&format!("K{nth}ROW")])
}

/// `lane` saying `value` under `key`, in a body of its own as a store
/// reads one whose file changed.
fn saying(lane: &Presence, key: &str, value: Value) -> Presence {
    let mut said = (*lane.body).clone();
    let body = said.as_object_mut().expect("a lane's body is a map");
    body.insert(key.to_owned(), value);
    Presence {
        body: Arc::new(said),
        ..lane.clone()
    }
}

/// The presence of `session` among `lanes`, to be changed where it
/// stands.
fn of<'a>(lanes: &'a mut [Presence], session: &str) -> &'a mut Presence {
    let found = lanes.iter_mut().find(|lane| lane.session == session);
    found.expect("the case holds a presence of that session")
}

/// What the stub made of `session` says under `key` to a worker, null
/// where `made`, of `lanes`, holds no stub of it or the stub says no
/// such thing.
fn says(made: &Made, lanes: &[Presence], session: &str, key: &str) -> Value {
    let place = lanes.iter().position(|lane| lane.session == session);
    let stub = place
        .and_then(|place| made.get(place))
        .and_then(Option::as_ref);
    (stub.and_then(|stub| stub.bare.get(key)).cloned()).unwrap_or_default()
}

/// What each stub of `made` says, to a peer and to a worker, in the
/// reading's order.
fn said(made: &Made) -> Vec<Option<(Value, Value)>> {
    let both = |stub: &Stub| ((*stub.whole).clone(), (*stub.bare).clone());
    made.iter().map(|stub| stub.as_ref().map(both)).collect()
}

/// The stubs made of `lanes` at `now` by what `before` keeps, held to
/// those a making with nothing kept makes of the same reading and the
/// same count of who goes by what.
fn made_as_afresh(
    lanes: &[Presence],
    before: &mut Before,
    now: i64,
    home: impl Fn(&str, &str) -> bool + Copy,
    step: &str,
) -> Made {
    let reading = Reading::new(lanes.to_vec());
    let known = crate::link::usable::known(&reading, now);
    let kept = super::super::make(&reading.presences, &known, before, now, home);
    let mut nothing = Before::default();
    let afresh = super::super::make(&reading.presences, &known, &mut nothing, now, home);
    assert_eq!(
        said(&kept),
        said(&afresh),
        "{step}: what was kept made the stubs a making with nothing kept makes"
    );
    kept
}

#[tokio::test(start_paused = true)]
async fn what_a_making_keeps_makes_the_stubs_a_making_with_nothing_kept_does() {
    // Proves keeping what was made of each presence changes nothing a
    // link is told: through a run of readings that each move one
    // thing a stub comes of, the stubs made by what was kept say
    // what those made with nothing kept say, every one.
    let turned = Cell::new(false);
    let home = |quest: &str, _: &str| turned.get() && quest == HOME;
    let mut before = Before::default();
    let mut lanes: Vec<Presence> = (0..6).map(row).collect();
    lanes.push(saying(&row(6), "quest", json!(HOME)));
    lanes.push(lane("ROW-twin", "kestrel", &["TWINK"]));
    lanes.push(lane("ROW-twin", "wren", &["TWINW"]));
    lanes.push(lane("ROW-w0", "wren", &["W0ROW"]));
    let here = json!({"session": "ROW-here", "addresses": ["HEREROW"]});
    lanes.push(presence("ROW-here", None, here));
    made_as_afresh(&lanes, &mut before, 0, home, "the first reading");
    made_as_afresh(&lanes, &mut before, 0, home, "the same said again");

    let moved = of(&mut lanes, "ROW-k1");
    *moved = saying(moved, "title", json!("another lane"));
    let made = made_as_afresh(&lanes, &mut before, 0, home, "a body said anew");
    assert_eq!(
        says(&made, &lanes, "ROW-k1", "title"),
        "another lane",
        "the one that said something new is told by what it says now"
    );

    lanes.remove(2);
    made_as_afresh(&lanes, &mut before, 0, home, "a session gone");
    lanes.insert(2, row(9));
    made_as_afresh(&lanes, &mut before, 0, home, "a session come");

    lanes.push(lane("ROW-taker", "kestrel", &["K3ROW"]));
    let made = made_as_afresh(&lanes, &mut before, 0, home, "a name taken");
    assert_eq!(
        says(&made, &lanes, "ROW-k3", "addresses"),
        json!([]),
        "a name another session came to go by is left off the stub of one that said nothing"
    );
    lanes.pop();
    let made = made_as_afresh(&lanes, &mut before, 0, home, "a name let go");
    assert_eq!(
        says(&made, &lanes, "ROW-k3", "addresses"),
        json!(["K3ROW"]),
        "and is told again once the other is gone"
    );

    of(&mut lanes, "ROW-k5").elsewhere = Some("wren".to_owned());
    let made = made_as_afresh(&lanes, &mut before, 0, home, "a machine moved");
    assert_eq!(
        says(&made, &lanes, "ROW-k5", RELAYED_FROM),
        "wren",
        "a session that lives elsewhere now is told as living there"
    );

    turned.set(true);
    tokio::time::advance(MADE_STANDS.saturating_add(Duration::from_millis(1))).await;
    let made = made_as_afresh(&lanes, &mut before, 0, home, "a quest kept home");
    assert_eq!(
        says(&made, &lanes, "ROW-k6", "title"),
        Value::Null,
        "a worker is told no title of a quest kept home, once its mark is asked again"
    );

    of(&mut lanes, "ROW-k0").lives = false;
    let made = made_as_afresh(&lanes, &mut before, 0, home, "a session that lives no more");
    assert_eq!(
        says(&made, &lanes, "ROW-k0", "session"),
        Value::Null,
        "no stub is told of a session that lives no more, though it says what it said"
    );

    of(&mut lanes, "ROW-w0").unreachable_since = Some(0);
    let made = made_as_afresh(&lanes, &mut before, 0, home, "a machine out of reach");
    assert_eq!(
        says(&made, &lanes, "ROW-w0", "session"),
        "ROW-w0",
        "a stub stands for a session whose machine went out of reach a moment ago"
    );
    let later = lapses_at(0).saturating_add(1);
    let made = made_as_afresh(&lanes, &mut before, later, home, "out of reach too long");
    assert_eq!(
        says(&made, &lanes, "ROW-w0", "session"),
        Value::Null,
        "and stands no longer by the clock alone, nothing said anew"
    );
    made_as_afresh(&lanes, &mut before, later, home, "the last said again");
}

/// How many lanes of kestrel's the cases below tell tern of.
const LANES: usize = 8;

#[test]
fn a_making_weighs_only_the_presence_that_came_or_said_something_new() {
    // Proves a making asks what a stub was made of only of a presence
    // that moved: of eight sessions told, one that says another title
    // is weighed and the seven that stood are not, and a session gone
    // from among them or come there leaves the others unweighed too.
    let mut lanes: Vec<Presence> = (0..LANES).map(row).collect();
    told_tern(&Reading::new(lanes.clone()));
    assert_eq!(
        built::taken("stub weighed"),
        LANES,
        "each of {LANES} sessions first told of is weighed"
    );
    told_tern(&Reading::new(lanes.clone()));
    assert_eq!(
        built::taken("stub weighed"),
        0,
        "none is weighed of a reading in which every session says what it said"
    );

    let moved = of(&mut lanes, "ROW-k1");
    *moved = saying(moved, "title", json!("another lane"));
    let told = told_tern(&Reading::new(lanes.clone()));
    let title = told.stubs.get("ROW-k1").and_then(|stub| stub.get("title"));
    assert_eq!(
        (title.cloned(), built::taken("stub weighed")),
        (Some(json!("another lane")), 1),
        "the one that said something new is told by it, and it alone is weighed"
    );

    lanes.remove(3);
    let told = told_tern(&Reading::new(lanes.clone()));
    assert_eq!(
        (told.stubs.len(), built::taken("stub weighed")),
        (LANES - 1, 0),
        "a session gone from among them leaves those after it unweighed"
    );
    lanes.insert(3, row(LANES));
    let told = told_tern(&Reading::new(lanes.clone()));
    assert_eq!(
        (told.stubs.len(), built::taken("stub weighed")),
        (LANES, 1),
        "one come among them is weighed, and those after it are not"
    );
}

#[test]
fn a_session_whose_name_another_takes_is_weighed_though_it_said_nothing_new() {
    // Proves what is kept of a presence stands only while who goes by
    // what is counted as it was: a session that says the very body it
    // said loses a name another session comes to go by, and has it
    // back once that one is gone.
    let mut lanes: Vec<Presence> = (0..LANES).map(row).collect();
    told_tern(&Reading::new(lanes.clone()));
    told_tern(&Reading::new(lanes.clone()));
    built::taken("stub weighed");
    let names = |told: &Told| {
        let stub = told.stubs.get("ROW-k3");
        stub.and_then(|stub| stub.get("addresses")).cloned()
    };

    lanes.push(lane("ROW-taker", "kestrel", &["K3ROW"]));
    let told = told_tern(&Reading::new(lanes.clone()));
    let weighed = built::taken("stub weighed");
    assert_eq!(
        names(&told),
        Some(json!([])),
        "a name another session came to go by is left off the stub"
    );
    assert!(
        weighed >= 2,
        "the session that lost the name is weighed with the one that took it, {weighed} in all"
    );

    lanes.pop();
    let told = told_tern(&Reading::new(lanes.clone()));
    let weighed = built::taken("stub weighed");
    assert_eq!(
        names(&told),
        Some(json!(["K3ROW"])),
        "and is told again once the other is gone"
    );
    assert!(
        weighed >= 1,
        "the session that has its name back is weighed again, {weighed} in all"
    );
}
