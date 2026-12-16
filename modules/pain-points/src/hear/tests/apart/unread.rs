//! Pains kept apart through a run whose routes can't be read, or aren't
//! there: such routes stop the run's sends and keep nothing apart for
//! them, yet take no apart state away, which the next run that sends
//! couldn't give back.

use super::*;

/// Routes that send nothing: ones that can't be read, ones that aren't
/// there, and ones read whole that name no cell never to send to and
/// nothing apart.
const UNSENDING: [(Option<&str>, &str); 3] = [
    (Some("{\"apart\":["), "couldn't be read"),
    (None, "were gone"),
    (
        Some(r#"{"from":"EAR001","apart":[]}"#),
        "named nothing apart and sent nothing",
    ),
];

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
        let routes = place.root.join("state/routes.json");
        match broken {
            Some(text) => fs::write(&routes, text).expect("routes broken"),
            None => fs::remove_file(&routes).expect("routes gone"),
        }
        run_at(&place, CELLS, true, AT + 600_000);
        let heard = place.heard();
        assert!(
            heard.len() == 1 && heard[0].apart_at.is_some() && heard[0].apart_in.is_some(),
            "an apart mark was taken away by a run whose routes {why}: {:?}",
            place.heard()
        );
    }
}

/// Routes that are there and send nothing may have lost the cells they
/// keep apart, so a run under them can't tell which pains the keeper
/// may hear: a pain first heard then, in a cell the routes kept apart
/// until they tore, bears no mark and is withheld by nothing. The
/// ledger is safe, since such a run writes none; the hour was not, and
/// quoted the pain as the worst and as the latest said again. Such an
/// hour quotes his words nowhere and names no cell, and keeps its
/// counts. A listener nobody set up, whose routes aren't there, keeps
/// nothing apart and quotes as before (round 000587).
#[test]
fn an_hour_under_routes_that_are_there_and_send_nothing_quotes_and_names_nothing() {
    let words = "no, i keep saying the budget sheet is broken";
    for (broken, why) in UNSENDING {
        let place = apart_place(
            "routes-unread-quoted",
            &[user("e1", "2026-11-16T19:50:00.000Z", words)],
        );
        let routes = place.root.join("state/routes.json");
        match broken {
            Some(text) => fs::write(&routes, text).expect("routes broken"),
            None => fs::remove_file(&routes).expect("routes gone"),
        }
        let (hour, _) = run(&place, CELLS, true);
        let heard = place.heard();
        assert!(
            heard.len() == 1 && heard[0].apart_at.is_none(),
            "the pain wasn't heard once and unmarked, so this case proves nothing: {heard:?}"
        );
        let quoted = (hour.worst.as_deref(), hour.again_latest.as_deref());
        let card = fs::read_to_string(place.root.join("state/hour.json")).expect("the hour");
        if broken.is_none() {
            assert_eq!(
                quoted,
                (Some(words), Some(words)),
                "a listener nobody set up, whose routes {why}, quoted nothing of its hour"
            );
            continue;
        }
        assert_eq!(
            (quoted, hour.again, hour.again_of.len(), hour.open),
            ((None, None), 0, 0, 1),
            "an hour whose routes {why} quoted a pain no route could say the keeper may \
             hear, or lost its count of it: {hour:?}"
        );
        assert!(
            !card.contains("budget sheet"),
            "the hour's file held his words under routes that {why}: {card}"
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
        let routes = place.root.join("state/routes.json");
        match broken {
            Some(text) => fs::write(&routes, text).expect("routes broken"),
            None => fs::remove_file(&routes).expect("routes gone"),
        }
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
