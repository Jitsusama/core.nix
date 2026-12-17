//! A lane held on another machine whose node couldn't say yet how
//! its session stands. That node says `ended` of an end only ten
//! minutes after its own look first saw it, and the node that asks
//! counts its ten minutes from when the lane's presence went, which
//! is sooner: the one ask landed before the other node had settled
//! and was answered `unknown`. Such a lane is asked of once more a
//! settle on and told on that answer, whatever it is, and never a
//! third time.

use super::super::carried::{heard, said};
use super::super::lost_asked::{
    asked_once_more, gone_from_tern, handed_nothing, looks_until, skiff_linked, terns_end,
};
use super::super::told_lost::{booked, looks_in, runs_here, told_lost};
use super::super::*;

/// When tern's node says it first saw each session below ended.
const SINCE: &str = "2026-12-10T07:00:00Z";

/// The answer to `asked`, what a link was handed, that says each
/// session stands as `stands` says.
fn answer(asked: &Value, stands: &Value) -> Value {
    json!({"ask": asked["ask"], "reply": {"Ok": {"Stands": stands}}})
}

/// The log's lines that say a lane waits to be asked of once more.
fn waits() -> Vec<String> {
    crate::lines::said()
        .into_iter()
        .filter(|line| line.contains("is asked of once more"))
        .collect()
}

// A node sees an end later than the session's last line: two
// minutes twenty later, of one cell on a worker machine. A cell that
// quits well is so asked of a minute or two before its node has
// settled the end, and an `unknown` told then says to its starter
// that a lane ended with no end asked.
#[tokio::test]
async fn a_lane_its_machine_cant_say_of_yet_is_asked_once_more_a_settle_on_and_no_third_time() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    booked(dir.path(), "tern", "u1", &json!({}));
    let store = Memory::default();
    runs_here(&store, "OAR001");
    gone_from_tern(&store, ("0u01", "LANE01"), "u1");

    let (skiff, (mut lines, mut writing)) = skiff_linked(dir.path(), &store, &terns_end()).await;
    let asked = heard(&mut lines).await;
    let unknown = json!({"0u01": {"is": "unknown"}});
    said(&mut writing, &answer(&asked, &unknown)).await;
    looks_until(&skiff, 1, || waits().len() == 1).await;
    looks_in(&skiff, 5);
    assert_eq!(
        told_lost(&store),
        Vec::<String>::new(),
        "nobody is told on that answer, nor before a settle has passed"
    );
    assert!(
        handed_nothing(&mut lines).await,
        "and tern is asked nothing more meanwhile"
    );
    let said_waits = waits();
    assert!(
        said_waits[0].starts_with(
            "tern's node couldn't say how the session 0u01 stands there, as a node can't of an \
             end it saw less than ten minutes ago, so its lane, held u1, is asked of once more"
        ),
        "the log says why it waits: {said_waits:?}"
    );

    looks_in(&skiff, 12);
    let again = heard(&mut lines).await;
    assert_eq!(
        again["asked"],
        json!({"Stands": {"sessions": ["0u01"]}}),
        "a settle on, tern is asked of it once more"
    );
    let ended = json!({"0u01": {"is": "ended", "since": SINCE, "how": "exited", "code": 0}});
    said(&mut writing, &answer(&again, &ended)).await;
    let hushed = || {
        (crate::lines::said().iter())
            .any(|line| line.contains("the session 0u01 ended there as its program exited 0"))
    };
    looks_until(&skiff, 12, hushed).await;
    looks_in(&skiff, 30);
    assert_eq!(
        told_lost(&store),
        Vec::<String>::new(),
        "it ended well, so nobody is told"
    );
    assert!(
        handed_nothing(&mut lines).await,
        "and tern is asked no third time"
    );
    assert_eq!(waits().len(), 1, "the log said once that it waited");
}

// What comes back the second time is told, whatever it is: a node
// that still can't say is told as one that couldn't, and an end it
// confirms by then as a loss confirmed. Neither is asked of again.
#[tokio::test]
async fn a_lane_asked_once_more_is_told_on_that_answer_whatever_it_is() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    booked(dir.path(), "tern", "u2", &json!({}));
    booked(dir.path(), "tern", "u3", &json!({}));
    let store = Memory::default();
    runs_here(&store, "OAR001");
    gone_from_tern(&store, ("0u02", "LANE02"), "u2");
    gone_from_tern(&store, ("0u03", "LANE03"), "u3");

    let (skiff, (mut lines, mut writing)) = skiff_linked(dir.path(), &store, &terns_end()).await;
    let asked = heard(&mut lines).await;
    let unknown = json!({"0u02": {"is": "unknown"}, "0u03": {"is": "unknown"}});
    said(&mut writing, &answer(&asked, &unknown)).await;
    let again = asked_once_more(&skiff, &mut lines).await;
    assert_eq!(
        told_lost(&store),
        Vec::<String>::new(),
        "nobody is told before the second answer"
    );
    assert_eq!(
        again["asked"],
        json!({"Stands": {"sessions": ["0u02", "0u03"]}}),
        "tern is asked of both once more, in one ask"
    );
    let stands = json!({"0u02": {"is": "unknown"},
                        "0u03": {"is": "ended", "since": SINCE, "how": "killed"}});
    said(&mut writing, &answer(&again, &stands)).await;
    looks_until(&skiff, 12, || !told_lost(&store).is_empty()).await;
    looks_in(&skiff, 30);
    let told = told_lost(&store);
    assert_eq!(told.len(), 1, "one finding lists the two, once: {told:?}");
    let listed = |address: &str| {
        let opens = format!("- {address} on ");
        (told[0].lines().find(|line| line.starts_with(&opens)))
            .unwrap_or_else(|| panic!("{address} is listed: {told:?}"))
            .to_owned()
    };
    assert!(
        listed("LANE02").contains("couldn't say (`unknown`)"),
        "the one tern still can't say of is told so: {told:?}"
    );
    assert!(
        listed("LANE03").contains("it ended, as tern's node confirms"),
        "and the one it says ended by then as a loss it confirms: {told:?}"
    );
    assert!(
        handed_nothing(&mut lines).await,
        "and tern is asked of neither a third time"
    );
}
