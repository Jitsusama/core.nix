//! The daemon the server is run beside (../serve.rs): a stand-in for the
//! node on a socket of its own, speaking the daemon interface, which a case
//! starts to answer its watches or to fail them a way a daemon does, and
//! which says what it did with each and when; and a socket that takes no
//! connection until a case opens it. A steer it answers as the node does,
//! or, for an address named here, fails as a node can.

use std::io::{BufRead, BufReader, Write};
use std::net::Shutdown;
use std::os::fd::AsRawFd;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::Path;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::PATIENCE;

/// How long the server waits before it asks a daemon again once a try has
/// ended (src/upstream.rs), so no watch is asked sooner after the last.
const AGAIN: Duration = Duration::from_secs(2);

/// What the stand-in does with a watch asked of it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Does {
    /// Answers it with its records.
    Answers,
    /// Answers it with its records, then hangs up, as a daemon does that
    /// dies once it has answered.
    AnswersOnce,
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

impl Does {
    /// Whether the watch's try has ended once it is done, so the server
    /// asks again, and no sooner than `AGAIN` after.
    fn ends_the_try(self) -> bool {
        !matches!(self, Self::Answers | Self::AnswersLate)
    }

    /// Whether the case, not the stand-in, decides when it is done.
    fn waits_to_be_let_go(self) -> bool {
        matches!(self, Self::Holds | Self::AnswersLate)
    }
}

/// One watch the stand-in was asked: what it did with it, the soonest the
/// server could have connected to ask it, when the stand-in took that
/// connection, and when it was done with the watch, or none while it
/// isn't. The server connected somewhere between the first two.
struct Watched {
    does: Does,
    could: Instant,
    taken: Instant,
    done: Option<Instant>,
}

/// Every watch asked, and the soonest the next could be.
struct Met {
    watches: Vec<Watched>,
    could: Instant,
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
    met: Arc<(Mutex<Met>, Condvar)>,
    let_go: Sender<()>,
    held: Arc<Mutex<Receiver<()>>>,
    /// How many connections it has read to their end.
    read: Arc<(Mutex<usize>, Condvar)>,
}

impl StandIn {
    pub fn start(socket: &Path, does: &[Does]) -> Self {
        Self::on(
            UnixListener::bind(socket).expect("the stand-in listens"),
            does,
        )
    }

    /// The stand-in taking each connection `listener` is given.
    fn on(listener: UnixListener, does: &[Does]) -> Self {
        let (let_go, held) = mpsc::channel();
        let met = Met {
            watches: Vec::new(),
            could: Instant::now(),
        };
        let stand_in = Self {
            said_to: Arc::default(),
            heard: Arc::default(),
            does: does.into(),
            met: Arc::new((Mutex::new(met), Condvar::new())),
            let_go,
            held: Arc::new(Mutex::new(held)),
            read: Arc::default(),
        };
        let answering = stand_in.clone();
        thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let (answering, taken) = (answering.clone(), Instant::now());
                thread::spawn(move || {
                    answer(stream, &answering, taken);
                    let (read, moved) = &*answering.read;
                    *read.lock().expect("the connections read") += 1;
                    moved.notify_all();
                });
            }
        });
        stand_in
    }

    /// What it does with the watch just asked on a connection `taken`
    /// then, and which it is, counted for `has_met`.
    fn meets(&self, taken: Instant) -> (usize, Does) {
        let (met, moved) = &*self.met;
        let mut met = met.lock().expect("the watches met");
        let does = self.does[met.watches.len().min(self.does.len() - 1)];
        let could = met.could;
        met.watches.push(Watched {
            does,
            could,
            taken,
            done: None,
        });
        moved.notify_all();
        (met.watches.len() - 1, does)
    }

    /// Notes that it is about to be done with the watch `which`. Where
    /// that ends the server's try, the next watch can be asked no sooner
    /// than `AGAIN` from now.
    fn ends(&self, which: usize) {
        let mut met = self.met.0.lock().expect("the watches met");
        if met.watches[which].does.ends_the_try() {
            met.could = Instant::now() + AGAIN;
        }
    }

    /// Notes that it is done with the watch `which`, as of now.
    fn done(&self, which: usize) {
        let mut met = self.met.0.lock().expect("the watches met");
        met.watches[which].done = Some(Instant::now());
    }

    /// How many watches it has been asked.
    pub fn met(&self) -> usize {
        self.met.0.lock().expect("the watches met").watches.len()
    }

    /// Waits until it has been asked `watches` watches. The server asks again
    /// only once it has taken the last try's end in, so by the second ask the
    /// first's end is how its watch stands.
    pub fn has_met(&self, watches: usize) {
        let (met, moved) = &*self.met;
        let met = met.lock().expect("the watches met");
        let (met, waited) = moved
            .wait_timeout_while(met, PATIENCE, |met| met.watches.len() < watches)
            .expect("the watches met");
        assert!(
            !waited.timed_out(),
            "the server asked the daemon for {} watches, not {watches}",
            met.watches.len()
        );
    }

    /// No watch can have been asked before now: a case says so just before
    /// its page asks, where the stand-in was started long before.
    pub fn asked_from_now(&self) {
        self.met.0.lock().expect("the watches met").could = Instant::now();
    }

    /// What a case says of a page told otherwise than it is owed, where
    /// its feed gives a daemon `within` milliseconds: `wrong`, the
    /// server's fault, unless the stand-in itself was that long over a
    /// watch it was to be done with at once. Then what the page was told
    /// may be true, and the case says the machine was too slow to judge
    /// by. The server's time runs from its connection, which the stand-in
    /// knows only to lie between the soonest it could be and its own
    /// taking of it: a watch done with in time by the one and not by the
    /// other is said as both, the fault and the doubt.
    pub fn or_too_slow(&self, within: u64, wrong: &str) -> String {
        self.or_past(within, wrong, false)
    }

    /// The same of the watches it held until the case let them go, where
    /// the case is to let one go inside `within` milliseconds.
    pub fn or_let_go_too_late(&self, within: u64, wrong: &str) -> String {
        self.or_past(within, wrong, true)
    }

    /// `wrong`, or that the machine was too slow to judge by, or both,
    /// as the watches say that the case lets go, or doesn't, as `let_go`
    /// says, each held to `within` milliseconds from the server's asking.
    fn or_past(&self, within: u64, wrong: &str, let_go: bool) -> String {
        let (now, within) = (Instant::now(), Duration::from_millis(within));
        let met = self.met.0.lock().expect("the watches met");
        let mut doubt = None;
        for (which, watch) in met.watches.iter().enumerate() {
            let done = watch.done.unwrap_or(now);
            let (least, most) = (
                done.duration_since(watch.taken),
                done.duration_since(watch.could),
            );
            let was = if watch.done.is_some() {
                "was"
            } else {
                "wasn't"
            };
            let which = which + 1;
            if watch.does.waits_to_be_let_go() != let_go || most < within {
                continue;
            }
            if least >= within {
                return format!(
                    "the machine was too slow for this case to judge by: the stand-in {was} \
                     done with watch {which} {least:?} after it took the connection, where \
                     the case holds it to {within:?}"
                );
            }
            doubt.get_or_insert_with(|| {
                format!(
                    "{wrong}; or the machine was too slow to judge by, since the stand-in \
                     {was} done with watch {which} between {least:?} and {most:?} after the \
                     server asked it, where the case holds it to {within:?}"
                )
            });
        }
        doubt.unwrap_or_else(|| wrong.to_owned())
    }

    /// Waits until it has read `connections` connections to their end, so
    /// that whatever was written on them, answered or not, has been heard.
    pub fn has_read(&self, connections: usize) {
        let (read, moved) = &*self.read;
        let read = read.lock().expect("the connections read");
        let (read, waited) = moved
            .wait_timeout_while(read, PATIENCE, |read| *read < connections)
            .expect("the connections read");
        assert!(
            !waited.timed_out(),
            "the stand-in read {read} connections to their end, not {connections}"
        );
    }

    /// Every act on the house it has heard, as each was asked, in the
    /// order heard.
    pub fn homes(&self) -> Vec<Value> {
        let heard = self.heard.lock().expect("what it heard");
        let homes = heard.iter().filter(|asked| asked["ask"] == "home");
        homes.cloned().collect()
    }

    /// Every steer it has heard, as each was asked, in the order heard.
    pub fn steers(&self) -> Vec<Value> {
        let heard = self.heard.lock().expect("what it heard");
        let steers = heard.iter().filter(|asked| asked["ask"] == "steer");
        steers.cloned().collect()
    }

    /// Lets the watch or the steer it holds go, to its hang-up or its
    /// answer.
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

/// The machine it says it put every steer on.
pub const MACHINE: &str = "skiff";

/// The addresses it steers otherwise than by answering at once: one it
/// takes the steer for and hangs up on without a word, one it holds the
/// steer for until the case lets it go, and one no session goes by, which
/// it refuses in `NOBODY`.
pub const HUNG_UP_ON: &str = "GULL";
pub const HELD: &str = "HERON";
pub const NOBODY_BY: &str = "FINCH";
pub const NOBODY: &str = "no session goes by FINCH now";

/// The addresses it answers otherwise than as steered, standing in for
/// the launcher's daemon: one whose answer it keeps for a session
/// nothing hears, and one whose pick bids, which it refuses in `BIDS`.
pub const UNHEARD: &str = "WREN";
pub const BIDS_BY: &str = "SWIFT";
pub const BIDS: &str = "that answer bids on a change, which only a key of Joel's own bids";

/// The device it refuses an act on the house for, standing in for net,
/// in net's own code and words (modules/net's src/home/act.rs).
pub const NO_DEVICE: &str = "mac:02:00:00:00:00:ee";
pub const NO_DEVICE_SAID: &str = "no device of the house goes by mac:02:00:00:00:00:ee";

fn answer(stream: UnixStream, stand_in: &StandIn, taken: Instant) {
    let (said_to, heard) = (&stand_in.said_to, &stand_in.heard);
    let mut out = stream.try_clone().expect("its stream");
    let mut lines = BufReader::new(stream).lines();
    while let Some(line) = lines.next() {
        let Ok(asked) = serde_json::from_str::<Value>(&line.unwrap_or_default()) else {
            return;
        };
        heard.lock().expect("what it heard").push(asked.clone());
        let id = asked["id"].clone();
        let mut watch = None;
        let answer = match asked["ask"].as_str() {
            Some("hello") => json!({"id": id, "version": 1, "domain": "node"}),
            Some("watch") => {
                let (which, does) = stand_in.meets(taken);
                if does.waits_to_be_let_go() {
                    let held = stand_in.held.lock().expect("the watch it holds");
                    held.recv().expect("the test lets it go");
                }
                stand_in.ends(which);
                watch = Some((which, does));
                match does {
                    Does::HangsUp | Does::Holds => Value::Null,
                    Does::Refuses => json!({"id": id, "error": {"message": NOT_READY}}),
                    Does::Answers | Does::AnswersOnce | Does::AnswersLate => {
                        if does != Does::AnswersOnce {
                            let watcher = out.try_clone().expect("its stream");
                            said_to.lock().expect("the watches").push(watcher);
                        }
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
            Some("steer") => match asked["address"].as_str() {
                Some(HUNG_UP_ON) => return,
                Some(NOBODY_BY) => {
                    json!({"id": id, "error": {"code": "refused", "message": NOBODY}})
                }
                held => {
                    if held == Some(HELD) {
                        let held = stand_in.held.lock().expect("the steer it holds");
                        held.recv().expect("the test lets it go");
                    }
                    json!({"id": id, "steered": {"machine": MACHINE}})
                }
            },
            Some("talk") => match asked["address"].as_str() {
                Some(NOBODY_BY) => {
                    json!({"id": id, "error": {"code": "unsteered", "message": NOBODY}})
                }
                _ => json!({"id": id, "steered": {"machine": MACHINE, "surface": "page"}}),
            },
            Some("answer") => match asked["address"].as_str() {
                Some(UNHEARD) => json!({"id": id, "kept": UNHEARD}),
                Some(BIDS_BY) => {
                    json!({"id": id, "error": {"code": "unsteered", "message": BIDS}})
                }
                _ => json!({"id": id, "steered": {"machine": MACHINE}}),
            },
            Some("home") => match asked["device"].as_str() {
                Some(NO_DEVICE) => json!({"id": id, "error": {"code": "no-device",
                    "message": NO_DEVICE_SAID, "said": NO_DEVICE_SAID}}),
                _ => json!({"id": id, "done": true}),
            },
            _ => json!({"id": id, "error": {"code": "unknown-ask"}}),
        };
        let said = answer.is_null() || writeln!(out, "{answer}").is_ok();
        // Hung up on by its own hand rather than as its streams are let
        // go, so the time noted is no sooner than the server could read
        // its end of the connection gone.
        let hangs_up = matches!(
            watch,
            Some((_, Does::HangsUp | Does::Holds | Does::AnswersOnce))
        );
        if hangs_up {
            let _ = out.shutdown(Shutdown::Both);
        }
        if let Some((which, _)) = watch {
            stand_in.done(which);
        }
        if hangs_up {
            return;
        }
        if !said {
            // Its asker hung up. A node reads on all the same, so what was
            // written before the hang-up is still heard, and none answered.
            let written = lines.by_ref().map_while(Result::ok);
            let asks = written.filter_map(|line| serde_json::from_str::<Value>(&line).ok());
            heard.lock().expect("what it heard").extend(asks);
            return;
        }
    }
}

/// A socket that listens and takes no connection, as one systemd holds
/// does once its backlog is full while the unit behind it hangs: a
/// connect to it waits, and neither fails nor is taken, until the case
/// opens it.
pub struct Full {
    listener: UnixListener,
    fills: UnixStream,
}

impl Full {
    pub fn at(socket: &Path) -> Self {
        let listener = UnixListener::bind(socket).expect("the full socket listens");
        // std listens with the longest backlog the kernel gives and has no
        // word for a shorter one. Listening again with none leaves room
        // for the one connection Linux queues all the same, which the
        // stand-in's own then takes up.
        // SAFETY: the descriptor is the listener's own, open for as long
        // as `listener` lives, and listen(2) reads nothing else.
        let listening = unsafe { libc::listen(listener.as_raw_fd(), 0) };
        assert_eq!(listening, 0, "the full socket kept its long backlog");
        let fills = UnixStream::connect(socket).expect("the connection that fills its backlog");
        Self { listener, fills }
    }

    /// Takes connections from now on, as the unit behind the socket does
    /// once it is up: the one that filled its backlog, gone unspoken, then
    /// the server's, doing `does` with their watches.
    pub fn opens(self, does: &[Does]) -> StandIn {
        drop(self.fills);
        StandIn::on(self.listener, does)
    }
}
