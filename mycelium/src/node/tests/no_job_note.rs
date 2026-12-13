//! A node reads no note a harness keeps of a session's jobs. A
//! session waits on work of its own by a lease it holds or by what
//! its presence says it `waits` on, and a note lying for it, whoever
//! wrote it and whether or not the node could read it, counts it as
//! waiting on nothing, keeps its lane from no telling and holds
//! nothing of it from an end.

use super::*;

/// A note the node couldn't read, which counted its session as
/// waiting on a job for as long as it lay there.
const TORN: &str = "{\"own";

/// Skiff's node, its steer inboxes under `dir`.
fn skiff(dir: &Path) -> Shared<Memory> {
    let processes = Processes::Folder("/nowhere/proc".into());
    let mut skiff = holding_skiff(dir, Memory::default(), None, processes);
    skiff.steers = dir.join("steer");
    skiff
}

/// Lays `text` as the note of `session`'s jobs under `harness`, the
/// folder a harness keeps its `job-workflow` in.
fn notes(harness: &Path, session: &str, text: &str) {
    let running = harness.join("job-workflow/running");
    fs::create_dir_all(&running).expect("the notes' folder");
    fs::write(running.join(format!("{session}.json")), text).expect("a note");
}

/// A note of one job out, its owner this very process, which runs.
fn a_job() -> String {
    json!({"owner": std::process::id(), "jobs": [{"id": "j1"}]}).to_string()
}

/// The sessions `skiff` counts as waiting on work of their own.
fn waiting(skiff: &Shared<Memory>) -> HashSet<String> {
    let waiting = skiff.waiting_here(jiff::Timestamp::now());
    waiting.expect("the notes' folder lists")
}

/// Skiff's node over `store`, its steer inboxes under `dir`, having
/// judged its sessions and told of the idle among them once.
fn told_once(dir: &Path, store: &Memory) -> Shared<Memory> {
    let processes = Processes::Folder("/nowhere/proc".into()).unattended();
    let mut skiff = holding_skiff(dir, store.clone(), None, processes);
    skiff.steers = dir.join("steer");
    skiff.read_sessions();
    skiff.tell_idle();
    skiff
}

/// How many findings of idle lanes a node tells in its first minute
/// of a lane idle 45 minutes, `lay` done in its folder first.
fn told_with(lay: impl FnOnce(&Path)) -> usize {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = told_idle::a_lane_to_tell_of(dir.path());
    lay(dir.path());
    let _node = told_once(dir.path(), &store);
    told_idle::told_idle(&store)
}

/// An end asked of a hold whose starter ended.
fn orphaned() -> hold::end::Orphaned {
    hold::end::Orphaned {
        starter: "KESTRL".to_owned(),
        ender: "OSPHT4".to_owned(),
        hypha: "QEST-20261120-KESTRL".to_owned(),
        tree: hold::end::Tree::Pushed,
    }
}

/// HARBOR's session in `e0d4`, ended and parked, its presence
/// saying it `waits` on each of `waits`.
fn parked(waits: &Value) -> Session {
    let mut parked = in_e0d4("s-harbour", "HARBOR", "ended");
    parked.presence = Arc::new(json!({"session": "s-harbour", "state": "parked",
                                      "addresses": ["HARBOR"], "waits": waits}));
    parked
}

#[tokio::test]
async fn no_note_a_harness_keeps_counts_its_session_as_waiting() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let [written, torn, told] = ["written", "torn", "told"].map(|name| dir.path().join(name));
    notes(&written, "s-harbour", &a_job());
    notes(&torn, "s-harbour", TORN);
    notes(&told.join("harness"), "s-harbour", &a_job());
    let mut under = skiff(&told);
    Arc::make_mut(&mut under.runs).trees.told = Some(told.join("harness"));

    for (case, node) in [
        ("one a running pi wrote", skiff(&written)),
        ("one the node can't read", skiff(&torn)),
        ("one under a folder told", under),
    ] {
        assert_eq!(waiting(&node), HashSet::new(), "{case}");
    }
}

// The minute's telling passed by each lane a note the node couldn't
// read lay for, and stopped whole where the notes' folder was there
// and couldn't be listed.
#[tokio::test]
async fn an_idle_lane_is_told_of_whatever_lies_where_its_jobs_note_would() {
    let torn = told_with(|dir| notes(dir, "0e51", TORN));
    assert_eq!(torn, 1, "a note nothing reads keeps no lane untold");

    let unlisted = told_with(|dir| {
        let running = dir.join("job-workflow/running");
        fs::create_dir_all(running.parent().expect("its folder")).expect("the folder above");
        fs::write(&running, "no folder").expect("a file in the folder's place");
    });
    assert_eq!(unlisted, 1, "nor does a file where the notes would lie");
}

// A parked presence stands for as long as its holder keeps it, so a
// note nothing read held its lane from an orphan's end for as long
// as the note lay there.
#[tokio::test]
async fn a_note_nothing_reads_holds_no_parked_presence_from_an_orphans_end() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    notes(dir.path(), "s-harbour", TORN);
    let skiff = skiff(dir.path());
    let inboxes = dir.path().join("steer");
    fs::create_dir_all(&inboxes).expect("the steer inboxes");

    let working = waiting(&skiff);
    let lane = (inboxes.as_path(), Some(&working));
    let barred = orphan_barred(("e0d4", "skiff"), &orphaned(), &[parked(&json!([]))], lane);

    assert_eq!(barred, Ok(()), "parked and waiting on nothing, it is ended");
}

#[tokio::test]
async fn an_orphans_end_asked_here_is_held_by_no_job_note() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let store = Memory::default();
    let (_node, _held, holder, program) = kestrels_start_held(&store, &socket, &[], true).await;
    notes(socket.parent().expect("its folder"), "s-harbour", TORN);

    let ended = ends_e0d4_saying(&socket, P7002, Some(hold::end::Tree::Drop)).await;

    assert!(ended.is_ok(), "a note nothing reads bars no end: {ended:?}");
    assert!(
        !runs(holder) && !runs(program),
        "its holder and program are gone"
    );
}

/// A lease for a command `session` runs in the background, as the
/// store holds it.
fn leased(session: &str) -> Value {
    let job = json!([{"kind": "heavy", "subject": "background sleep 9"}]);
    json!({"session": session, "leases": job})
}

#[tokio::test]
async fn a_session_holding_a_background_commands_lease_waits_on_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff(dir.path());
    skiff.store.hold_here("s-wren", leased("s-wren"));

    assert_eq!(
        waiting(&skiff),
        HashSet::from(["s-wren".to_owned()]),
        "a lease for a command in the background is work of its own"
    );
}

// The minute's telling asks the leases and the presence's `waits`
// of each lane: one with work of its own out is passed by, and told
// of once that work is done. The store keeps a lease by its
// session's id alone, so the lane the book started stands for one
// here.
#[tokio::test]
async fn a_lane_with_a_job_out_is_told_of_only_once_the_job_is_done() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = told_idle::a_lane_to_tell_of(dir.path());
    store.hold_here("0e51", leased("0e51"));
    let skiff = told_once(dir.path(), &store);
    let told = told_idle::told_idle(&store);
    assert_eq!(told, 0, "a lane holding a background command's lease");

    // The command ends, and its presence says a round is out.
    store.hold_here("0e51", json!({"session": "0e51", "leases": []}));
    let now = jiff::Timestamp::now();
    let ended = now - jiff::SignedDuration::from_mins(45);
    let mut lane = json!({"session": "0e51", "addresses": ["LANE01"], "groups": [],
                          "state": "idle", "at": now.to_string(),
                          "waits": [{"job": "j3", "label": "a round"}],
                          "usage": {"turns": {"last": {"at": ended.to_string()}}}});
    lane[mesh::HELD_AS] = json!("5e551011");
    store.start_elsewhere("0e51", "tern", lane.clone());
    skiff.read_sessions();
    skiff.tell_idle();
    let told = told_idle::told_idle(&store);
    assert_eq!(told, 0, "nor is one whose presence lists what it waits on");

    lane["waits"] = json!([]);
    store.start_elsewhere("0e51", "tern", lane);
    skiff.read_sessions();
    skiff.tell_idle();
    let told = told_idle::told_idle(&store);
    assert_eq!(told, 1, "with nothing out, its cell is told");
}

// A parked presence stands, so work of its own it still has out
// keeps its lane from an orphan's end as any standing session's does.
#[test]
fn a_parked_presence_with_a_job_out_is_kept_from_an_orphans_end() {
    let inboxes = tempfile::tempdir().expect("a temporary folder");
    let (none, holding) = (HashSet::new(), HashSet::from(["s-harbour".to_owned()]));
    let round = json!([{"job": "j3", "label": "sleep 9"}]);
    let job = "busy: HARBOR waits on a job of its own in e0d4";

    for (case, waits, working) in [
        ("it holds a job's lease", json!([]), &holding),
        ("its presence waits", round, &none),
    ] {
        let lane = (inboxes.path(), Some(working));
        let ended = orphan_barred(("e0d4", "skiff"), &orphaned(), &[parked(&waits)], lane);
        assert!(
            ended.as_ref().is_err_and(|why| why.starts_with(job)),
            "{case}: {ended:?}"
        );
    }
}
