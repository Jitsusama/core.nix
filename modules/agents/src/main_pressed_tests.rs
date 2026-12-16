//! Cases of a press of a row's: what the daemon's answers say the node
//! of the surface it was made on, and what its socket makes of who
//! asked. Beside `main_tests.rs`, which is near its length.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::thread;

use agents::peered::Shell;
use agents::said::Said;

use super::*;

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
    let answer = json!({"ask": "answer", "address": "ABCDEF", "value": "this", "keyed": true});
    let answered = own(&answer, Some("launcher")).unwrap_or(Value::Null);
    let pause = json!({"ask": "pause", "address": "ABCDEF", "keyed": true});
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
            ask["Steer"]["steer"].get("keyed"),
            None,
            "{what} says nothing of a key to its session: {ask}"
        );
        assert_eq!(
            said["steered"],
            json!({"machine": "skiff", "surface": "launcher"}),
            "{what} says back the surface the node laid: {said}"
        );
    }
}

/// His answer to what a session asks while nothing hears that session
/// is kept: told the loop, answered `kept`, and never steered, which
/// with no node here says the machine runs none. One naming another
/// want than the ask kept is refused in the ask's own words, and the
/// loop is told of no answer.
#[test]
fn an_answer_to_an_unheard_session_is_kept_and_never_steered() {
    let want = json!({"kind": wants::KIND, "address": "ABCDEF", "unheard": true,
        "answers": {"want": "which"}});
    let wanted = Wants::default();
    let _ = wanted.hold([&want].into_iter(), 0);
    let (told, heard) = mpsc::channel();
    let own = own(
        told,
        None,
        Routes::default(),
        (Landings::default(), wanted),
        PathBuf::from("feedback"),
    );
    let answer = json!({"ask": "answer", "address": "abcdef", "want": "which", "value": "this"});
    assert_eq!(
        own(&answer, Some("launcher")),
        Some(json!({"kept": "ABCDEF"})),
        "an answer to an unheard session wasn't answered as kept"
    );
    let kept: Vec<(String, Value)> = heard
        .try_iter()
        .filter_map(|said| match said {
            Heard::KeptAnswer(address, answer, _) => Some((address, answer)),
            _ => None,
        })
        .collect();
    assert_eq!(
        kept,
        vec![(
            "ABCDEF".to_owned(),
            json!({"want": "which", "value": "this"})
        )],
        "the loop wasn't told his answer to keep, once, by its want and value"
    );
    let other = json!({"ask": "answer", "address": "ABCDEF", "want": "whither", "value": "this"});
    assert_eq!(
        own(&other, Some("launcher")),
        Some(json!({"error": {"code": "not-an-ask",
            "message": "ABCDEF asks something else now"}})),
        "an answer to another want than the one kept wasn't refused as the ask says"
    );
    assert!(
        !heard
            .try_iter()
            .any(|said| matches!(said, Heard::KeptAnswer(..))),
        "an answer refused was told the loop to keep"
    );
}

/// The daemon's socket stood up in a folder of its own, its answers
/// wired as `serve` wires them (`answered_by`), beside a socket for a
/// stand-in node.
struct Stood {
    folder: PathBuf,
    node: UnixListener,
    socket: PathBuf,
    /// What keeps whom he spoke to.
    asks: Arc<asks::Asks>,
    /// What the answers tell the daemon's loop.
    heard: mpsc::Receiver<Heard>,
}

/// The daemon's socket stood up under `name`, with `shell` saying whose
/// connection is the shell's in place of the kernel, where given.
fn stood(name: &str, shell: Option<Shell>) -> Stood {
    let folder = std::env::temp_dir().join(format!("agents-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("a folder for the sockets");
    let at_node = folder.join("node.sock");
    let node = UnixListener::bind(&at_node).expect("a node's socket");
    let (told, heard) = mpsc::channel();
    let answers = own(
        told.clone(),
        Some(at_node.clone()),
        Routes::default(),
        (Landings::default(), Wants::default()),
        folder.join("feedback"),
    );
    let kept = folder.join("kept.json");
    let (shared, asks, answers) = answered_by(answers, (&kept, Some(&at_node)), &told);
    let keeping = Keeping::read(&folder.join(starts::FILE), clock::now_ms());
    let starts = Arc::new(starts_stopped::Told::new(told.clone()));
    let presses = match shell {
        Some(shell) => Presses { answers, shell },
        None => Presses::by_the_shell(answers),
    };
    sprouts_for_the_shell(
        &shared,
        Some(at_node),
        keeping,
        told,
        (starts, Said::default()),
        presses,
        None,
    );
    let socket = folder.join("agents.sock");
    let listener = serve::listen(&socket).expect("the daemon's socket");
    serve::accept(shared, listener);
    Stood {
        folder,
        node,
        socket,
        asks,
        heard,
    }
}

/// Stands in for a node asked one steer as its own socket says one:
/// answers it `reply`, and gives the line it was asked by.
fn wire_asked(node: &UnixListener, reply: &str) -> Value {
    let (stream, _) = node.accept().expect("the press asks the node");
    let mut answering = stream.try_clone().expect("a stream to answer on");
    let mut asks = BufReader::new(stream).lines();
    let ask = asks.next().expect("a steer").expect("a line");
    writeln!(answering, "{reply}").expect("the steer answered");
    serde_json::from_str::<Value>(&ask).unwrap_or(Value::Null)
}

/// A row's act on the daemon's own socket, from a connection a stand-in
/// says is the shell's, is asked of the node as its socket says a steer,
/// naming the launcher, and answered the surface the node laid: the
/// road a press takes from the socket to the node, which the cases of
/// `own` and of acts.rs each hold a part of.
#[test]
fn the_daemons_socket_says_the_launcher_pressed_what_its_shell_asks() {
    let Stood {
        folder,
        node,
        socket,
        ..
    } = stood("shell-pressed", Some(|_| Ok(())));
    let laid = r#"{"Ok":{"Steered":{"machine":"here","surface":"launcher"}}}"#;
    let standing_in = thread::spawn(move || wire_asked(&node, laid));
    let mut asking = UnixStream::connect(&socket).expect("the daemon takes a connection");
    let ask = json!({"id": 1, "ask": "pause", "address": "P9R1KI", "keyed": true});
    writeln!(asking, "{ask}").expect("the act is asked");
    let mut line = String::new();
    BufReader::new(&asking)
        .read_line(&mut line)
        .expect("an answer");
    let answer: Value = serde_json::from_str(&line).expect("one line of JSON");
    let ask = standing_in.join().expect("the node stood in");
    let _ = std::fs::remove_dir_all(&folder);
    assert_eq!(
        ask["Steer"],
        json!({"address": "P9R1KI", "surface": "launcher",
            "steer": {"act": "pause", "from": "joel"}}),
        "the node is asked a steer the launcher pressed: {ask}"
    );
    assert_eq!(
        answer["steered"],
        json!({"machine": "here", "surface": "launcher"}),
        "and the shell is answered the surface the node laid: {answer}"
    );
}

/// A talk the shell's key pressed is answered by its connection, apart
/// from the daemon's own asks, and still keeps whom he spoke to, which
/// is what puts a cell he talked to among those he was with lately.
#[test]
fn a_talk_pressed_on_the_daemons_socket_keeps_whom_he_spoke_to() {
    let Stood {
        folder,
        node,
        socket,
        asks,
        ..
    } = stood("shell-spoke", Some(|_| Ok(())));
    let told = r#"{"Ok":{"Steered":{"machine":"here"}}}"#;
    let standing_in = thread::spawn(move || wire_asked(&node, told));
    let mut asking = UnixStream::connect(&socket).expect("the daemon takes a connection");
    let ask = json!({"id": 1, "ask": "talk", "address": "P9R1KI", "text": "go on",
        "keyed": true});
    writeln!(asking, "{ask}").expect("the talk is asked");
    let mut line = String::new();
    BufReader::new(&asking)
        .read_line(&mut line)
        .expect("an answer");
    let ask = standing_in.join().expect("the node stood in");
    let _ = std::fs::remove_dir_all(&folder);
    assert_eq!(
        ask["Steer"]["steer"].get("keyed"),
        None,
        "the word of his key is the daemon's to read, and no session's: {ask}"
    );
    let desk = asks.desk();
    let now = i64::try_from(clock::now_ms()).unwrap_or(i64::MAX);
    let with: Vec<&str> = desk.lately(now).map(|(address, _)| address).collect();
    assert_eq!(
        with,
        ["P9R1KI"],
        "he was with the session he spoke to, answered {line}"
    );
}

/// A talk from the same connection, which a stand-in says is the
/// shell's, with no word that a key of his made it, as the shell sends
/// one a walk from outside or a terminal's `launcher do` asked for: it
/// is steered through the node's interface, naming no surface.
#[test]
fn the_daemons_socket_marks_nothing_its_shell_sends_for_a_walk() {
    let Stood {
        folder,
        node,
        socket,
        ..
    } = stood("shell-walked", Some(|_| Ok(())));
    let standing_in = thread::spawn(move || {
        let (stream, _) = node.accept().expect("the act asks the node");
        let mut answering = stream.try_clone().expect("a stream to answer on");
        let mut asks = BufReader::new(stream).lines();
        let first = asks.next().expect("a first line").expect("a line");
        // One line answers the steer on either road, the interface's by
        // its id and the socket's own by its shape, so the case ends on
        // what it asserts and not on a wait: a talk marked is asked in
        // one line, and no second comes.
        let both =
            r#"{"id": 2, "steered": {"machine": "here"}, "Ok": {"Steered": {"machine": "here"}}}"#;
        writeln!(answering, "{both}").expect("the steer answered");
        let steer = asks.next().and_then(Result::ok).unwrap_or_default();
        (
            first,
            serde_json::from_str::<Value>(&steer).unwrap_or(Value::Null),
        )
    });
    let mut asking = UnixStream::connect(&socket).expect("the daemon takes a connection");
    let ask = json!({"id": 1, "ask": "talk", "address": "P9R1KI", "text": "go on"});
    writeln!(asking, "{ask}").expect("the talk is asked");
    let mut line = String::new();
    BufReader::new(&asking)
        .read_line(&mut line)
        .expect("an answer");
    let answer: Value = serde_json::from_str(&line).expect("one line of JSON");
    let (first, steer) = standing_in.join().expect("the node stood in");
    let _ = std::fs::remove_dir_all(&folder);
    assert!(
        first.contains(r#""hello""#),
        "a talk no key of his made goes through the interface, unmarked: {first}"
    );
    assert_eq!(
        (&steer["ask"], &steer["address"], &steer["steer"]["text"]),
        (&json!("steer"), &json!("P9R1KI"), &json!("go on")),
        "the talk is what the node is asked to steer: {steer}"
    );
    assert_eq!(steer.get("surface"), None, "naming no surface: {steer}");
    assert_eq!(
        answer["steered"],
        json!({"machine": "here"}),
        "steered, and refused nothing: {answer}"
    );
}

/// A row's act on the daemon's own socket, from a connection that isn't
/// the shell's (this test's), is steered as every act was before a press
/// said its surface: through the node's interface, naming none, and
/// refused nothing.
#[test]
fn the_daemons_socket_steers_an_act_it_cant_prove_pressed_and_marks_none() {
    let Stood {
        folder,
        node,
        socket,
        ..
    } = stood("pressed", None);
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
    let ask = json!({"id": 1, "ask": "pause", "address": "P9R1KI", "keyed": true});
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

/// One ask on the daemon's socket, from a connection of its own, and
/// its answer.
fn asked_alone(socket: &Path, ask: &Value) -> Value {
    let mut asking = UnixStream::connect(socket).expect("the daemon takes a connection");
    writeln!(asking, "{ask}").expect("the ask is sent");
    let mut line = String::new();
    BufReader::new(&asking)
        .read_line(&mut line)
        .expect("an answer");
    serde_json::from_str(&line).expect("one line of JSON")
}

/// What the daemon's loop was last told of the screen's sharing since
/// it was last asked here, none where it was told nothing of it.
fn sharing_told(heard: &mpsc::Receiver<Heard>) -> Option<bool> {
    heard
        .try_iter()
        .filter_map(|heard| match heard {
            Heard::Sharing(sharing) => Some(sharing),
            _ => None,
        })
        .last()
}

/// The screen is held shared on the daemon's socket until who said so
/// takes it back: an ask that says neither is read as shared, and each
/// word is answered with what the screen is taken as and told the loop.
/// Every ask here is this one process's, so that another's word takes
/// back nothing is the rule's own cases' to hold (peered.rs).
#[test]
fn the_daemons_socket_holds_the_screen_shared_until_its_sayer_takes_it_back() {
    let Stood {
        folder,
        socket,
        heard,
        ..
    } = stood(
        "sharing-said",
        Some(|_| Err(agents::asker::REFUSED.to_string())),
    );
    let asks = [
        (json!({"id": 1, "ask": "sharing"}), true),
        (json!({"id": 2, "ask": "sharing", "sharing": false}), false),
        (json!({"id": 3, "ask": "sharing", "sharing": true}), true),
        (json!({"id": 4, "ask": "sharing", "sharing": true}), true),
        (json!({"id": 5, "ask": "sharing", "sharing": false}), false),
    ];
    let answered: Vec<(Value, Option<bool>)> = asks
        .iter()
        .map(|(ask, _)| (asked_alone(&socket, ask), sharing_told(&heard)))
        .collect();
    let _ = std::fs::remove_dir_all(&folder);
    for ((ask, shared), (answer, told)) in asks.iter().zip(&answered) {
        assert_eq!(
            (&answer["sharing"], *told),
            (&json!(shared), Some(*shared)),
            "{ask} is answered and told the loop as {shared}: {answer}"
        );
    }
}

/// Another program, killed and reaped when dropped, so a case that
/// fails before it ends one leaves none running.
struct Other(std::process::Child);

impl Drop for Other {
    fn drop(&mut self) {
        // Killed, then reaped whether or not the kill failed, as a
        // tuple's parts are evaluated in order.
        let _ = (self.0.kill(), self.0.wait());
    }
}

/// Another program, running, that has said on the daemon's socket that
/// the screen is shared and been answered: its child connects and says
/// so before it becomes `sleep`, so the process the daemon holds is one
/// that runs until the case ends it. It reads and writes nothing of
/// the case's, and the kernel kills it once the thread that started
/// it ends, so a runner killed without unwinding leaves none either.
fn sharer(socket: &Path) -> Other {
    use std::io::Read;
    use std::os::unix::process::CommandExt;
    use std::process::Stdio;
    let at = socket.to_path_buf();
    let mut other = std::process::Command::new("sleep");
    other
        .arg("600")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    // SAFETY: between the fork and the exec the child only asks the
    // kernel to kill it with the thread that forked it, connects a
    // socket, writes bytes made before the fork and reads into its own
    // stack, none of which allocates or takes a lock another thread held.
    unsafe {
        other.pre_exec(move || {
            libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL);
            let mut says = UnixStream::connect(&at)?;
            says.write_all(b"{\"id\":9,\"ask\":\"sharing\",\"sharing\":true}\n")?;
            let mut answer = [0_u8; 64];
            says.read(&mut answer).map(|_| ())
        });
    }
    Other(
        other
            .spawn()
            .expect("another program says the screen shared"),
    )
}

/// What one process said on the daemon's socket no other takes back: with
/// another program holding the screen shared, this one's «not shared» is
/// answered and told the loop as shared still, and once that program has
/// ended, as not shared. The other is a real process, told from this one
/// and known to have ended by the kernel (asker.rs's `Process`). Where
/// the kernel names no peer by pidfd, as the lent builders' did, nobody
/// is told from anybody, and what's held to is that a word whose sender
/// can't be told stands only until the next.
#[test]
fn what_another_program_said_shared_on_the_socket_stands_until_it_ends() {
    let Stood {
        folder,
        socket,
        heard,
        ..
    } = stood(
        "sharing-two",
        Some(|_| Err(agents::asker::REFUSED.to_string())),
    );
    let (ours, _theirs) = UnixStream::pair().expect("a socket pair");
    let untold = agents::asker::Process::of(&ours)
        .err()
        .map(|why| why.to_string());
    let other = sharer(&socket);
    let first = sharing_told(&heard);
    let unshare = json!({"id": 1, "ask": "sharing", "sharing": false});
    let kept = asked_alone(&socket, &unshare);
    let still = sharing_told(&heard);
    drop(other);
    let gone = asked_alone(&socket, &unshare);
    let last = sharing_told(&heard);
    let _ = std::fs::remove_dir_all(&folder);
    assert!(
        untold
            .as_ref()
            .is_none_or(|why| why.contains("names no peer by pidfd")),
        "this process's own end of a socket couldn't be told: {untold:?}"
    );
    let held = untold.is_none();
    assert_eq!(
        (first, &kept["sharing"], still, &gone["sharing"], last),
        (
            Some(true),
            &json!(held),
            Some(held),
            &json!(false),
            Some(false)
        ),
        "another's «shared» stands against this one's word until it ends, where \
         senders are told apart ({held}): {kept} {gone}"
    );
}

/// His answer kept is handed the node by the answer's own road, held
/// to the ask kept, and its words, for a session that asks it no more,
/// as a talk: words are never an answer to what a session asks, and an
/// answer never a talk.
#[test]
fn a_kept_answers_words_are_steered_as_a_talk_and_an_answer_never_is() {
    let give = |ask: Value| wants::kept::Give {
        address: "SKIFF".to_owned(),
        ask,
        record: Value::Null,
    };
    let words = give(json!({"ask": "talk", "address": "SKIFF", "text": "they said yes"}));
    assert_eq!(
        kept_steer(&words, 7),
        Ok(json!({"ask": "steer", "address": "SKIFF",
            "steer": {"text": "they said yes", "id": "talk-7", "from": "joel"}})),
        "his answer in words wasn't steered as a talk to its session"
    );
    // His words alone, to a line its session says again, are dated when
    // he gave them, so the harness counts them from then (kept.rs). Only
    // what is kept dates a talk: one asked at the socket is said now.
    let alone = json!({"ask": "talk", "address": "SKIFF", "text": "the blue key",
        "at": "2026-12-15T12:00:00.002Z"});
    let dated = give(alone);
    assert_eq!(
        kept_steer(&dated, 7),
        Ok(json!({"ask": "steer", "address": "SKIFF",
            "steer": {"text": "the blue key", "id": "talk-7", "from": "joel",
                "at": "2026-12-15T12:00:00.002Z"}})),
        "his words alone weren't steered dated when he gave them"
    );
    assert_eq!(
        acts::steer_of(&dated.ask, 7)
            .and_then(Result::ok)
            .map(|steer| steer["steer"]["at"].clone()),
        Some(Value::Null),
        "a talk asked at the daemon's socket was dated by its asker"
    );
    let answer = give(json!({"ask": "answer", "address": "SKIFF",
        "want": "question@2026-12-15T12:00:00.000Z", "value": "yes"}));
    let steered = kept_steer(&answer, 7);
    assert!(
        steered
            .as_ref()
            .is_err_and(|why| !why.contains("what is kept of it is no answer")),
        "an answer to no ask kept wasn't refused as an answer is: {steered:?}"
    );
}
