//! A sense newly taken of a change that nothing here sensed since a
//! receptor last said it, where the change holds what it held: the
//! sense is still told nothing until a receptor says the change
//! again, and is told then how it stands, by a saying that may wake
//! its cell, since a cell that parked meanwhile was told nothing to
//! go by. Where a lane says it again first, which wakes no cell, the
//! node's own word that says the same after it wakes the cell.

use super::machines::asked_by_its_link;
use super::*;

#[test]
fn a_change_said_again_as_it_was_is_told_to_the_sense_that_waited_on_its_reading() {
    let tray = tray();
    let change = format!("{TERN}/12");
    let said = || line(12, json!({"state": "open", "checks": "passing"}));
    tray.stand(&cells(&[("bbbbbb", cell("BBBBBB", &[&change]))]), 1_000);
    found(&tray, &[said()], 2);
    tray.stand(&BTreeMap::new(), 3_000);
    tray.stand(&one(&[&change]), 4_000);
    assert_eq!(
        read(&tray, 0)[0]["told"],
        json!([]),
        "what an earlier asker's reading held is told to no sense taken since"
    );
    let taken = tray.seq();
    assert_eq!(
        tray.moved_after("aaaaaa", 0).len(),
        0,
        "and a sense taken moved by no saying"
    );
    let again = found(&tray, &[said()], 60);
    assert_eq!(
        (again.same, again.moved),
        (1, 0),
        "its receptor's next line holds what the change held, so it is no change"
    );
    assert_eq!(
        again.fed,
        BTreeSet::from(["AAAAAA".to_owned()]),
        "and feeds the cell that waited on it"
    );
    let told = &read(&tray, taken)[0]["told"];
    assert_eq!(
        *told,
        json!([{
            "unit": change, "seq": tray.seq(), "at": "1970-01-01T00:01:00Z", "changed": [],
            "fields": {"state": "open", "checks": "passing"},
        }]),
        "the sense is told how the change stands as of that reading, with nothing marked \
         as changed"
    );
    let woken = tray.moved_after("aaaaaa", taken);
    assert_eq!(
        woken.iter().map(|moved| &moved.units).collect::<Vec<_>>(),
        [&vec![change.clone()]],
        "by a saying that may wake its cell, which was told nothing to go by as it parked"
    );
    let once_more = found(&tray, &[said()], 120);
    assert_eq!((once_more.same, once_more.fed.len()), (1, 0));
    assert_eq!(
        read(&tray, tray.seq()),
        [json!(null); 0],
        "and said once more it is a word to nobody"
    );
}

// A council's reading of the first fix: a lane's saying that says
// such a change again tells the sense that waited and wakes nobody,
// and the node's own word after it was then a word to nobody too.
#[tokio::test]
async fn a_change_a_lane_says_again_wakes_its_waiting_sense_by_the_nodes_word_after() {
    let dir = tempfile::tempdir().expect("a folder");
    let shared = asked_by_its_link(dir.path());
    let tray = &shared.sensing.tray;
    let change = format!("{TERN}/12");
    let said = || line(12, json!({"state": "open"}));
    tray.stand(&cells(&[("bbbbbb", cell("BBBBBB", &[&change]))]), 1_000);
    found(tray, &[said()], 2);
    tray.stand(&BTreeMap::new(), 3_000);
    tray.stand(&one(&[&change]), 4_000);
    let taken = tray.seq();
    let by_a_lane = shared.lanes_found("changes".to_owned(), vec![said()]).await;
    assert!(
        matches!(by_a_lane, Ok(Response::Found { same: 1, .. })),
        "the lane says the change as it was: {by_a_lane:?}"
    );
    assert_eq!(
        (
            read(tray, taken)[0]["told"][0]["unit"].clone(),
            tray.moved_after("aaaaaa", taken).len()
        ),
        (json!(change), 0),
        "the sense is told how the change stands, by a saying that wakes no cell"
    );
    found(tray, &[said()], 120);
    let woken = tray.moved_after("aaaaaa", taken);
    assert_eq!(
        woken.iter().map(|moved| &moved.units).collect::<Vec<_>>(),
        [&vec![change.clone()]],
        "and the node's own word that says the same wakes its cell"
    );
}
