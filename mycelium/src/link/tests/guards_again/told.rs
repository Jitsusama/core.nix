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

// A session a worker's end leaves a held machine untold of is told
// once an answer lifts the hold, so a line it said meanwhile is
// remembered as a living sayer's is, and goes again behind its
// presence: tern, held, may have let it go for want of one. The
// last of skiff's 65 by its id says a line while tern is held,
// to an address no presence skiff holds answers to: a machine
// held by its reach is sent such a line, as any end not a
// worker's is. A session started after tern is told ends the
// reading, since nothing else says the line has had its time.
#[tokio::test]
async fn a_line_of_a_session_left_untold_for_a_hold_goes_again_once_the_hold_lifts() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (store, answers) = (Memory::default(), Arc::new(AtomicBool::new(false)));
    let last = one_more_than_few(&store);
    let named = json!({"session": last, "addresses": ["TIDE64"], "groups": []});
    store.start_here(&last, named, true);
    let (mut lines, mut far, starting) =
        skiff_unanswered(dir.path(), store.clone(), costs(), &answers).await;
    let mut heard = heard_until(&mut lines, |frame| presence_of(frame, "tide063")).await;
    says(&mut far, &[tern_reaching_cove(), a_steer()]).await;
    heard.extend(heard_until(&mut lines, answers_the_steer).await);
    let (own, said) = line_to(0, "TIDE64", "@TERN07");
    store.send_here(&own, said);
    heard.extend(heard_until(&mut lines, |frame| message_of(frame, &own)).await);
    assert!(
        !heard.iter().any(|frame| presence_of(frame, &last)),
        "tern, held by its reach, was told of the last of skiff's 65 sessions: {heard:?}"
    );

    answers.store(true, Ordering::SeqCst);
    keeps_until_answered(&starting).await;
    says(&mut far, &[tern_reaching_cove()]).await;
    let mut told = heard_until(&mut lines, |frame| presence_of(frame, &last)).await;
    let after = json!({"session": "tide900", "addresses": [], "groups": []});
    store.start_here("tide900", after, true);
    told.extend(heard_until(&mut lines, |frame| presence_of(frame, "tide900")).await);
    let came = told.iter().position(|frame| presence_of(frame, &last));
    let went: Vec<usize> = (told.iter().enumerate())
        .filter(|(_, frame)| message_of(frame, &own))
        .map(|(nth, _)| nth)
        .collect();
    assert!(
        went.len() == 1 && came.is_some_and(|came| came < went[0]),
        "the line a session said while tern was held and left untold of it went as frames \
         {went:?} once the hold lifted, and the session's presence as frame {came:?}, where \
         the line is owed once more, behind that presence: {told:?}"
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
/// answers, once `answers` is set, that it guards `guards`: so a
/// machine that reaches cove is a worker by it where cove is among
/// them, and one of the person's own where none is. Tern greets it
/// as an end that keeps `many` of a worker's sessions or a worker's
/// few and no more, which a worker's end tells no session as who it
/// is alone.
async fn skiff_guarding_once(
    dir: &std::path::Path,
    store: Memory,
    answers: &Arc<AtomicBool>,
    (guards, many): (&'static [&'static str], bool),
) -> (FarLines, WriteHalf<DuplexStream>, Starting) {
    let mut starting = skiff_starting(dir, costs(), &Arc::new(AtomicBool::new(false)));
    let answers = Arc::clone(answers);
    asks_by(&mut starting, move || {
        if answers.load(Ordering::SeqCst) {
            Guarded::of(guards)
        } else {
            Guarded::of_no_node()
        }
    });
    let [hello, have] = opening("tern");
    let hello = match hello {
        Frame::Hello(hello) => Frame::Hello(Hello { many, ..hello }),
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
// nor while skiff's node stays silent, nor as an answer that it
// guards nothing makes tern one of the person's own. Where the
// answer makes tern a worker, the one past a worker's few ends
// there then, in that pass, but at an end that keeps many of a
// worker's sessions, which is told it as who it is alone.
#[tokio::test]
async fn a_machine_told_each_session_and_then_held_by_its_reach_is_said_none_ended_for_the_hold() {
    let turns: [(Option<&'static [&'static str]>, bool, bool); 4] = [
        (None, false, false),
        (Some(&[]), false, false),
        (Some(&["cove"]), false, true),
        (Some(&["cove"]), true, false),
    ];
    for (answer, many, ends) in turns {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (store, answers) = (Memory::default(), Arc::new(AtomicBool::new(false)));
        let last = one_more_than_few(&store);
        let guards = (answer.unwrap_or(&[]), many);
        let (mut lines, mut far, starting) =
            skiff_guarding_once(dir.path(), store.clone(), &answers, guards).await;

        says(&mut far, &[tern_declaring(None)]).await;
        let mut heard = heard_until(&mut lines, |frame| presence_of(frame, &last)).await;
        says(&mut far, &[tern_reaching_cove(), a_steer()]).await;
        heard.extend(heard_until(&mut lines, answers_the_steer).await);
        assert_eq!(
            ended_in(&heard),
            [""; 0],
            "tern was told each session and then held by its reach, and is said none ended"
        );

        if answer.is_some() {
            answers.store(true, Ordering::SeqCst);
            keeps_until_answered(&starting).await;
        }
        says(&mut far, &[tern_reaching_cove(), a_steer_numbered(3)]).await;
        let answers_the_second = |frame: &Frame| matches!(frame, Frame::Started { ask: 3, .. });
        heard.extend(heard_until(&mut lines, answers_the_second).await);
        let past_few: &[&str] = if ends { &[&last] } else { &[] };
        assert_eq!(
            ended_in(&heard),
            past_few,
            "said again once skiff's node answers that it guards {answer:?}, tern keeping \
             many: {many}, it is said ended the one session past a worker's few only where \
             that makes it a worker that keeps no more"
        );
    }
}

// A hold keeps no line from a machine: it may be one of the
// person's own, and a line kept from it would have to outlast its
// hour, its link and this end to cost it nothing once the hold
// lifts. So tern, held by its reach, is sent a line for a group no
// session of its hears, which a worker is not, as it was before a
// reach held any machine; and one skiff held from it while it had
// yet to say its machine, as from any end that may be a worker,
// goes as tern says its reach.
#[tokio::test]
async fn a_machine_held_by_its_reach_is_sent_each_line_as_it_was_before_its_hold() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (store, answers) = (Memory::default(), Arc::new(AtomicBool::new(false)));
    let tide = json!({"session": "tide01", "addresses": ["TIDE01"], "groups": ["#crew"]});
    store.start_here("tide01", tide, true);
    let (mut lines, mut far, _starting) =
        skiff_unanswered(dir.path(), store.clone(), costs(), &answers).await;

    heard_until(&mut lines, |frame| presence_of(frame, "tide01")).await;
    let (before, first) = (recent(0, "TIDE01", 1), recent(0, "TIDE01", 2));
    said(&store, &before, "#crew");
    said(&store, &first, "#nobody");
    let unheard = heard_until(&mut lines, |frame| message_of(frame, &first)).await;
    assert!(
        !went(&unheard, &[&before]),
        "an end yet to say its machine may be a worker, so the line is held from it: \
         {unheard:?}"
    );
    says(&mut far, &[tern_reaching_cove(), a_steer()]).await;
    let turned = heard_until(&mut lines, answers_the_steer).await;
    assert!(
        went(&turned, &[&before]),
        "tern says a reach and is held by it, and is sent the line held from it as it \
         was before a reach held any machine: {turned:?}"
    );
    let (after, second) = (recent(0, "TIDE01", 3), recent(0, "TIDE01", 4));
    said(&store, &after, "#crew");
    said(&store, &second, "#nobody");
    let held = heard_until(&mut lines, |frame| message_of(frame, &second)).await;
    assert!(
        went(&held, &[&after]),
        "and a line said while the hold stands goes to it too: {held:?}"
    );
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
