//! What a worker's end tells and sends a machine held by its reach,
//! no more than a worker is told or sent until an answer judges it,
//! with what the hold may not take, a session it was told before and
//! a line across a link's end; and what an end whose own machine is
//! held tells and keeps of a worker that didn't make it: every
//! session, through the hold and as it lifts.

use super::*;

/// Starts on `store` one session more than a worker tells another,
/// `tide000` on, each saying a model and a fence, and gives the last
/// by its id.
fn one_more_than_few(store: &Memory) -> String {
    for n in 0..=stubs::MOST_FROM {
        let tide = format!("tide{n:03}");
        let lane = json!({
            "session": tide, "addresses": [], "groups": [], "model": "m", "fence": "none"
        });
        store.start_here(&tide, lane, true);
    }
    format!("tide{:03}", stubs::MOST_FROM)
}

/// What a machine that costs money declares: a worker whatever its
/// judge's node guards.
fn costs() -> Value {
    json!({"reach": [], "outlives": [], "costs_money": true, "taints": []})
}

// A machine held by its reach was told every session of a worker
// that didn't make it, whole, for as long as that worker's node
// gave no answer of what it guards, though a reach gives it none
// of the standing that opens them. It is told no more of them
// than a worker is. Skiff, a
// worker, has one session more than that as tern says a reach: the
// last by its id is left untold. Once an ask reads that skiff's
// node guards nothing and tern says itself again, tern is one of
// the person's own and is told that session, whole, though nothing
// of it moved.
#[tokio::test]
async fn a_workers_end_tells_a_machine_held_by_its_reach_few_and_the_rest_once_it_is_lasting() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (store, answers) = (Memory::default(), Arc::new(AtomicBool::new(false)));
    let last = one_more_than_few(&store);
    let (mut lines, mut far, starting) =
        skiff_unanswered(dir.path(), store.clone(), costs(), &answers).await;

    let mut heard = heard_until(&mut lines, |frame| presence_of(frame, "tide063")).await;
    says(&mut far, &[tern_reaching_cove(), a_steer()]).await;
    heard.extend(heard_until(&mut lines, answers_the_steer).await);
    assert!(
        !heard.iter().any(|frame| presence_of(frame, &last)),
        "tern is held by its reach, so it is told no more of skiff's sessions than a worker \
         is: {heard:?}"
    );
    // One that starts while tern is held is left out too, and the
    // log says what tern is that it is told so few.
    let lane = json!({"session": "tide900", "addresses": [], "groups": []});
    store.start_here("tide900", lane, true);
    until_said(
        "tern isn't told of tide900, living here: a worker tells a machine held by its reach \
         of 64 of its sessions",
    )
    .await;

    answers.store(true, Ordering::SeqCst);
    keeps_until_answered(&starting).await;
    says(&mut far, &[tern_reaching_cove()]).await;
    let told = heard_until(&mut lines, |frame| presence_of(frame, &last)).await;
    assert!(
        matches!(told.last(), Some(Frame::Presence { body, .. }) if body["model"] == "m"),
        "tern is one of the person's own once skiff's node guards nothing, and is told the \
         session left out, whole, though nothing of it moved: {:?}",
        told.last()
    );
    let ended: Vec<&Frame> = (heard.iter().chain(&told))
        .filter(|frame| matches!(frame, Frame::Ended { .. }))
        .collect();
    assert!(
        ended.is_empty(),
        "a link before this one may have told tern each, and none left out was said ended \
         through the hold or as it lifted: {ended:?}"
    );
}

// Such a machine was told each session as one of the person's own
// machines is, its fence and what it does among it. It
// is told as a worker beside skiff reads one, which works with none of
// skiff's sessions here, and again whole once it is judged one of the
// person's own, on no pace and with nothing of the session moved.
#[tokio::test]
async fn a_workers_end_tells_a_machine_held_by_its_reach_as_one_beside_it_until_it_is_lasting() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (store, answers) = (Memory::default(), Arc::new(AtomicBool::new(false)));
    let mut lane = at_work("lane01", &[], ("look", "2026-12-07T12:46:00Z", 1), true);
    lane["fence"] = json!("none");
    store.start_here("lane01", lane, true);
    let (mut lines, mut far, starting) =
        skiff_unanswered(dir.path(), store, costs(), &answers).await;

    let opened = heard_until(&mut lines, |frame| presence_of(frame, "lane01")).await;
    assert_eq!(
        last_said_of(&opened, "lane01")["fence"],
        "none",
        "an end yet to say its machine may be a lasting one, and is told whole"
    );
    says(&mut far, &[tern_reaching_cove(), a_steer()]).await;
    let held = heard_until(&mut lines, answers_the_steer).await;
    assert!(
        held.iter().any(|frame| presence_of(frame, "lane01")),
        "tern says a reach and is held by it, so it is told the session again: {held:?}"
    );
    let beside = last_said_of(&held, "lane01");
    for field in ["fence", "step", "strip"] {
        assert!(
            beside.get(field).is_none(),
            "a machine held by its reach kept {field} of a session it works with none of: \
             {beside}"
        );
    }

    answers.store(true, Ordering::SeqCst);
    keeps_until_answered(&starting).await;
    says(&mut far, &[tern_reaching_cove()]).await;
    let whole = heard_until(&mut lines, |frame| presence_of(frame, "lane01")).await;
    assert_eq!(
        last_said_of(&whole, "lane01")["fence"],
        "none",
        "tern is one of the person's own once skiff's node guards nothing, and is told the \
         session whole again"
    );
}

// What a worker's end sends a machine it tells few is judged as a
// send to a worker is, so a line for a group no session of tern's
// hears is held from tern while a reach holds it, as from a worker,
// where it was sent whole. It waits for tern, and once an ask reads
// that skiff's node guards nothing and tern says itself again, the
// line goes, with nothing of it moved.
#[tokio::test]
async fn a_line_held_from_a_machine_held_by_its_reach_goes_once_it_is_lasting() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (store, answers) = (Memory::default(), Arc::new(AtomicBool::new(false)));
    let tide = json!({"session": "tide01", "addresses": ["TIDE01"], "groups": ["#crew"]});
    store.start_here("tide01", tide, true);
    let (mut lines, mut far, starting) =
        skiff_unanswered(dir.path(), store.clone(), costs(), &answers).await;

    heard_until(&mut lines, |frame| presence_of(frame, "tide01")).await;
    says(&mut far, &[tern_reaching_cove(), a_steer()]).await;
    heard_until(&mut lines, answers_the_steer).await;
    let (grouped, marker) = (recent(0, "TIDE01", 1), recent(0, "TIDE01", 2));
    said(&store, &grouped, "#crew");
    said(&store, &marker, "#nobody");
    let early = heard_until(&mut lines, |frame| message_of(frame, &marker)).await;
    assert!(
        !went(&early, &[&grouped]),
        "tern is held by its reach, so it is sent no line a worker can't use: {early:?}"
    );

    answers.store(true, Ordering::SeqCst);
    keeps_until_answered(&starting).await;
    says(&mut far, &[tern_reaching_cove()]).await;
    let late = heard_until(&mut lines, |frame| message_of(frame, &grouped)).await;
    assert!(
        went(&late, &[&grouped]),
        "tern is one of the person's own once skiff's node guards nothing, and is sent the \
         line held from it: {late:?}"
    );
}

// A line held from a held machine is no line held from a worker: a
// worker never comes to use it, and a held machine may be the
// person's own. So it waits as a word heard over a link does there,
// whether it was held before tern said its reach or after, and a
// link that ends in order with tern still held keeps each for the
// next, however long ago it was said. Skiff's node then guards
// nothing, and the link after it sends tern both.
#[tokio::test]
async fn a_line_held_from_a_held_machine_past_its_hour_goes_by_the_link_after_once_it_is_lasting() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (store, answers) = (Memory::default(), Arc::new(AtomicBool::new(false)));
    let tide = json!({"session": "tide01", "addresses": ["TIDE01"], "groups": ["#crew"]});
    store.start_here("tide01", tide, true);
    let first = dir.path().join("first");
    std::fs::create_dir(&first).expect("a folder");
    let opens = (
        skiff_starting(&first, costs(), &answers),
        &opening("tern")[..],
    );
    let (mut lines, mut far, _starting, ended) =
        skiff_dialled_until(realm("skiff"), &first, store.clone(), opens).await;

    // Skiff has said it is a worker, and tern nothing of its machine:
    // a line no session of tern's hears is held from it, as it is
    // from any end a worker has yet to hear.
    heard_until(&mut lines, |frame| matches!(frame, Frame::Machine(_))).await;
    let hours = 2 * 3_600_000;
    let (before, after) = (recent(hours, "TIDE01", 1), recent(hours, "TIDE01", 2));
    let (first_marker, marker) = (recent(0, "TIDE01", 3), recent(0, "TIDE01", 4));
    said(&store, &before, "#crew");
    said(&store, &first_marker, "#nobody");
    let mut early = heard_until(&mut lines, |frame| message_of(frame, &first_marker)).await;
    // Tern says its reach and then its first session, which has what
    // skiff holds from it judged again.
    let wren = Frame::Presence {
        body: json!({"session": "wren01", "addresses": ["WREN01"], "groups": []}),
        session: "wren01".to_owned(),
        leases: None,
        held: None,
        started_by: None,
        held_before: Vec::new(),
        returning: None,
    };
    says(&mut far, &[tern_reaching_cove(), wren, a_steer()]).await;
    early.extend(heard_until(&mut lines, answers_the_steer).await);
    said(&store, &after, "#crew");
    said(&store, &marker, "#nobody");
    early.extend(heard_until(&mut lines, |frame| message_of(frame, &marker)).await);
    assert!(
        !went(&early, &[&before]) && !went(&early, &[&after]),
        "tern is held by its reach, so it is sent no line a worker can't use: {early:?}"
    );

    drop((lines, far));
    let ended = tokio::time::timeout(PATIENCE, ended).await;
    assert!(
        matches!(ended, Ok(Ok(Ok(_)))),
        "the link ends in order as tern leaves it: {ended:?}"
    );
    let kept = store.held_back("tern", 0);
    assert!(
        kept.contains(&before) && kept.contains(&after),
        "and keeps for the next link each line it held from tern, two hours old: {kept:?}"
    );

    answers.store(true, Ordering::SeqCst);
    let second = dir.path().join("second");
    std::fs::create_dir(&second).expect("a folder");
    let (mut lines, mut far, _starting) =
        skiff_unanswered(&second, store.clone(), costs(), &answers).await;
    says(&mut far, &[tern_reaching_cove()]).await;
    let sent = |held: &[Frame]| went(held, &[&before]) && went(held, &[&after]);
    let mut late = Vec::new();
    while !sent(&late) {
        let either = |frame: &Frame| message_of(frame, &before) || message_of(frame, &after);
        late.extend(heard_until(&mut lines, either).await);
    }
}
