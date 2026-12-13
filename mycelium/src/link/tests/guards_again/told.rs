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

/// The steer [`a_steer`] is, numbered `ask`.
fn a_steer_numbered(ask: u64) -> Frame {
    match a_steer() {
        Frame::Steer {
            address,
            steer,
            checked,
            ..
        } => Frame::Steer {
            ask,
            address,
            steer,
            checked,
        },
        other => other,
    }
}

/// Skiff's end as [`skiff_unanswered`] starts it, behind a node that
/// answers, once `answers` is set, that it guards cove: so a
/// machine that reaches cove is a worker by it. Tern greets it as
/// an end that keeps a worker's few and no more, so a worker's end
/// tells it no session as who it is alone.
async fn skiff_guarding_cove_once(
    dir: &std::path::Path,
    store: Memory,
    answers: &Arc<AtomicBool>,
) -> (FarLines, WriteHalf<DuplexStream>, Starting) {
    let mut starting = skiff_starting(dir, costs(), &Arc::new(AtomicBool::new(false)));
    let answers = Arc::clone(answers);
    asks_by(&mut starting, move || {
        if answers.load(Ordering::SeqCst) {
            Guarded::of(&["cove"])
        } else {
            Guarded::of_no_node()
        }
    });
    let [hello, have] = opening("tern");
    let hello = match hello {
        Frame::Hello(hello) => Frame::Hello(Hello {
            many: false,
            ..hello
        }),
        other => other,
    };
    let opens = (starting, &[hello, have][..]);
    let (lines, far, starting, _ended) =
        skiff_dialled_until(realm("skiff"), dir, store, opens).await;
    (lines, far, starting)
}

/// Each session `heard` says ended.
fn ended_in(heard: &[Frame]) -> Vec<&str> {
    let ended = heard.iter().filter_map(|frame| match frame {
        Frame::Ended { session } => Some(session.as_str()),
        _ => None,
    });
    ended.collect()
}

// A machine may say its machine before its node has said what it
// declares, and is told every session whole meanwhile, as one that
// may be the person's own. Where it then says a reach and is held,
// a worker's few would end at it each session past them that it
// was just told, and with each what it kept and leased of it, for
// a hold that a minute may lift. So each it was told keeps its
// place through the hold: none is said ended as the hold begins,
// nor as it lifts on a node that guards nothing; and where the
// answer makes it a worker, the one past a worker's few ends there
// then, in that pass.
#[tokio::test]
async fn a_machine_told_each_session_and_then_held_by_its_reach_is_said_none_ended_for_the_hold() {
    for worker in [false, true] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (store, answers) = (Memory::default(), Arc::new(AtomicBool::new(false)));
        let last = one_more_than_few(&store);
        let (mut lines, mut far, starting) =
            skiff_guarding_cove_once(dir.path(), store.clone(), &answers).await;

        says(&mut far, &[tern_declaring(None)]).await;
        let mut heard = heard_until(&mut lines, |frame| presence_of(frame, &last)).await;
        says(&mut far, &[tern_reaching_cove(), a_steer()]).await;
        heard.extend(heard_until(&mut lines, answers_the_steer).await);
        assert_eq!(
            ended_in(&heard),
            [""; 0],
            "tern was told each session and then held by its reach, and is said none ended"
        );

        if worker {
            answers.store(true, Ordering::SeqCst);
            keeps_until_answered(&starting).await;
        }
        says(&mut far, &[tern_reaching_cove(), a_steer_numbered(3)]).await;
        let answers_the_second = |frame: &Frame| matches!(frame, Frame::Started { ask: 3, .. });
        heard.extend(heard_until(&mut lines, answers_the_second).await);
        let past_few: &[&str] = if worker { &[&last] } else { &[] };
        assert_eq!(
            ended_in(&heard),
            past_few,
            "said again under a node that makes it a worker ({worker}), it is said ended \
             the one session past a worker's few, and under one still silent, none"
        );
    }
}

// The other end of the same link, and a whole end run with its own
// machine held: skiff says a reach and its node gives no answer of
// what it guards, and tern, which costs money and didn't make
// skiff, is a worker. A hold is a node slow to answer, no fault of
// its machine, and nothing asks the other end again for what a held
// end left out or let go. So skiff tells tern every session it has,
// each whole, and keeps every one tern tells with what it holds, as
// an end yet to learn what its machine declares does; and once an
// ask reads that its node guards nothing and it says its machine
// again, one of the person's own, it has said none ended, left none
// out and let none go.
#[tokio::test]
async fn an_end_held_by_its_reach_tells_a_worker_each_session_and_keeps_each_it_is_told() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (store, answers) = (Memory::default(), Arc::new(AtomicBool::new(false)));
    let last = one_more_than_few(&store);
    let reach = json!({"reach": ["cove"], "outlives": [], "costs_money": false, "taints": []});
    let (mut lines, mut far, starting, health) =
        skiff_unanswered_watched(dir.path(), store.clone(), reach, &answers).await;

    let mut heard = heard_until(&mut lines, |frame| presence_of(frame, &last)).await;
    says(&mut far, &[a_steer()]).await;
    heard.extend(heard_until(&mut lines, answers_the_steer).await);
    let held = "skiff takes no steers from tern until it says what it declares";
    let refused =
        |frame: &Frame| matches!(frame, Frame::Started { ask: 2, reply: Err(why) } if why == held);
    assert!(
        heard.iter().any(refused),
        "skiff says a reach and its node gave no answer, so it is held by it: {heard:?}"
    );
    let mut said = vec![tern_declaring(Some(declares(true)))];
    said.extend((0..=stubs::MOST_FROM).map(|n| {
        let wren = format!("wren{n:03}");
        Frame::Presence {
            body: json!({"session": wren, "addresses": [], "groups": []}),
            session: wren,
            leases: (n == stubs::MOST_FROM).then(|| vec![json!({"name": "tests"})]),
            held: None,
            started_by: None,
            held_before: Vec::new(),
            returning: None,
        }
    }));
    said.push(a_steer_numbered(3));
    says(&mut far, &said).await;
    let answers_the_second = |frame: &Frame| matches!(frame, Frame::Started { ask: 3, .. });
    heard.extend(heard_until(&mut lines, answers_the_second).await);

    let told_each = |heard: &[Frame]| {
        (0..=stubs::MOST_FROM).all(|n| {
            let tide = format!("tide{n:03}");
            heard.iter().any(|frame| presence_of(frame, &tide))
        })
    };
    assert!(
        told_each(&heard),
        "an end held by its reach tells a worker each session it has, past a worker's few: \
         {heard:?}"
    );
    assert_eq!(
        last_said_of(&heard, "tide000")["fence"],
        "none",
        "each whole, as an end yet to learn what its machine declares tells one"
    );
    let of_tern = |presence: &store::Presence| presence.elsewhere.as_deref() == Some("tern");
    let kept = |store: &Memory| store.presences().into_iter().filter(of_tern).count();
    let holds = |store: &Memory| {
        let wren = json!(format!("wren{:03}", stubs::MOST_FROM));
        (store.holdings().iter()).any(|one| one["session"] == wren && one["machine"] == "tern")
    };
    assert_eq!(
        (kept(&store), holds(&store)),
        (stubs::MOST_FROM + 1, true),
        "and keeps each a worker tells it, past a worker's few, with what it holds"
    );

    let began = "tern declares itself a worker";
    assert_eq!(
        crate::lines::said_holding(began),
        Vec::<String>::new(),
        "a held end shares no quest with a worker yet"
    );
    answers.store(true, Ordering::SeqCst);
    keeps_until_answered(&starting).await;
    let watch = own_health::Health {
        health: "watch".to_owned(),
        parts: BTreeMap::new(),
    };
    health.send_replace(Some(watch));
    let says_its_machine = |frame: &Frame| matches!(frame, Frame::Machine(_));
    heard.extend(heard_until(&mut lines, says_its_machine).await);
    assert_eq!(
        crate::lines::said_holding(began).len(),
        1,
        "skiff's node guards nothing, so the end that says its machine again is one of the \
         person's own, and shares with tern as with a worker"
    );
    let ended: Vec<&Frame> = (heard.iter())
        .filter(|frame| matches!(frame, Frame::Ended { .. }))
        .collect();
    assert!(
        ended.is_empty(),
        "the hold has lifted, and no session was said ended through it: {ended:?}"
    );
    assert_eq!(
        (kept(&store), holds(&store)),
        (stubs::MOST_FROM + 1, true),
        "nor any of the worker's let go, nor what it holds"
    );
    let lines_said = crate::lines::said();
    let left_out = |line: &&String| line.contains("isn't told of") || line.contains("told more");
    assert_eq!(
        lines_said.iter().filter(left_out).count(),
        0,
        "and the log says none left out either way: {lines_said:?}"
    );
}
