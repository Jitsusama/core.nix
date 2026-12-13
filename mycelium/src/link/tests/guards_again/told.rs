//! What an end tells a machine held by its reach, and what an end
//! whose own machine is held tells and keeps of a worker that didn't
//! make it: no more than a worker is told or keeps, until an answer
//! judges the held one.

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
        skiff_unanswered(dir.path(), store, costs(), &answers).await;

    let mut heard = heard_until(&mut lines, |frame| presence_of(frame, "tide063")).await;
    says(&mut far, &[tern_reaching_cove(), a_steer()]).await;
    heard.extend(heard_until(&mut lines, answers_the_steer).await);
    assert!(
        !heard.iter().any(|frame| presence_of(frame, &last)),
        "tern is held by its reach, so it is told no more of skiff's sessions than a worker \
         is: {heard:?}"
    );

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

// The other end of the same link, and a whole end run with its own
// machine held: skiff says a reach and its node
// gives no answer of what it guards, and tern, which costs money
// and didn't make skiff, is a worker. Skiff told tern every session
// it has and kept every one tern told. It tells one fewer than its
// one more than a worker tells, and of as many that tern tells it
// keeps one fewer, saying in its log what it is that keeps so few.
#[tokio::test]
async fn an_end_held_by_its_reach_tells_a_worker_that_did_not_make_it_few_and_keeps_few_of_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (store, answers) = (Memory::default(), Arc::new(AtomicBool::new(false)));
    let last = one_more_than_few(&store);
    let reach = json!({"reach": ["cove"], "outlives": [], "costs_money": false, "taints": []});
    let (mut lines, mut far, _starting) =
        skiff_unanswered(dir.path(), store.clone(), reach, &answers).await;

    let mut heard = heard_until(&mut lines, |frame| presence_of(frame, "tide063")).await;
    let mut said = vec![tern_declaring(Some(declares(true)))];
    said.extend((0..=stubs::MOST_FROM).map(|n| {
        let wren = format!("wren{n:03}");
        Frame::Presence {
            body: json!({"session": wren, "addresses": [], "groups": []}),
            session: wren,
            leases: None,
            held: None,
            started_by: None,
            held_before: Vec::new(),
            returning: None,
        }
    }));
    said.push(a_steer());
    says(&mut far, &said).await;
    heard.extend(heard_until(&mut lines, answers_the_steer).await);

    assert!(
        !heard.iter().any(|frame| presence_of(frame, &last)),
        "skiff is held by its reach, so it tells a worker no more of its sessions than a \
         worker tells one: {heard:?}"
    );
    assert!(
        last_said_of(&heard, "tide000").get("fence").is_none(),
        "each as a worker beside it reads one, once tern has said it is a worker: {heard:?}"
    );
    let of_tern = |presence: &store::Presence| presence.elsewhere.as_deref() == Some("tern");
    let kept = store.presences().into_iter().filter(of_tern).count();
    assert_eq!(
        kept,
        stubs::MOST_FROM,
        "and keeps no more of a worker's than a worker keeps"
    );
    let left_out = "tern, a worker, told more than the 64 of its sessions a machine held to a \
                    worker's rules keeps: wren064 and each past them is left out, and kept if \
                    told again once one ends";
    let lines_said = crate::lines::said();
    assert!(
        lines_said.iter().any(|line| line.contains(left_out)),
        "which its log says, and of what: {lines_said:?}"
    );
}
