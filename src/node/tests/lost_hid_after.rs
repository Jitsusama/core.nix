//! A lane held elsewhere that was told, and whose id a presence
//! under this node's own machine that names that machine came to go
//! by only after: while such a presence stands the store takes no
//! other machine's word of the id, and the look that finds it gone
//! knows anew each going it hid, to settle again. One told is not
//! among them, whatever its machine's node said of it and whether
//! it was told under the presence or before it stood.

use super::carried::{heard, said};
use super::lost_asked::{
    gone_from_tern, handed_nothing, looks_until, names_skiff, skiff_linked, terns_end,
};
use super::told_lost::{booked, looks_in, runs_here, told_lost};
use super::*;

// Our councils on the goings such a presence hides (000276 and
// 000278, 10 December 2026): a going was kept as told only where
// its machine's node said it ended and it was passed on at a look
// that saw the presence stand. One told on no such word, with no
// such presence standing, was hid as any when one came to stand
// and known anew when it went: its clock began again, and past the
// day a telling is kept tern was asked again, to tell the same
// cell of the same loss a second time.
#[tokio::test]
async fn a_lane_told_on_no_answer_is_asked_of_no_more_though_a_word_of_here_came_and_went() {
    const DAY: i64 = 24 * 60;
    let dir = tempfile::tempdir().expect("a temporary folder");
    booked(dir.path(), "tern", "q1", &json!({}));
    let store = Memory::default();
    runs_here(&store, "OAR001");
    gone_from_tern(&store, ("0q01", "LANE01"), "q1");

    let (skiff, (mut lines, mut writing)) = skiff_linked(dir.path(), &store, &terns_end()).await;
    let asked = heard(&mut lines).await;
    let busy = json!({"ask": asked["ask"], "reply": {"Err": "tern is busy"}});
    said(&mut writing, &busy).await;
    looks_until(&skiff, 1, || !told_lost(&store).is_empty()).await;
    let told = told_lost(&store);
    assert!(
        told[0].contains("its node, asked how its session stands, gave no answer"),
        "told as before it was asked, saying so: {told:?}"
    );

    // Told, a word of here comes to go by its id, stands a while
    // and goes.
    names_skiff(&store, ("0q01", "LANE01"));
    looks_in(&skiff, 60);
    assert!(
        handed_nothing(&mut lines).await,
        "told, it is asked of no more"
    );
    store.remove_presence("0q01", "skiff").expect("let go");
    // The look that finds the word gone, one past a settle from it,
    // one past the day the telling is kept, and one inside a day of
    // the word's going.
    for minutes in [120, 131, DAY + 10, DAY + 119] {
        looks_in(&skiff, minutes);
        assert!(
            handed_nothing(&mut lines).await,
            "{minutes} minutes on, tern is asked nothing more"
        );
    }
    let told = told_lost(&store);
    assert_eq!(told.len(), 1, "and its starter was told once: {told:?}");
}

// Our councils on that mend (000283 and 000284, 11 December 2026):
// the mark is kept by going and a telling by cell. A lane told to
// one cell, on a word that confirms no end, was hushed at the first
// look under such a presence, and with its clock kept the hush was
// never let go: a second cell was told nothing. Nor may it be told
// on that word once the presence goes: while it stood no word of
// the session could land here, so the session may run again. It
// is left out, asked nothing and told to nobody, while the
// presence stands, and asked of once more when it has gone: the
// second cell is told on that answer, and the first nothing more.
#[tokio::test]
async fn a_second_cell_is_told_on_a_fresh_answer_once_a_word_of_here_came_and_went() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    booked(dir.path(), "tern", "r1", &json!({"owner": "OAR002"}));
    let store = Memory::default();
    runs_here(&store, "OAR001");
    gone_from_tern(&store, ("0r01", "LANE01"), "r1");

    let (skiff, (mut lines, mut writing)) = skiff_linked(dir.path(), &store, &terns_end()).await;
    let asked = heard(&mut lines).await;
    let busy = json!({"ask": asked["ask"], "reply": {"Err": "tern is busy"}});
    said(&mut writing, &busy).await;
    looks_until(&skiff, 1, || !told_lost(&store).is_empty()).await;

    names_skiff(&store, ("0r01", "LANE01"));
    runs_here(&store, "OAR002");
    looks_in(&skiff, 2);
    let told = told_lost(&store);
    assert_eq!(
        told.len(),
        1,
        "under the word nobody more is told: {told:?}"
    );
    let hushed = "didn't say the session 0r01 ended there";
    let said_so = crate::lines::said();
    assert!(
        !said_so.iter().any(|line| line.contains(hushed)),
        "nor does the log say a lane a cell was told of is told to nobody: {said_so:?}"
    );
    assert!(
        handed_nothing(&mut lines).await,
        "and tern is asked nothing while the word stands"
    );

    store.remove_presence("0r01", "skiff").expect("let go");
    looks_in(&skiff, 3);
    let again = heard(&mut lines).await;
    assert_eq!(
        again["asked"],
        json!({"Stands": {"sessions": ["0r01"]}}),
        "the look that finds the word gone asks tern once more"
    );
    let told = told_lost(&store);
    assert_eq!(told.len(), 1, "and tells on nothing from before: {told:?}");
    let ended = json!({"0r01": {"is": "ended", "since": "2026-12-10T07:00:00Z"}});
    let fresh = json!({"ask": again["ask"], "reply": {"Ok": {"Stands": ended}}});
    said(&mut writing, &fresh).await;
    looks_until(&skiff, 4, || told_lost(&store).len() > 1).await;
    looks_in(&skiff, 5);

    let told = told_lost(&store);
    assert_eq!(told.len(), 2, "the second cell is told: {told:?}");
    assert!(
        told.iter()
            .any(|one| one.contains("as tern's node confirms")),
        "on the fresh answer: {told:?}"
    );
    let said_so = crate::lines::said();
    for cell in ["OAR001", "OAR002"] {
        let line = format!("told {cell} of 1 lanes");
        let times = said_so.iter().filter(|said| said.contains(&line)).count();
        assert_eq!(times, 1, "{cell} is told once: {said_so:?}");
    }
    assert!(
        handed_nothing(&mut lines).await,
        "and tern is asked nothing more"
    );
}
