use std::io;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::super::super::tests::{alone_with, declares_runs, runs_of, stand_in_holder};
use super::super::tests::{Client, presence, worker_within};
use super::*;
use crate::hold::start::{self, Starter};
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
    let mut node = worker_within(dir, Some(4242));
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
    let (stop, node) = alone_with(&store, &socket, node_given);
    let present = present_in_its_hold(&worker, &socket).await;
    let words = "Look at why the lent builder answered slowly";
    let sprouted = asks(&worker, json!({"Sprout": {"words": [words]}})).await;
    assert_eq!(sprouted["Ok"]["Sprouted"]["machine"], "skiff", "{sprouted}");
    let held = sprouted["Ok"]["Sprouted"]["held"]
        .as_str()
        .expect("it names its hold")
        .to_owned();
    let ran = fs::read_to_string(&given).expect("the holder was started");
    assert!(
        ran.lines().any(|word| word == held),
        "under its hold: {ran}"
    );
    assert!(
        ran.lines().any(|word| word == "pi"),
        "a bare pi, as any strict lane: {ran}"
    );
    assert!(
        ran.contains(words) && ran.contains("7WRKR1"),
        "its first words carry the words and who sprouted it: {ran}"
    );
    assert!(
        ran.lines().any(|word| word == "--exactly"),
        "begun only in its folder as judged: {ran}"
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
    let settings = asks(
        &worker,
        json!({"Sprout": {"words": ["hello"], "model": "the costliest"}}),
    )
    .await;
    refused_saying(&settings, "model");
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
    refused_saying(&on_presence, "connection of its own");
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

#[tokio::test]
async fn a_hold_sprouted_below_one_gone_ends_with_its_own_sprouts() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let (node_given, _given) = sprouting(dir.path(), &socket, None);
    let held = node_given.held.clone();
    let mut book = Vec::new();
    for (child, parent, pid) in [
        ("c1c1c1c1", "0dd0dd00", 5151),
        ("c2c2c2c2", "c1c1c1c1", 5252),
        ("c3c3c3c3", "5e551011", 5353),
    ] {
        let keeps = crate::hold::Held {
            id: child.to_owned(),
            command: vec!["pi".to_owned()],
            folder: dir.path().to_owned(),
            holder: std::process::id(),
            pid,
            parked: false,
            since: "2026-11-28T06:00:00Z".to_owned(),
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
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

/// Keeps `id` in `held` as a hold whose holder runs, by its record and
/// a file where its socket goes, so an end signals nothing and only
/// takes them away.
fn stands(held: &Path, id: &str) {
    let keeps = crate::hold::Held {
        id: id.to_owned(),
        command: vec!["pi".to_owned()],
        folder: held.to_owned(),
        holder: std::process::id(),
        pid: 5151,
        parked: false,
        since: "2026-11-28T06:00:00Z".to_owned(),
        windows: Vec::new(),
    };
    let record = serde_json::to_vec(&keeps).expect("a record");
    fs::write(held.join(format!("{id}.json")), record).expect("its record");
    fs::write(held.join(format!("{id}.sock")), "").expect("its socket stands");
}

/// A holder in `dir` that says it holds at once and keeps in `held` the
/// record and socket of the hold it was named, as a holder does, so
/// what the node starts through it is held once it answers.
fn holder_keeping_its_record(dir: &Path, held: &Path) -> PathBuf {
    let holder = dir.join("keeping-holder");
    let record = format!(
        r#"{{"id":"'"$2"'","command":["pi"],"folder":"/","holder":{},"pid":5151,"since":"2026-11-28T06:00:00Z"}}"#,
        std::process::id()
    );
    crate::stand_in::program(
        &holder,
        &format!(
            "#!/bin/sh\nwhile [ $# -gt 1 ] && [ \"$1\" != --id ]; do shift; done\n\
             printf '%s' '{record}' > {held}/\"$2\".json\n: > {held}/\"$2\".sock\necho held\n",
            held = held.display()
        ),
    );
    holder
}

/// The folder beside the book of the node at `socket` where it keeps
/// the hold each held sprout came from.
fn keeps_of(socket: &Path) -> PathBuf {
    socket.with_file_name("starts.sprouted")
}

/// The name of each thing the node at `socket` keeps of sprouts, in
/// order: none where it keeps no folder of them.
fn kept_of_sprouts(socket: &Path) -> Vec<String> {
    let mut kept: Vec<String> = fs::read_dir(keeps_of(socket))
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    kept.sort();
    kept
}

/// Waits for what the node at `socket` keeps of sprouts to be `kept`
/// alone, a sweep taking each file away after the end it follows.
async fn keeps_only(socket: &Path, kept: &[&str], why: &str) {
    let began = Instant::now();
    while kept_of_sprouts(socket) != kept {
        assert!(
            began.elapsed() < Duration::from_secs(30),
            "{why}: {:?}",
            kept_of_sprouts(socket)
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

/// Makes the folder `path` and each above it that isn't there as the
/// node makes its own, for it alone whatever the test's umask.
fn the_nodes_alone(path: &Path) {
    use std::os::unix::fs::DirBuilderExt as _;
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(path)
        .expect("a folder of the node's own");
}

/// Leaves `said` as what the node at `socket` keeps of the sprout `name`.
fn kept_as(socket: &Path, name: &str, said: &str) {
    the_nodes_alone(&keeps_of(socket));
    fs::write(keeps_of(socket).join(name), said).expect("a file kept of a sprout");
}

/// Sprouts a lane below hold `5e551011` on a node in `dir` at `socket`
/// whose holder keeps its record, and stops that node: the folder of
/// held sessions and the sprout's id.
async fn sprouted_and_stopped(dir: &Path, socket: &Path, store: &Memory) -> (PathBuf, String) {
    let worker = dir.join("worker").join("socket");
    let (mut node_given, _given) = sprouting(dir, socket, None);
    let held = node_given.held.clone();
    node_given.starter.as_mut().expect("a starter").program = holder_keeping_its_record(dir, &held);
    let (stop, node) = alone_with(store, socket, node_given);
    let present = present_in_its_hold(&worker, socket).await;
    let sprouted = asks(&worker, json!({"Sprout": {"words": ["hello"]}})).await;
    let child = sprouted["Ok"]["Sprouted"]["held"]
        .as_str()
        .unwrap_or_else(|| panic!("it names its hold: {sprouted}"))
        .to_owned();
    assert!(
        held.join(format!("{child}.json")).exists(),
        "its holder keeps its record"
    );
    drop(present);
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
    (held, child)
}

/// A node at `socket` again, holding what is in `held`, with the folder
/// it was otherwise given, which lasts as long as it is kept.
fn again_with(
    store: &Memory,
    socket: &Path,
    held: &Path,
) -> (
    tempfile::TempDir,
    tokio::sync::oneshot::Sender<()>,
    tokio::task::JoinHandle<io::Result<()>>,
) {
    let again = tempfile::tempdir().expect("a temporary folder");
    let (mut node_given, _given) = sprouting(again.path(), socket, None);
    node_given.held = held.to_owned();
    let (stop, node) = alone_with(store, socket, node_given);
    (again, stop, node)
}

/// Waits for the hold `id` to leave `held`, as a sweep's end makes it.
async fn gone_from(held: &Path, id: &str) {
    let began = Instant::now();
    while held.join(format!("{id}.json")).exists() {
        assert!(
            began.elapsed() < Duration::from_secs(30),
            "{id}, sprouted below a hold long gone, never ended"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

/// Fills the book beside `socket`, its node down, with the 2,048 starts
/// it holds, each two hours on, so every line before them, an hour old
/// by then and counting toward nothing, is let go; the last of them a
/// sprout of a hold long gone, kept and held as `zzzzzzzz` in `held`,
/// which sorts after every holder's id, those being hex, so a sweep ends
/// it last. The book then names no sprout, `child` neither, as on a
/// node whose newer starts were mostly none.
fn book_lets_its_lines_go(socket: &Path, held: &Path, child: &str) {
    let book = socket.with_file_name("starts.jsonl");
    let at = jiff::Timestamp::now().as_millisecond() + 2 * 3_600_000;
    let started = json!({
        "at": at, "by": {"Agent": "strict"}, "started_by": "7WRKR1",
        "machine": "skiff", "held": "0dd0dd00",
    });
    let mut lines = fs::read_to_string(&book).expect("a book");
    lines.push_str(&format!("{started}\n").repeat(2048));
    fs::write(&book, lines).expect("the book is written");
    stands(held, "zzzzzzzz");
    kept_as(socket, "zzzzzzzz", "0dd0dd00\n");
    let booked = super::super::super::starts::Starts::at(book).sprouted("skiff");
    assert!(
        booked.is_empty(),
        "the book let the line of {child} go, and names no sprout: {booked:?}"
    );
}

/// Lets only its owner, or nobody, read and write `path`, as `mode` says.
fn only(path: &Path, mode: u32) {
    use std::os::unix::fs::PermissionsExt as _;
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).expect("its mode is set");
}

#[tokio::test]
async fn a_sprout_ends_with_its_parent_though_the_book_let_its_line_go() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let (held, child) = sprouted_and_stopped(dir.path(), &socket, &store).await;

    book_lets_its_lines_go(&socket, &held, &child);
    // The sprout's parent goes, and a file is left naming the parent of
    // a hold that is no longer there.
    fs::remove_file(held.join("5e551011.json")).expect("its parent goes");
    kept_as(&socket, "0ld0ld00", "5e551011\n");

    let (_again, stop, node) = again_with(&store, &socket, &held);
    gone_from(&held, "zzzzzzzz").await;
    assert!(
        !held.join(format!("{child}.json")).exists(),
        "a sprout ends with its parent, though 2,048 later starts pushed its line out of the book"
    );
    assert!(
        held.join("b0b0d1ce.json").exists(),
        "a hold beside it stands"
    );
    keeps_only(&socket, &[], "nothing kept of a sprout outlives its hold").await;
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

#[tokio::test]
async fn a_sprout_from_before_its_parent_was_kept_ends_with_it_too() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let (held, child) = sprouted_and_stopped(dir.path(), &socket, &store).await;
    // As a node that kept nothing of sprouts left it, or one whose write
    // failed: on its book alone, which still names it. A folder is left
    // where its file is written first, which the sweep takes away before
    // it keeps.
    let _ = fs::remove_dir_all(keeps_of(&socket));
    the_nodes_alone(
        &keeps_of(&socket)
            .join(format!(".{child}.part"))
            .join("left"),
    );

    let (_again, stop, node) = again_with(&store, &socket, &held);
    keeps_only(
        &socket,
        &[&child],
        "a held sprout the book names is kept beside it, and nothing else",
    )
    .await;
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");

    book_lets_its_lines_go(&socket, &held, &child);
    fs::remove_file(held.join("5e551011.json")).expect("its parent goes");
    let (_again, stop, node) = again_with(&store, &socket, &held);
    gone_from(&held, "zzzzzzzz").await;
    assert!(
        !held.join(format!("{child}.json")).exists(),
        "a sprout kept from the book at a sweep ends with its parent once its line is gone"
    );
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// What couldn't be looked at may be a sprout's only word of its parent,
// so it is left, and believed once it can be read.
#[tokio::test]
async fn what_is_kept_and_cant_be_read_is_left_until_it_can_be() {
    if rustix::process::geteuid().is_root() {
        // Nothing is unreadable to root.
        return;
    }
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let (held, child) = sprouted_and_stopped(dir.path(), &socket, &store).await;
    book_lets_its_lines_go(&socket, &held, &child);
    fs::remove_file(held.join("5e551011.json")).expect("its parent goes");
    let kept = keeps_of(&socket).join(&child);
    only(&kept, 0o000);

    let (_again, stop, node) = again_with(&store, &socket, &held);
    gone_from(&held, "zzzzzzzz").await;
    assert!(
        kept.exists() && held.join(format!("{child}.json")).exists(),
        "what couldn't be read is left where it is, and ends nothing"
    );
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");

    only(&kept, 0o600);
    let (_again, stop, node) = again_with(&store, &socket, &held);
    gone_from(&held, &child).await;
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// A hold whose record is there and can't be read, as where the node is
// out of open files, isn't known to be gone.
#[tokio::test]
async fn a_sprout_stands_while_its_parents_record_cant_be_read() {
    if rustix::process::geteuid().is_root() {
        // Nothing is unreadable to root.
        return;
    }
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let (node_given, _given) = sprouting(dir.path(), &socket, None);
    let held = node_given.held.clone();
    // A sprout of a hold that stands, and one of a hold long gone, which
    // sorts after it, so a sweep ends it last.
    let mut book = String::new();
    for (child, parent) in [("c3c3c3c3", "5e551011"), ("zzzzzzzz", "0dd0dd00")] {
        stands(&held, child);
        let line = json!({
            "at": 1_795_000_000_000_i64, "by": {"Agent": "strict"},
            "started_by": "7WRKR1", "machine": "skiff", "held": child,
            "sprouted_from": parent,
        });
        book.push_str(&line.to_string());
        book.push('\n');
    }
    fs::write(socket.with_file_name("starts.jsonl"), book).expect("a book");
    let parent = held.join("5e551011.json");
    only(&parent, 0o000);

    let (stop, node) = alone_with(&store, &socket, node_given);
    gone_from(&held, "zzzzzzzz").await;
    assert!(
        held.join("c3c3c3c3.json").exists(),
        "a sprout whose parent's record couldn't be read stands"
    );
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");

    only(&parent, 0o600);
    fs::remove_file(&parent).expect("its parent goes");
    let (_again, stop, node) = again_with(&store, &socket, &held);
    gone_from(&held, "c3c3c3c3").await;
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

#[tokio::test]
async fn what_is_kept_of_no_sprout_ends_nothing_and_is_taken_away() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let (node_given, _given) = sprouting(dir.path(), &socket, None);
    let held = node_given.held.clone();
    for id in [
        "a11ce000",
        "c0ffee00",
        "d0d0d0d0",
        "e0e0e0e0",
        "f0f0f0f0",
        "not-an-id",
        "zzzzzzzz",
    ] {
        stands(&held, id);
    }
    // The book's newest start of one hold is no sprout's, and of another
    // a sprout's of a hold that stands.
    let plain = json!({
        "at": 1_795_000_000_000_i64, "by": {"Agent": "strict"}, "started_by": "7WRKR1",
        "machine": "skiff", "held": "c0ffee00",
    });
    let sprout = json!({
        "at": 1_795_000_000_000_i64, "by": {"Agent": "strict"}, "started_by": "7WRKR1",
        "machine": "skiff", "held": "e0e0e0e0", "sprouted_from": "5e551011",
    });
    fs::write(
        socket.with_file_name("starts.jsonl"),
        format!("{plain}\n{sprout}\n"),
    )
    .expect("a book");
    // A sprout of a hold that stands, and one of a hold long gone, which
    // sorts after every other, so a sweep ends it last.
    kept_as(&socket, "a11ce000", "5e551011\n");
    kept_as(&socket, "zzzzzzzz", "0dd0dd00\n");
    // What says nothing: a line that is no id, bytes that are no words,
    // a name that is none, one that is no words either, what a write
    // never finished, a link to a file that names a hold long gone, a
    // folder, a pipe nothing writes to, and a file the book's newer word
    // overrules: one of a hold the book has as no sprout, and one of a
    // sprout the book names another parent of.
    the_nodes_alone(&keeps_of(&socket).join("f00df00d").join("within"));
    let piped = std::process::Command::new("mkfifo")
        .arg(keeps_of(&socket).join("f1f0f1f0"))
        .status()
        .expect("a pipe is made");
    assert!(piped.success(), "a pipe where a file is kept");
    // A Mac's disk takes no such name.
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::ffi::OsStrExt as _;
        let no_words = keeps_of(&socket).join(std::ffi::OsStr::from_bytes(b"\xff"));
        fs::write(no_words, "0dd0dd00\n").expect("a file whose name is no words");
    }
    kept_as(&socket, "e0e0e0e0", "0dd0dd00\n");
    kept_as(&socket, "b0b0d1ce", "../0dd0dd00\n");
    fs::write(keeps_of(&socket).join("f0f0f0f0"), b"\xff\n").expect("a file of no words");
    kept_as(&socket, "not-an-id", "0dd0dd00\n");
    kept_as(&socket, ".d0d0d0d0.part", "0dd0dd00\n");
    std::os::unix::fs::symlink(
        keeps_of(&socket).join("zzzzzzzz"),
        keeps_of(&socket).join("d0d0d0d0"),
    )
    .expect("a link where a file is kept");
    kept_as(&socket, "c0ffee00", "0dd0dd00\n");

    let (stop, node) = alone_with(&store, &socket, node_given);
    gone_from(&held, "zzzzzzzz").await;
    for id in [
        "5e551011",
        "a11ce000",
        "b0b0d1ce",
        "c0ffee00",
        "d0d0d0d0",
        "e0e0e0e0",
        "f0f0f0f0",
        "not-an-id",
    ] {
        assert!(held.join(format!("{id}.json")).exists(), "{id} stands");
    }
    keeps_only(
        &socket,
        &["a11ce000", "e0e0e0e0"],
        "what names the parent of a held sprout is kept, and all that says nothing goes",
    )
    .await;
    assert_eq!(
        fs::read_to_string(keeps_of(&socket).join("e0e0e0e0")).ok(),
        Some("5e551011\n".to_owned()),
        "what is kept of a sprout names the parent the book does"
    );
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// The folder beside the book is believed and written as the node's own,
// so one that is a link to another's, or that others may write in, is
// neither.
#[tokio::test]
async fn only_a_folder_of_the_nodes_own_keeps_its_word_of_sprouts() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let aside = dir.path().join("aside");
    fs::create_dir_all(&aside).expect("a folder aside");
    // Makes the node's folder, as each start of one here does.
    declares_runs(&socket, true);
    std::os::unix::fs::symlink(&aside, keeps_of(&socket)).expect("a link where it keeps");

    // A sprout that can't be kept is sprouted all the same.
    let (held, child) = sprouted_and_stopped(dir.path(), &socket, &store).await;
    assert_eq!(
        fs::read_dir(&aside).expect("the folder aside").count(),
        0,
        "nothing is kept through a link"
    );

    // Through the link a file names a hold as a sprout of one long gone;
    // the book names another so, which sorts after it and so ends last,
    // and a file through the link is named for that one too.
    stands(&held, "a0a0a0a0");
    stands(&held, "zzzzzzzz");
    fs::write(aside.join("a0a0a0a0"), "0dd0dd00\n").expect("a file aside");
    fs::write(aside.join("zzzzzzzz"), "0dd0dd00\n").expect("a file aside");
    let last = json!({
        "at": jiff::Timestamp::now().as_millisecond(), "by": {"Agent": "strict"},
        "started_by": "7WRKR1", "machine": "skiff", "held": "zzzzzzzz",
        "sprouted_from": "0dd0dd00",
    });
    let book = socket.with_file_name("starts.jsonl");
    let lines = fs::read_to_string(&book).expect("a book");
    fs::write(&book, format!("{lines}{last}\n")).expect("the book is written");
    let (_again, stop, node) = again_with(&store, &socket, &held);
    gone_from(&held, "zzzzzzzz").await;
    assert!(
        held.join("a0a0a0a0.json").exists() && aside.join("a0a0a0a0").exists(),
        "what a link leads to ends nothing and isn't taken away"
    );
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");

    // The link gone, the sprout the book still names is kept.
    fs::remove_file(keeps_of(&socket)).expect("the link goes");
    let (_again, stop, node) = again_with(&store, &socket, &held);
    keeps_only(
        &socket,
        &[&child],
        "a sprout that couldn't be kept is, once it can be",
    )
    .await;
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
    assert!(
        aside.join("zzzzzzzz").exists(),
        "nor is what a link leads to taken away as its hold ends"
    );

    // The folder the node made, opened for its group to write in, is
    // believed no more than the link was.
    only(&keeps_of(&socket), 0o770);
    kept_as(&socket, "a0a0a0a0", "0dd0dd00\n");
    stands(&held, "zzzzzzzz");
    let (_again, stop, node) = again_with(&store, &socket, &held);
    gone_from(&held, "zzzzzzzz").await;
    assert!(
        held.join("a0a0a0a0.json").exists() && keeps_of(&socket).join("a0a0a0a0").exists(),
        "what is kept where others may write ends nothing and isn't taken away"
    );
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");

    // The node's alone again, it is believed.
    only(&keeps_of(&socket), 0o700);
    let (_again, stop, node) = again_with(&store, &socket, &held);
    gone_from(&held, "a0a0a0a0").await;
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}
