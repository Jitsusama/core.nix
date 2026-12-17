//! Who asked for a session's cell, kept on the line of its hold and
//! said again by the start that begins the session again.
//!
//! A start may name who asked for its cell, and the node's book keeps
//! that word on the start's line; a session's row names its maker by
//! the newest line of its hold. The node begins a session again by a
//! start of its own in a new hold, and that start named nobody: a
//! session regrown, whose row named the cell that asked for it, named
//! none from then on, and the map draws a cell to its asker by that
//! word alone. These hold the line of a hold to keeping the word and
//! the node's own begin to saying it.

use super::*;

/// What the row skiff's node holds of `session` says of who asked
/// for its cell, where it says anything.
fn maker_said(skiff: &Shared<Memory>, session: &str) -> Option<Value> {
    let sessions = skiff.lock().state.sessions();
    let row = sessions.iter().find(|one| easing::id(one) == session)?;
    let row = serde_json::to_value(row).expect("a row in JSON");
    row.get("made_by").cloned()
}

/// Keeps in skiff's book a start the person asked just now that
/// went ahead here, held as `held`, saying `more` besides.
fn booked_here(skiff: &Shared<Memory>, held: &str, more: &Value) {
    let at = jiff::Timestamp::now().as_millisecond();
    let mut asked = json!({"at": at, "by": "Person"});
    for (key, value) in more.as_object().into_iter().flatten() {
        asked[key] = value.clone();
    }
    let asked: starts::Kept = serde_json::from_value(asked).expect("a start");
    let admitted = skiff.starts.admit(asked).expect("it may start");
    let landed = (skiff.machine.clone(), held.to_owned());
    skiff.starts.keep(admitted, Ok(landed), 0);
}

// A session a boot ended is begun again in a new hold by a start of
// the node's own. Its line keeps who asked for its cell, a cell or
// the person: the start is booked naming them, the session's row
// names them in the hold it runs in again, and the line of that hold
// keeps the word in turn.
#[tokio::test]
async fn a_session_begun_again_names_the_maker_its_line_keeps() {
    for maker in [json!({"cell": "OSPREY"}), json!("person")] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = booted(dir.path());
        let made = json!({"ran": "none", "made_by": maker});
        left_by_a_boot(&skiff, dir.path(), "o1", ("s-one", "LANE01"), &made);
        skiff.settle_carries();
        let (given, _let_go) = begun(dir.path(), 1).await;
        asked(dir.path(), "o1").await;
        let held = given_after(&given[0], "--id");
        let booked = booked_last(dir.path());
        assert_eq!(
            booked["made_by"], maker,
            "its start is booked naming who its line kept: {booked}"
        );

        let none = json!({});
        comes_back::stands_in(&skiff.store, dir.path(), ("s-one", "LANE01"), held, &none);
        judged(&skiff).await;
        assert_eq!(
            maker_said(&skiff, "s-one"),
            Some(maker.clone()),
            "so its row names them in the hold it runs in again"
        );
        skiff.tell_idle();
        let again = line(dir.path(), held).expect("the hold it runs in again has a line");
        assert_eq!(
            again["made_by"], maker,
            "and that hold's line keeps the word: {again}"
        );
    }
}

// The line of a hold keeps who the node's book says asked for the
// cell of the session in it, read from the book by the hold, and
// nothing its session's presence says of itself.
#[tokio::test]
async fn a_hold_the_book_names_a_maker_of_keeps_that_word_on_its_line() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    comes_back::holds(dir.path(), "p1", &json!({}));
    booked_here(&skiff, "p1", &json!({"made_by": {"cell": "OAR001"}}));
    let says = json!({"made_by": {"cell": "WREN01"}, "madeBy": "WREN01"});
    comes_back::stands_in(&skiff.store, dir.path(), ("s-p1", "LANE01"), "p1", &says);
    skiff.read_sessions();
    skiff.tell_idle();
    let kept = line(dir.path(), "p1").expect("its line is kept");
    assert_eq!(
        kept["made_by"],
        json!({"cell": "OAR001"}),
        "it names who the book does: {kept}"
    );
}

// A line laid as a hold here resumes a session keeps the maker the
// old line said, so a second boot before that session stands there
// still begins it naming them. Once the session stands there the
// line is made again at each look, of the book and of the line
// before: the book names no start of that hold, as of one a hand
// began, and the line before still says the word, so the line does.
#[tokio::test]
async fn a_line_laid_as_a_hold_resumes_keeps_the_maker_the_old_line_said() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    let maker = json!({"cell": "OSPREY"});
    let made = json!({"ran": "none", "made_by": maker});
    left_by_a_boot(&skiff, dir.path(), "o1", ("s-one", "LANE01"), &made);
    let resumes = json!({"command": ["pi", "--session", "s-one"]});
    comes_back::holds(dir.path(), "n1", &resumes);
    assert!(
        looks_and_begins_none(&skiff, dir.path()).await,
        "no start is asked beside the hold that resumes it"
    );
    let laid = line(dir.path(), "n1").expect("the hold that resumes it has a line");
    assert_eq!(laid["made_by"], maker, "with the old line's: {laid}");

    let none = json!({});
    comes_back::stands_in(&skiff.store, dir.path(), ("s-one", "LANE01"), "n1", &none);
    skiff.read_sessions();
    skiff.tell_idle();
    let stood = line(dir.path(), "n1").expect("the hold it stands in has a line");
    assert_eq!(
        (&stood["session"], &stood["made_by"]),
        (&json!("s-one"), &maker),
        "the line made again with the session standing there keeps the word the line \
         before said: {stood}"
    );
}

// A line another account could have written is believed in no maker
// it names, as in no starter: its session, begun strictly as such a
// line's is, is started naming nobody, or that account could draw
// the session under any cell it chose.
#[tokio::test]
async fn a_line_another_account_could_write_names_no_maker_of_the_session_begun() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    let made = json!({"made_by": {"cell": "OSPREY"}});
    left_by_a_boot(&skiff, dir.path(), "o1", ("s-one", "LANE01"), &made);
    let open = fs::Permissions::from_mode(0o664);
    fs::set_permissions(dir.path().join("comes-back").join("o1.json"), open)
        .expect("opened to a group's writing");
    skiff.settle_carries();
    let (given, _let_go) = begun(dir.path(), 1).await;
    asked(dir.path(), "o1").await;
    let booked = booked_last(dir.path());
    assert_eq!(
        (booked["held"].as_str(), booked.get("made_by")),
        (Some(given_after(&given[0], "--id")), None),
        "its start names no maker: {booked}"
    );
}

// A line that says a maker in no shape this build writes one, as a
// later build may, or names a cell that could be no address, is read
// and its session begun, naming nobody: the word costs the line
// itself alone, as it costs a start.
#[tokio::test]
async fn a_line_whose_maker_this_build_cant_read_begins_its_session_naming_none() {
    for unread in [
        json!({"hub": "OSPREY"}),
        json!({"cell": "no address"}),
        json!("Person"),
        json!(7),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = booted(dir.path());
        let made = json!({"ran": "none", "made_by": unread});
        left_by_a_boot(&skiff, dir.path(), "o1", ("s-one", "LANE01"), &made);
        skiff.settle_carries();
        let (given, _let_go) = begun(dir.path(), 1).await;
        asked(dir.path(), "o1").await;
        let booked = booked_last(dir.path());
        assert_eq!(
            (booked["held"].as_str(), booked.get("made_by")),
            (Some(given_after(&given[0], "--id")), None),
            "a line saying {unread} begins its session, naming no maker: {booked}"
        );
    }
}

// The book can't say which of two sessions that claim one hold it
// started, so a session's row names no maker there, and the line of
// that hold keeps none: a session that ended there claims the hold
// still, beside the one that stands in it and whose line it is.
#[tokio::test]
async fn a_hold_two_sessions_claim_keeps_no_maker_on_its_line() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    comes_back::holds(dir.path(), "p1", &json!({}));
    booked_here(&skiff, "p1", &json!({"made_by": {"cell": "OAR001"}}));
    let none = json!({});
    comes_back::stands_in(&skiff.store, dir.path(), ("s-p1", "LANE01"), "p1", &none);
    let gone = json!({"state": "ended"});
    comes_back::stands_in(&skiff.store, dir.path(), ("s-p2", "LANE02"), "p1", &gone);
    skiff.read_sessions();
    skiff.tell_idle();
    let rows = skiff.lock().state.sessions();
    let claim = |one: &&Session| one.held.as_deref() == Some("p1");
    assert_eq!(rows.iter().filter(claim).count(), 2, "both claim the hold");
    let kept = line(dir.path(), "p1").expect("the line of the session that stands in it");
    assert_eq!(
        (
            &kept["session"],
            kept.get("made_by"),
            maker_said(&skiff, "s-p1")
        ),
        (&json!("s-p1"), None, None),
        "neither its line nor its row names a maker: {kept}"
    );
}
