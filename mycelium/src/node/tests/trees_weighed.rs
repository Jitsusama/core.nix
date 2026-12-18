//! The tests of what an agents' machine's log says of a quest's own trees
//! its bound weighed as any start: how often, of how many quests, and how
//! the hold in a quest's way is said.

use super::trees_laid::{
    OTHERS, QUEST, a_machine_filled_holding, runs_the_trees_of, said_weighed, trees_relayed,
};
use super::*;

/// How many lines of the log say trees tern relayed were weighed as
/// any start for a reason opening `why`.
fn weighed_said(why: &str) -> usize {
    let cause = format!("that tern relayed are weighed as any start: {why}");
    (crate::lines::said().iter())
        .filter(|said| said.contains(&cause))
        .count()
}

// What our council (000226) and the node owner found: the line was
// said for every ask, so a machine relaying could fill the room's
// log an ask at a time. The log says it once an hour for each quest
// and cause, and the next line says how many went unsaid.
#[tokio::test(start_paused = true)]
async fn a_machine_says_what_kept_a_quests_trees_inside_its_count_once_an_hour() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (link, fenced) = a_machine_filled_holding(dir.path());
    runs_the_trees_of(&link, "hharbor", QUEST);
    for _ in 0..3 {
        let refused = trees_relayed(&link, dir.path(), &fenced, QUEST).await;
        assert!(refused.is_err(), "each is weighed as any start");
    }
    assert_eq!(
        weighed_said("hold "),
        1,
        "three asks inside the hour are said once: {:?}",
        crate::lines::said()
    );
    tokio::time::advance(Duration::from_secs(60 * 60)).await;
    let refused = trees_relayed(&link, dir.path(), &fenced, QUEST).await;
    let unsaid = "hold \"hharbor\" runs an arrival of its trees already; said once an hour \
                  for each hypha and cause, 2 more unsaid since the last";
    assert!(
        refused.is_err() && weighed_said("hold ") == 2 && said_weighed(QUEST, unsaid),
        "the hour on it is said again, with how many went unsaid: {:?}",
        crate::lines::said()
    );
}

// The same finding: the pace keeps a time for each quest and cause,
// and a machine relaying chooses the quests. It keeps 512 at most:
// past them nothing more is said until an hour ran off one.
#[tokio::test(start_paused = true)]
async fn a_machine_says_what_kept_trees_inside_its_count_of_512_quests_at_most() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (link, fenced) = a_machine_filled_holding(dir.path());
    for (at, quest) in OTHERS.iter().enumerate() {
        runs_the_trees_of(&link, &format!("hwharf{at}"), quest);
    }
    for at in 0..514 {
        let quest = format!("QEST-20261107-Q{at:05}");
        let refused = trees_relayed(&link, dir.path(), &fenced, &quest).await;
        assert!(refused.is_err(), "each is weighed as any start");
    }
    assert_eq!(weighed_said("4 trees' arrivals run here"), 512);
    tokio::time::advance(Duration::from_secs(60 * 60)).await;
    let refused = trees_relayed(&link, dir.path(), &fenced, "QEST-20261107-Q00513").await;
    assert!(
        refused.is_err() && weighed_said("4 trees' arrivals run here") == 513,
        "once an hour ran off those kept, the next is said"
    );
}

// The same finding: a hold's id is read off its record, which
// holds it to no shape, so the line says it quoted as well as
// escaped, and where it ends is plain.
#[tokio::test]
async fn a_machine_says_the_hold_in_a_quests_way_quoted() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (link, fenced) = a_machine_filled_holding(dir.path());
    runs_the_trees_of(&link, "har\" bor", QUEST);
    let refused = trees_relayed(&link, dir.path(), &fenced, QUEST).await;
    assert!(
        refused.is_err()
            && said_weighed(QUEST, "hold \"har\\\" bor\" runs an arrival of its trees"),
        "the log quotes the hold's id: {refused:?}, {:?}",
        crate::lines::said()
    );
}
