//! Pains kept apart through a run whose routes can't be read, or aren't
//! there: such routes stop the run's sends and keep nothing apart for
//! them, yet take no apart state away, which the next run that sends
//! couldn't give back.

use super::*;

/// Routes that send nothing: ones that can't be read, ones that aren't
/// there, ones read whole that name no cell never to send to and
/// nothing apart, and ones naming a cell apart as a word where a list
/// goes, which the parser's own words would echo.
const UNSENDING: [(Option<&str>, &str); 4] = [
    (Some("{\"apart\":["), "couldn't be read"),
    (None, "were gone"),
    (
        Some(r#"{"from":"EAR001","apart":[]}"#),
        "named nothing apart and sent nothing",
    ),
    (
        Some(r#"{"from":"EAR001","never":["NEVER1"],"apart":"sec001"}"#),
        "named a cell apart as a word, not a list",
    ),
];

/// Breaks the routes at `place` as a row of [`UNSENDING`] says.
fn unsending(place: &Place, broken: Option<&str>) {
    let routes = place.root.join("state/routes.json");
    match broken {
        Some(text) => fs::write(&routes, text).expect("routes broken"),
        None => fs::remove_file(&routes).expect("routes gone"),
    }
}

/// Routes that can't be read, or aren't there, keep nothing apart only
/// for the run's sends, which they stop; they never take a mark away, as
/// a pain carried on into another cell couldn't be marked again
/// (#6842's round, F130, F135, F139). Routes read whole that send
/// nothing, naming no cell never to send to, count as these whatever
/// their `apart` says (F166).
#[test]
fn routes_that_cant_be_read_take_no_apart_mark_away() {
    for (broken, why) in UNSENDING {
        let said = [user("e1", "2026-11-16T19:50:00.000Z", "no, that's broken")];
        let place = apart_place("routes-unread", &said);
        run(&place, CELLS, false);
        let heard = place.heard();
        assert!(
            heard.len() == 1 && heard[0].apart_at.is_some(),
            "the pain wasn't heard once and marked kept apart, so this case proves nothing: \
             {heard:?}"
        );
        unsending(&place, broken);
        run_at(&place, CELLS, true, AT + 600_000);
        let heard = place.heard();
        assert!(
            heard.len() == 1 && heard[0].apart_at.is_some() && heard[0].apart_in.is_some(),
            "an apart mark was taken away by a run whose routes {why}: {:?}",
            place.heard()
        );
    }
}

/// Routes that send nothing on a listener that was set up may have lost
/// the cells they keep apart, so a run under them can't tell which
/// pains the keeper may hear. Its hour quotes his words nowhere and
/// names no cell, though the run before sent the pain to one and counted
/// it; it keeps its counts, the pains said again among them, as an hour
/// that blanked those read to cadence as a clean day; and it says the
/// routes as a trouble, in words that hold nothing the file said. Routes
/// gone are such routes on a listener that was set up: read as a
/// listener nobody set up, the hour named the cell and quoted him
/// (rounds 000587 and 20261216T035852; F1, F3, F4, F16).
#[test]
fn an_hour_under_routes_that_send_nothing_on_a_listener_set_up_quotes_and_names_nothing() {
    let words = "no, i keep saying the budget sheet is broken";
    for (broken, why) in UNSENDING {
        let place = Place::new("routes-unread-quoted");
        routed(&place, r#""apart":[]"#);
        let said = [user("e1", "2026-11-16T19:50:00.000Z", words)];
        place.log("src", "s-live", Path::new("/home/j/src"), &said);
        let (before, _) = run(&place, CELLS, true);
        let heard = place.heard();
        assert!(
            heard.len() == 1
                && heard[0].to.as_deref() == Some("ABC123")
                && heard[0].apart_at.is_none()
                && before.again == 1
                && before.sent_to.contains_key("ABC123"),
            "the pain wasn't sent to ABC123 unmarked and counted as said again, so this case \
             proves nothing: {heard:?} {before:?}"
        );
        unsending(&place, broken);
        let (hour, _) = run_at(&place, CELLS, true, AT + 600_000);
        assert_eq!(
            (
                hour.worst.as_deref(),
                hour.again_latest.as_deref(),
                hour.again_of.len(),
                hour.sent_to.len(),
                hour.unanswered.len()
            ),
            (None, None, 0, 0, 0),
            "an hour whose routes {why} quoted a pain, or named a cell, that no route could \
             say the keeper may hear of: {hour:?}"
        );
        assert_eq!(
            (hour.again, hour.again_week, hour.open),
            (1, 1, 1),
            "an hour whose routes {why} lost a count it could keep: {hour:?}"
        );
        assert!(
            hour.troubles.iter().any(|t| t.contains("routes.json")),
            "an hour whose routes {why}, on a listener that had sent, read as a quiet one: \
             {hour:?}"
        );
        let written = card(&place);
        for kept_back in ["budget sheet", "ABC123", "sec001"] {
            assert!(
                !written.contains(kept_back),
                "the hour's file held {kept_back} under routes that {why}: {written}"
            );
        }
    }
}

/// A listener nobody set up, with no routes file and nothing ever sent,
/// keeps nothing apart: its hour quotes his words as before, and no
/// routes are its trouble.
#[test]
fn a_listener_nobody_set_up_quotes_its_hour_and_has_no_routes_trouble() {
    let words = "no, i keep saying the budget sheet is broken";
    let place = Place::new("never-set-up");
    let said = [user("e1", "2026-11-16T19:50:00.000Z", words)];
    place.log("src", "s-live", Path::new("/home/j/src"), &said);
    let (hour, sent) = run(&place, CELLS, true);
    assert_eq!(
        (
            hour.worst.as_deref(),
            hour.again_latest.as_deref(),
            hour.again
        ),
        (Some(words), Some(words), 1),
        "a listener nobody set up quoted nothing of its hour: {hour:?}"
    );
    assert!(
        sent.is_empty() && hour.troubles.iter().all(|t| !t.contains("routes.json")),
        "a listener nobody set up sent, or said its routes as a trouble: {sent:?} {hour:?}"
    );
    // A run after finds it so still, as the first laid no mark of a
    // set-up (round 20261216T065003337, F8).
    let (hour, _) = run_at(&place, CELLS, true, AT + 300_000);
    assert!(
        hour.worst.as_deref() == Some(words) && !place.root.join("state/was-set-up").exists(),
        "a listener nobody set up laid a mark of one, or its next hour quoted nothing: {hour:?}"
    );
}

/// Routes gone are a listener set up wrong for good, not only while a
/// pain it sent or marked is kept. With none kept that showed as much,
/// routes then taken away read as a listener nobody set up, and its
/// hour quoted a pain said in a cell they had kept apart. The first run
/// to find a routes file, whole or not, lays a mark that stays (HBZALA
/// 95beafe0; round 20261216T065003337, F18, F22).
#[test]
fn routes_gone_after_a_run_that_found_them_quote_nothing_though_no_pain_shows_them() {
    let words = "no, i keep saying the budget sheet is broken";
    for (first, why) in [
        (Some("{\"apart\":["), "couldn't be read"),
        (None, "kept its cell apart"),
    ] {
        let place = Place::new("routes-gone-unshown");
        routed(&place, r#""apart":["abc123"]"#);
        if first.is_some() {
            unsending(&place, first);
        }
        // Nothing was said yet, so this run keeps no pain.
        run(&place, CELLS, true);
        let said = [user("e1", "2026-11-16T19:50:00.000Z", words)];
        place.log("src", "s-live", Path::new("/home/j/src"), &said);
        unsending(&place, None);
        let (hour, sent) = run_at(&place, CELLS, true, AT + 600_000);
        let heard = place.heard();
        assert!(
            heard.len() == 1 && heard[0].apart_at.is_none() && heard[0].to.is_none(),
            "the pain wasn't heard once, unmarked and unsent, so this case proves nothing: \
             {heard:?}"
        );
        assert_eq!(
            (
                hour.worst.as_deref(),
                hour.again_latest.as_deref(),
                hour.sent_to.len()
            ),
            (None, None, 0),
            "routes gone after a run whose routes {why} read as a listener nobody set up, and \
             its hour quoted him: {hour:?}"
        );
        assert!(
            hour.troubles
                .iter()
                .any(|t| t.contains("routes.json is gone from a listener that was set up")),
            "routes gone after a run whose routes {why} were no trouble: {hour:?}"
        );
        assert!(
            sent.is_empty() && !card(&place).contains("budget sheet"),
            "routes gone after a run whose routes {why} sent, or wrote his words to the \
             hour's file: {sent:?}"
        );
    }
}

/// A routes file that is a link to nothing is there and unread, never a
/// listener nobody set up: following the link alone found no file, so
/// the hour said no trouble and quoted him (round 20261216T035852, F15).
#[test]
fn routes_that_are_a_link_to_nothing_are_a_trouble_and_quote_nothing() {
    let words = "no, i keep saying the budget sheet is broken";
    let place = Place::new("routes-dangling");
    std::os::unix::fs::symlink(
        place.root.join("no-such-routes.json"),
        place.root.join("state/routes.json"),
    )
    .expect("a link to nothing");
    let said = [user("e1", "2026-11-16T19:50:00.000Z", words)];
    place.log("src", "s-live", Path::new("/home/j/src"), &said);
    let (hour, _) = run(&place, CELLS, true);
    assert!(
        hour.troubles
            .iter()
            .any(|t| t.contains("routes.json") && t.contains("a link to nothing")),
        "routes that were a link to nothing were no trouble: {hour:?}"
    );
    assert_eq!(
        (hour.worst.as_deref(), hour.again_latest.as_deref()),
        (None, None),
        "an hour whose routes were a link to nothing quoted him: {hour:?}"
    );
}

/// A pain first heard under routes that send nothing bears no mark, and
/// once they are mended nothing withheld it where its session had left
/// the node's list and the wait for a blink was past: it was quoted as
/// the worst though its cell was kept apart. Such a pain is no one's to
/// hear of until a run that sends names its session's cell, which then
/// judges it as any other: kept apart where that cell is, and its own
/// cell's to be sent where it isn't (round 20261216T035852, F5, F22).
#[test]
fn a_pain_first_heard_under_routes_that_send_nothing_waits_for_a_run_that_places_it() {
    let words = "no, i keep saying the budget sheet is broken";
    let (others, _) = super::blink::UNPLACED[1];
    for (apart, kept) in [(r#""apart":["abc123"]"#, true), (r#""apart":[]"#, false)] {
        let place = Place::new("heard-unjudged");
        let said = [user("e1", "2026-11-16T19:50:00.000Z", words)];
        place.log("src", "s-live", Path::new("/home/j/src"), &said);
        unsending(&place, UNSENDING[0].0);
        run(&place, CELLS, true);
        let heard = place.heard();
        assert!(
            heard.len() == 1 && heard[0].apart_at.is_none() && heard[0].to.is_none(),
            "the pain wasn't heard once, unmarked and unsent, so this case proves nothing: \
             {heard:?}"
        );
        routed(&place, apart);
        // Half an hour after it was said, past the wait for a blink, by a
        // node that doesn't name its session.
        let (hour, sent) = run_at(&place, others, true, AT + 20 * 60_000);
        assert_eq!(
            (
                hour.worst.as_deref(),
                hour.again_latest.as_deref(),
                hour.again,
                hour.open
            ),
            (None, None, 0, 1),
            "a pain no run that sends had placed was quoted, counted as said again or \
             left the open count, with {apart}: {hour:?}"
        );
        assert!(
            sent.is_empty() && !card(&place).contains("budget sheet"),
            "a pain no run that sends had placed was sent, or its words written to the \
             hour's file, with {apart}: {sent:?}"
        );
        let (hour, sent) = run_at(&place, CELLS, true, AT + 25 * 60_000);
        let heard = place.heard();
        assert_eq!(
            (heard[0].apart_at.is_some(), heard[0].to.as_deref()),
            (kept, Some("ABC123")),
            "a pain wasn't judged by the run that named its session's cell, with {apart}: \
             {heard:?} {sent:?}"
        );
        assert_eq!(
            hour.worst.as_deref(),
            (!kept).then_some(words),
            "a pain placed at last was quoted against what the routes keep apart, with \
             {apart}: {hour:?}"
        );
    }
}

/// Nor does a ledger line quoting such a pain carry it while no run has
/// placed it, at the run that hears it or one after: carried, a pain
/// said in a cell kept apart left the card as another owner's.
#[test]
fn a_pain_first_heard_under_routes_that_send_nothing_is_carried_by_no_ledger_line() {
    let words = "the budget sheet is broken again";
    let said = [user("e1", "2026-11-16T19:50:00.000Z", words)];
    let place = apart_place("heard-unjudged-carried", &said);
    place.carrying(words);
    unsending(&place, UNSENDING[0].0);
    for at in [AT, AT + 300_000] {
        run_at(&place, CELLS, true, at);
        let heard = place.heard();
        assert!(
            heard.len() == 1 && !heard[0].carried,
            "a ledger line carried a pain no run that sends had placed, {} ms on: {heard:?}",
            at - AT
        );
    }
}

/// Nor, while they send nothing, do they give up on a pain whose cell
/// was kept apart, failing a listener nobody set up for a pain no send
/// could reach (#6842's round, F159).
#[test]
fn routes_gone_give_up_on_no_pain_marked_apart() {
    let said = [user("e1", "2026-11-16T19:50:00.000Z", "no, that's broken")];
    let place = apart_place("routes-gone-given-up", &said);
    run(&place, CELLS, false);
    let heard = place.heard();
    assert!(
        heard.len() == 1 && heard[0].apart_at.is_some() && heard[0].routed_at.is_none(),
        "the pain wasn't left unsent and marked kept apart, so this case proves nothing: \
         {heard:?}"
    );
    fs::remove_file(place.root.join("state/routes.json")).expect("routes gone");
    let (hour, _) = run_at(&place, CELLS, true, AT + APART_MS);
    assert!(
        !given_up(&hour),
        "a run whose routes were gone gave up on a pain marked apart: {hour:?}"
    );
}

/// Nor do they let a ledger quoting a pain sent to its cell kept apart
/// carry it, which would take its open miss off the card for good
/// (#6842's round, F149).
#[test]
fn routes_that_cant_be_read_let_no_ledger_carry_a_pain_sent_apart() {
    for (broken, why) in UNSENDING {
        let said = [user(
            "e1",
            "2026-11-16T19:50:00.000Z",
            "the budget sheet is broken",
        )];
        let place = apart_place("routes-unread-carried", &said);
        run(&place, CELLS, true);
        let heard = place.heard();
        assert!(
            heard.len() == 1 && heard[0].routed_at.is_some() && heard[0].apart_at.is_some(),
            "the pain wasn't heard once, sent to its cell and marked kept apart, so this case \
             proves nothing: {heard:?}"
        );
        place.carrying("the budget sheet is broken");
        unsending(&place, broken);
        run_at(&place, CELLS, true, AT + 600_000);
        let heard = place.heard();
        assert!(
            heard.len() == 1 && !heard[0].carried && heard[0].is_miss(),
            "a ledger carried a pain sent apart, or it was let go, in a run whose routes {why}: \
             {heard:?}"
        );
    }
}

/// Nor one sent to a cell before it was kept apart, once its session has
/// left the node's list: it's marked by the cell it went to, so routes
/// that can't be read after keep it apart still (#6842's round, F164,
/// F173).
#[test]
fn routes_that_cant_be_read_let_no_ledger_carry_a_pain_sent_before_its_cell_was_apart() {
    let words = "the budget sheet is broken";
    let place = apart_place(
        "routes-unread-sent-before",
        &[user("e1", "2026-11-16T19:50:00.000Z", words)],
    );
    routed(&place, r#""apart":[]"#);
    run(&place, CELLS, true);
    routed(&place, r#""apart":["abc123"]"#);
    let session_gone = r#"{"Ok":{"Sessions":[
        {"id":"s-void","address":"VOID01","state":"idle"}]}}"#;
    run_at(&place, session_gone, true, AT + 300_000);
    let heard = place.heard();
    assert!(
        heard.len() == 1 && heard[0].to.as_deref() == Some("ABC123"),
        "the pain wasn't sent to ABC123 alone, so this case proves nothing: {heard:?}"
    );
    place.carrying(words);
    fs::write(place.root.join("state/routes.json"), "{\"apart\":[").expect("routes broken");
    run_at(&place, session_gone, true, AT + 600_000);
    let heard = place.heard();
    assert!(
        heard.len() == 1 && !heard[0].carried && heard[0].is_miss(),
        "a ledger carried a pain sent before its cell was kept apart, under routes that \
         couldn't be read: {heard:?}"
    );
}

/// The harm a kept mark guards against: a pain marked apart, carried on
/// into a cell not kept apart while the routes can't be read, never
/// reaches the keeper or the misses ledger once they can again
/// (#6842's round, F151).
#[test]
fn a_pain_marked_apart_carried_on_while_routes_cant_be_read_stays_from_the_keeper() {
    let said = [user(
        "e1",
        "2026-11-16T19:30:00.000Z",
        "no, that's broken again",
    )];
    let place = apart_place("carried-on-unread", &said);
    run(&place, CELLS, false);
    let heard = place.heard();
    assert!(
        heard.len() == 1 && heard[0].apart_at.is_some() && heard[0].routed_at.is_none(),
        "the pain wasn't left unsent and marked kept apart, so this case proves nothing: \
         {heard:?}"
    );
    fs::write(place.root.join("state/routes.json"), "{\"apart\":[").expect("routes broken");
    place.log_from("11", "src", "s-next", Path::new("/home/j/src"), &said);
    let cells = r#"{"Ok":{"Sessions":[
        {"id":"s-live","address":"ABC123","state":"ended"},
        {"id":"s-next","address":"DEF456","state":"busy"},
        {"id":"s-void","address":"VOID01","state":"idle"}]}}"#;
    let (_, mut sent) = run_at(&place, cells, false, AT + 600_000);
    assert!(
        place.heard().iter().all(|h| h.session == "s-next"),
        "the pain wasn't carried on while the routes couldn't be read, so this case proves \
         nothing: {:?}",
        place.heard()
    );
    routed(&place, r#""apart":["abc123"]"#);
    for later in [AT + 1_200_000, AT + 3 * HOUR_MS] {
        sent.extend(run_at(&place, cells, false, later).1);
    }
    assert!(
        !sent
            .iter()
            .any(|(to, text)| to == "ORCH01" && text.contains("broken again")),
        "the keeper heard of a pain marked apart, carried on while the routes couldn't be \
         read: {sent:?}"
    );
    assert!(
        !fs::read_to_string(place.root.join("misses.jsonl"))
            .unwrap_or_default()
            .contains("s-live/e1"),
        "the misses ledger gained a pain marked apart, carried on while the routes couldn't \
         be read"
    );
}

/// One first heard while the routes couldn't be read bears no mark to
/// keep it, so it is judged by its session's cell once they can be.
/// Carried on meanwhile into a cell not kept apart, it was judged by
/// that one: a pain said in a cell kept apart went into the misses
/// ledger and onto the keeper's card. It stays with the session he said
/// it in until a run that sends has judged it (round
/// 20261216T065003337, F2, F19, F23).
#[test]
fn a_pain_first_heard_while_routes_cant_be_read_carried_on_is_judged_by_the_cell_he_said_it_in() {
    let words = "no, that's broken again";
    let said = [user("e1", "2026-11-16T19:30:00.000Z", words)];
    let place = apart_place("carried-on-unjudged", &said);
    unsending(&place, UNSENDING[0].0);
    run(&place, CELLS, true);
    place.log_from("11", "src", "s-next", Path::new("/home/j/src"), &said);
    let cells = r#"{"Ok":{"Sessions":[
        {"id":"s-live","address":"ABC123","state":"ended"},
        {"id":"s-next","address":"DEF456","state":"busy"},
        {"id":"s-void","address":"VOID01","state":"idle"}]}}"#;
    run_at(&place, cells, true, AT + 600_000);
    let heard = place.heard();
    assert!(
        heard.len() == 1 && heard[0].unjudged() && heard[0].to.is_none(),
        "the pain wasn't heard once, unjudged and unsent, through a log that carried it on, \
         so this case proves nothing: {heard:?}"
    );
    routed(&place, r#""apart":["abc123"]"#);
    let mut sent = Vec::new();
    for later in [AT + 1_200_000, AT + 3 * HOUR_MS] {
        let (hour, went) = run_at(&place, cells, true, later);
        assert_eq!(
            hour.worst, None,
            "the hour quoted a pain said in a cell kept apart, carried on before any run \
             that sends had judged it: {hour:?}"
        );
        sent.extend(went);
    }
    let heard = place.heard();
    assert_eq!(
        heard[0].apart_in.as_deref(),
        Some("ABC123"),
        "a pain first heard under routes that couldn't be read wasn't judged by the cell he \
         said it in: {heard:?}"
    );
    assert!(
        !sent
            .iter()
            .any(|(to, text)| to == "ORCH01" && text.contains("broken again")),
        "the keeper heard of a pain said in a cell kept apart, carried on before it was \
         judged: {sent:?}"
    );
    assert!(
        !fs::read_to_string(place.root.join("misses.jsonl"))
            .unwrap_or_default()
            .contains("s-live/e1"),
        "the misses ledger gained a pain said in a cell kept apart, carried on before it \
         was judged"
    );
}
