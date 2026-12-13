//! A build passed to one room at a time: whose turn it is, what ends
//! the passing, and what a look that can't read does.

use super::*;

/// Why a look in a test names no room: for good, which ends the
/// passing, or for now, as where what it goes by couldn't be read.
enum NoRoom {
    ForGood(String),
    ForNow(String),
}

/// Whether skiff, a room nothing made, passes `take` on to none for
/// good, as it knows `others` and has `reached` each of them: `None`
/// where it passes it to some, or to none only for now.
fn passes_to_none_for_good(take: &Take, others: &[Machine]) -> Option<String> {
    let reached: Vec<String> = others.iter().map(|machine| machine.name.clone()).collect();
    let here = Here {
        guarded: &crate::guarded::Guards::of(&[]),
        name: "skiff",
        declared: Ok(Some(&a_workers())),
        maker: Ok(None),
        built_for: (facts::SYSTEM, std::env::consts::ARCH),
    };
    match passed::whom(take, &here, others, &reached) {
        Err(Unpassed::Never(why)) => Some(why),
        _ => None,
    }
}

/// Whether a look by a skiff that can't read what it declares, and
/// one by a skiff that can't read which machine made it, each name no
/// room only for now, so that the next look reads again.
fn looks_that_cant_read_look_again(take: &Take) -> (bool, bool) {
    let unread = Unread(UNREAD.to_owned());
    let undeclared = Here {
        guarded: &crate::guarded::Guards::of(&[]),
        name: "skiff",
        declared: Err(&unread),
        maker: Ok(None),
        built_for: (facts::SYSTEM, std::env::consts::ARCH),
    };
    let unmade = Here {
        declared: Ok(Some(&a_workers())),
        maker: Err("its record is a folder".to_owned()),
        ..undeclared
    };
    let for_now =
        |here: &Here<'_>| matches!(passed::whom(take, here, &[], &[]), Err(Unpassed::Unread(_)));
    (for_now(&undeclared), for_now(&unmade))
}

/// Passes `take` on as a node does once it is told of its proof, to
/// the rooms `whom` answers at each look, each ask named to `asked`
/// and answered by the next of `answers` the test sends: how the room
/// answered, or why the ask never left the node. An ask no answer is
/// sent for is never answered.
async fn passes_in_turn(
    take: Take,
    moved: watch::Receiver<u64>,
    mut whom: impl FnMut() -> Result<Vec<String>, NoRoom>,
    asked: mpsc::UnboundedSender<String>,
    answers: mpsc::UnboundedReceiver<Result<Reply, String>>,
) {
    let answers = Arc::new(tokio::sync::Mutex::new(answers));
    let ask = move |machine: String| {
        let (asked, answers) = (asked.clone(), Arc::clone(&answers));
        async move {
            let _ = asked.send(machine);
            let answer = answers.lock().await.recv().await;
            match answer {
                Some(answer) => answer.map_err(Unasked),
                None => std::future::pending().await,
            }
        }
    };
    let whom = move || {
        whom().map_err(|none| match none {
            NoRoom::ForGood(why) => Unpassed::Never(why),
            NoRoom::ForNow(why) => Unpassed::Unread(why),
        })
    };
    passed::on(&take, moved, whom, ask).await;
}

/// Has the room whose ask is out answer through `answer` that its
/// take ended as `ended`.
fn answers_as(answer: &mpsc::UnboundedSender<Result<Reply, String>>, ended: &str) {
    let taken = Response::Taken(json!({"ended": ended}));
    answer.send(Ok(Ok(taken))).expect("the room answers");
}

/// The line that says why `take` is passed no further, and `why`.
fn no_further(take: &Take, why: &str) -> String {
    let path = take.path.display();
    format!("take passed on no further: mycelium at {path}, which this node proved: {why}")
}

/// Three rooms in the order of their names, as a look names them.
fn three_machines() -> Vec<String> {
    ["heron", "tern", "wren"].map(str::to_owned).to_vec()
}

// KP0L6A, 6 December (07d55ca9): every room in reach was asked in the
// minute a proof ended, so a build that passed one room's health and
// then cut a room off would have taken every seat at once. A room is
// asked only once the one before it answered, whatever it answered
// short of a trial that failed.
#[tokio::test(start_paused = true)]
async fn a_machine_is_asked_only_once_the_room_before_it_answered() {
    let take = a_build();
    let (machines, moved) = watch::channel(0_u64);
    let (asks, mut asked) = mpsc::unbounded_channel();
    let (answer, answers) = mpsc::unbounded_channel();
    let passing = tokio::spawn(passes_in_turn(
        take.clone(),
        moved,
        || Ok(three_machines()),
        asks,
        answers,
    ));
    assert_eq!(next(&mut asked).await.as_deref(), Some("heron"));
    // Neither the clock nor a move of the machines asks the next.
    tokio::time::sleep(Duration::from_secs(60)).await;
    machines.send_modify(|said| *said += 1);
    tokio::time::sleep(Duration::from_secs(1)).await;
    assert_eq!(asked.try_recv().ok(), None, "tern waits for heron's answer");
    // A room that took it lets the next be asked, and so does one
    // that refused it before any trial.
    answers_as(&answer, TOOK);
    assert_eq!(next(&mut asked).await.as_deref(), Some("tern"));
    tokio::time::sleep(Duration::from_secs(1)).await;
    assert_eq!(asked.try_recv().ok(), None, "wren waits for tern's answer");
    let refused = "tern was given no key a build must be signed by";
    answer
        .send(Ok(Err(refused.to_owned())))
        .expect("tern answers");
    assert_eq!(next(&mut asked).await.as_deref(), Some("wren"));
    answers_as(&answer, TOOK);
    tokio::time::advance(WINDOW).await;
    assert_eq!(next(&mut asked).await, None, "each was asked once");
    passing.await.expect("it ends");
    let over = "the 5 minutes after its proof are over, and it asked 3 machines in them";
    assert_eq!(
        said_of_passing().last().map(String::as_str),
        Some(no_further(&take, over).as_str())
    );
}

// The same order: a room whose trial of the build failed ends the
// passing for that proof, and the closing line names it.
#[tokio::test(start_paused = true)]
async fn a_machine_whose_trial_of_the_build_failed_ends_the_passing_and_is_named() {
    for ended in [POINTED_BACK, UNPROVED] {
        let take = a_build();
        let (_machines, moved) = watch::channel(0_u64);
        let (asks, mut asked) = mpsc::unbounded_channel();
        let (answer, answers) = mpsc::unbounded_channel();
        let proved = tokio::time::Instant::now();
        let passing = tokio::spawn(passes_in_turn(
            take.clone(),
            moved,
            || Ok(three_machines()),
            asks,
            answers,
        ));
        assert_eq!(next(&mut asked).await.as_deref(), Some("heron"));
        answers_as(&answer, TOOK);
        assert_eq!(next(&mut asked).await.as_deref(), Some("tern"));
        answers_as(&answer, ended);
        assert_eq!(next(&mut asked).await, None, "wren is never asked");
        passing.await.expect("it ends");
        assert!(proved.elapsed() < WINDOW, "it ends as tern answers");
        let why = format!("tern's trial of it ended {ended}, so no machine after tern is asked");
        assert_eq!(
            said_of_passing().last().map(String::as_str),
            Some(no_further(&take, &why).as_str()),
            "the closing line names the room: {ended}"
        );
    }
}

// A room that restarts on the build answers minutes on, so the five
// minutes reach few rooms; one whose turn never came is said, apart
// from one that was asked and one whose ask never left.
#[tokio::test(start_paused = true)]
async fn machines_whose_turn_never_came_are_said_as_the_five_minutes_end() {
    let take = a_build();
    let (_machines, moved) = watch::channel(0_u64);
    let (asks, mut asked) = mpsc::unbounded_channel();
    let (_answer, answers) = mpsc::unbounded_channel();
    // Heron never answers.
    passes_in_turn(take.clone(), moved, || Ok(three_machines()), asks, answers).await;
    assert_eq!(asked.recv().await.as_deref(), Some("heron"));
    assert_eq!(asked.try_recv().ok(), None, "no other is asked");
    let over = "the 5 minutes after its proof are over, and it asked 1 of the 3 machines it \
                found in them, and the turn of the others never came, each asked only once \
                the one before it answered";
    assert_eq!(
        said_of_passing().last().map(String::as_str),
        Some(no_further(&take, over).as_str())
    );

    // One whose ask never left lets the next be asked, and is said
    // apart from the one that waited.
    let (_machines, moved) = watch::channel(0_u64);
    let (asks, mut asked) = mpsc::unbounded_channel();
    let (answer, answers) = mpsc::unbounded_channel();
    answer
        .send(Err("no link reaches heron now".to_owned()))
        .expect("heron's ask never leaves");
    let passing = tokio::spawn(passes_in_turn(
        take.clone(),
        moved,
        || Ok(three_machines()),
        asks,
        answers,
    ));
    assert_eq!(next(&mut asked).await.as_deref(), Some("heron"));
    assert_eq!(next(&mut asked).await.as_deref(), Some("tern"));
    tokio::time::advance(WINDOW).await;
    passing.await.expect("it ends");
    assert_eq!(asked.try_recv().ok(), None, "wren's turn never comes");
    drop(answer);
    let over = "the 5 minutes after its proof are over, and it asked 1 of the 3 machines it \
                found in them, no ask of 1 left this node, and the turn of 1 never came, \
                each asked only once the one before it answered";
    assert_eq!(
        said_of_passing().last().map(String::as_str),
        Some(no_further(&take, over).as_str())
    );
}

// Our council 000124 (F4, F14, F16): one look that couldn't read what
// the room declares ended the passing for the proof, and a node out
// of descriptors, as one is likeliest to be just after it restarts,
// reads so for seconds. Such a look asks nobody, the next reads
// again, and the closing line says a look couldn't read.
#[tokio::test(start_paused = true)]
async fn a_look_that_cant_read_asks_nobody_and_the_next_look_reads_again() {
    let take = a_build();
    let (machines, moved) = watch::channel(0_u64);
    let (asks, mut asked) = mpsc::unbounded_channel();
    let (answer, answers) = mpsc::unbounded_channel();
    let looks = Arc::new(Mutex::new(0_u32));
    let looked = Arc::clone(&looks);
    let whom = move || {
        let mut looked = looked.lock().expect("the looks");
        *looked += 1;
        if *looked <= 2 {
            return Err(NoRoom::ForNow(format!("look {looked} couldn't read")));
        }
        Ok(vec!["wren".to_owned()])
    };
    let passing = tokio::spawn(passes_in_turn(take.clone(), moved, whom, asks, answers));
    tokio::time::sleep(Duration::from_secs(1)).await;
    assert_eq!(
        asked.try_recv().ok(),
        None,
        "a look that can't read asks nobody"
    );
    machines.send_modify(|said| *said += 1);
    tokio::time::sleep(Duration::from_secs(1)).await;
    assert_eq!(asked.try_recv().ok(), None, "nor does a second");
    assert!(said_of_passing().is_empty(), "and neither ends the passing");
    machines.send_modify(|said| *said += 1);
    assert_eq!(next(&mut asked).await.as_deref(), Some("wren"));
    answers_as(&answer, TOOK);
    tokio::time::advance(WINDOW).await;
    assert_eq!(next(&mut asked).await, None, "the passing is over");
    passing.await.expect("it ends");
    let over = "the 5 minutes after its proof are over, and it asked 1 machine in them; 2 looks \
                in them asked no machine, the last since look 2 couldn't read";
    assert_eq!(
        said_of_passing().last().map(String::as_str),
        Some(no_further(&take, over).as_str())
    );

    // One such look is said as one, and a look that says for good
    // why none is asked still ends the passing at once.
    let (_machines, moved) = watch::channel(0_u64);
    let (asks, _asked) = mpsc::unbounded_channel();
    let (_answer, answers) = mpsc::unbounded_channel();
    let whom = || Err(NoRoom::ForNow("the one look couldn't read".to_owned()));
    passes_in_turn(take.clone(), moved, whom, asks, answers).await;
    let over = "the 5 minutes after its proof are over, and it found no machine to ask in them; \
                1 look in them asked no machine, since the one look couldn't read";
    assert_eq!(
        said_of_passing().last().map(String::as_str),
        Some(no_further(&take, over).as_str())
    );
    let (_machines, moved) = watch::channel(0_u64);
    let (asks, _asked) = mpsc::unbounded_channel();
    let (_answer, answers) = mpsc::unbounded_channel();
    let proved = tokio::time::Instant::now();
    let whom = || Err(NoRoom::ForGood("skiff is no room".to_owned()));
    passes_in_turn(take.clone(), moved, whom, asks, answers).await;
    assert!(proved.elapsed() < WINDOW, "it ends at the look");
    assert_eq!(
        said_of_passing().last().map(String::as_str),
        Some(no_further(&take, "skiff is no room").as_str())
    );
    let (unread, unmade) = looks_that_cant_read_look_again(&take);
    assert!(unread, "a declaration that can't be read is for now");
    assert!(unmade, "and so is a maker that can't be read");
}

// KP0L6A, 6 December (11cfc0d5): the same rule read from a room's
// fact and not its answer. A room seen to have pointed back from this
// build ends any room's passing of it, in reach or not.
#[test]
fn a_machine_seen_to_have_failed_its_trial_of_the_build_ends_any_machines_passing_of_it() {
    let take = a_build();
    let path = take.path.display().to_string();
    let took = |name: &str, path: &str, ended: &str| Machine {
        taken: Some(json!({"kind": "mycelium", "path": path, "ended": ended})),
        ..worker_machine(name)
    };
    for ended in [POINTED_BACK, UNPROVED] {
        let others = [took("tern", &path, ended), worker_machine("wren")];
        assert_eq!(
            passes_to_none_for_good(&take, &others),
            Some(format!(
                "tern's last take was of it and ended {ended}, and a build whose trial \
                 failed on one machine is passed on by no machine that knows of it"
            )),
            "a room whose trial of it ended {ended}"
        );
        // Out of reach as much as in it: its fact is as its link
        // last carried it.
        assert_eq!(
            whom(&take, Some(&a_workers()), Ok(None), (&others, &["wren"])),
            Err(format!(
                "tern's last take was of it and ended {ended}, and a build whose trial \
                 failed on one machine is passed on by no machine that knows of it"
            )),
            "a room out of reach whose trial ended {ended}"
        );
    }
    // Of two, the first by name is the one said.
    let others = [
        took("wren", &path, UNPROVED),
        took("tern", &path, POINTED_BACK),
    ];
    let why = passes_to_none_for_good(&take, &others).expect("it passes to none");
    assert!(why.starts_with("tern's last take"), "{why}");
    // A room that took it, and one that pointed back from another
    // build, end nothing: the first is asked nothing more, and the
    // second is asked this one.
    let other = Path::new("/nix/store").join(entry("mycelium-other"));
    let others = [
        took("tern", &path, TOOK),
        took("wren", &other.display().to_string(), POINTED_BACK),
    ];
    assert_eq!(passes_to_none_for_good(&take, &others), None);
    assert_eq!(
        whom(
            &take,
            Some(&a_workers()),
            Ok(None),
            (&others, &["tern", "wren"])
        ),
        Ok(vec!["wren".to_owned()])
    );
    // And only a room beside this one: what the machine that made
    // this room, a worker of its own or a lasting machine did with
    // the build ends nothing.
    let lasting = Machine {
        declared: None,
        ..took("heron", &path, POINTED_BACK)
    };
    let worker = Machine {
        worker: true,
        ..took("finch", &path, POINTED_BACK)
    };
    let others = [lasting, worker, took("kestrel", &path, POINTED_BACK)];
    let made_by_kestrel = Ok(Some("kestrel".to_owned()));
    assert_eq!(
        whom(
            &take,
            Some(&a_workers()),
            made_by_kestrel,
            (&others, &["finch", "heron", "kestrel"])
        ),
        Ok(Vec::new()),
        "none of them is a room beside skiff"
    );
}

// Our council 000127 (F3, F9): the turn that never came counted
// every room a look found and the passing never asked, one that had
// left reach or took the build as another room passed it among them,
// so the closing line said a room waited that nothing could have
// asked. A room the last look no longer names is said apart.
#[tokio::test(start_paused = true)]
async fn a_machine_that_left_before_its_turn_is_said_apart_from_one_that_waited() {
    let take = a_build();
    let one_left = "it asked 1 of the 2 machines it found in them, and the turn of the other never \
                    came, each asked only once the one before it answered; 1 more it found had \
                    left its reach, or had the build by another machine, before its turn came";
    let two_left = "it asked 1 machine in them; 2 more it found had left its reach, or had the \
                    build by another machine, before their turn came";
    for (still, over) in [(2, one_left), (1, two_left)] {
        let (machines, moved) = watch::channel(0_u64);
        let (asks, mut asked) = mpsc::unbounded_channel();
        let (_answer, answers) = mpsc::unbounded_channel();
        // The first look finds three rooms, and each after it fewer.
        let mut looks = 0;
        let whom = move || {
            looks += 1;
            let mut rooms = three_machines();
            rooms.truncate(if looks == 1 { 3 } else { still });
            Ok(rooms)
        };
        // Heron never answers.
        let passing = tokio::spawn(passes_in_turn(take.clone(), moved, whom, asks, answers));
        assert_eq!(next(&mut asked).await.as_deref(), Some("heron"));
        machines.send_modify(|said| *said += 1);
        // The passing looks again before the window is over.
        tokio::time::sleep(Duration::from_secs(1)).await;
        tokio::time::advance(WINDOW).await;
        passing.await.expect("it ends");
        assert_eq!(asked.try_recv().ok(), None, "no other is asked");
        let over = format!("the 5 minutes after its proof are over, and {over}");
        assert_eq!(
            said_of_passing().last().map(String::as_str),
            Some(no_further(&take, &over).as_str())
        );
    }
}

// The five minutes are hard: an answer that comes back as they end
// has no room asked after it, and the room that waited is said so.
#[tokio::test(start_paused = true)]
async fn an_answer_that_comes_as_the_five_minutes_end_has_no_room_asked_after_it() {
    let take = a_build();
    let (_machines, moved) = watch::channel(0_u64);
    let (asks, mut asked) = mpsc::unbounded_channel();
    let (answer, answers) = mpsc::unbounded_channel();
    let passing = tokio::spawn(passes_in_turn(
        take.clone(),
        moved,
        || Ok(three_machines()),
        asks,
        answers,
    ));
    assert_eq!(next(&mut asked).await.as_deref(), Some("heron"));
    // Heron's answer is there to be heard as the clock passes the
    // window's end, before the passing is next looked at.
    answers_as(&answer, TOOK);
    tokio::time::advance(WINDOW).await;
    assert_eq!(next(&mut asked).await, None, "tern is never asked");
    passing.await.expect("it ends");
    let over = "the 5 minutes after its proof are over, and it asked 1 of the 3 machines it \
                found in them, and the turn of the others never came, each asked only once \
                the one before it answered";
    assert_eq!(
        said_of_passing().last().map(String::as_str),
        Some(no_further(&take, over).as_str())
    );
}

// One room waiting is said as the other, and a room whose ask never
// left isn't asked again before the machines move: its link has only
// just dropped.
#[tokio::test(start_paused = true)]
async fn a_room_whose_ask_never_left_waits_for_the_machines_to_move() {
    let take = a_build();
    let (machines, moved) = watch::channel(0_u64);
    let (asks, mut asked) = mpsc::unbounded_channel();
    let (answer, answers) = mpsc::unbounded_channel();
    let two_machines = || Ok(["heron", "tern"].map(str::to_owned).to_vec());
    let never_left = || Err("the link to heron has just dropped".to_owned());
    answer.send(never_left()).expect("heron's ask never leaves");
    let passing = tokio::spawn(passes_in_turn(
        take.clone(),
        moved,
        two_machines,
        asks,
        answers,
    ));
    assert_eq!(next(&mut asked).await.as_deref(), Some("heron"));
    assert_eq!(next(&mut asked).await.as_deref(), Some("tern"));
    answers_as(&answer, TOOK);
    tokio::time::sleep(Duration::from_secs(1)).await;
    assert_eq!(asked.try_recv().ok(), None, "heron isn't asked again yet");
    machines.send_modify(|said| *said += 1);
    assert_eq!(next(&mut asked).await.as_deref(), Some("heron"));
    // Heron's second ask is never answered, so it counts as asked.
    tokio::time::advance(WINDOW).await;
    passing.await.expect("it ends");
    assert_eq!(asked.try_recv().ok(), None, "it is asked no third time");
    let over = "the 5 minutes after its proof are over, and it asked 2 machines in them";
    assert_eq!(
        said_of_passing().last().map(String::as_str),
        Some(no_further(&take, over).as_str())
    );

    let (_machines, moved) = watch::channel(0_u64);
    let (asks, mut asked) = mpsc::unbounded_channel();
    let (_answer, answers) = mpsc::unbounded_channel();
    passes_in_turn(take.clone(), moved, two_machines, asks, answers).await;
    assert_eq!(asked.recv().await.as_deref(), Some("heron"));
    assert_eq!(asked.try_recv().ok(), None, "tern's turn never comes");
    let over = "the 5 minutes after its proof are over, and it asked 1 of the 2 machines it \
                found in them, and the turn of the other never came, each asked only once \
                the one before it answered";
    assert_eq!(
        said_of_passing().last().map(String::as_str),
        Some(no_further(&take, over).as_str())
    );
}
