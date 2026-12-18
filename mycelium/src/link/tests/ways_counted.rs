//! Which machine a way is counted to among those that may yet bring
//! a link dialled out of its rest: the one the way itself gives, and
//! until it gives one, the one whose name the node keeps over it.
//!
//! They sit here and not beside the rests' own tests because the
//! file that keeps the rests is at its length, and they lean on
//! nothing but what it shows the node.

use std::sync::{Arc, Mutex};

use crate::link::at_rest::AtRest;

// Council 000141 (F6, F13) and 000143 (F59) on the change that
// counts a way by its kept name: nothing held that the name a way
// gives in this run outranks the kept one, so a way that linked
// another machine since could go on counted to the one it reached
// in a run before with every test green.
#[test]
fn a_kept_name_counts_a_way_only_until_the_way_itself_gives_one() {
    let at_rest = AtRest::default();
    let said = Arc::new(Mutex::new(None));
    let names = Arc::clone(&said);
    let _unlinked = at_rest
        .kept(move || names.lock().expect("the name").clone())
        .named_before(Some("wren".to_owned()));
    let _wren = at_rest.kept(|| Some("wren".to_owned()));
    let _gull = at_rest.kept(|| Some("gull".to_owned()));
    let _wren_aside = at_rest.aside().stands("wren");
    let _gull_aside = at_rest.aside().stands("gull");
    assert!(
        at_rest.may_bring("wren"),
        "two ways are kept to wren, one by its kept name, and one stands aside"
    );
    assert!(!at_rest.may_bring("gull"), "gull's one way stands aside");

    *said.lock().expect("the name") = Some("gull".to_owned());
    assert!(
        !at_rest.may_bring("wren"),
        "a link over it named gull in this run, so it is a way to wren no longer"
    );
    assert!(
        at_rest.may_bring("gull"),
        "and it is a way to gull, one of two with one aside"
    );
}

// Council 000141 (F6) and 000142 (F34): no test failed if the count
// stopped telling this machine's ways from another's, or from one
// that names none and has no name kept.
#[test]
fn a_kept_name_counts_a_way_for_its_machine_alone() {
    let at_rest = AtRest::default();
    let _unlinked = at_rest.kept(|| None).named_before(Some("wren".to_owned()));
    let _unnamed = at_rest.kept(|| None);
    let _gull = at_rest.kept(|| Some("gull".to_owned()));
    let _gull_aside = at_rest.aside().stands("gull");
    assert!(
        !at_rest.may_bring("gull"),
        "gull's one way stands aside, and a way kept by wren's name brings it nothing"
    );
    assert!(
        at_rest.may_bring("wren"),
        "and no way to wren stands aside, whatever stands aside for gull"
    );

    let _wren_aside = at_rest.aside().stands("wren");
    assert!(
        !at_rest.may_bring("wren"),
        "wren's one way, counted by its kept name, stands aside now"
    );
    // Council 000144 (F3, F5, F12): the assert above passes with the
    // kept name counted for nothing, so this one leans on it.
    let _wren = at_rest.kept(|| Some("wren".to_owned()));
    assert!(
        at_rest.may_bring("wren"),
        "two ways are kept to wren, one by its kept name alone, and one stands aside"
    );
}

// Council 000141 (F4, F24) and 000143 (F53): a rest forgotten
// counts each way by the name the way itself gives, never the kept
// one, which the page says and no test held. The way that linked
// wren asks of every way kept but itself, and the other is counted
// to wren by its kept name alone, so wren's dial is awaited no more.
#[tokio::test(start_paused = true)]
async fn a_rest_forgotten_counts_no_way_by_its_kept_name() {
    let at_rest = AtRest::default();
    let linked = at_rest.kept(|| Some("wren".to_owned()));
    let _unlinked = at_rest.kept(|| None).named_before(Some("wren".to_owned()));
    assert!(at_rest.ask("wren", "nothing is on it"));
    at_rest
        .taken("wren", 7)
        .expect("the way that linked it takes it");
    assert!(at_rest.unmarkable("wren"), "its rest is taken back");
    assert!(at_rest.awaited("wren"), "its dial is awaited");

    assert!(!linked.forgets("wren"), "it rests no longer");
    assert!(
        !at_rest.awaited("wren"),
        "the way counted by its kept name alone holds no dial of wren's standing"
    );
    // Council 000145 (F22): the same way is counted to wren, by its
    // kept name, among those that may bring its link. The way that
    // forgot is counted until it goes (council 000146: F35, F41,
    // F45, F49): beside one way aside the two may bring it while
    // that way stands (council 000151: F6), once it goes the way
    // counted by its kept name alone brings nothing, and with a
    // fresh way kept to wren the two may.
    let _aside = at_rest.aside().stands("wren");
    assert!(
        at_rest.may_bring("wren"),
        "the way that forgot is counted until it goes: two are kept to wren, one stands aside"
    );
    drop(linked);
    assert!(
        !at_rest.may_bring("wren"),
        "one way is kept to wren, by its kept name alone, and one stands aside"
    );
    let _fresh = at_rest.kept(|| Some("wren".to_owned()));
    assert!(
        at_rest.may_bring("wren"),
        "two ways are kept to wren, one by its kept name alone, and one stands aside"
    );
}

// A start said of a machine is taken up only where a way the node
// keeps now reaches it. What a node's turns hold is every way kept
// since it started, and a way kept no longer dials nothing.
#[test]
fn the_ways_kept_to_a_machine_now_are_counted_by_its_name() {
    let at_rest = AtRest::default();
    let wren = at_rest.kept(|| Some("wren".to_owned()));
    let _unlinked = at_rest.kept(|| None).named_before(Some("wren".to_owned()));
    let _unnamed = at_rest.kept(|| None);
    let _gull = at_rest.kept(|| Some("gull".to_owned()));
    assert_eq!(
        at_rest.ways_to("wren"),
        2,
        "one way names wren itself and one is kept by wren's name"
    );
    assert_eq!(at_rest.ways_to("gull"), 1, "one way names gull");
    assert_eq!(at_rest.ways_to("tern"), 0, "no way kept reaches tern");

    drop(wren);

    assert_eq!(
        at_rest.ways_to("wren"),
        1,
        "the way that named wren itself is kept no longer"
    );
}
