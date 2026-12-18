//! What acts/turned.rs holds: a done handed to its session awaits that
//! session's word under the name its send bore, is ended by a taking,
//! and turned back is his word no longer, its row standing again
//! marked with why, how often and since when, until the to-do is raised
//! anew, asks something else or leaves; and the hourly count names
//! what awaits and what stands turned back.

use super::*;
use crate::acts::turned::Receipt;
use crate::sends::tests::Stood;

/// Why a session says it took nothing, as the harness words one.
const WHY: &str = "nothing here waits for it any more, so nothing took it";

/// The acts told the three to-dos, with `stood` handing their dones
/// over, and the count of their wakes.
fn handing(stood: &Stood) -> (Arc<Acts>, Arc<AtomicUsize>) {
    *stood.hands.lock().expect("the answer") = Ok(());
    let woken = Arc::new(AtomicUsize::new(0));
    let counted = Arc::clone(&woken);
    let wake: Wake = Box::new(move || {
        counted.fetch_add(1, Ordering::SeqCst);
    });
    let acts = Acts::new(None, None, wake);
    acts.sending(Arc::clone(&stood.sends));
    tell(&acts, &afar());
    (acts, woken)
}

/// His done given on the far to-do and handed to its session: the id
/// that send bore.
fn handed(acts: &Arc<Acts>, stood: &Stood) -> String {
    let shown = shown();
    asked(acts, "done", "Q:far", Some((SKIFF, shown.as_str())));
    stood.turned_after(0);
    let named = stood.named.lock().expect("the ids");
    named.last().cloned().unwrap_or_default()
}

/// The far to-do's record as `acts` tells it where its item says `more`
/// besides.
fn record_saying(acts: &Acts, more: &Value) -> Value {
    let mut told = vec![told_as(&both()[0])];
    for (name, value) in more.as_object().into_iter().flatten() {
        told[0]["item"][name] = value.clone();
    }
    acts.tell(&mut told, &afar());
    told.remove(0)
}

/// The far to-do's record as `acts` tells it.
fn record(acts: &Acts) -> Value {
    record_saying(acts, &json!({}))
}

/// The session SKIFF1 turns the send named `id` back with `why`: what
/// the journal is told.
fn turned_back(acts: &Acts, stood: &Stood, id: &str, why: &str) -> Vec<String> {
    acts.receipt("SKIFF1", id, &Receipt::TurnedBack(why.to_owned()));
    stood.turned_after(0)
}

#[test]
fn a_done_handed_to_its_session_awaits_that_sessions_word_under_its_sends_name() {
    let stood = Stood::refusing("harbour is out of reach");
    let (acts, _) = handing(&stood);
    let id = handed(&acts, &stood);
    let whole = |part: &str| {
        part.parse::<u64>()
            .is_ok_and(|read| read.to_string() == part)
    };
    let parts = id
        .strip_prefix("answer-")
        .and_then(|rest| rest.split_once('-'));
    assert!(
        parts.is_some_and(|(at, nth)| whole(at) && whole(nth)),
        "its send bears a name of the shape an answer's talk has, each part a whole number \
         written as itself: {id:?}"
    );
    let stands = acts.answered();
    assert_eq!(
        stands
            .iter()
            .map(|one| (one.owed, one.id.clone()))
            .collect::<Vec<_>>(),
        [(false, Some(id.clone()))],
        "handed over, it is owed no longer and awaits its session's word under that name"
    );
    assert_eq!(
        (
            &far(&acts, &Settled::default(), &afar())["said"],
            record(&acts).get("turnedBack")
        ),
        (&json!("done"), None),
        "and is his word meanwhile, with nothing said turned back"
    );
    let lines = acts.awaiting(crate::acts::now_ms());
    assert!(
        lines[0].starts_with(
            "<4>a done of the person's handed to a session that has said nothing of it: 1 \
             (\"Q:far\" for SKIFF1, given 0 min ago)"
        ),
        "the hourly count names it, as a warning: {lines:?}"
    );
    acts.receipt("SKIFF1", &id, &Receipt::Taken);
    assert_eq!(
        (stood.turned_after(0), acts.answered()[0].id.clone()),
        (
            vec!["<6>the done given on \"Q:far\" was taken by the session SKIFF1".to_owned()],
            None
        ),
        "its session's word that it took it ends the wait, and the journal is told"
    );
    assert_eq!(
        (
            &far(&acts, &Settled::default(), &afar())["said"],
            acts.awaiting(crate::acts::now_ms()),
            stood.counted().0
        ),
        (
            &json!("done"),
            vec![
                "<6>a done of the person's handed to a session that has said nothing of it: 0"
                    .to_owned(),
                "<6>a done of the person's turned back by its session, whose row waits on \
                 the person again: 0"
                    .to_owned()
            ],
            1
        ),
        "it stays his word, nothing awaits and nothing is sent again"
    );
}

// His row stays away while a done handed to its session awaits that
// session's word, by no clock (DM2UB0, 2026-12-18), so the record says
// that it awaits, which is all the launcher's History reads it by.
#[test]
fn a_done_handed_says_on_its_record_that_it_awaits_its_sessions_word_until_that_comes() {
    let stood = Stood::refusing("harbour is out of reach");
    let (acts, _) = handing(&stood);
    assert_eq!(
        record(&acts).get("awaiting"),
        None,
        "no done given, its record says nothing awaits"
    );
    *stood.hands.lock().expect("the answer") = Err("harbour is out of reach".to_owned());
    let before = crate::acts::now_ms();
    handed(&acts, &stood);
    assert_eq!(
        (acts.answered()[0].owed, record(&acts).get("awaiting")),
        (true, None),
        "a done the node refused is owed, and awaits no word of a session it never reached"
    );
    *stood.hands.lock().expect("the answer") = Ok(());
    stood.turned_after(5);
    let id = stood.named.lock().expect("the ids").last().cloned();
    let told = record(&acts);
    let since = told["awaiting"]["since"].as_str().unwrap_or_default();
    let read = since.parse::<jiff::Timestamp>().ok();
    let read = read.and_then(|at| u64::try_from(at.as_millisecond()).ok());
    assert_eq!(
        (
            acts.answered()[0].owed,
            read.is_some_and(|at| (before / 1000 * 1000..=crate::acts::now_ms()).contains(&at)),
            told["awaiting"].as_object().map(serde_json::Map::len)
        ),
        (false, true, Some(1)),
        "handed over, its record says it awaits its session's word, since when he gave it \
         and no more: {told}"
    );
    let another = afar_as(saying(SKIFF, 2));
    let mut anew = vec![told_as(&both()[0])];
    acts.tell(&mut anew, &another);
    assert_eq!(
        anew[0].get("awaiting"),
        None,
        "raised anew, the to-do is not the one that done was given on: nothing of it awaits"
    );
    acts.receipt("SKIFF1", &id.unwrap_or_default(), &Receipt::Taken);
    assert_eq!(
        record(&acts).get("awaiting"),
        None,
        "its session's word that it took it ends the wait on its record too"
    );
}

#[test]
fn a_done_its_session_turns_back_is_his_word_no_longer_and_its_row_says_why() {
    let stood = Stood::refusing("harbour is out of reach");
    let (acts, woken) = handing(&stood);
    let id = handed(&acts, &stood);
    let before = crate::acts::now_ms();
    let woke = woken.load(Ordering::SeqCst);
    let lines = turned_back(&acts, &stood, &id, WHY);
    assert_eq!(
        lines,
        [
            "<4>the done given on \"Q:far\" for the session SKIFF1 was turned back by that \
          session: 54 letters of why"
        ],
        "the journal is told it was turned back and how long the why is, none of its letters"
    );
    let told = record(&acts);
    let mark = told["turnedBack"].clone();
    let first = mark["at"].as_str().unwrap_or_default().to_owned();
    let read = first.parse::<jiff::Timestamp>().ok();
    let read = read.and_then(|at| u64::try_from(at.as_millisecond()).ok());
    assert_eq!(
        (
            far(&acts, &Settled::default(), &afar()),
            &mark["why"],
            &mark["times"],
            &mark["last"],
            read.is_some_and(|at| (before..=crate::acts::now_ms()).contains(&at)),
            woken.load(Ordering::SeqCst) > woke,
            acts.answered().len(),
        ),
        (
            Value::Null,
            &json!(WHY),
            &json!(1),
            &mark["at"],
            true,
            true,
            0
        ),
        "it is his word no longer, its record says why, once, and since when, and the loop \
         is woken to tell it: {mark}"
    );
    assert_eq!(
        turned_back(&acts, &stood, &id, WHY),
        Vec::<String>::new(),
        "the same word said twice is taken once"
    );
    let again = handed(&acts, &stood);
    assert_ne!(
        again, id,
        "a done on the row that came back is sent under a new name"
    );
    assert_eq!(
        &far(&acts, &Settled::default(), &afar())["said"],
        &json!("done"),
        "and is his word again meanwhile"
    );
    let long = "x".repeat(300);
    assert_eq!(
        turned_back(&acts, &stood, &again, &long),
        [
            "<4>the done given on \"Q:far\" for the session SKIFF1 was turned back again, 2 \
          times: 300 letters of why"
        ],
        "turned back again, the journal is told how often"
    );
    let mark = record(&acts)["turnedBack"].clone();
    assert_eq!(
        (
            &mark["at"],
            &mark["times"],
            mark["why"].as_str().map(str::len)
        ),
        (&json!(first), &json!(2), Some(200)),
        "the mark keeps when it was first turned back, counts each, and cuts the why: {mark}"
    );
    let lines = acts.awaiting(crate::acts::now_ms());
    assert_eq!(
        lines[1],
        "<6>a done of the person's turned back by its session, whose row waits on the \
         person again: 1 (\"Q:far\" for SKIFF1, 2 times)",
        "and the hourly count names it"
    );
    let third = handed(&acts, &stood);
    assert_eq!(
        turned_back(&acts, &stood, &third, " "),
        [
            "<4>the done given on \"Q:far\" for the session SKIFF1 was turned back again, 3 \
          times: no why given"
        ],
        "a why of spaces alone is told as none"
    );
}

#[test]
fn a_turned_back_mark_holds_while_the_to_do_asks_the_same_and_leaves_once_it_doesnt() {
    let cases = [
        (
            json!({"why": "said in other words"}),
            true,
            "a why reworded asks the same",
        ),
        (
            json!({"title": "Another"}),
            false,
            "another title asks something else",
        ),
        (
            json!({"raisedAt": "2026-12-17T20:00:00.000Z"}),
            false,
            "raised anew, it is a new ask",
        ),
    ];
    for (more, stays, why) in cases {
        let stood = Stood::refusing("harbour is out of reach");
        let (acts, _) = handing(&stood);
        let id = handed(&acts, &stood);
        turned_back(&acts, &stood, &id, WHY);
        assert!(record(&acts).get("turnedBack").is_some(), "marked first");
        let told = record_saying(&acts, &more);
        assert_eq!(told.get("turnedBack").is_some(), stays, "{why}: {told}");
        assert_eq!(
            (
                record(&acts).get("turnedBack").is_some(),
                acts.turned().len()
            ),
            (stays, usize::from(stays)),
            "{why}, and a mark that left is kept no more"
        );
    }
    let stood = Stood::refusing("harbour is out of reach");
    let (acts, _) = handing(&stood);
    let id = handed(&acts, &stood);
    turned_back(&acts, &stood, &id, WHY);
    acts.tell(&mut Vec::new(), &Afar::new());
    assert_eq!(
        acts.turned(),
        [],
        "one whose to-do is told no longer is forgotten"
    );
}

#[test]
fn what_was_kept_before_the_daemon_started_awaits_and_stands_marked_again() {
    let stood = Stood::refusing("harbour is out of reach");
    let (acts, _) = handing(&stood);
    let id = handed(&acts, &stood);
    let started = |dones: &[Answered], marks: Vec<Turned>| {
        let stood = Stood::refusing("harbour is out of reach");
        let acts = Acts::new(None, None, unwoken());
        acts.sending(Arc::clone(&stood.sends));
        acts.restored(dones, marks);
        tell(&acts, &afar());
        (acts, stood)
    };
    let (again, sends) = started(&acts.answered(), Vec::new());
    assert_eq!(
        (
            sends.turned_after(0),
            sends.counted().0,
            again.answered()[0].id.clone(),
            &far(&again, &Settled::default(), &afar())["said"]
        ),
        (Vec::new(), 0, Some(id.clone()), &json!("done")),
        "a done handed over before is his word again, sent no more, and awaits its \
         session's word under the name it was sent by"
    );
    let lines = turned_back(&again, &sends, &id, WHY);
    assert_eq!(
        (lines.len(), record(&again)["turnedBack"]["times"].clone()),
        (1, json!(1)),
        "and that word, come after the start, turns it back: {lines:?}"
    );
    let (third, _) = started(&[], again.turned());
    let mark = record(&third)["turnedBack"].clone();
    assert_eq!(
        (&mark["why"], &mark["times"]),
        (&json!(WHY), &json!(1)),
        "a mark kept before stands again on its to-do: {mark}"
    );
}

#[test]
fn a_word_on_a_done_that_stands_no_longer_brings_no_row_back() {
    let stood = Stood::refusing("harbour is out of reach");
    let (acts, _) = handing(&stood);
    let id = handed(&acts, &stood);
    let shown = shown();
    asked(&acts, "notNow", "Q:far", Some((SKIFF, shown.as_str())));
    assert_eq!(
        (
            turned_back(&acts, &stood, &id, WHY),
            record(&acts).get("turnedBack")
        ),
        (Vec::new(), None),
        "his put-off since ends the wait: its session's word on the done is no word on that"
    );
    let stood = Stood::refusing("harbour is out of reach");
    let (acts, _) = handing(&stood);
    let id = handed(&acts, &stood);
    acts.receipt("OTHER1", &id, &Receipt::TurnedBack(WHY.to_owned()));
    acts.receipt("SKIFF1", "answer-7-1", &Receipt::TurnedBack(WHY.to_owned()));
    assert_eq!(
        (
            stood.turned_after(0),
            &far(&acts, &Settled::default(), &afar())["said"]
        ),
        (Vec::new(), &json!("done")),
        "another session's word, or one under another name, is no word on it"
    );
}

#[test]
fn a_talks_lines_say_how_its_session_took_what_it_names() {
    let line = |stage: &str, why: &str| json!({"stage": stage, "why": why});
    let talk = |id: &str, lines: Value| {
        json!({"key": format!("talk:SKIFF1/{id}"), "kind": "talk", "address": "SKIFF1",
            "id": id, "lines": lines})
    };
    let whole = json!({"id": 2, "records": [
        talk("answer-7-1000001", json!([line("delivered", ""), line("replied", "")])),
        talk("answer-7-1000002", json!([])),
        talk("answer-7-1000003", json!([line("failed", "first"), line("failed", "last")])),
    ]});
    let turned = |why: &str| Receipt::TurnedBack(why.to_owned());
    let named = |id: &str, receipt: Receipt| ("SKIFF1".to_owned(), id.to_owned(), receipt);
    assert_eq!(
        receipts(&whole),
        [
            named("answer-7-1000001", Receipt::Taken),
            named("answer-7-1000003", turned("last")),
        ],
        "taken where it says delivered or replied, turned back with the why said last, and \
         nothing where its session has said neither"
    );
    let moved = json!({"id": 2, "changed": [
        talk("answer-7-1000002", json!([line("failed", "gone"), line("delivered", "")])),
        {"key": "talk:SKIFF1/answer-7-1000004", "id": "answer-7-1000004",
            "lines": [line("failed", "")]},
    ], "gone": ["talk:SKIFF1/answer-7-1000001"]});
    assert_eq!(
        receipts(&moved),
        [named("answer-7-1000002", turned("gone"))],
        "a refusal holds wherever it sits, a change is read as a whole record is, and one \
         that names no session says nothing"
    );
}
