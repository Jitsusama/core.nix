//! A carry a made machine's node carried on is told the machine that
//! made it with what it took, as that node's own timings say it, once
//! it has ended and before any look of the minute.

use super::*;

// Skiff, which kestrel made, carries its session to tern at a
// program's asking and the carry fails. What skiff's node tells of
// its carries then says what that one took: its timings keep the
// line, and no file of the quest need come home for kestrel to read
// it.
#[tokio::test]
async fn a_carry_that_ended_is_told_with_what_it_took_as_it_ends() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session(dir.path(), &store).await;
    let end = as_its_links_end(dir.path(), &machine);
    let told = answered(&end, Ok(asks("tern"))).await;
    // Stopped, so the carry it carries on fails, and is timed as it
    // ends.
    stops(&machine);
    assert!(
        matches!(told, Answer::Ok(Response::Carried(_))),
        "the control: its carry is told: {told:?}"
    );
    let took = || {
        let told = store.told_carries_of("skiff").unwrap_or_default();
        told.iter().find_map(|carry| carry.get("timed").cloned())
    };

    comes_of_looking("skiff's node tells what its carry took", || {
        took().is_some()
    })
    .await;

    let took = took().expect("what it took");
    let timings = dir.path().join("timings");
    let files = fs::read_dir(timings).into_iter().flatten().flatten();
    let kept: String = (files.filter_map(|file| fs::read_to_string(file.path()).ok())).collect();
    let line: Value = serde_json::from_str(kept.trim()).expect("the one line its timings keep");
    assert_eq!(
        (&took["ms"], &took["steps"], &took["failed"]),
        (&line["ms"], &line["steps"], &line["failed"]),
        "the carry's own time, steps and where it failed, as its line keeps them: {took}"
    );
    assert_eq!(
        took["asked"], line["sessions"][0]["asked"],
        "and when it was asked, to the instant its line says: {took}"
    );
    assert!(
        took["failed"].is_string(),
        "the control: a stopped node's carry failed: {line}"
    );
}
