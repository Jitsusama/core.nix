//! What a list of the sessions says each held session's hold uses.
//! Nothing a node answered said what one session costs its machine,
//! so whatever empties a machine or draws its cells could choose by
//! neither memory nor processor. A hold a service manager started
//! runs in a scope of its own, and the kernel counts that scope:
//! these hold the node to saying those counts of each session of
//! this machine a hold of its own keeps, read as a list is asked and
//! never laid on the sessions it holds.

use std::process::Command;

use super::*;
use crate::stand_in::Process;

// The same, asked by the machine's name of the sessions named.
mod by_name;
// A list asked over and over, which copies and writes anew what moved.
mod lines_kept;
// The bytes the session's own log holds, said beside it.
mod log_said;
// What the machine's firewall counted of the scope's traffic.
mod traffic;
// And what its work trees hold on the machine's disk.
mod trees_said;

/// The group the stand-in kernel runs each hold's scope in.
const AGENTS: &str = "user.slice/user-1000.slice/user@1000.service/agents.slice";

/// When the holds these cases keep began.
const SINCE: &str = "2026-12-07T19:00:00Z";

/// The scope a service manager runs the hold `id` in.
fn scope(id: &str) -> String {
    format!("{AGENTS}/mycelium-pi-{id}.scope")
}

/// Keeps in `dir`'s held folder a hold `id` begun at `since`, its
/// holder the process `holder`, which runs, and its program the
/// process `program`, started as `command`.
fn held_by(dir: &Path, id: &str, (holder, program): (u32, u32), since: &str, command: &[&str]) {
    let held = dir.join("held");
    fs::create_dir_all(&held).expect("the held folder");
    let keeps = hold::Held {
        id: id.to_owned(),
        command: command.iter().map(|word| (*word).to_owned()).collect(),
        folder: "/".into(),
        holder,
        pid: program,
        parked: false,
        since: since.to_owned(),
        joined: Some(0),
        unjoined_since: None,
        windows: Vec::new(),
    };
    let record = serde_json::to_vec(&keeps).expect("a record");
    fs::write(held.join(format!("{id}.json")), record).expect("its record");
    fs::write(hold::socket(&held, id), "").expect("its socket stands");
}

/// A process that runs for as long as its case does, to stand as a
/// hold's holder: each hold a holder of its own, as the kernel tells
/// the control group of each apart.
fn holder() -> Process {
    Process::start(Command::new("sleep").arg("3600"))
}

/// Has the stand-in kernel in `dir` say the process `pid` runs in the
/// control group `group`, as its `cgroup` file does.
fn runs_in(dir: &Path, pid: u32, group: &str) {
    let process = dir.join("proc").join(pid.to_string());
    fs::create_dir_all(&process).expect("the process's folder");
    fs::write(process.join("cgroup"), format!("0::/{group}\n")).expect("its group");
}

/// Has the stand-in kernel in `dir` say `said` in the file `name` of
/// the control group `group`, or nothing there where `said` is none.
fn counts(dir: &Path, group: &str, name: &str, said: Option<&str>) {
    let group = dir.join("cgroup").join(group);
    fs::create_dir_all(&group).expect("the group's folder");
    match said {
        Some(said) => fs::write(group.join(name), said).expect("the count is written"),
        None => drop(fs::remove_file(group.join(name))),
    }
}

/// Has the stand-in kernel in `dir` count the scope of the hold `id`
/// as a machine's does: its processor time, its memory now and at
/// its most, what it read and wrote on two disks, and three
/// processes.
fn counted(dir: &Path, id: &str) {
    let said = [
        (
            "cpu.stat",
            "usage_usec 50553974\nuser_usec 47003606\nsystem_usec 3550367\n",
        ),
        ("memory.current", "770293760\n"),
        ("memory.peak", "861659136\n"),
        (
            "io.stat",
            "8:16 rbytes=147456 wbytes=303255552 rios=36 wios=23035 dbytes=0 dios=0\n\
             8:0 rbytes=1000 wbytes=2000 rios=1 wios=2 dbytes=0 dios=0\n",
        ),
        ("cgroup.procs", "7001\n7011\n7012\n"),
    ];
    for (name, said) in said {
        counts(dir, &scope(id), name, Some(said));
    }
}

/// What a list says the scope [`counted`] uses, read at `at` of a
/// hold begun at `since`, whose session the node finds no log of,
/// on a machine that keeps no count of its scopes' traffic.
fn all_counted(at: &Value, since: &str) -> Value {
    json!({"at": at, "since": since, "cpu_usec": 50_553_974_u64,
           "memory_bytes": 770_293_760_u64, "memory_peak_bytes": 861_659_136_u64,
           "read_bytes": 148_456, "written_bytes": 303_257_552_u64, "processes": 3,
           "log_bytes": null, "trees": null, "traffic_unsaid": "uncounted"})
}

/// Skiff's node over `dir` and what `store` holds, reading the
/// kernel's word from the stand-in in `dir`: its processes under
/// `proc`, where the node's own list of mounts says control groups
/// are mounted at `cgroup` beside it.
fn skiff_over(dir: &Path, store: &Memory) -> Shared<Memory> {
    let procs = dir.join("proc");
    fs::create_dir_all(procs.join("self")).expect("the kernel's folder");
    let mounts = format!(
        "proc /proc proc rw,nosuid,nodev,noexec,relatime 0 0\n\
         cgroup2 {} cgroup2 rw,nosuid,nodev,noexec,relatime 0 0\n",
        dir.join("cgroup").display()
    );
    fs::write(procs.join("self/mounts"), mounts).expect("its mounts");
    let mut skiff = started(dir, store);
    skiff.processes = Arc::new(Processes::Folder(procs).unattended());
    skiff
}

/// Skiff's node over `dir`, its one session `s-1` the program of the
/// hold `ab12`, in a scope of its own that the kernel counts
/// ([`counted`]), and that hold's holder, which runs while it is kept.
fn one_in_its_scope(dir: &Path) -> (Shared<Memory>, Process) {
    let (store, holds) = (Memory::default(), holder());
    held_by(dir, "ab12", (holds.pid(), 7001), SINCE, &["pi"]);
    runs_in(dir, holds.pid(), &scope("ab12"));
    counted(dir, "ab12");
    store.start_here("s-1", says("s-1", "OAR001", 7001), true);
    (skiff_over(dir, &store), holds)
}

/// Each session skiff's node lists, as a client asking its socket
/// for them reads it, by its id.
fn listed(skiff: &Shared<Memory>) -> BTreeMap<String, Value> {
    let Ok(Response::Sessions(all)) = skiff.answer(Request::Sessions) else {
        panic!("a node lists its sessions");
    };
    let row = |one: &Session| serde_json::to_value(one).expect("a session in JSON");
    all.iter().map(|one| (one.id.clone(), row(one))).collect()
}

/// What a list of skiff's sessions says `session`'s hold uses, or
/// null where it says none.
fn uses(skiff: &Shared<Memory>, session: &str) -> Value {
    let all = listed(skiff);
    all.get(session)
        .and_then(|row| row.get("uses"))
        .cloned()
        .unwrap_or(Value::Null)
}

/// When the reading `uses` says was made.
fn read_at(uses: &Value) -> jiff::Timestamp {
    let at = uses["at"].as_str().and_then(|at| at.parse().ok());
    at.unwrap_or_else(|| panic!("a reading says when it was made: {uses}"))
}

// The settled key: when it was read, since when the hold stands, and
// six counts of its scope, each a whole number.
#[tokio::test]
async fn a_list_says_what_a_held_sessions_scope_uses_as_the_kernel_counts_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let before = jiff::Timestamp::now();
    let (skiff, _holds) = one_in_its_scope(dir.path());

    let said = uses(&skiff, "s-1");
    assert_eq!(said, all_counted(&said["at"], SINCE), "every count");
    assert!(
        read_at(&said) >= before,
        "read as the list was asked, by the node's clock: {said}"
    );
    let row = &listed(&skiff)["s-1"];
    assert_eq!(row["held"], json!("ab12"), "of the hold its row names");
}

// A kernel from before a count, or a scope with no such controller,
// leaves a file out, and one may say what is no number: that count is
// null, never nought, and the others are said.
#[tokio::test]
async fn a_count_the_kernel_says_none_of_is_null_beside_those_it_says() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _holds) = one_in_its_scope(dir.path());
    counts(dir.path(), &scope("ab12"), "memory.peak", None);
    counts(dir.path(), &scope("ab12"), "io.stat", None);
    counts(
        dir.path(),
        &scope("ab12"),
        "cpu.stat",
        Some("usage_usec soon\n"),
    );

    let said = uses(&skiff, "s-1");
    let mut wanted = all_counted(&said["at"], SINCE);
    for none in [
        "memory_peak_bytes",
        "read_bytes",
        "written_bytes",
        "cpu_usec",
    ] {
        wanted[none] = Value::Null;
    }
    assert_eq!(said, wanted, "each the kernel says none of is null");
}

// A scope is a hold's only by its name: the last name of its
// holder's control group, for that hold's own id, on the one line
// the kernel says of the groups this reads. A holder in another
// hold's scope, in a login's session, in a group whose path climbs
// out of what this node is shown, in one only an older kind of group
// names or in none the kernel says is no such hold, so nothing
// else's counts are said as a session's.
#[tokio::test]
async fn only_a_hold_in_the_scope_named_for_it_says_what_it_uses() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let climbs = format!("{AGENTS}/../mycelium-pi-ab78.scope");
    let older = format!("{AGENTS}/mycelium-pi-ef01.scope");
    let holds = [
        ("ab12", Some(format!("0::/{}\n", scope("ab12")))),
        ("cd34", Some(format!("0::/{}\n", scope("ab12")))),
        (
            "ef56",
            Some("0::/user.slice/user-1000.slice/session-3.scope\n".to_owned()),
        ),
        ("ab78", Some(format!("0::/{climbs}\n"))),
        ("ef01", Some(format!("1:name=systemd:/{older}\n"))),
        ("cd90", None),
    ];
    let mut holders = Vec::new();
    for (nth, (id, group)) in (1_u32..).zip(&holds) {
        let holds = holder();
        held_by(dir.path(), id, (holds.pid(), 7000 + nth), SINCE, &["pi"]);
        let process = dir.path().join("proc").join(holds.pid().to_string());
        fs::create_dir_all(&process).expect("the process's folder");
        if let Some(group) = group {
            fs::write(process.join("cgroup"), group).expect("its group");
        }
        counted(dir.path(), id);
        let session = format!("s-{nth}");
        store.start_here(
            &session,
            says(&session, &format!("OAR00{nth}"), 7000 + nth),
            true,
        );
        holders.push(holds);
    }
    // What the path that climbs would name, were it followed.
    for (name, said) in [("memory.current", "1\n"), ("cgroup.procs", "1\n")] {
        counts(dir.path(), &climbs, name, Some(said));
    }
    let skiff = skiff_over(dir.path(), &store);

    let all = listed(&skiff);
    let says_uses: Vec<(&str, bool)> = (1_u32..)
        .zip(&holds)
        .map(|(nth, (id, _))| {
            let row = &all[&format!("s-{nth}")];
            assert_eq!(row["held"], json!(id), "each is held: {row}");
            (*id, row.get("uses").is_some())
        })
        .collect();
    assert_eq!(
        says_uses,
        [
            ("ab12", true),
            ("cd34", false),
            ("ef56", false),
            ("ab78", false),
            ("ef01", false),
            ("cd90", false),
        ],
        "the hold in its own scope alone, though each is held"
    );
}

// A session in a pi host is held by a hold that only joins it: that
// hold's scope counts the joining program and not the session's pi,
// so its row says none. And a session on another machine says none
// here, whatever hold of this machine bears its hold's id: its own
// machine's node says it.
#[tokio::test]
async fn a_session_in_a_host_and_one_elsewhere_say_none_beside_one_that_does() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (own, joiner) = (holder(), holder());
    held_by(dir.path(), "ab12", (own.pid(), 7001), SINCE, &["pi"]);
    let joins = ["pi-join", "--session", "s-hosted"];
    held_by(dir.path(), "cd34", (joiner.pid(), 7002), SINCE, &joins);
    runs_in(dir.path(), own.pid(), &scope("ab12"));
    runs_in(dir.path(), joiner.pid(), &scope("cd34"));
    counted(dir.path(), "ab12");
    counted(dir.path(), "cd34");
    store.start_here("s-1", says("s-1", "OAR001", 7001), true);
    let mut hosted = says("s-hosted", "OAR002", 7009);
    hosted["hosted"] = json!({"host": "host-1", "conversation": "c-1"});
    store.start_here("s-hosted", hosted, true);
    let mut far = says("s-far", "OAR003", 7001);
    far[mesh::HELD_AS] = json!("ab12");
    store.start_elsewhere("s-far", "tern", far);
    let skiff = skiff_over(dir.path(), &store);

    let all = listed(&skiff);
    let says_uses: Vec<(&str, &str, &Value, bool)> = ["s-1", "s-hosted", "s-far"]
        .into_iter()
        .map(|id| {
            let row = &all[id];
            let machine = row["machine"].as_str().unwrap_or_default();
            (id, machine, &row["held"], row.get("uses").is_some())
        })
        .collect();
    assert_eq!(
        says_uses,
        [
            ("s-1", "skiff", &json!("ab12"), true),
            ("s-hosted", "skiff", &json!("cd34"), false),
            ("s-far", "tern", &json!("ab12"), false),
        ],
        "this machine's session in a hold of its own alone"
    );
}

// A figure that moves at each read, laid on the sessions the node
// holds, would make every session's record change at every read and
// be told on each watch and over each link. It is laid on the list
// as it is answered and on nothing kept.
#[tokio::test]
async fn what_a_scope_uses_is_laid_on_the_list_alone_and_on_no_session_held() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _holds) = one_in_its_scope(dir.path());

    let said = uses(&skiff, "s-1");
    assert_eq!(said, all_counted(&said["at"], SINCE), "the list says it");
    let held = skiff.lock().state.sessions();
    let rows: Vec<Value> = (held.iter())
        .map(|one| serde_json::to_value(one).expect("a session in JSON"))
        .collect();
    assert_eq!(rows.len(), 1, "the one session the node holds");
    assert_eq!(rows[0].get("uses"), None, "the session held says none");
    let watched = daemon::Holds::records(&skiff, "session").expect("its records");
    let watched: Vec<Value> = watched.values().map(daemon::Record::value).collect();
    assert_eq!(watched.len(), 1, "the one record a watch is told");
    assert_eq!(watched[0].get("uses"), None, "a watch is told none");
    assert_eq!(watched[0]["held"], json!("ab12"), "of the session held");
}

// A list is asked many times a second where a view polls, and a
// reading opens five files a hold. So a reading is kept for a time
// and a list inside it says the reading again, `at` and all: a count
// that moved is said only by a reading made later. Once the reading
// has aged a list reads anew.
#[tokio::test]
async fn a_moved_count_is_said_only_by_a_later_reading_and_is_read_again_in_time() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _holds) = one_in_its_scope(dir.path());
    let first = uses(&skiff, "s-1");
    assert_eq!(first["memory_bytes"], json!(770_293_760_u64), "as counted");

    counts(dir.path(), &scope("ab12"), "memory.current", Some("42\n"));
    let second = uses(&skiff, "s-1");
    let anew = second["memory_bytes"] == json!(42) && read_at(&second) > read_at(&first);
    assert!(
        second == first || anew,
        "the reading kept, or one made later: {first} then {second}"
    );

    let moved = tokio::time::timeout(PATIENCE, async {
        loop {
            let now = uses(&skiff, "s-1");
            if now["memory_bytes"] == json!(42) {
                break now;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    });
    let moved = moved.await.expect("a reading that aged is made again");
    assert!(read_at(&moved) > read_at(&first), "and says when: {moved}");
}

// What is kept of a reading goes with its hold: a hold begun since
// under an id one before it had is read for itself, and says since
// when it stands.
#[tokio::test]
async fn a_hold_begun_under_an_id_read_before_is_read_for_itself() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, holds) = one_in_its_scope(dir.path());
    let first = uses(&skiff, "s-1");
    assert_eq!(first["since"], json!(SINCE), "the hold's own since");

    let later = "2026-12-07T19:30:00Z";
    held_by(dir.path(), "ab12", (holds.pid(), 7001), later, &["pi"]);
    counts(dir.path(), &scope("ab12"), "memory.current", Some("42\n"));
    skiff.read_sessions();
    let said = uses(&skiff, "s-1");
    assert_eq!(said["since"], json!(later), "the newer hold's since");
    assert_eq!(said["memory_bytes"], json!(42), "and its own count");
}

// A client reads a list from its text, and writes a session it read
// as it was said. One a later build says in another shape costs a
// reader that word and not the record.
#[test]
fn a_record_keeps_what_its_list_said_it_uses_and_reads_another_shape_as_none() {
    let record = |uses: &str| {
        format!(
            r#"{{"id":"019a0000-0000-7000-8000-000000000000","address":"REEF01",
                "machine":"kestrel","groups":[],"state":"busy","held":"ab12","uses":{uses},
                "at":"2026-11-15T15:50:00Z"}}"#
        )
    };
    let said = |uses: &str| {
        let read: Session = serde_json::from_str(&record(uses))
            .unwrap_or_else(|why| panic!("a record saying {uses} reads: {why}"));
        let said = serde_json::to_value(&read).expect("a record is said");
        said.get("uses").cloned()
    };
    let whole = all_counted(&json!("2026-12-16T21:00:00Z"), SINCE);
    assert_eq!(said(&whole.to_string()), Some(whole.clone()), "as said");
    let mut partly = whole;
    partly["memory_peak_bytes"] = Value::Null;
    partly["processes"] = Value::Null;
    assert_eq!(
        said(&partly.to_string()),
        Some(partly.clone()),
        "a count it says null is null still"
    );
    for unreadable in [
        r#"{"at":"2026-12-16T21:00:00Z"}"#,
        r#"{"at":7,"since":"2026-12-07T19:00:00Z"}"#,
        r#"{"at":"2026-12-16T21:00:00Z","since":"2026-12-07T19:00:00Z","cpu_usec":-1}"#,
        r#"{"at":"2026-12-16T21:00:00Z","since":"2026-12-07T19:00:00Z","cpu_usec":1.5}"#,
        r#""much""#,
        "[]",
        "7",
        "null",
    ] {
        assert_eq!(
            said(unreadable),
            None,
            "{unreadable} costs a reader the word and not the record"
        );
    }
}
