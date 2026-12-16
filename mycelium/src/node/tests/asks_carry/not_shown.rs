//! A quest the unit a machine declares asks off it whose sessions
//! nothing shows to be its realm's work: the node that would tell
//! them judges each as it judges any carry it makes, so the whole
//! quest stays, each session told nothing and no carry kept.

use super::super::shown::{judged_in, stays};
use super::leaves::{NONE, asks_carried, harbour_has_another, skiff_left_by_its_unit};
use super::*;

// The term of 16 December 2026 (WCJQSG f6b8ce88): the unit that
// empties a machine a person works at took «its node lists it» for
// «it is work». Its ask is one more carry the node keeps and tells,
// so it passes the node's one judge of what leaves the machine: a
// quest whose README names another realm goes nowhere, one session
// refused refusing them all, and the day's record says why.
#[tokio::test]
async fn the_unit_a_machine_declares_takes_no_quest_not_shown_to_be_its_realms_work() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let quest = dir.path().join("places").join("quests").join(QUEST);
    fs::create_dir_all(&quest).expect("the quest's folder");
    fs::write(quest.join("README.md"), "---\nrealm: personal\n---\n").expect("its README");
    let (socket, _places, _held) = skiff_left_by_its_unit(dir.path(), &store, NONE).await;
    harbour_has_another(&store, &socket, json!({})).await;
    let answered = asks_carried(&socket, "tern").await;
    let refused = message(&answered).to_owned();
    assert!(
        [stays("HARBOR"), stays("HARBR2")].contains(&refused),
        "refused for a session of it, in the words any carry of one is: {answered}"
    );
    for address in ["HARBOR", "HARBR2"] {
        assert_eq!(
            held_in(&inboxes(&socket).join(address)),
            Vec::<Value>::new(),
            "{address} is told nothing"
        );
    }
    assert!(
        !socket.with_file_name("carries.jsonl").exists(),
        "and no carry of the quest is kept"
    );
    let judged = judged_in(&socket.with_file_name("leaves"));
    assert!(
        !judged.is_empty()
            && judged
                .iter()
                .all(|line| line[0] == "carry" && line[2] == "not-shown"),
        "the day's record says which road and why: {judged:?}"
    );
}
