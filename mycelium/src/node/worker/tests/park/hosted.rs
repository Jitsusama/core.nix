//! A pi host asking its node who is joined to a conversation it
//! holds: `StartedOwn` naming a `conversation`, answered how the
//! joins said to the node of that one stand, to the process proved
//! its host and to no other.

use std::fs;
use std::path::Path;

use serde_json::{Value, json};

use super::super::asker::asked;
use super::super::reads::{client_with, worker_below, worker_machine};
use super::{AT, booked};
use crate::node::Shared;
use crate::node::joins::Standing;
use crate::node::worker::Holdings;
use crate::store::memory::Memory;

/// The session this process holds as a pi host where a case says so.
const SESSION: &str = "s-kite-01";

/// The conversation that host holds [`SESSION`] as.
const KITE: &str = "c-kite";

/// The key that host's presences say it by.
const HOST: &str = "work-background";

/// This process's folder in the stand-in for `/proc` under `dir`.
fn own_process(dir: &Path) -> std::path::PathBuf {
    dir.join("proc").join(std::process::id().to_string())
}

/// Says, under `dir`, that the kernel lets a process be traced by its
/// forebears alone (`1`) or by any process of its user (`0`).
fn traced_by(dir: &Path, scope: &str) {
    let file = dir.join("proc/sys/kernel/yama/ptrace_scope");
    fs::create_dir_all(file.parent().expect("its folder")).expect("its folder is made");
    fs::write(file, scope).expect("who may trace is written");
}

/// Says, under `dir`, that this process runs the pi host's script
/// under node given `options`, in an environment that loads no code.
fn runs_node(dir: &Path, options: &str) {
    let line = format!("node\0{options}/x/scripts/pi-host.ts\0background\0");
    fs::write(own_process(dir).join("cmdline"), line).expect("its command line is written");
    fs::write(own_process(dir).join("environ"), "PATH=/bin\0").expect("its environment");
}

/// Makes `machine`, whose folder is `dir`, one where a pi host can be
/// told from a command: only forebears trace, this process runs node
/// with its inspector shut as a host's unit starts it, and the node
/// reads hosts' records and sessions' logs under `dir`, with no join
/// said to it yet and none it can't count.
fn hears_hosts(machine: &mut Shared<Memory>, dir: &Path) {
    machine.hosts = dir.join("hosts");
    machine.logs = dir.join("sessions");
    fs::create_dir_all(&machine.hosts).expect("the hosts' folder is made");
    machine.lock().joins = Standing::began(dir.join("joins-work.json"), None, Vec::new);
    traced_by(dir, "1");
    runs_node(dir, "--disable-sigusr1\0");
}

/// Stands `session` on `machine` as one this process holds as a pi
/// host, as `conversation`: its presence says so, naming this
/// process and the start the fixture gives it, and this process
/// holds its log open as its descriptor `nth`.
fn holds(machine: &Shared<Memory>, dir: &Path, (session, conversation): (&str, &str), nth: &str) {
    let pid = std::process::id();
    let owner = json!({"pid": pid, "startTicks": 500, "host": "work"});
    let says = json!({"session": session, "addresses": [], "groups": [], "busy": false,
                      "state": "listening", "fence": "strict",
                      "at": jiff::Timestamp::now().to_string(), "owner": owner,
                      "hosted": {"host": HOST, "conversation": conversation}});
    machine.store.start_here(session, says, true);
    let log = (machine.logs.join("--home-kite--"))
        .join(format!("2026-12-14T09-00-00-000Z_{session}.jsonl"));
    fs::create_dir_all(log.parent().expect("its folder")).expect("its folder is made");
    fs::write(&log, "").expect("its log is written");
    crate::stand_in::holds_open(&own_process(dir).join("fd"), nth, &log);
}

/// Writes the record this process keeps as a pi host under `dir`, of
/// the `sessions` it holds.
fn lists(dir: &Path, sessions: &[&str]) {
    let pid = std::process::id();
    let sessions: Vec<Value> = sessions.iter().map(|id| json!({"id": id})).collect();
    let record = json!({"key": "work", "sessions": sessions,
                        "owner": {"pid": pid, "startTicks": 500}});
    fs::write(
        dir.join("hosts").join(format!("{pid}-500.json")),
        record.to_string(),
    )
    .expect("the host's record is written");
}

/// A machine in `dir` on which this process is a pi host proved to
/// hold [`SESSION`] as [`KITE`], below the program of hold 5e551011.
fn hosting(dir: &Path) -> Shared<Memory> {
    let mut machine = worker_machine(dir, None);
    hears_hosts(&mut machine, dir);
    holds(&machine, dir, (SESSION, KITE), "3");
    lists(dir, &[SESSION]);
    machine
}

/// What `machine` answers a connection of this process's whose one
/// ask is who is joined to `conversation`.
async fn told_of(machine: &Shared<Memory>, conversation: &str) -> Value {
    let client = client_with(machine, &Holdings::default());
    let ask = json!({"StartedOwn": {"conversation": conversation}});
    asked(client, ask).await.1
}

// The hold is the socket's own rule: an asker the kernel shows below
// no hold's program is refused as every ask of its own hold is,
// whether it proves the host of the conversation it names or
// proves nothing, so its hold is weighed before any proof is.
#[tokio::test]
async fn a_host_in_no_hold_is_refused_as_any_asker_in_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut machine = worker_below(dir.path(), None, None);
    hears_hosts(&mut machine, dir.path());
    let no_hold = json!({"Err": "this process runs in no hold here"});
    assert_eq!(
        told_of(&machine, KITE).await,
        no_hold,
        "refused in the words every ask of an asker's own hold is, proving nothing"
    );
    holds(&machine, dir.path(), (SESSION, KITE), "3");
    lists(dir.path(), &[SESSION]);
    assert_eq!(
        told_of(&machine, KITE).await,
        no_hold,
        "refused in those words still, once it proves the conversation's host"
    );
}

// An ask that names no conversation, by leaving the key out or by
// saying none for it, is of the asker's own hold's start, as it was
// before a conversation could be named, a host's ask included.
#[tokio::test]
async fn a_host_naming_no_conversation_is_told_of_its_own_holds_start() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = hosting(dir.path());
    let by_osprey = json!({"at": AT, "by": {"Agent": "fence"}, "started_by": "OSPREY"});
    booked(&machine, by_osprey, "skiff", "5e551011");
    let own = json!({"Ok": {"StartedOwn": {
        "held": "5e551011",
        "by": {"cell": "OSPREY"},
        "at": AT,
    }}});
    for ask in [json!({}), json!({"conversation": null})] {
        let client = client_with(&machine, &Holdings::default());
        let (_, told) = asked(client, json!({"StartedOwn": ask.clone()})).await;
        assert_eq!(told, own, "its own hold's start, of an ask that says {ask}");
    }
}
