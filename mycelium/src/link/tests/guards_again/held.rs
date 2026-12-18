//! A machine held by its reach, at an end of a link another machine
//! dialled whose ask of its node read no answer: what it is sent and
//! told while it is held, and how the link leaves once an ask reads
//! an answer.

use super::*;

/// Skiff's end of a link tern dialled, behind a node that says
/// skiff's machine, which declares nothing, and gives the end no
/// answer of what it guards, with tern, which says that it always
/// reaches cove, given the child alone: seen to send tern nothing of
/// the parent, then to leave the link once an ask of its has read
/// that the node guards `guards` and tern has said itself again.
/// What it gives is an end made anew there, whose own first ask
/// reads that answer, and what tern says of itself.
///
/// An ask of the end's own may be on its way as the node comes to
/// answer, and a keep puts none beside it, so keeps are had until
/// an ask has read the answer (our council 000017).
async fn held_until_its_node_guards(
    dir: &std::path::Path,
    guards: &'static [&'static str],
) -> (FarLines, WriteHalf<DuplexStream>, Frame) {
    let socket = dir.join("node.sock");
    std::mem::forget(node_saying_skiff(&socket, None));
    let answers = Arc::new(AtomicBool::new(false));
    let read = |answers: &Arc<AtomicBool>| {
        let answering = Arc::clone(answers);
        move || {
            if answering.load(Ordering::SeqCst) {
                Guarded::of(guards)
            } else {
                Guarded::of_no_node()
            }
        }
    };
    let mut starting = dialled_starting(dir, socket.clone());
    asks_by(&mut starting, read(&answers));
    let home = top_and_child(dir, None);
    home.give("tern", CHILD).expect("given");
    let (mut lines, mut far, ended) = dialled_by_tern_until(home.clone(), starting.clone()).await;
    let mut tern = tern_undeclared();
    tern.declared = Some(reaches("cove"));
    let says_itself = Frame::Machine(Box::new(tern));

    heard_until(&mut lines, |frame| matches!(frame, Frame::Machine(_))).await;
    says(&mut far, std::slice::from_ref(&says_itself)).await;
    says(&mut far, &[want_readme(TOP), want_readme(CHILD)]).await;
    let sent = heard_until(&mut lines, |frame| carries_of(frame, CHILD)).await;
    assert!(
        !sent.iter().any(of_the_parent),
        "tern says a reach and skiff's node gave no answer of what it guards, so tern is \
         sent nothing of the parent: {sent:?}"
    );
    let waits_on = "tern says it always reaches a network and skiff's node has given no answer \
                    of the networks it guards";
    let said = crate::lines::said();
    assert!(
        said.iter().any(|line| line.contains(waits_on)),
        "and the end's log says whose answer is waited on: {said:?}"
    );
    answers.store(true, Ordering::SeqCst);
    let answered = async {
        while !starting.guarded.now().answered() {
            keeps_once(&starting);
            asks_no_more(&starting).await;
        }
    };
    assert!(
        tokio::time::timeout(PATIENCE, answered).await.is_ok(),
        "an ask of the end's reads its node's answer"
    );
    let said_itself = std::time::Instant::now();
    says(&mut far, std::slice::from_ref(&says_itself)).await;
    assert!(
        link_ended(&mut lines, ended).await,
        "the node answered, so the end leaves the link to begin again"
    );
    // Every link another machine dialled into skiff reads that one
    // answer, so each leaves a part of ten seconds after, read from
    // the other machine's name, and says so: tern's is two.
    let spread = "skiff's link to tern leaves in 2 s, a part of 10 s read from tern's name";
    let said = crate::lines::said();
    assert!(
        said.iter().any(|line| line.contains(spread)),
        "the end says how long it waits before it leaves: {said:?}"
    );
    assert!(
        said_itself.elapsed() >= Duration::from_secs(2),
        "and waits so long"
    );

    let mut starting = dialled_starting(dir, socket);
    asks_by(&mut starting, read(&answers));
    let (lines, far) = dialled_by_tern(home, starting).await;
    (lines, far, says_itself)
}

// A lead's rulings of 11 and 12 December 2026 and our council
// 000016: an end that has read no answer of what its node guards
// holds a machine that says a reach by that reach. It serves tern
// as it serves a machine yet to declare itself, sending the quest
// given to it and nothing of the parent, and its log says whose
// answer is waited on. Once an ask reads that the node guards
// nothing, what tern next says of itself is judged one of the
// person's own: the end leaves the link to begin again, and an end
// made anew sends the parent.
#[tokio::test]
async fn a_dialled_end_that_read_no_answer_holds_a_machine_by_its_reach_until_an_ask_reads_one() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut lines, mut far, says_itself) = held_until_its_node_guards(dir.path(), &[]).await;

    says(&mut far, &[says_itself]).await;
    says(&mut far, &[want_readme(CHILD), want_readme(TOP)]).await;
    let sent = heard_until(&mut lines, |frame| carries_of(frame, TOP)).await;
    assert!(
        sent.iter().any(|frame| carries_of(frame, TOP)),
        "an end made anew, whose first ask reads that answer, sends tern the parent: {sent:?}"
    );
}

// Our council 000017: a held machine that an answer then proved a
// worker stayed served as one that never declared itself for the
// link's life, its begun quests untaken. Skiff's node comes to
// answer that it guards cove, which tern reaches: the end leaves
// the link to begin again there too, and an end made anew serves
// tern as a worker, in the log's own words.
#[tokio::test]
async fn a_dialled_end_leaves_its_link_once_an_answer_makes_a_held_machine_a_worker() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut lines, mut far, says_itself) = held_until_its_node_guards(dir.path(), &["cove"]).await;

    says(&mut far, &[says_itself]).await;
    says(&mut far, &[want_readme(TOP), want_readme(CHILD)]).await;
    let sent = heard_until(&mut lines, |frame| carries_of(frame, CHILD)).await;
    assert!(
        !sent.iter().any(|frame| carries_of(frame, TOP)),
        "an end made anew sends tern, a worker now, nothing the parent holds: {sent:?}"
    );
    let said = crate::lines::said();
    assert!(
        said.iter()
            .any(|line| line.contains("tern declares itself a worker")),
        "and its log says it shares with tern as with a worker: {said:?}"
    );
}

// Our council 000016: what a worker's end refuses an end yet to
// declare itself said, of a machine it holds by its reach, that the
// machine had yet to say what it declares, which it had said.
// Skiff's node says skiff costs money, so its end is a worker's,
// and gives it no answer of what it guards; tern, which didn't make
// skiff, declares that it always reaches cove. What tern asks is
// refused by whose answer is waited on and who to ask where none
// comes, and its ask to follow talks waits, the log saying on what.
#[tokio::test]
async fn a_workers_end_that_read_no_answer_refuses_what_a_machine_held_by_its_reach_asks() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("node.sock");
    let costs = json!({"reach": [], "outlives": [], "costs_money": true, "taints": []});
    let _node = node_saying_skiff(&socket, Some(costs));
    let mut starting = dialled_starting(dir.path(), socket);
    asks_by(&mut starting, Guarded::of_no_node);
    let home = top_and_child(dir.path(), None);
    let (mut lines, mut far) = dialled_by_tern(home, starting).await;
    let mut tern = tern_undeclared();
    tern.declared = Some(reaches("cove"));
    let follow = Frame::Follow {
        talks: vec![steer::Talk {
            address: "WCJQSG".to_owned(),
            id: "t1".to_owned(),
            has: 0,
        }],
    };
    let steer = a_workers_frames(TOP, "none").remove(7);

    heard_until(&mut lines, |frame| matches!(frame, Frame::Machine(_))).await;
    says(&mut far, &[Frame::Machine(Box::new(tern)), follow, steer]).await;
    let answered = |frame: &Frame| matches!(frame, Frame::Started { ask: 2, .. });
    let heard = heard_until(&mut lines, answered).await;

    let refused = "skiff takes no steers from tern until tern says what it declares after skiff's \
                   node has said what it guards, which skiff's end asks of it at each keep of \
                   this link until an answer comes; where none comes, ask whoever started \
                   skiff's node";
    assert!(
        matches!(heard.last(), Some(Frame::Started { reply: Err(why), .. }) if why == refused),
        "the steer is refused by whose answer is waited on, and who to ask: {heard:?}"
    );
    let waits = "tern asked to follow talks here, which waits until skiff's end knows whether \
                 tern is a worker";
    let said = crate::lines::said();
    assert!(
        said.iter().any(|line| line.contains(waits)),
        "and its ask to follow talks waits, which the log says: {said:?}"
    );
}

/// Skiff's end of a link tern dialled, behind a node that says
/// skiff's machine, which declares nothing, and gives the end no
/// answer of what it guards, sharing `home`'s quests on `store`:
/// what tern reads of it and where tern writes to it, tern having
/// greeted it and said that it always reaches cove once the end
/// said its own machine, and what the end said until then.
async fn holding_tern(
    dir: &std::path::Path,
    store: Memory,
    home: Places,
) -> (FarLines, WriteHalf<DuplexStream>, Vec<Frame>) {
    let socket = dir.join("node.sock");
    std::mem::forget(node_saying_skiff(&socket, None));
    let mut starting = dialled_starting(dir, socket);
    asks_by(&mut starting, Guarded::of_no_node);
    let (near, far) = tokio::io::duplex(1 << 16);
    let (reading, writing) = tokio::io::split(near);
    tokio::spawn(async move {
        let end = connection(reading, writing);
        run(store, &realm("skiff"), end, Some(home), Some(starting)).await
    });
    let (far_reading, mut far) = tokio::io::split(far);
    let mut lines = BufReader::new(far_reading).lines();
    let mut tern = tern_undeclared();
    tern.declared = Some(reaches("cove"));
    says(&mut far, &opening("tern")).await;
    let heard = heard_until(&mut lines, |frame| matches!(frame, Frame::Machine(_))).await;
    says(&mut far, &[Frame::Machine(Box::new(tern))]).await;
    (lines, far, heard)
}

// A hand fault lived on 12 December 2026: a lasting end that
// served a machine held by its reach as it serves one of the
// person's own, where the ruling has it served as a worker that
// never said it is one, failed no case, since the quests above
// are withheld from it either way. Skiff shares the child and a
// quest beside it in their own right and gave tern the second
// alone. Tern, held, asks for both, the child first: it is sent
// the one it was given and nothing of the child.
#[tokio::test]
async fn a_machine_held_by_its_reach_is_sent_only_the_quests_given_to_it() {
    const BESIDE: &str = "QEST-20261212-BESIDE";
    let dir = tempfile::tempdir().expect("a temporary folder");
    let home = top_and_child(dir.path(), None);
    std::fs::create_dir_all(home.quests.join(BESIDE)).expect("the quest made");
    std::fs::write(
        home.quests.join(BESIDE).join("README.md"),
        "---\nparent: null\n---\n# Beside\n",
    )
    .expect("its README written");
    home.offer(BESIDE, &[]).expect("shared");
    home.give("tern", BESIDE).expect("given");
    let (mut lines, mut far, _) = holding_tern(dir.path(), Memory::default(), home).await;

    says(&mut far, &[want_readme(CHILD), want_readme(BESIDE)]).await;
    let sent = heard_until(&mut lines, |frame| carries_of(frame, BESIDE)).await;
    assert!(
        !sent.iter().any(|frame| carries_of(frame, CHILD)),
        "tern is held by its reach, so it is sent nothing of a quest it wasn't given: {sent:?}"
    );
}

// A second lived beside it: nothing failed whether or not the log
// says that a held machine is told each session on a quest kept
// home as an agents' machine is. It is no worker by its way in and may be
// the person's own, held only by a node's silence, so the log says it, with
// what each machine is taken for. Skiff keeps a quest home, and a session
// on it stands as tern, held, is kept among the machines, and another on it
// starts after: no word of the quest's title crosses, from the link's first
// word on.
#[tokio::test]
async fn a_machine_held_by_its_reach_is_told_no_title_of_a_quest_kept_home_which_the_log_says() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    store.start_here("kept", row_on("kept", KEPT_HOME, "A Title Kept Home"), true);
    let home = places_keeping_home(dir.path());
    let (mut lines, _far, mut heard) = holding_tern(dir.path(), store.clone(), home).await;

    until(&store, |store| {
        store.machines().iter().any(|one| one.name == "tern")
    })
    .await;
    store.start_here("zed", row_on("zed", KEPT_HOME, "A Title Kept Home"), true);
    heard.extend(heard_until(&mut lines, |frame| presence_of(frame, "zed")).await);
    let crossed = crossed(&heard);
    assert!(
        !crossed.contains("Title Kept Home"),
        "a machine held by its reach was told the name of a hypha kept home: {crossed}"
    );
    let told = crate::lines::said().join("\n");
    let as_a_machine = "tern, no worker by its way in, is told each session on a hypha kept home \
                     as a room is";
    let taken_for = "this one is no worker, and it is held by a reach";
    assert!(
        told.contains(as_a_machine) && told.contains(taken_for),
        "the log says tern is told as a room is, and what each machine is taken for: {told}"
    );
}

// No case sent a held end an ask before the other end said its
// machine, which a worker's end weighs as a worker's and a held
// end, given no worker's standing, had to be made to refuse. Skiff
// says a reach and its node gives no answer of what it guards;
// tern, yet to say its machine, sends a steer and asks for a
// quest. Each is refused until tern says what it declares.
#[tokio::test]
async fn an_end_held_by_its_reach_refuses_what_an_end_yet_to_say_its_machine_asks() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let answers = Arc::new(AtomicBool::new(false));
    let reach = json!({"reach": ["cove"], "outlives": [], "costs_money": false, "taints": []});
    let (mut lines, mut far, _starting) =
        skiff_unanswered(dir.path(), Memory::default(), reach, &answers).await;

    heard_until(&mut lines, |frame| matches!(frame, Frame::Machine(_))).await;
    says(&mut far, &[a_steer(), quest_asked(3, TOP)]).await;
    let asked = |frame: &Frame| matches!(frame, Frame::Started { ask: 3, .. });
    let heard = heard_until(&mut lines, asked).await;

    let refused = |ask: u64| {
        heard.iter().find_map(|frame| match frame {
            Frame::Started {
                ask: of,
                reply: Err(why),
            } if *of == ask => Some(why.as_str()),
            _ => None,
        })
    };
    assert_eq!(
        refused(2),
        Some("skiff takes no steers from tern until it says what it declares"),
        "the steer: {heard:?}"
    );
    assert_eq!(
        refused(3),
        Some("skiff answers no hypha for tern until it says what it declares"),
        "the quest asked: {heard:?}"
    );
}

/// What skiff's end, behind a node that says its machine declares
/// what `skiff` holds and gives no answer of what it guards,
/// answers tern, which a pinned key proved and which says its
/// machine as `tern` does: a start as 1, all else a worker asks as
/// 2 to 7, and as 8 a build of mycelium its node proved and passes
/// on, which a worker beside that a key proved is let.
async fn a_proven_end_asks_all(skiff: Value, tern: Frame) -> BTreeMap<u64, Reply> {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let answers = Arc::new(AtomicBool::new(false));
    let proven = Proven {
        by: member("skiff"),
        far: "tern".to_owned(),
    };
    let (mut lines, mut far, _starting) =
        skiff_unanswered_judging(proven, dir.path(), Memory::default(), skiff, &answers).await;
    heard_until(&mut lines, |frame| matches!(frame, Frame::Machine(_))).await;

    let start: Start =
        serde_json::from_value(json!({"work": {}, "command": ["pi"], "carries": true}))
            .expect("a start");
    let mut asks = vec![
        tern,
        Frame::Start {
            ask: 1,
            start: Box::new(start),
            within: None,
        },
    ];
    asks.extend(all_else_a_worker_asks());
    asks.push(Frame::Take {
        ask: 8,
        from: "tern".to_owned(),
        kind: crate::take::Kind::Mycelium,
        path: a_build().into(),
        passed: true,
        onward: crate::take::Onward::No,
    });
    says(&mut far, &asks).await;
    let mut answered = BTreeMap::new();
    answered_each(&mut lines, &mut answered, 8).await;
    answered
}

// What only a worker beside is let, a pinned key having proved it,
// is a worker's standing, which a reach gives no machine. So a key
// that proved tern opens nothing to it where a reach holds either
// end: a worker's end refuses a held tern each thing it asks, the
// build of mycelium a proven worker beside is let among them, in
// the words it says an end not known to be lasting, and an end
// whose own machine is held refuses a worker each as any worker is
// refused, where it was told what proof it lacked.
#[tokio::test]
async fn a_key_that_proved_a_machine_opens_nothing_to_it_where_a_reach_holds_either_end() {
    let worker = json!({"reach": [], "outlives": [], "costs_money": true, "taints": []});
    let reach = json!({"reach": ["cove"], "outlives": [], "costs_money": false, "taints": []});
    let does = [
        "starts nothing for",
        "takes no steers from",
        "updates nothing for",
        "runs nothing for",
        "carries nothing for",
        "ends nothing for",
        "takes no build for",
        "takes no build for",
    ];
    let each = |said: &dyn Fn(&str) -> String| -> BTreeMap<u64, Reply> {
        (1..)
            .zip(does)
            .map(|(ask, does)| (ask, Err(said(does))))
            .collect()
    };

    let of_held = a_proven_end_asks_all(worker, tern_reaching_cove()).await;
    let waits = |does: &str| {
        format!(
            "skiff {does} tern until tern says what it declares after skiff's node has said \
             what it guards, which skiff's end asks of it at each keep of this link until an \
             answer comes; where none comes, ask whoever started skiff's node"
        )
    };
    assert_eq!(
        of_held,
        each(&waits),
        "a worker's end, of a machine held by its reach that a key proved"
    );

    let by_held = a_proven_end_asks_all(reach, tern_declaring(Some(declares(true)))).await;
    assert_eq!(
        by_held,
        each(&|does| format!("skiff {does} a worker")),
        "an end held by its reach, of a worker a key proved"
    );
}
