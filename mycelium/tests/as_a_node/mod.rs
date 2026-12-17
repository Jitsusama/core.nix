//! A socket answered as a node's is, for a command that asks one: each
//! ask it makes is one client, one line and one answer. And what a
//! node says of a machine, as it answers with it.

use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::Path;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

/// What a node says the machine `name` is, with `taken` as its fact.
pub fn said(name: &str, taken: &Value) -> Value {
    json!({
        "name": name, "measured_at": "2026-12-05T10:00:00Z", "state": "ready",
        "os": null, "arch": "x86_64", "model": null, "cpu": {"model": null, "cores": null},
        "memory": null, "disk": null, "accelerators": null, "power": null, "room": null,
        "declared": null, "declares_nothing": true, "reached": {}, "updated": null,
        "taken": taken, "health": null,
    })
}

/// What a node says this machine, kestrel, is, with `taken` as its
/// fact.
pub fn machine(taken: &Value) -> Value {
    json!({"Ok": {"Machine": said("kestrel", taken)}})
}

/// Serves `socket` as a node would, answering each client that comes
/// with the next of `answers`, and says what each asked. An answer of
/// null is none: the node goes once it has read the ask. A client that
/// hasn't come in half a minute ends it, so a command that asks less
/// than a test expects fails the test and doesn't hold it. It knows no
/// machine but its own ([`node_among`]).
pub fn node(socket: &Path, answers: Vec<Value>) -> JoinHandle<Vec<Value>> {
    node_among(socket, answers, &[])
}

/// [`node`], knowing `others` as the machines it says when asked for
/// every machine. That ask is answered whenever it comes, takes none
/// of `answers` and isn't among what was asked: a command may ask it
/// before any other ask, and a test says only what it asked beside.
pub fn node_among(socket: &Path, answers: Vec<Value>, others: &[Value]) -> JoinHandle<Vec<Value>> {
    let listener = UnixListener::bind(socket).expect("the node listens");
    listener.set_nonblocking(true).expect("it waits by turns");
    let others = json!({"Ok": {"Machines": others}});
    std::thread::spawn(move || {
        let mut asked = Vec::new();
        for answer in answers {
            let (client, ask) = loop {
                let (client, ask) = comes(&listener, &answer, &asked);
                if ask != json!("Machines") {
                    break (client, ask);
                }
                writeln!(&client, "{others}").expect("it is answered");
            };
            asked.push(ask);
            if !answer.is_null() {
                writeln!(&client, "{answer}").expect("it is answered");
            }
        }
        asked
    })
}

/// The next client at `listener` and what it asks.
fn comes(listener: &UnixListener, answer: &Value, asked: &[Value]) -> (UnixStream, Value) {
    let waited = Instant::now();
    let client = loop {
        match listener.accept() {
            Ok((client, _)) => break client,
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                assert!(
                    waited.elapsed() < Duration::from_secs(30),
                    "no client came for {answer}; asked so far: {asked:?}"
                );
                std::thread::sleep(Duration::from_millis(10));
            }
            Err(error) => panic!("a client comes: {error}"),
        }
    };
    client
        .set_nonblocking(false)
        .expect("it reads the ask whole");
    let mut line = String::new();
    BufReader::new(&client)
        .read_line(&mut line)
        .expect("it asks");
    let ask = serde_json::from_str(&line).expect("an ask is JSON");
    (client, ask)
}
