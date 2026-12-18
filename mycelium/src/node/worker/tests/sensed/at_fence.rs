//! What a lane reads of its own cell's records by the fence the node
//! says it started the lane's hold in: those of units the table opens
//! to that fence, and where the node says strict of the hold, or no
//! fence, or runs its sessions as its own account, what every cell
//! may.

use super::*;
use crate::declared::Kind;
use crate::link::membership::{Membership as _, Realm};
use crate::node::Shared;
use crate::node::worker::socket::Answers;
use crate::node::worker::{Holdings, serve};
use crate::sense::Open;

/// A change of a repository a [`fenced_machine`]'s table opens to a
/// cell not strictly fenced.
const KESTREL: &str = "changes/git.example/jsama/kestrel/7";

/// Longer than an answer should take, so a case fails rather than
/// hangs.
const PATIENCE: Duration = Duration::from_secs(30);

/// The node of a [`worker_machine`] in `dir` whose table opens one
/// repository more, to a cell not strictly fenced, and whose sessions
/// run as an account of their own where `apart`. It holds the cell
/// `8HOME1`: in no fence by the node's look, its presence naming the
/// hold this process runs in, sensing a change open to every cell,
/// one open to the fenced and one open to the unfenced alone.
fn fenced_machine(dir: &Path, apart: bool) -> Shared<Memory> {
    let given = worker_machine(dir, Some(P4242), true);
    let opens_to = json!({
        "open": ["changes/git.example/jsama/tern", "changes/git.example/jsama/skiff"],
        "fenced": ["changes/git.example/jsama/kestrel"],
        "unfenced": ["changes/git.example/jsama/osprey"],
    });
    std::fs::write(dir.join("senses.json"), opens_to.to_string()).expect("the table is written");
    sealed(&given.held, true);
    let mut unfenced = sensing("01c3", "8HOME1", &[TERN, KESTREL, OSPREY]);
    unfenced["owner"] = json!({"pid": P5151, "startTicks": 700});
    unfenced["wake"] = json!(crate::hold::wake(&given.held, "5e551011"));
    let store = Memory::default();
    store.start_here("01c3", unfenced, true);
    runs_pi(dir, (P5151.cast_signed(), 700), "01c3");
    let skiff = Realm {
        machine: "skiff".to_owned(),
        name: "work".to_owned(),
    };
    let (dials, _) = tokio::sync::mpsc::unbounded_channel();
    let (mut machine, _) = Shared::of(store, (skiff.hello(), dir.join("node")), given, dials);
    machine.starts_apart = apart;
    machine.read_sessions();
    machine
}

/// Leaves `held`, a folder of holds, the node's account's alone to
/// write where `alone`, as a node makes it, and any account's where
/// not.
fn sealed(held: &Path, alone: bool) {
    let mode = if alone { 0o700 } else { 0o777 };
    std::fs::set_permissions(held, std::fs::Permissions::from_mode(mode))
        .expect("the folder of holds takes the mode");
}

/// A [`fenced_machine`] as a lane of it asks through its worker
/// socket, from a thread that may wait on an answer.
struct Lane {
    machine: Shared<Memory>,
    serves: tokio::runtime::Handle,
}

impl Lane {
    /// This process's end of a connection to the machine's worker
    /// socket, opened to what cells sense and served as the node
    /// serves each: the kernel names this process at its other end.
    fn asks(&self) -> Client {
        let _serving = self.serves.enter();
        let (ours, theirs) = tokio::net::UnixStream::pair().expect("a pair of sockets");
        let answers = Answers {
            uid: own_uid(),
            senses: true,
        };
        let served = serve(theirs, self.machine.clone(), answers, Holdings::default());
        self.serves.spawn(served);
        let writing = ours.into_std().expect("a plain socket");
        writing.set_nonblocking(false).expect("it waits");
        let reading = writing.try_clone().expect("the socket clones");
        let lines = std::io::BufReader::new(reading);
        Client { lines, writing }.patient(PATIENCE)
    }

    /// Has the node say `fence` of the hold this process runs in.
    fn says(&self, fence: Kind) {
        crate::hold::say_fenced(&self.machine.held, "5e551011", fence)
            .expect("the hold's fence is said");
    }

    /// What this process reads of the cell `8HOME1` after the count
    /// `after`: the sense of each record it is shown, the highest
    /// count among them, and the line that says how many wants hold a
    /// record held back from it, null where it is told of none.
    fn read(&self, after: u64) -> (Vec<String>, u64, Value) {
        let asked = json!({"Sensed": {"cell": "8HOME1", "after": after}});
        shown(&self.asks().ask(&asked))
    }
}

/// Runs `case` as a lane of a [`fenced_machine`], once that node has
/// read its table and taken what its cell senses.
async fn beside_a_fenced_machine(apart: bool, case: impl FnOnce(&Lane) + Send + 'static) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = fenced_machine(dir.path(), apart);
    let table = dir.path().join("senses.json");
    let (open, why) = Open::read(Some(&table), &[0, 65534, own_uid()]);
    assert_eq!(why, None, "the node's table is taken");
    machine.sensing.opened(&open);
    machine.gather_senses_once(&open).await;
    let serves = tokio::runtime::Handle::current();
    let lane = Lane { machine, serves };
    let ran = tokio::task::spawn_blocking(move || case(&lane));
    ran.await.expect("the worker's side ran");
}

/// `answer` as [`Lane::read`] says one.
fn shown(answer: &Value) -> (Vec<String>, u64, Value) {
    let records = answer["Ok"]["Sensed"].as_array().expect("its records");
    let said = |record: &Value| record["said"].as_str().map(str::to_owned);
    let seq = records.iter().filter_map(|record| record["seq"].as_u64());
    let held = records.iter().find(|record| record["held_back"].is_u64());
    (
        records.iter().filter_map(said).collect(),
        seq.max().unwrap_or_default(),
        held.cloned().unwrap_or_default(),
    )
}

// A row a room's table opens to the fenced alone was taken of a
// fenced lane's cell and read by nobody: every lane read as one only
// named, which is shown what every cell may, so its own record of
// such a unit was held back from it for good. Which fence a hold was
// started in is the node's own sealed word, as the rows it is named
// are judged by, so its read is judged by that word too.
#[tokio::test]
async fn a_lane_reads_its_cells_records_of_units_open_to_the_fence_its_hold_was_started_in() {
    beside_a_fenced_machine(true, |lane| {
        lane.says(Kind::Fence);
        let (said, _, held_back) = lane.read(0);
        assert_eq!(
            said,
            [TERN, KESTREL],
            "a lane in a hold the node says it started fenced is shown its cell's record of \
             the unit open to every cell and of the one open to the fenced"
        );
        assert!(
            held_back["why"]
                .as_str()
                .is_some_and(|why| why.contains("a cell that runs fenced")),
            "why names the fence the read was judged at: {held_back}"
        );
        assert_eq!(
            held_back["held_back"],
            json!(1),
            "and told of the one want that fence keeps it from, of a unit open to the \
             unfenced alone"
        );
    })
    .await;
}

/// Holds that `lane` reads of its cell what every cell may and is
/// told both its other wants hold a record held back, `why` it reads
/// so.
fn reads_what_every_cell_may(lane: &Lane, why: &str) {
    let (said, _, held_back) = lane.read(0);
    assert_eq!(said, [TERN], "{why}: shown what every cell may");
    let held_back = &held_back["held_back"];
    assert_eq!(held_back, &json!(2), "{why}: told of both wants held back");
}

// The fence a read is judged at is the node's own sealed word of the
// hold and nothing else: where it says none, where what says it could
// be another's writing, and where it says strict, the lane reads as a
// strictly fenced cell does, which is what every cell may.
#[tokio::test]
async fn a_lane_whose_holds_fence_the_node_says_strict_or_not_at_all_reads_what_every_cell_may() {
    beside_a_fenced_machine(true, |lane| {
        reads_what_every_cell_may(lane, "the node says no fence of its hold");
        lane.says(Kind::Fence);
        sealed(&lane.machine.held, false);
        reads_what_every_cell_may(lane, "what says its fence could be another's writing");
        sealed(&lane.machine.held, true);
        lane.says(Kind::Strict);
        reads_what_every_cell_may(lane, "the node says strict of its hold");
    })
    .await;
}

// Where a node's sessions run as its own account, one of them may
// write what says a hold's fence, and the seal passes it as that
// account's: so the word proves nothing there, and a lane of such a
// node reads as a strictly fenced cell whatever it says.
#[tokio::test]
async fn a_lane_of_a_node_whose_sessions_run_as_its_own_account_reads_what_every_cell_may() {
    beside_a_fenced_machine(false, |lane| {
        lane.says(Kind::Fence);
        reads_what_every_cell_may(lane, "its sessions may write what says its hold's fence");
    })
    .await;
}

// A wait stands for up to an hour, and a session may switch its fence
// on meanwhile, which the node then says of its hold. The wait is
// judged as it ends, so it shows nothing a read asked then wouldn't.
#[tokio::test]
async fn a_wait_whose_hold_is_said_strict_while_it_stands_is_answered_as_a_strict_one() {
    beside_a_fenced_machine(true, |lane| {
        lane.says(Kind::Fence);
        let (_, seq, _) = lane.read(0);
        let wait = |within: u32| {
            json!({"SensedWithin": {"cell": "8HOME1", "after": seq, "within": within}})
        };
        let mut waiting: Vec<Client> = (0..4)
            .map(|_| {
                let mut one = lane.asks();
                one.say(&wait(20));
                one
            })
            .collect();
        // A fifth is refused once the four stand, which is how this
        // knows they do, each begun in a hold said fenced. It is asked
        // as many times as fill PATIENCE at the pause after each and no
        // more, however long each ask takes, so a loaded machine that
        // is slow to stand them is waited for as long as an answer is.
        let pause = Duration::from_millis(20);
        let most = PATIENCE.as_millis() / pause.as_millis();
        let mut asked = 0;
        loop {
            let fifth = lane.asks().ask(&wait(0));
            let full = |why: &str| why.contains("wait already");
            if fifth["Err"].as_str().is_some_and(full) {
                break;
            }
            asked += 1;
            assert!(asked <= most, "the four waits never stood: {fifth}");
            std::thread::sleep(pause);
        }
        lane.says(Kind::Strict);
        let lines = [line(TERN, "draft", "no"), line(KESTREL, "draft", "no")];
        let said = json!({"Found": {"source": "changes", "lines": lines}});
        let found = lane.asks().ask(&said);
        assert_eq!(found["Ok"]["Found"]["moved"], 2, "both units move: {found}");
        for one in &mut waiting {
            let answer = one.next();
            let (said, _, held_back) = shown(&answer);
            assert_eq!(
                said,
                [TERN],
                "a wait that ends in a hold said strict shows what every cell may: {answer}"
            );
            let held_back = &held_back["held_back"];
            assert_eq!(held_back, &json!(2), "and says both wants held back: {answer}");
            assert!(!answer.to_string().contains("kestrel"), "{answer}");
        }
    })
    .await;
}
