//! A build of mycelium a room proved, passed on to the rooms beside it:
//! to whom, when, and what holds it to the one room.

use std::sync::Mutex;

use tokio::sync::{mpsc, watch};

use super::passed::{Here, Unasked, Unpassed, Unread};
use super::proving::restarted_on;
use super::started::Started;
use super::*;
use crate::declared::Declared;
use crate::facts::{self, Machine};
use crate::wire::{Reply, Response};

mod bound;
mod onward;
mod turns;

/// How a node refuses to ask a take of a machine whose link here is
/// older than a carried take.
const UNCROSSED: &str = "osprey's link here is too old to carry a take";

/// How often a room whose ask never left its node is asked for one
/// proof.
const ASKS_MOST: usize = 3;

/// How long after its proof a node passes a build on.
const WINDOW: Duration = Duration::from_secs(5 * 60);

/// What a link that reads as there and takes no ask answers.
const UNLINKED: &str = "no link reaches finch now";

/// Why a declaration that stands can't be read, as a node out of
/// descriptors is told.
const UNREAD: &str = "Too many open files (os error 24)";

/// The rooms skiff passes `take` on to, declaring `declared` of itself
/// and made by `maker`, of the `others` it knows and those it has
/// `reached`; or why it passes it to none.
fn whom(
    take: &Take,
    declared: Option<&Declared>,
    maker: Result<Option<String>, String>,
    (others, reached): (&[Machine], &[&str]),
) -> Result<Vec<String>, String> {
    let here = Here {
        guarded: &crate::guarded::Guards::of(&[]),
        name: "skiff",
        declared: Ok(declared),
        maker,
        built_for: (facts::SYSTEM, std::env::consts::ARCH),
    };
    let reached: Vec<String> = reached.iter().map(|&name| name.to_owned()).collect();
    passed::whom(take, &here, others, &reached).map_err(|unpassed| unpassed.why().to_owned())
}

/// As [`whom`] answers, for a skiff nothing made that can't read what
/// it declares of itself.
fn whom_unread(
    take: &Take,
    (others, reached): (&[Machine], &[&str]),
) -> Result<Vec<String>, String> {
    let unread = Unread(UNREAD.to_owned());
    let here = Here {
        guarded: &crate::guarded::Guards::of(&[]),
        name: "skiff",
        declared: Err(&unread),
        maker: Ok(None),
        built_for: (facts::SYSTEM, std::env::consts::ARCH),
    };
    let reached: Vec<String> = reached.iter().map(|&name| name.to_owned()).collect();
    passed::whom(take, &here, others, &reached).map_err(|unpassed| unpassed.why().to_owned())
}

/// The take `given`'s node was told its own health proved, if it was
/// told one.
async fn told(given: &Given) -> Option<Take> {
    // Asked once and not waited on: a node told nothing hears nothing.
    tokio::time::timeout(Duration::ZERO, given.proved.told())
        .await
        .ok()
}

/// Passes `take` on as a node does once it is told of its proof: to
/// the rooms `whom` answers, looked at again each time `moved` moves,
/// each ask named to `asked` and answered as restarting, but osprey's,
/// which is refused as a take is that the link reaching it is too old
/// to carry ([`UNCROSSED`]), and finch's, which never leaves the node
/// ([`UNLINKED`]).
async fn passes(
    take: Take,
    moved: watch::Receiver<u64>,
    mut whom: impl FnMut() -> Result<Vec<String>, String>,
    asked: mpsc::UnboundedSender<String>,
) {
    let ask = move |machine: String| {
        let asked = asked.clone();
        async move {
            let (uncrossed, unlinked) = (machine == "osprey", machine == "finch");
            let _ = asked.send(machine);
            if unlinked {
                return Err(Unasked(UNLINKED.to_owned()));
            }
            if uncrossed {
                return Ok(Err(UNCROSSED.to_owned()));
            }
            Ok(Ok(Response::Taken(json!({"ended": RESTARTING}))))
        }
    };
    let whom = move || whom().map_err(Unpassed::Never);
    passed::on(&take, moved, whom, ask).await;
}

/// The line a node says as `machine` answers `take`, passed on to it, with
/// `reply`.
fn said_as_ended(machine: &str, take: &Take, reply: &Reply) -> String {
    passed::ended(machine, take, reply)
}

/// The line a node says as it asks `machine` to take `take`.
fn said_as_asked(machine: &str, take: &Take) -> String {
    passed::passing(machine, take)
}

/// The line a node says where its ask of `machine` to take `take` never
/// left this node, and `why`.
fn said_as_never_left(machine: &str, take: &Take, why: &str) -> String {
    passed::never_left_for(machine, take, why)
}

/// A machine named `name` that declares itself a worker, as a room does.
fn worker_machine(name: &str) -> Machine {
    Machine {
        declared: Some(a_workers()),
        ..facts::measure(name, &facts::Sources::nowhere())
    }
}

/// What a room declares of itself: that work there costs money.
fn a_workers() -> Declared {
    Declared {
        costs_money: true,
        ..Declared::default()
    }
}

/// A build of mycelium, spelled as a store path is, whose take said
/// to go onward to every worker machine.
fn a_build() -> Take {
    let mut take = mycelium_at(&Path::new("/nix/store").join(entry("mycelium")));
    take.onward = Onward::All;
    take
}

/// The lines this thread's log said of a take passed on.
fn said_of_passing() -> Vec<String> {
    crate::lines::said()
        .into_iter()
        .filter(|line| line.starts_with("take passed on "))
        .collect()
}

#[test]
fn a_machine_passes_a_build_on_to_the_machines_beside_it_that_it_reaches_and_no_other() {
    let kestrel = "kestrel".to_owned();
    // A machine that declares nothing, and one that is no worker.
    let unsaid = Machine {
        declared: None,
        ..worker_machine("crane")
    };
    let lasting = Machine {
        declared: Some(Declared::default()),
        ..worker_machine("heron")
    };
    // One skiff reached as a worker of its own, which is no sibling.
    let borrowed = Machine {
        worker: true,
        ..worker_machine("finch")
    };
    let others = [
        worker_machine("tern"),
        worker_machine("wren"),
        worker_machine("kestrel"),
        unsaid,
        lasting,
        borrowed,
        worker_machine("osprey"),
    ];
    let reached = [
        "crane", "finch", "heron", "kestrel", "skiff", "tern", "wren",
    ];
    assert_eq!(
        whom(
            &a_build(),
            Some(&a_workers()),
            Ok(Some(kestrel)),
            (&others, &reached)
        ),
        Ok(vec!["tern".to_owned(), "wren".to_owned()]),
        "each room in reach: not the machine that made it, nor one out of reach, nor a \
         worker of its own, nor a machine that isn't known to be a room"
    );
    // A room nothing is known to have made leaves no machine out for it.
    assert_eq!(
        whom(
            &a_build(),
            Some(&a_workers()),
            Ok(None),
            (&others, &reached)
        ),
        Ok(vec![
            "kestrel".to_owned(),
            "tern".to_owned(),
            "wren".to_owned()
        ]),
    );
}

#[test]
fn a_machine_that_says_it_was_asked_the_build_is_not_asked_it_again() {
    let take = a_build();
    let ended = |path: &Path, ended: &str| Some(json!({"path": path, "ended": ended}));
    let others = [
        Machine {
            taken: ended(&take.path, LET_GO),
            ..worker_machine("tern")
        },
        Machine {
            taken: ended(&take.path, "took"),
            ..worker_machine("osprey")
        },
        Machine {
            taken: ended(Path::new("/nix/store/another"), "took"),
            ..worker_machine("wren")
        },
    ];
    assert_eq!(
        whom(
            &take,
            Some(&a_workers()),
            Ok(None),
            (&others, &["osprey", "tern", "wren"])
        ),
        Ok(vec!["wren".to_owned()]),
        "a room whose last take was of this build has been asked it, however it ended \
         short of a trial that failed"
    );
}

#[test]
fn only_a_machine_passes_a_build_on_and_only_one_of_mycelium() {
    let (others, reached) = ([worker_machine("tern")], ["tern"]);
    let passed = |take: &Take, declared: Option<&Declared>, maker| {
        whom(take, declared, maker, (&others, &reached))
    };
    let no_worker = "skiff doesn't declare itself a worker, and only a worker machine passes a \
                   build on to the worker machines beside it";
    assert_eq!(
        passed(&a_build(), Some(&Declared::default()), Ok(None)),
        Err(no_worker.to_owned()),
        "a lasting machine"
    );
    assert_eq!(
        passed(&a_build(), None, Ok(None)),
        Err(no_worker.to_owned()),
        "a machine that declares nothing"
    );
    // Our council 000122: a room whose declaration failed to read was
    // told it is no room, in the line under the one that named a room
    // it had just asked.
    assert_eq!(
        whom_unread(&a_build(), (&others, &["tern"])),
        Err(format!(
            "what skiff declares can't be read ({UNREAD}), so whether it is a worker machine, \
             which alone passes a build on, can't be said"
        )),
        "a machine that can't read what it declares says why it can't"
    );
    let harness = Take {
        kind: Kind::Harness,
        ..a_build()
    };
    assert_eq!(
        passed(&harness, Some(&a_workers()), Ok(None)),
        Err(
            "a worker machine passes on only a build of mycelium, and this is a harness".to_owned()
        ),
    );
    assert_eq!(
        passed(
            &a_build(),
            Some(&a_workers()),
            Err("permission denied".to_owned())
        ),
        Err(
            "which machine made skiff can't be read, so any machine in reach may be it: \
             permission denied"
                .to_owned()
        ),
        "a room that can't tell its maker apart passes to none"
    );
}

#[tokio::test]
async fn a_build_that_stands_unproved_is_told_to_its_node_as_none() {
    let (tern, _, _) = restarted_on("kkk-mycelium");
    let Started::Proving(was) = started::started(&tern.given) else {
        panic!("its first start proves it");
    };
    let failed = async { Err("no answer".to_owned()) };
    let taken = started::settle(&tern.given, &was, failed).await;
    assert_eq!(taken.ended, "pointed back");
    assert_eq!(
        told(&tern.given).await,
        None,
        "a build pointed back is told as none"
    );

    // Nor is one that failed its health and couldn't be pointed back
    // from, which the node runs on as: a folder that holds something
    // sits where a new link is made.
    let (tern, _, _) = restarted_on("lll-mycelium");
    let Started::Proving(was) = started::started(&tern.given) else {
        panic!("its first start proves it");
    };
    let stuck = tern.given.links.join(".mycelium.new");
    std::fs::create_dir_all(stuck.join("kept")).expect("a folder in the way");
    let failed = async { Err("no answer".to_owned()) };
    let taken = started::settle(&tern.given, &was, failed).await;
    assert_eq!(taken.ended, "unproved");
    assert_eq!(
        told(&tern.given).await,
        None,
        "a build that stands unproved is told as none"
    );
    assert_eq!(
        said_of_passing(),
        Vec::<String>::new(),
        "and a build that proved nothing says nothing of a passing"
    );
}

#[tokio::test]
async fn a_mark_beside_the_link_holds_a_proved_build_to_its_room() {
    let (tern, _, path) = restarted_on("jjj-mycelium");
    let Started::Proving(was) = started::started(&tern.given) else {
        panic!("its first start proves it");
    };
    // Laid while the build is on trial, after its take: it is read as
    // the proof ends.
    let mark = tern.given.links.join("mycelium.alone");
    std::fs::write(&mark, "").expect("the mark is laid");
    let taken = started::settle(&tern.given, &was, async { Ok(()) }).await;
    assert_eq!(taken.ended, "took", "the build stands all the same");
    assert_eq!(
        said_of_passing(),
        [format!(
            "take passed on no further: mycelium at {}, which this node proved: {} stands, \
             and holds the build to tern",
            path.display(),
            mark.display()
        )]
    );
    assert_eq!(told(&tern.given).await, None, "its node is told nothing");
}

#[test]
fn a_mark_that_cant_be_read_for_what_it_is_holds_too() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let links = dir.path().join("links");
    std::fs::create_dir(&links).expect("its links");
    let mark = links.join("mycelium.alone");
    let alone = |links: &Path| passed::alone(links, "kite");
    assert_eq!(alone(&links), None, "no mark holds nothing");

    let unread = format!(
        "{} stands, as no file: a hold that can't be read for what it is holds",
        mark.display()
    );
    std::fs::create_dir(&mark).expect("a folder stands as the mark");
    assert_eq!(alone(&links), Some(unread.clone()), "a folder");
    std::fs::remove_dir(&mark).expect("it is taken away");
    std::os::unix::fs::symlink("nowhere", &mark).expect("a link stands as the mark");
    assert_eq!(alone(&links), Some(unread), "a link, whatever it names");
    std::fs::remove_file(&mark).expect("it is taken away");
    std::fs::write(&mark, "").expect("a file stands as the mark");
    let holds = format!("{} stands, and holds the build to kite", mark.display());
    assert_eq!(alone(&links), Some(holds), "a file, by the name handed");

    // A folder of links that is no folder: the mark can't be looked at.
    let file = dir.path().join("file");
    std::fs::write(&file, "").expect("a file");
    let held = alone(&file).expect("what can't be looked at holds");
    let opens = format!(
        "{} can't be looked at, and a hold that can't be read holds: ",
        file.join("mycelium.alone").display()
    );
    assert!(held.starts_with(&opens), "it says why: {held}");
}

// KP0L6A 026da270, 6 December 2026: one room's take of a build went
// on to every room in its reach, a room a minute, whoever asked it
// and whatever they meant by it, seats that had said no to a restart
// among them. Nothing a take says asks for that, so a proof passes
// its build to no room.
#[tokio::test]
async fn a_build_proved_is_passed_to_no_room_where_its_take_asked_for_no_passing() {
    let (tern, _, path) = restarted_on("jjj-mycelium");
    let Started::Proving(was) = started::started(&tern.given) else {
        panic!("its first start proves it");
    };
    let taken = started::settle(&tern.given, &was, async { Ok(()) }).await;
    assert_eq!(taken.ended, "took", "the build stands");
    assert_eq!(
        told(&tern.given).await,
        None,
        "its node is told of no proof, so it asks no room"
    );
    assert_eq!(
        said_of_passing(),
        [format!(
            "take passed on no further: mycelium at {}, which this node proved: its take \
             asked for no passing, and a build goes onward only where its take asks",
            path.display()
        )],
        "and its log says once that the build stays, and why"
    );
}

/// The next room asked, within [`PATIENCE`].
async fn next(asked: &mut mpsc::UnboundedReceiver<String>) -> Option<String> {
    tokio::time::timeout(PATIENCE, asked.recv())
        .await
        .expect("a room is asked, or the passing ends")
}

#[tokio::test(start_paused = true)]
async fn a_build_is_passed_once_to_each_machine_that_comes_into_reach_within_five_minutes() {
    let take = a_build();
    let path = take.path.display().to_string();
    let rooms = Arc::new(Mutex::new(vec!["osprey".to_owned(), "tern".to_owned()]));
    let comes = |room: &str| {
        let mut rooms = rooms.lock().expect("the rooms");
        rooms.push(room.to_owned());
    };
    let (machines, moved) = watch::channel(0_u64);
    let (asks, mut asked) = mpsc::unbounded_channel();
    let reached = Arc::clone(&rooms);
    let whom = move || Ok(reached.lock().expect("the rooms").clone());
    let passing = tokio::spawn(passes(take, moved, whom, asks));

    assert_eq!(next(&mut asked).await.as_deref(), Some("osprey"));
    assert_eq!(next(&mut asked).await.as_deref(), Some("tern"));
    // A room that links later is asked as the machines move, and one
    // asked already isn't asked again.
    comes("wren");
    machines.send_modify(|said| *said += 1);
    assert_eq!(next(&mut asked).await.as_deref(), Some("wren"));
    tokio::time::advance(Duration::from_secs(5 * 60 - 1)).await;
    comes("heron");
    machines.send_modify(|said| *said += 1);
    assert_eq!(next(&mut asked).await.as_deref(), Some("heron"));

    // Five minutes after the proof nothing more is passed: a room
    // that comes as the window ends is past it, though the passing
    // hears of it and of the end at once.
    comes("crane");
    machines.send_modify(|said| *said += 1);
    tokio::time::advance(Duration::from_secs(1)).await;
    assert_eq!(next(&mut asked).await, None, "the passing is over");
    passing.await.expect("it ends");
    let of = |room: &str| {
        [
            format!("take passed on to {room}: mycelium at {path}, which this node proved"),
            format!("take passed on to {room} ended: mycelium at {path}: restarting"),
        ]
    };
    let mut said = said_of_passing();
    said.sort();
    let mut each: Vec<String> = ["tern", "wren", "heron"].into_iter().flat_map(of).collect();
    // A room the take can't cross to is asked, and refused, once too,
    // however often the machines move after.
    each.extend([
        format!("take passed on to osprey: mycelium at {path}, which this node proved"),
        format!("take passed on to osprey ended: mycelium at {path}: refused: {UNCROSSED}"),
        // And what it came to, as the window ends.
        format!(
            "take passed on no further: mycelium at {path}, which this node proved: the 5 \
             minutes after its proof are over, and it asked 4 machines in them"
        ),
    ]);
    each.sort();
    assert_eq!(said, each, "each ask and its ending is said once");
}

// Our council 000118 (F3, F10): a proof that found no room to ask
// left no line, so a log couldn't tell that from a node that never
// heard of its proof.
#[tokio::test(start_paused = true)]
async fn a_proof_that_finds_no_room_to_ask_says_so_as_its_five_minutes_end() {
    let take = a_build();
    let path = take.path.display().to_string();
    let (_machines, moved) = watch::channel(0_u64);
    let (asks, mut asked) = mpsc::unbounded_channel();
    let proved = tokio::time::Instant::now();
    passes(take.clone(), moved, || Ok(Vec::new()), asks).await;
    assert!(
        proved.elapsed() >= WINDOW,
        "a room may yet come into reach, so it is said no sooner"
    );
    assert_eq!(asked.recv().await, None, "nothing is asked");
    assert_eq!(
        said_of_passing(),
        [format!(
            "take passed on no further: mycelium at {path}, which this node proved: the 5 \
             minutes after its proof are over, and it found no machine to ask in them"
        )]
    );
    // A node that is going says nothing of a window it never saw end.
    let (machines, moved) = watch::channel(0_u64);
    drop(machines);
    let (asks, _asked) = mpsc::unbounded_channel();
    passes(take, moved, || Ok(Vec::new()), asks).await;
    assert_eq!(said_of_passing().len(), 1, "a node that stops says no more");
}

// Our council 000118 (F1, F7): a room was counted as asked before its
// ask was sent, so one whose link dropped between the look that found
// it and the ask, as links do while they come back after a restart,
// was never asked again, though it heard nothing.
#[tokio::test(start_paused = true)]
async fn a_room_whose_ask_never_left_is_asked_again_as_the_machines_move() {
    let take = a_build();
    let path = take.path.display().to_string();
    let (machines, moved) = watch::channel(0_u64);
    let (asks, mut asked) = mpsc::unbounded_channel();
    // Finch's link takes no ask, however often it reads as there.
    let whom = || Ok(vec!["finch".to_owned(), "wren".to_owned()]);
    let passing = tokio::spawn(passes(take, moved, whom, asks));
    assert_eq!(next(&mut asked).await.as_deref(), Some("finch"));
    assert_eq!(next(&mut asked).await.as_deref(), Some("wren"));
    // Not until the machines move: its link has only just dropped.
    tokio::time::sleep(Duration::from_secs(1)).await;
    assert_eq!(asked.try_recv().ok(), None, "finch waits for a move");
    // Asked again at each move, and wren, which was asked, never is.
    for _ in 1..ASKS_MOST {
        machines.send_modify(|said| *said += 1);
        assert_eq!(next(&mut asked).await.as_deref(), Some("finch"));
    }
    // No more often than that, for a link that reads as there and
    // takes nothing: a move well inside the window asks nothing, and
    // the clock moves on only once the passing has seen it.
    machines.send_modify(|said| *said += 1);
    tokio::time::sleep(Duration::from_secs(1)).await;
    assert_eq!(asked.try_recv().ok(), None, "finch is asked no fourth time");
    tokio::time::advance(WINDOW).await;
    assert_eq!(next(&mut asked).await, None, "the passing is over");
    passing.await.expect("it ends");
    let said = said_of_passing();
    let never_left = format!("take passed on to finch never left: mycelium at {path}: {UNLINKED}");
    assert_eq!(
        said.iter().filter(|line| **line == never_left).count(),
        ASKS_MOST,
        "each ask that never left is said as that, and none as refused: {said:?}"
    );
    assert_eq!(
        said.last().map(String::as_str),
        Some(
            format!(
                "take passed on no further: mycelium at {path}, which this node proved: the \
                 5 minutes after its proof are over, and it asked 1 of the 2 machines it found \
                 in them, and no ask of the other left this node"
            )
            .as_str()
        ),
        "finch, whose every ask never left, heard nothing, isn't counted as asked and is said"
    );
}

// Our council 000121: a proof whose one room took no ask closed as
// having found no room to ask, under three lines that named it.
#[tokio::test(start_paused = true)]
async fn a_proof_whose_every_ask_never_left_says_so_and_not_that_it_found_no_room() {
    let take = a_build();
    let path = take.path.display().to_string();
    let (machines, moved) = watch::channel(0_u64);
    let (asks, mut asked) = mpsc::unbounded_channel();
    let whom = || Ok(vec!["finch".to_owned()]);
    let passing = tokio::spawn(passes(take, moved, whom, asks));
    assert_eq!(next(&mut asked).await.as_deref(), Some("finch"));
    tokio::time::advance(WINDOW).await;
    assert_eq!(next(&mut asked).await, None, "the passing is over");
    passing.await.expect("it ends");
    drop(machines);
    assert_eq!(
        said_of_passing().last().map(String::as_str),
        Some(
            format!(
                "take passed on no further: mycelium at {path}, which this node proved: the \
                 5 minutes after its proof are over, and no ask of the 1 machine it found in \
                 them left this node"
            )
            .as_str()
        )
    );
}

// A build is one kind of machine's, and a room of another kind would
// fetch it whole only to refuse it, each time any room proved one
// (our council 000118, F6).
#[test]
fn a_room_of_another_kind_of_machine_is_passed_nothing() {
    let another = if std::env::consts::ARCH == "aarch64" {
        "x86_64"
    } else {
        "aarch64"
    };
    let others = [
        Machine {
            arch: another.to_owned(),
            ..worker_machine("tern")
        },
        Machine {
            system: Some("another".to_owned()),
            ..worker_machine("wren")
        },
        // One too old to say its system may be any.
        Machine {
            system: None,
            ..worker_machine("heron")
        },
        worker_machine("osprey"),
    ];
    assert_eq!(
        whom(
            &a_build(),
            Some(&a_workers()),
            Ok(None),
            (&others, &["heron", "osprey", "tern", "wren"])
        ),
        Ok(vec!["osprey".to_owned()]),
        "only a room of this machine's system and architecture"
    );
}

#[tokio::test(start_paused = true)]
async fn a_machine_that_passes_to_none_says_why_and_asks_nothing() {
    let take = a_build();
    let path = take.path.display().to_string();
    let (_machines, moved) = watch::channel(0_u64);
    let (asks, mut asked) = mpsc::unbounded_channel();
    let whom = || Err("skiff is no room".to_owned());
    passes(take, moved, whom, asks).await;
    assert_eq!(asked.recv().await, None, "nothing is asked");
    assert_eq!(
        said_of_passing(),
        [format!(
            "take passed on no further: mycelium at {path}, which this node proved: skiff is \
             no room"
        )]
    );
}

#[test]
fn how_a_take_passed_on_ended_is_said_as_its_room_answered() {
    let ending = |reply: Reply| {
        said_as_ended("tern", &a_build(), &reply)
            .rsplit_once("-mycelium: ")
            .map(|(_, outcome)| outcome.to_owned())
    };
    let taken = |taken: Value| Ok(Response::Taken(taken));
    assert_eq!(
        ending(taken(json!({"ended": "took"}))).as_deref(),
        Some("took")
    );
    assert_eq!(
        ending(taken(
            json!({"ended": "pointed back", "why": "its health\nfailed"})
        ))
        .as_deref(),
        Some("pointed back: its health failed"),
        "why, as one line"
    );
    assert_eq!(
        ending(taken(json!({}))).as_deref(),
        Some("answered without saying how")
    );
    assert_eq!(
        ending(Ok(Response::Sessions(Vec::new()))).as_deref(),
        Some("answered as no take is")
    );
    assert_eq!(
        ending(Err("tern takes no build for a worker".to_owned())).as_deref(),
        Some("refused: tern takes no build for a worker")
    );
}

// Our council 000118 (F5, F15, F21, F22): what a room answers is its
// own word, and a node that passes builds on asks every room beside
// it unprompted, so each may write into its log.
#[test]
fn what_a_machine_answers_a_take_passed_on_is_said_plain_and_no_longer_than_a_line_keeps() {
    let own = json!({"ended": "took\ntake passed on to wren ended: took"});
    let line = said_as_ended("tern", &a_build(), &Ok(Response::Taken(own)));
    assert_eq!(
        line.lines().count(),
        1,
        "how it ended starts no line: {line}"
    );
    let line = said_as_ended("tern\nwren", &a_build(), &Err("no".to_owned()));
    assert_eq!(line.lines().count(), 1, "nor does a room's name: {line}");
    // Our council 000121: nor in the line that says the ask.
    let line = said_as_asked("tern\nwren", &a_build());
    assert_eq!(line.lines().count(), 1, "as it is asked either: {line}");
    let line = said_as_asked(&"d".repeat(100_000), &a_build());
    assert!(line.len() < 2_000, "nor a name of any length");
    // Our council 000122: nor in the line of an ask that never left.
    let line = said_as_never_left("tern\nwren", &a_build(), "no\nlink");
    assert_eq!(line.lines().count(), 1, "as it never left either: {line}");
    let line = said_as_never_left(&"e".repeat(100_000), &a_build(), &"f".repeat(100_000));
    assert!(line.len() < 3_000, "nor a name and a reason of any length");
    let long = json!({"ended": "a".repeat(100_000), "why": "b".repeat(100_000)});
    let line = said_as_ended("tern", &a_build(), &Ok(Response::Taken(long)));
    assert!(
        line.len() < 3_000,
        "nor does an answer of any length fill it"
    );
    let line = said_as_ended("tern", &a_build(), &Err("c".repeat(100_000)));
    assert!(line.len() < 2_000, "nor a refusal of any length");
}

// Our council 000124 (F1, F7): every refusal a look gave in a test
// was its first answer, so a passing that went on asking after a
// later look said why none is asked passed them all. Such a look
// ends the passing where it stands: it is said once, and no room
// that comes after is looked for or asked.
#[tokio::test(start_paused = true)]
async fn a_look_that_passes_to_none_ends_a_passing_that_had_asked_machines() {
    let take = a_build();
    let path = take.path.display().to_string();
    let (machines, moved) = watch::channel(0_u64);
    let (asks, mut asked) = mpsc::unbounded_channel();
    let looks = Arc::new(Mutex::new(0_u32));
    let looked = Arc::clone(&looks);
    let whom = move || {
        let mut looked = looked.lock().expect("the looks");
        *looked += 1;
        match *looked {
            1 => Ok(vec!["tern".to_owned()]),
            2 => Err("skiff is held to its room".to_owned()),
            _ => Ok(vec!["wren".to_owned()]),
        }
    };
    let passing = tokio::spawn(passes(take, moved, whom, asks));
    assert_eq!(next(&mut asked).await.as_deref(), Some("tern"));
    machines.send_modify(|said| *said += 1);
    assert_eq!(next(&mut asked).await, None, "the passing is over");
    passing.await.expect("it ends");
    // Well inside the five minutes, and wren would be found now.
    machines.send_modify(|said| *said += 1);
    assert_eq!(*looks.lock().expect("the looks"), 2, "it looks no more");
    let mut said = said_of_passing();
    said.sort();
    let mut each = [
        format!("take passed on to tern: mycelium at {path}, which this node proved"),
        format!("take passed on to tern ended: mycelium at {path}: restarting"),
        format!(
            "take passed on no further: mycelium at {path}, which this node proved: skiff \
             is held to its room"
        ),
    ];
    each.sort();
    assert_eq!(said, each, "why is said once, and no window's end after it");
}

// Our council 000124 (F5, F10): the closing line's wording for one
// room asked was run by no test.
#[tokio::test(start_paused = true)]
async fn a_proof_that_asked_one_machine_says_one_as_its_five_minutes_end() {
    let take = a_build();
    let path = take.path.display().to_string();
    let (_machines, moved) = watch::channel(0_u64);
    let (asks, mut asked) = mpsc::unbounded_channel();
    let whom = || Ok(vec!["wren".to_owned()]);
    passes(take, moved, whom, asks).await;
    assert_eq!(asked.recv().await.as_deref(), Some("wren"));
    assert_eq!(
        said_of_passing().last().map(String::as_str),
        Some(
            format!(
                "take passed on no further: mycelium at {path}, which this node proved: the \
                 5 minutes after its proof are over, and it asked 1 machine in them"
            )
            .as_str()
        )
    );
}
