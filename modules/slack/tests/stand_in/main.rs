//! The program against a stand-in for Slack on this machine: what it asks,
//! with which sign-in, what it tells the shell, that it finds who each
//! address is once, keeping it across a restart, and asks how they are
//! each time, that asking ahead never holds up a step-in, and that it
//! asks nobody once Slack refuses the sign-in.
//!
//! The stand-in and what more than one file of cases shares are here;
//! the cases are beside this. slack-people's are in people.rs, with the
//! Slack it asks. slack-unreads' are in five: what wants Joel and the
//! socket it's asked on (`wanting.rs`), its rows and messages
//! (`rows.rs`), what it says done through a restart (`kept.rs`), what
//! it does without a sign-in it can use
//! (`signed_out.rs`), and what it reads for the cells that sense Slack,
//! with the check that no word of a message leaves it that way
//! (`sensing.rs`).

mod kept;
mod people;
mod rows;
mod sensing;
mod signed_out;
mod wanting;

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::os::unix::fs::DirBuilderExt;
use std::path::PathBuf;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

/// What the programs read from the environment, never taken from
/// whoever runs the tests: the keyring's sign-in, which would reach the
/// stand-in and be printed by any assert of what it heard; the
/// launcher's words, which change what is said; systemd's watchdog
/// socket, which would be told each round; and where what's done with
/// and the bots known are kept, which would be read and written over.
/// A case wanting the words, the socket or a file to keep in sets its
/// own.
const SHUT_OUT: [&str; 5] = [
    "SIGN_IN_KEYRING",
    "LAUNCHER_WORDS",
    "NOTIFY_SOCKET",
    "SLACK_DONE",
    "SLACK_BOTS",
];

/// Takes from `command` each of `SHUT_OUT` the case hasn't set on it.
fn shut_out(command: &mut Command) -> &mut Command {
    let set: Vec<_> = command
        .get_envs()
        .filter(|(_, value)| value.is_some())
        .map(|(name, _)| name.to_owned())
        .collect();
    for name in SHUT_OUT {
        if !set.iter().any(|kept| kept == name) {
            command.env_remove(name);
        }
    }
    command
}

/// What `command` is told of each of `SHUT_OUT`: `None` where it's taken
/// away, its value where the case set one.
fn told_of(command: &Command) -> Vec<(&'static str, Option<String>)> {
    SHUT_OUT
        .into_iter()
        .map(|name| {
            let found = command.get_envs().find(|(key, _)| **key == *name);
            let Some((_, value)) = found else {
                panic!("{name} isn't taken from whoever runs the tests");
            };
            (
                name,
                value.map(|value| value.to_string_lossy().into_owned()),
            )
        })
        .collect()
}

/// The launcher's own words (tests/words.json), which the check
/// `the-daemons-test-the-launchers-words` holds to words.json, handed to
/// a case's daemon as its unit hands it words.json itself.
const WORDS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/words.json");

/// One request the stand-in heard: its first line and its headers.
#[derive(Clone, Debug)]
struct Heard {
    line: String,
    headers: Vec<String>,
    at: Instant,
}

/// A stand-in for Slack's API, answering each request's first line with
/// what `answer` gives: a 200's body, or a status line and its headers
/// when it starts `HTTP/1.1`.
struct StandIn {
    origin: String,
    heard: Arc<Mutex<Vec<Heard>>>,
}

/// The first line Slack's own API would have been asked, for a call of
/// a tool gateway's `body` carries, read back from the tool and its
/// fields in the order slack-unreads asks Slack's: `GATEWAY TOOL`, the
/// format the call asked its answer in, then the line. So a case reads
/// what a gateway was asked as it reads what Slack's own API was, and a
/// call of any other tool, or with any other field, reads as none Slack
/// answers.
fn as_slack_was_asked(body: &[u8]) -> String {
    let call: serde_json::Value = serde_json::from_slice(body).unwrap_or_default();
    let tool = call.pointer("/params/name").and_then(|tool| tool.as_str());
    let given = call
        .pointer("/params/arguments")
        .cloned()
        .unwrap_or_default();
    let field = |name: &str| match given.get(name) {
        Some(serde_json::Value::String(text)) => text.clone(),
        Some(other) => other.to_string(),
        None => String::new(),
    };
    let (method, fields): (&str, &[(&str, &str)]) = match tool.unwrap_or("") {
        "slack_read_channel" => (
            "conversations.history",
            &[("channel", "channel_id"), ("limit", "limit")],
        ),
        "slack_read_thread" => (
            "conversations.replies",
            &[
                ("channel", "channel_id"),
                ("ts", "message_ts"),
                ("limit", "limit"),
            ],
        ),
        "slack_read_conversation_info" => ("conversations.info", &[("channel", "channel_id")]),
        _ => ("unknown", &[]),
    };
    let named = given.as_object().map_or(0, serde_json::Map::len);
    let format = given.get("format").and_then(|format| format.as_str());
    let known = fields.len() + usize::from(format.is_some());
    let method = if named == known { method } else { "unknown" };
    let query: Vec<String> = fields
        .iter()
        .map(|(name, theirs)| format!("{name}={}", field(theirs)))
        .collect();
    format!(
        "GATEWAY {} {} /api/{method}?{} HTTP/1.1",
        tool.unwrap_or("none"),
        format.unwrap_or("plain"),
        query.join("&")
    )
}

/// A gateway's answer to its one call, carrying `said`, Slack's own, as
/// its text, marked an error where Slack's says it isn't ok.
fn as_the_gateway_answers(said: &str) -> String {
    let ok = serde_json::from_str::<serde_json::Value>(said)
        .ok()
        .and_then(|said| said.get("ok").and_then(serde_json::Value::as_bool));
    serde_json::json!({
        "jsonrpc": "2.0",
        "id": 1,
        "result": {
            "content": [{"type": "text", "text": said}],
            "isError": ok != Some(true),
        },
    })
    .to_string()
}

impl StandIn {
    fn new(answer: fn(&str) -> String) -> StandIn {
        StandIn::serving(answer, false)
    }

    /// A stand-in for a tool gateway that reads Slack for its caller,
    /// answering each call with what `answer` gives the line Slack's own
    /// API would have been asked ([`as_slack_was_asked`]), and hearing
    /// it by that line.
    fn gateway(answer: fn(&str) -> String) -> StandIn {
        StandIn::serving(answer, true)
    }

    fn serving(answer: fn(&str) -> String, gateway: bool) -> StandIn {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let origin = format!("http://{}", listener.local_addr().unwrap());
        let heard = Arc::new(Mutex::new(Vec::new()));
        let kept = Arc::clone(&heard);
        thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut stream) = stream else { continue };
                let mut reader = BufReader::new(stream.try_clone().unwrap());
                let mut line = String::new();
                // A connection shut before it asks anything, as one the
                // program opened as a test killed it, asked nothing.
                if reader.read_line(&mut line).unwrap_or(0) == 0 {
                    continue;
                }
                let mut headers = Vec::new();
                let mut length = 0;
                loop {
                    let mut header = String::new();
                    reader.read_line(&mut header).unwrap();
                    let header = header.trim_end().to_owned();
                    if header.is_empty() {
                        break;
                    }
                    if let Some(size) = header.to_lowercase().strip_prefix("content-length: ") {
                        length = size.parse().unwrap_or(0);
                    }
                    headers.push(header);
                }
                let mut body = vec![0; length];
                reader.read_exact(&mut body).unwrap();
                let line = if gateway {
                    as_slack_was_asked(&body)
                } else {
                    line.trim_end().to_owned()
                };
                let said = answer(&line);
                let said = if gateway && !said.starts_with("HTTP/1.1 ") {
                    as_the_gateway_answers(&said)
                } else {
                    said
                };
                kept.lock().unwrap().push(Heard {
                    line,
                    headers,
                    at: Instant::now(),
                });
                let reply = if said.starts_with("HTTP/1.1 ") {
                    format!("{said}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
                } else {
                    format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\
                         Content-Length: {}\r\nConnection: close\r\n\r\n{said}",
                        said.len()
                    )
                };
                stream.write_all(reply.as_bytes()).unwrap();
            }
        });
        StandIn { origin, heard }
    }

    fn heard(&self) -> Vec<Heard> {
        self.heard.lock().unwrap().clone()
    }
}

/// A sign-in as the harness keeps it, in a file of the test's own.
fn credentials(test: &str) -> PathBuf {
    let path =
        std::env::temp_dir().join(format!("slack-people-{test}-{}.json", std::process::id()));
    std::fs::write(
        &path,
        r#"{"token": {"accessToken": "xoxc-mine", "cookie": "d-cookie", "userId": "U0",
            "teamId": "T1", "teamName": "Team", "scopes": []}}"#,
    )
    .unwrap();
    path
}

/// The cache home a run with this sign-in's file keeps in.
fn cache(credentials: &std::path::Path) -> PathBuf {
    credentials.with_extension("cache")
}

/// Forgets a test's sign-in and what its runs kept.
fn forget(credentials: &std::path::Path) {
    let _ = std::fs::remove_file(credentials);
    let _ = std::fs::remove_dir_all(cache(credentials));
}

/// A sign-in's file that isn't there, in a folder made afresh for the
/// test and this run and open to this user alone, so no other run's or
/// user's file can stand in for it. The folder, with whatever a run kept
/// in it, goes once the case lets go.
struct NoSignIn(PathBuf);

impl NoSignIn {
    /// The sign-in's file, which nothing makes.
    fn path(&self) -> PathBuf {
        self.0.join("sign-in.json")
    }
}

impl Drop for NoSignIn {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A `NoSignIn` named for the test and this run.
fn no_sign_in(test: &str) -> NoSignIn {
    let folder =
        std::env::temp_dir().join(format!("slack-{test}-no-sign-in-{}", std::process::id()));
    if let Err(error) = std::fs::DirBuilder::new().mode(0o700).create(&folder) {
        panic!(
            "{} couldn't be made afresh, so a case without a sign-in might read \
             what's in it: {error}",
            folder.display()
        );
    }
    NoSignIn(folder)
}

/// Slack as it answers what wants Joel: Ada's direct message with two
/// unread, a channel with one unread and a mention of him, another unread
/// with none, and three mentions in threads.
fn wants_joel(line: &str) -> String {
    let said = if line.contains("client.counts") {
        concat!(
            r#"{"ok": true, "ims": [{"id": "D1", "has_unreads": true, "mention_count": 2,"#,
            r#""last_read": "1730100000.000100"}],"#,
            r#""mpims": [], "channels": [{"id": "C2", "has_unreads": true, "mention_count": 1},"#,
            r#"{"id": "C3", "has_unreads": true, "mention_count": 0,"#,
            r#""last_read": "1730200000.000100"}],"#,
            r#""threads": {"has_unreads": true, "mention_count": 3}}"#
        )
    } else if line.contains("conversations.info?channel=C3") {
        r#"{"ok": true, "channel": {"id": "C3", "is_channel": true, "name": "random"}}"#
    } else if line.contains("conversations.info?channel=D1") {
        r#"{"ok": true, "channel": {"id": "D1", "is_im": true, "user": "U7"}}"#
    } else if line.contains("conversations.info?channel=C2") {
        r#"{"ok": true, "channel": {"id": "C2", "is_channel": true, "name": "launcher"}}"#
    } else if line.contains("users.info?user=U7") {
        r#"{"ok": true, "user": {"id": "U7", "profile": {"real_name": "Ada Lovelace"}}}"#
    } else {
        r#"{"ok": false, "error": "unknown_method"}"#
    };
    said.into()
}

/// A slack-unreads a case started over `run`, stopped once the case lets
/// go of it, so a case failing partway leaves no daemon asking a stand-in
/// that's gone. What it kept beside `run`, its socket's folder and what it
/// asks of Joel, goes then too.
struct Running {
    child: Child,
    run: PathBuf,
}

impl Running {
    /// Stops it, failing the case if it had already ended on its own, and
    /// waits for it to end. What it kept stays until the case lets go.
    fn stop(&mut self) {
        let ended = self
            .child
            .try_wait()
            .expect("couldn't ask whether slack-unreads had ended");
        assert!(
            ended.is_none(),
            "slack-unreads had ended before it was stopped: {ended:?}"
        );
        self.end()
            .expect("slack-unreads couldn't be stopped, or wasn't seen to end");
    }

    /// Kills it and waits for it, as both stopping and letting go do.
    fn end(&mut self) -> std::io::Result<ExitStatus> {
        self.child.kill()?;
        self.child.wait()
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        // Stopped already, or failing: either way, nothing more to say.
        let _ = self.end();
        let _ = std::fs::remove_file(waiting(&self.run));
        if let Some(folder) = socket(&self.run).parent() {
            let _ = std::fs::remove_dir_all(folder);
        }
    }
}

/// slack-unreads, started over the stand-in with this sign-in, asking
/// every 50 ms, answering on a socket beside `run`, a path of the test's
/// own, and keeping what it asks of Joel beside it too (`waiting`).
fn unreads(stand_in: &StandIn, credentials: &std::path::Path, run: &std::path::Path) -> Running {
    unreads_from(
        Command::new(env!("CARGO_BIN_EXE_slack-unreads")),
        stand_in,
        credentials,
        run,
    )
}

/// slack-unreads as `unreads` starts it, through `command`.
fn unreads_from(
    command: Command,
    stand_in: &StandIn,
    credentials: &std::path::Path,
    run: &std::path::Path,
) -> Running {
    Running {
        child: unreads_command(command, stand_in, credentials, run)
            .spawn()
            .unwrap(),
        run: run.to_owned(),
    }
}

/// `command` set to run slack-unreads as `unreads_from` starts it, reading
/// only what the case gives it.
fn unreads_command(
    mut command: Command,
    stand_in: &StandIn,
    credentials: &std::path::Path,
    run: &std::path::Path,
) -> Command {
    command
        .arg(credentials)
        .arg(socket(run))
        .arg(waiting(run))
        .arg(&stand_in.origin)
        .arg("50")
        .stderr(Stdio::null());
    shut_out(&mut command);
    command
}

#[test]
fn slack_unreads_reads_nothing_of_whoever_runs_it_but_what_the_case_sets() {
    let stand_in = StandIn::new(wants_joel);
    let run = PathBuf::from("run");
    let plain = unreads_command(Command::new("slack-unreads"), &stand_in, &run, &run);
    assert_eq!(
        told_of(&plain),
        [
            ("SIGN_IN_KEYRING", None),
            ("LAUNCHER_WORDS", None),
            ("NOTIFY_SOCKET", None),
            ("SLACK_DONE", None),
            ("SLACK_BOTS", None)
        ],
        "a case setting nothing hands slack-unreads none of these"
    );
    let mut command = Command::new("slack-unreads");
    command.env("LAUNCHER_WORDS", WORDS);
    command.env("NOTIFY_SOCKET", "notify");
    let set = unreads_command(command, &stand_in, &run, &run);
    assert_eq!(
        told_of(&set),
        [
            ("SIGN_IN_KEYRING", None),
            ("LAUNCHER_WORDS", Some(WORDS.to_owned())),
            ("NOTIFY_SOCKET", Some("notify".to_owned())),
            ("SLACK_DONE", None),
            ("SLACK_BOTS", None)
        ],
        "what a case sets is kept"
    );
}

/// Where `run` asks Joel to sign in again.
fn waiting(run: &std::path::Path) -> PathBuf {
    run.with_extension("waiting.json")
}

/// Where `run` answers asks.
fn socket(run: &std::path::Path) -> PathBuf {
    run.with_extension("daemons").join("slack-unreads.sock")
}

/// Asks a running slack-unreads one thing over its socket, and what it
/// answered.
fn asked(run: &std::path::Path, ask: &serde_json::Value) -> serde_json::Value {
    let mut stream = reached(run);
    writeln!(stream, "{ask}").unwrap();
    let mut line = String::new();
    BufReader::new(stream).read_line(&mut line).unwrap();
    serde_json::from_str(&line).unwrap()
}

/// A connection to the socket a slack-unreads in `run` answers on, which
/// gives up on an answer after ten seconds. A socket's name is there a
/// moment before anything listens on it, since a name is given and then
/// listened on, so a case that asks as soon as it sees the name is
/// refused now and then on a busy builder; and a name a daemon that
/// stopped left behind is taken away a moment before the next one's is
/// given, so it isn't there at all between the two. A refusal, and a
/// name not there, are tried again, for as long as `until` waits;
/// anything else wrong fails at once.
fn reached(run: &std::path::Path) -> std::os::unix::net::UnixStream {
    let waited = test_pace::Timed::start();
    loop {
        match std::os::unix::net::UnixStream::connect(socket(run)) {
            Ok(stream) => {
                stream
                    .set_read_timeout(Some(Duration::from_secs(10)))
                    .unwrap();
                return stream;
            }
            Err(why) => {
                let passing = matches!(
                    why.kind(),
                    std::io::ErrorKind::ConnectionRefused | std::io::ErrorKind::NotFound
                );
                assert!(
                    passing && waited.within(Duration::from_secs(10)),
                    "nothing took a connection to the socket: {why} ({})",
                    waited.said(Duration::from_secs(10))
                );
            }
        }
        thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn a_socket_named_before_anything_listens_on_it_is_reached_once_something_does() {
    // A name nothing listens on, as a daemon's is between naming its
    // socket and listening: what a listener that has gone leaves behind.
    let run = std::env::temp_dir().join(format!("slack-people-named-{}", std::process::id()));
    let name = socket(&run);
    std::fs::create_dir_all(name.parent().unwrap()).unwrap();
    let _ = std::fs::remove_file(&name);
    drop(std::os::unix::net::UnixListener::bind(&name).unwrap());
    let refused = std::os::unix::net::UnixStream::connect(&name).unwrap_err();
    assert_eq!(
        refused.kind(),
        std::io::ErrorKind::ConnectionRefused,
        "the control: a name nothing listens on refuses"
    );
    let listening = thread::spawn({
        let name = name.clone();
        move || {
            // Long enough that the case asks while the name still
            // refuses, several times over at its twenty milliseconds.
            thread::sleep(Duration::from_millis(100));
            std::fs::remove_file(&name).unwrap();
            // As long again with the name taken away, as it is between
            // one daemon's socket and the next one's, so the case asks
            // while it isn't there too.
            thread::sleep(Duration::from_millis(100));
            let listener = std::os::unix::net::UnixListener::bind(&name).unwrap();
            let (mut taken, _) = listener.accept().unwrap();
            writeln!(taken, "here").unwrap();
        }
    });
    let mut said = String::new();
    BufReader::new(reached(&run)).read_line(&mut said).unwrap();
    assert_eq!(said, "here\n", "what listens in the end is what's reached");
    listening.join().unwrap();
    std::fs::remove_dir_all(name.parent().unwrap()).unwrap();
}

/// Waits until `held` holds, failing with `what` after the ten seconds
/// an idle host needs at most, stretched by how busy this one is
/// (`test_pace`): a case waits on tens of the daemon's rounds, each
/// starting a handful of processes, which a busy builder runs several
/// times slower.
fn until(what: &str, held: impl Fn() -> bool) {
    let waited = test_pace::Timed::start();
    while !held() {
        assert!(
            waited.within(Duration::from_secs(10)),
            "{what} ({})",
            waited.said(Duration::from_secs(10))
        );
        thread::sleep(Duration::from_millis(20));
    }
}

/// What a file says, once it says anything whole.
fn kept(file: &std::path::Path) -> Option<serde_json::Value> {
    serde_json::from_str(&std::fs::read_to_string(file).ok()?).ok()
}

/// What's held of `kind`, each thing as its record says it, in the order
/// listed.
fn listed(run: &std::path::Path, kind: &str) -> Vec<serde_json::Value> {
    let held = asked(
        run,
        &serde_json::json!({"id": kind, "ask": "list", "kind": kind}),
    );
    held["records"]
        .as_array()
        .unwrap()
        .iter()
        .map(|record| record[kind].clone())
        .collect()
}
