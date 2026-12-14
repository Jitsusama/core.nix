use std::io::{BufRead, BufReader, ErrorKind, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::sync::Mutex;
use std::thread;

use agents::floor::{Lift, Whose};
use agents::places;
use agents::said::Said;
use agents::sprout;

use super::*;

/// A making the floor holds is owed within the floor, so the loop wakes
/// for it though nothing more is said: left to its minute, a session's
/// step heard just after a making would show a minute late.
#[test]
fn the_loop_wakes_for_a_making_the_floor_holds() {
    let start = Instant::now();
    let (still, inputs) = (Still::default(), Inputs::default());
    let mut floor = Floor::default();
    let idle = wait((&still, &floor, None), &inputs, start);
    let places = wait(
        (&still, &floor, Some(Duration::from_secs(7))),
        &inputs,
        start,
    );
    // The day's turn is waited for too: in its last seconds it is nearer
    // than the places' rest, and each wait reads the clock for itself,
    // so the two may stand either side of the rest by the moment between
    // them.
    let rest = Duration::from_secs(7);
    let moment = Duration::from_secs(1);
    assert!(
        places == rest || (places < rest && idle.saturating_sub(places) < moment),
        "woken when the places' rest from the machines' measures is up, or sooner only \
         where the loop was owed sooner without it: {places:?}, idle {idle:?}"
    );
    floor.makes(true, Lift::None, start);
    let held = floor.makes(true, Lift::None, start + Duration::from_millis(100));
    let owed = wait(
        (&still, &floor, None),
        &inputs,
        start + Duration::from_millis(100),
    );
    assert_eq!(
        (idle >= Duration::from_secs(1), held, owed),
        (true, None, Duration::from_millis(900)),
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
            // A daemon that hung up reads as no bytes, for ever.
            let read = reading.read_line(&mut line).expect("an answer");
            assert!(read > 0, "the daemon hung up before it answered {watch}");
        }
    };
    let open = json!({"id": "rows", "ask": "watch", "kind": "row", "place": "agents"});
    let mut shut = open.clone();
    shut["every"] = json!(10_000);
    asked(&shut);
    let begun = heard.try_recv().is_err();
    asked(&open);
    let opened = heard.try_recv().map(|said| said.whose());
    assert_eq!(
        (begun, opened.ok(), heard.try_recv().is_err()),
        (true, Some(Whose::His), true),
        "nothing heard as the shut launcher's watch began, then the opening, his, once"
    );
    let _ = std::fs::remove_dir_all(&folder);
}

/// Presses answered nothing, for a case that makes none.
fn no_presses() -> Presses {
    Presses::by_the_shell(Arc::new(|_, _| None))
}

/// How many times `said` holds his ask, where it holds nothing else.
fn his_asks(said: &[Heard]) -> Option<usize> {
    said.iter()
        .all(|one| matches!(one, Heard::Asked) && one.whose() == Whose::His)
        .then_some(said.len())
}

/// A node standing in at `node` for one steer to each of `answers`: once
/// it has read the steer it says on `saw` what the loop had been told by
/// then, taking it from `heard`, and only then answers with the line, or
/// hangs up where there's none.
fn stood_in_node(
    node: UnixListener,
    answers: Vec<Option<&'static str>>,
    heard: Arc<Mutex<mpsc::Receiver<Heard>>>,
    saw: mpsc::Sender<Option<usize>>,
) -> thread::JoinHandle<()> {
    thread::spawn(move || {
        for answer in answers {
            let (stream, _) = node.accept().expect("the act asks the node");
            let mut answering = stream.try_clone().expect("a stream to answer on");
            let mut asks = BufReader::new(stream).lines();
            let _ = asks.next().expect("a hello");
            writeln!(answering, r#"{{"id": 1, "hello": {{}}}}"#).expect("the hello answered");
            let _ = asks.next().expect("a steer");
            let said: Vec<Heard> = heard.lock().expect("what's heard").try_iter().collect();
            saw.send(his_asks(&said)).expect("the case reads it");
            if let Some(answer) = answer {
                writeln!(answering, "{answer}").expect("the steer answered");
            }
        }
    })
}

/// What a line told, a want answered or a row's act changes comes back
/// through the node's watches, the fleet's own road, so the loop is told
/// Joel asked: held to the floor, what he did would show a second late.
/// It's told as the ask comes, before the node is asked, and once more
/// when the node has taken it, which is given five seconds to: told only
/// after, nothing is lifted while the node answers, and counted from the
/// ask alone, his three could be over before it had.
#[test]
fn an_ask_is_heard_as_joels_as_it_comes_and_again_once_the_node_took_it() {
    let folder = std::env::temp_dir().join(format!("agents-asked-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("a folder for the node's socket");
    let at_node = folder.join("node.sock");
    let node = UnixListener::bind(&at_node).expect("a node's socket");
    let (told, heard) = mpsc::channel();
    let heard = Arc::new(Mutex::new(heard));
    let (saw, seen) = mpsc::channel();
    // The node answers each steer it's sent but the second, which it
    // hangs up on once it has read it, and the last, which it refuses.
    let steered = r#"{"id": 2, "steered": {"machine": "skiff"}}"#;
    let refused = r#"{"id": 2, "error": {"message": "no session is at ABCDEF"}}"#;
    let answers = vec![
        Some(steered),
        None,
        Some(steered),
        Some(steered),
        Some(refused),
    ];
    let stood_in = stood_in_node(node, answers, Arc::clone(&heard), saw);
    // The void hears a line naming no quest, and one session wants an
    // answer.
    let void = json!({"standing": "running", "presence": {"addresses": ["VOID"],
        "standsAtTop": {"name": "The Void"}}});
    let want = json!({"kind": wants::KIND, "address": "ABCDEF",
        "answers": {"want": "which"}});
    let (routes, wanted) = (Routes::default(), Wants::default());
    routes.hold([Session(&void)].into_iter(), [].iter(), [].iter());
    let _ = wanted.hold([&want].into_iter(), 0);
    let asked_of = |node: Option<PathBuf>| {
        own(
            told.clone(),
            node,
            routes.clone(),
            (Landings::default(), wanted.clone()),
            folder.join("feedback"),
        )
    };
    let (with_node, without) = (asked_of(Some(at_node)), asked_of(None));
    let talk = json!({"ask": "talk", "address": "ABCDEF", "text": "go on"});
    let answer = json!({"ask": "answer", "address": "ABCDEF", "value": "this"});
    let wake = json!({"ask": "wake", "address": "ABCDEF"});
    let asks = [
        (&with_node, talk.clone()),
        (&with_node, wake.clone()),
        (&with_node, json!({"ask": "tell", "words": "go on"})),
        (&with_node, answer),
        (&with_node, wake),
        (&with_node, json!({"ask": "tell"})),
        (&with_node, json!({"ask": "answer", "address": "NOBODY"})),
        (&without, talk),
        (&with_node, json!({"ask": "health"})),
    ];
    // How many times each was heard as his ask by the time the node had
    // read its steer, none where no node was asked, and how many after.
    let heard_as: Vec<(Option<usize>, Option<usize>)> = asks
        .iter()
        .map(|(own, ask)| {
            let _ = own(ask, None);
            let said: Vec<Heard> = heard.lock().expect("what's heard").try_iter().collect();
            (seen.try_recv().unwrap_or(Some(0)), his_asks(&said))
        })
        .collect();
    let (before, after, never) = ((Some(1), Some(1)), (Some(0), Some(1)), (Some(0), Some(0)));
    // Before the node is waited on, which never ends where it was asked
    // less than this expects.
    assert_eq!(
        heard_as,
        [
            before,
            before,
            before,
            before,
            (Some(1), Some(0)),
            after,
            after,
            after,
            never
        ],
        "heard as his ask once before the node answered and once more when it took it: a \
         talk, a wake the node was sent and never answered, a line told with words and a \
         want answered; once before and no more, a wake the node refused; once, the node \
         never asked: a tell with no words, an answer to a session that asks nothing and \
         a talk with no node; and an ask that is none of those unheard"
    );
    stood_in.join().expect("the node stood in for five steers");
    let _ = std::fs::remove_dir_all(&folder);
}

/// The daemon's own socket, served as `serve` serves it, refuses a
/// sprout from a process that is neither the shell's nor a portal's
/// in a window of the person's, this test's, by its own code, asks
/// the node nothing, and keeps nothing of a start it names, nor takes
/// its word that one was told. Which are kept it answers anyone, from
/// the file as it was read before the socket listened.
#[test]
fn the_daemons_socket_takes_no_sprout_from_what_it_cant_prove() {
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
        no_presses(),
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
        why == agents::asker::UNPROVED || why.contains("names no peer by pidfd"),
        "refused, saying why: {answer}"
    );
    assert_eq!(
        answer["error"]["code"], "unproved",
        "by the code of an asker that wasn't proved: {answer}"
    );
    assert!(
        node.accept()
            .is_err_and(|error| error.kind() == ErrorKind::WouldBlock),
        "the node was never asked"
    );
    let _ = std::fs::remove_dir_all(&folder);
}

/// An answer and an act pressed on the launcher each say the node that
/// surface, the answer through wants.rs and the act through acts.rs, and
/// each says back the surface the node laid.
#[test]
fn a_pressed_answer_and_a_pressed_act_each_name_their_surface_to_the_node() {
    let folder = std::env::temp_dir().join(format!("agents-marked-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("a folder for the node's socket");
    let at_node = folder.join("node.sock");
    let node = UnixListener::bind(&at_node).expect("a node's socket");
    let laid = r#"{"Ok":{"Steered":{"machine":"skiff","surface":"launcher"}}}"#;
    let standing_in = thread::spawn(move || {
        let asked = |_| {
            let (stream, _) = node.accept().expect("the press asks the node");
            let mut answering = stream.try_clone().expect("a stream to answer on");
            let mut asks = BufReader::new(stream).lines();
            let ask = asks.next().expect("a steer").expect("a line");
            writeln!(answering, "{laid}").expect("the steer answered");
            serde_json::from_str::<Value>(&ask).unwrap_or(Value::Null)
        };
        (0..2).map(asked).collect::<Vec<Value>>()
    });
    let want = json!({"kind": wants::KIND, "address": "ABCDEF",
        "answers": {"want": "which"}});
    let wanted = Wants::default();
    let _ = wanted.hold([&want].into_iter(), 0);
    let (told, _heard) = mpsc::channel();
    let own = own(
        told,
        Some(at_node),
        Routes::default(),
        (Landings::default(), wanted),
        folder.join("feedback"),
    );
    let answer = json!({"ask": "answer", "address": "ABCDEF", "value": "this"});
    let answered = own(&answer, Some("launcher")).unwrap_or(Value::Null);
    let pause = json!({"ask": "pause", "address": "ABCDEF"});
    let paused = own(&pause, Some("launcher")).unwrap_or(Value::Null);
    let asks = standing_in.join().expect("the node stood in");
    let _ = std::fs::remove_dir_all(&folder);
    for (ask, said, what) in [
        (&asks[0], &answered, "an answer"),
        (&asks[1], &paused, "an act"),
    ] {
        assert_eq!(
            (&ask["Steer"]["address"], &ask["Steer"]["surface"]),
            (&json!("ABCDEF"), &json!("launcher")),
            "{what} names its surface to the node: {ask}"
        );
        assert_eq!(
            said["steered"],
            json!({"machine": "skiff", "surface": "launcher"}),
            "{what} says back the surface the node laid: {said}"
        );
    }
}

/// A row's act on the daemon's own socket, from a connection that isn't
/// the shell's (this test's), is steered as every act was before a press
/// said its surface: through the node's interface, naming none, and
/// refused nothing.
#[test]
fn the_daemons_socket_steers_an_act_it_cant_prove_pressed_and_marks_none() {
    let folder = std::env::temp_dir().join(format!("agents-pressed-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("a folder for the sockets");
    let at_node = folder.join("node.sock");
    let node = UnixListener::bind(&at_node).expect("a node's socket");
    let (told, _heard) = mpsc::channel();
    let answers = own(
        told.clone(),
        Some(at_node.clone()),
        Routes::default(),
        (Landings::default(), Wants::default()),
        folder.join("feedback"),
    );
    let shared = Shared::new(DOMAIN, Box::new(|_| None));
    let keeping = Keeping::read(&folder.join(starts::FILE), clock::now_ms());
    let stood = Arc::new(starts_stopped::Told::new(told.clone()));
    sprouts_for_the_shell(
        &shared,
        Some(at_node),
        keeping,
        told,
        (stood, Said::default()),
        Presses::by_the_shell(answers),
    );
    let socket = folder.join("agents.sock");
    let listener = serve::listen(&socket).expect("the daemon's socket");
    serve::accept(shared, listener);
    let standing_in = thread::spawn(move || {
        let (stream, _) = node.accept().expect("the act asks the node");
        let mut answering = stream.try_clone().expect("a stream to answer on");
        let mut asks = BufReader::new(stream).lines();
        let first = asks.next().expect("a first line").expect("a line");
        writeln!(answering, r#"{{"id": 1, "hello": {{}}}}"#).expect("the hello answered");
        let steer = asks.next().expect("a steer").expect("a line");
        writeln!(
            answering,
            r#"{{"id": 2, "steered": {{"machine": "here"}}}}"#
        )
        .expect("the steer answered");
        (first, steer)
    });
    let mut asking = UnixStream::connect(&socket).expect("the daemon takes a connection");
    let ask = json!({"id": 1, "ask": "pause", "address": "P9R1KI"});
    writeln!(asking, "{ask}").expect("the act is asked");
    let mut line = String::new();
    BufReader::new(&asking)
        .read_line(&mut line)
        .expect("an answer");
    let answer: Value = serde_json::from_str(&line).expect("one line of JSON");
    let (first, steer) = standing_in.join().expect("the node stood in");
    let _ = std::fs::remove_dir_all(&folder);
    assert!(
        first.contains(r#""hello""#),
        "asked through the node's interface, as an act was: {first}"
    );
    assert!(
        steer.contains(r#""pause""#) && !steer.contains("surface"),
        "the act, naming no surface: {steer}"
    );
    assert_eq!(
        answer["steered"],
        json!({"machine": "here"}),
        "steered, and refused nothing: {answer}"
    );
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
    sprouts_for_the_shell(
        &shared,
        Some(at_node),
        keeping,
        told,
        (stood, words.starts),
        no_presses(),
    );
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
        answer["error"]["message"],
        "agents start again only at your own word: Return on Let Them Start in the launcher, or \
         `mycelium starts resume` at your own prompt · no walk and no session starts them",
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
        no_presses(),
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

/// What the shell says of one session names its address and no more:
/// whatever else an ask carries, none of it reaches the loop.
#[test]
fn a_join_shut_or_opened_is_told_the_loop_by_its_address_alone() {
    let (told, heard) = mpsc::channel();
    let shut = json!({"ask": "join-shut", "address": "SKIFF1",
        "attach": ["sh", "-c", "anything"]});
    assert_eq!(
        by_address(&shut, 7, &told),
        Some(json!({"join-shut": "SKIFF1"}))
    );
    assert!(
        matches!(heard.try_recv(), Ok(Heard::JoinShut(address, 7)) if address == "SKIFF1"),
        "the loop hears the join shut, at its address and time"
    );
    let joined = json!({"ask": "joined", "address": "SKIFF1"});
    assert_eq!(
        by_address(&joined, 8, &told),
        Some(json!({"joined": "SKIFF1"}))
    );
    assert!(
        matches!(heard.try_recv(), Ok(Heard::Joined(address)) if address == "SKIFF1"),
        "the loop hears it joined, at its address"
    );
    let opened = json!({"ask": "heard", "address": "SKIFF1"});
    assert_eq!(
        by_address(&opened, 9, &told),
        Some(json!({"heard": "SKIFF1"}))
    );
    assert!(
        matches!(heard.try_recv(), Ok(Heard::Opened(address, 9)) if address == "SKIFF1"),
        "the loop hears it opened, at its address and time"
    );
    for ask in ["heard", "join-shut", "joined"] {
        let unnamed = by_address(&json!({"ask": ask, "address": ""}), 9, &told);
        assert_eq!(
            unnamed.map(|answer| answer["error"]["message"].clone()),
            Some(json!(format!("a {ask} names no `address`"))),
        );
    }
    assert_eq!(by_address(&json!({"ask": "forget"}), 9, &told), None);
    assert!(heard.try_recv().is_err(), "nothing more was told");
}

/// His Not Now reaches the loop with the sum of the ask it names, as
/// the record held of that ask serves it: told with the name alone,
/// what he put off was kept with no sum, and another ask under its
/// name was put off with it (wants.rs's `PutOff`).
#[test]
fn not_now_tells_the_loop_the_ask_it_names_and_its_sum() {
    let (told, heard) = mpsc::channel();
    let wanted = Wants::default();
    let want = json!({"kind": wants::KIND, "address": "SKIFF1",
        "known": "SKIFF1 question-1", "sum": "00000000000000a1"});
    let _ = wanted.hold([&want].into_iter(), 0);
    let own = own(
        told,
        None,
        Routes::default(),
        (Landings::default(), wanted),
        std::env::temp_dir().join("agents-not-now-feedback"),
    );
    let answer = own(
        &json!({"ask": "not-now", "address": "SKIFF1", "known": "SKIFF1 question-1"}),
        None,
    );
    let said: Vec<(String, String)> = heard
        .try_iter()
        .filter_map(|one| match one {
            Heard::PutOffWant(known, sum, _) => Some((known, sum)),
            _ => None,
        })
        .collect();
    assert_eq!(
        (answer.map(|answer| answer["putOff"].clone()), said),
        (
            Some(json!("SKIFF1 question-1")),
            vec![(
                "SKIFF1 question-1".to_owned(),
                "00000000000000a1".to_owned()
            )]
        ),
        "the ask his Not Now is answered to have put off, and what the loop is told of it"
    );
}

/// The node's sessions are followed with how their watch stands: as the
/// node hangs up on that watch the loop is handed its going away after
/// its answer, which stamps what was in reach then (sources.rs's
/// `sessions_stand`). The stand-in node hands the case each watch as it
/// is asked, so the kinds the node is asked for are held too; the case
/// answers the watch of its sessions and hangs up on it, and holds every
/// other watch open unanswered.
#[test]
fn the_nodes_watch_of_its_sessions_tells_the_loop_as_it_goes_away() {
    let folder = std::env::temp_dir().join(format!("agents-node-away-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("a folder for the socket");
    let socket = folder.join("node.sock");
    let node = UnixListener::bind(&socket).expect("the stand-in node listens");
    let (asked, watches) = mpsc::channel();
    thread::spawn(move || {
        for stream in node.incoming() {
            let stream = stream.expect("a watch connects");
            let mut answering = stream.try_clone().expect("a stream to answer on");
            let mut asks = BufReader::new(stream).lines();
            let _ = asks.next().expect("a hello");
            let watch = asks.next().expect("a watch").expect("its line");
            writeln!(answering, r#"{{"id": 1, "version": 1}}"#).expect("the hello answered");
            let watch: Value = serde_json::from_str(&watch).expect("a watch in JSON");
            let kind = watch["kind"].as_str().unwrap_or_default().to_owned();
            if asked
                .send((kind, watch["when"].clone(), answering))
                .is_err()
            {
                return;
            }
        }
    });
    let (to, heard) = mpsc::channel();
    agents::node::follow(&socket, &to);
    // Each of the node's ten watches as first asked: none is answered
    // yet, so none has ended and been asked again. A watch never asked,
    // or a thing never handed on below, fails the case within ten seconds
    // rather than holding the build: the stand-in node and the followers
    // keep their senders for as long as the case runs.
    let in_time = std::time::Duration::from_secs(10);
    let mut held: Vec<(String, Value, UnixStream)> = (0..10)
        .filter_map(|_| watches.recv_timeout(in_time).ok())
        .collect();
    held.sort_by(|one, other| one.0.cmp(&other.0));
    let kinds: Vec<&str> = held.iter().map(|(kind, ..)| kind.as_str()).collect();
    assert_eq!(
        kinds,
        [
            "carry", "job", "landing", "machine", "network", "quest", "receptor", "session",
            "talk", "team"
        ],
        "the kinds the node is asked to watch, one watch each"
    );
    // The node tells a machine's measure only as one of the fields named
    // moves, and matches a change by its record's own fields, so each is
    // one of those whole.
    let when: Vec<&str> = held[3]
        .1
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    assert!(
        when.contains(&"cpu")
            && when.contains(&"state")
            && !when.iter().any(|one| one.contains('.')),
        "its machines are watched for the fields the places show, each whole: {when:?}"
    );
    assert_eq!(
        held[6].1,
        json!(["state"]),
        "its receptors are watched for how each stands alone, not for what each took in, \
         which moves at every reading"
    );
    let (_, _, mut sessions) = held.remove(7);
    let records = r#"{"id": 2, "records": [{"key": "session:a"}]}"#;
    writeln!(sessions, "{records}").expect("its sessions answered");
    drop(sessions);
    // What reads the agents' slice says itself as it starts, where this
    // machine has one, which is none of the node's telling.
    let mut said = std::iter::from_fn(|| heard.recv_timeout(in_time).ok())
        .filter(|heard| !matches!(heard, Heard::Measured(_)));
    let told: Vec<String> = (0..2)
        .map(|_| match said.next() {
            Some(Heard::Sessions(_)) => "its sessions".to_owned(),
            Some(Heard::SessionsStand(stood)) => format!("{stood:?}"),
            Some(other) => format!("another watch's: {other:?}"),
            None => "nothing in time".to_owned(),
        })
        .collect();
    assert_eq!(
        told,
        ["its sessions", r#"Away("ended: the daemon hung up")"#],
        "its sessions answered, then its going away, in the watch's own words"
    );
    let _ = std::fs::remove_dir_all(&folder);
}
