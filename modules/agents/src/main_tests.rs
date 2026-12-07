use std::io::{BufRead, BufReader, ErrorKind, Write};
use std::os::unix::net::{UnixListener, UnixStream};

use agents::floor::{Lift, Whose};

use super::*;

/// A making the floor holds is owed within the floor, so the loop wakes
/// for it though nothing more is said: left to its minute, a session's
/// step heard just after a making would show a minute late.
#[test]
fn the_loop_wakes_for_a_making_the_floor_holds() {
    let start = Instant::now();
    let (still, inputs) = (Still::default(), Inputs::default());
    let mut floor = Floor::default();
    let idle = wait((&still, &floor), &inputs, start);
    floor.makes(true, Lift::None, start);
    floor.made(start);
    let held = floor.makes(true, Lift::None, start + Duration::from_millis(100));
    let owed = wait(
        (&still, &floor),
        &inputs,
        start + Duration::from_millis(100),
    );
    assert_eq!(
        (idle >= Duration::from_secs(1), held, owed),
        (true, false, Duration::from_millis(900)),
        "a second or more with nothing owed, the second move held, and woken when the floor \
         is up"
    );
}

/// The launcher opening on Agents is heard by the loop as Joel's, so the
/// floor holds nothing back from it: its watch, paced while shut, is kept
/// on with no pace, and only that is heard, not the watch beginning.
#[test]
fn a_watch_dropping_its_pace_is_heard_as_joels_and_its_beginning_isnt() {
    let folder = std::env::temp_dir().join(format!("agents-opening-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("a folder for the socket");
    let shared = Shared::new(DOMAIN, Box::new(|_| None));
    let (told, heard) = mpsc::channel();
    openings_for_the_shell(&shared, told);
    let socket = folder.join("agents.sock");
    let listener = serve::listen(&socket).expect("the daemon's socket");
    serve::accept(shared, listener);
    let mut asking = UnixStream::connect(&socket).expect("the daemon takes a connection");
    let mut reading = BufReader::new(asking.try_clone().expect("the connection read too"));
    // Asks are answered in turn, so once health is, the watch before it
    // was taken.
    let mut asked = |watch: &Value| {
        writeln!(asking, "{watch}").expect("the watch is asked");
        writeln!(asking, "{}", json!({"id": "after", "ask": "health"})).expect("health is");
        let mut line = String::new();
        while !line.contains("\"after\"") {
            line.clear();
            reading.read_line(&mut line).expect("an answer");
        }
    };
    let open = json!({"id": "rows", "ask": "watch", "kind": "row", "place": "agents"});
    let mut shut = open.clone();
    shut["every"] = json!(10_000);
    asked(&shut);
    let begun = heard.try_recv().is_err();
    asked(&open);
    let opened = heard.try_recv().map(|said| said.whose() == Whose::His);
    assert_eq!(
        (begun, opened.ok(), heard.try_recv().is_err()),
        (true, Some(true), true),
        "nothing heard as the shut launcher's watch began, then the opening, his, once"
    );
    let _ = std::fs::remove_dir_all(&folder);
}

/// What a line told, a want answered or a row's act changes comes back
/// through the node's watches, the fleet's own road, so the loop is told
/// Joel asked: held to the floor, what he did would show a second late.
#[test]
fn a_line_told_an_answer_and_a_rows_act_are_each_heard_as_joels_ask() {
    let (told, heard) = mpsc::channel();
    let own = own(
        told,
        None,
        Routes::default(),
        (Landings::default(), Wants::default()),
        std::env::temp_dir().join("agents-asked-feedback"),
    );
    let asks = [
        json!({"ask": "tell"}),
        json!({"ask": "answer", "address": "ABCDEF"}),
        json!({"ask": "talk", "address": "ABCDEF", "text": "go on"}),
        json!({"ask": "health"}),
    ];
    let heard_as: Vec<Option<Whose>> = asks
        .iter()
        .map(|ask| {
            let _ = own(ask);
            let said: Vec<Heard> = heard.try_iter().collect();
            matches!(said[..], [Heard::Asked]).then(|| said[0].whose())
        })
        .collect();
    assert_eq!(
        heard_as,
        [Some(Whose::His), Some(Whose::His), Some(Whose::His), None],
        "a tell, an answer and a talk each heard once as his ask, though the node took \
         none of them, and an ask that isn't one of those unheard"
    );
}

/// The daemon's own socket, served as `serve` serves it, refuses a
/// sprout from a process that isn't the shell's, this test's, asks
/// the node nothing, and keeps nothing of a start it names, nor takes
/// its word that one was told. Which are kept it answers anyone, from
/// the file as it was read before the socket listened.
#[test]
fn the_daemons_socket_takes_no_sprout_from_anyone_but_the_shell() {
    let folder = std::env::temp_dir().join(format!("agents-sprouts-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("a folder for the sockets");
    // A node that would take any ask, so one that reached it shows.
    let at_node = folder.join("node.sock");
    let node = UnixListener::bind(&at_node).expect("a node's socket");
    node.set_nonblocking(true).expect("the node never waits");
    let shared = Shared::new(DOMAIN, Box::new(|_| None));
    let (told, heard) = mpsc::channel();
    let keeping = Keeping::read(&folder.join(starts::FILE), clock::now_ms());
    keeping
        .change(|kept| kept.begun("a-0", clock::now_ms()))
        .expect("a start kept");
    let stood = Arc::new(starts_stopped::Told::new(told.clone()));
    sprouts_for_the_shell(
        &shared,
        Some(at_node),
        keeping,
        told,
        (stood, Said::default()),
    );
    let socket = folder.join("agents.sock");
    let listener = serve::listen(&socket).expect("the daemon's socket");
    serve::accept(shared, listener);
    let mut asking = UnixStream::connect(&socket).expect("the daemon takes a connection");
    let ask = json!({"id": 1, "ask": sprout::ASK, "text": "https://github.com/o/r/issues/7",
        "start": "a-1"});
    writeln!(asking, "{ask}").expect("the sprout is asked");
    let ask = json!({"id": 2, "ask": starts::TOLD, "starts": ["a-0"]});
    writeln!(asking, "{ask}").expect("the told is asked");
    let ask = json!({"id": 3, "ask": starts::KEPT, "starts": ["a-9", "a-0", "a-1"]});
    writeln!(asking, "{ask}").expect("which are kept is asked");
    let mut reading = BufReader::new(&asking);
    let mut answer_to = |what: &str| {
        let mut line = String::new();
        reading.read_line(&mut line).expect(what);
        serde_json::from_str::<Value>(&line).expect("one line of JSON")
    };
    let mut answers = [
        answer_to("an answer"),
        answer_to("a second answer"),
        answer_to("a third answer"),
    ];
    // Each is answered on a thread of its own, so in any order.
    answers.sort_by_key(|one| one["id"].as_u64());
    let [answer, told_answer, kept_answer] = answers;
    assert_eq!(
        kept_answer["kept"],
        json!(["a-0"]),
        "kept, as the file says, with its told refused: {kept_answer}"
    );
    assert_eq!(
        told_answer["error"]["code"], "untold",
        "took a told: {told_answer}"
    );
    // Both are answered after all they tell the loop.
    assert!(
        heard.try_recv().is_err(),
        "the loop was told of another's start"
    );
    let why = answer["error"]["message"].as_str().unwrap_or_default();
    // The lent builders run Linux 6.1, where who asked can't be told;
    // there that refusal is what's held to.
    assert!(
        why == "only the launcher starts new work here" || why.contains("names no peer by pidfd"),
        "refused, saying why: {answer}"
    );
    assert!(
        node.accept()
            .is_err_and(|error| error.kind() == ErrorKind::WouldBlock),
        "the node was never asked"
    );
    let _ = std::fs::remove_dir_all(&folder);
}

/// Let Them Start on the daemon's own socket, from a connection that
/// isn't the shell's (this test's), asks the node nothing, so no agent
/// lifts the stop on itself by asking the daemon.
#[test]
fn the_daemons_socket_lets_no_one_but_the_shell_lift_the_stop() {
    let folder = std::env::temp_dir().join(format!("agents-lift-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("a folder for the sockets");
    let at_node = folder.join("node.sock");
    let node = UnixListener::bind(&at_node).expect("a node's socket");
    node.set_nonblocking(true).expect("the node never waits");
    let shared = Shared::new(DOMAIN, Box::new(|_| None));
    let (told, heard) = mpsc::channel();
    let stood = Arc::new(starts_stopped::Told::new(told.clone()));
    let keeping = Keeping::read(&folder.join(starts::FILE), clock::now_ms());
    let words = Words::from_vocabulary(include_str!("../tests/words.json"))
        .expect("the launcher's words read");
    sprouts_for_the_shell(&shared, Some(at_node), keeping, told, (stood, words.starts));
    let socket = folder.join("agents.sock");
    let listener = serve::listen(&socket).expect("the daemon's socket");
    serve::accept(shared, listener);
    let mut asking = UnixStream::connect(&socket).expect("the daemon takes a connection");
    writeln!(asking, "{}", json!({"id": 1, "ask": starts_stopped::ASK}))
        .expect("Let Them Start is asked");
    let mut line = String::new();
    BufReader::new(&asking)
        .read_line(&mut line)
        .expect("an answer");
    let answer: Value = serde_json::from_str(&line).expect("one line of JSON");
    assert_eq!(
        answer["error"]["message"], "agents start again only from your own Return in the launcher",
        "refused in its own words, whatever the kernel lets be told of who asked: {answer}"
    );
    assert!(
        node.accept()
            .is_err_and(|error| error.kind() == ErrorKind::WouldBlock),
        "the node was never asked"
    );
    assert!(
        heard.try_recv().is_err(),
        "and nothing was told of the starts"
    );
    let _ = std::fs::remove_dir_all(&folder);
}

/// Places on the daemon's own socket, from a connection that isn't
/// the shell's (this test's), asks the node nothing, so no agent reads
/// the folders the node lists for Joel.
#[test]
fn the_daemons_socket_lists_no_places_for_anyone_but_the_shell() {
    let folder = std::env::temp_dir().join(format!("agents-places-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("a folder for the sockets");
    let at_node = folder.join("node.sock");
    let node = UnixListener::bind(&at_node).expect("a node's socket");
    node.set_nonblocking(true).expect("the node never waits");
    let shared = Shared::new(DOMAIN, Box::new(|_| None));
    let (told, _heard) = mpsc::channel();
    let stood = Arc::new(starts_stopped::Told::new(told.clone()));
    let keeping = Keeping::read(&folder.join(starts::FILE), clock::now_ms());
    sprouts_for_the_shell(
        &shared,
        Some(at_node),
        keeping,
        told,
        (stood, Said::default()),
    );
    let socket = folder.join("agents.sock");
    let listener = serve::listen(&socket).expect("the daemon's socket");
    serve::accept(shared, listener);
    let mut asking = UnixStream::connect(&socket).expect("the daemon takes a connection");
    writeln!(asking, "{}", json!({"id": 1, "ask": places::ASK})).expect("places are asked");
    let mut line = String::new();
    BufReader::new(&asking)
        .read_line(&mut line)
        .expect("an answer");
    let answer: Value = serde_json::from_str(&line).expect("one line of JSON");
    let why = answer["error"]["message"].as_str().unwrap_or_default();
    // The lent builders run Linux 6.1, where who asked can't be told;
    // there that's said as it is.
    assert!(
        answer["error"]["code"] == "unlisted"
            && (why == places::REFUSED || why.contains("names no peer by pidfd")),
        "refused in its own words: {answer}"
    );
    assert!(
        node.accept()
            .is_err_and(|error| error.kind() == ErrorKind::WouldBlock),
        "the node was never asked"
    );
    let _ = std::fs::remove_dir_all(&folder);
}
