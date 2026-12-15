//! The starts that began a hold, as the daemon interface's `start`
//! kind lists them: the newest of each hold, by its machine and the
//! hold's id, and what tells the kind's watchers.

use std::collections::BTreeMap;

use serde_json::{Value, json};
use tokio::sync::watch;

use super::bounded::landed;
use super::*;
use crate::node::starts::Ended;

/// The hold these tests list, and the key it is listed by.
const LEFT: (&str, &str) = ("tern", "h-left");
const LEFT_KEY: &str = "start:tern/h-left";

/// What the `start` kind lists of `starts`, each record by its key.
/// The one place these tests ask it.
fn listed(starts: &Starts) -> BTreeMap<String, Value> {
    _ = starts;
    todo!()
}

/// What tells the kind's watchers of `starts`, as one that has heard
/// all that was told so far holds it. The one place these tests ask
/// it.
fn watching(starts: &Starts) -> watch::Receiver<u64> {
    _ = starts;
    todo!()
}

/// Whether `watch` was told since it was last asked, which this
/// marks as heard.
fn told(watch: &mut watch::Receiver<u64>) -> bool {
    let heard = watch.has_changed().expect("the book stands");
    watch.mark_unchanged();
    heard
}

/// Tells `starts` that `hold` ended four seconds after its holder
/// held it, its program leaving with the code 78.
fn ends(starts: &Starts, hold: (&str, &str)) {
    let ended = Ended {
        after_ms: 4_000,
        exit: Some(78),
        signal: None,
    };
    starts.ended(hold.0, hold.1, ended);
}

/// What the record of [`LEFT`] says of how its hold ended, null where
/// it says none.
fn left_ended(starts: &Starts) -> Option<Value> {
    (listed(starts).get(LEFT_KEY)).map(|one| one["ended"].clone())
}

/// Keeps `asked` as a start that failed, so it began no hold.
fn failed(starts: &Starts, asked: Kept) {
    let admitted = starts.admit(asked).expect("it may start");
    starts.keep(admitted, Err("no holder began".to_owned()), 0);
}

// A program that began a hold could hear what became of it only by
// asking again of every hold. Its start is a record of a kind it
// can watch, by its machine and the hold's id, and says of what it
// named only the session it reopens: the name it was asked under is
// its asker's own word, of any length, and no reader needs it.
#[test]
fn a_start_that_began_a_hold_is_listed_by_its_machine_and_hold_with_nothing_else_it_named() {
    let (_dir, starts) = book();
    let start = Kept {
        once: Some("o-nets".to_owned()),
        reopens: Some("s-wren".to_owned()),
        folder: Some("/srv/nets".into()),
        program: Some("pi".to_owned()),
        title: Some("Nets Mended".to_owned()),
        ..asked(By::Person, NOW)
    };
    started(&starts, start, LEFT.0, LEFT.1);

    let listed = listed(&starts);
    assert_eq!(
        listed.keys().collect::<Vec<_>>(),
        [LEFT_KEY],
        "one record, keyed by its machine and its hold's id"
    );
    assert_eq!(
        listed.get(LEFT_KEY),
        Some(&json!({
            "key": LEFT_KEY,
            "kind": "start",
            "heard": NOW,
            "held": LEFT.1,
            "machine": LEFT.0,
            "at": NOW,
            "reopens": "s-wren",
        })),
        "it says its hold, when it was asked and the session it reopens, and nothing more"
    );
}

// A start that failed or was refused began no hold, so there is
// nothing to watch of it, whatever hold a refused one's line names.
#[test]
fn a_start_that_began_no_hold_is_not_listed() {
    let (_dir, starts) = book();
    failed(&starts, asked(By::Person, NOW));
    let refused = landed(asked(By::Person, NOW + 1), LEFT.0, LEFT.1);
    _ = starts.refuse(refused, "its session is parked".to_owned());

    assert_eq!(
        listed(&starts).keys().collect::<Vec<_>>(),
        [""; 0],
        "neither the one that failed nor the one refused is listed"
    );
}

// A hold is started again where a session is brought back in it, and
// a reader asks what became of the hold, not of each start: the
// newest start of the hold is the one listed.
#[test]
fn the_newest_start_of_a_hold_is_the_one_listed() {
    let (_dir, starts) = book();
    started(&starts, asked(By::Person, NOW), LEFT.0, LEFT.1);
    started(&starts, asked(By::Person, NOW + 5), LEFT.0, LEFT.1);

    let listed = listed(&starts);
    let ats: Vec<&Value> = listed.values().map(|one| &one["at"]).collect();
    assert_eq!(
        ats,
        [&json!(NOW + 5)],
        "one record of the hold, by the start kept last"
    );
}

// The reason the kind is there: a program that left four seconds
// after its holder held it is said in its start's record, where a
// watcher of the kind hears it.
#[test]
fn a_hold_that_ended_says_how_in_its_starts_record() {
    let (_dir, starts) = book();
    started(&starts, asked(By::Person, NOW), LEFT.0, LEFT.1);
    assert_eq!(
        left_ended(&starts),
        Some(Value::Null),
        "a hold that stands says no end"
    );

    ends(&starts, LEFT);

    assert_eq!(
        left_ended(&starts),
        Some(json!({"after_ms": 4_000, "exit": 78})),
        "once it ended, its record says after how long and the code its program left with"
    );
}

// A hold's id is unlike only the others of its own machine, and the
// book keeps the starts of every machine: two machines' holds of one
// id are two records, each by its machine, so a watcher of one never
// reads how the other ended.
#[test]
fn two_machines_holds_of_one_id_are_two_records_each_by_its_machine() {
    let (_dir, starts) = book();
    started(&starts, asked(By::Person, NOW), "tern", LEFT.1);
    started(&starts, asked(By::Person, NOW + 1), "kestrel", LEFT.1);
    ends(&starts, ("kestrel", LEFT.1));

    let listed = listed(&starts);
    let said = |key: &str| {
        let one = listed.get(key)?;
        Some([one["at"].clone(), one["ended"].clone()])
    };
    assert_eq!(
        listed.keys().collect::<Vec<_>>(),
        ["start:kestrel/h-left", LEFT_KEY],
        "a record of each machine's hold"
    );
    assert_eq!(
        said("start:kestrel/h-left"),
        Some([json!(NOW + 1), json!({"after_ms": 4_000, "exit": 78})]),
        "kestrel's, which ended"
    );
    assert_eq!(
        said(LEFT_KEY),
        Some([json!(NOW), Value::Null]),
        "and tern's, which says no end of the other's"
    );
}

// A hold that lives all day outlasts the book's bound, and what
// became of it is asked for as long: its start is listed from past
// the bound as it was within it.
#[test]
fn a_start_held_past_the_bound_is_listed_as_one_within_it() {
    let (_dir, starts) = book();
    started(&starts, asked(By::Person, NOW), LIVE.0, LIVE.1);
    crowded(&starts);
    assert_eq!(past(&starts), [LIVE.1], "the start is held past the bound");

    let listed = listed(&starts);
    assert_eq!(
        listed.get("start:tern/h-live").map(|one| one["at"].clone()),
        Some(json!(NOW)),
        "and is listed all the same"
    );
    assert_eq!(
        listed.len(),
        KEPT_MOST + 1,
        "beside every start within the bound"
    );
}

// A watcher is sent the kind again only when it is told, so each
// thing that moves a record tells it, and a start that began no
// hold, which moves none, tells it nothing.
#[test]
fn the_kinds_watchers_are_told_as_a_start_lands_and_as_its_hold_ends() {
    let (_dir, starts) = book();
    let mut watch = watching(&starts);
    assert!(!told(&mut watch), "nothing is told of a book left alone");

    started(&starts, asked(By::Person, NOW), LEFT.0, LEFT.1);
    assert!(told(&mut watch), "a start that began a hold is told");

    failed(&starts, asked(By::Person, NOW + 1));
    assert!(!told(&mut watch), "one that began none is not");

    let refused = landed(asked(By::Person, NOW + 2), GONE.0, GONE.1);
    _ = starts.refuse(refused, "its session is parked".to_owned());
    assert!(
        !told(&mut watch),
        "nor one refused, whatever hold its line names"
    );

    ends(&starts, LEFT);
    assert!(told(&mut watch), "how the hold ended is told");

    ends(&starts, LEFT);
    assert!(
        !told(&mut watch),
        "an end told again of a hold that says one moves no record"
    );
}

// A hold nobody names goes from the book a day on, and its record
// with it: the watchers are told then, or they would hold a record
// the kind lists no more until some other start landed.
#[test]
fn the_kinds_watchers_are_told_as_the_book_lets_a_holds_newest_start_go() {
    let (_dir, starts) = book();
    started(&starts, asked(By::Person, NOW), GONE.0, GONE.1);
    crowded(&starts);
    lives(&starts, &[], LATER);
    let mut watch = watching(&starts);
    lives(&starts, &[], NOW + DAY - 1);
    assert!(
        !told(&mut watch),
        "a judgement that lets nothing go tells nothing"
    );

    lives(&starts, &[], NOW + DAY);

    assert!(told(&mut watch), "the one that lets the start go is told");
    assert_eq!(
        listed(&starts).get("start:tern/h-gone"),
        None,
        "and the start is listed no more"
    );
}
