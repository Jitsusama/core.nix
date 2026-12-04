//! The realm as a room's session reads it, where it can't open the node's
//! own socket: every session, machine and builder, where work would go,
//! and the records a read of the cells lists, each as the node's own socket
//! answers it (Joel, 4 December: every cloud machine does everything).
//! They start, end and steer nothing.
//!
//! Who reads is never what the ask says. The kernel names the asking
//! process, the node's record of its holds names the one it runs in, and
//! the fence that hold started in is the node's own word, written beside
//! the hold as it started ([`crate::hold::say_fenced`]). That word is
//! the node's alone only where its sessions run as an account of their
//! own, which can't write the folder of holds, so only there is it
//! heeded. A hold in the strict fence, which reads strangers' text, one
//! the node said no fence of, and any hold where sessions run as the
//! node's account read as before: their own machine's cells alone
//! ([`super::cells`]), since what a strict session reads a stranger may
//! be told (WCJQSG f0b41a8a, for Joel; his to reverse).

use std::collections::BTreeMap;
use std::sync::Arc;

use serde::Deserialize;
use serde_json::{Map, Value};
use tokio::io::{BufReader, Lines};
use tokio::net::unix::{OwnedReadHalf, OwnedWriteHalf};
use tokio::sync::watch;

use super::super::{BUILDER, Counts, Shared, Vouched, formed, team, woven, write};
use super::own;
use crate::daemon;
use crate::declared::Kind;
use crate::placement::Work;
use crate::receptor;
use crate::store::Store;
use crate::wire::{By, Reply, Request};

/// The kinds a read of the cells lists, as `mycelium cells` asks them of
/// a node's own socket: no other kind is held here.
const LISTED: [&str; 7] = [
    team::KIND,
    "session",
    "machine",
    receptor::KIND,
    BUILDER,
    formed::KIND,
    woven::KIND,
];

/// A read as the node's own socket takes it, a line each, so a client of
/// that socket reads through this one unchanged.
#[derive(Debug, Deserialize)]
pub(super) enum Wire {
    /// Every session the node knows of, on this machine and others.
    Sessions,
    /// What every machine of the realm is.
    Machines,
    /// The builders its machines lend, which `mycelium machines` says
    /// beside them.
    Builders,
    /// Which machine of the realm this work should go to, counting
    /// nothing.
    Place(Work),
}

impl Wire {
    /// What it reads, for the node's log.
    const fn reads(&self) -> &'static str {
        match self {
            Self::Sessions => "the realm's sessions",
            Self::Machines => "the realm's machines",
            Self::Builders => "the realm's builders",
            Self::Place(_) => "where work would go",
        }
    }
}

/// What opens a connection that reads the realm.
pub(super) enum First {
    /// One read, and any after it.
    Wire(Wire),
    /// The daemon interface's hello, which a read of the cells opens with.
    Hello(daemon::Ask),
}

impl First {
    /// The read `line` opens with, if it opens with one.
    pub(super) fn of(line: &str) -> Option<Self> {
        if let Ok(read) = serde_json::from_str(line) {
            return Some(Self::Wire(read));
        }
        match daemon::read(line) {
            Ok(
                hello @ daemon::Ask {
                    what: daemon::What::Hello,
                    ..
                },
            ) => Some(Self::Hello(hello)),
            _ => None,
        }
    }
}

/// The hold process `pid` runs in and the fence the node started it in,
/// where it reads the realm; or why it reads its own machine's cells
/// alone, in one line.
fn reader<S: Store>(shared: &Shared<S>, pid: i32) -> Result<(String, Kind), String> {
    let held = own::hold_of(&shared.held, pid, &shared.processes)?;
    let alone = "so it reads its own machine's cells alone";
    if !shared.starts_apart {
        return Err(format!(
            "this node's sessions run as its own account, which may write what says {held}'s \
             fence, {alone}; the realm is read on the node's own socket"
        ));
    }
    match crate::hold::fenced_in(&shared.held, &held) {
        Some(kind) if kind < Kind::Strict => Ok((held, kind)),
        Some(_) => Err(format!("{held} runs in the strict fence, {alone}")),
        None => Err(format!(
            "this node said no fence it started {held} in, as of one held before it said \
             them, {alone}"
        )),
    }
}

/// Answers the read `first` opens with, and each after it on `lines`,
/// for process `pid`, until it hangs up or asks anything else; one that
/// may not read the realm is refused once and hung up on.
pub(super) async fn keep<S: Store>(
    first: First,
    shared: &Shared<S>,
    pid: i32,
    mut lines: Lines<BufReader<OwnedReadHalf>>,
    mut writing: OwnedWriteHalf,
) {
    let (held, kind) = match reader(shared, pid) {
        Ok(reader) => reader,
        Err(why) => {
            // A client that hung up already hears nothing either way.
            let _ = match first {
                First::Wire(_) => write(&mut writing, &Reply::Err(why)).await,
                First::Hello(hello) => {
                    let refusal = daemon::Refusal::Refused(why);
                    write(&mut writing, &daemon::refused(&hello.id, &refusal)).await
                }
            };
            return;
        }
    };
    let mut read = match first {
        First::Hello(hello) => {
            // Which hold reads, never what it read.
            said!("the worker's session in {held} reads the realm's cells");
            let listed = Arc::new(Listed(shared.clone()));
            return daemon::speak(listed, hello, lines, writing).await;
        }
        First::Wire(read) => read,
    };
    // Asked as the node, vouched for as the hold's fence, since no client
    // of the node's own socket asks: a placement is held to the machines
    // an agent in that fence may run on.
    let mut node = shared.clone();
    node.client = None;
    node.client_started = None;
    node.vouched = Some(Arc::new(Vouched {
        by: By::Agent(kind),
        charged: None,
        unfenced: None,
        sprouted_from: None,
    }));
    loop {
        said!("the worker's session in {held} reads {}", read.reads());
        let reply = match read {
            Wire::Sessions => node.answer(Request::Sessions),
            Wire::Machines => node.answer(Request::Machines),
            Wire::Builders => node.answer(Request::Builders),
            Wire::Place(work) => node.place_asked(&work, Counts::Never).await,
        };
        if write(&mut writing, &reply).await.is_err() {
            return;
        }
        let Ok(Some(line)) = lines.next_line().await else {
            return;
        };
        read = match serde_json::from_str(&line) {
            Ok(read) => read,
            Err(error) => {
                let refused = Reply::Err(format!("not a read of the realm: {error}"));
                let _ = write(&mut writing, &refused).await;
                return;
            }
        };
    }
}

/// The node as a read of the cells lists it: the kinds in [`LISTED`],
/// each as the node holds it, and nothing steered.
struct Listed<S>(Shared<S>);

impl<S: Store> daemon::Holds for Listed<S> {
    fn kinds(&self) -> BTreeMap<String, Vec<&'static str>> {
        let mut kinds = self.0.kinds();
        kinds.retain(|kind, _| LISTED.contains(&kind.as_str()));
        kinds
    }

    fn records(&self, kind: &str) -> Option<BTreeMap<String, daemon::Record>> {
        LISTED
            .contains(&kind)
            .then(|| self.0.records(kind))
            .flatten()
    }

    fn told(&self, kind: &str) -> Option<watch::Receiver<u64>> {
        LISTED.contains(&kind).then(|| self.0.told(kind)).flatten()
    }

    fn health(&self) -> Map<String, Value> {
        self.0.health()
    }

    fn built(&self) -> Option<&daemon::Built> {
        self.0.built()
    }

    fn deep(&self, kind: &str) -> Vec<&'static str> {
        self.0.deep(kind)
    }

    fn newest_first(&self, kind: &str) -> bool {
        self.0.newest_first(kind)
    }

    fn readies(&self, kind: &str) -> bool {
        self.0.readies(kind)
    }

    fn ready(&self, kind: &str) {
        self.0.ready(kind);
    }
}

/// Why nothing is steered, updated or carried through the worker socket.
const READS_ALONE: &str = "the worker socket reads the realm and steers, updates and carries \
                           nothing";

impl<S: Store> daemon::Steers for Listed<S> {
    fn steer(
        &self,
        _address: &str,
        _said: &Value,
    ) -> impl Future<Output = Result<String, String>> + Send {
        std::future::ready(Err(READS_ALONE.to_owned()))
    }

    fn update(&self, _machine: &str) -> impl Future<Output = Result<Value, String>> + Send {
        std::future::ready(Err(READS_ALONE.to_owned()))
    }

    fn carry(&self, _quest: &str, _to: &str) -> impl Future<Output = Result<Value, String>> + Send {
        std::future::ready(Err(READS_ALONE.to_owned()))
    }
}
