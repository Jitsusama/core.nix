//! A lane held elsewhere that was told, and whose id a presence
//! under this node's own machine that names that machine came to go
//! by only after: while such a presence stands the store takes no
//! other machine's word of the id, and the look that finds it gone
//! knows anew each going it hid, to settle again. One told is not
//! among them, whatever its machine's node said of it and whether
//! it was told under the presence or before it stood.

use super::carried::{carried, heard, said};
use super::lost_asked::{
    gone_from_tern, handed_nothing, looks_until, names_skiff, skiff_linked, terns_end,
};
use super::told_lost::{booked, looks_in, runs_here, started, told_lost};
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

// Our council on that mend (000285, 11 December 2026): nothing
// held the wait. A lane left to be asked once more, a cell yet to
// be told of it, is told on nothing while no link reaches its
// machine: what was known of it is from before the presence, so
// the cell waits for the ask, and is told on its answer once a
// link comes.
#[tokio::test]
async fn a_second_cell_waits_for_a_link_to_be_asked_over_once_a_word_of_here_came_and_went() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    booked(dir.path(), "tern", "s1", &json!({"owner": "OAR002"}));
    let store = Memory::default();
    runs_here(&store, "OAR001");
    gone_from_tern(&store, ("0s01", "LANE01"), "s1");

    let skiff = started(dir.path(), &store);
    looks_in(&skiff, 0);
    let told = told_lost(&store);
    assert_eq!(told.len(), 1, "no link, it is told at once: {told:?}");

    names_skiff(&store, ("0s01", "LANE01"));
    runs_here(&store, "OAR002");
    looks_in(&skiff, 2);
    store.remove_presence("0s01", "skiff").expect("let go");
    for minutes in [3, 14] {
        looks_in(&skiff, minutes);
        let told = told_lost(&store);
        assert_eq!(
            told.len(),
            1,
            "{minutes} minutes on, no link to ask over, nobody more is told: {told:?}"
        );
    }

    let (mut lines, mut writing) = carried(&skiff, &terns_end()).await;
    looks_in(&skiff, 15);
    let asked = heard(&mut lines).await;
    assert_eq!(
        asked["asked"],
        json!({"Stands": {"sessions": ["0s01"]}}),
        "the first look with a link asks tern"
    );
    let ended = json!({"0s01": {"is": "ended", "since": "2026-12-10T07:00:00Z"}});
    let fresh = json!({"ask": asked["ask"], "reply": {"Ok": {"Stands": ended}}});
    said(&mut writing, &fresh).await;
    looks_until(&skiff, 16, || told_lost(&store).len() > 1).await;
    let told = told_lost(&store);
    assert!(
        told.iter()
            .any(|one| one.contains("as tern's node confirms")),
        "and the second cell is told on its answer: {told:?}"
    );
}

/// The log's lines of a lane that waits to be asked once more,
/// in the order they were said.
fn waits() -> Vec<String> {
    let of_it = |line: &String| line.contains("is yet to be asked once more");
    crate::lines::said().into_iter().filter(of_it).collect()
}

// Our councils on the lane asked once more (000285 and 000286, 11
// December 2026): the wait said nothing, so nothing in the log told
// where a second cell's finding was. The look that first finds it
// can't be asked says so, once, and why.
#[tokio::test]
async fn the_log_says_once_that_a_lane_waits_for_a_link_to_be_asked_over_once_more() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    booked(dir.path(), "tern", "t1", &json!({"owner": "OAR002"}));
    let store = Memory::default();
    runs_here(&store, "OAR001");
    gone_from_tern(&store, ("0t01", "LANE01"), "t1");

    let skiff = started(dir.path(), &store);
    looks_in(&skiff, 0);
    names_skiff(&store, ("0t01", "LANE01"));
    runs_here(&store, "OAR002");
    looks_in(&skiff, 2);
    assert_eq!(waits(), Vec::<String>::new(), "under the presence: nothing");
    store.remove_presence("0t01", "skiff").expect("let go");
    for minutes in [3, 4, 14] {
        looks_in(&skiff, minutes);
    }
    assert_eq!(
        waits(),
        [
            "tern's node is yet to be asked once more how the session 0t01 stands there, so \
             its lane, held t1, is told to nobody more until it is: no link reaches tern"
        ],
        "said by the first look that finds no way to ask, and by no later one"
    );
    let told = told_lost(&store);
    assert_eq!(told.len(), 1, "and nobody more is told: {told:?}");
}

// Our council on the waiting lane's line (000288, 11 December
// 2026): a name its machine would refuse the whole ask for was
// read after the link, so with no link at the first look the log
// said the lane waited for one, and nothing more once one came: a
// wait that never ends under a why that was cured. The name is
// read first.
#[tokio::test]
async fn a_lane_that_waits_under_a_name_too_long_to_ask_of_says_that_and_no_other_why() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    booked(dir.path(), "tern", "z1", &json!({"owner": "OAR002"}));
    let store = Memory::default();
    runs_here(&store, "OAR001");
    let long = "0z".repeat(65);
    gone_from_tern(&store, (&long, "LANE01"), "z1");

    let skiff = started(dir.path(), &store);
    looks_in(&skiff, 0);
    names_skiff(&store, (&long, "LANE01"));
    runs_here(&store, "OAR002");
    looks_in(&skiff, 2);
    store.remove_presence(&long, "skiff").expect("let go");
    for minutes in [3, 4] {
        looks_in(&skiff, minutes);
    }
    assert_eq!(
        waits(),
        [format!(
            "tern's node is yet to be asked once more how the session {long} stands there, \
             so its lane, held z1, is told to nobody more until it is: an ask names no id \
             as long as its session's, so none is put"
        )],
        "no link reaches tern either, and the why that lasts is the one said"
    );
    let told = told_lost(&store);
    assert_eq!(told.len(), 1, "and nobody more is told: {told:?}");
}

// Our council on the mend of the look's two races (000286, 11
// December 2026): a lane asked once more whose ask couldn't be put
// was told to the second cell as one whose node couldn't be asked,
// on no word since the presence. It waits for another link, the
// log saying so once: neither a later look nor a presence that
// comes and goes again puts the ask over the link that carried
// none, and the first look with another asks over that.
#[tokio::test]
async fn a_second_cell_waits_for_another_link_where_the_ask_over_could_not_be_put() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    booked(dir.path(), "tern", "x1", &json!({"owner": "OAR002"}));
    let store = Memory::default();
    runs_here(&store, "OAR001");
    gone_from_tern(&store, ("0x01", "LANE01"), "x1");

    let older = json!({"Carry": {"machine": "tern", "reopens": true}});
    let (skiff, (mut older_lines, _older)) = skiff_linked(dir.path(), &store, &older).await;
    looks_until(&skiff, 1, || !told_lost(&store).is_empty()).await;
    names_skiff(&store, ("0x01", "LANE01"));
    runs_here(&store, "OAR002");
    looks_in(&skiff, 2);
    store.remove_presence("0x01", "skiff").expect("let go");
    looks_until(&skiff, 3, || !waits().is_empty()).await;
    // An older end is handed no ask whatever the node puts, since
    // this machine refuses the ask over it itself: each wait below
    // lets what an ask came back with be read by the look after,
    // and what holds the pace is the count of the log's lines.
    for minutes in [4, 5] {
        looks_in(&skiff, minutes);
        assert!(
            handed_nothing(&mut older_lines).await,
            "{minutes} minutes on: an older end is handed no ask"
        );
    }
    names_skiff(&store, ("0x01", "LANE01"));
    looks_in(&skiff, 6);
    store.remove_presence("0x01", "skiff").expect("let go");
    for minutes in [7, 8] {
        looks_in(&skiff, minutes);
        assert!(
            handed_nothing(&mut older_lines).await,
            "{minutes} minutes on, a presence come and gone: nor then"
        );
    }
    let silences = |line: &String| line.contains("said nothing of how the sessions of");
    assert_eq!(
        crate::lines::said().into_iter().filter(silences).count(),
        1,
        "the first ask's silence is said, and that of the ask once more in no such line"
    );
    assert_eq!(
        waits(),
        [
            "tern's node is yet to be asked once more how the session 0x01 stands there, so \
             its lane, held x1, is told to nobody more until it is, over a link that comes \
             after its ask couldn't be put: tern's link here is too old to carry an ask \
             how sessions stand"
        ],
        "the log says once that it waits, and for what: no ask was put over the same link"
    );
    let told = told_lost(&store);
    assert_eq!(told.len(), 1, "nobody is told on no word of it: {told:?}");

    let (mut lines, mut writing) = carried(&skiff, &terns_end()).await;
    looks_in(&skiff, 9);
    let asked = heard(&mut lines).await;
    assert_eq!(
        asked["asked"],
        json!({"Stands": {"sessions": ["0x01"]}}),
        "the first look with another link asks over it"
    );
    let ended = json!({"0x01": {"is": "ended", "since": "2026-12-10T07:00:00Z"}});
    let fresh = json!({"ask": asked["ask"], "reply": {"Ok": {"Stands": ended}}});
    said(&mut writing, &fresh).await;
    looks_until(&skiff, 10, || told_lost(&store).len() > 1).await;
    let told = told_lost(&store);
    assert!(
        told.iter()
            .any(|one| one.contains("as tern's node confirms")),
        "and the second cell is told on its answer: {told:?}"
    );
}
