//! The daemon the server is run beside (../serve.rs): a stand-in for the
//! node on a socket of its own, speaking the daemon interface, which a case
//! starts to answer its watches or to fail them a way a daemon does.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::Path;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Condvar, Mutex};
use std::thread;

use serde_json::{Value, json};

use super::PATIENCE;

/// What the stand-in does with a watch asked of it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Does {
    /// Answers it with its records.
    Answers,
    /// Hangs up unanswered, as a daemon does that dies as it is asked.
    HangsUp,
    /// Refuses it in `NOT_READY`, as a daemon does that isn't ready yet.
    Refuses,
    /// Holds the connection and says nothing until the test lets it go,
    /// as a socket systemd holds does while its unit hangs, then hangs up.
    Holds,
    /// Holds the connection as silently until let go, then answers.
    AnswersLate,
}

/// A daemon standing in for the node: it answers hello, a watch of
/// `session` with two records and a get, and says what a test hands it to
/// every watch it holds. It meets each watch in turn with the next thing
/// it was started to do, and every watch after them with the last.
#[derive(Clone)]
pub struct StandIn {
    said_to: Arc<Mutex<Vec<UnixStream>>>,
    /// Every ask it has heard, as it was asked.
    pub heard: Arc<Mutex<Vec<Value>>>,
    does: Arc<[Does]>,
    met: Arc<(Mutex<usize>, Condvar)>,
    let_go: Sender<()>,
    held: Arc<Mutex<Receiver<()>>>,
}

impl StandIn {
    pub fn start(socket: &Path, does: &[Does]) -> Self {
        let listener = UnixListener::bind(socket).expect("the stand-in listens");
        let (let_go, held) = mpsc::channel();
        let stand_in = Self {
            said_to: Arc::default(),
            heard: Arc::default(),
            does: does.into(),
            met: Arc::default(),
            let_go,
            held: Arc::new(Mutex::new(held)),
        };
        let answering = stand_in.clone();
        thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let answering = answering.clone();
                thread::spawn(move || answer(stream, &answering));
            }
        });
        stand_in
    }

    /// What it does with the watch just asked, counted for `has_met`.
    fn meets(&self) -> Does {
        let (met, moved) = &*self.met;
        let mut met = met.lock().expect("the watches met");
        let does = self.does[(*met).min(self.does.len() - 1)];
        *met += 1;
        moved.notify_all();
        does
    }

    /// How many watches it has been asked.
    pub fn met(&self) -> usize {
        *self.met.0.lock().expect("the watches met")
    }

    /// Waits until it has been asked `watches` watches. The server asks again
    /// only once it has taken the last try's end in, so by the second ask the
    /// first's end is how its watch stands.
    pub fn has_met(&self, watches: usize) {
        let (met, moved) = &*self.met;
        let met = met.lock().expect("the watches met");
        let (met, waited) = moved
            .wait_timeout_while(met, PATIENCE, |met| *met < watches)
            .expect("the watches met");
        assert!(
            !waited.timed_out(),
            "the server asked the daemon for {met} watches, not {watches}"
        );
    }

    /// Lets the watch it holds go, to its hang-up or its answer.
    pub fn lets_go(&self) {
        self.let_go.send(()).expect("the stand-in holds a watch");
    }

    /// Says `line` to every watch, as the server's watch is asked under id 2.
    pub fn say(&self, mut line: Value) {
        line["id"] = json!(2);
        for watcher in self.said_to.lock().expect("the watches").iter_mut() {
            writeln!(watcher, "{line}").expect("the stand-in says it");
        }
    }
}

/// The words it refuses a watch in.
pub const NOT_READY: &str = "it is starting";

fn answer(stream: UnixStream, stand_in: &StandIn) {
    let (said_to, heard) = (&stand_in.said_to, &stand_in.heard);
    let mut out = stream.try_clone().expect("its stream");
    for line in BufReader::new(stream).lines() {
        let Ok(asked) = serde_json::from_str::<Value>(&line.unwrap_or_default()) else {
            return;
        };
        heard.lock().expect("what it heard").push(asked.clone());
        let id = asked["id"].clone();
        let answer = match asked["ask"].as_str() {
            Some("hello") => json!({"id": id, "version": 1, "domain": "node"}),
            Some("watch") => {
                let does = stand_in.meets();
                if matches!(does, Does::Holds | Does::AnswersLate) {
                    let held = stand_in.held.lock().expect("the watch it holds");
                    held.recv().expect("the test lets it go");
                }
                match does {
                    // Its end of the connection goes with it, which the
                    // server reads as the daemon hanging up.
                    Does::HangsUp | Does::Holds => return,
                    Does::Refuses => json!({"id": id, "error": {"message": NOT_READY}}),
                    Does::Answers | Does::AnswersLate => {
                        let watcher = out.try_clone().expect("its stream");
                        said_to.lock().expect("the watches").push(watcher);
                        json!({"id": id, "records": [
                            {"key": "session:a", "title": "A", "cwd": "/home/joel/a"},
                            {"key": "session:b", "title": "B", "cwd": "/home/joel/b"}
                        ]})
                    }
                }
            }
            Some("get") => json!({"id": id, "records": [
                {"key": "session:a", "title": "A", "cwd": "/home/joel/a"}
            ]}),
            _ => json!({"id": id, "error": {"code": "unknown-ask"}}),
        };
        if writeln!(out, "{answer}").is_err() {
            return;
        }
    }
}
