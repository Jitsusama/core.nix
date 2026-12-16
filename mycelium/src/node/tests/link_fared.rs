//! How this node's link with each other machine fared, as the record
//! the `machine` kind serves of that machine says it under `link`.
//!
//! A reader of a node's machines tells a machine whose link drops
//! again and again, or was refused, from one that is only quiet by
//! the node's own word of that link: how many dropped in the last day
//! and, where a refusal stands, when it was kept. These hold the
//! node to saying it of every machine but its own, from what its
//! store keeps, where the kind is served and not on the machines
//! the networks are made of, so no network or cell is made anew
//! for it; to saying no refusal once a link is admitted; and to
//! saying none of the refusal's words.

use super::carried::node;
use super::*;

/// A day, in milliseconds.
const DAY: i64 = 24 * 60 * 60 * 1000;

/// A minute, in milliseconds.
const MINUTE: i64 = 60 * 1000;

/// Has skiff hold `name` as a machine of its realm, as a link
/// carries one.
fn beside(skiff: &Shared<Memory>, name: &str) {
    let said = placement::tests::machine(name, "linux", 32, &["basin"]);
    skiff
        .store
        .put_machine(&said)
        .expect("what it said is kept");
}

/// The record skiff's daemon interface serves of `machine`.
fn record_of(skiff: &Shared<Memory>, machine: &str) -> Value {
    let machines = daemon::Holds::records(skiff, "machine").expect("the node holds the kind");
    let one = machines.get(&format!("machine:{machine}"));
    let one = one.unwrap_or_else(|| panic!("{machine}'s record among {:?}", machines.keys()));
    one.value()
}

/// What a record says of a refusal kept at `at`, whole seconds
/// since the epoch.
fn refused_said(at: i64) -> Value {
    crate::node::link_fared::refused_said(at)
}

/// Dates the refusal skiff's store keeps of `machine`'s link as one
/// kept at `at`, whole seconds since the epoch.
fn kept_at(skiff: &Shared<Memory>, machine: &str, at: i64) {
    skiff.store.date_refusal(machine, at);
}

// A machine the store keeps no drop and no refusal of says none
// dropped and no refusal, so a reader finds the word on every
// record it is laid on. This machine's own record says nothing of
// a link, since it has none with itself, whatever the store keeps
// under its name.
// The machines as the node holds them say none either; what is
// made of them is held by a case of its own.
#[test]
fn each_machine_but_this_one_says_how_its_link_fared() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = node(dir.path());
    beside(&skiff, "tern");
    let tern = record_of(&skiff, "tern");
    assert_eq!(tern["link"], json!({"dropped_last_day": 0}), "{tern}");
    assert_eq!(tern["here"], json!(false), "{tern}");

    let now = jiff::Timestamp::now().as_millisecond();
    skiff
        .store
        .mark_ended("skiff", now)
        .expect("an ending is kept");
    skiff
        .store
        .refuse_link("skiff", "skiff speaks link version 3")
        .expect("a refusal is kept");
    // Measured once, as a node is by its first minute.
    skiff.keep_measured(&skiff.measure());
    let own = record_of(&skiff, "skiff");
    assert_eq!(own["here"], json!(true), "{own}");
    assert_eq!(own.get("link"), None, "{own}");
    assert!(own["first_look_over"].is_boolean(), "{own}");

    let held = skiff.machine_records();
    assert_eq!(held.len(), 2, "both machines: {:?}", held.keys());
    for (key, record) in &held {
        assert_eq!(record.get("link"), None, "{key} as the node holds it");
    }
}

// The networks and the cells are made of the machines as the node
// holds them, and are made anew when those change. A refusal kept
// and an ending marked change the record the kind serves and none
// the makings read, so no model is made for them and no record
// made says a word of a link.
#[tokio::test]
async fn how_a_link_fared_makes_no_network_or_cell_anew() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _, _) = skiff_asked_of_both(dir.path());
    beside(&skiff, "tern");
    cells_and_networks(&skiff, 0);
    let models = MODELS_MADE.get();

    let now = jiff::Timestamp::now().as_millisecond();
    skiff
        .store
        .mark_ended("tern", now)
        .expect("an ending is kept");
    skiff
        .store
        .refuse_link("tern", "tern speaks link version 3")
        .expect("a refusal is kept");
    let tern = record_of(&skiff, "tern");
    assert_eq!(tern["link"]["dropped_last_day"], json!(1), "{tern}");
    assert!(tern["link"]["refused"].is_object(), "{tern}");

    let (cells, networks, made) = cells_and_networks(&skiff, models);
    assert_eq!(made, 0, "no model is made for how a link fared");
    assert!(!cells.is_empty(), "skiff holds cells to say a link of");
    assert!(!networks.is_empty(), "and networks");
    for (key, record) in cells.iter().chain(&networks) {
        let record = record.value().to_string();
        assert!(!record.contains("dropped_last_day"), "{key}: {record}");
    }
}

// Only the links that dropped in the last day are counted, each
// machine's its own: a drop older than a day stands in the
// store until the next is marked, and is no drop of this day's.
#[test]
fn the_links_that_dropped_in_the_last_day_are_counted() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = node(dir.path());
    beside(&skiff, "tern");
    beside(&skiff, "wren");
    let now = jiff::Timestamp::now().as_millisecond();
    for ago in [DAY + MINUTE, DAY - MINUTE, MINUTE] {
        skiff
            .store
            .mark_ended("tern", now - ago)
            .expect("an ending is kept");
    }
    skiff
        .store
        .mark_ended("wren", now - MINUTE)
        .expect("an ending is kept");
    let tern = record_of(&skiff, "tern");
    assert_eq!(
        tern["link"],
        json!({"dropped_last_day": 2}),
        "two of tern's three dropped in the last day: {tern}"
    );
    let wren = record_of(&skiff, "wren");
    assert_eq!(wren["link"], json!({"dropped_last_day": 1}), "{wren}");
}

// A refusal is said by when it was kept, an instant in UTC to the
// second, the last over any before it, and by nothing else: why it
// was refused is in part the refused end's own words, which this
// record says none of. None is said once a link is admitted. The
// store here is the fake, whose clock is the one this asks, so the
// last is dated between two readings of it.
#[test]
fn a_links_refusal_is_said_by_when_it_was_kept_until_one_is_admitted() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = node(dir.path());
    beside(&skiff, "tern");
    skiff
        .store
        .refuse_link("tern", "tern speaks link version 2")
        .expect("a refusal is kept");
    kept_at(&skiff, "tern", 1_700_000_000);
    let tern = record_of(&skiff, "tern");
    assert_eq!(
        tern["link"],
        json!({"dropped_last_day": 0, "refused": {"at": "2023-11-14T22:13:20Z"}}),
        "when it was kept, in UTC to the second, and no more"
    );

    let before = jiff::Timestamp::now().as_second();
    skiff
        .store
        .refuse_link("tern", "tern speaks link version 3")
        .expect("a refusal is kept over it");
    let after = jiff::Timestamp::now().as_second();
    let tern = record_of(&skiff, "tern");
    let at = tern["link"]["refused"]["at"].as_str().unwrap_or_default();
    let kept = at.parse().map(jiff::Timestamp::as_second);
    // A store may date a refusal by a clock that reads a moment
    // behind the one asked here, so the second before counts, as it
    // does where the store's own cases date one.
    assert!(
        kept.is_ok_and(|kept| (before - 1..=after).contains(&kept)),
        "the last, kept from {before} to {after}, over the one before: {tern}"
    );
    assert!(
        !tern.to_string().contains("speaks"),
        "none of the refusal's words: {tern}"
    );

    skiff
        .store
        .link_admitted("tern")
        .expect("the refusal is forgotten");
    let tern = record_of(&skiff, "tern");
    assert_eq!(
        tern["link"],
        json!({"dropped_last_day": 0}),
        "a link admitted ends it: {tern}"
    );
}

// A refusal the store dates at a time no instant says is said all
// the same, with no time: a file may be dated past any instant, and
// a reader that found no `refused` there would take the machine for
// one never refused.
// One dated before the epoch is said as the instant it is. Each is
// held on the record a reader is served, and not by its words alone.
#[test]
fn a_refusal_kept_at_a_time_no_instant_says_is_said_with_no_time() {
    assert_eq!(
        refused_said(1_700_000_000),
        json!({"at": "2023-11-14T22:13:20Z"}),
        "a time an instant says, in UTC to the second"
    );
    assert_eq!(
        refused_said(-90),
        json!({"at": "1969-12-31T23:58:30Z"}),
        "a time before the epoch"
    );
    assert_eq!(refused_said(i64::MAX), json!({}), "past any instant");
    assert_eq!(refused_said(i64::MIN), json!({}), "before any instant");

    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = node(dir.path());
    beside(&skiff, "tern");
    skiff
        .store
        .refuse_link("tern", "tern speaks link version 3")
        .expect("a refusal is kept");
    let before_the_epoch = json!({"at": "1969-12-31T23:58:30Z"});
    for (at, said) in [(i64::MAX, json!({})), (-90, before_the_epoch)] {
        kept_at(&skiff, "tern", at);
        let tern = record_of(&skiff, "tern");
        assert_eq!(
            tern["link"],
            json!({"dropped_last_day": 0, "refused": said}),
            "on the record, one kept at {at}: {tern}"
        );
    }
}
