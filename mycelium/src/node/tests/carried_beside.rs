//! What a room's node does of a carry the person asks of its seat,
//! bound for a room beside it: asked at the machine that made the
//! room and said here by this room's own end of that machine's link.
//! The node carries it on itself, as it carries on a seat's own
//! carry, so a start the room beside refuses is the node's to answer
//! and its seat runs again here; a carry bound anywhere else, or
//! asked on a room where no person works, goes as it did.

use super::super::worker::Holdings;
use super::super::worker::tests::reads::client_with;
use super::super::worker::tests::{Client, presence};
use super::carries_itself::{listed, skiff_worker_machine, told_its_session};
use super::run_whole::QUEST;
use super::weighed::skiff_given_a_session;
use super::*;

/// The person's carry of a session to the machine `to`, as a carry's
/// steps tell it.
fn persons_carry(to: &str) -> Value {
    json!({"act": "carry", "to": to, "from": "person"})
}

/// `machine` as it answers this process once `dir`'s stand-in for
/// `/proc` says it is the end of a link another machine dialled:
/// `mycelium ssh`, under the ssh daemon's session for the account,
/// in its login session. A node on a machine where a person may work
/// tells such an end as the person's own login, and every room's
/// node is started so.
pub(super) fn as_its_links_end(dir: &Path, machine: &Shared<Memory>) -> Shared<Memory> {
    let procs = dir.join("proc");
    let own = procs.join(std::process::id().to_string());
    let sshd = procs.join(P7100.to_string());
    for (folder, status) in [
        (&own, format!("Name:\tmycelium\nPPid:\t{P7100}\n")),
        (&sshd, "Name:\tsshd-session\nPPid:\t1\n".to_owned()),
    ] {
        fs::create_dir_all(folder).expect("its folder is made");
        fs::write(folder.join("status"), status).expect("its status is written");
        fs::write(
            folder.join("cgroup"),
            "0::/user.slice/user-1000.slice/session-12.scope\n",
        )
        .expect("its group is written");
    }
    let mut asked = machine.clone();
    asked.client = Some(std::process::id().cast_signed());
    asked
}

/// What `asked` answers the person's carry of skiff's seat to `to`,
/// marked as a link's end marks one its key proved.
pub(super) async fn tells_its_session(asked: &Shared<Memory>, to: &str) -> Answer {
    let steer = Request::Steer {
        address: "7wrkr1".to_owned(),
        steer: persons_carry(to),
        proven: true,
    };
    answered(asked, Ok(steer)).await
}

/// Skiff as a room's node ([`skiff_worker_machine`]), all it keeps in `dir`,
/// with its seat 01b2 present through its worker socket as a seat's
/// pi presents it, but saying a pi host holds it, and the connection
/// that keeps it present.
pub(super) async fn skiff_session_saying_a_host(
    dir: &Path,
    store: &Memory,
) -> (Shared<Memory>, Client) {
    let machine = skiff_worker_machine(dir, store);
    let door = machine.clone();
    let (session, said) = tokio::task::spawn_blocking(move || {
        let mut session = client_with(&door, &Holdings::default());
        let mut says = presence("01b2", "7WRKR1");
        says["fence"] = json!("none");
        says["hosted"] = json!({"host": "work-background", "conversation": "c-native"});
        let said = session.ask(&json!({"Presence": {"presence": says}}));
        (session, said)
    })
    .await
    .expect("it presents");
    assert_eq!(
        said,
        json!({"Ok": "Present"}),
        "its node keeps its presence"
    );
    machine.read_sessions();
    (machine, session)
}

/// Whether `told` says skiff's seat was told, and that its node
/// carries the carry on where `carries_on`.
fn told_carrying(told: &Answer, carries_on: bool) -> bool {
    matches!(
        told,
        Answer::Ok(Response::Steered { machine, by: None, carries_on: on, carries_with: false })
            if machine == "skiff" && *on == carries_on
    )
}

// The person's hand at home moved no seat from one room to another:
// the carry's steps ran in the leaving room's end of the link, which
// started the seat on the room beside itself, and a start that room
// refused left the seat ended, its work in the handover (the lead's
// reads of 9 December 2026: every room's node is started as one a
// person may work on, so the seat is told). The steward's bar of
// that day: a room that refuses leaves the seat running where it
// was. So the leaving room's node carries it on, which runs its seat
// again where nothing started.
#[tokio::test]
async fn a_machine_carries_on_the_persons_carry_of_its_session_to_the_worker_machine_beside() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session(dir.path(), &store).await;
    let asked = as_its_links_end(dir.path(), &machine);
    let told = tells_its_session(&asked, "tern").await;
    // Whatever follows, the carry it may have begun ends with the test.
    machine
        .stopped
        .store(true, std::sync::atomic::Ordering::Relaxed);
    assert!(
        told_carrying(&told, true),
        "its seat is told, and its node carries the carry on: {told:?}"
    );
    let steers = told_its_session(dir.path());
    let [steer] = steers.as_slice() else {
        panic!("its seat is told once: {steers:?}");
    };
    assert_eq!(
        (&steer["act"], &steer["to"], &steer["from"]),
        (&json!("carry"), &json!("tern"), &json!("person")),
        "told as the person's, as the carry said it: {steer}"
    );
    // The carry's own line is the file's first: once stopped, the
    // carry it began may keep its failure beside it at any moment.
    let kept = fs::read_to_string(dir.path().join("carries.jsonl")).expect("the carry is kept");
    let first = kept.lines().next().expect("the carry's own line");
    let line: Value = serde_json::from_str(first).expect("a JSON line");
    assert_eq!(
        (
            &line["by"],
            &line["session"],
            &line["address"],
            &line["quest"],
            &line["from"],
            &line["to"]
        ),
        (
            &json!("person"),
            &json!("01b2"),
            &json!("7WRKR1"),
            &json!(QUEST),
            &json!("skiff"),
            &json!("tern")
        ),
        "kept as the person's, for the quest its seat says, so a failure has a line \
         to stand beside and its seat a fence to come back in: {line}"
    );
}

// A seat whose carry failed runs here again, and the person may ask
// its carry again the minute after. A node that counted that tell on
// the carry it carried on before would tell the seat, which then
// carries its work and ends, and carry nothing on: the seat down in
// the handover, which is what carrying it on is for. So each tell is
// carried on and kept, as an orchestrator's order told twice is.
#[tokio::test]
async fn a_session_told_the_persons_carry_again_is_carried_on_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session(dir.path(), &store).await;
    let asked = as_its_links_end(dir.path(), &machine);
    let first = tells_its_session(&asked, "tern").await;
    let again = tells_its_session(&asked, "tern").await;
    machine
        .stopped
        .store(true, std::sync::atomic::Ordering::Relaxed);
    assert!(
        told_carrying(&first, true) && told_carrying(&again, true),
        "each tell is carried on: {first:?}, then {again:?}"
    );
    // Only the carries' own lines name a session: once stopped, a
    // carry it began may keep its failure beside them at any moment.
    // A line such a write has torn reads as no JSON and is passed
    // over: each carry's own line was whole before its tell was
    // answered.
    let kept = fs::read_to_string(dir.path().join("carries.jsonl")).expect("each is kept");
    let carries = kept
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter(|line| line.get("session").is_some())
        .count();
    assert_eq!(
        (carries, told_its_session(dir.path()).len()),
        (2, 2),
        "a line for each carry the node carries on, and its seat told each: {kept}"
    );
}

// A node that answered that it carries the carry on and carried
// nothing on would leave its seat as the hazard does: told, its work
// carried, ended, and started nowhere. So the carry it says it
// carries on is seen to run here to its end: its seat refuses, as
// the harness writes it, and the node keeps that the carry failed at
// its push, beside the line it kept as the person's.
#[tokio::test]
async fn the_carry_a_machine_says_it_carries_on_runs_here_to_its_end() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session(dir.path(), &store).await;
    let asked = as_its_links_end(dir.path(), &machine);
    let told = tells_its_session(&asked, "tern").await;
    if !told_carrying(&told, true) {
        machine
            .stopped
            .store(true, std::sync::atomic::Ordering::Relaxed);
        panic!("its node says it carries the carry on: {told:?}");
    }
    // Its session refuses: whole, beside its name, renamed into place.
    let host = rustix::system::uname()
        .nodename()
        .to_string_lossy()
        .into_owned();
    let scratch = dir.path().join("places").join("scratch");
    let handover = through::handover(&scratch, QUEST, &host);
    fs::create_dir_all(&handover).expect("its handover");
    let refusal = json!({"session": "01b2", "why": "it holds a lease",
                         "at": jiff::Timestamp::now().to_string()});
    let written = handover.join("01b2.refused.json.new");
    fs::write(&written, refusal.to_string()).expect("its refusal");
    fs::rename(&written, handover.join("01b2.refused.json")).expect("put in place");
    let carries = dir.path().join("carries.jsonl");
    let failed = || {
        let kept = fs::read_to_string(&carries).unwrap_or_default();
        kept.lines()
            .filter_map(|line| serde_json::from_str::<Value>(line).ok())
            .find(|line| line.get("failed").is_some())
    };
    let ended = tokio::time::timeout(PATIENCE, async {
        loop {
            if let Some(line) = failed() {
                break line;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await;
    machine
        .stopped
        .store(true, std::sync::atomic::Ordering::Relaxed);
    let line = ended.expect("the carry it carries on ends in time");
    assert_eq!(line["step"], json!("push"), "at its push: {line}");
    assert!(
        line["why"]
            .as_str()
            .is_some_and(|why| why.contains("7WRKR1 refused its carry: it holds a lease")),
        "as its seat refused it: {line}"
    );
}

// What the node carries on is held to a room beside this one by its
// maker's word, and to a seat that is its quest's only session here:
// a carry home is told and carried as it was, by the machine the
// person sits at; one bound for a machine the maker never named is
// no room beside; and of several sessions of a quest only the carry
// that tells them knows which it told.
#[tokio::test]
async fn a_carry_home_or_past_the_machines_beside_or_of_one_session_of_several_goes_as_it_did() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session(dir.path(), &store).await;
    let asked = as_its_links_end(dir.path(), &machine);
    let home = tells_its_session(&asked, "kestrel").await;
    let past = tells_its_session(&asked, "wren").await;
    let other = json!({"session": "01b3", "addresses": ["8WRKR2"], "groups": [],
                       "busy": false, "state": "listening", "quest": QUEST,
                       "at": jiff::Timestamp::now().to_string()});
    store.start_here("01b3", other, true);
    machine.read_sessions();
    let told = tells_its_session(&asked, "tern").await;
    // Before any is read: a node that carried one of them on would
    // wait on its seat for an hour, and a failed assertion with it.
    machine
        .stopped
        .store(true, std::sync::atomic::Ordering::Relaxed);
    for (to, why, told) in [
        ("kestrel", "the machine that made this room", &home),
        ("wren", "a machine its maker never named", &past),
    ] {
        assert!(
            told_carrying(told, false),
            "a carry to {to}, {why}, is told and not carried on here: {told:?}"
        );
    }
    assert!(
        told_carrying(&told, false),
        "with another session of its quest standing here, its steps run where the \
         carry was asked: {told:?}"
    );
    assert_eq!(
        told_its_session(dir.path()).len(),
        3,
        "each was told all the same"
    );
    assert!(
        !dir.path().join("carries.jsonl").exists(),
        "and none kept a line, as none does on a room that serves no quests' record"
    );
}

// A room started as one no person works on tells every asker an
// agent's, its own end of a link too, and takes that end's word for
// the person only of a carry bound for the machine that made it. So
// there the person's carry to a room beside is refused before its
// seat is told, as it was: nothing is carried on, and nothing ends.
#[tokio::test]
async fn a_machine_where_no_person_works_refuses_the_persons_carry_to_the_worker_machine_beside() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session(dir.path(), &store).await;
    let mut asked = as_its_links_end(dir.path(), &machine);
    asked.processes = Arc::new((*asked.processes).clone().unattended());
    let told = tells_its_session(&asked, "tern").await;
    machine
        .stopped
        .store(true, std::sync::atomic::Ordering::Relaxed);
    assert!(
        matches!(&told, Answer::Err(why) if why.contains("an agent can't speak as the person")),
        "refused as an agent's: {told:?}"
    );
    assert!(
        told_its_session(dir.path()).is_empty() && !dir.path().join("carries.jsonl").exists(),
        "so its seat is told nothing and no carry is kept"
    );
}

// A room where a person may work tells its own end of its maker's
// link as the person's own login, whether or not the carry came
// marked as one a key proved: the mark is weighed only where no
// person works. So an unmarked tell is told and carried on as a
// marked one is, and a seat it ends is run again where nothing
// starts.
#[tokio::test]
async fn an_unmarked_tell_of_the_persons_carry_is_carried_on_as_a_marked_one_is() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session(dir.path(), &store).await;
    let asked = as_its_links_end(dir.path(), &machine);
    let steer = Request::Steer {
        address: "7wrkr1".to_owned(),
        steer: persons_carry("tern"),
        proven: false,
    };
    let told = answered(&asked, Ok(steer)).await;
    machine
        .stopped
        .store(true, std::sync::atomic::Ordering::Relaxed);
    assert!(
        told_carrying(&told, true),
        "its seat is told, and its node carries the carry on: {told:?}"
    );
    assert!(
        dir.path().join("carries.jsonl").exists(),
        "and the carry is kept, as the marked one's is"
    );
}

// Until 9 December 2026 the node said in its log, once for each
// tell, why a carry bound for a room beside wasn't carried on. Who
// may tell a seat the person's carry chooses how often, and three of
// its causes are read before who asks is judged again, so the line
// could be written as fast as it was asked (a keeper's read of the
// head that brought it). It is said once for a seat and a cause, and
// the tells go on as they did.
#[tokio::test]
async fn why_a_carry_isnt_carried_on_is_said_once_for_a_session_and_a_cause() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session(dir.path(), &store).await;
    let asked = as_its_links_end(dir.path(), &machine);
    // Heron too is a room beside by its maker's word, and the person's
    // carry of this seat is bound there in no other test, so the
    // lines read below are this test's alone.
    let state = dir.path().join("places").join("state");
    let mark = state.join("siblings").join("heron").join(QUEST);
    fs::create_dir_all(&mark).expect("the mark's folder");
    fs::write(mark.join("given"), "").expect("the mark");
    let other = json!({"session": "01b3", "addresses": ["8WRKR2"], "groups": [],
                       "busy": false, "state": "listening", "quest": QUEST,
                       "at": jiff::Timestamp::now().to_string()});
    store.start_here("01b3", other, true);
    machine.read_sessions();
    let first = tells_its_session(&asked, "heron").await;
    let again = tells_its_session(&asked, "heron").await;
    machine
        .stopped
        .store(true, std::sync::atomic::Ordering::Relaxed);
    assert!(
        told_carrying(&first, false) && told_carrying(&again, false),
        "each is told and not carried on, another session of its quest standing \
         here: {first:?}, then {again:?}"
    );
    let said = crate::lines::said();
    let left: Vec<&String> = said
        .iter()
        .filter(|line| line.contains("carry of 7WRKR1 to heron, a room beside this one, isn't"))
        .collect();
    assert_eq!(left.len(), 1, "said once for the two tells: {left:?}");
}

/// What `asked` answers the person's carry of the seat that goes by
/// `address` to `to`, marked as a link's end marks one its key
/// proved.
async fn tells(asked: &Shared<Memory>, address: &str, to: &str) -> Answer {
    let steer = Request::Steer {
        address: address.to_owned(),
        steer: persons_carry(to),
        proven: true,
    };
    answered(asked, Ok(steer)).await
}

/// The lines the log said of why the person's carry of `address` to
/// gull, a room beside, isn't carried on.
fn left_said(address: &str) -> Vec<String> {
    let of = format!("carry of {address} to gull, a room beside this one, isn't");
    let said = crate::lines::said().into_iter();
    said.filter(|line| line.contains(&of)).collect()
}

// The arms of that pace no test held (a keeper's rows of 9 December
// 2026): what the line ends with; another seat's said as it comes;
// the same seat's said again ten minutes on, with how many went
// unsaid; and another cause of the same seat said at once.
#[tokio::test]
async fn why_a_carry_isnt_carried_on_is_said_again_ten_minutes_on_and_at_once_of_another() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session(dir.path(), &store).await;
    let asked = as_its_links_end(dir.path(), &machine);
    // Gull too is a room beside by its maker's word, and the person's
    // carry is bound there in no other test, so the lines read below
    // are this test's alone.
    let state = dir.path().join("places").join("state");
    let mark = state.join("siblings").join("gull").join(QUEST);
    fs::create_dir_all(&mark).expect("the mark's folder");
    fs::write(mark.join("given"), "").expect("the mark");
    // And it declares what tern does, so nothing it says of itself
    // refuses the carry before why it isn't carried on is read.
    let mut gull = (store.machines().into_iter())
        .find(|one| one.name == "tern")
        .expect("skiff holds tern's facts");
    gull.name = "gull".to_owned();
    store.put_machine(&gull).expect("what it said is kept");
    store.mark_worker("gull", true);
    let other = json!({"session": "01b3", "addresses": ["8WRKR2"], "groups": [],
                       "busy": false, "state": "listening", "quest": QUEST,
                       "at": jiff::Timestamp::now().to_string()});
    store.start_here("01b3", other, true);
    machine.read_sessions();
    for _ in 0..3 {
        let told = tells(&asked, "7wrkr1", "gull").await;
        assert!(
            told_carrying(&told, false),
            "told, not carried on: {told:?}"
        );
    }
    let said = left_said("7WRKR1");
    assert_eq!(said.len(), 1, "said once for the three tells: {said:?}");
    assert!(
        said[0].ends_with(
            "; said once in ten minutes for a seat and a cause, 0 more unsaid since the last"
        ),
        "and the line says it is paced: {said:?}"
    );
    drop(tells(&asked, "8wrkr2", "gull").await);
    let said = left_said("8WRKR2");
    assert_eq!(
        said.len(),
        1,
        "another seat's is said as it comes: {said:?}"
    );
    tokio::time::pause();
    tokio::time::advance(Duration::from_secs(601)).await;
    tokio::time::resume();
    drop(tells(&asked, "7wrkr1", "gull").await);
    let said = left_said("7WRKR1");
    assert_eq!(said.len(), 2, "ten minutes on it is said again: {said:?}");
    assert!(
        said[1].ends_with("2 more unsaid since the last"),
        "with how many it left unsaid: {said:?}"
    );
    // The seat's address now goes by two sessions here: another
    // cause, said at once.
    let twin = json!({"session": "01b4", "addresses": ["7WRKR1"], "groups": [],
                      "busy": false, "state": "listening", "quest": QUEST,
                      "at": jiff::Timestamp::now().to_string()});
    store.start_here("01b4", twin, true);
    machine.read_sessions();
    drop(tells(&asked, "7wrkr1", "gull").await);
    machine
        .stopped
        .store(true, std::sync::atomic::Ordering::Relaxed);
    let said = left_said("7WRKR1");
    assert_eq!(
        said.len(),
        3,
        "another cause of the same seat is said at once: {said:?}"
    );
    assert!(
        said[2].contains("7WRKR1 runs twice") && said[2].ends_with("0 more unsaid since the last"),
        "in its own words, with none unsaid before it: {said:?}"
    );
}

// Past the 64 seats and causes it remembers, a node lets go those
// it said longer ago than ten minutes, and what still finds no place
// is paced by its cause alone, under no address: so whoever may tell
// a seat the person's carry, naming a new address each time, fills
// neither the node's memory nor its log.
#[tokio::test]
async fn a_node_remembers_why_it_left_64_carries_and_paces_the_rest_by_their_cause() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session(dir.path(), &store).await;
    for number in 0..64 {
        assert_eq!(
            machine.beside_left_said(&format!("HELD{number:02}"), "several"),
            Some(0),
            "each of the first 64 is said as it comes"
        );
    }
    assert_eq!(
        machine.beside_left_said("HELD64", "several"),
        Some(0),
        "the first past them is said, under no address"
    );
    assert_eq!(
        machine.beside_left_said("HELD65", "several"),
        None,
        "and the next of that cause goes unsaid with it"
    );
    assert_eq!(
        machine.beside_left_said("HELD66", "asker"),
        Some(0),
        "another cause past them is said by itself"
    );
    assert_eq!(
        machine.beside_left_said("HELD00", "several"),
        None,
        "and a seat it remembers is paced as it was"
    );
    tokio::time::pause();
    tokio::time::advance(Duration::from_secs(601)).await;
    tokio::time::resume();
    assert_eq!(
        machine.beside_left_said("HELD67", "several"),
        Some(0),
        "ten minutes on the old are let go, and a new seat has a place of its own"
    );
    assert_eq!(
        machine.beside_left_said("HELD67", "several"),
        None,
        "by which it is paced from there"
    );
    machine
        .stopped
        .store(true, std::sync::atomic::Ordering::Relaxed);
}

/// Why `told` was refused, where it was.
fn refused(told: &Answer) -> &str {
    match told {
        Answer::Err(why) => why,
        Answer::Refused(refused) => &refused.why,
        Answer::Ok(_) => "",
    }
}

// The person's carry of a seat to a room beside that its node leaves
// to the steps that asked it, another session of its quest standing
// here, was held to nothing that room declares: only a carry the
// node carries on was. Its seat was told to leave for a room whose
// launcher makes no arrival a session, as the seat of 10 December
// was. It is asked of what that room declares, whoever carries it
// on, and refused with its seat told nothing.
#[tokio::test]
async fn the_persons_carry_its_node_leaves_to_its_steps_is_held_to_what_its_machine_declares() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session(dir.path(), &store).await;
    let asked = as_its_links_end(dir.path(), &machine);
    let other = json!({"session": "01b3", "addresses": ["8WRKR2"], "groups": [],
                       "busy": false, "state": "listening", "quest": QUEST,
                       "at": jiff::Timestamp::now().to_string()});
    store.start_here("01b3", other, true);
    machine.read_sessions();
    // Tern says nothing of what its launcher makes of an arrival, as
    // a room of an image from before the word says nothing.
    let machines = store.machines();
    let mut tern = (machines.into_iter())
        .find(|one| one.name == "tern")
        .expect("skiff holds tern's facts");
    let mut said = serde_json::to_value(tern.declared.take()).expect("written");
    said.as_object_mut()
        .expect("what it declares is an object")
        .remove("arrives_fenced");
    tern.declared = Some(serde_json::from_value(said).expect("read again"));
    store.put_machine(&tern).expect("what it said is kept");
    let told = tells_its_session(&asked, "tern").await;
    machine
        .stopped
        .store(true, std::sync::atomic::Ordering::Relaxed);
    assert!(
        refused(&told).contains(
            "7WRKR1 isn't carried to tern: tern, a room beside this one, doesn't say that \
             its launcher makes an arrival a session"
        ),
        "refused by what tern declares, though its steps would run elsewhere: {told:?}"
    );
    assert!(
        told_its_session(dir.path()).is_empty(),
        "so its seat is told nothing"
    );
}

// A carry refused because the room can't read whether the machine it
// goes to is a room beside it answered whoever asked and said
// nothing in the log, so nobody reading the log could count a room
// that can't read its own records. It is said there once for a seat
// and that cause, as why a carry isn't carried on is, whichever
// carry was refused: the person's, one this node would keep, or a
// look's.
#[tokio::test]
async fn a_carry_refused_for_a_record_it_cant_read_is_said_once_for_a_session_and_a_cause() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session(dir.path(), &store).await;
    let state = dir.path().join("places").join("state");
    fs::write(state.join("siblings-unkept"), "").expect("the fault's mark");
    let asked = as_its_links_end(dir.path(), &machine);
    // Wren is asked of in no other line this test's thread says.
    let unread = "7WRKR1 isn't carried to wren: whether wren is a room beside this one \
                  couldn't be read";
    let first = tells_its_session(&asked, "wren").await;
    let said = crate::lines::said();
    let lines: Vec<&String> = said.iter().filter(|line| line.contains(unread)).collect();
    assert!(refused(&first).contains(unread), "refused: {first:?}");
    assert_eq!(lines.len(), 1, "and said in the log as it comes: {said:?}");
    assert!(
        lines[0].contains("siblings-unkept")
            && lines[0].ends_with(
                "; said once in ten minutes for a seat and a cause, 0 more unsaid since the last"
            ),
        "naming what couldn't be read, and that it is paced: {lines:?}"
    );
    let again = tells_its_session(&asked, "wren").await;
    let session = listed(&machine, "01b2");
    let kept = machine
        .weighed_there(
            &session,
            "7WRKR1",
            (QUEST, "wren"),
            ("7WRKR1", "wren has room"),
        )
        .await;
    let bound = (
        vec![(
            "01b2".to_owned(),
            "7WRKR1".to_owned(),
            Some(QUEST.to_owned()),
        )],
        vec![("wren".to_owned(), true)],
    );
    let look = machine.eased_to_no_more(&bound, &BTreeMap::new(), false);
    assert!(
        refused(&again).contains(unread)
            && kept.is_err_and(|why| why.contains("couldn't be read"))
            && look
                .get("01b2")
                .is_some_and(|from| from.contains_key("wren")),
        "each of the three after it is refused the same: {again:?}, {look:?}"
    );
    let said = crate::lines::said();
    let lines: Vec<&String> = said
        .iter()
        .filter(|line| line.contains("whether wren is a room beside this one couldn't be read"))
        .collect();
    assert_eq!(lines.len(), 1, "with no line more in the log: {lines:?}");
    tokio::time::pause();
    tokio::time::advance(Duration::from_secs(601)).await;
    tokio::time::resume();
    drop(tells_its_session(&asked, "wren").await);
    machine
        .stopped
        .store(true, std::sync::atomic::Ordering::Relaxed);
    let said = crate::lines::said();
    let last = said.iter().rev().find(|line| line.contains(unread));
    assert!(
        last.is_some_and(|line| line.ends_with("3 more unsaid since the last")),
        "ten minutes on it is said again, with how many went unsaid: {last:?}"
    );
}
