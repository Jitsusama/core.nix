//! A return is noted ahead of the word its node leaves.
//!
//! Once the word stands the session's own holder may have it run
//! again, and a carry asked of it then must find that return
//! counted. The record of carries is the first thing the node reads
//! as it turns to leave the word, so the case stands a pipe where
//! the record is: the node waits at it, no word left yet, until the
//! case has read the count and hands it the record.

use std::io::Write as _;

use super::*;

// Two returns are noted and a third carry fails. As the node opens
// its record to leave the word, the return is counted already: the
// third is noted, so a carry asked then would wait, and no word is
// left yet.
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
    let stood = std::thread::spawn({
        let skiff = skiff.clone();
        move || {
            // Opened only once the node has opened it to read.
            let mut handed =
                (fs::File::options().write(true).open(&pipe)).expect("the node opens its record");
            let worded = word_left(&skiff, "s-harbour").is_some();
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
            (worded, counted)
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
    assert_eq!(
        stood.join().expect("the look ends"),
        (false, true),
        "no word is left yet, and the third return is counted"
    );
}
