//! What a session asks its person, over a running link, at both of
//! its ends: the end that says it, inside the pace of its session's
//! last send, the end of a home node that keeps a worker's, and
//! the end told a stub that says it, or says what joins its
//! session. And what a session says it is for, its mission, as each
//! kind of end is told it: it is read where presences are, as what
//! the session asks is.

use super::makers::mission;
use super::*;

/// The presence of far, a session of skiff's in a hypha no session
/// of another machine's works in, which says [`mission`].
fn far() -> Value {
    json!({
        "session": "far", "groups": ["#quest/z"], "doing": "other work",
        "worksOn": "z", "mission": mission(),
    })
}

/// What `heard` last says of `session`'s presence.
fn last_of(heard: &[Frame], session: &str) -> Option<Value> {
    heard.iter().rev().find_map(|frame| match frame {
        Frame::Presence {
            session: said,
            body,
            ..
        } if said == session => Some(body.clone()),
        _ => None,
    })
}

// A count of the cells that state what they are for reads presences
// on whichever machine runs it, and the machine a person works at is
// no worker: it is told each session whole, its mission in it. What
// a worker is told of a mission may change and this may not, since
// that machine's node writes each presence it hears and is held to
// how much it writes.
#[tokio::test(start_paused = true)]
async fn an_end_that_is_no_worker_hears_a_session_whole_with_its_mission_as_it_was_said() {
    let skiff = Memory::default();
    skiff.start_here("far", far(), true);
    let (_skiff_end, far_reading, mut far_writing) =
        skiff_over(skiff.clone(), |connection| connection, None);
    says(&mut far_writing, &opening("kestrel")).await;
    let mut lines = BufReader::new(far_reading).lines();

    let heard = heard_until(&mut lines, |frame| presence_of(frame, "far")).await;

    assert_eq!(
        last_of(&heard, "far"),
        Some(far()),
        "an end that is no worker hears it whole"
    );
}

// A worker is told most sessions as stubs, so a stub that says no
// mission has a count of the cells that state what they are for,
// read there, miss most of them.
#[tokio::test(start_paused = true)]
async fn a_worker_hears_a_sessions_mission_in_the_stub_it_is_told_of_it() {
    // Tern's lane is in the hypha under the hub's and in none of
    // far's: the hub's whole body is said once the lane is heard,
    // behind far's stub.
    let skiff = Memory::default();
    skiff.start_here(
        "hub",
        json!({"session": "hub", "groups": ["#quest/a"], "doing": "starting lanes"}),
        true,
    );
    skiff.start_here("far", far(), true);
    let as_a_worker = |connection: Connection| Connection {
        worker: true,
        ..connection
    };
    let (_skiff_end, far_reading, mut far_writing) = skiff_over(skiff.clone(), as_a_worker, None);
    says(&mut far_writing, &opening("tern")).await;
    let lane = json!({"session": "lane", "groups": ["#quest/a/b"]});
    says(&mut far_writing, &[Frame::presence("lane", lane)]).await;
    let mut lines = BufReader::new(far_reading).lines();

    let heard = heard_until(&mut lines, |frame| {
        matches!(frame, Frame::Presence { session, body, .. }
            if session == "hub" && body.get("doing").is_some())
    })
    .await;

    assert_eq!(
        last_of(&heard, "far"),
        Some(json!({
            "session": "far", "groups": ["#quest/z"], "worksOn": "z", "mission": mission(),
        })),
        "a worker hears it as a stub that says its mission"
    );
}

#[tokio::test(start_paused = true)]
async fn what_a_session_asks_its_person_crosses_inside_its_pace() {
    // Proves what a session asks its person goes over a running link
    // at once, inside the pace of its last send and behind a step
    // that pace still holds back: the person waits on it, so a step
    // held back must not hold it back too.
    let skiff = Memory::default();
    let saying = |step: &str, wants: Option<&str>| {
        let mut body = json!({"session": "tide01", "step": step});
        if let Some(said) = wants {
            body["wants"] = json!({"kind": "approval", "said": said});
        }
        body
    };
    skiff.start_here("tide01", saying("reads", None), true);
    let (_skiff_end, _far_writing, mut lines) = heard_first_presence_of(&skiff, "tide01").await;
    let sent_at = tokio::time::Instant::now();
    tokio::time::advance(Duration::from_secs(3)).await;
    skiff.start_here("tide01", saying("writes", None), true);
    tokio::time::advance(Duration::from_secs(1)).await;
    skiff.start_here(
        "tide01",
        saying("writes", Some("Run the tide table?")),
        true,
    );
    let asks = |frame: &Frame| {
        matches!(frame, Frame::Presence { session, body, .. }
            if session == "tide01" && body["wants"]["said"] == "Run the tide table?")
    };
    let heard = heard_until(&mut lines, asks).await;
    let crossed = sent_at.elapsed();

    assert!(
        crossed < paced::PACE,
        "what it asks its person crossed {crossed:?} after its last send: {heard:?}"
    );
    assert!(
        matches!(heard.last(), Some(Frame::Presence { body, .. }) if body["step"] == "writes"),
        "the step held back went with what it asks: {heard:?}"
    );
}

#[tokio::test(start_paused = true)]
async fn what_a_workers_session_asks_its_person_is_kept_as_it_is_heard() {
    // Proves a home node keeps what a worker's session asks its
    // person as it is heard, before any look, though a session of
    // its own moved its presence on either side of the word: nothing
    // lays it among the unkept to be judged at a later look.
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let (_tern_end, _reading, mut writing) = home_over(skiff.clone(), true, dir.path());
    says(&mut writing, &opening("tern")).await;
    says(&mut writing, &[lane()]).await;
    until(&skiff, |store| standing(store, "lane01")).await;
    let stepping = |step: &str| json!({"session": "tide01", "step": step});
    skiff.start_here("tide01", stepping("reads"), true);
    let said_at = tokio::time::Instant::now();
    let wants = json!({"kind": "approval", "said": "Run the tide table?"});
    says(&mut writing, &[with(lane(), "wants", wants.clone())]).await;
    skiff.start_here("tide01", stepping("writes"), true);
    let asks = |store: &Memory| {
        (store.presences().iter()).any(|one| one.session == "lane01" && one.body["wants"] == wants)
    };
    until(&skiff, asks).await;
    let kept_after = said_at.elapsed();

    assert!(
        kept_after < LOOK_EVERY,
        "what a worker's session asks its person was kept {kept_after:?} after it was said"
    );
}

#[tokio::test]
async fn a_stub_told_with_what_its_session_asks_and_its_looks_is_kept_with_both() {
    // Proves an end keeps what a stub says its session asks of the
    // person, and the looks it laid for them, as it was told them:
    // it takes neither off, so a build that reads neither of a stub
    // still holds both for whatever reads its store.
    let skiff = Memory::default();
    let (_skiff_end, _far_reading, mut far_writing) =
        skiff_over(skiff.clone(), |connection| connection, None);
    let wants = json!({
        "kind": "question", "since": "2026-01-02T03:04:05Z",
        "said": "The near shore or the far?",
    });
    let looks = json!([{"id": "look-1", "title": "The tide table"}]);
    let stub = json!({
        "session": "tern01", "addresses": [], "groups": [], "relayedFrom": "tern",
        "wants": wants.clone(), "looks": looks.clone(),
    });

    says(&mut far_writing, &opening("kestrel")).await;
    says(&mut far_writing, &[Frame::presence("tern01", stub)]).await;
    until(&skiff, |store| standing(store, "tern01")).await;

    let kept = (skiff.presences().into_iter())
        .find(|one| one.session == "tern01")
        .map(|one| one.body)
        .expect("the stub is kept");
    assert_eq!(kept["relayedFrom"], "tern", "it is kept as a stub: {kept}");
    assert_eq!(
        kept["wants"], wants,
        "what its session asks is kept as it was told: {kept}"
    );
    assert_eq!(
        kept["looks"], looks,
        "the looks its session laid are kept as they were told: {kept}"
    );
}

#[tokio::test]
async fn a_stub_told_with_what_joins_its_session_is_kept_with_it() {
    // Proves an end keeps what a stub says joins its session, the
    // id its holder keeps it by, as it was told it: it takes the
    // word off no stub and lays no hold of its own by it, so a
    // build that reads no such word still holds it whole.
    let joins = json!({"held": "5e55ab01"});
    let stub = json!({
        "session": "gull01", "addresses": [], "groups": [],
        "relayedFrom": "gull", "joins": joins.clone(),
    });
    let skiff = Memory::default();
    let (_skiff_end, _far_reading, mut far_writing) =
        skiff_over(skiff.clone(), |connection| connection, None);

    says(&mut far_writing, &opening("kestrel")).await;
    says(&mut far_writing, &[Frame::presence("gull01", stub)]).await;
    until(&skiff, |store| standing(store, "gull01")).await;

    let mut kept = skiff.presences();
    kept.retain(|one| one.session == "gull01");
    let kept = kept.pop().expect("the stub is kept").body;
    assert_eq!(
        kept["joins"], joins,
        "what joins its session is kept as it was told: {kept}"
    );
    assert!(
        kept.get("heldAs").is_none(),
        "the end that heard the stub laid a hold of its own on it: {kept}"
    );
}
