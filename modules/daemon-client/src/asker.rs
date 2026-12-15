//! An asker standing in: a process of its own, which asks a socket
//! what a case hands it and says each answer back.
//!
//! Some asks are answered by who asked them: a show of a cell is the
//! person's own press, and what serves it reads who asked from the
//! process the kernel names and the ones that started it
//! (../who-asked). A case that asked such a thing itself would be
//! answered by who ran the case. A session runs these cases as often
//! as a builder does, and a test program then carries what a session's
//! command carries, so its own ask would be refused.
//!
//! So the asker is the test program run again as one case of its own,
//! which each program that uses this names [`ASKING`] and has call
//! [`stands_in`]. His own press is stood in for by an asker started
//! with none of a session's names, by a process that then ends, which
//! leaves the asker no starter that carries one; a session's command by
//! an asker started carrying one, or started by a process that carries
//! one and stays.

use std::cell::RefCell;
use std::io::{BufRead, BufReader, Write};
use std::net::Shutdown;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use serde_json::Value;

use crate::{Client, until};

/// What a command a pi session ran carries in its environment, as the
/// harness sets them. Written here and not read from what is asked, so
/// a name it stopped reading fails a case rather than passing unread by
/// both.
pub const A_SESSION_S: [&str; 3] = ["PI_BASH_CALL", "SUBAGENT_SUPERVISOR", "SUBAGENT_RUN_ID"];

/// The case that is an asker standing in, run only as another starts
/// it: a test program that starts askers holds an ignored case of this
/// name, which calls [`stands_in`]. The case sits at the program's
/// root, since it is run by its exact name: one in a module is never
/// found, and the asker then never comes.
pub const ASKING: &str = "an_asker_standing_in";

/// Names the socket an asker standing in asks at.
const ASKS_AT: &str = "DAEMON_CLIENT_ASKER_ASKS_AT";

/// Names the socket of a case's own an asker standing in takes each ask
/// from and says each answer to, a line of JSON each way.
const ASKED_FROM: &str = "DAEMON_CLIENT_ASKER_ASKED_FROM";

/// Names what a process does that starts the asker rather than being it:
/// `leaves` it, ending at once, or `stays` until the asker ends.
const STARTS: &str = "DAEMON_CLIENT_ASKER_STARTS";

/// Names the process an asker waits to have been left by before it asks.
const LEFT_BY: &str = "DAEMON_CLIENT_ASKER_LEFT_BY";

/// How long a case waits on an asker's answer, which is past the longest
/// a show waits on a window, so a case whose asker died fails saying so
/// rather than hanging.
const PATIENCE: Duration = Duration::from_secs(20);

/// Whose an asker standing in is, as what it asks reads it.
pub enum Whose {
    /// His own press: it carries none of a session's names, and nothing
    /// that started it is left to carry one.
    His,
    /// A session's command, which carries this name itself.
    ASessionS(&'static str),
    /// What a session's command started with its names taken off: it
    /// carries none, and the process that started it carries this one.
    StartedByASessionS(&'static str),
}

/// How many askers this program has started, which names each one's
/// socket apart.
static ASKERS: AtomicU32 = AtomicU32::new(0);

/// An asker standing in, hung up on once it's dropped. One the case
/// started itself has ended by then; one his press stands in for was
/// left by what the case started, and ends by itself a moment after.
pub struct Asker {
    /// The process a case started for it: the asker, or the one that
    /// started the asker.
    started: Child,
    asks: UnixStream,
    answers: BufReader<UnixStream>,
}

impl Asker {
    /// An asker of the socket at `asks_at`, which is `whose`, once it's
    /// ready to ask; its own socket is made in `folder`.
    pub fn started(asks_at: &Path, folder: &Path, whose: &Whose) -> Asker {
        let number = ASKERS.fetch_add(1, Ordering::Relaxed);
        let socket = folder.join(format!("asker-{number}"));
        let listener = UnixListener::bind(&socket).expect("the asker's socket is made");
        listener
            .set_nonblocking(true)
            .expect("its socket takes no waiting");
        let mut command = standing_in(ASKING);
        command.env(ASKS_AT, asks_at).env(ASKED_FROM, &socket);
        for name in [STARTS, LEFT_BY].into_iter().chain(A_SESSION_S) {
            command.env_remove(name);
        }
        match whose {
            Whose::His => command.env(STARTS, "leaves"),
            Whose::ASessionS(mark) => command.env(mark, "1"),
            Whose::StartedByASessionS(mark) => command.env(STARTS, "stays").env(mark, "1"),
        };
        let started = command.spawn().expect("an asker standing in starts");
        let came = RefCell::new(None);
        until("the asker never came to be asked", || {
            *came.borrow_mut() = listener.accept().ok();
            came.borrow().is_some()
        });
        let (asks, _) = came.into_inner().expect("the asker came");
        asks.set_nonblocking(false)
            .expect("its answers are waited on");
        asks.set_read_timeout(Some(PATIENCE))
            .expect("the socket takes a timeout");
        let answers = BufReader::new(asks.try_clone().expect("the socket is cloned"));
        Asker {
            started,
            asks,
            answers,
        }
    }

    /// The process a case started for it: the asker itself where it is a
    /// session's command, and otherwise the one that started the asker,
    /// which has ended where the asker is his own press.
    pub fn started_as(&self) -> u32 {
        self.started.id()
    }

    /// What `asked` is answered, asked by this asker.
    pub fn asks(&mut self, asked: &Value) -> Value {
        writeln!(self.asks, "{asked}").expect("the asker is handed the ask");
        let mut said = String::new();
        self.answers
            .read_line(&mut said)
            .expect("the asker says the answer");
        serde_json::from_str(&said).expect("the asker said an answer")
    }
}

impl Drop for Asker {
    fn drop(&mut self) {
        // Hung up on, the asker ends, and so does one that stayed for it.
        let _ = self.asks.shutdown(Shutdown::Both);
        let _ = self.started.wait();
    }
}

/// This test program run again as the case `case` alone, which stands in
/// for a process of its own.
pub fn standing_in(case: &str) -> Command {
    let mut command = Command::new(std::env::current_exe().expect("this test has a path"));
    command
        .args([case, "--exact", "--ignored", "--quiet"])
        .stdout(Stdio::null());
    command
}

/// What the case [`ASKING`] does: asks the socket it was told each ask
/// its case hands it, and says each answer back, until the case hangs
/// up. Told to start the asker instead, it starts one that carries none
/// of a session's names and leaves it or stays. Run as a case of its
/// own it does nothing, having been told no socket.
pub fn stands_in() {
    let (Some(asks_at), Some(case)) = (std::env::var_os(ASKS_AT), std::env::var_os(ASKED_FROM))
    else {
        return;
    };
    if let Ok(starts) = std::env::var(STARTS) {
        let mut asker = standing_in(ASKING);
        asker.env_remove(STARTS);
        for mark in A_SESSION_S {
            asker.env_remove(mark);
        }
        if starts == "leaves" {
            asker.env(LEFT_BY, std::process::id().to_string());
            // Left running as this ends, which is the point of it: the
            // asker is then no child of anything a session started.
            std::mem::forget(asker.spawn().expect("the asker starts"));
        } else {
            asker.status().expect("the asker ran");
        }
        return;
    }
    if let Ok(starter) = std::env::var(LEFT_BY) {
        let starter: u32 = starter.parse().expect("a process's number");
        until("the process that started the asker never left it", || {
            std::os::unix::process::parent_id() != starter
        });
    }
    let case = UnixStream::connect(case).expect("the case's socket is there");
    let mut says = case.try_clone().expect("the case's socket is cloned");
    let mut client = Client::connect(Path::new(&asks_at));
    for asked in BufReader::new(case).lines() {
        let Ok(asked) = asked else {
            break;
        };
        let asked: Value = serde_json::from_str(&asked).expect("an ask is JSON");
        let said = client.ask(&asked);
        writeln!(says, "{said}").expect("the answer is said");
    }
}
