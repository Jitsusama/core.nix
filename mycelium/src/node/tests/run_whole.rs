//! A run an agents' machine's session asks to its end on the machine beside
//! it, over a link whose two ends are both real: asked of its own node's
//! worker socket, carried by the end of the link the other machine dialled,
//! let by that machine's own end, and said back whole.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;

use super::super::worker::Holdings;
use super::super::worker::tests::{presence, served, worker_within};
use super::*;

/// A session's own end of its node's worker socket, on the case's own
/// runtime.
type OwnEnd = BufReader<UnixStream>;

/// The quest skiff's session works on, as its presence says.
pub(super) const QUEST: &str = "QEST-20261106-KP0L6A";

/// How many bytes tern's node says of each run it is handed: far more
/// than the link's window and every channel's backlog hold.
const FLOOD: usize = 4 * 1024 * 1024;

/// The bytes of one piece of that.
const PIECE: usize = 1 << 16;

/// Declares, beside `socket`, an agents' machine as its image does: paid
/// for, cutting a tree for a start's zone, with an agent fence beside the
/// strict one that opens no forge and no secret, whose launcher
/// makes an arrival a session.
pub(super) fn declares_a_machine(socket: &Path) {
    declares_runs(socket, true);
    let declared = socket.with_file_name("declared.json");
    declares_agent_fence(&declared, |_| {});
    let mut said = crate::declared::read(&declared).expect("it declares");
    said.costs_money = true;
    said.trees = Some(crate::declared::Trees::cut_by(socket.with_file_name("cut")));
    // Said by its word, as a node from before the word would read it.
    let mut said = serde_json::to_value(&said).expect("it is JSON");
    said["arrives_fenced"] = json!(true);
    fs::write(&declared, serde_json::to_vec(&said).expect("it is JSON"))
        .expect("what it declares is written");
}

/// Where the machine at `socket` keeps what it shares, kestrel kept as the
/// machine that made it, which said `beside` was given [`QUEST`] and whose
/// share of it laid its folder here.
pub(super) fn shares_of_a_machine(socket: &Path, beside: &str) -> Places {
    let folder = socket.with_file_name("places");
    let state = folder.join("state");
    fs::create_dir_all(folder.join("quests").join(QUEST)).expect("the quest's folder");
    let mark = state.join("siblings").join(beside).join(QUEST);
    fs::create_dir_all(&mark).expect("the mark's folder");
    fs::write(mark.join("given"), "").expect("the mark");
    fs::write(state.join("made-by"), "kestrel").expect("who made the room");
    Places {
        quests: folder.join("quests"),
        scratch: folder.join("scratch"),
        home: folder.join("home"),
        state,
    }
}

/// Tern's node at `socket`, standing in: each run it is handed it
/// answers as running there, says [`FLOOD`] bytes of and ends with 7,
/// and anything else it refuses. What this answers yields each run it
/// was handed.
fn tern_runs(socket: &Path) -> mpsc::UnboundedReceiver<Run> {
    let listener = UnixListener::bind(socket).expect("tern's node listens");
    let (hand, handed) = mpsc::unbounded_channel();
    tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            let hand = hand.clone();
            tokio::spawn(async move {
                let (reading, mut writing) = stream.into_split();
                let mut lines = BufReader::new(reading).lines();
                let Ok(Some(line)) = lines.next_line().await else {
                    return;
                };
                let Ok(Request::Run(run)) = serde_json::from_str(&line) else {
                    let refused: Reply = Err("it starts nothing".to_owned());
                    let _ = write(&mut writing, &refused).await;
                    return;
                };
                let _ = hand.send(run);
                let running: Reply = Ok(Response::Running {
                    machine: "tern".to_owned(),
                });
                let piece = Ran::Out(STANDARD.encode(vec![b'x'; PIECE]));
                if write(&mut writing, &running).await.is_err() {
                    return;
                }
                for _ in 0..FLOOD / PIECE {
                    if write(&mut writing, &piece).await.is_err() {
                        return;
                    }
                }
                let _ = write(&mut writing, &Ran::Exited(7)).await;
            });
        }
    });
    handed
}

/// Joins skiff and tern by one link, both its ends real. Skiff's is
/// the end of a link tern dialled, which tern's key proved and which
/// carries what skiff's node, at `skiff`, asks of tern. Tern's is as
/// its node's own dial of a line of its SSH file makes it: it hands
/// what it lets to the node at `tern`, and keeps in `shares` what the
/// machine that made tern said.
fn linked(skiff: (&Memory, &Path, &Path), tern: &Path, shares: Places) {
    let (near, far) = tokio::io::duplex(1 << 16);
    let starting = |node: &Path, held: &Path, asking| Starting {
        guarded: Guarded::of(&[]).into(),
        sources: Some(facts::Sources::declaring(
            node.with_file_name("declared.json"),
        )),
        node: node.to_owned(),
        held: held.to_owned(),
        asking,
        parked: inboxes(node).with_file_name("parked"),
        steers: inboxes(node),
        health: None,
        measure: None,
        lender: None,
        gates: None,
        relays: false,
        shown: None,
    };
    let member = |machine: &str| Realm {
        name: "work".to_owned(),
        machine: machine.to_owned(),
    };
    let (store, node, held) = skiff;
    let (store, dialled) = (store.clone(), starting(node, held, Some(Asking::Dialled)));
    let keyed = Proven {
        by: member("skiff"),
        far: "tern".to_owned(),
    };
    tokio::spawn(async move {
        // The test judges the link by what crosses it.
        let _ = link::run(store, &keyed, piped(near), None, Some(dialled)).await;
    });
    let (dialling, realm) = (
        starting(tern, &tern.with_file_name("held"), None),
        member("tern"),
    );
    tokio::spawn(async move {
        let line = Connection {
            named: Some(Arc::default()),
            ..piped(far)
        };
        let _ = link::run(
            Memory::default(),
            &realm,
            line,
            Some(shares),
            Some(dialling),
        )
        .await;
    });
}

/// Skiff as an agents' machine's node judges and answers, its record of
/// runs and what it declares beside `socket`: its sessions run as an
/// account of their own, it keeps kestrel as the machine that made it, and
/// the one session in the hold this process runs below, which it
/// started in the agent fence, says it works on [`QUEST`]. Its own
/// socket takes each client there as a node's does.
fn skiff_given_a_session(dir: &Path, socket: &Path, store: &Memory) -> Shared<Memory> {
    let places = shares_of_a_machine(socket, "tern");
    let given = Given {
        state: places.state.clone(),
        sharing: Some(places),
        declared: socket.with_file_name("declared.json"),
        runs: runs_of(socket),
        ..worker_within(dir, Some(P4242))
    };
    // As a node makes it, whatever this run's mask leaves a new folder.
    fs::set_permissions(&given.held, fs::Permissions::from_mode(0o700))
        .expect("the folder of holds is the node's alone");
    let mut session = presence("01b2", "7WRKR1");
    // Its owner is the program hold `5e551011` keeps.
    session["owner"] = json!({"pid": P4242});
    store.start_here("01b2", session, true);
    let membership = Realm {
        name: "work".to_owned(),
        machine: "skiff".to_owned(),
    };
    let (to_dial, _) = mpsc::unbounded_channel();
    let hello = (membership.hello(), socket.to_owned());
    let (mut skiff, _) = Shared::of(store.clone(), hello, given, to_dial);
    skiff.starts_apart = true;
    hold::say_fenced(&skiff.held, "5e551011", crate::declared::Kind::Fence).expect("said fenced");
    skiff.read_sessions();
    let listener = UnixListener::bind(socket).expect("skiff's node listens");
    // Its own socket is opened by the end of its link with tern alone.
    let node = carried::ends_link(&skiff, "tern");
    tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            tokio::spawn(serve(stream, node.clone()));
        }
    });
    skiff
}

/// What skiff's session is answered the run of `command` on tern, asked of
/// `machine`'s worker socket again until its node takes it, since nothing
/// tells a test when a link carries what a node asks: how many bytes the
/// run said on its output, and how it ended. The session asks on the case's
/// own runtime, whose clock is paused: the wait from one ask to the next
/// passes no time of the wall's, and the clock moves only once nothing here
/// has work left.
async fn session_runs(machine: &Shared<Memory>, command: &[&str]) -> (usize, Value) {
    let asked = format!("{}\n", json!({"Run": {"on": "tern", "command": command}}));
    let began = tokio::time::Instant::now();
    let mut session: OwnEnd = loop {
        let mut session = OwnEnd::new(served(machine, &Holdings::default()));
        let asking = session.get_mut().write_all(asked.as_bytes());
        asking.await.expect("the seat asks");
        let said = said_next(&mut session).await;
        if said == json!({"Ok": {"Running": {"machine": "tern"}}}) {
            break session;
        }
        assert!(
            began.elapsed() < PATIENCE,
            "skiff's node never took the run: {said}"
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    };
    let mut out = 0;
    loop {
        let said = said_next(&mut session).await;
        match said["Out"].as_str() {
            Some(piece) => out += run::bytes(piece).expect("base64").len(),
            None => return (out, said),
        }
    }
}

/// The next line skiff's node says to its `session`.
async fn said_next(session: &mut OwnEnd) -> Value {
    let mut line = String::new();
    let read = session.read_line(&mut line).await;
    read.expect("the node answers, or hangs up");
    serde_json::from_str(&line).expect("a line of JSON")
}

// Joel, 5 December 2026 (b4b38cff): "a mycelial network that is self
// supporting and growing". Each of two rooms could run a command for
// the other (#1168, #1222) and no seat could ask one, so the run was
// live for no cell it is for (KP0L6A 13322842). A seat asks its own
// node's worker socket, and the run goes to its end on the room
// beside: here from the room that was dialled, the half that a run
// could not cross from until #1222, with a flood coming back. Its
// clock is paused and all of it runs on the one runtime, so the bound
// on the run counts only time in which nothing here had work left: a
// machine that is slow fails nothing, and a run that stops fails at
// once.
#[tokio::test(start_paused = true)]
async fn a_machines_session_runs_a_command_to_its_end_on_the_worker_machine_that_dialled_its_own() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = dir.path().join("skiff").join("work.sock");
    let tern = dir.path().join("tern").join("work.sock");
    declares_a_machine(&skiff);
    declares_a_machine(&tern);
    let store = Memory::default();
    let machine = skiff_given_a_session(dir.path(), &skiff, &store);
    let mut handed = tern_runs(&tern);
    linked(
        (&store, &skiff, &machine.held),
        &tern,
        shares_of_a_machine(&tern, "skiff"),
    );
    let before = crate::lines::said().len();
    let ran = session_runs(&machine, &["flood", "4 MiB"]);
    let (out, ended) = tokio::time::timeout(PATIENCE, ran)
        .await
        .expect("the run ends in time");
    assert_eq!(out, FLOOD, "all the run said comes back to the seat");
    assert_eq!(ended, json!({"Exited": 7}), "and its exit code is its own");
    let run = handed.try_recv().expect("tern's node is handed the run");
    assert_eq!(run.command, ["flood", "4 MiB"], "as the seat asked it");
    assert_eq!(
        (
            run.from.as_deref(),
            run.quest.as_deref(),
            run.by,
            run.proven
        ),
        (
            Some("skiff"),
            Some(QUEST),
            Some(By::Agent(crate::declared::Kind::Strict)),
            true
        ),
        "from skiff, for its seat's quest, strictly fenced, as a run tern's end let: {run:?}"
    );
    assert!(handed.try_recv().is_err(), "and no other");
    let kept = fs::read_to_string(runs_of(&skiff).journal).expect("skiff's record of runs");
    let begun = (kept.lines())
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .find(|line| line["on"] == json!("tern"))
        .expect("skiff's node keeps the run it asked of tern");
    assert_eq!(
        (&begun["sessions"], &begun["quest"]),
        (&json!(["01b2"]), &json!(QUEST)),
        "as its seat's, for the quest its presence names: {begun}"
    );
    let let_in = format!(
        "run: let skiff, a sibling room, run for {QUEST}, which the machine that made tern \
         said it was given"
    );
    assert!(
        (crate::lines::said()[before..].iter()).any(|line| line.contains(&let_in)),
        "tern's end says it let the run, for which room and quest"
    );
}
