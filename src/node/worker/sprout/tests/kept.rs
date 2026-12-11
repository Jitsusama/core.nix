//! What a node keeps of its sprouts beside the book of starts: a
//! sprout ends with the hold it came from though the book let its line
//! go, and only what is the node's own word is believed.

use super::*;

/// Keeps `id` in `held` as a hold whose holder runs, by its record and
/// a file where its socket goes, so an end signals nothing and only
/// takes them away.
fn stands(held: &Path, id: &str) {
    let keeps = crate::hold::Held {
        id: id.to_owned(),
        command: vec!["pi".to_owned()],
        folder: held.to_owned(),
        holder: std::process::id(),
        pid: P5151,
        parked: false,
        since: "2026-11-28T06:00:00Z".to_owned(),
        joined: None,
        unjoined_since: None,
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
        r#"{{"id":"'"$2"'","command":["pi"],"folder":"/","holder":{},"pid":{P5151},"since":"2026-11-28T06:00:00Z"}}"#,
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

/// How long a runtime's end may take once its case answered, before
/// the test says what it waits on.
const ENDS_WITHIN: Duration = Duration::from_secs(60);

/// Runs `case` to its end on a thread and a runtime of their own, and
/// ends that runtime before it answers. A node that stopped may have
/// left a sweep running off its thread, or waiting to, and a sweep
/// believes the book as its node holds it in memory, whatever a case
/// wrote to the file since. On the test's own runtime such a sweep
/// still ran while the case laid what the next node was to find, and
/// ended a sprout that node was to end, or the last one alone (a gate
/// red by it on 11 December 2026). A runtime's end waits out what runs
/// off its thread, and what waited to run there has run or been let
/// go by then, so no sweep of a node run here is left once this
/// answers. What a node started as a process of its own is not the
/// runtime's, and is left as the node left it.
///
/// `case` is called on the runtime of its own, so what it starts
/// before it first waits is that runtime's too. A runtime that hasn't
/// ended [`ENDS_WITHIN`] of its case's answer fails the test saying
/// so, and its thread is left behind.
async fn on_a_runtime_that_ends<T, F>(case: impl FnOnce() -> F + Send + 'static) -> T
where
    T: Send + 'static,
    F: Future<Output = T>,
{
    let (answered, answers) = tokio::sync::oneshot::channel::<()>();
    let (ended, ends) = tokio::sync::oneshot::channel::<()>();
    let ran = std::thread::spawn(move || {
        // Each is over as it is dropped, last made first, and so too
        // where the case fails: the answer, then the runtime, whose
        // end waits, then the end.
        let _ended = ended;
        let its_own = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("a runtime of its own");
        let _answered = answered;
        its_own.block_on(async move { case().await })
    });
    // Neither end is ever sent on: each says it is over by going.
    let _ = answers.await;
    let ended = tokio::time::timeout(ENDS_WITHIN, ends).await;
    assert!(
        ended.is_ok(),
        "the case answered, and what it left running off its runtime's thread, as a \
         stopped node's sweep is, hadn't ended {ENDS_WITHIN:?} on"
    );
    match ran.join() {
        Ok(answered) => answered,
        // What the case said as it failed is said here as it was.
        Err(failed) => std::panic::resume_unwind(failed),
    }
}

/// Sprouts a lane below hold `5e551011` on a node in `dir` at `socket`
/// whose holder keeps its record, and stops that node: the folder of
/// held sessions and the sprout's id. The node runs on a runtime of its
/// own, ended with it ([`on_a_runtime_that_ends`]).
async fn sprouted_and_stopped(dir: &Path, socket: &Path, store: &Memory) -> (PathBuf, String) {
    let (dir, socket, store) = (dir.to_owned(), socket.to_owned(), store.clone());
    on_a_runtime_that_ends(move || async move {
        let worker = dir.join("worker").join("socket");
        let (mut node_given, _given) = sprouting(&dir, &socket, None);
        let held = node_given.held.clone();
        node_given.starter.as_mut().expect("a starter").program =
            holder_keeping_its_record(&dir, &held);
        let (stop, node) = alone_with(&store, &socket, node_given);
        let present = present_in_its_hold(&worker, &socket).await;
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
    })
    .await
}

// The cases here that stop a node and lay more rest on one thing of
// [`on_a_runtime_that_ends`]: it answers only once what its case left
// running off the runtime's thread is over. A stand-in for a stopped
// node's sweep runs there, wakes as its case ends and is slow to end,
// as a sweep on a busy machine is; it is over when the helper answers.
// Its slowness holds nothing here: with a runtime that ends it passes
// at any speed, and with one let go in place of ended this reads the
// word before the stand-in said it.
#[tokio::test]
async fn a_runtime_that_ends_answers_once_what_ran_off_its_thread_is_over() {
    use std::sync::atomic::{AtomicBool, Ordering};
    let over = Arc::new(AtomicBool::new(false));
    let says = over.clone();
    on_a_runtime_that_ends(move || async move {
        let (started, starts) = tokio::sync::oneshot::channel::<()>();
        let (_case, case_ends) = std::sync::mpsc::channel::<()>();
        drop(tokio::task::spawn_blocking(move || {
            let _ = started.send(());
            // Nothing is sent: it wakes as the case's own end goes.
            let _ = case_ends.recv();
            std::thread::sleep(Duration::from_millis(200));
            says.store(true, Ordering::SeqCst);
        }));
        // It runs before the case ends, so it is none that waits to.
        starts.await.expect("the stand-in runs");
    })
    .await;
    assert!(
        over.load(Ordering::SeqCst),
        "what a case left running off its runtime's thread is over once the helper answers"
    );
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

/// Runs a node at `socket` again, holding what is in `held`, until
/// `seen` answers, and stops it, on a runtime of its own that ends
/// ([`on_a_runtime_that_ends`]): for a node a case stops before it
/// lays more, whose sweeps are over once this answers.
async fn again_until<F>(
    store: &Memory,
    socket: &Path,
    held: &Path,
    seen: impl FnOnce() -> F + Send + 'static,
) where
    F: Future<Output = ()>,
{
    let given = (store.clone(), socket.to_owned(), held.to_owned());
    on_a_runtime_that_ends(move || async move {
        let (store, socket, held) = given;
        let (_again, stop, node) = again_with(&store, &socket, &held);
        seen().await;
        let _ = stop.send(());
        node.await.expect("the node's task").expect("the node ends");
    })
    .await;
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

/// Leaves the book beside `socket`, its node down, as a build from
/// before left one: holding the 2,048 starts it holds, each two hours
/// on, and no line from before them, since that build let the line of
/// a living hold go as any other; the last of them a
/// sprout of a hold long gone, kept and held as `zzzzzzzz` in `held`,
/// which sorts after every holder's id, those being hex, so a sweep ends
/// it last. The book then names no sprout, `child` neither, as on a
/// node whose newer starts were mostly none.
fn leaves_a_book_from_before(socket: &Path, held: &Path, child: &str) {
    let book = socket.with_file_name("starts.jsonl");
    let at = jiff::Timestamp::now().as_millisecond() + 2 * 3_600_000;
    let started = json!({
        "at": at, "by": {"Agent": "strict"}, "started_by": "7WRKR1",
        "machine": "skiff", "held": "0dd0dd00",
    });
    assert!(book.exists(), "the node kept a book");
    let lines = format!("{started}\n").repeat(2048);
    fs::write(&book, lines).expect("the book is written");
    stands(held, "zzzzzzzz");
    kept_as(socket, "zzzzzzzz", "0dd0dd00\n");
    let booked = crate::node::starts::Starts::at(book).sprouted("skiff");
    assert!(
        booked.is_empty(),
        "a book from before names no sprout, {child} neither: {booked:?}"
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

    leaves_a_book_from_before(&socket, &held, &child);
    // The sprout's parent goes, and a file is left naming the parent of
    // a hold that is no longer there.
    fs::remove_file(held.join("5e551011.json")).expect("its parent goes");
    kept_as(&socket, "0ld0ld00", "5e551011\n");

    let (_again, stop, node) = again_with(&store, &socket, &held);
    gone_from(&held, "zzzzzzzz").await;
    assert!(
        !held.join(format!("{child}.json")).exists(),
        "a sprout ends with its parent, though the book, as a build from before left it, has no line of it"
    );
    assert!(
        held.join("b0b0d1ce.json").exists(),
        "a hold beside it stands"
    );
    keeps_only(&socket, &[], "nothing kept of a sprout outlives its hold").await;
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// A living sprout's line is held past the book's bound, so the book
// alone still names the hold it came from: with nothing kept beside
// the book, a sprout the node started 2,048 starts ago ends with its
// parent.
#[tokio::test]
async fn a_sprout_whose_line_is_past_the_books_bound_ends_with_its_parent() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let (held, child) = sprouted_and_stopped(dir.path(), &socket, &store).await;
    let book = socket.with_file_name("starts.jsonl");
    let at = jiff::Timestamp::now().as_millisecond() + 2 * 3_600_000;
    let started = json!({
        "at": at, "by": {"Agent": "strict"}, "started_by": "7WRKR1",
        "machine": "skiff", "held": "0dd0dd00",
    });
    let mut lines = fs::read_to_string(&book).expect("the node's book");
    lines.push_str(&format!("{started}\n").repeat(2048));
    fs::write(&book, lines).expect("the book is written");
    let kept = keeps_of(&socket);
    let _ = fs::remove_dir_all(&kept);
    assert!(!kept.exists(), "nothing is kept beside the book");
    let booked = crate::node::starts::Starts::at(book).sprouted("skiff");
    assert_eq!(
        booked.get(&child).map(String::as_str),
        Some("5e551011"),
        "the book names the sprout's parent past its bound"
    );
    fs::remove_file(held.join("5e551011.json")).expect("its parent goes");

    let (_again, stop, node) = again_with(&store, &socket, &held);
    gone_from(&held, &child).await;
    assert!(
        held.join("b0b0d1ce.json").exists(),
        "a hold beside it stands"
    );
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

    // This node's book names the sprout too, so it ends with its
    // runtime before the book from before is left.
    let seen = (socket.clone(), child.clone());
    again_until(&store, &socket, &held, move || async move {
        let (socket, child) = seen;
        keeps_only(
            &socket,
            &[&child],
            "a held sprout the book names is kept beside it, and nothing else",
        )
        .await;
    })
    .await;

    leaves_a_book_from_before(&socket, &held, &child);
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
    leaves_a_book_from_before(&socket, &held, &child);
    fs::remove_file(held.join("5e551011.json")).expect("its parent goes");
    let kept = keeps_of(&socket).join(&child);
    only(&kept, 0o000);

    let seen = (held.clone(), kept.clone(), child.clone());
    again_until(&store, &socket, &held, move || async move {
        let (held, kept, child) = seen;
        gone_from(&held, "zzzzzzzz").await;
        assert!(
            kept.exists() && held.join(format!("{child}.json")).exists(),
            "what couldn't be read is left where it is, and ends nothing"
        );
    })
    .await;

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
    // Rounds 000093, 000098: a sprout of a hold whose record is longer
    // than is read, which a holder that runs may have written, and one
    // each of a hold gone whose record's name holds what is no record:
    // a link to that long record, which a look that followed it would
    // stand by, a socket and a folder. A pipe there is asked of the
    // look alone, below, since a read that waited on it would end
    // this test never.
    let unread = ["a2a2a2a2", "a3a3a3a3", "a4a4a4a4"];
    let sprouts = ["c5c5c5c5", "c6c6c6c6", "c7c7c7c7"];
    for (child, parent) in sprouts
        .into_iter()
        .zip(unread)
        .chain([("c8c8c8c8", "b0b0b0b0")])
    {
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
    let named = |id: &str| held.join(format!("{id}.json"));
    std::os::unix::fs::symlink(named("b0b0b0b0"), named("a2a2a2a2")).expect("a link made");
    let _bound = std::os::unix::net::UnixListener::bind(named("a3a3a3a3")).expect("a socket");
    fs::create_dir(named("a4a4a4a4")).expect("a folder made");
    stands(&held, "b0b0b0b0");
    let mut long = fs::read(named("b0b0b0b0")).expect("its record");
    long.resize((8 << 20) + 1, b' ');
    fs::write(named("b0b0b0b0"), long).expect("its record, a byte past what is read");

    let given = (store.clone(), socket.clone(), held.clone());
    on_a_runtime_that_ends(move || async move {
        let (store, socket, held) = given;
        let (stop, node) = alone_with(&store, &socket, node_given);
        gone_from(&held, "zzzzzzzz").await;
        assert!(
            held.join("c3c3c3c3.json").exists(),
            "a sprout whose parent's record couldn't be read stands"
        );
        for (child, left) in sprouts.into_iter().zip(["a link", "a socket", "a folder"]) {
            assert!(
                !held.join(format!("{child}.json")).exists(),
                "{left} where its parent's record was keeps no sprout standing"
            );
        }
        assert!(
            held.join("c8c8c8c8.json").exists(),
            "a sprout whose parent's record is longer than is read stands"
        );
        let _ = stop.send(());
        node.await.expect("the node's task").expect("the node ends");
    })
    .await;

    only(&parent, 0o600);
    fs::remove_file(&parent).expect("its parent goes");
    let (_again, stop, node) = again_with(&store, &socket, &held);
    gone_from(&held, "c3c3c3c3").await;
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// The round on that mend (5 December): what the sweep answers of a
// parent's name is asked of the look itself, its second look taken
// already and holding nothing, so no node reads the folder, each kind
// fails in its own words and none of it needs an account that isn't
// root's.
#[test]
fn a_parents_name_is_judged_by_what_stands_there() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let held = dir.path();
    let named = |id: &str| held.join(format!("{id}.json"));
    stands(held, "b1b1b1b1");
    stands(held, "b0b0b0b0");
    let mut long = fs::read(named("b0b0b0b0")).expect("its record");
    long.resize((8 << 20) + 1, b' ');
    fs::write(named("b0b0b0b0"), long).expect("its record, a byte past what is read");
    let piped = std::process::Command::new("mkfifo")
        .arg(named("a1a1a1a1"))
        .status();
    assert!(piped.is_ok_and(|made| made.success()), "a pipe made");
    std::os::unix::fs::symlink(named("b0b0b0b0"), named("a2a2a2a2")).expect("a link made");
    let _bound = std::os::unix::net::UnixListener::bind(named("a3a3a3a3")).expect("a socket");
    fs::create_dir(named("a4a4a4a4")).expect("a folder made");
    let judged = |id: &str| {
        let mut looked = Some(BTreeSet::new());
        may_stand(held, id, &mut looked)
    };
    for (id, left) in [
        ("a1a1a1a1", "a pipe"),
        ("a2a2a2a2", "a link to a record longer than is read"),
        ("a3a3a3a3", "a socket"),
        ("a4a4a4a4", "a folder"),
        ("a5a5a5a5", "nothing"),
    ] {
        assert_eq!(
            judged(id),
            None,
            "{left} where a parent's record was keeps no sprout standing"
        );
    }
    assert_eq!(
        judged("b1b1b1b1"),
        None,
        "a record that reads, of a hold the second look doesn't list, is of one gone"
    );
    assert_eq!(
        judged("b0b0b0b0").as_deref(),
        Some("its record is longer than is read"),
        "a record longer than is read may be of a holder that runs, so it isn't known gone"
    );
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
    let seen = (held.clone(), aside.clone());
    again_until(&store, &socket, &held, move || async move {
        let (held, aside) = seen;
        gone_from(&held, "zzzzzzzz").await;
        assert!(
            held.join("a0a0a0a0.json").exists() && aside.join("a0a0a0a0").exists(),
            "what a link leads to ends nothing and isn't taken away"
        );
    })
    .await;

    // The link gone, the sprout the book still names is kept.
    fs::remove_file(keeps_of(&socket)).expect("the link goes");
    let seen = (socket.clone(), child.clone());
    again_until(&store, &socket, &held, move || async move {
        let (socket, child) = seen;
        keeps_only(
            &socket,
            &[&child],
            "a sprout that couldn't be kept is, once it can be",
        )
        .await;
    })
    .await;
    assert!(
        aside.join("zzzzzzzz").exists(),
        "nor is what a link leads to taken away as its hold ends"
    );

    // The folder the node made, opened for its group to write in, is
    // believed no more than the link was.
    only(&keeps_of(&socket), 0o770);
    kept_as(&socket, "a0a0a0a0", "0dd0dd00\n");
    stands(&held, "zzzzzzzz");
    let seen = (held.clone(), keeps_of(&socket));
    again_until(&store, &socket, &held, move || async move {
        let (held, keeps) = seen;
        gone_from(&held, "zzzzzzzz").await;
        assert!(
            held.join("a0a0a0a0.json").exists() && keeps.join("a0a0a0a0").exists(),
            "what is kept where others may write ends nothing and isn't taken away"
        );
    })
    .await;

    // The node's alone again, it is believed.
    only(&keeps_of(&socket), 0o700);
    let (_again, stop, node) = again_with(&store, &socket, &held);
    gone_from(&held, "a0a0a0a0").await;
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}
