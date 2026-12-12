//! What a session says of the hold it is in, which proves nothing of
//! it. A join a session names of itself makes it no session of that
//! hold's own, so it is not the one a lost lane is told by; only a
//! hold no session of its own was seen in is known by the one
//! joined. And where two sessions are each found in a hold as its
//! own, an orchestrator ends it only if proved of both; one the
//! node tells as ended for good bars no end where the hold's
//! program runs as another found there and the kernel says its own
//! process runs no more, and the log names it.

use super::told_lost::{booked, ended_here, runs_here, started, told_lost};
use super::*;

/// Keeps in `dir`'s held folder a hold `id` whose holder runs, its
/// program the process `program`, started as `command`.
pub(super) fn holds(dir: &Path, id: &str, program: u32, command: &[&str]) {
    let held = dir.join("held");
    fs::create_dir_all(&held).expect("the held folder");
    let keeps = hold::Held {
        id: id.to_owned(),
        command: command.iter().map(|word| (*word).to_owned()).collect(),
        folder: "/".into(),
        holder: std::process::id(),
        pid: program,
        parked: false,
        since: "2026-12-07T19:00:00Z".to_owned(),
        joined: None,
        unjoined_since: None,
        windows: Vec::new(),
    };
    let record = serde_json::to_vec(&keeps).expect("a record");
    fs::write(held.join(format!("{id}.json")), record).expect("its record");
    fs::write(hold::socket(&held, id), "").expect("its socket stands");
}

/// Takes the hold `id` out of `dir`'s held folder, as its holder does
/// once its program is over.
fn held_no_more(dir: &Path, id: &str) {
    let held = dir.join("held");
    fs::remove_file(held.join(format!("{id}.json"))).expect("its record goes");
    fs::remove_file(hold::socket(&held, id)).expect("its socket goes");
}

// DU4LUY's council, 8 December 2026: the session a lost lane is told
// by was the last the node saw running in its hold, one that only
// says it is joined there among them. Such a one runs on in its host
// as the lane's program dies, so the lane read as running and its
// starter was told nothing. Here the hold's record says its program
// is process 7001, which wrote the lane's presence: that is the
// hold's own session. The other is a host's, and is in the hold only
// by naming, as its conversation, the session the hold's words name.
// The lane's pi hangs up before its holder lets the hold go, so a
// look between sees the other alone running there, whether the node
// lists it before the lane or after.
#[tokio::test]
async fn a_lane_lost_is_told_though_one_that_says_it_is_joined_in_its_hold_runs_on() {
    for joiner in ["0a01", "9j01"] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        booked(dir.path(), "skiff", "w1", &json!({}));
        let store = Memory::default();
        runs_here(&store, "OAR001");
        holds(dir.path(), "w1", 7001, &["pi", "--session", "0w01"]);
        let at = jiff::Timestamp::now().to_string();
        let lane = |lives: bool| {
            let says = json!({"session": "0w01", "addresses": ["LANE01"], "groups": [],
                              "busy": false, "state": "listening", "at": at,
                              "owner": {"pid": 7001}});
            store.start_here("0w01", says, lives);
        };
        lane(true);
        let joined = json!({"session": joiner, "addresses": ["JOIN01"], "groups": [],
                            "busy": false, "state": "listening", "at": at,
                            "hosted": {"conversation": "0w01"}});
        store.start_here(joiner, joined, true);
        let skiff = started(dir.path(), &store);
        let in_w1 = (skiff.lock().state.sessions().iter())
            .filter(|one| one.held.as_deref() == Some("w1"))
            .count();
        assert_eq!(in_w1, 2, "the lane and the one joined, listed as {joiner}");

        lane(false);
        skiff.read_sessions();
        skiff.tell_idle();
        let told = told_lost(&store);
        assert_eq!(told.len(), 0, "its hold stands yet: {told:?}");

        held_no_more(dir.path(), "w1");
        ended_here(dir.path(), "w1", 0, &json!({"signal": 9, "pid": 7001}));
        skiff.read_sessions();
        skiff.tell_idle();
        let told = told_lost(&store);
        assert_eq!(
            told.len(),
            1,
            "the lane's loss is told, {joiner} joined: {told:?}"
        );
        assert!(told[0].contains("LANE01 on skiff, held w1,"), "{told:?}");
    }
}

// A hold no session of its own was seen in, as the
// window a person joins to a hosted session, is known by the one
// joined. Its holder killed, that session runs on in its host, so
// nothing was lost and nobody is told its session isn't known.
#[tokio::test]
async fn a_hold_only_joined_that_ends_is_no_loss_while_the_one_joined_runs_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    booked(dir.path(), "skiff", "w2", &json!({}));
    let store = Memory::default();
    runs_here(&store, "OAR001");
    holds(dir.path(), "w2", 7002, &["pi", "--session", "9j02"]);
    let at = jiff::Timestamp::now().to_string();
    let joined = json!({"session": "9j02", "addresses": ["JOIN02"], "groups": [],
                        "busy": false, "state": "listening", "at": at,
                        "hosted": {"conversation": "9j02"}});
    store.start_here("9j02", joined, true);
    let skiff = started(dir.path(), &store);
    let in_w2: Vec<String> = (skiff.lock().state.sessions().iter())
        .filter(|one| one.held.as_deref() == Some("w2"))
        .map(|one| one.id.clone())
        .collect();
    assert_eq!(in_w2, ["9j02"], "the one joined, and no other");

    held_no_more(dir.path(), "w2");
    ended_here(dir.path(), "w2", 0, &json!({"signal": 9, "pid": 7002}));
    skiff.read_sessions();
    skiff.tell_idle();
    let told = told_lost(&store);
    assert_eq!(told.len(), 0, "its session runs on: {told:?}");
}

// Two sessions found in one hold as its own, each orchestrated by the
// asker: HARBOR's presence names the hold's wake file, and OSPHT4's
// names the hold's program as the process that wrote it. WCJQSG
// orchestrates both, and ends the hold.
#[tokio::test]
async fn an_orchestrator_proved_over_both_sessions_found_in_a_hold_ends_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let store = Memory::default();
    let (_stop, _node, _client) = orchestrated_in(&store, &socket, &orchestrations(), &[]).await;
    steward_claims(&socket).await;
    let held = held_of(&socket);
    let (holder, program) = holds_for_real(&held, "e0d4");
    let _let_go = LetGo(vec![holder, program]);
    let at = jiff::Timestamp::now().to_string();
    store.start_here(
        "s-harbour",
        json!({
            "session": "s-harbour", "addresses": ["HARBOR"],
            "groups": ["#orchestration/wcjqsg", "#repo/mycelium"],
            "busy": false, "state": "listening", "at": at,
            "quest": "QEST-20261115-HARBOR", "orchestratedBy": "WCJQSG",
            "fence": "strict", "wake": held.join("e0d4.wake"),
            "owner": {"pid": P7003, "startTicks": started_at(P7003)},
        }),
        true,
    );
    store.start_here(
        "s-weigh",
        json!({
            "session": "s-weigh", "addresses": ["OSPHT4"],
            "groups": ["#orchestration/ospht4", "#orchestration/wcjqsg"],
            "busy": false, "state": "listening", "at": at,
            "quest": "QEST-20261007-WCJQSG", "orchestratedBy": "WCJQSG",
            "fence": "strict", "owner": {"pid": program},
        }),
        true,
    );
    listed_in_e0d4(&socket, 2).await;

    let ended = ends_e0d4(&socket, P7001).await;
    assert!(
        matches!(ended, Ok(Response::Ended { .. })),
        "WCJQSG orchestrates both: {ended:?}"
    );
    assert!(!runs(holder) && !runs(program), "the hold is gone");
}

// DU4LUY's council, 8 December 2026: where two sessions each read as
// a hold's own, whether an orchestrator may end it was judged by the
// first the node listed. Each is in the hold by its own word alone:
// STRNGR's presence names the hold's program as the process that
// wrote it, as a session held there does, and HARBOR's names the
// hold's wake file. Nothing here proves either, so the asker is to
// be proved to orchestrate both, whichever the node lists first:
// WCJQSG orchestrates HARBOR and not STRNGR, and ends no such hold.
#[tokio::test]
async fn an_orchestrator_not_proved_over_both_sessions_found_in_a_hold_ends_it_not() {
    for stranger in ["t-stranger", "a-stranger"] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let socket = dir.path().join("skiff").join("work.sock");
        let store = Memory::default();
        let (_stop, _node, _client) =
            orchestrated_in(&store, &socket, &orchestrations(), &[]).await;
        steward_claims(&socket).await;
        let held = held_of(&socket);
        let (holder, program) = holds_for_real(&held, "e0d4");
        let _let_go = LetGo(vec![holder, program]);
        let at = jiff::Timestamp::now().to_string();
        store.start_here(
            "s-harbour",
            json!({
                "session": "s-harbour", "addresses": ["HARBOR"],
                "groups": ["#orchestration/wcjqsg", "#repo/mycelium"],
                "busy": false, "state": "listening", "at": at,
                "quest": "QEST-20261115-HARBOR", "orchestratedBy": "WCJQSG",
                "fence": "strict", "wake": held.join("e0d4.wake"),
                "owner": {"pid": P7003, "startTicks": started_at(P7003)},
            }),
            true,
        );
        store.start_here(
            stranger,
            json!({
                "session": stranger, "addresses": ["STRNGR"],
                "groups": ["#repo/mycelium"], "busy": false, "state": "listening",
                "at": at, "fence": "strict", "owner": {"pid": program},
            }),
            true,
        );
        listed_in_e0d4(&socket, 2).await;

        let refused = ends_e0d4(&socket, P7001).await;
        assert!(
            refused
                .as_ref()
                .is_err_and(|why| why.contains("WCJQSG isn't proved to orchestrate STRNGR")),
            "STRNGR, listed as {stranger}, is one WCJQSG doesn't orchestrate: {refused:?}"
        );
        assert!(
            runs(holder) && runs(program) && held.join("e0d4.json").exists(),
            "the hold stands, STRNGR listed as {stranger}"
        );
    }
}

/// What keeps a node and the hold `e0d4` of its tests standing.
struct Stood {
    _node: (
        tokio::sync::oneshot::Sender<()>,
        tokio::task::JoinHandle<io::Result<()>>,
        Speaking,
    ),
    _let_go: LetGo,
    _dir: tempfile::TempDir,
    socket: PathBuf,
    held: PathBuf,
    holder: u32,
    program: u32,
}

impl Stood {
    /// Whether the hold stands as it was held.
    fn stands(&self) -> bool {
        runs(self.holder) && runs(self.program) && self.held.join("e0d4.json").exists()
    }
}

/// How the node at `socket` answers that `session` stands, as it is
/// asked by its id from a thread that waits on it.
fn stands_as(socket: &Path, session: &str) -> Value {
    let mut client = Client::connect(socket).expect("the client connects");
    let asked = Request::Stands(vec![session.to_owned()]);
    let Ok(Ok(Response::Stands(all))) = client.ask(&asked) else {
        panic!("the node answers how a session stands");
    };
    serde_json::to_value(&all[session]).expect("an answer")["is"].clone()
}

/// As [`stands_as`], asked apart from the thread the node runs on.
async fn stands(socket: &Path, session: &str) -> Value {
    let (socket, session) = (socket.to_path_buf(), session.to_owned());
    let asked = tokio::task::spawn_blocking(move || stands_as(&socket, &session));
    asked.await.expect("the client asks")
}

/// What the presence of a session found in the hold names as its
/// own process, where that is no pi of its own that runs no more.
#[derive(Clone, Copy)]
enum Names {
    /// The hold's running program.
    Program,
    /// Process 0, as a parked hold's record names its program.
    Zero,
    /// A pi of its own that runs below the hold's running program.
    Below,
    /// A pi of its own that runs with no forebear left but the first
    /// process, as one whose starter has ended.
    Orphaned,
    /// None: its presence names no owner.
    Nothing,
}

/// As [`found_with`], where the hold's running program is the own
/// process of the one `program_of` names, HARBOR or STRNGR, by what
/// its presence says, and of neither where it names neither.
async fn found_in_e0d4(beside: &[&str], program_of: &str, told: (&str, bool)) -> Stood {
    found_with(beside, &[(program_of, Names::Program)], told).await
}

/// The record of `stood`'s hold says its holder parked it, as one
/// that quit unasked too often is parked: it names no running
/// program.
fn parked_by_its_holder(stood: &Stood) {
    let kept = stood.held.join("e0d4.json");
    let mut record: Value =
        serde_json::from_slice(&fs::read(&kept).expect("the record")).expect("a record");
    record["pid"] = json!(0);
    record["parked"] = json!(true);
    fs::write(&kept, record.to_string()).expect("the record says parked");
}

/// Waits until the node at `socket` tells each of `sessions` as
/// ended, asked from a thread that waits on it.
async fn told_as_ended(socket: &Path, sessions: Vec<&'static str>) {
    let asking = socket.to_path_buf();
    let settled = tokio::task::spawn_blocking(move || {
        // Nothing tells a client when the node has looked, so it asks
        // again every few milliseconds until it has, and no longer
        // than a test waits.
        let ended = |session: &str| stands_as(&asking, session) == "ended";
        let since = std::time::Instant::now();
        while !sessions.iter().all(|session| ended(session)) {
            assert!(
                since.elapsed() < PATIENCE,
                "the node tells them as ended in time"
            );
            std::thread::sleep(Duration::from_millis(10));
        }
    });
    settled.await.expect("the client asks");
}

/// A node whose record says WCJQSG orchestrates HARBOR's quest and
/// not STRNGR, and a real hold `e0d4` each session here is found in
/// as its own, by the wake file its presence names or, for one
/// `owns` gives [`Names::Program`], by the hold's running program
/// being its own process. Each that ended there names a pi of its
/// own that runs no more, and HARBOR its own that runs, but where
/// `owns` says what it names. STRNGR ended there an hour ago,
/// before the node started, saying `says`. Where `told`, the node's
/// record of every end began before that, so the node tells it as
/// ended, and this answers once it does; where not, it began as the
/// node started, so nothing is known of STRNGR. Of `beside`, HARBOR
/// is found there living, and DINGHY, another session of HARBOR's
/// quest, ended there as STRNGR did.
async fn found_with(beside: &[&str], owns: &[(&str, Names)], (says, told): (&str, bool)) -> Stood {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    {
        use std::os::unix::fs::DirBuilderExt;
        let own = fs::DirBuilder::new()
            .mode(0o700)
            .create(dir.path().join("skiff"));
        own.expect("the node's folder, open to nobody else");
    }
    let now = jiff::Timestamp::now();
    if told {
        let began = now - jiff::SignedDuration::from_hours(48);
        let line = json!({"began": began.to_string()});
        fs::write(
            socket.with_file_name("ends-work.jsonl"),
            format!("{line}\n"),
        )
        .expect("its beginning");
    }
    let store = Memory::default();
    let held = held_of(&socket);
    let (holder, program) = holds_for_real(&held, "e0d4");
    let let_go = LetGo(vec![holder, program]);
    // What each one's presence says its own process is.
    let owned = |address: &str, other: i32| {
        let names = owns.iter().find(|(one, _)| *one == address);
        match names.map(|(_, names)| *names) {
            Some(Names::Program) => json!({"pid": program}),
            Some(Names::Zero) => json!({"pid": 0}),
            Some(shape @ (Names::Below | Names::Orphaned)) => {
                let parent = if matches!(shape, Names::Below) {
                    program
                } else {
                    1
                };
                let pi = procs_of(&socket).join(other.to_string());
                fs::create_dir_all(&pi).expect("its folder is made");
                fs::write(pi.join("status"), format!("Name:\tpi\nPPid:\t{parent}\n"))
                    .expect("its status is written");
                json!({"pid": other, "startTicks": started_at(other)})
            }
            Some(Names::Nothing) => Value::Null,
            None => json!({"pid": other, "startTicks": started_at(other)}),
        }
    };
    let ended = (now - jiff::SignedDuration::from_hours(1)).to_string();
    let mut gone = vec![("t-stranger", "STRNGR")];
    if beside.contains(&"DINGHY") {
        gone.push(("s-dinghy", "DINGHY"));
    }
    for (session, address) in &gone {
        let mut presence = json!({
            "session": session, "addresses": [address],
            "groups": ["#repo/mycelium"], "busy": false, "state": says,
            "at": ended, "fence": "strict", "wake": held.join("e0d4.wake"),
            "owner": owned(address, P7004),
        });
        if presence["owner"].is_null() {
            let said = presence.as_object_mut().expect("a presence");
            said.remove("owner");
        }
        store.start_here(session, presence, false);
    }
    let mut quests = orchestrations();
    quests["quests"][2]["sessions"] = json!(["s-harbour", "s-dinghy"]);
    let node = orchestrated_in(&store, &socket, &quests, &[]).await;
    steward_claims(&socket).await;
    if beside.contains(&"HARBOR") {
        store.start_here(
            "s-harbour",
            json!({
                "session": "s-harbour", "addresses": ["HARBOR"],
                "groups": ["#orchestration/wcjqsg", "#repo/mycelium"],
                "busy": false, "state": "listening", "at": now.to_string(),
                "quest": "QEST-20261115-HARBOR", "orchestratedBy": "WCJQSG",
                "fence": "strict", "wake": held.join("e0d4.wake"),
                "owner": owned("HARBOR", P7003),
            }),
            true,
        );
    }
    listed_in_e0d4(
        &socket,
        gone.len() + usize::from(beside.contains(&"HARBOR")),
    )
    .await;
    if told {
        told_as_ended(&socket, gone.iter().map(|(session, _)| *session).collect()).await;
    }
    Stood {
        _node: node,
        _let_go: let_go,
        _dir: dir,
        socket,
        held,
        holder,
        program,
    }
}

/// Whether `refused` is WCJQSG refused the end of `e0d4` for
/// STRNGR, one of the two sessions found there.
fn refused_for_strngr(refused: &Result<Response, String>) -> bool {
    let for_it = "WCJQSG isn't proved to orchestrate STRNGR of the 2 sessions found in e0d4";
    refused.as_ref().is_err_and(|why| why.starts_with(for_it))
}

// One whose presence says parked bars an orchestrator not proved of
// it, though the node would answer ended of it and the hold's
// program runs as HARBOR: its word that it is to be woken is taken
// as it is.
#[tokio::test]
async fn one_that_says_parked_in_a_hold_bars_an_orchestrator_not_proved_of_it() {
    let stood = found_in_e0d4(&["HARBOR"], "HARBOR", ("parked", true)).await;
    let refused = ends_e0d4(&stood.socket, P7001).await;
    assert!(
        refused_for_strngr(&refused),
        "STRNGR says parked there, and WCJQSG doesn't orchestrate it: {refused:?}"
    );
    assert!(stood.stands(), "the hold stands");
}

// One whose presence reads as ended, and that the node doesn't tell
// as ended, bars it too. Here the node's record of ends began after
// STRNGR last said anything, so it knows nothing of it.
#[tokio::test]
async fn one_the_node_tells_as_ended_of_no_one_bars_an_orchestrator_not_proved_of_it() {
    let stood = found_in_e0d4(&["HARBOR"], "HARBOR", ("listening", false)).await;
    assert_eq!(
        stands(&stood.socket, "t-stranger").await,
        "unknown",
        "nothing is known of STRNGR"
    );
    let refused = ends_e0d4(&stood.socket, P7001).await;
    assert!(
        refused_for_strngr(&refused),
        "STRNGR isn't told as ended, and WCJQSG doesn't orchestrate it: {refused:?}"
    );
    assert!(stood.stands(), "the hold stands");
}

// One the node tells as ended bars it where the hold's program runs
// as that very session: a pi that hung up from the node reads as
// ended, and is told so ten minutes on, while its process runs.
#[tokio::test]
async fn one_told_as_ended_that_the_hold_runs_as_bars_an_orchestrator_not_proved_of_it() {
    let stood = found_in_e0d4(&["HARBOR"], "STRNGR", ("listening", true)).await;
    let refused = ends_e0d4(&stood.socket, P7001).await;
    assert!(
        refused_for_strngr(&refused),
        "the hold's program is STRNGR's, and WCJQSG doesn't orchestrate it: {refused:?}"
    );
    assert!(stood.stands(), "the hold stands");
}

// One the node tells as ended bars it in a hold whose record names
// no running program: its holder parked it, as one that quit
// unasked too often is parked, without its presence saying so, and
// a key still wakes it.
#[tokio::test]
async fn one_told_as_ended_in_a_hold_its_holder_parked_bars_an_orchestrator_not_proved_of_it() {
    let stood = found_in_e0d4(&["HARBOR"], "HARBOR", ("listening", true)).await;
    parked_by_its_holder(&stood);
    let refused = ends_e0d4(&stood.socket, P7001).await;
    assert!(
        refused_for_strngr(&refused),
        "the hold is parked, and WCJQSG doesn't orchestrate STRNGR: {refused:?}"
    );
    assert!(stood.stands(), "the hold stands");
}

// Nor does a parked hold open to one found there whose presence
// names process 0, as the record of a parked hold names its
// program: that is no process, and no session's own. HARBOR says
// so here, and STRNGR, told as ended, still bars.
#[tokio::test]
async fn one_that_names_process_0_in_a_hold_its_holder_parked_opens_it_to_nobody() {
    let harbour_names_0 = [("HARBOR", Names::Zero)];
    let stood = found_with(&["HARBOR"], &harbour_names_0, ("listening", true)).await;
    parked_by_its_holder(&stood);
    let refused = ends_e0d4(&stood.socket, P7001).await;
    assert!(
        refused_for_strngr(&refused),
        "the hold runs no program, so as nobody: {refused:?}"
    );
    assert!(stood.stands(), "the hold stands");
}

// And where the hold's program runs as none of those found in it,
// each is still to be proved, though the node tells both as ended
// and WCJQSG orchestrated DINGHY: whose that program is, nothing
// says.
#[tokio::test]
async fn two_told_as_ended_bar_an_orchestrator_of_one_where_the_hold_runs_as_neither() {
    let stood = found_in_e0d4(&["DINGHY"], "", ("listening", true)).await;
    let refused = ends_e0d4(&stood.socket, P7001).await;
    assert!(
        refused_for_strngr(&refused),
        "the hold's program is neither's, and WCJQSG didn't orchestrate STRNGR: {refused:?}"
    );
    assert!(stood.stands(), "the hold stands");
}

// And one the node tells as ended, found in a hold alone, is still
// the session an orchestrator is to be proved of.
#[tokio::test]
async fn an_orchestrator_not_proved_of_the_one_session_that_ended_in_a_hold_ends_it_not() {
    let stood = found_in_e0d4(&[], "", ("listening", true)).await;
    let refused = ends_e0d4(&stood.socket, P7001).await;
    assert!(
        refused.as_ref().is_err_and(
            |why| why.contains("WCJQSG isn't proved to orchestrate the session held as e0d4")
        ),
        "STRNGR ended there, and WCJQSG didn't orchestrate it: {refused:?}"
    );
    assert!(stood.stands(), "the hold stands");
}

// KP0L6A (8 December 2026), on the person's rule that no refusal
// stands unless it protects somebody: a session this node tells as
// ended for good, its presence only still kept, barred an
// orchestrator from ending the hold its own lane runs in. WCJQSG
// was refused the end of HARBOR's hold, whose program is HARBOR's
// own process, for STRNGR, which the node itself answered had
// ended.
#[tokio::test]
async fn one_told_as_ended_bars_no_orchestrator_of_the_one_its_hold_runs_as() {
    let stood = found_in_e0d4(&["HARBOR"], "HARBOR", ("listening", true)).await;
    let answered = ends_e0d4(&stood.socket, P7001).await;
    assert!(
        matches!(answered, Ok(Response::Ended { .. })),
        "STRNGR is told as ended, and WCJQSG orchestrates HARBOR, which runs there: {answered:?}"
    );
    assert!(
        !runs(stood.holder) && !runs(stood.program),
        "the hold is gone"
    );
}

// The session the hold's program runs as stays to be proved once
// another is left out: OSPHT4, which WCJQSG orchestrates beside
// HARBOR and which orchestrates nobody, ends no hold of HARBOR's
// for DINGHY and STRNGR being told as ended there. DINGHY is listed
// before HARBOR, so a refusal that names HARBOR shows DINGHY was
// left out, and that HARBOR was not.
#[tokio::test]
async fn the_one_a_hold_runs_as_is_still_to_be_proved_once_another_is_left_out() {
    let stood = found_in_e0d4(&["HARBOR", "DINGHY"], "HARBOR", ("listening", true)).await;
    let refused = ends_e0d4(&stood.socket, P7002).await;
    let for_harbour = "OSPHT4 isn't proved to orchestrate HARBOR of the 3 sessions found in e0d4";
    assert!(
        refused
            .as_ref()
            .is_err_and(|why| why.starts_with(for_harbour)),
        "the hold's program is HARBOR's, which OSPHT4 doesn't orchestrate: {refused:?}"
    );
    assert!(stood.stands(), "the hold stands");
}

// And a refusal for one of several found in a hold says what an end
// takes, so its asker can tell which of them it is to be proved of.
#[tokio::test]
async fn a_refusal_for_one_of_several_found_in_a_hold_says_what_an_end_takes() {
    let stood = found_in_e0d4(&["HARBOR"], "HARBOR", ("listening", false)).await;
    let refused = ends_e0d4(&stood.socket, P7001).await;
    let takes = "; an end takes proof of each session found in the hold; one is left out only \
                 where it doesn't say parked, this node tells it as ended, the process it \
                 names runs no more, and the hold's program runs as another of them";
    assert!(
        refused_for_strngr(&refused) && refused.as_ref().is_err_and(|why| why.ends_with(takes)),
        "the refusal ends in the rule: {refused:?}"
    );
    assert!(stood.stands(), "the hold stands");
}

// KP0L6A (6c4376b8, 8 December 2026): one the node tells as ended
// is left out only where the kernel says its own process runs no
// more. A second pi below the lane's pi, hung up from the node, is
// told as ended ten minutes on while it runs there, and an end of
// the hold ends it. STRNGR's pi runs here, below the hold's
// program, which is HARBOR's, and then with no forebear left, as
// one whose starter ended (VTE40Q, c72c02da).
#[tokio::test]
async fn one_told_as_ended_whose_process_still_runs_bars_an_orchestrator_not_proved_of_it() {
    for runs_as in [Names::Below, Names::Orphaned] {
        let owns = [("HARBOR", Names::Program), ("STRNGR", runs_as)];
        let stood = found_with(&["HARBOR"], &owns, ("listening", true)).await;
        let refused = ends_e0d4(&stood.socket, P7001).await;
        assert!(
            refused_for_strngr(&refused),
            "STRNGR's pi runs: {refused:?}"
        );
        assert!(stood.stands(), "the hold stands");
    }
}

// Nor is one left out whose presence names no process of its own,
// either no owner at all or process 0, which is none: nothing then
// says whether it runs.
#[tokio::test]
async fn one_told_as_ended_that_names_no_process_bars_an_orchestrator_not_proved_of_it() {
    for names in [Names::Nothing, Names::Zero] {
        let owns = [("HARBOR", Names::Program), ("STRNGR", names)];
        let stood = found_with(&["HARBOR"], &owns, ("listening", true)).await;
        let refused = ends_e0d4(&stood.socket, P7001).await;
        assert!(
            refused_for_strngr(&refused),
            "STRNGR names no process the kernel could say runs no more: {refused:?}"
        );
        assert!(stood.stands(), "the hold stands");
    }
}

// HBZALA (9fc0d14a, 8 December 2026): the node's log names each
// session an end left out, and by which answer, so a wrong end can
// be traced to what the node knew.
#[tokio::test]
async fn an_end_says_in_the_log_each_session_it_left_out_and_by_which_answer() {
    let stood = found_in_e0d4(&["HARBOR", "DINGHY"], "HARBOR", ("listening", true)).await;
    let answered = ends_e0d4(&stood.socket, P7001).await;
    assert!(
        matches!(answered, Ok(Response::Ended { .. })),
        "WCJQSG orchestrates HARBOR, which runs there: {answered:?}"
    );
    let closes = format!(", and its process {P7004} runs no more");
    let said = crate::lines::said();
    for left in ["\"s-dinghy\" of \"DINGHY\"", "\"t-stranger\" of \"STRNGR\""] {
        let opens = format!(
            "WCJQSG asked to end \"e0d4\" with {left} left out of its proof: it ended here for \
             good, as this node has seen since "
        );
        assert!(
            (said.iter()).any(|line| line.starts_with(&opens) && line.ends_with(&closes)),
            "the log names {left} as left out, and how the node told it: {said:?}"
        );
    }
}
