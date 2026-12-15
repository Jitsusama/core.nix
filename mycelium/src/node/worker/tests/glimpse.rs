//! A glimpse a session asks at the worker socket: a short reading of
//! what a daemon this node was given serves, handed back as that
//! daemon wrote it, and each refusal of one in the page's words.

use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::super::super::Given;
use super::super::super::tests::alone_with;
use super::leases::refuses;
use super::{Client, said_starting};
use crate::node::glimpse::{self, Glimpses};
use crate::node::tests::P4242;
use crate::store::memory::Memory;

/// How long a case waits on what it is owed before it fails, in place
/// of hanging.
const PATIENCE: Duration = Duration::from_secs(30);

/// What a daemon does once it has heard its asker's one line.
enum Then {
    /// Writes these, as they are, and hangs up.
    Hangs(Vec<Vec<u8>>),
    /// Writes these, as they are, and holds the connection open past
    /// any glimpse.
    Holds(Vec<Vec<u8>>),
}

/// A daemon serving on a thread of its own, which holds what it was
/// told to hold until its case lets it go.
struct Serving {
    reading: JoinHandle<Vec<String>>,
    /// Dropped, it lets go of what the daemon holds.
    holding: mpsc::Sender<()>,
}

impl Serving {
    /// Whether the daemon still serves, holding what it was told to.
    fn holds(&self) -> bool {
        !self.reading.is_finished()
    }

    /// Lets go of what the daemon holds, and hands back each line it
    /// heard.
    fn heard(self) -> Vec<String> {
        drop(self.holding);
        self.reading.join().expect("the daemon ran")
    }
}

/// A daemon at `socket` that answers `connections` connections, each
/// as `then` says once it has heard a line.
fn daemon(socket: &Path, connections: usize, then: Then) -> Serving {
    daemon_telling(socket, connections, then).0
}

/// A daemon as [`daemon`] is, that also tells on the channel handed
/// back each time it has heard a line, before it answers it.
fn daemon_telling(socket: &Path, connections: usize, then: Then) -> (Serving, mpsc::Receiver<()>) {
    let listener = UnixListener::bind(socket).expect("the daemon's socket binds");
    let (heard_one, told) = mpsc::channel();
    let (holding, held_until) = mpsc::channel::<()>();
    let reading = std::thread::spawn(move || {
        let mut heard = Vec::new();
        let mut held = Vec::new();
        for _ in 0..connections {
            let (stream, _) = listener.accept().expect("a connection");
            let mut lines = BufReader::new(stream.try_clone().expect("the stream clones"));
            let mut line = String::new();
            lines.read_line(&mut line).expect("a line is heard");
            heard.push(line.trim_end_matches('\n').to_owned());
            // A daemon no test listens to is told to nobody, and that
            // is no fault of the daemon.
            let _ = heard_one.send(());
            let mut writing = stream;
            let (says, holds) = match &then {
                Then::Hangs(says) => (says, false),
                Then::Holds(says) => (says, true),
            };
            for said in says {
                // The node may hang up first, so a write past its
                // reading fails, and that is no fault of the daemon.
                let _ = writing.write_all(said);
            }
            if holds {
                held.push(writing);
            }
        }
        // A connection held stays open until its case lets it go, past
        // the five seconds a glimpse reads, so the node is the one to
        // end it. Its case said nothing, it ends at its patience.
        if !held.is_empty() {
            let _ = held_until.recv_timeout(PATIENCE);
        }
        heard
    });
    (Serving { reading, holding }, told)
}

/// A daemon a node is given: its name, the kinds it reads of it and
/// its socket.
type Daemon<'a> = (&'a str, &'a [&'a str], PathBuf);

/// A node of skiff whose session asks from the hold of 5e551011,
/// given the daemons `glimpses`.
fn node_given(dir: &Path, glimpses: Vec<Daemon>) -> Given {
    given_within(dir, Some(P4242), glimpses)
}

/// A node of skiff whose session's process runs below `program`,
/// given the daemons `glimpses`.
fn given_within(dir: &Path, program: Option<u32>, glimpses: Vec<Daemon>) -> Given {
    let glimpses = glimpses
        .into_iter()
        .map(|(name, kinds, socket)| glimpse::Daemon {
            name: name.to_owned(),
            kinds: kinds.iter().map(|kind| (*kind).to_owned()).collect(),
            socket,
        })
        .collect();
    Given {
        glimpses,
        ..super::worker_within(dir, program)
    }
}

/// The daemon `name`, read of `kinds` at `socket`.
fn given<'a>(name: &'a str, kinds: &'a [&'a str], socket: PathBuf) -> Daemon<'a> {
    (name, kinds, socket)
}

/// Whether a node begins a glimpse for each of `holds` in turn, while
/// those it began stand.
fn begun(holds: &[&str]) -> Vec<Result<(), String>> {
    let glimpses = Glimpses::new(Vec::new());
    let mut out = Vec::new();
    holds
        .iter()
        .map(|held| {
            (glimpses.begin(held, "skiff"))
                .map(|one| out.push(one))
                .map_err(|(_, why)| why)
        })
        .collect()
}

/// What the worker socket at `worker` answers `asked`, each on a
/// connection of its own.
async fn answers(worker: PathBuf, asked: Vec<Value>) -> Vec<Value> {
    tokio::task::spawn_blocking(move || {
        asked
            .iter()
            .map(|one| Client::connect(&worker).ask(one))
            .collect()
    })
    .await
    .expect("the worker's side ran")
}

/// The glimpse of skiff's daemon `agents`, of `kinds` and, where one
/// is named, `place`.
fn glimpse(kinds: &[&str], place: Option<&str>) -> Value {
    let mut asked = json!({"on": "skiff", "of": "agents", "kinds": kinds});
    if let Some(place) = place {
        asked["place"] = json!(place);
    }
    json!({ "Glimpse": asked })
}

/// What a glimpse of skiff's `agents` that read `lines`, ended for
/// `why`, is answered.
fn glimpsed(lines: &[&str], why: &str) -> Value {
    json!({"Ok": {"Glimpsed": {"on": "skiff", "of": "agents", "lines": lines, "ended": why}}})
}

#[tokio::test]
async fn a_glimpse_is_what_the_daemon_wrote_to_one_watch_until_it_hung_up() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let agents = dir.path().join("agents.sock");
    let daemon = daemon(
        &agents,
        1,
        Then::Hangs(vec![b"{\"a\":1}\n".to_vec(), b"{\"b\":2}\n".to_vec()]),
    );
    let given = node_given(
        dir.path(),
        vec![given("agents", &["sessions", "turns"], agents)],
    );
    let (stop, node) = alone_with(&Memory::default(), &socket, given);
    let worker = dir.path().join("worker").join("socket");
    let asked = glimpse(&["sessions", "turns"], Some("heron:3"));
    let answered = answers(worker, vec![asked]).await;
    assert_eq!(
        answered,
        [glimpsed(&["{\"a\":1}", "{\"b\":2}"], "closed")],
        "the lines it wrote, whole and in order, until it hung up"
    );
    assert_eq!(
        daemon.heard(),
        [r#"{"id":1,"ask":"watch","kind":["sessions","turns"],"place":"heron:3","every":2000}"#],
        "it was asked one watch of what was asked, and nothing else"
    );
    drop(stop);
    node.await.expect("the node ended").expect("it ended well");
}

#[tokio::test]
async fn three_lines_end_a_glimpse_and_one_asked_of_no_place_names_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let agents = dir.path().join("agents.sock");
    let says = ["1\n", "2\n", "3\n", "4\n"]
        .map(|line| line.as_bytes().to_vec())
        .to_vec();
    let daemon = daemon(&agents, 1, Then::Holds(says));
    let given = node_given(dir.path(), vec![given("agents", &["sessions"], agents)]);
    let (stop, node) = alone_with(&Memory::default(), &socket, given);
    let worker = dir.path().join("worker").join("socket");
    let answered = answers(worker, vec![glimpse(&["sessions"], None)]).await;
    assert_eq!(
        answered,
        [glimpsed(&["1", "2", "3"], "lines")],
        "three lines and no more"
    );
    assert!(
        daemon.holds(),
        "answered once the third was read, while the daemon still held its connection open"
    );
    assert_eq!(
        daemon.heard(),
        [r#"{"id":1,"ask":"watch","kind":["sessions"],"every":2000}"#],
        "no place is named to the daemon where none was asked"
    );
    drop(stop);
    node.await.expect("the node ended").expect("it ended well");
}

#[tokio::test]
async fn a_line_past_the_bytes_or_no_text_ends_a_glimpse_before_it() {
    let past = [vec![b'b'; 262_144], b"\n".to_vec()].concat();
    for (last, why) in [(past, "size"), (b"\xff\xfe\n".to_vec(), "unread")] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let socket = dir.path().join("mycelium").join("work.sock");
        let agents = dir.path().join("agents.sock");
        let daemon = daemon(&agents, 1, Then::Holds(vec![b"a\n".to_vec(), last]));
        let given = node_given(dir.path(), vec![given("agents", &["sessions"], agents)]);
        let (stop, node) = alone_with(&Memory::default(), &socket, given);
        let worker = dir.path().join("worker").join("socket");
        let answered = answers(worker, vec![glimpse(&["sessions"], None)]).await;
        assert_eq!(
            answered,
            [glimpsed(&["a"], why)],
            "the line before it, and it left out ({why})"
        );
        drop(daemon);
        drop(stop);
        node.await.expect("the node ended").expect("it ended well");
    }
}

#[tokio::test]
async fn a_daemon_that_says_nothing_in_five_seconds_is_a_glimpse_of_no_lines() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let agents = dir.path().join("agents.sock");
    let _daemon = daemon(&agents, 1, Then::Holds(Vec::new()));
    let given = node_given(dir.path(), vec![given("agents", &["sessions"], agents)]);
    let (stop, node) = alone_with(&Memory::default(), &socket, given);
    let worker = dir.path().join("worker").join("socket");
    let began = Instant::now();
    let answered = answers(worker, vec![glimpse(&["sessions"], None)]).await;
    assert_eq!(
        answered,
        [glimpsed(&[], "time")],
        "an answer, and no refusal"
    );
    let took = began.elapsed();
    assert!(
        took >= Duration::from_secs(5),
        "answered no sooner than five seconds: {took:?}"
    );
    drop(stop);
    node.await.expect("the node ended").expect("it ended well");
}

#[tokio::test]
async fn an_ask_past_its_bounds_is_refused_saying_which_key_and_its_bound() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    // No daemon listens here, so one asked of would be refused for it.
    let agents = dir.path().join("agents.sock");
    let given = node_given(dir.path(), vec![given("agents", &["sessions"], agents)]);
    let (stop, node) = alone_with(&Memory::default(), &socket, given);
    let worker = dir.path().join("worker").join("socket");
    let on = "a glimpse's `on` is 1 to 64 letters, digits, `-`, `_` and `.`";
    let of = "a glimpse's `of` is 1 to 32 lowercase letters, digits and `-`";
    let kinds = "a glimpse's `kinds` are 1 to 4 kinds and none twice, each 1 to 32 \
                 lowercase letters, digits and `-`";
    let place = "a glimpse's `place` is 1 to 64 letters, digits, `-`, `_`, `.` and `:`";
    let long = "k".repeat(33);
    let longer = "s".repeat(65);
    let cases = [
        (
            json!({"on": "skiff\nwren", "of": "agents", "kinds": ["a"]}),
            on,
        ),
        (json!({"on": "", "of": "agents", "kinds": ["a"]}), on),
        (json!({"on": longer, "of": "agents", "kinds": ["a"]}), on),
        (
            json!({"on": "skiff", "of": "Agents", "kinds": ["sessions"]}),
            of,
        ),
        (json!({"on": "skiff", "of": "", "kinds": ["sessions"]}), of),
        (
            json!({"on": "skiff", "of": long, "kinds": ["sessions"]}),
            of,
        ),
        (json!({"on": "skiff", "of": "agents", "kinds": []}), kinds),
        (
            json!({"on": "skiff", "of": "agents", "kinds": ["a", "b", "c", "d", "e"]}),
            kinds,
        ),
        (
            json!({"on": "skiff", "of": "agents", "kinds": ["a", "a"]}),
            kinds,
        ),
        (
            json!({"on": "skiff", "of": "agents", "kinds": [long]}),
            kinds,
        ),
        (
            json!({"on": "skiff", "of": "agents", "kinds": ["a"], "place": "a b"}),
            place,
        ),
        (
            json!({"on": "skiff", "of": "agents", "kinds": ["a"], "place": ""}),
            place,
        ),
        (
            json!({"on": "skiff", "of": "agents", "kinds": ["a"], "place": longer}),
            place,
        ),
    ];
    let asked = cases
        .iter()
        .map(|(one, _)| json!({ "Glimpse": one }))
        .collect();
    let answered = answers(worker, asked).await;
    for ((asked, why), answer) in cases.iter().zip(&answered) {
        assert_eq!(
            answer,
            &json!({ "Err": why }),
            "{asked} is refused for its bound"
        );
    }
    drop(stop);
    node.await.expect("the node ended").expect("it ended well");
}

#[tokio::test]
async fn a_daemon_or_kind_not_given_is_refused_naming_what_was() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let daemons = vec![
        given(
            "agents",
            &["sessions", "turns"],
            dir.path().join("agents.sock"),
        ),
        given("mail", &["inbox"], dir.path().join("mail.sock")),
    ];
    let (stop, node) = alone_with(&Memory::default(), &socket, node_given(dir.path(), daemons));
    let worker = dir.path().join("worker").join("socket");
    let asked = vec![
        json!({"Glimpse": {"on": "skiff", "of": "notes", "kinds": ["pages"]}}),
        json!({"Glimpse": {"on": "skiff", "of": "agents", "kinds": ["sessions", "keys"]}}),
    ];
    let answered = answers(worker, asked).await;
    assert_eq!(
        answered,
        [
            json!({"Err": "skiff's node was given no daemon named notes to glimpse; it was \
                           given: agents, mail"}),
            json!({"Err": "skiff's node reads no keys of its daemon agents; it reads of it: \
                           sessions, turns"}),
        ],
        "each names what the node was given, in its order"
    );
    drop(stop);
    node.await.expect("the node ended").expect("it ended well");
}

#[tokio::test]
async fn a_node_given_no_daemon_refuses_every_glimpse() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let (stop, node) = alone_with(
        &Memory::default(),
        &socket,
        node_given(dir.path(), Vec::new()),
    );
    let worker = dir.path().join("worker").join("socket");
    let answered = answers(worker, vec![glimpse(&["sessions"], None)]).await;
    assert_eq!(
        answered,
        [
            json!({"Err": "skiff's node was given no daemon to glimpse: ask of a machine whose \
                        node was"})
        ],
        "refused, naming nothing"
    );
    drop(stop);
    node.await.expect("the node ended").expect("it ended well");
}

// Each node paces its own lines (`Glimpses`), and the log keeps the
// lines said on this thread alone (`lines::said`), so the line counted
// is this test's own.
#[tokio::test]
async fn a_daemon_not_at_its_socket_is_refused_and_said_once_in_the_log() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let agents = dir.path().join("agents.sock");
    let given = node_given(dir.path(), vec![given("agents", &["sessions"], agents)]);
    let (stop, node) = alone_with(&Memory::default(), &socket, given);
    let worker = dir.path().join("worker").join("socket");
    let answered = answers(worker, vec![glimpse(&["sessions"], Some("heron:3"))]).await;
    let why = "skiff's daemon agents didn't answer at its socket: ask again once it runs there";
    assert_eq!(
        answered,
        [json!({ "Err": why })],
        "refused, and nothing waited on"
    );
    assert_eq!(
        said_starting("a glimpse of agents was refused"),
        [format!("a glimpse of agents was refused: {why}")],
        "said once, with the daemon and why, and never the place asked of"
    );
    drop(stop);
    node.await.expect("the node ended").expect("it ended well");
}

#[tokio::test]
async fn a_session_has_one_glimpse_out_at_a_time() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let agents = dir.path().join("agents.sock");
    let (_daemon, heard) = daemon_telling(&agents, 1, Then::Holds(Vec::new()));
    let given = node_given(dir.path(), vec![given("agents", &["sessions"], agents)]);
    let (stop, node) = alone_with(&Memory::default(), &socket, given);
    let worker = dir.path().join("worker").join("socket");
    let asked = glimpse(&["sessions"], None);
    tokio::task::spawn_blocking(move || {
        let mut first = Client::connect(&worker);
        first.say(&asked);
        heard
            .recv_timeout(PATIENCE)
            .expect("the daemon hears the first glimpse, so it is out");
        let second = Client::connect(&worker).ask(&asked);
        assert!(
            refuses(
                &second,
                "this session's last glimpse is still out: ask again once it is answered, 15 \
                 seconds on at the most"
            ),
            "a second while the first is out is refused at once: {second}"
        );
        assert_eq!(first.next(), glimpsed(&[], "time"), "the first is answered");
    })
    .await
    .expect("the worker's side ran");
    drop(stop);
    node.await.expect("the node ended").expect("it ended well");
}

#[tokio::test]
async fn a_glimpse_begun_under_two_seconds_after_the_last_is_refused() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let agents = dir.path().join("agents.sock");
    let daemon = daemon(&agents, 1, Then::Hangs(Vec::new()));
    let given = node_given(dir.path(), vec![given("agents", &["sessions"], agents)]);
    let (stop, node) = alone_with(&Memory::default(), &socket, given);
    let worker = dir.path().join("worker").join("socket");
    let asked = glimpse(&["sessions"], None);
    let answered = answers(worker, vec![asked.clone(), asked]).await;
    assert_eq!(
        answered,
        [
            glimpsed(&[], "closed"),
            json!({"Err": "this session began a glimpse under 2 seconds ago: ask again in 2 \
                           seconds"}),
        ],
        "the first read, the second refused with nothing asked of the daemon"
    );
    assert_eq!(daemon.heard().len(), 1, "asked once");
    drop(stop);
    node.await.expect("the node ended").expect("it ended well");
}

#[tokio::test]
async fn a_glimpse_of_a_machine_this_node_doesnt_link_is_refused() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let given = node_given(dir.path(), Vec::new());
    let (stop, node) = alone_with(&Memory::default(), &socket, given);
    let worker = dir.path().join("worker").join("socket");
    let asked = json!({"Glimpse": {"on": "wren", "of": "agents", "kinds": ["sessions"]}});
    let answered = answers(worker, vec![asked]).await;
    assert_eq!(
        answered,
        [json!({"Err": "no link stands with wren: ask again once one does"})],
        "refused, though this node was given no daemon of its own"
    );
    drop(stop);
    node.await.expect("the node ended").expect("it ended well");
}

#[tokio::test]
async fn a_glimpse_on_the_connection_that_holds_a_presence_is_refused() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let agents = dir.path().join("agents.sock");
    let given = node_given(dir.path(), vec![given("agents", &["sessions"], agents)]);
    let (stop, node) = alone_with(&Memory::default(), &socket, given);
    let worker = dir.path().join("worker").join("socket");
    tokio::task::spawn_blocking(move || {
        let mut client = Client::connect(&worker);
        let present =
            client.ask(&json!({"Presence": {"presence": super::presence("01b2", "7WRKR1")}}));
        assert_eq!(present, json!({"Ok": "Present"}), "its presence is held");
        let answer = client.ask(&glimpse(&["sessions"], None));
        assert_eq!(
            answer,
            json!({"Err": "a watch or a read is asked on a connection of its own"}),
            "refused as a watch or a read is there"
        );
    })
    .await
    .expect("the worker's side ran");
    drop(stop);
    node.await.expect("the node ended").expect("it ended well");
}

#[tokio::test]
async fn a_process_in_no_hold_is_refused_a_glimpse_as_it_is_who_started_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let agents = dir.path().join("agents.sock");
    let given = given_within(
        dir.path(),
        None,
        vec![given("agents", &["sessions"], agents)],
    );
    let (stop, node) = alone_with(&Memory::default(), &socket, given);
    let worker = dir.path().join("worker").join("socket");
    let asked = vec![json!({"StartedOwn": {}}), glimpse(&["sessions"], None)];
    let [who_started, glimpsed]: [Value; 2] = answers(worker, asked)
        .await
        .try_into()
        .expect("an answer to each ask");
    assert!(
        who_started["Err"].is_string(),
        "who started its hold is refused: {who_started}"
    );
    assert_eq!(glimpsed, who_started, "and a glimpse in the same words");
    drop(stop);
    node.await.expect("the node ended").expect("it ended well");
}

#[tokio::test]
async fn a_last_line_the_daemon_hung_up_before_ending_is_read() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let agents = dir.path().join("agents.sock");
    let _daemon = daemon(&agents, 1, Then::Hangs(vec![b"one\ntwo".to_vec()]));
    let given = node_given(dir.path(), vec![given("agents", &["sessions"], agents)]);
    let (stop, node) = alone_with(&Memory::default(), &socket, given);
    let worker = dir.path().join("worker").join("socket");
    let answered = answers(worker, vec![glimpse(&["sessions"], None)]).await;
    assert_eq!(
        answered,
        [glimpsed(&["one", "two"], "closed")],
        "each line it wrote, the last without its end"
    );
    drop(stop);
    node.await.expect("the node ended").expect("it ended well");
}

#[test]
fn a_node_reads_four_glimpses_at_once_and_refuses_a_fifth() {
    let at_once = "skiff reads 4 glimpses at once, the most: ask again in a few seconds";
    assert_eq!(
        begun(&["a", "b", "c", "d", "e"]),
        [Ok(()), Ok(()), Ok(()), Ok(()), Err(at_once.to_owned())],
        "four holds begin one each, and a fifth is refused at once"
    );
}

// The log keeps the lines said on this thread alone (`lines::said`),
// so the lines counted are this test's own.
#[tokio::test]
async fn names_an_asker_made_up_make_one_log_line_for_each_kind_of_reason() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let agents = dir.path().join("agents.sock");
    let given = node_given(dir.path(), vec![given("agents", &["sessions"], agents)]);
    let (stop, node) = alone_with(&Memory::default(), &socket, given);
    let worker = dir.path().join("worker").join("socket");
    let asked = [
        ("skiff", "made-up-a"),
        ("skiff", "made-up-b"),
        ("skiff", "made-up-c"),
        ("osprey", "agents"),
        ("egret", "agents"),
    ]
    .map(|(on, of)| json!({"Glimpse": {"on": on, "of": of, "kinds": ["sessions"]}}));
    let answered = answers(worker, asked.to_vec()).await;
    assert!(
        answered.iter().all(|one| one.get("Err").is_some()),
        "each is refused: {answered:?}"
    );
    let said: Vec<String> = said_starting("a glimpse")
        .into_iter()
        .filter(|line| {
            ["made-up", "osprey", "egret"]
                .iter()
                .any(|name| line.contains(name))
        })
        .collect();
    assert_eq!(
        said,
        [
            "a glimpse was refused: skiff's node was given no daemon named made-up-a to \
             glimpse; it was given: agents",
            "a glimpse of agents was refused: no link stands with osprey: ask again once one \
             does",
        ],
        "one line for a daemon not given and one for another machine, the first of each"
    );
    drop(stop);
    node.await.expect("the node ended").expect("it ended well");
}
