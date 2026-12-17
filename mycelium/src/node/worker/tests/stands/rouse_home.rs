//! A room's parked seat woken for what one at home is woken for: a
//! line that goes wider than the seat's own address. A pivot that
//! reaches it wakes it, as its sender would at home, and so does a
//! question to a named group it is in where the seat says its
//! sender leads it; what wakes none there wakes none here, and the
//! six a minute pace however many a line reaches.

use std::fs;
use std::time::Duration;

use serde_json::{Value, json};

use super::super::{message, presence, reads};
use super::connects;
use super::kept::rests;
use super::rouse::{hold_of, lands, line, looked, more_parked, timed, woken_for};
use crate::node::Shared;
use crate::node::worker::Holdings;
use crate::store::memory::Memory;

/// The group session 05f6 says it is in, the one above it, and one
/// below it.
pub(super) const ITS: &str = "#quest/kp0l6a/3ff1ki";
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

/// Skiff as a room whose session 05f6 parked, in [`ITS`] and led as
/// [`parks_led`] has it say, and is kept by its node, as the node's
/// last judgement of its sessions read.
pub(super) async fn led_worker_machine(
    dir: &std::path::Path,
    leader: Option<&str>,
) -> (Shared<Memory>, Holdings) {
    let shared = reads::worker_machine(dir, None);
    let holdings = Holdings::default();
    parks_led(&shared, &holdings, leader).await;
    shared.read_sessions();
    (shared, holdings)
}

/// Such a room whose session 05f6 says of no session that it leads
/// it.
pub(super) async fn grouped_worker_machine(dir: &std::path::Path) -> (Shared<Memory>, Holdings) {
    led_worker_machine(dir, None).await
}

/// Lands each of `quiet` on the room, and holds that none woke
/// session 05f6.
pub(super) async fn wakes_none(shared: &Shared<Memory>, quiet: &[Value]) {
    let (_, wake, _) = hold_of(shared);
    for said in quiet {
        lands(shared, said).await;
        shared.read_sessions();
        assert!(!wake.exists(), "{said} woke the seat");
    }
}

/// Lands a question 7WRKR1 puts to [`ITS`], `after` the lines
/// before it, and holds that it woke session 05f6: the last step
/// of a case whose other lines wake none, so that it passes only
/// on a seat its sender leads and a line can wake.
async fn leader_wakes(shared: &Shared<Memory>, after: i64) {
    let (_, wake, _) = hold_of(shared);
    let asked = lands(shared, &line(after, ITS, "question")).await;
    assert_eq!(
        woken_for(&wake),
        Some(asked),
        "its leader's question to its group"
    );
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

// What gives no turn at home gives none on a room, though the line
// goes to a group the seat is in or to every session: a question
// or a hold to every session, a hold to its group, and news or a
// finding to either. The seat says their sender leads it, so each
// is judged as home judges it, and none kept out before that as a
// question from a session that leads it not.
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
    leader_wakes(&shared, 8).await;
}

// A pivot or a question that reaches no group the seat is in wakes
// none: one to another group, to a group below its own, to a group
// whose name its own only opens with, and a pivot to another seat.
// Their sender leads the seat here too.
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
    leader_wakes(&shared, 8).await;
}

// And none it sent itself, wherever it went, though it says it
// leads itself. No line but its own comes from its leader then, so
// what ends the case shows only that a line can wake the seat.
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

// A room's count paces what a line that reaches many wakes, and
// denies no sender: a pivot to every session wakes six of its
// parked seats that minute and owes the rest, each woken as the
// count next allows with no new line.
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

// Our council on the change that woke a room's seat as home does
// (000116, 10 December 2026): a room's seat says no pivot, so what
// that change let a fenced seat do was ask a named group and start
// every parked member of it on every room. The session a seat's own
// presence says leads it asks its group and wakes it, before the
// narrowing that council asked for and after.
#[tokio::test]
async fn a_question_to_a_named_group_from_the_session_a_parked_session_says_leads_it_wakes_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, holdings) = led_worker_machine(dir.path(), Some("7WRKR1")).await;
    let (_, wake, _) = hold_of(&shared);
    for (after, to) in [(1, ITS), (2, ABOVE)] {
        let asked = lands(&shared, &line(after, to, "question")).await;
        assert_eq!(
            woken_for(&wake),
            Some(asked),
            "its leader's question to {to}"
        );
        fs::remove_file(&wake).expect("the wake is taken");
        parks_led(&shared, &holdings, Some("7WRKR1")).await;
    }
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

// And here it says another session than the sender leads it: the
// sender's question wakes it not, and its leader's does, however
// the seat spelled its leader's address.
#[tokio::test]
async fn a_question_to_a_named_group_wakes_not_a_parked_session_another_session_leads() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _holdings) = led_worker_machine(dir.path(), Some("other1")).await;
    let (_, wake, _) = hold_of(&shared);
    wakes_none(
        &shared,
        &[line(1, ITS, "question"), line(2, ABOVE, "question")],
    )
    .await;
    let mut asked = line(3, ITS, "question");
    asked["from"] = json!("OTHER1");
    let asked = lands(&shared, &asked).await;
    assert_eq!(woken_for(&wake), Some(asked), "its leader's question");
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

/// Has session `id`, on tern, present as going by each of `names`,
/// the first its address, and the node judge its sessions.
pub(super) fn goes_by_elsewhere(shared: &Shared<Memory>, id: &str, names: &[&str]) {
    let mut said = presence(id, names[0]);
    said["addresses"] = json!(names);
    shared.store.start_elsewhere(id, "tern", said);
    shared.read_sessions();
}

// A seat names its leader by one address, and a session goes by
// more than one. The sender of a question leads a seat only where
// one session goes by both its address and the one the seat names:
// that another session goes by the name the seat says is no word
// of the sender's.
#[tokio::test]
async fn a_question_to_a_named_group_wakes_not_a_session_led_by_a_name_its_sender_goes_not_by() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _holdings) = led_worker_machine(dir.path(), Some("alt002")).await;
    let (_, wake, _) = hold_of(&shared);
    goes_by_elsewhere(&shared, "0a11", &["7WRKR1", "ALT001"]);
    goes_by_elsewhere(&shared, "0b22", &["OTHER9", "ALT002"]);
    wakes_none(
        &shared,
        &[line(1, ITS, "question"), line(2, ABOVE, "question")],
    )
    .await;
    let mut asked = line(3, ITS, "question");
    asked["from"] = json!("ALT002");
    let asked = lands(&shared, &asked).await;
    assert_eq!(woken_for(&wake), Some(asked), "its leader's question");
}

// The same council: who leads a seat is the seat's own word, and it
// may say it after its leader's question landed: a presence
// written before its harness knew who leads it, or a seat handed
// to another. A line is judged against a seat once for what the
// seat says of itself, and who it says leads it is part of that:
// a seat that names its leader anew is judged again for a
// question still kept here.
#[tokio::test]
async fn a_parked_session_that_names_its_leader_after_the_question_landed_is_woken_for_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, holdings) = grouped_worker_machine(dir.path()).await;
    let (_, wake, _) = hold_of(&shared);
    let asked = line(1, ITS, "question");
    wakes_none(&shared, std::slice::from_ref(&asked)).await;
    parks_led(&shared, &holdings, Some("7WRKR1")).await;
    shared.read_sessions();
    looked(&shared).await;
    assert_eq!(
        woken_for(&wake).as_deref(),
        asked["id"].as_str(),
        "its leader's question, landed before it said who leads it"
    );
    // Named anew in other letters, it is judged again for that
    // question, and was woken for it already.
    fs::remove_file(&wake).expect("the wake is taken");
    parks_led(&shared, &holdings, Some("7wrkr1")).await;
    shared.read_sessions();
    looked(&shared).await;
    assert!(
        !wake.exists(),
        "a seat that names its leader anew is woken twice for one question"
    );
}

// And the session that leads a seat goes by more names than the
// one the seat says: its id, and each address its presence lists,
// while its lines say the first. A seat that names its leader by
// another of them is led by it as much, and its leader's question
// to the seat's group wakes it.
#[tokio::test]
async fn a_question_to_a_named_group_wakes_a_session_that_names_its_leader_by_another_of_its_names()
{
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, holdings) = led_worker_machine(dir.path(), Some("alt002")).await;
    let (_, wake, _) = hold_of(&shared);
    goes_by_elsewhere(&shared, "0a11", &["7WRKR1", "ALT002"]);
    let asked = lands(&shared, &line(1, ITS, "question")).await;
    assert_eq!(
        woken_for(&wake),
        Some(asked),
        "led by another of its leader's addresses"
    );
    fs::remove_file(&wake).expect("the wake is taken");
    parks_led(&shared, &holdings, Some("0A11")).await;
    shared.read_sessions();
    looked(&shared).await;
    assert!(
        !wake.exists(),
        "a seat that names its leader anew is woken twice for one question"
    );
    let asked = lands(&shared, &line(2, ABOVE, "question")).await;
    assert_eq!(woken_for(&wake), Some(asked), "led by its leader's id");
}

// Our council on that change (000118, 10 December 2026): every case
// above runs in its node's first five minutes, where each line is
// kept to judge again whatever follows. Past them a node keeps a
// question only until a judgement of its sessions that began after
// it landed has ended: a seat that names its leader once that one
// has is judged against nothing, and sleeps on the question until
// its leader asks again.
#[tokio::test(start_paused = true)]
async fn a_session_that_names_its_leader_once_its_node_let_the_question_go_sleeps_on_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, holdings) = grouped_worker_machine(dir.path()).await;
    let (_, wake, _) = hold_of(&shared);
    shared.read_messages();
    looked(&shared).await;
    tokio::time::advance(Duration::from_millis(300_001)).await;
    wakes_none(&shared, &[line(1, ITS, "question")]).await;
    tokio::time::advance(Duration::from_millis(1)).await;
    shared.read_sessions();
    looked(&shared).await;
    parks_led(&shared, &holdings, Some("7WRKR1")).await;
    shared.read_sessions();
    looked(&shared).await;
    assert!(
        !wake.exists(),
        "a question its node let go woke the seat that named its leader after"
    );
    let again = lands(&shared, &line(2, ITS, "question")).await;
    assert_eq!(woken_for(&wake), Some(again), "its leader's next question");
}

// The same council: word the other way, news a session puts to the
// seat it says leads it, is matched as home matches it and no
// wider. Its sender is found by the address its presence lists,
// letter for letter, and the leader it names is the seat only by
// an address of the seat's, in any case, never by its id.
#[tokio::test]
async fn news_wakes_the_parked_session_its_sender_says_leads_it_by_an_address_alone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _holdings) = grouped_worker_machine(dir.path()).await;
    let (_, wake, _) = hold_of(&shared);
    let led_by = |leader: &str| {
        let mut said = presence("0a11", "7WRKR1");
        said["orchestratedBy"] = json!(leader);
        shared.store.start_elsewhere("0a11", "tern", said);
        shared.read_sessions();
    };
    let sent = jiff::Timestamp::now().as_millisecond() - 60_000;
    let news = |after: i64, from: &str| {
        let mut said = message(sent + after, &["@3WRKR5"], "fyi");
        said["from"] = json!(from);
        said
    };
    led_by("05f6");
    wakes_none(&shared, &[news(1, "7WRKR1")]).await;
    led_by("3wrkr5");
    wakes_none(&shared, &[news(2, "7wrkr1")]).await;
    let told = lands(&shared, &news(3, "7WRKR1")).await;
    assert_eq!(
        woken_for(&wake),
        Some(told),
        "news of a session that names it by its address, in other letters"
    );
}

// The tests' other keeper's row on that change: the narrowing is no
// surer than a line's sender, and a name two sessions both list is
// either's. A seat led by another name of the second is woken by a
// question sent under the name they share, whichever sent it.
#[tokio::test]
async fn a_question_under_a_name_two_sessions_list_wakes_a_session_led_by_another_name_of_either() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _holdings) = led_worker_machine(dir.path(), Some("alt002")).await;
    let (_, wake, _) = hold_of(&shared);
    goes_by_elsewhere(&shared, "0a11", &["7WRKR1"]);
    goes_by_elsewhere(&shared, "0b22", &["7WRKR1", "ALT002"]);
    let asked = lands(&shared, &line(1, ITS, "question")).await;
    assert_eq!(
        woken_for(&wake),
        Some(asked),
        "a question under the name both list"
    );
}

// A security reader's row and our council's on that change (000118,
// 10 December 2026): the names a leader goes by were read from
// every session the node holds, ended ones too. A session that
// listed an address and ended leaves it free for the next to take
// up, so a seat sending under another name the ended one listed
// asked as the leader that took the address up, and woke each
// parked seat that leader leads. A session that ended goes by no
// name.
#[tokio::test]
async fn a_name_an_ended_session_listed_beside_a_leaders_address_is_no_name_of_that_leader() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _holdings) = led_worker_machine(dir.path(), Some("LEAD01")).await;
    let (_, wake, _) = hold_of(&shared);
    let mut ended = presence("0e99", "OLD002");
    ended["addresses"] = json!(["OLD002", "LEAD01"]);
    shared.store.start_here("0e99", ended, false);
    goes_by_elsewhere(&shared, "0a11", &["LEAD01"]);
    let mut under_old = line(1, ITS, "question");
    under_old["from"] = json!("OLD002");
    wakes_none(&shared, &[under_old]).await;
    let mut asked = line(2, ITS, "question");
    asked["from"] = json!("LEAD01");
    let asked = lands(&shared, &asked).await;
    assert_eq!(woken_for(&wake), Some(asked), "its leader's question");
}

// The same council: whether a sender leads a seat turns on what
// the node holds of the leader, and a line was judged against a
// seat once for what the seat says of itself alone. A seat that
// names its leader by its id, whose leader's presence reached this
// node after its question did, was never judged again. What its
// leader goes by here is part of what a seat is judged once for.
#[tokio::test]
async fn a_session_whose_leader_this_node_comes_to_hold_after_its_question_is_woken_for_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _holdings) = led_worker_machine(dir.path(), Some("0a11")).await;
    let (_, wake, _) = hold_of(&shared);
    let asked = line(1, ITS, "question");
    wakes_none(&shared, std::slice::from_ref(&asked)).await;
    goes_by_elsewhere(&shared, "0a11", &["7WRKR1"]);
    looked(&shared).await;
    assert_eq!(
        woken_for(&wake).as_deref(),
        asked["id"].as_str(),
        "its leader's question, landed before this node held its leader"
    );
}

// The same council: who leads a session is read by each address it
// goes by, and where two sessions listed one address the word kept
// was that of whichever the node read last. A session that ended
// leaves its address to the next, and its word of who led it is no
// word of that one's: news a standing session puts to its leader
// wakes that leader, whatever an ended session that listed the
// same address said of another. A node reads its sessions by id,
// so the ended one is read after the one that stands and, by its
// other id, before it.
#[tokio::test]
async fn news_of_a_session_is_its_leaders_though_an_ended_one_that_listed_its_address_named_another()
 {
    for ended_as in ["0e99", "0011"] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (shared, _holdings) = grouped_worker_machine(dir.path()).await;
        let (_, wake, _) = hold_of(&shared);
        let mut ended = presence(ended_as, "7WRKR1");
        ended["orchestratedBy"] = json!("OTHER1");
        shared.store.start_here(ended_as, ended, false);
        let mut led = presence("0a11", "7WRKR1");
        led["orchestratedBy"] = json!("3WRKR5");
        shared.store.start_elsewhere("0a11", "tern", led);
        shared.read_sessions();
        let sent = jiff::Timestamp::now().as_millisecond() - 60_000;
        let told = lands(&shared, &message(sent, &["@3WRKR5"], "fyi")).await;
        assert_eq!(
            woken_for(&wake),
            Some(told),
            "news of the session that stands, read beside the ended {ended_as}"
        );
    }
}

// And the other way about: a session that stands and says none
// leads it is led by none, whatever an ended session that listed
// its address said. Its news wakes no seat as a leader's, until it
// says itself that the seat leads it. The ended one is read after
// it and, by its other id, before it.
#[tokio::test]
async fn news_of_a_session_that_says_none_leads_it_is_no_leaders_by_an_ended_ones_word() {
    for ended_as in ["0e99", "0011"] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (shared, _holdings) = grouped_worker_machine(dir.path()).await;
        let (_, wake, _) = hold_of(&shared);
        let mut ended = presence(ended_as, "7WRKR1");
        ended["orchestratedBy"] = json!("3WRKR5");
        shared.store.start_here(ended_as, ended, false);
        shared
            .store
            .start_elsewhere("0a11", "tern", presence("0a11", "7WRKR1"));
        shared.read_sessions();
        let sent = jiff::Timestamp::now().as_millisecond() - 60_000;
        wakes_none(&shared, &[message(sent, &["@3WRKR5"], "fyi")]).await;
        let mut led = presence("0a11", "7WRKR1");
        led["orchestratedBy"] = json!("3WRKR5");
        shared.store.start_elsewhere("0a11", "tern", led);
        shared.read_sessions();
        let told = lands(&shared, &message(sent + 1, &["@3WRKR5"], "fyi")).await;
        assert_eq!(
            woken_for(&wake),
            Some(told),
            "its news once it says itself that the seat leads it, beside the ended {ended_as}"
        );
    }
}

// And where two sessions that stand list one address and each
// names a leader, the word read is that of the one the node reads
// last, the greater id: no judgement of either, and as it was
// before a standing session's word was read over an ended one's.
// The news wakes the seat the later one names, and none where the
// later one names another.
#[tokio::test]
async fn news_of_one_of_two_sessions_that_each_name_a_leader_is_the_leaders_the_later_names() {
    for (first, later, wakes) in [("OTHER1", "3WRKR5", true), ("3WRKR5", "OTHER1", false)] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (shared, _holdings) = grouped_worker_machine(dir.path()).await;
        let (_, wake, _) = hold_of(&shared);
        for (id, leader) in [("0a11", first), ("0b22", later)] {
            let mut led = presence(id, "7WRKR1");
            led["orchestratedBy"] = json!(leader);
            shared.store.start_elsewhere(id, "tern", led);
        }
        shared.read_sessions();
        let sent = jiff::Timestamp::now().as_millisecond() - 60_000;
        let told = lands(&shared, &message(sent, &["@3WRKR5"], "fyi")).await;
        assert_eq!(
            woken_for(&wake),
            wakes.then_some(told),
            "news where the later of the two says {later} leads it"
        );
    }
}

// Our council on the change that read a standing session's word
// over an ended one's (000119, 10 December 2026), a wake that
// change lost: it read the word of one that stands also where it
// said none, and so over another standing session's word too, by
// whichever the node read last. Two sessions that stand may list
// one address, and one that names no leader says nothing of who
// leads the other: news a session puts to the seat it says leads
// it wakes that seat, whether the one beside it is read after it
// or, by its other id, before it.
#[tokio::test]
async fn news_of_a_session_is_its_leaders_though_one_that_stands_beside_it_names_none() {
    for beside in ["0b22", "0011"] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (shared, _holdings) = grouped_worker_machine(dir.path()).await;
        let (_, wake, _) = hold_of(&shared);
        let mut led = presence("0a11", "7WRKR1");
        led["orchestratedBy"] = json!("3WRKR5");
        shared.store.start_elsewhere("0a11", "tern", led);
        shared
            .store
            .start_elsewhere(beside, "tern", presence(beside, "7WRKR1"));
        shared.read_sessions();
        let sent = jiff::Timestamp::now().as_millisecond() - 60_000;
        let told = lands(&shared, &message(sent, &["@3WRKR5"], "fyi")).await;
        assert_eq!(
            woken_for(&wake),
            Some(told),
            "news of the session that names the seat, read beside {beside} that names none"
        );
    }
}

// The same council: of two sessions that ended listing one address
// the word kept was that of the first the node read, also where it
// said none. Word of a session's end is judged after its news, so
// what it last said of who leads it stands: its news wakes that
// leader, whichever of the two is read first.
#[tokio::test]
async fn news_of_a_session_that_ended_is_its_leaders_though_an_ended_one_beside_it_named_none() {
    for beside in ["0b22", "0011"] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (shared, _holdings) = grouped_worker_machine(dir.path()).await;
        let (_, wake, _) = hold_of(&shared);
        let mut led = presence("0a11", "7WRKR1");
        led["orchestratedBy"] = json!("3WRKR5");
        shared.store.start_here("0a11", led, false);
        shared
            .store
            .start_here(beside, presence(beside, "7WRKR1"), false);
        shared.read_sessions();
        let sent = jiff::Timestamp::now().as_millisecond() - 60_000;
        let told = lands(&shared, &message(sent, &["@3WRKR5"], "fyi")).await;
        assert_eq!(
            woken_for(&wake),
            Some(told),
            "news of the ended session that named the seat, read beside the ended {beside}"
        );
    }
}
