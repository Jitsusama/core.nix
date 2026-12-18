//! The fence an agents' machine's lane is judged by for what its cell may
//! sense. A lane's pi runs as another account, in a process namespace of
//! its own, and the worker takes the owner out of the presence it says, so
//! no look at the machine's processes proves who owns its session.

use super::super::worker::Holdings;
use super::super::worker::tests::reads::client_with;
use super::super::worker::tests::{Client, presence, worker_within};
use super::*;
use crate::declared::Kind;
use crate::sense::Open;

/// A unit skiff's table opens to every cell.
const TERN: &str = "changes/git.example/jsama/tern/12";

/// A unit skiff's table opens to a cell in no fence alone.
const OSPREY: &str = "changes/git.example/jsama/osprey/5";

/// Skiff as a node whose worker socket takes its sessions' presences,
/// all it keeps in `dir`, and the table of units it opens: tern's
/// changes to every cell, osprey's to one in no fence. It holds
/// `5e551011`, which this process runs below, and said it started that
/// hold in `started_in`. Its sessions run as an account of their own
/// where `apart`, as a room's do.
fn skiff(dir: &Path, started_in: Kind, apart: bool) -> (Shared<Memory>, Open) {
    let table = dir.join("senses.json");
    let opens = json!({
        "open": ["changes/git.example/jsama/tern"],
        "unfenced": ["changes/git.example/jsama/osprey"],
    });
    fs::write(&table, opens.to_string()).expect("the table is written");
    let mut given = worker_within(dir, Some(P4242));
    // As a node makes each, whatever this run's mask leaves it.
    for (path, mode) in [(dir, 0o700), (&given.held, 0o700), (&table, 0o600)] {
        fs::set_permissions(path, fs::Permissions::from_mode(mode)).expect("it is shut");
    }
    given.senses = Some(table.clone());
    // A build's sandbox shows root as nobody, 65534.
    given.runs.declarers = vec![0, 65534, rustix::process::geteuid().as_raw()];
    given.logs = dir.join("logs");
    given.hosts = dir.join("hosts");
    let membership = Realm {
        name: "work".to_owned(),
        machine: "skiff".to_owned(),
    };
    let (to_dial, _) = mpsc::unbounded_channel();
    let hello = (membership.hello(), dir.join("node.sock"));
    let (mut skiff, _) = Shared::of(Memory::default(), hello, given, to_dial);
    skiff.starts_apart = apart;
    // Kept under `dir`, which exists, so what a look shows can be kept.
    skiff.fences = Arc::new(fences::Seen::at(dir.join("fences.json")));
    hold::say_fenced(&skiff.held, "5e551011", started_in).expect("its node says the fence");
    let (open, why) = Open::read(Some(&table), &skiff.runs.declarers);
    assert_eq!(why, None, "the table is taken");
    (skiff, open)
}

/// The connections `skiff`'s worker socket keeps its sessions'
/// presences by, as its gathering reads them.
fn lanes_of(skiff: &Shared<Memory>) -> Holdings {
    skiff.lanes.clone()
}

/// What the lane `01b2`, the cell `7WRKR1`, says of itself as it
/// senses [`TERN`] and [`OSPREY`], naming `fence` as its own.
fn lane(fence: &str) -> Value {
    let mut says = presence("01b2", "7WRKR1");
    says["fence"] = json!(fence);
    says["wanting"] = json!([
        {"id": "sense@0", "kind": "sense", "since": "0", "said": TERN},
        {"id": "sense@1", "kind": "sense", "since": "0", "said": OSPREY},
    ]);
    says
}

/// The lane of [`lane`] presented to `skiff` through its worker
/// socket, by a process the kernel names in `5e551011`, and the
/// connection that holds its presence for as long as it is kept.
async fn presented(skiff: &Shared<Memory>, fence: &'static str) -> Client {
    presented_as(skiff, lane(fence)).await
}

/// As [`presented`], the lane saying `says` of itself.
async fn presented_as(skiff: &Shared<Memory>, says: Value) -> Client {
    let (machine, lanes) = (skiff.clone(), lanes_of(skiff));
    tokio::task::spawn_blocking(move || {
        let mut session = client_with(&machine, &lanes);
        let said = session.ask(&json!({"Presence": {"presence": says}}));
        assert_eq!(
            said,
            json!({"Ok": "Present"}),
            "its node keeps its presence"
        );
        session
    })
    .await
    .expect("it presents")
}

/// The units `skiff` holds as sensed after a gathering under `open`.
async fn sensed(skiff: &Shared<Memory>, open: &Open) -> Vec<String> {
    skiff.gather_senses_once(open).await;
    skiff.sensing.records().into_keys().collect()
}

// Where a node's sessions run as its own account, each may write what
// says its hold's fence, so that word tells nothing of a lane there:
// nothing moves on a machine that keeps no start apart.
#[tokio::test]
async fn a_hold_tells_no_lanes_fence_where_starts_are_not_kept_apart() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, open) = skiff(dir.path(), Kind::None, false);
    let _session = presented(&skiff, "none").await;
    assert_eq!(
        sensed(&skiff, &open).await,
        [format!("wanted:{TERN}")],
        "it senses what is open to every cell, and nothing open to the unfenced alone"
    );
}

// A session may switch its fence on after its pi began, in a hold its
// node started looser: what its presence says holds it, and the node
// says strict of its hold from then on.
#[tokio::test]
async fn a_lane_that_says_it_runs_strict_senses_as_a_strict_cell() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, open) = skiff(dir.path(), Kind::None, true);
    let _session = presented(&skiff, "strict").await;
    assert_eq!(
        sensed(&skiff, &open).await,
        [format!("wanted:{TERN}")],
        "it senses what is open to every cell alone"
    );
    assert_eq!(
        hold::fenced_in(&skiff.held, "5e551011"),
        Some(Kind::Strict),
        "and its node says strict of its hold"
    );
}

// A presence may name another's session. While two that say a want
// name one, the look tells no cell's fence, and no hold may tell the
// second the fence of the first's: each senses what is open to every
// cell alone.
#[tokio::test]
async fn a_hold_tells_no_fence_while_two_presences_name_one_session() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, open) = skiff(dir.path(), Kind::None, true);
    let _session = presented(&skiff, "none").await;
    let mut second = lane("none");
    second["addresses"] = json!(["8SCND1"]);
    skiff.store.start_here("02c3", second, true);
    assert_eq!(
        sensed(&skiff, &open).await,
        [format!("wanted:{TERN}")],
        "neither senses what is open to the unfenced alone"
    );
}

// Council 000044 (F1, F10, F14), 11 December 2026: the two were
// counted among the presences that say a want, so one that named a
// lane which said none was told that lane's hold's fence, and sensed
// what the hold's own seat may.
#[tokio::test]
async fn a_presence_naming_a_lane_that_says_no_want_is_told_no_fence_by_that_lanes_hold() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, open) = skiff(dir.path(), Kind::None, true);
    let mut quiet = lane("none");
    quiet["wanting"] = json!([]);
    let _session = presented_as(&skiff, quiet).await;
    let mut second = lane("none");
    second["addresses"] = json!(["8SCND1"]);
    skiff.store.start_here("02c3", second, true);
    assert_eq!(
        sensed(&skiff, &open).await,
        [format!("wanted:{TERN}")],
        "the second senses what is open to every cell alone"
    );
}

// A session two presences name is told by no hold, and that holds no
// other back: a lane one presence names is told by its own hold all
// the same, where until the change after 11 December 2026 one
// session named twice left every lane of the machine untold.
#[tokio::test]
async fn a_lane_one_presence_names_is_told_by_its_hold_while_another_is_named_twice() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, open) = skiff(dir.path(), Kind::None, true);
    let _session = presented(&skiff, "none").await;
    for (file, address) in [("03d4", "9THRD1"), ("04e5", "9FRTH1")] {
        let mut says = lane("none");
        says["session"] = json!("03d4");
        says["addresses"] = json!([address]);
        skiff.store.start_here(file, says, true);
    }
    assert_eq!(
        sensed(&skiff, &open).await,
        [format!("wanted:{OSPREY}"), format!("wanted:{TERN}")],
        "the lane senses what its hold's fence opens"
    );
}

// A node that starts again finds each lane's presence as the node
// before it kept it, of a process that ended, so it reads as a
// session that runs nothing: none of its senses is gathered until
// a process in its hold presents it anew, and from the gathering
// after that its hold tells its fence.
#[tokio::test]
async fn a_lane_kept_by_a_node_that_ended_senses_nothing_until_its_process_presents_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, open) = skiff(dir.path(), Kind::None, true);
    skiff.store.start_here("01b2", lane("none"), false);
    assert_eq!(
        sensed(&skiff, &open).await,
        Vec::<String>::new(),
        "no sense of a presence whose process ended is taken or refused"
    );
    let _session = presented(&skiff, "none").await;
    assert_eq!(
        sensed(&skiff, &open).await,
        [format!("wanted:{OSPREY}"), format!("wanted:{TERN}")],
        "and what its hold's fence opens once its presence is held again"
    );
}

// A parked lane's presence stands, and a node takes one up again by
// its own mark, but a parked session runs nothing, so none of its
// senses is gathered whatever holds its presence.
#[tokio::test]
async fn a_parked_lane_senses_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, open) = skiff(dir.path(), Kind::None, true);
    let mut parked = lane("none");
    parked["state"] = json!("parked");
    skiff.store.start_here("01b2", parked, true);
    assert_eq!(
        sensed(&skiff, &open).await,
        Vec::<String>::new(),
        "no sense of a session that runs nothing is taken or refused"
    );
}

// The wake a presence names is a word: where the node took the
// presence from no process the kernel named in a hold, as one laid in
// its store past the worker socket, no hold tells the session's fence.
#[tokio::test]
async fn a_session_no_connection_presented_is_told_no_fence_by_the_hold_it_names() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, open) = skiff(dir.path(), Kind::None, true);
    let mut says = lane("none");
    says["wake"] = json!(hold::wake(&skiff.held, "5e551011"));
    skiff.store.start_here("01b2", says, true);
    assert_eq!(
        sensed(&skiff, &open).await,
        [format!("wanted:{TERN}")],
        "it senses what is open to every cell, and nothing open to the unfenced alone"
    );
}

// Joel, 10 December 2026: a cloud machine and one that is none are
// treated the same. Until the change of 11 December 2026 no room's
// lane was ever told its fence, so each was judged strict whatever
// its node started it in, and a lane started in no fence was refused
// what a session started so at home senses.
#[tokio::test]
async fn a_lane_in_a_hold_its_node_started_unfenced_senses_what_the_unfenced_may() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, open) = skiff(dir.path(), Kind::None, true);
    let _session = presented(&skiff, "none").await;
    assert_eq!(
        sensed(&skiff, &open).await,
        [format!("wanted:{OSPREY}"), format!("wanted:{TERN}")],
        "it senses what is open to the unfenced alone too"
    );
    assert_eq!(
        skiff.fences.strictest("01b2"),
        Ok(Kind::None),
        "and its hold's word is no fence the session was seen in"
    );
}

// The fence a lane's cell is refused by is the one its node started
// its hold in, so its maker is asked to open a unit at that fence and
// not at the strictest.
#[tokio::test]
async fn a_lane_in_a_hold_its_node_started_in_the_agent_fence_is_refused_as_fenced() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, open) = skiff(dir.path(), Kind::Fence, true);
    let _session = presented(&skiff, "none").await;
    assert_eq!(
        sensed(&skiff, &open).await,
        [format!("wanted:{TERN}")],
        "it senses what is open to every cell alone"
    );
    let refused = format!(
        "mycelium: a sense of 7WRKR1 (sense@1) isn't taken: {OSPREY} isn't open on this machine to \
         a cell that runs fenced: the fence is why, and no ask of a cell under it lifts that, nor \
         is it the person's to do by hand: tell your orchestrator, as a finding, that a cell that \
         runs fenced wants {OSPREY}"
    );
    assert!(
        crate::lines::said().contains(&refused),
        "and is refused the other as a cell in the agent fence: {:?}",
        crate::lines::said()
    );
}

// A session whose account is its own parks with its marker in that
// account, where the node doesn't read, so no park of it stood for
// the gathering, which let go of every sense it held as its program
// quit. The node marks beside the hold that it kept the presence for
// the parked hold, so a node started after it takes that presence up
// again; that mark is the node's own word of the same park, and holds
// its senses at its hold's fence.
#[tokio::test]
async fn a_lane_its_node_kept_parked_keeps_its_senses_while_its_hold_is_parked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, open) = skiff(dir.path(), Kind::None, true);
    let both = [format!("wanted:{OSPREY}"), format!("wanted:{TERN}")];
    let program = presented(&skiff, "none").await;
    assert_eq!(sensed(&skiff, &open).await, both, "running, it senses both");

    let record = skiff.held.join("5e551011.json");
    let mut hold: Value =
        serde_json::from_slice(&fs::read(&record).expect("its record")).expect("its fields");
    tokio::task::spawn_blocking(move || {
        let mut program = program;
        let mut parking = lane("none");
        parking["state"] = json!("parked");
        let said = program.ask(&json!({"Presence": {"presence": parking}}));
        assert_eq!(said, json!({"Ok": "Present"}), "it says it parks");
    })
    .await
    .expect("it parks");
    hold["parked"] = json!(true);
    hold["pid"] = json!(0);
    fs::write(&record, hold.to_string()).expect("its holder writes the park");
    let kept = skiff.held.join("5e551011.kept");
    for _ in 0..10_000 {
        skiff.lanes.let_go_ended(&skiff);
        if kept.exists() {
            break;
        }
        tokio::task::yield_now().await;
        std::thread::sleep(Duration::from_millis(1));
    }
    assert_eq!(
        fs::read_to_string(&kept)
            .expect("the node marks what it kept")
            .trim(),
        "01b2",
        "its node keeps its presence for the parked hold"
    );

    assert_eq!(
        sensed(&skiff, &open).await,
        both,
        "parked, it senses what it did at its hold's fence"
    );
    hold["parked"] = json!(false);
    hold["pid"] = json!(P4242);
    fs::write(&record, hold.to_string()).expect("its holder starts it again");
    fs::remove_file(&kept).expect("its program takes the presence over");
    assert_eq!(
        sensed(&skiff, &open).await,
        Vec::<String>::new(),
        "once the park went and no program presents it, nothing it said stands"
    );
}

/// Holds `began`, what `node` answered a start, to saying `word` as
/// the fence its hold began in, the word the node said beside the
/// hold.
fn says_the_fence(node: &Shared<Memory>, began: Result<Response, String>, word: &str) {
    let started = match began {
        Ok(Response::Started(started)) => started,
        other => panic!("wanted the start begun: {other:?}"),
    };
    let beside = hold::fenced_in(&node.held, &started.held);
    let answered = serde_json::to_value(&started).expect("an answer writes");
    assert_eq!(
        (answered.get("fence"), json!(beside)),
        (Some(&json!(word)), json!(word)),
        "wanted the answer to say `{word}`, the fence its node said beside the hold: {answered}"
    );
}

// What asks a start learned the fence its hold began in only from
// what the start declared, which a machine may tighten or refuse. The
// node that begins the hold says the fence beside it, and says the
// same word in its answer. A hold begun in no fence says `none`: an
// answer that leaves the key out is from a node before it, and never
// says no fence.
#[tokio::test]
async fn a_starts_answer_says_the_fence_its_node_said_beside_the_hold() {
    // In no fence, where sessions run as the node's own account.
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut plain, _) = skiff_apart(dir.path(), true);
    declares_agent_fence(&plain.declared, |_| {});
    plain.starts_apart = false;
    plain.launches_as = None;
    plain.launches_home = None;
    plain.held = dir.path().join("held");
    fs::create_dir(&plain.held).expect("its folder of holds");
    let unfenced = unfenced_pi(vec![Need::Machine("skiff".to_owned())], None);
    let began = plain.relayed("tern", unfenced).await;
    says_the_fence(&plain, began, "none");

    // Over a link its key proved, in the agent fence the start
    // declares; over one no key proved, strict.
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut link, fenced) = a_machine_opening_nothing(dir.path());
    link.held = dir.path().join("held");
    fs::create_dir(&link.held).expect("its folder of holds");
    for (proven, word) in [(true, "fence"), (false, "strict")] {
        let began = link.relayed_over("tern", fenced.clone(), proven).await;
        says_the_fence(&link, began, word);
    }
}
