//! A carry of a session whose quest its machine couldn't share: one
//! with no folder there, or whose record waits for another machine's
//! copy. Its share step would refuse it once the session had been
//! told, had carried its work into the handover and had ended, so
//! it is refused as it is judged, with nothing kept and nobody told,
//! on the worker socket and on the node's own alike, and a carry the
//! person asks with it.
//!
//! Each case asks where code from before the refusal ends too: of a
//! machine beside that no link reaches, which is carried no session,
//! of the judge alone, or of a node its case stops.

use super::super::worker::tests::presence;
use super::carries_itself::{
    asks, carry_to, listed, skiff_given_a_session_alone, skiff_worker_machine, told_its_session,
};
use super::run_whole::QUEST;
use super::weighed::untold;
use super::*;

/// Where skiff, all it keeps in `dir`, keeps the record of the quest
/// its session works on.
fn record_of_its_quest(dir: &Path) -> PathBuf {
    dir.join("places").join("quests").join(QUEST)
}

/// Takes away the folder `record`, a quest's on the machine a case
/// stands on, where there is one.
fn keeps_no_folder(record: &Path) {
    if record.exists() {
        fs::remove_dir_all(record).expect("its folder is taken away");
    }
}

/// What the judge of every carry skiff's node makes says of its
/// session's carry of itself to tern, asked as the hold it runs in.
async fn judged(machine: &Shared<Memory>) -> Result<(), String> {
    let target = listed(machine, "01b2");
    let by = ("7WRKR1", ForWhom::AHold(None, crate::declared::Kind::Fence));
    let said = json!({"act": ordered::ACT, "to": "tern", "why": "skiff is short of memory"});
    let extra = json!({"asker": "01b2", "quest": QUEST, "itself": true});
    let judged = machine.carry_judged_from_here(&target, "7WRKR1", &said, by, extra);
    judged.await.map(|_| ())
}

// Two real nodes showed it: a session whose quest had no folder on
// its machine asked to carry itself, was told, carried into the
// handover and ended, and only then did the share say the quest
// isn't on that machine. Nothing had started where it went, and it
// ran nowhere.
#[tokio::test]
async fn a_sessions_own_carry_of_a_quest_with_no_folder_here_is_refused_and_it_stands() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let here = skiff_given_a_session_alone(dir.path(), &store).await;
    keeps_no_folder(&record_of_its_quest(dir.path()));
    let said = asks(&here, carry_to("tern")).await;
    assert_eq!(
        said,
        json!({"Err": "skiff keeps no folder of QEST-20261106-KP0L6A, so a carry would end \
                       7WRKR1 and share nothing; none is made. Share the hypha with skiff \
                       from a machine that keeps it, then ask again"}),
        "refused naming its machine first and ending on a way that works"
    );
    let words = said["Err"].as_str().map_or(usize::MAX, str::len);
    assert!(words < 240, "in under 240 characters: {words}");
    assert!(
        untold(dir.path()),
        "its session is told nothing and no carry is kept, so it stands: {:?}",
        told_its_session(dir.path())
    );
}

// A share from here is refused while the quest's record waits for
// another machine's copy, and a carry's share step with it. The
// command that carries a quest asks that before it tells a session;
// a session's ask of its own node went by no command.
#[tokio::test]
async fn a_sessions_own_carry_of_a_quest_whose_record_waits_is_refused_and_it_stands() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let here = skiff_given_a_session_alone(dir.path(), &store).await;
    fs::create_dir_all(record_of_its_quest(dir.path())).expect("its folder is made");
    let state = dir.path().join("places").join("state");
    let ledgers = crate::share::ledger::Ledgers::in_state(&state);
    let mut held = ledgers.hold(QUEST).expect("its ledger is held");
    held.ledger.aside = true;
    held.ledger.waits_for = Some("kestrel".to_owned());
    held.keep().expect("its ledger is kept");
    drop(held);
    let said = asks(&here, carry_to("tern")).await;
    let refused = said["Err"].as_str().unwrap_or_default();
    assert!(
        refused.starts_with(
            "7WRKR1 isn't carried to tern: QEST-20261106-KP0L6A is shared from kestrel, so \
             the copy here moves aside as kestrel's comes"
        ),
        "refused in the words a share from here is refused in: {said}"
    );
    assert!(
        untold(dir.path()),
        "its session is told nothing and no carry is kept, so it stands: {:?}",
        told_its_session(dir.path())
    );
}

// Every carry a node makes is judged on one road, whoever asks it
// and on whichever socket, and the judge writes nothing: there the
// folder alone decides it, and nothing its README says.
#[tokio::test]
async fn the_judge_of_every_carry_refuses_one_whose_quest_has_no_folder_here_and_no_other() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_worker_machine(dir.path(), &store);
    store.start_here("01b2", presence("01b2", "7WRKR1"), true);
    machine.read_sessions();
    let record = record_of_its_quest(dir.path());
    keeps_no_folder(&record);
    let refused = judged(&machine).await;
    assert!(
        refused
            .as_ref()
            .is_err_and(|why| why.starts_with("skiff keeps no folder of QEST-20261106-KP0L6A,")),
        "with no folder of its quest here it is refused: {refused:?}"
    );
    fs::create_dir_all(&record).expect("its folder is made");
    assert_eq!(
        judged(&machine).await,
        Ok(()),
        "with the folder here the same carry is judged as one to make"
    );
    // A quest that ended here keeps its folder, and whether its
    // session is carried is no question of this refusal's.
    let ended = format!("---\nid: {QUEST}\nstatus: concluded\n---\n# Shared\n");
    fs::write(record.join("README.md"), ended).expect("its README says it ended");
    assert_eq!(
        judged(&machine).await,
        Ok(()),
        "a quest that ended here, its folder standing, is refused by neither"
    );
}

// A session at home asks its node's own socket, as `mycelium carry
// --itself` does, and is judged on the same road: the same order
// holds there.
#[tokio::test]
async fn a_carry_asked_on_the_nodes_own_socket_is_refused_the_same_before_it_is_told() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let places = dir.path().join("places");
    let sharing = Places {
        quests: places.join("quests"),
        scratch: places.join("scratch"),
        home: places.join("home"),
        state: places.join("state"),
    };
    let record = sharing.record("QEST-20261115-HARBOR");
    let (_stop, _node, _client) = harbour_sharing(
        &Memory::default(),
        &socket,
        (&orchestrations(), &[]),
        ("strict", STRICT),
        Some(sharing),
    )
    .await;
    keeps_no_folder(&record);
    let inbox = inboxes(&socket).join("HARBOR");
    let kept = socket.with_file_name("carries.jsonl");
    let itself = json!({"act": "self-carry", "to": "tern", "why": "skiff is short of memory"});
    asks_below(&socket, P7003);
    let carried = ask(socket.clone(), Request::Steer(Tell::to("harbor", itself))).await;
    assert_eq!(
        carried,
        Err(
            "skiff keeps no folder of QEST-20261115-HARBOR, so a carry would end HARBOR and \
             share nothing; none is made. Share the hypha with skiff from a machine that \
             keeps it, then ask again"
                .to_owned()
        ),
        "refused as the worker socket refuses it"
    );
    assert_eq!(
        held_in(&inbox),
        Vec::<Value>::new(),
        "nothing refused reaches its session"
    );
    assert!(!kept.exists(), "and nothing refused is kept as carried");
}

// A carry the person asks is told by the node and made by the
// command's own steps, so no judge of a carry the node makes is
// asked of it. That command asks whether the quest's record waits
// and never whether it has a folder, so the session told ended and
// the share then found nothing here.
#[tokio::test]
async fn a_carry_the_person_asks_of_a_quest_with_no_folder_here_is_refused_before_it_is_told() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let places = dir.path().join("places");
    let sharing = Places {
        quests: places.join("quests"),
        scratch: places.join("scratch"),
        home: places.join("home"),
        state: places.join("state"),
    };
    let record = sharing.record("QEST-20261115-HARBOR");
    let (_stop, _node, _client) = harbour_sharing(
        &Memory::default(),
        &socket,
        (&orchestrations(), &[]),
        ("strict", STRICT),
        Some(sharing),
    )
    .await;
    keeps_no_folder(&record);
    let inbox = inboxes(&socket).join("HARBOR");
    let kept = socket.with_file_name("carries.jsonl");
    // Asked though its quest shows no realm, the person's own word,
    // so the judge of what leaves refuses nothing of it.
    let carry = || {
        let mut typed = json!({"act": "carry", "to": "tern", "from": "person"});
        typed["though_unshown"] = json!(true);
        ask(socket.clone(), Request::Steer(Tell::to("harbor", typed)))
    };
    asks_as_the_person(&socket);
    assert_eq!(
        carry().await,
        Err(
            "skiff keeps no folder of QEST-20261115-HARBOR, so a carry would end HARBOR and \
             share nothing; none is made. Share the hypha with skiff from a machine that \
             keeps it, then ask again"
                .to_owned()
        ),
        "refused in the sentence a session's own carry is refused in"
    );
    assert_eq!(
        held_in(&inbox),
        Vec::<Value>::new(),
        "its session is told nothing, so it stands"
    );
    assert!(!kept.exists(), "and nothing is kept as the person's carry");
    fs::create_dir_all(&record).expect("its folder is made");
    let told = carry().await;
    assert!(
        matches!(told, Ok(Response::Steered { .. })),
        "with the folder here the same carry is told: {told:?}"
    );
    assert_eq!(held_in(&inbox).len(), 1, "and its session is told it once");
}
