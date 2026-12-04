use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::super::Given;
use super::super::tests::{alone_with, bare};

mod lend;
use super::*;
use crate::store::memory::Memory;

/// A worker's session present as `01b2`, answering to `7WRKR1`, of the
/// quest `kp0l6a`.
fn holding() -> Holding {
    holding_of(&presence("01b2", "7WRKR1")).expect("a presence of a session")
}

pub(super) fn presence(session: &str, address: &str) -> Value {
    json!({
        "session": session,
        "addresses": [address],
        "quest": "QEST-20261106-KP0L6A",
        "at": "2026-11-24T07:00:00Z",
    })
}

/// A message from `7WRKR1` sent at `now`, to `to`, saying `intent`.
fn message(now: i64, to: &[&str], intent: &str) -> Value {
    json!({
        "v": 1,
        "id": format!("{now}-7WRKR1-4242-ab12cd"),
        "at": jiff::Timestamp::from_millisecond(now).expect("a time").to_string(),
        "from": "7WRKR1",
        "to": to,
        "text": "hello",
        "intent": intent,
        "pid": 4242,
    })
}

const NOW: i64 = 1_795_000_000_000;

/// The sending session's process, as the worker socket's peer names it.
const PID: i32 = 4242;

#[test]
fn a_worker_reaches_its_own_quest_and_peers_by_address() {
    let (id, body) = rebuilt(
        &message(NOW, &["#quest/kp0l6a", "@P9R1KI"], "question"),
        &holding(),
        PID,
        NOW,
    )
    .expect("a message a worker may say");
    assert_eq!(id, format!("{NOW}-7WRKR1-4242-ab12cd"));
    assert_eq!(body["to"], json!(["#quest/kp0l6a", "@P9R1KI"]));
    assert_eq!(body["intent"], "question");
    assert_eq!(body["pid"], PID);
}

// Every fenced lane on a room runs in a process namespace of its own,
// where its harness is process 1 and stamps its ids so. The harness hands
// a peer only what another process wrote, so two lanes each took the
// other's question as its own and never had it (2 December, rooms 986
// and 993). The node writes the process the kernel names instead.
#[test]
fn a_fenced_lanes_message_names_the_process_the_kernel_knows_it_by() {
    let mut fenced = message(NOW, &["@P9R1KI"], "question");
    fenced["id"] = json!(format!("{NOW}-7WRKR1-1-ab12cd"));
    fenced["pid"] = json!(1);
    let (id, body) = rebuilt(&fenced, &holding(), 3189, NOW).expect("a fenced lane's question");
    assert_eq!(id, format!("{NOW}-7WRKR1-1-ab12cd"), "its id kept");
    assert_eq!(
        body["pid"], 3189,
        "the connection's process, not its own word"
    );
}

#[test]
fn a_worker_says_no_hold_pivot_or_ended_hold_and_nothing_beyond_its_reach() {
    for (said, why) in [
        (message(NOW, &["@P9R1KI"], "hold"), "hold"),
        (message(NOW, &["@P9R1KI"], "pivot"), "pivot"),
        (message(NOW, &["#machine"], "fyi"), "beyond"),
        (message(NOW, &["#quest/wcjqsg"], "fyi"), "beyond"),
        (message(NOW, &[], "fyi"), "list of groups"),
    ] {
        let refused =
            rebuilt(&said, &holding(), PID, NOW).expect_err("a message a worker can't say");
        assert!(refused.contains(why), "{refused:?} doesn't say {why}");
    }
    let mut ending = message(NOW, &["@P9R1KI"], "fyi");
    ending["endsHold"] = json!(true);
    ending["re"] = json!("1-P9R1KI-1-a");
    assert!(
        rebuilt(&ending, &holding(), PID, NOW).is_err(),
        "a worker ended a hold"
    );
}

#[test]
fn a_worker_says_only_its_own_names_at_its_own_time() {
    let late = rebuilt(
        &message(NOW, &["@P9R1KI"], "fyi"),
        &holding(),
        PID,
        NOW + 61_000,
    );
    assert!(late.expect_err("a stale message").contains("minute"));
    let mut another = message(NOW, &["@P9R1KI"], "fyi");
    another["id"] = json!(format!("{NOW}-P9R1KI-4242-ab12cd"));
    another["from"] = json!("P9R1KI");
    let refused = rebuilt(&another, &holding(), PID, NOW).expect_err("another's name");
    assert!(refused.contains("isn't a name"), "{refused:?}");
    let mut mismatched = message(NOW, &["@P9R1KI"], "fyi");
    mismatched["from"] = json!("01b2");
    assert!(
        rebuilt(&mismatched, &holding(), PID, NOW).is_err(),
        "a sender its id doesn't name"
    );
    let mut moved = message(NOW, &["@P9R1KI"], "fyi");
    moved["at"] = json!(
        jiff::Timestamp::from_millisecond(NOW + 1)
            .expect("a time")
            .to_string()
    );
    assert!(
        rebuilt(&moved, &holding(), PID, NOW).is_err(),
        "a time that isn't its id's"
    );
}

#[test]
fn a_worker_invites_only_to_its_own_quest_and_keeps_nothing_else_it_said() {
    let mut invite = message(NOW, &["@P9R1KI"], "fyi");
    invite["invite"] = json!("#quest/wcjqsg");
    assert!(
        rebuilt(&invite, &holding(), PID, NOW).is_err(),
        "a foreign invite"
    );
    invite["invite"] = json!("#quest/kp0l6a");
    invite["steer"] = json!({"act": "stop"});
    invite["hosted"] = json!(true);
    let (_, body) = rebuilt(&invite, &holding(), PID, NOW).expect("its own quest");
    assert_eq!(body["invite"], "#quest/kp0l6a");
    assert_eq!(body["hosted"], true);
    assert_eq!(
        body.get("steer"),
        None,
        "what the mesh doesn't read stays out"
    );
}

#[test]
fn an_id_is_read_in_the_mesh_shape_alone() {
    assert_eq!(id_parts("17-7WRKR1-42-ab1"), Some((17, "7WRKR1", 42)));
    for unlike in [
        "17-7WRKR1-42",
        "x-7WRKR1-42-ab1",
        "17--42-ab1",
        "17-A-42-a/b",
        "17-A-x-ab",
    ] {
        assert_eq!(id_parts(unlike), None, "{unlike} was read as an id");
    }
}

/// The worker socket of a node in `dir`, answering `uid`.
fn worker_beside(dir: &Path, uid: u32) -> Given {
    Given {
        worker: Some(Worker {
            socket: dir.join("worker").join("socket"),
            uid,
        }),
        ..bare(dir.join("steer"), None)
    }
}

/// A client of the worker socket, once the node has bound it.
pub(super) struct Client {
    lines: BufReader<UnixStream>,
    writing: UnixStream,
}

impl Client {
    pub(super) fn connect(socket: &Path) -> Self {
        let began = Instant::now();
        loop {
            match UnixStream::connect(socket) {
                Ok(stream) => {
                    let writing = stream.try_clone().expect("the stream clones");
                    return Self {
                        lines: BufReader::new(stream),
                        writing,
                    };
                }
                Err(_) if began.elapsed() < Duration::from_secs(10) => {
                    std::thread::sleep(Duration::from_millis(20));
                }
                Err(error) => panic!("the worker socket never took a client: {error}"),
            }
        }
    }

    pub(super) fn ask(&mut self, asked: &Value) -> Value {
        self.say(asked);
        self.next()
    }

    /// This client, failing a read that waits past `patience` rather
    /// than waiting for good, for a line that may never come.
    pub(super) fn patient(self, patience: Duration) -> Self {
        self.writing
            .set_read_timeout(Some(patience))
            .expect("the stream takes a timeout");
        self
    }

    /// Sends `said` as a line, waiting for no answer.
    pub(super) fn say(&mut self, said: &Value) {
        let mut line = said.to_string();
        line.push('\n');
        self.writing
            .write_all(line.as_bytes())
            .expect("the line is sent");
    }

    pub(super) fn next(&mut self) -> Value {
        let mut line = String::new();
        self.lines.read_line(&mut line).expect("the node answers");
        serde_json::from_str(&line).expect("a line of JSON")
    }
}

fn own_uid() -> u32 {
    rustix::process::geteuid().as_raw()
}

#[tokio::test]
async fn a_worker_is_present_and_speaks_within_its_reach_through_the_node() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    store.start_here("01a1", presence("01a1", "4UHC5Q"), true);
    let worker = dir.path().join("worker").join("socket");
    let (stop, node) = alone_with(&store, &socket, worker_beside(dir.path(), own_uid()));
    let held = store.clone();
    tokio::task::spawn_blocking(move || {
        let mut present = Client::connect(&worker);
        let taken = present.ask(&json!({"Presence": {"presence": presence("01b2", "4UHC5Q")}}));
        assert!(
            taken["Err"]
                .as_str()
                .is_some_and(|why| why.contains("4UHC5Q")),
            "{taken}"
        );

        let mut present = Client::connect(&worker);
        let mut said = presence("01b2", "7WRKR1");
        said["machine"] = json!("tern");
        let held_now = present.ask(&json!({"Presence": {"presence": said}}));
        assert_eq!(held_now, json!({"Ok": "Present"}));
        let kept = held
            .presences()
            .into_iter()
            .find(|kept| kept.session == "01b2")
            .expect("the presence is kept");
        assert_eq!(kept.body.get("machine"), None, "only a link says a machine");
        assert!(kept.lives && kept.elsewhere.is_none(), "it stands here");

        let mut twice = Client::connect(&worker);
        let refused = twice.ask(&json!({"Presence": {"presence": presence("01b2", "7WRKR1")}}));
        assert!(
            refused["Err"].is_string(),
            "one session held twice: {refused}"
        );

        let mut watch = Client::connect(&worker);
        let watching = watch.ask(&json!({"Watch": {"session": "01b2"}}));
        assert_eq!(watching, json!({"Ok": "Watching"}));
        assert_eq!(watch.next(), json!({"MessagesChanged": {"messages": []}}));

        let now = jiff::Timestamp::now().as_millisecond();
        let sent = present.ask(&json!({"Send": {"message": message(now, &["@P9R1KI"], "fyi")}}));
        let id = format!("{now}-7WRKR1-4242-ab12cd");
        assert_eq!(sent["Ok"]["Sent"]["id"], json!(id), "{sent}");
        assert_eq!(
            sent["Ok"]["Sent"]["pid"],
            json!(std::process::id()),
            "the process the socket's peer is, not the id's 4242: {sent}"
        );
        assert_eq!(
            held.message(&id).expect("the message is kept")["text"],
            "hello"
        );
        let again = present.ask(&json!({"Send": {"message": message(now, &["@P9R1KI"], "fyi")}}));
        assert!(
            again["Err"]
                .as_str()
                .is_some_and(|why| why.contains("said already")),
            "{again}"
        );
        let refused =
            present.ask(&json!({"Send": {"message": message(now + 1, &["@P9R1KI"], "hold")}}));
        assert!(refused["Err"].is_string(), "a worker held: {refused}");

        let to_it = message(now + 2, &["#quest/kp0l6a"], "fyi");
        let sent = present.ask(&json!({"Send": {"message": to_it}}));
        assert!(sent["Ok"].is_object(), "{sent}");
        let heard = watch.next();
        assert_eq!(
            heard["Message"]["message"]["id"],
            json!(format!("{}-7WRKR1-4242-ab12cd", now + 2)),
            "its own quest reaches its watch, not the peer it wrote to: {heard}"
        );

        drop(present);
        let began = Instant::now();
        while held.presences().iter().any(|kept| kept.session == "01b2") {
            assert!(
                began.elapsed() < Duration::from_secs(10),
                "the presence was never let go"
            );
            std::thread::sleep(Duration::from_millis(20));
        }
    })
    .await
    .expect("the worker's run");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// Refused a presence because the session's file said it was another's,
// a connection went on holding the session, and speaking as it, though
// the store no longer stood in for it: the node's holding and the
// store's had parted. The refusal ends the hold, as the connection's
// close would, and its next presence is judged as a first one.
#[tokio::test]
async fn a_presence_refused_as_anothers_ends_the_hold_until_its_next_is_taken() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let worker = dir.path().join("worker").join("socket");
    let (stop, node) = alone_with(&store, &socket, worker_beside(dir.path(), own_uid()));
    let held = store.clone();
    tokio::task::spawn_blocking(move || {
        let mut present = Client::connect(&worker);
        let said = json!({"Presence": {"presence": presence("01b2", "7WRKR1")}});
        assert_eq!(present.ask(&said), json!({"Ok": "Present"}));
        let mut said_so_far = 0;
        let mut send = |present: &mut Client| {
            said_so_far += 1;
            let now = jiff::Timestamp::now().as_millisecond() + said_so_far;
            present.ask(&json!({"Send": {"message": message(now, &["@P9R1KI"], "fyi")}}))
        };
        assert!(send(&mut present)["Ok"].is_object(), "it speaks while held");

        // Our round on the change (F23, F25): only the arm that ends the
        // hold was run, and a folder the account may not write refuses
        // as a session another holds does. A refusal that says nothing
        // of whose the session is leaves it held: facts that don't read,
        // a write that fails, and another session it may not be.
        let unkept = |refused: Value| {
            assert!(
                refused["Err"]
                    .as_str()
                    .is_some_and(|why| why.contains("isn't kept")),
                "{refused}"
            );
        };
        let mut unread = presence("01b2", "7WRKR1");
        unread["state"] = json!(7);
        unkept(present.ask(&json!({"Presence": {"presence": unread}})));
        assert!(
            send(&mut present)["Ok"].is_object(),
            "a presence whose facts don't read ended its hold"
        );
        held.refuse_own_presence(std::io::ErrorKind::PermissionDenied);
        unkept(present.ask(&said));
        assert!(
            send(&mut present)["Ok"].is_object(),
            "a presence the store couldn't write ended its hold"
        );
        let woken = json!({"session": "01c3", "addresses": ["7WRKR3"], "hosted": {}});
        held.start_here("01c3", woken, false);
        unkept(present.ask(&json!({"Presence": {"presence": presence("01c3", "7WRKR3")}})));
        assert!(
            send(&mut present)["Ok"].is_object(),
            "refused another session, it lost the one it holds"
        );

        // Another process's file stands over the session.
        let mut anothers = presence("01b2", "7WRKR1");
        anothers["owner"] = json!({"pid": 1});
        held.start_here("01b2", anothers.clone(), true);
        let refused = present.ask(&said);
        assert!(
            refused["Err"]
                .as_str()
                .is_some_and(|why| why.contains("isn't kept")),
            "{refused}"
        );
        let unheld = send(&mut present);
        assert!(
            unheld["Err"]
                .as_str()
                .is_some_and(|why| why.contains("no presence is held")),
            "a session refused as another's still speaks: {unheld}"
        );
        let again = present.ask(&said);
        assert!(
            again["Err"]
                .as_str()
                .is_some_and(|why| why.contains("living or parked")),
            "its next is judged as a first one while the file stands: {again}"
        );

        // The other's file stands for none now, so its next is taken.
        held.start_here("01b2", anothers, false);
        assert_eq!(present.ask(&said), json!({"Ok": "Present"}));
        assert!(send(&mut present)["Ok"].is_object(), "it speaks once held");
    })
    .await
    .expect("the worker's run");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// Our round on the change (F24): under another machine's file the
// presence was refused by the name check, before the store was asked,
// so the hold stood and the connection went on speaking as a session
// the realm read as that machine's.
#[tokio::test]
async fn a_presence_refused_under_another_machines_file_ends_the_hold() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let worker = dir.path().join("worker").join("socket");
    let (stop, node) = alone_with(&store, &socket, worker_beside(dir.path(), own_uid()));
    let held = store.clone();
    tokio::task::spawn_blocking(move || {
        let mut present = Client::connect(&worker);
        let said = json!({"Presence": {"presence": presence("01b2", "7WRKR1")}});
        assert_eq!(present.ask(&said), json!({"Ok": "Present"}));
        let mut said_so_far = 0;
        let mut send = |present: &mut Client| {
            said_so_far += 1;
            let now = jiff::Timestamp::now().as_millisecond() + said_so_far;
            present.ask(&json!({"Send": {"message": message(now, &["@P9R1KI"], "fyi")}}))
        };
        assert!(send(&mut present)["Ok"].is_object(), "it speaks while held");

        // Another machine's file stands over the session, as a link
        // running apart from the node writes one.
        held.start_elsewhere("01b2", "tern", presence("01b2", "7WRKR1"));
        let refused = present.ask(&said);
        assert!(
            refused["Err"]
                .as_str()
                .is_some_and(|why| why.contains("living or parked")),
            "{refused}"
        );
        let unheld = send(&mut present);
        assert!(
            unheld["Err"]
                .as_str()
                .is_some_and(|why| why.contains("no presence is held")),
            "a session that reads as another machine's still speaks: {unheld}"
        );

        // That machine's is let go, so its next is taken.
        held.remove_presence("01b2", "tern").expect("let go");
        assert_eq!(present.ask(&said), json!({"Ok": "Present"}));
        assert!(send(&mut present)["Ok"].is_object(), "it speaks once held");
    })
    .await
    .expect("the worker's run");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

#[tokio::test]
async fn the_worker_socket_answers_its_own_account_and_asks_alone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let worker = dir.path().join("worker").join("socket");
    let (stop, node) = alone_with(&store, &socket, worker_beside(dir.path(), own_uid() + 1));
    let asked = worker.clone();
    tokio::task::spawn_blocking(move || {
        let mut stranger = Client::connect(&asked);
        let refused = stranger.next();
        assert!(
            refused["Err"]
                .as_str()
                .is_some_and(|why| why.contains("account")),
            "{refused}"
        );
    })
    .await
    .expect("the stranger's run");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");

    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let worker = dir.path().join("worker").join("socket");
    let (stop, node) = alone_with(&store, &socket, worker_beside(dir.path(), own_uid()));
    tokio::task::spawn_blocking(move || {
        let mut start = Client::connect(&worker);
        let refused = start.ask(&json!({"Start": {"program": "pi"}}));
        assert!(
            refused["Err"]
                .as_str()
                .is_some_and(|why| why.contains("not an ask")),
            "{refused}"
        );
        let mut sender = Client::connect(&worker);
        let refused = sender.ask(&json!({"Send": {"message": {}}}));
        assert!(
            refused["Err"]
                .as_str()
                .is_some_and(|why| why.contains("opens")),
            "{refused}"
        );
        let mut watch = Client::connect(&worker);
        let refused = watch.ask(&json!({"Watch": {"session": "01b2"}}));
        assert!(
            refused["Err"]
                .as_str()
                .is_some_and(|why| why.contains("present")),
            "{refused}"
        );
        let mut ender = Client::connect(&worker);
        let refused = ender.ask(&json!({"End": {"held": "e0d4"}}));
        assert!(
            refused["Err"]
                .as_str()
                .is_some_and(|why| why.contains("opens")),
            "an end before a presence: {refused}"
        );
        let mut present = Client::connect(&worker);
        let held_now = present.ask(&json!({"Presence": {"presence": presence("01b2", "7WRKR1")}}));
        assert_eq!(held_now, json!({"Ok": "Present"}));
        let refused = present.ask(&json!({"End": {"held": "e0d4"}}));
        assert_eq!(
            refused,
            json!({"Err": "01b2 can't end e0d4: nothing is held here as e0d4"}),
            "a session ends only a hold it runs in"
        );
    })
    .await
    .expect("the worker's run");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

#[test]
fn a_watch_from_a_marker_hears_what_came_after_it() {
    let watch = Watch {
        holding: holding(),
        pid: 1,
        groups: None,
        since: Some("20-7WRKR1-1-b".to_owned()),
    };
    let at = |id: &str, to: &str| -> Message {
        let group = mesh::group_for(to).expect("a group");
        serde_json::from_value(json!({
            "id": id, "at": "", "from": "P9R1KI", "groups": [group], "text": ""
        }))
        .expect("a message")
    };
    assert!(
        !watch.after(&at("19-P9R1KI-1-z", "@7WRKR1")),
        "an earlier time"
    );
    assert!(
        !watch.after(&at("20-7WRKR1-1-a", "@7WRKR1")),
        "the same time, an earlier id"
    );
    assert!(
        watch.after(&at("20-7WRKR1-1-c", "@7WRKR1")),
        "the same time, a later id"
    );
    assert!(watch.after(&at("21-P9R1KI-1-a", "@7WRKR1")), "a later time");
    assert!(
        watch.reaches(&at("21-P9R1KI-1-a", "@7wrkr1")),
        "its own address"
    );
    assert!(
        watch.reaches(&at("21-P9R1KI-1-a", "#quest/kp0l6a")),
        "its own quest"
    );
    assert!(
        !watch.reaches(&at("21-P9R1KI-1-a", "#quest/wcjqsg")),
        "another quest"
    );
    assert!(
        !watch.reaches(&at("21-P9R1KI-1-a", "@P9R1KI")),
        "another peer"
    );
}

/// A worker socket in `dir` whose node holds `5e551011`, the program
/// `4242`, and `b0b0d1ce`, the program `4343`, and whose stand-in for
/// `/proc` says this process runs below `program`, if any.
pub(super) fn worker_within(dir: &Path, program: Option<u32>) -> Given {
    let held = dir.join("held");
    fs::create_dir(&held).expect("the held folder is made");
    for (id, pid) in [("5e551011", 4242), ("b0b0d1ce", 4343)] {
        let keeps = crate::hold::Held {
            id: id.to_owned(),
            command: vec!["pi".to_owned()],
            folder: dir.to_owned(),
            holder: std::process::id(),
            pid,
            parked: false,
            since: "2026-11-28T06:00:00Z".to_owned(),
            windows: Vec::new(),
        };
        let record = serde_json::to_vec(&keeps).expect("a record");
        fs::write(held.join(format!("{id}.json")), record).expect("the record is written");
        // A file, not a socket, so an end signals nothing and only takes
        // the record away.
        fs::write(held.join(format!("{id}.sock")), "").expect("its socket stands");
    }
    let procs = dir.join("proc");
    let client = procs.join(std::process::id().to_string());
    fs::create_dir_all(&client).expect("its folder is made");
    let parent = program.unwrap_or(1);
    fs::write(
        client.join("status"),
        format!("Name:\tpi\nPPid:\t{parent}\n"),
    )
    .expect("its status is written");
    Given {
        held,
        processes: Processes::Folder(procs),
        ..worker_beside(dir, own_uid())
    }
}

#[tokio::test]
async fn a_worker_within_a_hold_is_listed_as_held_by_the_kernels_word() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let worker = dir.path().join("worker").join("socket");
    let (stop, node) = alone_with(&store, &socket, worker_within(dir.path(), Some(4242)));
    let present = tokio::task::spawn_blocking(move || {
        let mut present = Client::connect(&worker);
        // It claims the other hold, which the node passes over.
        let mut claims = presence("01b2", "7WRKR1");
        claims["wake"] = json!("/elsewhere/b0b0d1ce.wake");
        let said = present.ask(&json!({"Presence": {"presence": claims}}));
        assert_eq!(said, json!({"Ok": "Present"}));
        present
    })
    .await
    .expect("the worker's run");
    let listed = super::super::tests::listed_as(socket, "01b2", |one| one.held.is_some()).await;
    assert_eq!(listed.held.as_deref(), Some("5e551011"), "{listed:?}");
    drop(present);
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

#[tokio::test]
async fn a_session_ends_its_own_hold_and_none_other() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let worker = dir.path().join("worker").join("socket");
    let given = worker_within(dir.path(), Some(4242));
    let held = given.held.clone();
    let (stop, node) = alone_with(&store, &socket, given);
    tokio::task::spawn_blocking(move || {
        let mut present = Client::connect(&worker);
        let said = present.ask(&json!({"Presence": {"presence": presence("01b2", "7WRKR1")}}));
        assert_eq!(said, json!({"Ok": "Present"}));
        let refused = present.ask(&json!({"End": {"held": "b0b0d1ce"}}));
        assert_eq!(
            refused,
            json!({"Err": "01b2 can't end b0b0d1ce: it doesn't run in b0b0d1ce"}),
            "a session below one hold can't end another"
        );
        assert!(held.join("b0b0d1ce.json").exists(), "the other hold stands");
        let mut ender = Client::connect(&worker);
        let ending = ender.ask(&json!({"EndOwn": {}}));
        assert_eq!(
            ending,
            json!({"Ok": "Ending"}),
            "it names no hold, yet ends its own"
        );
    })
    .await
    .expect("the worker's run");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

/// That of `sessions`, as a lane in hold 5e551011 read them, its own
/// record is whole and another lane's says who and where it is alone.
fn whole_for_its_own_alone(sessions: &[Value]) {
    let own = sessions
        .iter()
        .find(|one| one["id"] == "01a1")
        .expect("its own");
    assert_eq!(
        own.pointer("/presence/heldAs"),
        Some(&json!("5e551011")),
        "its own record is whole: {own}"
    );
    let another = sessions
        .iter()
        .find(|one| one["address"] == "OTHER1")
        .expect("another lane's");
    let mut fields: Vec<&String> = another.as_object().expect("a record").keys().collect();
    fields.sort();
    assert_eq!(
        fields,
        ["address", "cwd", "machine", "state", "title"],
        "another lane's is who and where it is alone: {another}"
    );
    assert_eq!(another["cwd"], "/world/trees/other", "and where it works");
}

#[tokio::test]
async fn a_session_in_a_hold_reads_the_cells_of_its_own_machine_alone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    // The reading lane's own session runs in hold 5e551011, as its pid
    // 4242 does; another lane's here says what it was told and said.
    let mut own = presence("01a1", "4UHC5Q");
    own[mesh::HELD_AS] = json!("5e551011");
    store.start_here("01a1", own, true);
    let mut another = presence("01b2", "OTHER1");
    another["cwd"] = json!("/world/trees/other");
    another["title"] = json!("Another Lane");
    another["said"] = json!("a word of its own");
    another["prompt"] = json!("what it was told");
    store.start_here("01b2", another, true);
    let mut far = presence("02f9", "FAR001");
    far["machine"] = json!("tern");
    store
        .put_presence("02f9", "tern", &far)
        .expect("a session of tern's is kept");
    let worker = dir.path().join("worker").join("socket");
    let (stop, node) = alone_with(&store, &socket, worker_within(dir.path(), Some(4242)));
    tokio::task::spawn_blocking(move || {
        let began = Instant::now();
        let cells = loop {
            let mut reader = Client::connect(&worker);
            let read = reader.ask(&json!({"Cells": {}}));
            let sessions = read["Ok"]["Cells"]["sessions"].as_array().cloned();
            let both = |sessions: &Vec<Value>| {
                sessions.iter().any(|one| one["id"] == "01a1")
                    && sessions.iter().any(|one| one["address"] == "OTHER1")
            };
            if sessions.is_some_and(|sessions| both(&sessions)) {
                break read["Ok"]["Cells"].clone();
            }
            assert!(
                began.elapsed() < Duration::from_secs(10),
                "its own session was never read: {read}"
            );
            std::thread::sleep(Duration::from_millis(20));
        };
        let machines: Vec<&Value> = cells["machines"]
            .as_array()
            .expect("its machines")
            .iter()
            .map(|machine| &machine["name"])
            .collect();
        assert_eq!(machines, ["skiff"], "its own machine alone: {cells}");
        let sessions = cells["sessions"].as_array().expect("its sessions");
        assert!(
            sessions.iter().all(|one| one["machine"] == "skiff"),
            "no session of another machine's: {cells}"
        );
        whole_for_its_own_alone(sessions);
        assert_eq!(
            cells.get("teams"),
            None,
            "no team, which would name sessions elsewhere"
        );
        assert_eq!(cells["realm"], "work", "the realm they are of");
    })
    .await
    .expect("the worker's run");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");

    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let worker = dir.path().join("worker").join("socket");
    let (stop, node) = alone_with(&store, &socket, worker_within(dir.path(), None));
    tokio::task::spawn_blocking(move || {
        let mut reader = Client::connect(&worker);
        let refused = reader.ask(&json!({"Cells": {}}));
        assert_eq!(
            refused,
            json!({"Err": "this process runs in no hold here"}),
            "only a session the node holds reads its cells"
        );
        let mut wider = Client::connect(&worker);
        let refused = wider.ask(&json!({"Cells": {"realm": "home"}}));
        assert!(
            refused["Err"]
                .as_str()
                .is_some_and(|why| why.contains("names nothing")),
            "a read names nothing: {refused}"
        );
    })
    .await
    .expect("the worker's run");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

#[tokio::test]
async fn a_process_below_no_hold_ends_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let worker = dir.path().join("worker").join("socket");
    let given = worker_within(dir.path(), None);
    let held = given.held.clone();
    let (stop, node) = alone_with(&store, &socket, given);
    tokio::task::spawn_blocking(move || {
        let mut ender = Client::connect(&worker);
        let refused = ender.ask(&json!({"EndOwn": {}}));
        assert_eq!(refused, json!({"Err": "this process runs in no hold here"}));
        let mut present = Client::connect(&worker);
        let said = present.ask(&json!({"Presence": {"presence": presence("01b2", "7WRKR1")}}));
        assert_eq!(said, json!({"Ok": "Present"}));
        let refused = present.ask(&json!({"EndOwn": {}}));
        assert_eq!(refused, json!({"Err": "this process runs in no hold here"}));
        for id in ["5e551011", "b0b0d1ce"] {
            assert!(held.join(format!("{id}.json")).exists(), "{id} stands");
        }
    })
    .await
    .expect("the worker's run");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}
