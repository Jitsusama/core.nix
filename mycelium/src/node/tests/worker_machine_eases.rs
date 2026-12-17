//! A worker machine's node easing its machine. It serves no quests'
//! record, as a worker machine's node is started serving none, reads
//! for itself the machine that made it and runs its sessions as
//! another account: so its look tells who orchestrates by its own
//! record of claims and its lanes' words alone, and says so on each
//! line, and its carry takes a session's quest as the session itself
//! says it, where the session's hold is the node's own word, as a
//! carry a program asks of that session does. Until 10 December 2026
//! such a node's look chose nobody, and its carry refused before any
//! session was told.

use super::super::worker::Holdings;
use super::super::worker::tests::reads::client_with;
use super::super::worker::tests::{Client, presence};
use super::carries_itself::{listed, skiff_worker_machine, told_its_session};
use super::run_whole::QUEST;
use super::weighed::skiff_given_a_session;
use super::*;

/// What a worker machine's look says it told who orchestrates by.
const BY_CLAIMS: &str =
    "this node's own claims and its lanes' words alone, as it serves no list of hyphae";

/// Why a look lands a session it judges in no fence nowhere.
const NO_FENCE: &str = "8WRKR2: \"the session doesn't say which fence it runs in, so where it \
                        lands can't be judged\"";

/// Skiff as a worker machine ([`skiff_worker_machine`]), over its
/// processor, its one session present and saying of itself what a
/// look may choose a session by: its window out of the person's
/// focus for half an hour, nothing the person wrote in it, and each
/// background run it keeps marked. The session's connection is kept
/// open, as its pi keeps it. Skiff shares the session's quest itself
/// ([`shares_its_quest`]).
pub(super) async fn skiff_over_with_a_session_to_choose(
    dir: &Path,
    store: &Memory,
) -> (Shared<Memory>, Holdings, Client) {
    let machine = skiff_worker_machine(dir, store);
    shares_its_quest(dir);
    let holdings = Holdings::default();
    let left = jiff::Timestamp::now() - jiff::SignedDuration::from_mins(30);
    let (sessions, kept) = (machine.clone(), holdings.clone());
    let session = tokio::task::spawn_blocking(move || {
        let mut session = client_with(&sessions, &kept);
        let mut says = presence("01b2", "7WRKR1");
        says["fence"] = json!("none");
        says["screen"] = json!({"focused": false, "since": left.to_string()});
        says["driven"] = json!(false);
        says["leases"] = json!({"background": true});
        let said = session.ask(&json!({"Presence": {"presence": says}}));
        assert_eq!(
            said,
            json!({"Ok": "Present"}),
            "its node keeps its presence"
        );
        session
    })
    .await
    .expect("it presents");
    machine.read_sessions();
    over_its_processor(&dir.join("work.sock"));
    (machine, holdings, session)
}

/// Has skiff, all it keeps in `dir`, share [`QUEST`] itself, as the
/// worker machine its maker gave a session's quest does: it keeps a
/// ledger of it that is no quest above another's and waits on no
/// copy.
pub(super) fn shares_its_quest(dir: &Path) {
    let state = dir.join("places").join("state");
    let ledgers = crate::share::ledger::Ledgers::in_state(&state);
    let held = ledgers.hold(QUEST).expect("its ledger is held");
    held.keep().expect("its ledger is kept");
}

/// Skiff with its session present ([`skiff_given_a_session`]),
/// sharing the session's quest itself ([`shares_its_quest`]).
async fn skiff_sharing(dir: &Path, store: &Memory) -> carries_itself::PlayedSession {
    let machine = skiff_given_a_session(dir, store).await;
    shares_its_quest(dir);
    machine
}

/// Has a machine a look's helper says has room declare what a
/// machine beside skiff does, as [`skiff_worker_machine`] keeps tern:
/// what skiff itself declares in `dir`, that it takes carries and
/// that a carried session starts there.
pub(super) fn as_a_machine_beside(dir: &Path) -> impl Fn(&mut facts::Machine) {
    let said = crate::declared::read(&dir.join("declared.json")).expect("it declares");
    let mut said = serde_json::to_value(said).expect("written");
    said["starts_carried"] = json!(true);
    said["takes_carries"] = json!(true);
    let declared: crate::declared::Declared = serde_json::from_value(said).expect("read again");
    move |one| one.declared = Some(declared.clone())
}

#[tokio::test]
async fn a_machines_look_chooses_its_session_telling_who_orchestrates_by_its_claims() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (machine, _holdings, _session) =
        skiff_over_with_a_session_to_choose(dir.path(), &store).await;
    let line = last_look_beside(&machine, &[], as_a_machine_beside(dir.path())).await;
    assert_eq!(
        (&line["choice"], &line["session"], &line["to"]),
        (&json!("carry"), &json!("01b2"), &json!("tern")),
        "a worker machine's look chooses its session for the machine beside with room: {line}"
    );
    assert_eq!(
        (&line["orchestrators_by"], &line["orchestrators_unknown"]),
        (&json!(BY_CLAIMS), &Value::Null),
        "and says what it told who orchestrates by, in no doubt of it: {line}"
    );
}

// The cost of that rule is said on the page: a session only the
// quests' record at home names as orchestrating is carried as any
// session. One that claimed a quest to this node is kept here by
// its claim.
#[tokio::test]
async fn a_machines_look_keeps_a_session_that_claimed_to_orchestrate_a_quest() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (mut machine, _holdings, _session) =
        skiff_over_with_a_session_to_choose(dir.path(), &store).await;
    machine.orchestrations = dir.path().join("orchestrations.json");
    let record = chain::Orchestrations {
        sessions: [(
            "01b2".to_owned(),
            chain::Claim {
                address: "7WRKR1".to_owned(),
                heads: "QEST-20261007-QUAY".to_owned(),
                quests: ["QEST-20261120-DOCK".to_owned()].into(),
                at: jiff::Timestamp::now(),
            },
        )]
        .into(),
    };
    record
        .keep(&machine.orchestrations)
        .expect("its claim is kept");
    let line = last_look_beside(&machine, &[], as_a_machine_beside(dir.path())).await;
    assert_eq!(
        (&line["choice"], &line["why"]),
        (
            &json!("nothing"),
            &json!("7WRKR1 orchestrates other sessions")
        ),
        "a session that claimed a quest here stays, the look saying why: {line}"
    );
    assert_eq!(
        line["orchestrators_by"],
        json!(BY_CLAIMS),
        "told by its claims, as the line says: {line}"
    );
}

// A presence may say who leads its session. A look reads no such
// word: the session one on a machine beside says leads it is chosen
// as any session is.
#[tokio::test]
async fn a_machines_look_chooses_a_session_another_says_leads_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (machine, _holdings, _session) =
        skiff_over_with_a_session_to_choose(dir.path(), &store).await;
    let mut beside = presence("0a11", "9WRKR3");
    beside["orchestratedBy"] = json!("7WRKR1");
    beside["quest"] = json!("QEST-20261106-0THER1");
    machine.store.start_elsewhere("0a11", "tern", beside);
    machine.read_sessions();
    let line = last_look_beside(&machine, &[], as_a_machine_beside(dir.path())).await;
    assert_eq!(
        (&line["choice"], &line["session"], &line["to"]),
        (&json!("carry"), &json!("01b2"), &json!("tern")),
        "a session one beside says leads it is chosen as any is: {line}"
    );
}

/// Has the kernel of the node at `socket` say it is short of memory,
/// its processor idle.
pub(super) fn short_of_its_memory(socket: &Path) {
    let procs = procs_of(socket);
    for (name, avg10) in [("cpu", "0.00"), ("memory", "40.00"), ("io", "1.00")] {
        fs::write(
            procs.join("pressure").join(name),
            format!("some avg10={avg10} avg60=0 avg300=0 total=0\n"),
        )
        .expect("written");
    }
    fs::write(
        procs.join("meminfo"),
        "MemTotal: 65536000 kB\nMemAvailable: 1000 kB\n",
    )
    .expect("written");
}

// A session only the quests' record at home names as orchestrating
// is told from no other on a worker machine, and a worker machine's
// node wakes a parked session for fewer lines than home wakes one.
// So a worker machine short of memory, with no machine beside that
// has room, puts no session to sleep: its look chooses none, and its
// line says why.
#[tokio::test]
async fn a_machines_look_short_of_memory_puts_no_session_to_sleep() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (machine, _holdings, _session) =
        skiff_over_with_a_session_to_choose(dir.path(), &store).await;
    short_of_its_memory(&dir.path().join("work.sock"));
    let mut easing = Easing::after(&[], Vec::new(), 1);
    let began = jiff::Timestamp::now() - jiff::SignedDuration::from_mins(12);
    let onto = std::collections::BTreeSet::new();
    let mut lines = Vec::new();
    for minute in 0..13 {
        let at = began + jiff::SignedDuration::from_mins(minute);
        let (line, _) = machine
            .look_to_ease(&mut easing, (&onto, None), easing::Sampler::default(), at)
            .await;
        lines.extend(line);
    }
    assert!(
        lines.iter().all(|line| line["choice"] != "sleep"),
        "a worker machine's look chooses no session for a sleep: {lines:?}"
    );
    let last = lines.last().expect("a line");
    assert!(
        last["choice"] == "nothing"
            && last["why"].as_str().is_some_and(|why| {
                why.contains("skiff puts no session to sleep")
                    && why.contains("its lanes' words alone")
            }),
        "and says why it puts none to sleep: {lines:?}"
    );
    assert_eq!(
        last["orchestrators_by"],
        json!(BY_CLAIMS),
        "beside what it told who orchestrates by: {last}"
    );
}

// A carry takes a worker machine's session only where its hold is
// the node's own word, so the look gives no fence to a session that
// said its presence some other way, and it lands nowhere.
#[tokio::test]
async fn a_machines_look_chooses_no_session_whose_hold_is_not_its_nodes_word() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_worker_machine(dir.path(), &store);
    shares_its_quest(dir.path());
    let now = jiff::Timestamp::now();
    let left = now - jiff::SignedDuration::from_mins(30);
    let says = json!({
        "session": "01b3", "addresses": ["8WRKR2"], "groups": [], "busy": false,
        "state": "listening", "quest": QUEST, "fence": "none", "driven": false,
        "screen": {"focused": false, "since": left.to_string()},
        "leases": {"background": true}, "at": now.to_string(),
    });
    store.start_here("01b3", says, true);
    machine.read_sessions();
    over_its_processor(&dir.path().join("work.sock"));
    let line = last_look_beside(&machine, &[], as_a_machine_beside(dir.path())).await;
    assert_eq!(
        (&line["choice"], &line["why"], &line["orchestrators_by"]),
        (&json!("nothing"), &json!(NO_FENCE), &json!(BY_CLAIMS)),
        "one in no hold its node started is judged in no fence: {line}"
    );
}

#[tokio::test]
async fn a_machines_node_carries_its_session_by_the_quest_the_session_says_it_runs() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_sharing(dir.path(), &store).await;
    let chosen = easing::Chosen {
        session: "01b2".to_owned(),
        to: "tern".to_owned(),
        why: "skiff over at load 0.86 while tern has room".to_owned(),
    };
    let eased = match machine.carry_to_ease_or(&chosen, None).await {
        Ok(eased) => eased,
        Err(unmade) => panic!("its node carries its session: {}", String::from(unmade)),
    };
    assert_eq!(
        (eased.quest.as_str(), eased.whole, eased.fence),
        (QUEST, false, Some(crate::declared::Kind::Fence)),
        "by the quest its session says, none of the quest's own trees riding, in the \
         fence its node started the session's hold in"
    );
    let steers = told_its_session(dir.path());
    let [steer] = steers.as_slice() else {
        panic!("its session is told once: {steers:?}");
    };
    assert_eq!(
        (&steer["act"], &steer["to"], &steer["why"], &steer["by"]),
        (
            &json!("ordered-carry"),
            &json!("tern"),
            &json!(chosen.why),
            &json!("node@skiff")
        ),
        "told as a carry its own node ordered: {steer}"
    );
    let kept = fs::read_to_string(dir.path().join("carries.jsonl")).expect("the carry is kept");
    let first = kept.lines().next().expect("the carry's own line");
    let line: Value = serde_json::from_str(first).expect("a JSON line");
    assert_eq!(
        (
            &line["by"],
            &line["session"],
            &line["quest"],
            &line["to"],
            &line["source"]
        ),
        (
            &json!("node@skiff"),
            &json!("01b2"),
            &json!(QUEST),
            &json!("tern"),
            &json!(easing::SOURCE)
        ),
        "kept as its node's own, made to ease its machine: {line}"
    );
}

// A worker machine reads for itself the machine that made it. A node
// that keeps no name of one and serves no quests' record is one set
// up short: its look tells nobody as orchestrating and its carry
// refuses, both as they did.
#[tokio::test]
async fn a_node_no_machine_made_that_serves_no_record_eases_nobody() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (machine, _holdings, _session) =
        skiff_over_with_a_session_to_choose(dir.path(), &store).await;
    let made_by = dir.path().join("places").join("state").join("made-by");
    fs::remove_file(made_by).expect("the name of its maker is taken away");
    let line = last_look_beside(&machine, &[], as_a_machine_beside(dir.path())).await;
    assert_eq!(
        (
            &line["choice"],
            &line["orchestrators_unknown"],
            &line["orchestrators_by"]
        ),
        (
            &json!("nothing"),
            &json!("this node serves no list of hyphae"),
            &Value::Null
        ),
        "its look can't tell who orchestrates, and says why: {line}"
    );
    let chosen = easing::Chosen {
        session: "01b2".to_owned(),
        to: "tern".to_owned(),
        why: "skiff over at load 0.86 while tern has room".to_owned(),
    };
    assert_eq!(
        machine.carry_to_ease(&chosen, None).await,
        Err("this node serves no list of hyphae, so 7WRKR1 isn't carried".to_owned()),
        "and its carry refuses before its session is told"
    );
    assert!(
        nothing_told_or_kept(dir.path()),
        "which is told nothing, and no carry is kept"
    );
}

/// The carry a look on skiff would choose of its session, to tern.
pub(super) fn its_session_to_tern() -> easing::Chosen {
    easing::Chosen {
        session: "01b2".to_owned(),
        to: "tern".to_owned(),
        why: "skiff over at load 0.86 while tern has room".to_owned(),
    }
}

/// Whether a carry refused in `dir` left nothing behind: no steer in
/// any session's inbox, and no record of carries. A folder of
/// inboxes that isn't there holds none; one that can't be read is
/// taken to hold some.
pub(super) fn nothing_told_or_kept(dir: &Path) -> bool {
    let untold = match fs::read_dir(dir.join("steer")) {
        Ok(inboxes) => inboxes
            .flatten()
            .all(|inbox| fs::read_dir(inbox.path()).is_ok_and(|mut told| told.next().is_none())),
        Err(error) => error.kind() == io::ErrorKind::NotFound,
    };
    untold && !dir.join("carries.jsonl").exists()
}

/// What a look's line and a carry's refusal open with where a record
/// names the node's maker and the node reads no maker by it.
const SAID_FIRST: &str = "this node serves no list of hyphae, and its record of which machine \
                          made it was kept on the first word of an end that said it did";

// A record of its maker kept on the first word of an end that said it
// made this machine is one a machine beside says as readily as its
// maker, and the node reads no maker by it elsewhere. So such a node
// is no worker machine: its look tells nobody as orchestrating, its
// carry refuses, and each says which record. Until 10 December 2026
// any name kept made it one.
#[tokio::test]
async fn a_maker_kept_on_an_ends_first_word_makes_no_worker_machine() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (machine, _holdings, _session) =
        skiff_over_with_a_session_to_choose(dir.path(), &store).await;
    let state = dir.path().join("places").join("state");
    fs::write(state.join("said-made-by"), "kestrel").expect("the mark of a word said first");
    let line = last_look_beside(&machine, &[], as_a_machine_beside(dir.path())).await;
    let unknown = line["orchestrators_unknown"].as_str().unwrap_or_default();
    assert!(
        line["choice"] == "nothing"
            && unknown.starts_with(SAID_FIRST)
            && line["orchestrators_by"].is_null(),
        "its look can't tell who orchestrates, and says which record: {line}"
    );
    let refused = machine.carry_to_ease(&its_session_to_tern(), None).await;
    assert!(
        matches!(&refused, Err(why) if why.strip_prefix("7WRKR1 isn't carried: ")
            .is_some_and(|why| why.starts_with(SAID_FIRST) && why.ends_with("the node stopped"))),
        "and its carry refuses before its session is told: {refused:?}"
    );
    assert!(
        nothing_told_or_kept(dir.path()),
        "which is told nothing, and no carry is kept"
    );
}

// Where sessions run as the node's own account one of them may write
// what a session says of itself, and what says its hold's fence. A
// made node that serves no record is no worker machine there: its
// look tells nobody as orchestrating, so it puts none to sleep
// either, and its carry refuses in the same words. Until 10 December
// 2026 its look told who orchestrates by its claims and gave every
// session no fence.
#[tokio::test]
async fn a_made_node_whose_sessions_run_as_its_own_account_is_no_worker_machine() {
    const OWN_ACCOUNT: &str = "this node serves no list of hyphae, and skiff's sessions run as \
                               its node's own account, which may write what a seat says of \
                               itself";
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (mut machine, _holdings, _session) =
        skiff_over_with_a_session_to_choose(dir.path(), &store).await;
    machine.starts_apart = false;
    let line = last_look_beside(&machine, &[], as_a_machine_beside(dir.path())).await;
    assert_eq!(
        (
            &line["choice"],
            &line["orchestrators_unknown"],
            &line["orchestrators_by"]
        ),
        (&json!("nothing"), &json!(OWN_ACCOUNT), &Value::Null),
        "its look can't tell who orchestrates, and says why: {line}"
    );
    assert_eq!(
        machine.carry_to_ease(&its_session_to_tern(), None).await,
        Err(format!("7WRKR1 isn't carried: {OWN_ACCOUNT}")),
        "and its carry refuses before its session is told"
    );
    assert!(
        nothing_told_or_kept(dir.path()),
        "which is told nothing, and no carry is kept"
    );
}

// What its machine declares is the third thing a node reads its
// maker by: a made node whose machine doesn't declare a worker's is
// no worker machine either, and its look and its carry say so. The
// carry's words name the session first, then why.
#[tokio::test]
async fn a_made_node_whose_machine_declares_no_workers_is_no_worker_machine() {
    const NO_WORKERS: &str = "this node serves no list of hyphae, and what this machine \
                              declares wasn't read as a worker's";
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (machine, _holdings, _session) =
        skiff_over_with_a_session_to_choose(dir.path(), &store).await;
    // Tern beside it still declares what a worker machine does.
    let beside = as_a_machine_beside(dir.path());
    let declared = dir.path().join("declared.json");
    let mut said = crate::declared::read(&declared).expect("it declares");
    said.costs_money = false;
    fs::write(&declared, serde_json::to_vec(&said).expect("it is JSON"))
        .expect("what it declares is written");
    assert!(
        crate::declared::read(&declared)
            .is_some_and(|said| !said.held_as_worker(&Guarded::of(&[]))),
        "what it declares still reads, and as no worker's"
    );
    let line = last_look_beside(&machine, &[], beside).await;
    assert_eq!(
        (
            &line["choice"],
            &line["orchestrators_unknown"],
            &line["orchestrators_by"]
        ),
        (&json!("nothing"), &json!(NO_WORKERS), &Value::Null),
        "its look can't tell who orchestrates, and says why: {line}"
    );
    assert_eq!(
        machine.carry_to_ease(&its_session_to_tern(), None).await,
        Err(format!("7WRKR1 isn't carried: {NO_WORKERS}")),
        "and its carry refuses before its session is told"
    );
    assert!(
        nothing_told_or_kept(dir.path()),
        "which is told nothing, and no carry is kept"
    );
}

// What a worker machine's carry refuses of itself, each before its
// session is told: pinned as they stood, since no test read them.

// A session in no hold its node started: the fence it runs in is
// some program's word, as its look judged it.
#[tokio::test]
async fn a_machines_carry_refuses_a_session_whose_hold_is_not_its_nodes_word() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_worker_machine(dir.path(), &store);
    shares_its_quest(dir.path());
    let now = jiff::Timestamp::now();
    let says = json!({
        "session": "01b3", "addresses": ["8WRKR2"], "groups": [], "busy": false,
        "state": "listening", "quest": QUEST, "fence": "none", "at": now.to_string(),
    });
    store.start_here("01b3", says, true);
    machine.read_sessions();
    let chosen = easing::Chosen {
        session: "01b3".to_owned(),
        ..its_session_to_tern()
    };
    assert_eq!(
        machine.carry_to_ease(&chosen, None).await,
        Err(
            "this node names no hold of its own that 8WRKR2 runs in, so the fence it runs \
             in can't be told and it isn't carried"
                .to_owned()
        ),
        "one in no hold its node started isn't carried by what it says"
    );
    // Its steers would be kept under its own address, 8WRKR2: no
    // inbox holds one, whoever's it is.
    assert!(
        nothing_told_or_kept(dir.path()),
        "and nobody is told anything, nor any carry kept"
    );
}

// A session whose presence says a quest that is no plain name: a
// worker machine has no record to hold it against, so it takes none
// on that word.
#[tokio::test]
async fn a_machines_carry_refuses_a_session_that_says_no_plain_quest() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (machine, _holdings, session) =
        skiff_over_with_a_session_to_choose(dir.path(), &store).await;
    let _session = tokio::task::spawn_blocking(move || {
        let mut session = session;
        let mut says = presence("01b2", "7WRKR1");
        says["quest"] = json!("QEST-20261120-DOCK/../QEST-20261007-QUAY");
        let said = session.ask(&json!({"Presence": {"presence": says}}));
        assert_eq!(
            said,
            json!({"Ok": "Present"}),
            "its node keeps what it says"
        );
        session
    })
    .await
    .expect("it presents again");
    machine.read_sessions();
    assert_eq!(
        listed(&machine, "01b2").quest.as_deref(),
        Some("QEST-20261120-DOCK/../QEST-20261007-QUAY"),
        "its node lists it under the quest it says"
    );
    assert_eq!(
        machine.carry_to_ease(&its_session_to_tern(), None).await,
        Err(
            "this node serves no list of hyphae, and 7WRKR1 says no hypha that is a plain \
             name, so it isn't carried"
                .to_owned()
        ),
        "a quest that is no plain name is taken on no session's word"
    );
    assert!(
        nothing_told_or_kept(dir.path()),
        "and its session is told nothing, nor any carry kept"
    );
}

// A machine beside that holds the most sessions it holds: its node
// refuses what it can tell would be refused there, before that
// machine is asked or the session told.
#[tokio::test]
async fn a_machines_carry_refuses_a_machine_beside_that_is_full() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_sharing(dir.path(), &store).await;
    let stays = jiff::Timestamp::now() + jiff::SignedDuration::from_hours(24 * 40);
    let mut made = made_by("/usr/bin/lend", "tern", stays);
    made.asker = Some("7WRKR1".to_owned());
    made.sessions_at_most = Some(1);
    machine.book_for(&made);
    let mut tern = (store.machines().into_iter())
        .find(|one| one.name == "tern")
        .expect("tern stands in its realm");
    tern.holds = Some(1);
    store.put_machine(&tern).expect("what it said is kept");
    assert_eq!(
        machine.carry_to_ease(&its_session_to_tern(), None).await,
        Err("tern holds the 1 sessions it holds at most, so 7WRKR1 isn't carried there".to_owned()),
        "a machine its node can tell is full is refused before the session is told"
    );
    assert!(
        nothing_told_or_kept(dir.path()),
        "and its session is told nothing, nor any carry kept"
    );
}

// A machine beside starts a session's arrival only where their maker
// said it was given the session's quest, which this worker machine
// reads before it asks that machine or tells the session. Heron
// stands beside skiff as tern does, and kestrel never said it was
// given the quest, so the carry is refused with nothing told and
// nothing kept.
#[tokio::test]
async fn a_machines_carry_refuses_a_machine_its_maker_never_gave_the_sessions_quest() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_sharing(dir.path(), &store).await;
    let chosen = easing::Chosen {
        to: "heron".to_owned(),
        ..its_session_to_tern()
    };
    assert_eq!(
        machine.carry_to_ease(&chosen, None).await,
        Err(format!(
            "the machine that made skiff never said heron was given {QUEST}, so skiff \
             carries none of it there to ease itself"
        )),
        "a machine its maker never gave the quest is refused before the session is told"
    );
    assert!(
        nothing_told_or_kept(dir.path()),
        "and its session is told nothing, nor any carry kept"
    );
}

// What its maker said fails closed: a record last kept with a fault
// may name a pair its maker no longer says, so the carry is refused
// to tern too, in words that name none of this node's files and
// send their reader to this node's log.
#[tokio::test]
async fn a_machines_carry_refuses_where_what_its_maker_gave_cant_be_read() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_sharing(dir.path(), &store).await;
    let state = dir.path().join("places").join("state");
    fs::write(state.join("siblings-unkept"), "").expect("the record is marked unkept");
    assert_eq!(
        machine.carry_to_ease(&its_session_to_tern(), None).await,
        Err(format!(
            "what the machine that made skiff said of the rooms beside it can't be read \
             now, as this node's log says why, so skiff carries none of {QUEST} there to ease \
             itself"
        )),
        "a record that can't be read gives no machine the quest"
    );
    assert!(
        nothing_told_or_kept(dir.path()),
        "and its session is told nothing, nor any carry kept"
    );
}

// The same word's other half: its look leaves out a machine their
// maker never said was given the session's quest, rather than choose
// a carry its node refuses each time it is asked. Heron has room as
// tern does and was never given the quest; with tern's mark gone
// too, no machine is left and the look says why of each.
#[tokio::test]
async fn a_machines_look_passes_over_a_machine_its_maker_never_gave_the_sessions_quest() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (machine, _holdings, _session) =
        skiff_over_with_a_session_to_choose(dir.path(), &store).await;
    let never = |to: &str| {
        format!(
            "the machine that made skiff never said {to} was given {QUEST}, so skiff \
             carries none of it there to ease itself"
        )
    };
    let line = last_look_beside(&machine, &["heron"], as_a_machine_beside(dir.path())).await;
    assert_eq!(
        (&line["choice"], &line["to"]),
        (&json!("carry"), &json!("tern")),
        "tern, given the quest, is chosen, and heron never: {line}"
    );
    let state = dir.path().join("places").join("state");
    let given = state
        .join("siblings")
        .join("tern")
        .join(QUEST)
        .join("given");
    fs::remove_file(given).expect("tern's mark is taken away");
    let none = last_look_beside(&machine, &["heron"], as_a_machine_beside(dir.path())).await;
    let why = none["why"].as_str().unwrap_or_default();
    assert!(
        none["choice"] == "nothing"
            && why.contains(&never("tern"))
            && why.contains(&never("heron")),
        "with no machine given the quest, the look carries nothing, saying why: {none}"
    );
}
