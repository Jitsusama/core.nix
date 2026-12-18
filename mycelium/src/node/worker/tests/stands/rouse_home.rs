//! A worker machine's parked session woken for what one at home is
//! woken for: a line that goes wider than the session's own address.
//! A pivot that reaches it wakes it, as its sender would at home; a
//! question to a named group it is in wakes it not, whoever it says
//! leads it; what wakes none there wakes none here, and the six a
//! minute pace however many a line reaches.

use std::fs;
use std::time::Duration;

use serde_json::{Value, json};

use super::super::{presence, reads};
use super::connects;
use super::kept::rests;
use super::rouse::{hold_of, lands, line, looked, more_parked, timed, woken_for};
use crate::node::Shared;
use crate::node::worker::Holdings;
use crate::store::memory::Memory;

/// The group session 05f6 says it is in, the one above it, and one
/// below it.
const ITS: &str = "#quest/kp0l6a/3ff1ki";
const ABOVE: &str = "#quest/kp0l6a";
const BELOW: &str = "#quest/kp0l6a/3ff1ki/below";

/// Has session 05f6, which goes by 3WRKR5 and says it is in
/// [`ITS`] and, where one is given, that `leader` leads it, park in
/// hold 5e551011 and its node keep it, the look that asks ended.
async fn parks_led(shared: &Shared<Memory>, holdings: &Holdings, leader: Option<&str>) {
    let (hold, ..) = hold_of(shared);
    rests(&hold, false);
    let parking = connects(shared, holdings, Some(500));
    let mut said = presence("05f6", "3WRKR5");
    said["state"] = json!("parked");
    said["groups"] = json!([ITS]);
    if let Some(leader) = leader {
        said["orchestratedBy"] = json!(leader);
    }
    let answer = parking.be(said);
    assert!(answer.is_ok(), "it is present, parked: {answer:?}");
    rests(&hold, true);
    parking.leave();
    looked(shared).await;
}

/// Has session 05f6 park so, saying of no session that it leads it.
async fn parks_grouped(shared: &Shared<Memory>, holdings: &Holdings) {
    parks_led(shared, holdings, None).await;
}

/// Skiff as a worker whose session 05f6 parked, in [`ITS`] and led as
/// [`parks_led`] has it say, and is kept by its node, as the node's
/// last judgement of its sessions read.
async fn led_worker_machine(
    dir: &std::path::Path,
    leader: Option<&str>,
) -> (Shared<Memory>, Holdings) {
    let shared = reads::worker_machine(dir, None);
    let holdings = Holdings::default();
    parks_led(&shared, &holdings, leader).await;
    shared.read_sessions();
    (shared, holdings)
}

/// Such a worker whose session 05f6 says of no session that it leads it.
async fn grouped_worker_machine(dir: &std::path::Path) -> (Shared<Memory>, Holdings) {
    led_worker_machine(dir, None).await
}

/// Lands each of `quiet` on the machine, and holds that none woke session
/// 05f6.
async fn wakes_none(shared: &Shared<Memory>, quiet: &[Value]) {
    let (_, wake, _) = hold_of(shared);
    for said in quiet {
        lands(shared, said).await;
        shared.read_sessions();
        assert!(!wake.exists(), "{said} woke the seat");
    }
}

/// Lands a question 7WRKR1 puts to session 05f6's own address,
/// `after` the lines before it, and holds that it woke that
/// session: the last step of a case whose other lines wake none,
/// so that it passes only on a session a line can wake.
async fn named_wakes(shared: &Shared<Memory>, after: i64) {
    let (_, wake, _) = hold_of(shared);
    let asked = lands(shared, &line(after, "@3WRKR5", "question")).await;
    assert_eq!(
        woken_for(&wake),
        Some(asked),
        "a question put to its own address"
    );
}

// What gives no turn at home gives none on a worker, though the line goes
// to a group the session is in or to every session: a question or a hold to
// every session, a hold to its group, and news or a finding to either,
// though the session says their sender leads it.
#[tokio::test]
async fn a_line_to_a_parked_sessions_group_that_gives_no_turn_at_home_wakes_it_not() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _holdings) = led_worker_machine(dir.path(), Some("7WRKR1")).await;
    let quiet = [
        line(1, "#all", "question"),
        line(2, "#all", "hold"),
        line(3, ITS, "hold"),
        line(4, ITS, "fyi"),
        line(5, ITS, "finding"),
        line(6, "#all", "fyi"),
        line(7, "#all", "finding"),
    ];
    wakes_none(&shared, &quiet).await;
    named_wakes(&shared, 8).await;
}

// A pivot or a question that reaches no group the session is in wakes none:
// one to another group, to a group below its own, to a group whose name its
// own only opens with, and a pivot to another session. Their sender leads
// the session here too.
#[tokio::test]
async fn a_pivot_or_question_to_a_group_a_parked_session_is_not_in_wakes_it_not() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _holdings) = led_worker_machine(dir.path(), Some("7WRKR1")).await;
    let quiet = [
        line(1, "#quest/other", "pivot"),
        line(2, "#quest/other", "question"),
        line(3, BELOW, "pivot"),
        line(4, BELOW, "question"),
        line(5, "#quest/kp0l6a/3ff", "pivot"),
        line(6, "#quest/kp0l6a/3ff", "question"),
        line(7, "@OTHER1", "pivot"),
    ];
    wakes_none(&shared, &quiet).await;
    named_wakes(&shared, 8).await;
}

// And none it sent itself, wherever it went, though it says it
// leads itself. No line but its own comes from its leader then, so
// what ends the case shows only that a line can wake the session.
#[tokio::test]
async fn a_pivot_or_question_a_parked_session_sent_itself_wakes_it_not() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _holdings) = led_worker_machine(dir.path(), Some("3WRKR5")).await;
    let its_own = |after: i64, to: &str, intent: &str| {
        let mut said = line(after, to, intent);
        said["from"] = json!("3WRKR5");
        said
    };
    let quiet = [
        its_own(1, "#all", "pivot"),
        its_own(2, ITS, "pivot"),
        its_own(3, ITS, "question"),
        its_own(4, ABOVE, "question"),
    ];
    wakes_none(&shared, &quiet).await;
    let (_, wake, _) = hold_of(&shared);
    let asked = lands(&shared, &line(5, "@3WRKR5", "question")).await;
    assert_eq!(
        woken_for(&wake),
        Some(asked),
        "a question to its own address"
    );
}

// A row of 10 December 2026, read at main's 1097th: a seat parked
// on a room slept through two lines that wake one at home, a pivot
// as such and a question to a named group it is in. Its node judged
// every line as a link judges one carried from a worker machine, a
// bound on who sent that a node, which can't say which link a line
// came by, held against every sender; so a room's seat slept on its
// leader's pivot. A pivot reaches a seat by its address, by every
// session, by a group it is in or by one above that.
#[tokio::test]
async fn a_pivot_that_reaches_a_parked_session_wakes_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, holdings) = grouped_worker_machine(dir.path()).await;
    let (_, wake, _) = hold_of(&shared);
    for (after, to) in [(1, "@3WRKR5"), (2, "#all"), (3, ITS), (4, ABOVE)] {
        let pivot = lands(&shared, &line(after, to, "pivot")).await;
        assert_eq!(woken_for(&wake), Some(pivot), "a pivot to {to}");
        fs::remove_file(&wake).expect("the wake is taken");
        parks_grouped(&shared, &holdings).await;
    }
}

// A worker's count paces what a line that reaches many wakes, and denies no
// sender: a pivot to every session wakes six of its parked sessions that
// minute and owes the rest, each woken as the count next allows with no new
// line.
#[tokio::test(start_paused = true)]
async fn a_pivot_to_every_session_wakes_six_sessions_a_minute_and_owes_the_rest() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = reads::worker_machine(dir.path(), None);
    let wakes = more_parked(&shared, 8);
    shared.read_sessions();
    let woken = || wakes.iter().filter(|wake| wake.exists()).count();
    lands(&shared, &line(1, "#all", "pivot")).await;
    assert_eq!(woken(), 6, "a minute's count is six");
    tokio::time::advance(Duration::from_millis(59_999)).await;
    timed(&shared).await;
    assert_eq!(woken(), 6, "a seat is woken before the count allows");
    tokio::time::advance(Duration::from_millis(1)).await;
    timed(&shared).await;
    assert_eq!(
        woken(),
        8,
        "the rest are owed, and woken as the minute ends"
    );
}

// A presence may say who leads its session. A worker machine's node
// reads no such word: a question the session named so puts to a
// group the parked session is in, or to one above it, wakes it not,
// and one put to its own address does.
#[tokio::test]
async fn a_question_to_a_named_group_wakes_no_parked_session_though_it_says_its_sender_leads_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _holdings) = led_worker_machine(dir.path(), Some("7WRKR1")).await;
    wakes_none(
        &shared,
        &[line(1, ITS, "question"), line(2, ABOVE, "question")],
    )
    .await;
    named_wakes(&shared, 3).await;
}

// The same council's row: a line that names one seat by address and
// a group beside it reaches the group's seats as well as the one
// named, a pivot whoever sent it and a question that names the seat
// itself.
#[tokio::test]
async fn a_line_that_names_a_session_beside_a_group_reaches_a_parked_session_of_the_group() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, holdings) = grouped_worker_machine(dir.path()).await;
    let (_, wake, _) = hold_of(&shared);
    let mut pivot = line(1, ITS, "pivot");
    pivot["to"] = json!(["@OTHER1", ITS]);
    let mut asked = line(2, ITS, "question");
    asked["to"] = json!(["@OTHER1", ITS, "@3WRKR5"]);
    for said in [pivot, asked] {
        let id = lands(&shared, &said).await;
        assert_eq!(woken_for(&wake), Some(id), "{said}");
        fs::remove_file(&wake).expect("the wake is taken");
        parks_grouped(&shared, &holdings).await;
    }
}

// The row that council left (000116), ruled the same day: a seat
// on a room says no pivot, yet may ask a named group, and the
// change that woke a room's seat as home does let one fenced seat
// start every parked member of a group, on every room, by asking
// it. A count paces such wakes and denies none. So a question to
// a group asks a parked seat on a room only from the session the
// seat's own presence says leads it; from any other it is read at
// the seat's next turn. Here the seat says no session leads it.
#[tokio::test]
async fn a_question_to_a_named_group_wakes_not_a_parked_session_that_says_none_leads_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _holdings) = grouped_worker_machine(dir.path()).await;
    let (_, wake, _) = hold_of(&shared);
    wakes_none(
        &shared,
        &[line(1, ITS, "question"), line(2, ABOVE, "question")],
    )
    .await;
    let asked = lands(&shared, &line(3, "@3WRKR5", "question")).await;
    assert_eq!(
        woken_for(&wake),
        Some(asked),
        "a question to its own address"
    );
}

// Our council on that narrowing (000117, 10 December 2026): a
// question put to a group still wakes a parked seat its sender
// leads not where it answers a line the seat sent, and no case
// held that. One answering another session's line wakes none.
#[tokio::test]
async fn a_question_to_a_group_that_answers_a_parked_sessions_own_line_wakes_it_whoever_asks() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _holdings) = grouped_worker_machine(dir.path()).await;
    let (_, wake, _) = hold_of(&shared);
    let mut its_own = line(1, "@OTHER1", "question");
    its_own["from"] = json!("3WRKR5");
    let mut anothers = line(2, "@OTHER1", "question");
    anothers["from"] = json!("OTHER1");
    let mut answers_another = line(3, ITS, "question");
    answers_another["re"] = anothers["id"].clone();
    wakes_none(&shared, &[its_own.clone(), anothers, answers_another]).await;
    let mut answer = line(4, ITS, "question");
    answer["re"] = its_own["id"].clone();
    let answer = lands(&shared, &answer).await;
    assert_eq!(
        woken_for(&wake),
        Some(answer),
        "a question to its group answering a line it sent"
    );
}

// The same council: the cheapest way round the narrowing is one
// more address on the line. A question that names another seat
// beside the group asks the seat named, and no parked seat of the
// group its sender leads not.
#[tokio::test]
async fn a_question_that_names_another_session_beside_a_group_wakes_not_a_session_its_sender_leads_not()
 {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _holdings) = grouped_worker_machine(dir.path()).await;
    let (_, wake, _) = hold_of(&shared);
    let mut beside = line(1, ITS, "question");
    beside["to"] = json!(["@OTHER1", ITS]);
    wakes_none(&shared, &[beside]).await;
    let asked = lands(&shared, &line(2, "@3WRKR5", "question")).await;
    assert_eq!(
        woken_for(&wake),
        Some(asked),
        "a question to its own address"
    );
}
