//! A worker machine's own carry to ease its machine, held to what its
//! own disk says the machine beside would refuse the session's start
//! for: a quest that is a quest's id, that the worker machine shares
//! itself, and that its maker said the machine beside was given. What
//! can't be read refuses every machine, and is said to the log once
//! each time the fault comes. Its look goes by those words, and by
//! what the machine beside declares of its launcher, as the carry
//! does.

use super::super::worker::Holdings;
use super::super::worker::tests::{Client, presence};
use super::run_whole::QUEST;
use super::weighed::skiff_given_a_session;
use super::worker_machine_eases::{
    as_a_machine_beside, its_session_to_tern, nothing_told_or_kept, shares_its_quest,
    skiff_over_with_a_session_to_choose,
};
use super::*;

/// What a worker machine says of a session that says no quest by a
/// quest's id.
const NO_ID: &str = "skiff carries a seat to ease itself only by a hypha's id, and this one says \
                     none, so it is carried nowhere";

/// Skiff over with a session a look may choose
/// ([`skiff_over_with_a_session_to_choose`]), which then says it runs
/// `quest`, all else it said of itself the same.
async fn skiff_whose_session_says(
    dir: &Path,
    store: &Memory,
    quest: &'static str,
) -> (Shared<Memory>, Holdings, Client) {
    let (machine, holdings, session) = skiff_over_with_a_session_to_choose(dir, store).await;
    let left = jiff::Timestamp::now() - jiff::SignedDuration::from_mins(30);
    let session = tokio::task::spawn_blocking(move || {
        let mut session = session;
        let mut says = presence("01b2", "7WRKR1");
        says["fence"] = json!("none");
        says["screen"] = json!({"focused": false, "since": left.to_string()});
        says["driven"] = json!(false);
        says["leases"] = json!({"background": true});
        says["quest"] = json!(quest);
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
    (machine, holdings, session)
}

// The machine beside starts a session only of a quest its own record
// says it was given, and skiff's record of the machines beside names
// tern for a quest skiff only reaches too. So a quest skiff shares
// none of itself is carried nowhere, though kestrel said tern was
// given it: the session would end for a start tern refuses.
#[tokio::test]
async fn a_machines_carry_refuses_a_quest_the_worker_machine_shares_none_of_itself() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session(dir.path(), &store).await;
    assert_eq!(
        machine.carry_to_ease(&its_session_to_tern(), None).await,
        Err(format!(
            "skiff shares none of {QUEST} itself, so it carries no seat of it to ease itself"
        )),
        "a quest the machine only reaches is carried nowhere on its session's word"
    );
    assert!(
        nothing_told_or_kept(dir.path()),
        "and its session is told nothing, nor any carry kept"
    );
}

// A plain name that is no quest's id was never kept in any record,
// so no machine was given it. The refusal says that, lays nothing on
// the machine that made skiff, and holds none of the session's word.
#[tokio::test]
async fn a_machines_carry_refuses_a_plain_name_that_is_no_quests_id() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (machine, _holdings, _session) =
        skiff_whose_session_says(dir.path(), &store, "scratch").await;
    assert_eq!(
        machine.carry_to_ease(&its_session_to_tern(), None).await,
        Err(NO_ID.to_owned()),
        "a name no record holds is refused as that"
    );
    assert!(
        nothing_told_or_kept(dir.path()),
        "and its session is told nothing, nor any carry kept"
    );
}

// The look goes by the same word as the carry: a session that says
// no quest's id is left out of every machine, so the look chooses no
// carry its node then refuses, and none of what the session said is
// in its line.
#[tokio::test]
async fn a_machines_look_carries_a_session_that_says_no_quests_id_nowhere() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let said = "QEST-20261120-DOCK/../QEST-20261007-QUAY";
    let (machine, _holdings, _session) = skiff_whose_session_says(dir.path(), &store, said).await;
    let line = last_look_beside(&machine, &["heron"], as_a_machine_beside(dir.path())).await;
    let why = line["why"].as_str().unwrap_or_default();
    assert!(
        line["choice"] == "nothing" && why.contains(NO_ID) && !why.contains("QUAY"),
        "the look carries it nowhere, saying why in its own words: {line}"
    );
}

// The carry refuses a machine beside that doesn't say its launcher
// makes an arrival a session, before its session is told, and the
// look goes by the same word: with tern declaring no such thing it
// is left out, in the carry's own words, rather than chosen for a
// carry its node refuses each time it is asked.
#[tokio::test]
async fn a_machines_look_passes_over_a_machine_whose_launcher_takes_no_arrival() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (machine, _holdings, _session) =
        skiff_over_with_a_session_to_choose(dir.path(), &store).await;
    let beside = as_a_machine_beside(dir.path());
    let unsaid = |one: &mut facts::Machine| {
        beside(one);
        let declared = one.declared.as_mut().expect("it declares");
        declared.arrives_fenced = crate::declared::ArrivesFenced::No;
    };
    let line = last_look_beside(&machine, &[], unsaid).await;
    let why = line["why"].as_str().unwrap_or_default();
    let undeclared = "7WRKR1 isn't carried to tern: tern, a room beside this one, doesn't say \
                      that its launcher makes an arrival a session";
    assert!(
        line["choice"] == "nothing" && why.contains(undeclared),
        "a machine that takes no arrival is left out, saying why: {line}"
    );
    let line = last_look_beside(&machine, &[], beside).await;
    assert_eq!(
        (&line["choice"], &line["to"]),
        (&json!("carry"), &json!("tern")),
        "and chosen once it says it does: {line}"
    );
}

// What leaving such a machine out buys: the next machine is tried.
// Heron stands beside skiff as tern does and was given the session's
// quest too, and both say their launcher takes an arrival: the look
// chooses one of them. With that one saying no such thing, the other
// is chosen, and the first again once it says it does. Before the
// look left such a machine out it chose the first each time, so the
// session never reached the other for as long as the first stood so.
// The two are one machine, made once each minute and put under each
// name, alike to the byte until a look's dress has one say
// otherwise: measured apart, as they were until 10 December 2026,
// the free disk of whatever ran the test moved between the two
// measures on a busy machine, and the look took the roomier of the
// two.
#[tokio::test]
async fn a_machines_look_tries_the_next_machine_past_one_whose_launcher_takes_no_arrival() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (machine, _holdings, _session) =
        skiff_over_with_a_session_to_choose(dir.path(), &store).await;
    let state = dir.path().join("places").join("state");
    let mark = state.join("siblings").join("heron").join(QUEST);
    fs::create_dir_all(&mark).expect("the mark's folder");
    fs::write(mark.join("given"), "").expect("kestrel said heron was given the quest");
    let beside = as_a_machine_beside(dir.path());
    let line = last_look_beside(&machine, &["heron"], &beside).await;
    assert_eq!(line["choice"], "carry", "one of the two is chosen: {line}");
    let first = line["to"].as_str().expect("a machine").to_owned();
    let next = if first == "tern" { "heron" } else { "tern" };
    let first_unsaid = |one: &mut facts::Machine| {
        beside(one);
        if one.name == first {
            let declared = one.declared.as_mut().expect("it declares");
            declared.arrives_fenced = crate::declared::ArrivesFenced::No;
        }
    };
    let line = last_look_beside(&machine, &["heron"], first_unsaid).await;
    assert_eq!(
        (&line["choice"], line["to"].as_str()),
        (&json!("carry"), Some(next)),
        "{next} is chosen past {first}, which takes no arrival: {line}"
    );
    let line = last_look_beside(&machine, &["heron"], &beside).await;
    assert_eq!(
        (&line["choice"], line["to"].as_str()),
        (&json!("carry"), Some(first.as_str())),
        "and {first} again once it says it does, so what it declares moved the choice: {line}"
    );
}

// What its maker said fails closed in the look too: with the record
// marked as last kept with a fault, tern is left out though it was
// given the quest, in words that send the reader to this node's log.
#[tokio::test]
async fn a_machines_look_carries_nothing_where_what_its_maker_gave_cant_be_read() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (machine, _holdings, _session) =
        skiff_over_with_a_session_to_choose(dir.path(), &store).await;
    let state = dir.path().join("places").join("state");
    fs::write(state.join("siblings-unkept"), "").expect("the record is marked unkept");
    let line = last_look_beside(&machine, &[], as_a_machine_beside(dir.path())).await;
    let why = line["why"].as_str().unwrap_or_default();
    let unread = format!(
        "what the machine that made skiff said of the rooms beside it can't be read now, as \
         this node's log says why, so skiff carries none of {QUEST} there to ease itself"
    );
    assert!(
        line["choice"] == "nothing" && why.contains(&unread),
        "a record that can't be read gives no machine the quest: {line}"
    );
}

// The refusal sends its reader to the log, so the log holds the
// line each time the fault comes: once while it stands, however
// often the record is read, and again where it comes back after a
// read that went well. Said once a process, a second fault weeks on
// was refused with nothing near it in the log.
#[tokio::test]
async fn a_record_that_cant_be_read_is_said_once_each_time_the_fault_comes() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session(dir.path(), &store).await;
    shares_its_quest(dir.path());
    let mark = dir
        .path()
        .join("places")
        .join("state")
        .join("siblings-unkept");
    let said = || {
        let lines = crate::lines::said();
        let unread = "what the machine that made skiff said \"tern\" was given can't be read, \
                      so skiff carries no seat there to ease itself: ";
        lines.iter().filter(|line| line.contains(unread)).count()
    };
    let before = said();
    fs::write(&mark, "").expect("the record is marked unkept");
    for _ in 0..2 {
        assert!(
            machine.never_given(QUEST, "tern").is_some(),
            "unread, tern is refused"
        );
    }
    assert_eq!(said() - before, 1, "said once while the fault stands");
    fs::remove_file(&mark).expect("the record is kept whole again");
    assert_eq!(
        machine.never_given(QUEST, "tern"),
        None,
        "read again, tern was given the quest"
    );
    fs::write(&mark, "").expect("the record is marked unkept again");
    assert!(
        machine.never_given(QUEST, "tern").is_some(),
        "unread again, tern is refused"
    );
    assert_eq!(said() - before, 2, "and said again once the fault is back");
}
