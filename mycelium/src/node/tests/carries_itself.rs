//! A carry an agents' machine's session asks of itself, of its own node's
//! worker socket: the session the kernel names is told to carry its work
//! and end, kept as carried by itself, only to a machine the machine that
//! made its own said was given its quest, one such carry at a time,
//! and its cell hears from its node how a carry that failed ended.

use super::super::worker::Holdings;
use super::super::worker::tests::reads::{client_of, client_with};
use super::super::worker::tests::{Client, presence, worker_within};
use super::run_whole::{QUEST, declares_a_machine, shares_of_a_machine};
use super::*;

/// Why skiff's session carries itself.
const WHY: &str = "skiff is short of memory";

/// Skiff with its session present as an agents' machine's node keeps one:
/// the session's connection to the worker socket presented it, so the node
/// wrote its presence itself, its own process the owner.
pub(super) struct PlayedSession {
    node: Shared<Memory>,
    /// The presences its worker socket keeps, by connection.
    holdings: Holdings,
    /// The session's own connection, held open as its pi holds it.
    _session: Client,
}

impl std::ops::Deref for PlayedSession {
    type Target = Shared<Memory>;

    fn deref(&self) -> &Shared<Memory> {
        &self.node
    }
}

/// [`skiff_worker_machine`], with one session present through its worker
/// socket from this process, which runs below the hold its node
/// started in the agent fence. No machine beside it has a link here.
pub(super) async fn skiff_given_a_session_alone(dir: &Path, store: &Memory) -> PlayedSession {
    let node = skiff_worker_machine(dir, store);
    let holdings = Holdings::default();
    let (session, said) = presents(&node, &holdings, ("01b2", "7WRKR1")).await;
    assert_eq!(
        said,
        json!({"Ok": "Present"}),
        "its node keeps its presence"
    );
    node.read_sessions();
    PlayedSession {
        node,
        holdings,
        _session: session,
    }
}

/// Skiff as an agents' machine's node judges and answers, all it keeps in
/// `dir`: its sessions run as an account of their own, it keeps kestrel as
/// the machine that made it, which said tern was given [`QUEST`], and it
/// started in the agent fence the hold this process runs below. It serves
/// no quests' record, as an agents' machine's node is started serving none,
/// so none gainsays it. Tern and heron each stand in its realm as a machine
/// like it, a worker by its link here, that says it takes carries and that
/// a carried session starts there, as a machine made to take them says.
pub(super) fn skiff_worker_machine(dir: &Path, store: &Memory) -> Shared<Memory> {
    let socket = dir.join("work.sock");
    declares_a_machine(&socket);
    let within = worker_within(dir, Some(P4242));
    let given = Given {
        held: within.held,
        processes: within.processes,
        worker: within.worker,
        serves: BTreeMap::new(),
        ..given_beside(&socket, None, Some(shares_of_a_machine(&socket, "tern")))
    };
    // As a node makes it, whatever this run's mask leaves a new folder.
    fs::set_permissions(&given.held, fs::Permissions::from_mode(0o700))
        .expect("the folder of holds is the node's alone");
    let said = crate::declared::read(&socket.with_file_name("declared.json"));
    let mut said = serde_json::to_value(said.expect("it declares")).expect("written");
    said["starts_carried"] = json!(true);
    said["takes_carries"] = json!(true);
    for beside in ["tern", "heron"] {
        let made = facts::Machine {
            declared: Some(serde_json::from_value(said.clone()).expect("read again")),
            ..facts::measure(beside, &facts::Sources::nowhere())
        };
        store.put_machine(&made).expect("what it said is kept");
        store.mark_worker(beside, true);
    }
    let membership = Realm {
        name: "work".to_owned(),
        machine: "skiff".to_owned(),
    };
    let (to_dial, _) = mpsc::unbounded_channel();
    let (mut node, _) = Shared::of(store.clone(), (membership.hello(), socket), given, to_dial);
    node.starts_apart = true;
    hold::say_fenced(&node.held, "5e551011", crate::declared::Kind::Fence).expect("said fenced");
    node.read_sessions();
    node
}

/// What skiff's session is answered `asked`, the first ask of a connection
/// of its own to `here`'s worker socket.
pub(super) async fn asks(here: &PlayedSession, asked: Value) -> Value {
    asks_among(&here.node, &here.holdings, asked).await
}

/// A connection to `machine`'s worker socket, kept among `holdings`, on
/// which the session `id` that answers to `address` is presented as
/// a session's pi presents it, and what it is answered. The kernel names
/// this process at its other end.
async fn presents(
    machine: &Shared<Memory>,
    holdings: &Holdings,
    (id, address): (&'static str, &'static str),
) -> (Client, Value) {
    let (machine, holdings) = (machine.clone(), holdings.clone());
    tokio::task::spawn_blocking(move || {
        let mut session = client_with(&machine, &holdings);
        let mut says = presence(id, address);
        // As a room's seat said of itself on 8 December 2026: none.
        says["fence"] = json!("none");
        let said = session.ask(&json!({"Presence": {"presence": says}}));
        (session, said)
    })
    .await
    .expect("it presents")
}

/// What `asked` is answered as the first ask of a connection of its
/// own to `machine`'s worker socket, kept among `holdings`.
async fn asks_among(machine: &Shared<Memory>, holdings: &Holdings, asked: Value) -> Value {
    let (machine, holdings) = (machine.clone(), holdings.clone());
    tokio::task::spawn_blocking(move || client_with(&machine, &holdings).ask(&asked))
        .await
        .expect("it asks")
}

/// Says, in `dir`'s stand-in for `/proc`, that this process runs
/// below `program` from now on.
fn runs_below(dir: &Path, program: u32) {
    let own = dir.join("proc").join(std::process::id().to_string());
    let parent = crate::stand_in::stands_in(program);
    fs::write(own.join("status"), format!("Name:\tpi\nPPid:\t{parent}\n"))
        .expect("its status is written");
}

/// The carry of itself skiff's session asks, to the machine `to`.
pub(super) fn carry_to(to: &str) -> Value {
    json!({"CarryOwn": {"quest": QUEST, "to": to, "why": WHY}})
}

/// Each steer in the inbox of skiff's session, all `dir` holds of them.
pub(super) fn told_its_session(dir: &Path) -> Vec<Value> {
    let Ok(inbox) = fs::read_dir(dir.join("steer").join("7WRKR1")) else {
        return Vec::new();
    };
    inbox
        .filter_map(|one| fs::read(one.ok()?.path()).ok())
        .map(|steer| serde_json::from_slice(&steer).expect("a steer is JSON"))
        .collect()
}

/// Each finding skiff's node said, as the store holds them.
fn found(store: &Memory) -> Vec<Message> {
    store
        .message_ids(0)
        .iter()
        .filter_map(|id| store.message(id))
        .filter_map(|body| mesh::message(&body))
        .collect()
}

// Until 7 December 2026 a seat on a room could ask its
// node for a run and a lane on the room beside it, and not to be
// carried there itself: `mycelium carry --itself` asks the node's own
// socket and opens its state, and a room's session has neither. It
// asks its own node's worker socket, and the node tells it to carry
// its work and end as it tells a session at home.
#[tokio::test]
async fn a_machines_session_asks_its_own_node_to_carry_it_to_the_worker_machine_beside() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let node = weighed::skiff_given_a_session(dir.path(), &store).await;
    let before = crate::lines::said().len();
    let said = asks(&node, carry_to("tern")).await;
    assert_eq!(
        said,
        json!({"Ok": {"Carrying": {"quest": QUEST, "to": "tern"}}}),
        "its node carries it on, for the quest it holds it in"
    );
    let told = told_its_session(dir.path());
    let [steer] = told.as_slice() else {
        panic!("its seat is told once: {told:?}");
    };
    assert_eq!(
        (
            &steer["act"],
            &steer["to"],
            &steer["why"],
            &steer["by"],
            &steer["from"]
        ),
        (
            &json!("ordered-carry"),
            &json!("tern"),
            &json!(WHY),
            &json!("7WRKR1"),
            &json!("7WRKR1")
        ),
        "told as a carry ordered by itself, whatever it said of who asks: {steer}"
    );
    let kept = fs::read_to_string(dir.path().join("carries.jsonl")).expect("the carry is kept");
    let line: Value = serde_json::from_str(kept.trim_end()).expect("one JSON line");
    assert_eq!(
        (
            &line["by"],
            &line["asker"],
            &line["itself"],
            &line["quest"],
            &line["from"],
            &line["to"]
        ),
        (
            &json!("7WRKR1"),
            &json!("01b2"),
            &json!(true),
            &json!(QUEST),
            &json!("skiff"),
            &json!("tern")
        ),
        "kept as carried by itself, the session the kernel named: {line}"
    );
    let asked = format!("7WRKR1 in 5e551011 asks its own carry to tern for {QUEST}");
    assert!(
        crate::lines::said()[before..].contains(&asked),
        "and its node's log says who asked, where to and for which quest"
    );
    node.stopped
        .store(true, std::sync::atomic::Ordering::Relaxed);
}

// Until 8 December 2026 the node told a seat to carry itself and end
// without weighing the taints of the room it named. The start that
// brings a seat back tolerates no taint, and placement refuses a
// machine carrying one of effect `never` whoever names it, so that
// start was refused once the seat had ended on skiff, and it started
// nowhere. Read from the code that day, while the room a carry was to
// be tried on still declared such a taint; no seat was lost to it.
#[tokio::test]
async fn a_session_isnt_told_to_end_for_a_machine_whose_taint_refuses_its_arrival() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let node = weighed::skiff_given_a_session(dir.path(), &store).await;
    let mut tern = node
        .others()
        .into_iter()
        .find(|one| one.name == "tern")
        .expect("tern stands in skiff's realm");
    tern.declared.as_mut().expect("it declares").taints = vec![crate::declared::Taint {
        key: "stepping".to_owned(),
        effect: crate::declared::Effect::Never,
        why: "not yet keyed".to_owned(),
    }];
    store.put_machine(&tern).expect("what it said is kept");
    let said = asks(&node, carry_to("tern")).await;
    // Stopped before anything is weighed: a carry wrongly told is
    // carried on in the background for up to an hour, and a failed
    // assertion would wait on it.
    node.stopped
        .store(true, std::sync::atomic::Ordering::Relaxed);
    assert_eq!(
        said,
        json!({"Err": "7WRKR1 isn't carried to tern, as the start that brings it back there \
                       would be refused: tern refuses: \"not yet keyed\"; 7WRKR1 was told \
                       nothing and this node kept nothing of its carry, so it can be asked \
                       again once tern carries no taint that refuses it"}),
        "refused in one line that names why the room would refuse its start"
    );
    assert_eq!(
        told_its_session(dir.path()),
        Vec::<Value>::new(),
        "its seat is told nothing, so it stays on skiff"
    );
    assert!(
        !dir.path().join("carries.jsonl").exists(),
        "and nothing refused is kept as carried"
    );
}

// Until 8 December 2026 no seat on a room could carry itself. A
// room's node keeps each seat's presence itself and names its own
// process as the owner, so it could prove no process the seat's own
// and refused every such carry: "who owns ... can't be proved here,
// so the fence it runs in can't be told". The first carry tried from
// one room to the room beside it was refused so that day; nothing
// had ended. The tests here had laid the seat's presence with a pi
// as its owner, which no room's node writes. The seat is proved by
// the hold the process that presented it runs in, and carried in
// the fence its node said it started that hold in, whatever fence
// its presence says.
#[tokio::test]
async fn a_session_its_node_keeps_the_presence_of_is_carried_in_its_holds_fence() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let node = weighed::skiff_given_a_session(dir.path(), &store).await;
    let kept = (store.presences().into_iter())
        .find(|one| one.session == "01b2")
        .expect("the seat's presence is kept");
    assert_eq!(
        (&kept.body["owner"]["pid"], &kept.body["fence"]),
        (&json!(std::process::id()), &json!("none")),
        "its node wrote it, its own process the owner, with the fence the seat said"
    );
    let said = asks(&node, carry_to("tern")).await;
    // Stopped before anything is weighed: the carry told is carried
    // on in the background, and a failed assertion would wait on it.
    node.stopped
        .store(true, std::sync::atomic::Ordering::Relaxed);
    assert_eq!(
        said,
        json!({"Ok": {"Carrying": {"quest": QUEST, "to": "tern"}}}),
        "its node carries it on"
    );
    let kept = fs::read_to_string(dir.path().join("carries.jsonl")).expect("the carry is kept");
    let line: Value = serde_json::from_str(kept.trim_end()).expect("one JSON line");
    assert_eq!(
        (&line["asker"], &line["fence"]),
        (&json!("01b2"), &json!("fence")),
        "in the fence its node started its hold in, though it says none: {line}"
    );
}

// KP0L6A (afd11765), 8 December 2026: a seat is the session its
// node took from a process in its hold, and no other process is
// carried as it. One the kernel puts in another hold can't present
// that seat's session, and the carry it asks finds no seat in the
// hold it runs in.
#[tokio::test]
async fn a_process_in_another_hold_isnt_carried_as_a_session_it_claims() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let node = skiff_worker_machine(dir.path(), &store);
    let holdings = Holdings::default();
    let (_session, said) = presents(&node, &holdings, ("01b2", "7WRKR1")).await;
    assert_eq!(said, json!({"Ok": "Present"}), "the seat is present");
    node.read_sessions();
    // This process runs below the other hold's program from here on,
    // a hold its node started in the agent fence too.
    runs_below(dir.path(), P4343);
    hold::say_fenced(&node.held, "b0b0d1ce", crate::declared::Kind::Fence).expect("said fenced");
    let (_claims, said) = presents(&node, &holdings, ("01b2", "7WRKR1")).await;
    assert!(
        (said["Err"].as_str()).is_some_and(|why| why.contains("so a worker can't be it")),
        "it can't present the seat's session: {said}"
    );
    node.read_sessions();
    let said = asks_among(&node, &holdings, carry_to("tern")).await;
    node.stopped
        .store(true, std::sync::atomic::Ordering::Relaxed);
    assert_eq!(
        said,
        json!({"Err": "no session is listed in b0b0d1ce, so no seat is there to carry"}),
        "the carry it asks finds no seat in its own hold"
    );
    assert_eq!(
        told_its_session(dir.path()),
        Vec::<Value>::new(),
        "the seat it claimed is told nothing"
    );
    assert!(
        !dir.path().join("carries.jsonl").exists(),
        "and no carry is kept"
    );
}

// A presence proves nothing by the owner or the hold it names. One
// that stands in the node's store naming this node's own process as
// its owner, as an agents' machine's node writes of a session it keeps, and
// the hold the asking process runs in, is no session of that hold: the node
// never took it through its worker socket.
#[tokio::test]
async fn a_session_its_node_never_took_from_a_hold_isnt_carried_as_its_own() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let node = skiff_worker_machine(dir.path(), &store);
    let mut forged = presence("01b2", "7WRKR1");
    // When this process started, as its stand-in for `/proc` says.
    forged["owner"] = json!({"pid": std::process::id(), "startTicks": 500});
    forged["wake"] = json!(hold::wake(&node.held, "5e551011"));
    forged["fence"] = json!("none");
    store.start_here("01b2", forged, true);
    node.read_sessions();
    let said = asks_among(&node, &Holdings::default(), carry_to("tern")).await;
    node.stopped
        .store(true, std::sync::atomic::Ordering::Relaxed);
    assert_eq!(
        said,
        json!({"Err": "who owns 01b2 can't be proved here, so the fence it runs in can't be \
                       told"}),
        "refused in one line, as no owner is proved"
    );
    assert_eq!(
        told_its_session(dir.path()),
        Vec::<Value>::new(),
        "it is told nothing"
    );
    assert!(
        !dir.path().join("carries.jsonl").exists(),
        "and no carry is kept"
    );
}

/// The session `id` as skiff's node lists it.
pub(super) fn listed(machine: &Shared<Memory>, id: &str) -> Session {
    let mut sessions = machine.lock().state.sessions().into_iter();
    sessions
        .find(|one| one.id == id)
        .expect("its node lists it")
}

/// The fence skiff's node carries `id`, standing as `address`, in as
/// the session of a hold started in `started`, saying `fence` if any.
async fn sessions_fence(
    (machine, store): (&Shared<Memory>, &Memory),
    (id, address): (&str, &str),
    (started, fence): (crate::declared::Kind, Option<Value>),
) -> Option<crate::declared::Kind> {
    let mut says = presence(id, address);
    if let Some(fence) = fence {
        says["fence"] = fence;
    }
    store.start_here(id, says, true);
    machine.read_sessions();
    let session = ForWhom::AHold(None, started);
    let leaving = listed(machine, id);
    let judged = machine.fence_carried_in(&leaving, session, address).await;
    judged.expect("its fence is judged").0
}

// Our round on the change that proved a seat by its hold (000102):
// the judging of a seat's fence took one it says that this build
// can't read as no claim, the fence its hold started in. The worker
// socket says such a hold strict before; this holds the judging.
#[tokio::test]
async fn a_session_saying_a_fence_this_build_cant_read_is_carried_strict() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_worker_machine(dir.path(), &store);
    for unread in [json!("tighter"), json!(3), json!({"kind": "strict"})] {
        let says = (crate::declared::Kind::Fence, Some(unread.clone()));
        assert_eq!(
            sessions_fence((&machine, &store), ("01b2", "7WRKR1"), says).await,
            Some(crate::declared::Kind::Strict),
            "{unread} is read as strict"
        );
    }
}

// The same round: the proof compared two things that may each be
// nothing said, the wake of the hold a connection presented the
// session from and the wake of the hold asked for, which has no
// name to compare where the folder of holds is named in no UTF-8.
// So a session its node never took was proved such a hold's seat.
#[cfg(target_os = "linux")] // A Mac's disk refuses such a name.
#[tokio::test]
async fn a_hold_whose_wake_cant_be_said_proves_no_session() {
    use std::os::unix::ffi::OsStrExt as _;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let mut node = skiff_worker_machine(dir.path(), &store);
    let odd = dir.path().join(std::ffi::OsStr::from_bytes(b"held\xff"));
    fs::rename(&node.held, &odd).expect("its folder of holds is named in no UTF-8");
    node.held = odd;
    let mut forged = presence("01b2", "7WRKR1");
    // When this process started, as its stand-in for `/proc` says.
    forged["owner"] = json!({"pid": std::process::id(), "startTicks": 500});
    forged["wake"] = json!("/nowhere/held/5e551011.wake");
    forged["fence"] = json!("none");
    store.start_here("01b2", forged, true);
    node.read_sessions();
    let said = asks_among(&node, &Holdings::default(), carry_to("tern")).await;
    node.stopped
        .store(true, std::sync::atomic::Ordering::Relaxed);
    assert_eq!(
        said,
        json!({"Err": "the folder this node keeps its holds in has a name that is no UTF-8, \
                       so no seat here can be proved by its hold and 01b2 isn't carried"}),
        "refused, as nothing proves it that hold's seat"
    );
    assert_eq!(
        (
            told_its_session(dir.path()),
            dir.path().join("carries.jsonl").exists()
        ),
        (Vec::<Value>::new(), false),
        "it is told nothing, and no carry is kept"
    );
}

// The same round: the node's word of a hold's fence is read as the carry
// is asked and again once its turn comes. That second reading took any
// fence, so a hold said strict meanwhile was carried on; it said nothing
// of why it failed; and it told a hold with no word left that its fence
// can't be read. Asked of that reading itself, so nothing waits its turn.
#[tokio::test]
async fn a_hold_said_strict_or_no_longer_said_or_unread_at_its_carrys_turn_is_refused() {
    use super::super::worker::carry::fence_proved_at_its_turn as fence_proved;
    use crate::declared::Kind;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let here = weighed::skiff_given_a_session(dir.path(), &store).await;
    let session = ("5e551011", "01b2");
    let fenced = fence_proved(&here.node, &here.holdings, session);
    hold::say_fenced(&here.held, "5e551011", Kind::Strict).expect("said strict");
    let strict = fence_proved(&here.node, &here.holdings, session);
    fs::remove_file(hold::fenced(&here.held, "5e551011")).expect("its word is gone");
    let unsaid = fence_proved(&here.node, &here.holdings, session);
    let before = crate::lines::said().len();
    fs::set_permissions(&here.held, fs::Permissions::from_mode(0o777))
        .expect("opened to every account");
    let unread = fence_proved(&here.node, &here.holdings, session);
    let why = "the fence this node started 5e551011 in can't be read as its seat's carry is \
               asked: ";
    let lines = crate::lines::said();
    let logged = lines[before..].iter().any(|line| line.contains(why));
    let asks_none = |why: &str| -> Result<Kind, String> {
        Err(format!(
            "{why}, so 5e551011's seat asks no carry of itself here: only a hold its node \
             says it started looser than strict asks one of the worker socket"
        ))
    };
    let unread_said = "the fence this node started 5e551011 in can't be read now, as this \
                       node's log says why, so its seat isn't carried";
    assert_eq!(
        (fenced, strict, unsaid, unread, logged),
        (
            Ok(Kind::Fence),
            asks_none("this node says 5e551011 runs strictly fenced"),
            asks_none("this node says no fence of 5e551011 by now"),
            Err(unread_said.to_owned()),
            true
        ),
        "a hold still said fenced is proved; said strict, no longer said or unread, it \
         is refused in words true of each, and the log says why it was unread: {lines:?}"
    );
}

// What already held, which our round on the change that proved a seat by
// its hold (000102) found untested: a seat is carried in the fence its
// hold was started in, never looser than it says or was seen in.
#[tokio::test]
async fn a_sessions_fence_is_its_holds_and_no_looser_than_it_says_or_was_seen_in() {
    use crate::declared::Kind;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let node = skiff_worker_machine(dir.path(), &store);
    let skiff = (&node, &store);
    let session = ("01b2", "7WRKR1");
    let rows = [
        // One that says no fence, or one of null, which claims none,
        // is carried as its hold started: in the agent fence or none.
        (Kind::Fence, None, Kind::Fence),
        (Kind::None, None, Kind::None),
        (Kind::Fence, Some(json!(null)), Kind::Fence),
        // A looser one it says loosens nothing; a stricter is kept.
        (Kind::Fence, Some(json!("none")), Kind::Fence),
        (Kind::None, Some(json!("fence")), Kind::Fence),
        (Kind::Fence, Some(json!("strict")), Kind::Strict),
    ];
    for (started, says, carried) in rows {
        let shown = format!("a seat started in {started:?} saying {says:?}");
        let in_fence = sessions_fence(skiff, session, (started, says)).await;
        assert_eq!(in_fence, Some(carried), "{shown}");
    }
    let seen = BTreeMap::from([("02c3".to_owned(), Kind::Strict)]);
    assert!(node.fences.raise(&seen), "another is seen strictly fenced");
    let loose = (Kind::Fence, Some(json!("none")));
    assert_eq!(
        sessions_fence(skiff, ("02c3", "8WRKR2"), loose).await,
        Some(Kind::Strict),
        "and so is one it was seen in"
    );
}

// The security register's row on a starter read off a carry's line:
// the line took a `starter` its caller handed in with its other words
// and kept it where the node's own book named none. None hands one yet.
#[tokio::test]
async fn a_carrys_line_keeps_no_starter_its_caller_hands_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_worker_machine(dir.path(), &store);
    store.start_here("01b2", presence("01b2", "7WRKR1"), true);
    machine.read_sessions();
    let target = listed(&machine, "01b2");
    let by = ("7WRKR1", ForWhom::AHold(None, crate::declared::Kind::Fence));
    let said = json!({"act": ordered::ACT, "to": "tern", "why": WHY});
    let extra = json!({"starter": "KESTRL", "itself": true});
    let judged = machine.carry_judged_from_here(&target, "7WRKR1", &said, by, extra);
    let (_, _, kept) = judged.await.expect("the carry is judged");
    assert_eq!(
        kept["itself"],
        json!(true),
        "its caller's other words are kept"
    );
    assert_eq!(
        kept.get("starter"),
        None,
        "but no starter its book doesn't name"
    );
}

// A session's start on the machine beside is let by that machine's
// own end, on its maker's word or on skiff's own. A carry that can go
// on neither is refused here, before the session is told and ends:
// it would have ended on skiff and started nowhere.
#[tokio::test]
async fn a_sessions_own_carry_that_goes_on_no_word_is_refused_before_its_session_is_told() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let here = weighed::skiff_given_a_session(dir.path(), &store).await;
    let ask = |quest: &str, to: &str, why: &str| {
        asks(
            &here,
            json!({"CarryOwn": {"quest": quest, "to": to, "why": why}}),
        )
    };
    let other = "QEST-20261115-HARBOR";
    let long = "y".repeat(1025);
    for (quest, to, why, refused) in [
        // Heron is in reach, and nothing here shows the quest its realm's.
        (QUEST, "heron", WHY, "nothing shows its words may leave"),
        // Kestrel made skiff, and is no worker machine beside it.
        (QUEST, "kestrel", WHY, "worker machine \"kestrel\" beside"),
        (QUEST, "skiff", WHY, "no worker machine \"skiff\" beside"),
        (QUEST, "../tern", WHY, "worker machine \"../tern\" beside"),
        (other, "tern", WHY, "a hypha this node doesn't hold it in"),
        (QUEST, "tern", " ", "says why in a line of 1024 bytes"),
        (
            QUEST,
            "tern",
            "one\ntwo",
            "says why in a line of 1024 bytes",
        ),
        (QUEST, "tern", &long, "says why in a line of 1024 bytes"),
    ] {
        let said = ask(quest, to, why).await;
        assert!(
            said["Err"].as_str().is_some_and(|it| it.contains(refused)),
            "{quest} to {to:?} for {} bytes is refused saying {refused:?}: {said}",
            why.len()
        );
    }
    // Nothing a session adds names another session, a fence or a folder.
    let mut named = carry_to("tern");
    named["CarryOwn"]["session"] = json!("02f9");
    let said = asks(&here, named).await;
    assert!(
        (said["Err"].as_str()).is_some_and(|it| it.contains("unknown field `session`")),
        "an ask that says more is none: {said}"
    );
    // And it opens a connection, so nothing held through one asks it.
    let door = here.node.clone();
    let said = tokio::task::spawn_blocking(move || {
        let mut session = client_of(&door);
        // Another's, as the node keeps the session's own as a session here.
        let present = session.ask(&json!({"Presence": {"presence": presence("02c3", "8WRKR2")}}));
        assert_eq!(present, json!({"Ok": "Present"}));
        session.ask(&carry_to("tern"))
    })
    .await
    .expect("the seat asks");
    assert_eq!(
        said,
        json!({"Err": "a seat's carry of itself or its share opens a connection"}),
        "asked after a presence, it is refused"
    );
    assert_eq!(
        told_its_session(dir.path()),
        [json!(null); 0],
        "no seat is told"
    );
    assert!(
        !dir.path().join("carries.jsonl").exists(),
        "and no carry is kept"
    );
}

// Only an agents' machine's session asks one of the worker socket: a hold
// its node says it started looser than strict, on a machine that keeps
// which one made it. A strict hold is told nothing of the machines here.
#[tokio::test]
async fn a_strict_hold_or_a_machine_nothing_made_asks_no_carry_of_itself() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let node = weighed::skiff_given_a_session(dir.path(), &store).await;
    let made_by = dir.path().join("places").join("state").join("made-by");
    fs::remove_file(&made_by).expect("skiff keeps no maker");
    let said = asks(&node, carry_to("tern")).await;
    assert_eq!(
        said,
        json!({"Err": "skiff keeps no machine as having made it, so it is no room and none \
                       stands beside it: 5e551011's seat asks no carry of itself here"}),
        "a machine nothing made is no room"
    );
    fs::write(&made_by, "kestrel").expect("kestrel made it again");
    hold::say_fenced(&node.held, "5e551011", crate::declared::Kind::Strict).expect("said strict");
    let said = asks(&node, carry_to("heron")).await;
    assert_eq!(
        said,
        json!({"Err": "this node says 5e551011 runs strictly fenced, so 5e551011's seat asks \
                       no carry of itself here: only a hold its node says it started looser \
                       than strict asks one of the worker socket"}),
        "a strict hold asks none, and is told nothing of heron"
    );
    assert_eq!(
        told_its_session(dir.path()),
        [json!(null); 0],
        "no seat is told"
    );
}

// A session that asks again and again would have its node carry on a carry
// for each ask, each waiting out the session's end on a thread of its own.
// Its node carries on one at a time for a hold, tells its cell how that one
// ended, and tells its session no other that minute.
#[tokio::test]
async fn a_sessions_node_carries_on_one_carry_of_it_at_a_time_and_says_how_it_ended() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let node = weighed::skiff_given_a_session(dir.path(), &store).await;
    let said = asks(&node, carry_to("tern")).await;
    assert!(said.get("Ok").is_some(), "its node carries it on: {said}");
    let again = asks(&node, carry_to("tern")).await;
    assert_eq!(
        again,
        json!({"Err": "this node still carries on the carry 5e551011's seat asked of itself \
                       before, so it asks no other until that one ends"}),
        "while that one goes on, it asks no other"
    );
    assert_eq!(told_its_session(dir.path()).len(), 1, "and is told once");

    // Its session refuses, as the harness writes it: whole, beside
    // its name, and renamed into place.
    let scratch = dir.path().join("places").join("scratch");
    let handover = through::handover(&scratch, QUEST, "skiff");
    fs::create_dir_all(&handover).expect("its handover");
    let refusal = json!({"session": "01b2", "why": "it holds a lease",
                         "at": jiff::Timestamp::now().to_string()});
    let written = handover.join("01b2.refused.json.new");
    fs::write(&written, refusal.to_string()).expect("its refusal");
    fs::rename(&written, handover.join("01b2.refused.json")).expect("put in place");
    tokio::time::timeout(PATIENCE, async {
        while found(&store).is_empty() {
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    })
    .await
    .expect("its cell is told in time");
    let told = found(&store);
    let [told] = told.as_slice() else {
        panic!("one finding: {told:?}");
    };
    assert_eq!(
        (&told.groups, told.intent),
        (
            &vec![Group::new("peer.7wrkr1").expect("a valid group")],
            Some(Intent::Finding)
        ),
        "a finding to the seat's cell, which asked it: {told:?}"
    );
    assert!(
        told.text
            .contains("7WRKR1 refused its carry: it holds a lease"),
        "saying why it went nowhere: {}",
        told.text
    );
    // The carry ended, and its session is told no other within the minute.
    node.stopped
        .store(true, std::sync::atomic::Ordering::Relaxed);
    tokio::time::timeout(PATIENCE, async {
        loop {
            let next = asks(&node, carry_to("tern")).await;
            let why = next["Err"].as_str().expect("refused in a line");
            if why.contains("told 5e551011's seat to carry itself less than a minute ago") {
                break;
            }
            assert!(why.contains("still carries on"), "refused as paced: {why}");
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .expect("its node let the carry go once it had told its cell");
    assert_eq!(told_its_session(dir.path()).len(), 1, "told once in all");
}
