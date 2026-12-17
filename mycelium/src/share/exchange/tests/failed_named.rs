//! A look's or a take's failure said with what it failed at, and
//! the line of a file withheld for its size naming each file a done
//! file may name.

use super::*;

#[test]
fn a_look_that_fails_at_a_quest_says_which_quest() {
    let skiff = Machine::new("skiff");
    let notes = with_notes(&skiff, QUEST);
    skiff.places.give("tern", QUEST).expect("given to read");
    let mut near = skiff.exchange(&Machine::new("tern")).for_worker();
    near.watch.hear_anything();
    near.look()
        .expect("a look stands while the notes are a folder");

    // A file where a folder named for sharing was fails a look for
    // any account.
    fs::remove_dir(&notes).expect("removed");
    fs::write(&notes, "no folder\n").expect("written");
    near.watch.hear_anything();
    let failed = near.look();
    fs::remove_file(&notes).expect("removed");
    fs::create_dir(&notes).expect("a folder again");

    let failed = failed.expect_err("the look fails at the quest");
    let said = failed.to_string();
    assert!(
        said.starts_with(&format!("looking at {QUEST}: ")),
        "the failure names the quest the look failed at: {said}"
    );
    assert_eq!(
        failed.kind(),
        io::ErrorKind::NotADirectory,
        "and is of the kind it was: {said}"
    );
}

#[test]
fn a_file_the_system_refuses_to_take_is_said_with_its_name_and_quest() {
    let (skiff, tern, mut near, mut far) = given_to_a_worker(false);
    talk(&mut near, &mut far);
    // A file where the record's folder of attachments would be: none
    // can be written under it, by any account.
    let attachments = skiff.places.quests.join(QUEST).join("attachments");
    assert!(!attachments.exists(), "skiff holds no attachments yet");
    fs::write(&attachments, "no folder\n").expect("written");

    let before = crate::lines::said().len();
    tern.write("attachments/new.md", "a line\n");
    let mut said = talk_unheard(&mut far, &mut near);
    let failed = |line: &&String| line.starts_with("sharing quests with tern: ");
    said.extend(
        crate::lines::said()
            .iter()
            .skip(before)
            .filter(failed)
            .cloned(),
    );

    let named = format!("taking record/attachments/new.md of {QUEST}: ");
    assert!(
        said.iter().any(|line| line.contains(&named)),
        "the failure names the file and its quest: {said:?}"
    );
}

#[test]
fn a_file_withheld_for_its_size_is_said_with_each_file_a_done_file_may_name() {
    let (skiff, mut near) = read_by_tern(&[("big.tar", WORKER_LARGEST + 1)]);
    holds_said(&mut near);
    let before = crate::lines::said().len();
    skiff
        .places
        .give_to_write("tern", QUEST)
        .expect("given to write");
    holds_said(&mut near);
    let withheld = |line: &&String| line.contains("big.tar") && line.contains("(withheld)");
    let said: Vec<String> = crate::lines::said()
        .iter()
        .skip(before)
        .filter(withheld)
        .cloned()
        .collect();
    assert_eq!(
        said.len(),
        1,
        "the log says once what is withheld for its size: {said:?}"
    );
    assert!(
        said.iter().all(|line| line.contains(
            "names as its session's file, its scratch's archive or a tree's bundle or patch"
        )),
        "naming each file a done file may name beside it: {said:?}"
    );
}
