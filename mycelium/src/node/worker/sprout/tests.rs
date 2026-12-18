use std::io;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::super::super::LEAVING_EVERY;
use super::super::super::tests::{
    alone_with, declares_agent_fence, declares_runs, runs_of, stand_in_holder,
};
use super::super::tests::{Client, presence, worker_within};
use super::*;
use crate::hold::start::{self, Starter};
use crate::node::tests::{P4242, P5151, P5252, P5353};
use crate::store::memory::Memory;

#[test]
fn a_sprout_begins_in_its_holds_tree_or_below_it_and_nowhere_else() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let tree = dir.path().join("tree");
    let below = tree.join("below");
    fs::create_dir_all(&below).expect("the tree is made");
    let outside = dir.path().join("outside");
    fs::create_dir(&outside).expect("a folder beside it");
    std::os::unix::fs::symlink(&outside, tree.join("out")).expect("a link out of it");
    let tree_is = fs::canonicalize(&tree).expect("the tree is there");
    let below_is = fs::canonicalize(&below).expect("below it is there");
    assert_eq!(
        folder_within(&tree, None),
        Ok(tree_is.clone()),
        "none is the tree"
    );
    assert_eq!(
        folder_within(&tree, Some(Path::new("below"))),
        Ok(below_is.clone()),
        "a folder named from the tree"
    );
    assert_eq!(
        folder_within(&tree, Some(&below)),
        Ok(below_is),
        "a folder named whole"
    );
    for (refused, why) in [
        (PathBuf::from(".."), "above it"),
        (
            PathBuf::from("below/../.."),
            "above it, through a folder in it",
        ),
        (outside, "beside it"),
        (PathBuf::from("out"), "a link out of it"),
        (PathBuf::from("missing"), "a folder it hasn't"),
        (PathBuf::from("/"), "the root"),
    ] {
        assert!(
            folder_within(&tree, Some(&refused)).is_err(),
            "{why} is refused: {}",
            refused.display()
        );
    }
}

#[test]
fn a_sprouted_hold_ends_once_the_hold_above_it_is_gone() {
    let sprouted: BTreeMap<String, String> = [
        ("c1c1c1c1", "0dd0dd00"),
        ("c2c2c2c2", "c1c1c1c1"),
        ("c3c3c3c3", "5e551011"),
        ("c4c4c4c4", "c3c3c3c3"),
        ("c5c5c5c5", "c4c4c4c4"),
    ]
    .into_iter()
    .map(|(child, parent)| (child.to_owned(), parent.to_owned()))
    .collect();
    let held: BTreeSet<String> = ["5e551011", "c1c1c1c1", "c2c2c2c2", "c3c3c3c3", "c4c4c4c4"]
        .into_iter()
        .map(ToOwned::to_owned)
        .collect();
    assert_eq!(
        orphans(&sprouted, &held),
        ["c1c1c1c1", "c2c2c2c2"].map(ToOwned::to_owned).to_vec(),
        "the child of a gone hold ends, and its child with it in the same sweep; one whose \
         line is gone already ends nothing more, and the family of a standing hold stands"
    );
    assert_eq!(
        orphans(&sprouted, &BTreeSet::new()),
        Vec::<String>::new(),
        "nothing held, nothing to end"
    );
}

/// A node in `dir` whose worker socket holds `5e551011`, which this
/// process runs below, starting what it is asked through a stand-in
/// holder that writes what it was given to the file answered, its
/// machine declaring a strict fence's launcher, and holding sessions at
/// most as `most` says.
fn sprouting(
    dir: &Path,
    socket: &Path,
    most: Option<u32>,
) -> (super::super::super::Given, PathBuf) {
    declares_runs(socket, true);
    let declared = socket.with_file_name("declared.json");
    if most.is_some() {
        let mut said: Value =
            serde_json::from_slice(&fs::read(&declared).expect("declared")).expect("JSON");
        said["sessions_at_most"] = json!(most);
        fs::write(&declared, said.to_string()).expect("its most is declared");
    }
    let (holder, given) = stand_in_holder(dir);
    let mut node = worker_within(dir, Some(P4242));
    node.starter = Some(Starter {
        program: holder,
        scope: start::Scope::None,
        kit: None,
        worker_socket: None,
    });
    node.declared = declared;
    node.runs = runs_of(socket);
    (node, given)
}

/// What `seen` first says once the sprout `asked` is asked at
/// `socket`, the node's own, by a connection kept until then, so its
/// asker stands the while. The node answers a sprout only once a
/// session of it is present, which none here is, so no answer is
/// waited on; one that comes before `seen` says anything is a
/// refusal, and fails, naming `what` was looked for. Each look ends a
/// short read of the socket, and the whole is bounded as any wait on
/// a node here.
#[cfg(target_os = "linux")]
async fn asked_until<Seen: Send + 'static>(
    socket: &Path,
    asked: impl std::fmt::Display + Send + 'static,
    what: &'static str,
    seen: impl Fn() -> Option<Seen> + Send + 'static,
) -> Seen {
    use std::io::{Read as _, Write as _};
    const PATIENCE: Duration = Duration::from_secs(30);
    let socket = socket.to_owned();
    let looked = move || {
        let mut asking =
            std::os::unix::net::UnixStream::connect(&socket).expect("the node's socket");
        let line = format!("{asked}\n");
        asking.write_all(line.as_bytes()).expect("it is asked");
        let short = Some(Duration::from_millis(20));
        asking.set_read_timeout(short).expect("a short read");
        let began = Instant::now();
        loop {
            if let Some(seen) = seen() {
                return seen;
            }
            let mut answer = [0_u8; 2048];
            if let Ok(read @ 1..) = asking.read(&mut answer) {
                let answer = String::from_utf8_lossy(&answer[..read]);
                panic!("answered before {what}: {answer}");
            }
            assert!(
                began.elapsed() < PATIENCE,
                "wanted that {what} within the case's patience"
            );
        }
    };
    tokio::task::spawn_blocking(looked)
        .await
        .expect("the ask's run")
}

/// Each status the kernel keeps of a process a node can't tell is
/// its session's harness, after how a case says it: one barred from
/// gaining privileges, one of a kernel that says nothing of them, and
/// one that a shell its pi started began.
fn not_its_harness() -> [(&'static str, String); 3] {
    [
        (
            "barred from gaining privileges, as each fenced command is",
            format!("Name:\tmycelium\nPPid:\t{P4242}\nNoNewPrivs:\t1\n"),
        ),
        (
            "of a kernel that says nothing of privileges",
            format!("Name:\tmycelium\nPPid:\t{P4242}\n"),
        ),
        (
            "started by a shell its pi started",
            format!("Name:\tmycelium\nPPid:\t{P5151}\nNoNewPrivs:\t0\n"),
        ),
    ]
}

/// The session `01b2`, answering to `7WRKR1`, present through the worker
/// socket below hold `5e551011`, once the node at `socket` lists it so.
async fn present_in_its_hold(worker: &Path, socket: &Path) -> Client {
    let worker = worker.to_owned();
    let present = tokio::task::spawn_blocking(move || {
        let mut present = Client::connect(&worker);
        let said = present.ask(&json!({"Presence": {"presence": presence("01b2", "7WRKR1")}}));
        assert_eq!(said, json!({"Ok": "Present"}));
        present
    })
    .await
    .expect("the worker's run");
    let listed =
        super::super::super::tests::listed_as(socket.to_owned(), "01b2", |one| one.held.is_some())
            .await;
    assert_eq!(listed.held.as_deref(), Some("5e551011"), "{listed:?}");
    present
}

/// What the worker socket at `worker` answers a connection opening with
/// `asked`.
async fn asks(worker: &Path, asked: Value) -> Value {
    let worker = worker.to_owned();
    tokio::task::spawn_blocking(move || Client::connect(&worker).ask(&asked))
        .await
        .expect("the ask's run")
}

fn refused_saying(answer: &Value, saying: &str) {
    assert!(
        answer["Err"]
            .as_str()
            .is_some_and(|why| why.contains(saying)),
        "refused, saying {saying:?}: {answer}"
    );
}

#[tokio::test]
async fn a_session_sprouts_a_strict_lane_below_its_hold_counted_as_its_own() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let worker = dir.path().join("worker").join("socket");
    let store = Memory::default();
    let (node_given, given) = sprouting(dir.path(), &socket, None);
    // ISXEG8 ca987a4d: its machine, where a person works, holds an
    // agent fence beside the strict one, and the session asking runs
    // in it, as its process's environment says, and still the lane it
    // sprouts is strict. A room alone begins one at its fence level
    // (KP0L6A d29c68d1, `beside.rs`).
    declares_agent_fence(&node_given.declared, |_| {});
    let asker = dir.path().join("proc").join(std::process::id().to_string());
    fs::write(asker.join("environ"), "PI_SANDBOX=fence\0").expect("its environment is written");
    let (stop, node) = alone_with(&store, &socket, node_given);
    let present = present_in_its_hold(&worker, &socket).await;
    let words = "Look at why the lent builder answered slowly";
    let sprouted = asks(&worker, json!({"Sprout": {"words": [words]}})).await;
    assert_eq!(sprouted["Ok"]["Sprouted"]["machine"], "skiff", "{sprouted}");
    let held = sprouted["Ok"]["Sprouted"]["held"]
        .as_str()
        .expect("it names its hold")
        .to_owned();
    // Answered as it begins, before any session of it is present, a
    // lane below says the machine, the hold and the fence this node
    // declared for its start, and no address.
    assert_eq!(
        sprouted,
        json!({"Ok": {"Sprouted": {"machine": "skiff", "held": held, "fence": "strict"}}}),
        "the machine, the hold and the strict fence declared for it, and no address"
    );
    let ran = fs::read_to_string(&given).expect("the holder was started");
    assert!(
        ran.lines().any(|word| word == held),
        "under its hold: {ran}"
    );
    assert!(
        ran.lines().any(|word| word == "pi") && ran.lines().any(|word| word == "sprout"),
        "a sprout's own command, as any lane that names no quest to work: {ran}"
    );
    assert!(
        ran.contains("FENCED=strict")
            && !ran.contains("PI_SANDBOX=fence")
            && !ran.contains("FENCED=fence"),
        "within the strict fence's launcher where a person works, whatever its asker's: {ran}"
    );
    assert!(
        ran.contains(words) && ran.contains("7WRKR1"),
        "its first words carry the words and who sprouted it: {ran}"
    );
    assert!(
        ran.lines().any(|word| word == "--exactly"),
        "begun only in its folder as judged: {ran}"
    );
    // Its command names no session to resume, so its holder is left
    // untold of the echo.
    assert!(
        !ran.lines().any(|word| word == "--no-echo"),
        "a command naming no session leaves its holder untold of the echo: {ran}"
    );
    let book = fs::read_to_string(socket.with_file_name("starts.jsonl")).expect("a book");
    let line: Value = book
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .find(|line| line["held"] == json!(held))
        .expect("the book keeps its start");
    assert_eq!(line["by"], json!({"Agent": "strict"}), "{line}");
    assert_eq!(
        line["started_by"], "7WRKR1",
        "counted toward its cell: {line}"
    );
    assert_eq!(line["quest"], "QEST-20261106-KP0L6A", "{line}");
    assert_eq!(line["sprouted_from"], "5e551011", "{line}");
    assert!(
        !book.contains(words),
        "the book keeps no word it was asked: {book}"
    );
    drop(present);
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

#[tokio::test]
async fn a_sprout_is_refused_what_it_may_not_ask_and_starts_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let worker = dir.path().join("worker").join("socket");
    let store = Memory::default();
    let (node_given, given) = sprouting(dir.path(), &socket, None);
    let (stop, node) = alone_with(&store, &socket, node_given);
    let no_session = asks(&worker, json!({"Sprout": {"words": ["hello"]}})).await;
    refused_saying(&no_session, "no session");
    let present = present_in_its_hold(&worker, &socket).await;
    // A sprout names a model now (`words.rs` holds what is none), so
    // what it may not ask is tried with a word the socket has never
    // taken: one it doesn't know is refused, not left unread.
    let settings = asks(
        &worker,
        json!({"Sprout": {"words": ["hello"], "may_cost": true}}),
    )
    .await;
    refused_saying(&settings, "may_cost");
    // Our council 000140: and a model that is none is refused by the
    // socket's own reading, not only by the reading its tests share.
    let flagged = asks(
        &worker,
        json!({"Sprout": {"words": ["hello"], "model": "--continue"}}),
    )
    .await;
    refused_saying(&flagged, "names no model");
    // ISXEG8 ca987a4d: nor does anything it adds choose its lane's
    // fence or command, and the worker socket takes no start but a
    // sprout, so a session asks for no bare pi told a fence of its
    // choosing: the node alone picks it (`fenced_as`).
    for (asked, saying) in [
        (
            json!({"Sprout": {"words": ["hello"], "fence": "fence"}}),
            "fence",
        ),
        (
            json!({"Sprout": {"words": ["hello"], "strict": false}}),
            "strict",
        ),
        (
            json!({"Sprout": {"words": ["hello"],
                   "command": ["env", "PI_SANDBOX=fence", "pi"]}}),
            "command",
        ),
        (
            json!({"Start": {"command": ["env", "PI_SANDBOX=fence", "pi"]}}),
            "not an ask",
        ),
    ] {
        refused_saying(&asks(&worker, asked).await, saying);
    }
    let nothing = asks(&worker, json!({"Sprout": {"words": []}})).await;
    refused_saying(&nothing, "no words");
    let blank = asks(&worker, json!({"Sprout": {"words": ["  "]}})).await;
    refused_saying(&blank, "no words");
    let long = asks(&worker, json!({"Sprout": {"words": ["x".repeat(9000)]}})).await;
    refused_saying(&long, "words");
    let root = asks(
        &worker,
        json!({"Sprout": {"words": ["hello"], "folder": "/"}}),
    )
    .await;
    refused_saying(&root, "5e551011");
    let worker_again = worker.clone();
    let on_presence = tokio::task::spawn_blocking(move || {
        let mut other = Client::connect(&worker_again);
        let said = other.ask(&json!({"Presence": {"presence": presence("01c3", "8WRKR2")}}));
        assert_eq!(said, json!({"Ok": "Present"}));
        other.ask(&json!({"Sprout": {"words": ["hello"]}}))
    })
    .await
    .expect("the worker's run");
    refused_saying(&on_presence, "opens a connection");
    assert!(!given.exists(), "nothing was started");
    drop(present);
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");

    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let worker = dir.path().join("worker").join("socket");
    let (node_given, given) = sprouting(dir.path(), &socket, None);
    let mut below_none = node_given;
    below_none.processes = worker_within_none(dir.path());
    let (stop, node) = alone_with(&store, &socket, below_none);
    let no_hold = asks(&worker, json!({"Sprout": {"words": ["hello"]}})).await;
    refused_saying(&no_hold, "no hold");
    assert!(!given.exists(), "nothing was started below no hold");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

/// The stand-in for `/proc` in `dir`, saying this process runs below
/// nothing the node holds.
fn worker_within_none(dir: &Path) -> super::super::Processes {
    let procs = dir.join("proc-of-none");
    let client = procs.join(std::process::id().to_string());
    fs::create_dir_all(&client).expect("its folder is made");
    fs::write(client.join("status"), "Name:\tpi\nPPid:\t1\n").expect("its status is written");
    super::super::Processes::Folder(procs)
}

#[tokio::test]
async fn a_sprout_on_a_full_machine_is_refused_at_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let worker = dir.path().join("worker").join("socket");
    let store = Memory::default();
    let (node_given, given) = sprouting(dir.path(), &socket, Some(0));
    let (stop, node) = alone_with(&store, &socket, node_given);
    let present = present_in_its_hold(&worker, &socket).await;
    let full = asks(&worker, json!({"Sprout": {"words": ["hello"]}})).await;
    assert!(full["Err"].is_string(), "a full machine takes none: {full}");
    assert!(!given.exists(), "nothing was started on it");
    drop(present);
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

/// Keeps beside the folder `held`, as a node does where a hold is
/// ended for another than its own session, that the end of the hold
/// `id` was asked for what it sprouted too: a file named by its id
/// in a folder of the node's own.
fn end_asked_of(held: &Path, id: &str) {
    use std::os::unix::fs::DirBuilderExt as _;
    let asked = held.with_extension("families");
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&asked)
        .expect("the folder of ends asked");
    fs::write(asked.join(id), format!("{id}\n")).expect("its end is kept as asked");
}

// A sprout ends with the hold it came from only where that hold's
// end was asked for what it sprouted too (KP0L6A e78a070a, 11
// December 2026), so each parent here is gone by such an end.
#[tokio::test]
async fn a_hold_sprouted_below_one_gone_ends_with_its_own_sprouts() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let (node_given, _given) = sprouting(dir.path(), &socket, None);
    let held = node_given.held.clone();
    let mut book = Vec::new();
    for (child, parent, pid) in [
        ("c1c1c1c1", "0dd0dd00", P5151),
        ("c2c2c2c2", "c1c1c1c1", P5252),
        ("c3c3c3c3", "5e551011", P5353),
    ] {
        let keeps = crate::hold::Held {
            id: child.to_owned(),
            command: vec!["pi".to_owned()],
            folder: dir.path().to_owned(),
            holder: std::process::id(),
            pid,
            parked: false,
            since: "2026-11-28T06:00:00Z".to_owned(),
            joined: None,
            unjoined_since: None,
            windows: Vec::new(),
        };
        let record = serde_json::to_vec(&keeps).expect("a record");
        fs::write(held.join(format!("{child}.json")), record).expect("its record");
        fs::write(held.join(format!("{child}.sock")), "").expect("its socket stands");
        let line = json!({
            "at": 1_795_000_000_000_i64,
            "by": {"Agent": "strict"},
            "started_by": "7WRKR1",
            "machine": "skiff",
            "held": child,
            "sprouted_from": parent,
        });
        book.push(line.to_string());
    }
    fs::write(
        socket.with_file_name("starts.jsonl"),
        book.join("\n") + "\n",
    )
    .expect("the book is written");
    // Records of no hold, laid before the node watches, for the leg
    // below to take away: an empty one is read as no hold's.
    let mut scratch: Vec<PathBuf> = (0..250)
        .map(|n| held.join(format!("0a0a{n:04x}.json")))
        .collect();
    for one in &scratch {
        fs::write(one, "").expect("a scratch record");
    }
    end_asked_of(&held, "0dd0dd00");
    let (stop, node) = alone_with(&store, &socket, node_given);
    let began = Instant::now();
    while ["c1c1c1c1", "c2c2c2c2"]
        .iter()
        .any(|id| held.join(format!("{id}.json")).exists())
    {
        assert!(
            began.elapsed() < Duration::from_secs(30),
            "the sprouts of a gone hold never ended"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    for id in ["5e551011", "b0b0d1ce", "c3c3c3c3"] {
        assert!(held.join(format!("{id}.json")).exists(), "{id} stands");
    }
    // One whose parent goes while the node runs ends as what is held
    // changes, before the minute's own look would end it: the node
    // began after `began`, its looks as it starts are over before the
    // parent goes, and its next is a minute on. Those are two, the
    // minute's clock ticking at once, and the second is passed over
    // while the first sweeps; a node with no look at a change would
    // pass this only where its thread stood between them and its
    // second sweep then read the folder after the parent went, two
    // stalls in a row (round 000089). A change that comes while a
    // sweep runs is passed over, so what is held is changed again
    // here, and as a hold's going changes it: by a record taken away,
    // never one written, each tenth look, so the records last nearly
    // the whole bound.
    end_asked_of(&held, "5e551011");
    fs::remove_file(held.join("5e551011.json")).expect("its parent goes");
    let before_the_minute = LEAVING_EVERY.saturating_sub(Duration::from_secs(5));
    let unended = "the sprout of a hold that went while the node ran never ended \
                   before the minute's look; a node whose log says what is held \
                   isn't watched sweeps at no change";
    let mut looks = 0_u32;
    while held.join("c3c3c3c3.json").exists() {
        assert!(began.elapsed() < before_the_minute, "{unended}");
        if looks.is_multiple_of(10)
            && let Some(one) = scratch.pop()
        {
            fs::remove_file(one).expect("what is held changes");
        }
        looks += 1;
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    // Once more, since a look held up past the minute would find it
    // ended by the minute's own.
    assert!(began.elapsed() < before_the_minute, "{unended}");
    assert!(held.join("b0b0d1ce.json").exists(), "b0b0d1ce stands");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// Our council 000153, 8 December: what another machine answers as
// its hold is said back to cells beside `mycelium holds ID end`,
// and `self` there ends the hold of the cell that runs it.
#[test]
fn the_word_for_an_askers_own_hold_is_no_holders_id() {
    assert!(!is_an_id("self"), "the command reads it as the asker's own");
    for id in ["selfs", "Self", "5e1f", "a", &"7".repeat(64)] {
        assert!(is_an_id(id), "{id} is one a holder could have");
    }
    for id in [
        "",
        "7e7e-7e7e",
        "7e7e 7e7e",
        "7e7e\n",
        "../7e",
        &"7".repeat(65),
    ] {
        assert!(!is_an_id(id), "{id:?} is none");
    }
}

#[cfg(target_os = "linux")]
mod afar;
mod answered;
mod asker;
mod before_its_line;
mod begins_own;
mod begun_again;
mod behind;
mod below;
pub(in crate::node::worker) mod beside;
mod carried;
mod counted;
mod cut_as_its_asker;
mod cut_here;
mod emptied;
mod ended;
mod ended_first;
mod ends_with;
mod extended;
mod followed;
mod gift_kept;
mod gives;
#[cfg(target_os = "linux")]
mod hosted;
mod kept;
mod kind;
mod made_as;
mod made_there;
pub(in crate::node::worker) mod maker;
mod models;
mod moved_on;
pub(in crate::node::worker) mod named;
mod no_repository;
mod nobody_attends;
mod own_runtime;
mod placed;
mod realm_below;
#[cfg(target_os = "linux")]
mod realm_said;
#[cfg(target_os = "linux")]
mod refused;
mod refused_early;
mod regrows;
mod regrows_refused;
mod relayed_asker;
mod relayed_starter;
mod relayed_told;
mod repository;
mod seeded;
mod shown;
mod sprouted_own;
#[cfg(target_os = "linux")]
mod start_behind;
#[cfg(target_os = "linux")]
mod started_again;
mod started_elsewhere;
mod stays;
mod told_own;
mod tolerated;
mod typed;
pub(in crate::node::worker) mod unlike;
mod what_works;
#[cfg(target_os = "linux")]
mod whose;
mod words;
