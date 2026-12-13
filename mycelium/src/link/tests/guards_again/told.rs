//! What a worker's end tells a machine held by its reach, no more
//! than a worker is told until an answer judges it, with what the
//! hold may not take: a session it was told before, and any line;
//! and what an end whose own machine is held tells and keeps of a
//! worker that didn't make it: every session, through the hold and
//! as it lifts.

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

/// Lays in `dir`'s folder of holds one that keeps the session whose
/// program is `pid`, two terminals joined to it.
fn holds_with_two_joined(dir: &std::path::Path, pid: u32) {
    let held = dir.join("held");
    std::fs::create_dir_all(&held).expect("the held folder");
    let laid = hold::Held {
        id: "5e551011".to_owned(),
        command: vec!["pi".to_owned()],
        folder: dir.to_owned(),
        holder: std::process::id(),
        pid,
        parked: false,
        since: "2026-12-07T12:00:00Z".to_owned(),
        joined: Some(2),
        unjoined_since: None,
        windows: Vec::new(),
    };
    let record = serde_json::to_vec(&laid).expect("a record");
    std::fs::write(held.join("5e551011.json"), record).expect("the hold is kept");
    std::fs::write(held.join("5e551011.sock"), "").expect("its socket stands");
}

// Such a machine was told each session as one of the person's own
// machines is, its fence, what it does and what its holder counts
// joined among it. It
// is told as a worker beside skiff reads one, which works with none of
// skiff's sessions here, and again whole once it is judged one of the
// person's own, on no pace and with nothing of the session moved.
#[tokio::test]
async fn a_workers_end_tells_a_machine_held_by_its_reach_as_one_beside_it_until_it_is_lasting() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (store, answers) = (Memory::default(), Arc::new(AtomicBool::new(false)));
    let mut lane = at_work("lane01", &[], ("look", "2026-12-07T12:46:00Z", 1), true);
    lane["fence"] = json!("none");
    lane["owner"] = json!({"pid": 4242});
    store.start_here("lane01", lane, true);
    holds_with_two_joined(dir.path(), 4242);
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
    for field in ["fence", "step", "strip", "joinedAs"] {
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
    assert_eq!(
        last_said_of(&whole, "lane01")["joinedAs"],
        json!({"joined": 2}),
        "and what its holder counts joined with it"
    );
}
