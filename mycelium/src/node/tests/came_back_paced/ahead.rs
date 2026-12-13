//! A return is noted ahead of the word its node leaves.
//!
//! Once the word stands the session's own holder may have it run
//! again, and a carry asked of it then must find that return
//! counted. What the node does of a failed carry once its failure
//! is kept (`back_failed`) reads the record of carries before it
//! says any word, and nowhere earlier. So the case keeps the
//! failure by hand, stands a pipe where the record is, and has the
//! node do the rest: it waits at the pipe, with no word said yet,
//! until the case has read the count and hands it the record. A
//! `back_failed` that came to read the record earlier than that
//! would fail this though its note were still ahead of its word.
//! The pipe is made by the `mkfifo` program, so the case fails
//! where none is found.

use std::io::Write as _;

use super::*;

// Two returns are noted and a third carry fails. As the node opens
// its record, which it does before it says any word, the return is
// counted already: the third is noted, so a carry asked then would
// wait. A node that never opens its record there fails this once
// the case's patience is out.
#[tokio::test]
async fn a_return_is_noted_before_its_word_is_left() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, session) = keeping_no_carry(carried_on(dir.path(), "KESTRL"));
    let _join = joined(dir.path(), "5e551011");
    vouches(&mut skiff, AGENT);
    comes_back_from_a_carry(&skiff, &session, 50).await;
    comes_back_from_a_carry(&skiff, &session, 40).await;
    let began = leaves_for_a_carry(&skiff, 30);
    let failed = ("push", WHY);
    let kept = skiff.keep_failed(std::slice::from_ref(&session), "tern", began, failed, None);
    let record = skiff.carries.clone();
    let pipe = dir.path().join("carries.pipe");
    let made = std::process::Command::new("mkfifo")
        .arg(&pipe)
        .status()
        .expect("mkfifo runs");
    assert!(made.success(), "the pipe is made");
    skiff.carries.clone_from(&pipe);
    let (says, said) = std::sync::mpsc::channel();
    std::thread::spawn({
        let skiff = skiff.clone();
        move || {
            // Opened only once the node has opened it to read.
            let mut handed =
                (fs::File::options().write(true).open(&pipe)).expect("the node opens its record");
            let now = jiff::Timestamp::now();
            let counted = skiff.carry_returns.again("s-harbour", now).is_some();
            let kept = fs::read(&record).expect("its record reads");
            handed.write_all(&kept).expect("it is handed its record");
            // The record stands at that name before the node reads
            // on, so each read after this one finds it.
            fs::rename(&record, &pipe).expect("its record stands there");
            drop(handed);
            // Its own holder takes it back.
            present(&skiff, "s-harbour", "HARBOR");
            says.send(counted).expect("the case still waits for it");
        }
    });
    let here = FailedHere {
        kept,
        ..FailedHere::default()
    };
    let left = [("s-harbour", "HARBOR")];
    let failing = skiff.back_failed(&left, (QUEST, "tern"), began, failed, here);
    tokio::time::timeout(PATIENCE, Box::pin(failing))
        .await
        .expect("it ends once the session runs here again");
    let counted = said
        .recv_timeout(PATIENCE)
        .expect("the node opened its record as it turned to the failed carry");
    assert!(
        counted,
        "the third return is counted as the node opens its record, ahead of any word"
    );
}
