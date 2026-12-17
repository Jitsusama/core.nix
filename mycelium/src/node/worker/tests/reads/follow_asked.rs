//! An update asked through the worker socket by a session on a machine
//! something outside its node renews: a follower's pass, which lays
//! the record of the judged build in a folder beside the worker
//! socket's and has the node take it in the machine's turn. The node
//! takes nothing for the session. It lays the ask where that pass
//! reads it, in the worker socket's own folder, one line saying which
//! hold asked and when, and answers which build was asked; a machine
//! that runs the judged build is asked nothing; a hold that has said
//! strict since it connected asks none; and each refusal names its
//! machine first and ends on a way that works.

use std::os::unix::fs::symlink;

use super::*;
use crate::declared::Kind;

/// The build the record names.
const JUDGED: &str = "/nix/store/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa-mycelium-0.1.0";

/// The build skiff's node runs where it runs another.
const BEFORE: &str = "/nix/store/eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee-mycelium-0.1.0";

/// The longest a refusal is.
const MOST: usize = 240;

/// Where skiff's ask is laid: in its worker socket's folder.
fn ask_in(dir: &Path) -> std::path::PathBuf {
    dir.join("worker").join("follow-asked")
}

/// Skiff, its session in the hold 5e551011 started in the agent fence,
/// its node started from the build `runs`, and its worker socket's
/// folder standing.
fn skiff(dir: &Path, runs: &str) -> Shared<Memory> {
    let mut node = worker_machine(dir, Some("\"fence\""));
    let links = dir.join("links");
    fs::create_dir_all(&links).expect("a folder of links");
    symlink(runs, links.join(crate::take::pointed::LINK)).expect("its link names a build");
    node.builds.links = links;
    fs::create_dir_all(dir.join("worker")).expect("the worker socket's folder");
    node
}

/// Lays the record of the judged build of mycelium where skiff's
/// follower lays it, beside the worker socket's folder.
fn judged(dir: &Path) {
    let records = dir.join("follows");
    fs::create_dir_all(&records).expect("a folder of records");
    let record = json!({"v": 1, "kind": "mycelium", "sha": "0123abcd", "path": JUDGED});
    fs::write(records.join("mycelium.json"), record.to_string()).expect("a record");
}

/// What `node`'s worker socket answers the session in 5e551011 that
/// asks `machine`'s update by the daemon interface.
async fn updating(node: &Shared<Memory>, machine: &'static str) -> Value {
    updating_once(node, machine, || ()).await
}

/// [`updating`], `first` done once its connection is judged and
/// before it asks.
async fn updating_once(
    node: &Shared<Memory>,
    machine: &'static str,
    first: impl FnOnce() + Send + 'static,
) -> Value {
    let mut client = client_of(node);
    tokio::task::spawn_blocking(move || {
        let hello = client.ask(&json!({"id": 1, "ask": "hello"}));
        assert_eq!(hello["id"], 1, "it speaks the daemon interface: {hello}");
        first();
        client.ask(&json!({"id": 2, "ask": "update", "machine": machine}))
    })
    .await
    .expect("the session's run")
}

/// Why `answer` refused, having checked it is a refusal of the
/// measure every refusal keeps.
fn refusal(answer: &Value) -> &str {
    assert_eq!(answer["error"]["code"], "refused", "a refusal: {answer}");
    let why = answer["error"]["message"].as_str().expect("its words");
    assert!(why.len() < MOST, "under {MOST} characters: {why}");
    why
}

#[tokio::test]
async fn a_sessions_update_lays_its_ask_where_its_machines_follower_reads_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = skiff(dir.path(), BEFORE);
    judged(dir.path());
    let answer = updating(&node, "skiff").await;
    let updated = &answer["updated"];
    assert_eq!(
        (&updated["kind"], &updated["did"], &updated["path"]),
        (&json!("mycelium"), &json!("asked"), &json!(JUDGED)),
        "which build its follower is asked to take: {answer}"
    );
    assert_eq!(updated["sha"], "0123abcd", "by its commit: {answer}");
    let laid = fs::read_to_string(ask_in(dir.path())).expect("the ask is laid");
    let (hold, second) = laid
        .strip_suffix('\n')
        .and_then(|line| line.split_once(' '))
        .expect("one line of who asked and when");
    assert_eq!(hold, "5e551011", "the hold that asked: {laid}");
    assert!(
        second.parse::<u64>().is_ok_and(|second| second > 0),
        "and the second it asked: {laid}"
    );
    let beside: Vec<_> = fs::read_dir(dir.path().join("worker"))
        .expect("the worker socket's folder")
        .map(|entry| entry.expect("an entry").file_name())
        .collect();
    assert_eq!(
        beside,
        ["follow-asked"],
        "laid whole, nothing left beside it"
    );
}

#[tokio::test]
async fn an_ask_that_stands_is_answered_as_that_one_and_left_as_laid() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = skiff(dir.path(), BEFORE);
    judged(dir.path());
    fs::write(ask_in(dir.path()), "b0b0d1ce 7\n").expect("an ask laid before");
    let answer = updating(&node, "skiff").await;
    assert_eq!(
        (&answer["updated"]["did"], &answer["updated"]["path"]),
        (&json!("asked"), &json!(JUDGED)),
        "the same build is asked: {answer}"
    );
    assert_eq!(
        fs::read_to_string(ask_in(dir.path())).expect("the ask stands"),
        "b0b0d1ce 7\n",
        "no second ask is laid over the first"
    );
}

#[tokio::test]
async fn a_machine_that_runs_the_judged_build_is_told_so_and_asked_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = skiff(dir.path(), JUDGED);
    judged(dir.path());
    let answer = updating(&node, "skiff").await;
    assert_eq!(
        (&answer["updated"]["did"], &answer["updated"]["why"]),
        (
            &json!("nothing"),
            &json!("this machine's node is started from it")
        ),
        "it stands at the judged build: {answer}"
    );
    assert!(
        !ask_in(dir.path()).exists(),
        "and its follower is asked nothing"
    );
}

#[tokio::test]
async fn another_machines_update_is_refused_with_where_to_ask_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = skiff(dir.path(), BEFORE);
    judged(dir.path());
    let answer = updating(&node, "tern").await;
    assert_eq!(
        refusal(&answer),
        "tern is asked no update through skiff's worker socket, which asks its own machine's \
         follower alone: ask it in a session on tern",
        "its machine first, and a way that works last"
    );
}

#[tokio::test]
async fn a_machine_with_no_follower_says_where_its_update_is_asked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = skiff(dir.path(), BEFORE);
    let answer = updating(&node, "skiff").await;
    assert_eq!(
        refusal(&answer),
        "skiff has no follower a session's ask reaches, so nothing is updated here: ask \
         `mycelium update skiff` from a session there outside every fence, or at the person's \
         own login",
        "its machine first, and a way that works last"
    );
}

#[tokio::test]
async fn a_hold_that_has_said_strict_since_it_connected_asks_no_update() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = skiff(dir.path(), BEFORE);
    judged(dir.path());
    let held = node.held.clone();
    let answer = updating_once(&node, "skiff", move || {
        crate::hold::say_fenced(&held, "5e551011", Kind::Strict).expect("strict is said");
    })
    .await;
    assert_eq!(
        refusal(&answer),
        "skiff takes no update from 5e551011, which has run strictly fenced since it \
         connected: say what the work needs to the cell that started this session, or to the \
         person where none did",
        "its machine first, and what its session can do last"
    );
    assert!(!ask_in(dir.path()).exists(), "and no ask is laid");
}

#[tokio::test]
async fn a_follower_that_has_laid_no_record_is_asked_nothing_and_says_why() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = skiff(dir.path(), BEFORE);
    fs::create_dir_all(dir.path().join("follows")).expect("a folder of records");
    let answer = updating(&node, "skiff").await;
    assert_eq!(
        refusal(&answer),
        "skiff has no record of a judged build to take, so its follower is asked nothing: ask \
         again once its next pass has laid one. Its follower said: no record names one",
        "its machine first, and a way that works before the follower's own word"
    );
    assert!(!ask_in(dir.path()).exists(), "and no ask is laid");
}

#[tokio::test]
async fn a_record_that_cant_be_read_is_said_no_longer_than_a_refusal_is() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = skiff(dir.path(), BEFORE);
    let records = dir.path().join("follows");
    fs::create_dir_all(&records).expect("a folder of records");
    fs::write(records.join("mycelium.json"), "{".repeat(400)).expect("no record");
    let answer = updating(&node, "skiff").await;
    let why = refusal(&answer);
    assert!(
        why.starts_with("skiff has no record of a judged build to take, so its follower is")
            && why.contains(". Its follower said: "),
        "as one that names none, with why it isn't read: {why}"
    );
    assert!(!ask_in(dir.path()).exists(), "and no ask is laid");
}

#[tokio::test]
async fn an_update_of_another_machine_or_where_no_follower_is_stays_refused_and_lays_no_ask() {
    for (machine, follows) in [("tern", true), ("skiff", false)] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let node = skiff(dir.path(), BEFORE);
        if follows {
            judged(dir.path());
        }
        let answer = updating(&node, machine).await;
        assert_eq!(
            answer["error"]["code"], "refused",
            "{machine}'s update, a follower here {follows}: {answer}"
        );
        assert!(
            !ask_in(dir.path()).exists(),
            "and no ask is laid for {machine}'s, a follower here {follows}"
        );
    }
}
