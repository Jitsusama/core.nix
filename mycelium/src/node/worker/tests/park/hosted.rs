//! A pi host asking its node who is joined to a conversation it
//! holds: `StartedOwn` naming a `conversation`, answered how the
//! joins said to the node of that one stand, to the process proved
//! its host and to no other.

use std::fs;
use std::path::Path;
use std::sync::Arc;

use serde_json::{Value, json};

use super::super::asker::{asked, present};
use super::super::reads::{client_with, worker_below, worker_machine};
use super::super::said_starting;
use super::{AT, booked};
use crate::node::Shared;
use crate::node::asker::Processes;
use crate::node::joins::{Joins, Standing};
use crate::node::uncounted::Hosted;
use crate::node::worker::Holdings;
use crate::store::memory::Memory;

/// The session this process holds as a pi host where a case says so.
const SESSION: &str = "s-kite-01";

/// The conversation that host holds [`SESSION`] as.
const KITE: &str = "c-kite";

/// The key that host says itself by: as its sessions' owner, as the
/// host of each conversation and on its own record, as a host does.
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
fn holds(machine: &Shared<Memory>, dir: &Path, held: (&str, &str), nth: &str) {
    held_by(machine, dir, held, nth, HOST);
}

/// Stands `session` on `machine` as [`holds`] does, its presence
/// saying the host by `owner` as the session's owner and by
/// [`HOST`] as the conversation's host.
fn held_by(
    machine: &Shared<Memory>,
    dir: &Path,
    (session, conversation): (&str, &str),
    nth: &str,
    owner: &str,
) {
    let pid = std::process::id();
    let owner = json!({"pid": pid, "startTicks": 500, "host": owner});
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
    listed_by(dir, sessions, HOST);
}

/// Writes that record as [`lists`] does, bearing `key`.
fn listed_by(dir: &Path, sessions: &[&str], key: &str) {
    let pid = std::process::id();
    let sessions: Vec<Value> = sessions.iter().map(|id| json!({"id": id})).collect();
    let record = json!({"key": key, "sessions": sessions,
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

/// Tells `machine`'s node of a join of `conversation`, as a window
/// on skiff says one at the node's own socket; its key.
fn joins(machine: &Shared<Memory>, conversation: &str) -> u64 {
    let window = serde_json::from_value(json!({"terminal": "kitty", "id": "7"}))
        .expect("a window as a join says it");
    let of = Joins::Hosted {
        host: HOST.to_owned(),
        conversation: conversation.to_owned(),
    };
    let at = "2026-12-14T09:00:00Z".parse().expect("a time");
    (machine.lock().joins)
        .join(("skiff".to_owned(), of, window), (None, "skiff"), at)
        .expect("the join is kept")
}

/// What `machine` answers a connection of this process's whose one
/// ask is who is joined to `conversation`.
async fn told_of(machine: &Shared<Memory>, conversation: &str) -> Value {
    let client = client_with(machine, &Holdings::default());
    let ask = json!({"StartedOwn": {"conversation": conversation}});
    asked(client, ask).await.1
}

/// The answer that names `conversation` and counts nothing.
fn uncounted(conversation: &str) -> Value {
    json!({"Ok": {"StartedOwn": {
        "held": "5e551011",
        "by": "unknown",
        "conversation": conversation,
    }}})
}

/// What a process no host of `conversation` is refused with, `named`
/// being how the refusal says the conversation.
fn no_host_of(named: &str) -> Value {
    let pid = std::process::id();
    json!({"Err": format!(
        "process {pid} is no pi host this node proved holds conversation {named}, so it is \
         not told who is joined to it; ask with no `conversation` to read the start of your \
         own hold"
    )})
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

/// What the log's line of a refused ask begins with.
const UNTOLD: &str = "mycelium: who is joined to conversation";

/// The answer that names `conversation` and counts `joined` joins.
fn counted(conversation: &str, joined: u32) -> Value {
    let mut told = uncounted(conversation);
    told["Ok"]["StartedOwn"]["joined"] = json!(joined);
    told
}

/// The refusal that says `why` no host is told, ending by the one
/// thing left a host to do.
fn untold(why: &str) -> Value {
    json!({"Err": format!("{why}; take no count as nobody proved there")})
}

/// Lets go of the join `key` told `machine`'s node, as its
/// connection closes `at`.
fn leaves(machine: &Shared<Memory>, key: u64, at: &str) {
    let at = at.parse().expect("a time");
    machine.lock().joins.leaves(key, "skiff", at);
}

// No node hears a hosted conversation begin, so nothing of a start
// is its to say; what only the node knows of one is its count of
// the joins said to it. The host that holds a conversation asks of
// it by its id and is answered that count, with the hold the host
// runs in, on a connection of its own or on the one that holds a
// presence.
#[tokio::test]
async fn a_pi_host_is_told_how_many_are_joined_to_a_conversation_it_holds() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = hosting(dir.path());
    // The book's start of the host's own hold is no start of the
    // conversation, and is left out.
    let by_osprey = json!({"at": AT, "by": {"Agent": "fence"}, "started_by": "OSPREY"});
    booked(&machine, by_osprey, "skiff", "5e551011");
    let (first, second) = (joins(&machine, KITE), joins(&machine, KITE));
    assert_eq!(
        told_of(&machine, KITE).await,
        counted(KITE, 2),
        "the two joins that stand, and nothing of a start"
    );

    // One that leaves while another stands leaves no time; the last
    // to leave says since when none is joined.
    leaves(&machine, first, "2026-12-14T09:00:03Z");
    assert_eq!(
        told_of(&machine, KITE).await,
        counted(KITE, 1),
        "the one join that stands still, and no leaving"
    );
    leaves(&machine, second, "2026-12-14T09:00:05Z");
    let mut none = counted(KITE, 0);
    none["Ok"]["StartedOwn"]["unjoined_since"] = json!("2026-12-14T09:00:05Z");
    assert_eq!(
        told_of(&machine, KITE).await,
        none,
        "none joined, since the last left"
    );

    // Asked on the connection that holds a presence, which goes on.
    let asking = json!({"StartedOwn": {"conversation": KITE}});
    let session = present(&machine, &Holdings::default(), "01c3").await;
    let (session, after) = asked(session, asking).await;
    assert_eq!(after, none, "the same, asked after a presence");
    let (_, tidies) = asked(session, json!({"Tidies": {}})).await;
    assert!(
        tidies["Ok"]["Tidies"].is_object(),
        "and its connection goes on to answer what the node tidies: {tidies}"
    );
    assert_eq!(
        said_starting(UNTOLD),
        Vec::<String>::new(),
        "the log says nothing of an ask that was answered"
    );
}

// A node counts the joins of a conversation only where every join
// that may stand was said to it. Where one may stand that it can't
// count, it answers no count at all, since 0 would read as nobody
// there: no join said of it since the node began, and one the node
// refused, which may stand as long as it likes.
#[tokio::test]
async fn a_host_is_told_no_count_of_a_conversation_whose_joins_its_node_cant_count() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = hosting(dir.path());
    assert_eq!(
        told_of(&machine, KITE).await,
        uncounted(KITE),
        "no count and no leaving, where no join of it was ever said"
    );
    let key = joins(&machine, KITE);
    leaves(&machine, key, "2026-12-14T09:00:05Z");
    let refused = Hosted {
        host: HOST.to_owned(),
        conversation: KITE.to_owned(),
    };
    machine.lock().joins.refused("skiff", refused, true);
    assert_eq!(
        told_of(&machine, KITE).await,
        uncounted(KITE),
        "no count and no leaving, while a join the node refused may stand"
    );
}

// Only the host that holds a conversation is told of it: a presence
// here must say a host holds a session as that conversation, and
// the asker must prove as that session's host, its own record
// listing the session. Any other is refused in words that end by
// the ask it does have, the conversation it named cut short and
// escaped, since anyone may name one. The log says a reason once,
// whatever is named after.
#[tokio::test]
async fn a_process_that_proves_no_host_of_a_conversation_is_refused_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut machine = worker_machine(dir.path(), None);
    hears_hosts(&mut machine, dir.path());
    assert_eq!(
        told_of(&machine, KITE).await,
        no_host_of(KITE),
        "refused whole, where no presence says a host holds it"
    );
    let pid = std::process::id();
    let once = [format!(
        "{UNTOLD} {KITE} isn't told: process {pid} is no pi host this node proved holds that \
         conversation"
    )];
    assert_eq!(said_starting(UNTOLD), once, "the log says why, once");

    holds(&machine, dir.path(), (SESSION, KITE), "3");
    lists(dir.path(), &["s-gull-09"]);
    assert_eq!(
        told_of(&machine, KITE).await,
        no_host_of(KITE),
        "refused, where the host's own record lists no such session"
    );
    lists(dir.path(), &[SESSION]);
    assert_eq!(
        told_of(&machine, KITE).await,
        uncounted(KITE),
        "answered, once the host's own record lists the session"
    );
    assert_eq!(
        told_of(&machine, "c-gull").await,
        no_host_of("c-gull"),
        "refused of a conversation no presence says it holds"
    );

    let long = format!("c\n{}", "x".repeat(70));
    let cut = format!("c\\n{}", "x".repeat(62));
    assert_eq!(
        told_of(&machine, &long).await,
        no_host_of(&cut),
        "the conversation said in 64 characters, a new line escaped"
    );
    assert_eq!(
        told_of(&machine, &"c".repeat(256)).await,
        no_host_of(&"c".repeat(64)),
        "a conversation named in 256 bytes is weighed"
    );
    assert_eq!(
        told_of(&machine, &"c".repeat(257)).await,
        json!({"Err": "a conversation is named in at most 256 bytes; name it by its id"}),
        "one named in 257 bytes is refused before anything is weighed"
    );
    assert_eq!(
        said_starting(UNTOLD),
        once,
        "and the log says no more, whatever was named since"
    );
}

// The joins are counted under the key a presence says the
// conversation's host by, and the proof reads the key it says the
// session's owner by, which the host's own record bears. A host says
// one key for both; a presence that says two would choose by its
// second which count a proved host reads, so it proves no host.
#[tokio::test]
async fn a_host_its_presence_says_by_two_keys_is_told_of_no_conversation() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut machine = worker_machine(dir.path(), None);
    hears_hosts(&mut machine, dir.path());
    held_by(&machine, dir.path(), (SESSION, KITE), "3", "work");
    listed_by(dir.path(), &[SESSION], "work");
    assert_eq!(
        told_of(&machine, KITE).await,
        no_host_of(KITE),
        "refused whole, the host said by `work` as the owner, on its record too, and by \
         `work-background` as the conversation's host"
    );
    let apart = tempfile::tempdir().expect("a temporary folder");
    assert_eq!(
        told_of(&hosting(apart.path()), KITE).await,
        uncounted(KITE),
        "answered, where the presence and the record say the host by the one key"
    );
}

// A host's ask is taken only where no other process of its user
// could make the host ask: the kernel lets none but forebears
// trace, and node's inspector is shut. Each refusal says what lets
// another in, whole, and ends by what is left a host to do; the
// log says each reason once, without that end.
#[tokio::test]
async fn no_host_is_told_where_another_process_could_ask_as_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = hosting(dir.path());
    let pid = std::process::id();
    let traces = "any process here may trace another of its user, so a host's ask can't be \
                  told from a command's";
    let unsaid = "this machine doesn't say who may trace a process, so a host's ask can't be \
                  told from a command's";
    let opens = format!(
        "process {pid} runs node without --disable-sigusr1 as its first option, so any \
         process of its user may open its inspector, so its ask can't be told from a command's"
    );
    traced_by(dir.path(), "0");
    assert_eq!(
        told_of(&machine, KITE).await,
        untold(traces),
        "refused whole, where any process may trace another"
    );
    fs::remove_file(dir.path().join("proc/sys/kernel/yama/ptrace_scope"))
        .expect("the kernel's word on tracing goes");
    assert_eq!(
        told_of(&machine, KITE).await,
        untold(unsaid),
        "refused whole, where the kernel says nothing of who may trace"
    );
    traced_by(dir.path(), "1");
    runs_node(dir.path(), "");
    assert_eq!(
        told_of(&machine, KITE).await,
        untold(&opens),
        "refused whole, where a signal opens the host's inspector"
    );
    runs_node(dir.path(), "--disable-sigusr1\0");
    assert_eq!(
        told_of(&machine, KITE).await,
        uncounted(KITE),
        "answered, once the host runs as its unit starts it"
    );
    let said: Vec<String> = [traces, unsaid, opens.as_str()]
        .iter()
        .map(|why| format!("{UNTOLD} {KITE} isn't told: {why}"))
        .collect();
    assert_eq!(said_starting(UNTOLD), said, "the log says each reason once");
}

// Where a machine tells no host from a command at all, none is
// told, in that machine's words: one run unattended, where every
// run is told its agent, and one whose tools tell of its processes,
// which can't say when one started. A name's length is weighed
// before the machine, and the machine before its asker's hold.
#[tokio::test]
async fn no_host_is_told_on_a_machine_that_tells_no_host_from_a_command() {
    let unattended = "this machine runs unattended, where every run is told its agent, so no \
                      host is told of its conversation";
    let startless = "this machine can't say when a process started, so no host is told of \
                     its conversation";
    for (wanted, listed) in [(unattended, false), (startless, true)] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let processes = |dir: &Path| {
            Arc::new(if listed {
                Processes::Listed("/".into())
            } else {
                Processes::Folder(dir.join("proc")).unattended()
            })
        };
        let mut machine = hosting(dir.path());
        machine.processes = processes(dir.path());
        assert_eq!(
            told_of(&machine, KITE).await,
            untold(wanted),
            "refused whole in the machine's words, ending by what is left a host"
        );
        assert_eq!(
            told_of(&machine, &"c".repeat(257)).await,
            json!({"Err": "a conversation is named in at most 256 bytes; name it by its id"}),
            "a name too long is refused for its length first, whatever the machine"
        );

        // The machine is weighed before its asker's hold is.
        let apart = tempfile::tempdir().expect("a temporary folder");
        let mut nowhere = worker_below(apart.path(), None, None);
        hears_hosts(&mut nowhere, apart.path());
        nowhere.processes = processes(apart.path());
        assert_eq!(
            told_of(&nowhere, KITE).await,
            untold(wanted),
            "the machine's words still, of an asker that runs in no hold"
        );
    }
}
