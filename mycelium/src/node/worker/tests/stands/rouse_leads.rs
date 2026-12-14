//! Which sessions a room's node reads a leader's names and a
//! leader's word from, by how surely each still is what its
//! presence says: one that runs or parked on a machine in reach,
//! then one out of reach, by its machine or by a park this
//! machine wrote a boot ago, then one that ended. A seat's leader
//! goes by the names of the nearest that holds the name the seat
//! says, less each a nearer session goes by, and of two sessions
//! that list one address the word of who leads it is the nearer
//! one's.

use serde_json::{Value, json};

use super::super::{message, presence};
use super::rouse::{hold_of, lands, line, looked, woken_for};
use super::rouse_home::{
    ITS, goes_by_elsewhere, grouped_worker_machine, led_worker_machine, wakes_none,
};
use crate::node::Shared;
use crate::store::Store as _;
use crate::store::memory::Memory;

/// Has session `id` present on wren as `said`, wren go out of reach
/// a minute ago, and the node judge its sessions.
pub(super) fn out_of_reach(shared: &Shared<Memory>, id: &str, said: Value) {
    shared.store.start_elsewhere(id, "wren", said);
    let since = jiff::Timestamp::now().as_millisecond() - 60_000;
    (shared
        .store
        .mark_unreachable(id, "wren", since, None, i64::MAX))
    .expect("a memory store keeps");
    shared.read_sessions();
}

/// News 7WRKR1 puts to the seat's address, sent a minute ago and
/// `after` milliseconds.
pub(super) fn news(after: i64) -> Value {
    let sent = jiff::Timestamp::now().as_millisecond() - 60_000;
    message(sent + after, &["@3WRKR5"], "fyi")
}

// Our council on the change that let an ended session lend no name
// (000119, 10 December 2026): every leader the cases held ran, so
// nothing held that one that parked still lends its names, which
// is the common shape on a room: a leader asks its group and parks
// to wait for the answers. A leader that parked, on another
// machine or on this one, goes by each name it lists; one whose
// park says it ended goes by none, until it stands again.
#[tokio::test]
async fn a_leader_that_parked_lends_its_other_names_and_one_whose_park_ended_lends_none() {
    for here in [false, true] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (shared, _holdings) = led_worker_machine(dir.path(), Some("alt002")).await;
        let (_, wake, _) = hold_of(&shared);
        let lays = |ended: bool| {
            let mut said = presence("0a11", "7WRKR1");
            said["addresses"] = json!(["7WRKR1", "ALT002"]);
            said["state"] = json!("parked");
            if ended {
                said["ended"] = json!("2026-11-24T07:05:00Z");
            }
            if here {
                shared.store.start_here("0a11", said, false);
            } else {
                shared.store.start_elsewhere("0a11", "tern", said);
            }
            shared.read_sessions();
        };
        lays(true);
        let asked = line(1, ITS, "question");
        wakes_none(&shared, std::slice::from_ref(&asked)).await;
        lays(false);
        looked(&shared).await;
        assert_eq!(
            woken_for(&wake).as_deref(),
            asked["id"].as_str(),
            "its parked leader's question, the leader on this machine: {here}"
        );
    }
}

// The same council: a leader's last question to its group is judged
// after word of its end, as its news is, and an ended session goes
// by no name. So a seat that names its ended leader by another of
// its names sleeps on that question: the price of lending no name
// of a session whose address another may take up. It is woken
// still where the question is sent under the name the seat says.
#[tokio::test]
async fn a_leader_that_ended_goes_by_no_other_name_for_its_last_question() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _holdings) = led_worker_machine(dir.path(), Some("alt002")).await;
    let (_, wake, _) = hold_of(&shared);
    let mut ended = presence("0a11", "7WRKR1");
    ended["addresses"] = json!(["7WRKR1", "ALT002"]);
    shared.store.start_here("0a11", ended, false);
    shared.read_sessions();
    wakes_none(&shared, &[line(1, ITS, "question")]).await;
    let mut asked = line(2, ITS, "question");
    asked["from"] = json!("ALT002");
    let asked = lands(&shared, &asked).await;
    assert_eq!(
        woken_for(&wake),
        Some(asked),
        "a question under the name the seat says leads it"
    );
}

// The tests' other keeper's row on the change that ranked a
// leader's word: of two sessions that ended listing one address,
// each naming a leader, the word read is that of the one the node
// reads last, the greater id, as of two that stand.
#[tokio::test]
async fn news_of_one_of_two_ended_sessions_that_each_named_a_leader_is_the_leaders_the_later_named()
{
    for (first, later, wakes) in [("OTHER1", "3WRKR5", true), ("3WRKR5", "OTHER1", false)] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (shared, _holdings) = grouped_worker_machine(dir.path()).await;
        let (_, wake, _) = hold_of(&shared);
        for (id, leader) in [("0a11", first), ("0b22", later)] {
            let mut led = presence(id, "7WRKR1");
            led["orchestratedBy"] = json!(leader);
            shared.store.start_here(id, led, false);
        }
        shared.read_sessions();
        let told = lands(&shared, &news(0)).await;
        assert_eq!(
            woken_for(&wake),
            wakes.then_some(told),
            "news where the later of the two ended ones said {later} led it"
        );
    }
}

// The same council: a session whose machine went out of reach may
// run there still, and a dropped link puts no seat to sleep on a
// question that landed already. Where no session in reach goes by
// the name a seat says leads it, one out of reach that does lends
// each name it lists.
#[tokio::test]
async fn a_leader_out_of_reach_lends_its_other_names_where_none_in_reach_goes_by_the_one_said() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _holdings) = led_worker_machine(dir.path(), Some("alt002")).await;
    let (_, wake, _) = hold_of(&shared);
    let mut far = presence("0a11", "7WRKR1");
    far["addresses"] = json!(["7WRKR1", "ALT002"]);
    out_of_reach(&shared, "0a11", far);
    let asked = lands(&shared, &line(1, ITS, "question")).await;
    assert_eq!(
        woken_for(&wake),
        Some(asked),
        "led by another address of a leader out of reach"
    );
}

// And what a session out of reach says of who leads it is read
// over the word of one that ended listing its address, whichever
// the node reads first: the ended one left the address.
#[tokio::test]
async fn news_of_a_session_out_of_reach_is_its_leaders_though_an_ended_one_beside_it_named_another()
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
        out_of_reach(&shared, "0a11", led);
        let told = lands(&shared, &news(0)).await;
        assert_eq!(
            woken_for(&wake),
            Some(told),
            "news of the session out of reach, read beside the ended {ended_as}"
        );
    }
}

// Our council on the change that ranked a leader's word (000121, 10
// December 2026): each case laid two sessions at one address, so
// the second was weighed against the first and nothing read the
// rank kept beside a word that had replaced another. An address
// used again across boots leaves more than one ended session
// round the one that stands: read before it and after it, each
// naming another, they leave its word of who leads it standing.
#[tokio::test]
async fn news_of_a_session_is_its_leaders_though_ended_ones_read_before_and_after_it_named_another()
{
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _holdings) = grouped_worker_machine(dir.path()).await;
    let (_, wake, _) = hold_of(&shared);
    for ended_as in ["0011", "0e99"] {
        let mut ended = presence(ended_as, "7WRKR1");
        ended["orchestratedBy"] = json!("OTHER1");
        shared.store.start_here(ended_as, ended, false);
    }
    let mut led = presence("0a11", "7WRKR1");
    led["orchestratedBy"] = json!("3WRKR5");
    shared.store.start_elsewhere("0a11", "tern", led);
    shared.read_sessions();
    let told = lands(&shared, &news(0)).await;
    assert_eq!(
        woken_for(&wake),
        Some(told),
        "news of the session that stands between two that ended"
    );
}

// The same council: every session that stood in those cases ran,
// and a worker that sends its news and parks is an ordinary sender
// on a room. A session that parked stands as one that runs does:
// its word is read over that of one that ended listing its
// address, whichever the node reads first.
#[tokio::test]
async fn news_of_a_session_that_parked_is_its_leaders_though_an_ended_one_beside_it_named_another()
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
        led["state"] = json!("parked");
        shared.store.start_elsewhere("0a11", "tern", led);
        shared.read_sessions();
        let told = lands(&shared, &news(0)).await;
        assert_eq!(
            woken_for(&wake),
            Some(told),
            "news of the session that parked, read beside the ended {ended_as}"
        );
    }
}

// Our council on the change that read a leader's names by reach
// (000122, 10 December 2026): every park the cases laid named no
// boot, so each read as this boot's whatever machine wrote it, and
// nothing held that a park of another machine's stands whatever
// boot its owner names, nor that one of this machine's that names
// this boot does. Each is a session in reach: what it says of who
// leads it is read over the word of one out of reach that lists
// its address, whichever the node reads first.
#[tokio::test]
async fn news_of_a_session_parked_in_reach_is_its_leaders_though_one_out_of_reach_named_another() {
    let this = crate::store::folders::boot_id().unwrap_or_else(|| "this-boot".to_owned());
    for (here, boot) in [(false, "an-earlier-boot"), (true, this.as_str())] {
        for far_as in ["0e99", "0011"] {
            let dir = tempfile::tempdir().expect("a temporary folder");
            let (shared, _holdings) = grouped_worker_machine(dir.path()).await;
            let (_, wake, _) = hold_of(&shared);
            let mut led = presence("0a11", "7WRKR1");
            led["orchestratedBy"] = json!("3WRKR5");
            led["state"] = json!("parked");
            led["owner"] = json!({"pid": 1, "bootId": boot});
            if here {
                shared.store.start_here("0a11", led, false);
            } else {
                shared.store.start_elsewhere("0a11", "tern", led);
            }
            let mut far = presence(far_as, "7WRKR1");
            far["orchestratedBy"] = json!("OTHER1");
            out_of_reach(&shared, far_as, far);
            let told = lands(&shared, &news(0)).await;
            assert_eq!(
                woken_for(&wake),
                Some(told),
                "news of the session parked on this machine: {here}, beside {far_as}"
            );
        }
    }
}

// The tests' other keeper's row on that change: where two sessions
// out of reach each go by the name a seat says leads it, neither is
// nearer than the other, and the seat's leader goes by each name
// of each. An `ended` that says nothing is no word of an end.
#[tokio::test]
async fn a_session_is_led_by_each_name_of_each_session_out_of_reach_that_goes_by_the_one_it_says() {
    for under in ["ALT002", "ALT003"] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (shared, _holdings) = led_worker_machine(dir.path(), Some("LEAD01")).await;
        let (_, wake, _) = hold_of(&shared);
        for (id, other) in [("0a11", "ALT002"), ("0b22", "ALT003")] {
            let mut far = presence(id, "LEAD01");
            far["addresses"] = json!(["LEAD01", other]);
            far["ended"] = Value::Null;
            out_of_reach(&shared, id, far);
        }
        let mut asked = line(1, ITS, "question");
        asked["from"] = json!(under);
        let asked = lands(&shared, &asked).await;
        assert_eq!(
            woken_for(&wake),
            Some(asked),
            "a question under {under}, a name of one of the two"
        );
    }
}

/// A presence of session `id` that says it parked on this machine
/// in a boot before this one, or none where the machine names no
/// boot, so that no park reads as an earlier one's: the case that
/// asks says in its output that it was skipped.
fn parked_a_boot_ago(id: &str, address: &str) -> Option<Value> {
    if crate::store::folders::boot_id().is_none() {
        eprintln!("skipped: this machine names no boot, so no park reads as an earlier one's");
        return None;
    }
    let mut said = presence(id, address);
    said["state"] = json!("parked");
    said["owner"] = json!({"pid": 1, "bootId": "an-earlier-boot"});
    Some(said)
}

// Our council on the change that let an ended session lend no name
// (000119, 10 December 2026): a park was taken at its word, and a
// park this machine wrote in an earlier boot is no park to the
// store or to a seat's own wake: the holds of that boot went with
// it, and its file stands only until its session presents again.
// The store lets a later leader take up an address it listed, so
// its other names lent that leader a name it never took. Where a
// session in reach goes by the name a seat says, such a park lends
// no name, as one whose machine is out of reach lends none.
#[tokio::test]
async fn a_name_a_session_parked_here_a_boot_ago_listed_is_no_name_of_a_later_leader() {
    let Some(mut before) = parked_a_boot_ago("0e99", "OLD002") else {
        return;
    };
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _holdings) = led_worker_machine(dir.path(), Some("LEAD01")).await;
    let (_, wake, _) = hold_of(&shared);
    before["addresses"] = json!(["OLD002", "LEAD01"]);
    shared.store.start_here("0e99", before, false);
    goes_by_elsewhere(&shared, "0a11", &["LEAD01"]);
    let mut under_old = line(1, ITS, "question");
    under_old["from"] = json!("OLD002");
    wakes_none(&shared, &[under_old]).await;
    let mut asked = line(2, ITS, "question");
    asked["from"] = json!("LEAD01");
    let asked = lands(&shared, &asked).await;
    assert_eq!(woken_for(&wake), Some(asked), "its leader's question");
}

// Our council on the change that read such a park as an end
// (000122, 10 December 2026): its node may begin that session
// again, and a leader that parked before a boot is back when its
// node begins it, which may be later than the five minutes a node
// started keeps each line to judge again. Read as ended it lent no
// name meanwhile, so a seat that names it by another name than the
// one it sends as was judged against its question from before the
// boot once, led by nobody, and slept on it for good. It is out of
// reach, not ended: where no session in reach goes by the name the
// seat says, it lends each name it lists, and the question wakes
// the seat as it lands, before its leader is back.
#[tokio::test(start_paused = true)]
async fn a_leader_parked_here_a_boot_ago_lends_its_names_for_a_question_let_go_before_it_is_back() {
    let Some(mut before) = parked_a_boot_ago("0a11", "7WRKR1") else {
        return;
    };
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _holdings) = led_worker_machine(dir.path(), Some("alt002")).await;
    let (_, wake, _) = hold_of(&shared);
    before["addresses"] = json!(["7WRKR1", "ALT002"]);
    shared.store.start_here("0a11", before, false);
    shared.read_sessions();
    shared.read_messages();
    looked(&shared).await;
    let asked = lands(&shared, &line(1, ITS, "question")).await;
    assert_eq!(
        woken_for(&wake),
        Some(asked),
        "the question its leader asked before it parked a boot ago"
    );
}

// And its word of who leads it is one out of reach's, over that of
// one that ended listing its address, whichever the node reads
// first: news it sent before the boot wakes the leader it names.
#[tokio::test]
async fn news_of_a_session_parked_here_a_boot_ago_is_its_leaders_though_an_ended_one_named_another()
{
    for ended_as in ["0e99", "0011"] {
        let Some(mut before) = parked_a_boot_ago("0a11", "7WRKR1") else {
            return;
        };
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (shared, _holdings) = grouped_worker_machine(dir.path()).await;
        let (_, wake, _) = hold_of(&shared);
        let mut ended = presence(ended_as, "7WRKR1");
        ended["orchestratedBy"] = json!("OTHER1");
        shared.store.start_here(ended_as, ended, false);
        before["orchestratedBy"] = json!("3WRKR5");
        shared.store.start_here("0a11", before, false);
        shared.read_sessions();
        let told = lands(&shared, &news(0)).await;
        assert_eq!(
            woken_for(&wake),
            Some(told),
            "news of the session parked a boot ago, read beside the ended {ended_as}"
        );
    }
}

// Below that of one in reach, as before: news a session that
// stands puts to its leader wakes that leader, whatever one
// parked here a boot ago that listed the same address said of
// another, read after it or, by its other id, before it.
#[tokio::test]
async fn news_of_a_session_is_its_leaders_though_one_parked_here_a_boot_ago_named_another() {
    for parked_as in ["0e99", "0011"] {
        let Some(mut before) = parked_a_boot_ago(parked_as, "7WRKR1") else {
            return;
        };
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (shared, _holdings) = grouped_worker_machine(dir.path()).await;
        let (_, wake, _) = hold_of(&shared);
        before["orchestratedBy"] = json!("OTHER1");
        shared.store.start_here(parked_as, before, false);
        let mut led = presence("0a11", "7WRKR1");
        led["orchestratedBy"] = json!("3WRKR5");
        shared.store.start_elsewhere("0a11", "tern", led);
        shared.read_sessions();
        let told = lands(&shared, &news(0)).await;
        assert_eq!(
            woken_for(&wake),
            Some(told),
            "news of the session that stands, read beside {parked_as}, parked a boot ago"
        );
    }
}

// The same council: a session whose machine is out of reach may
// have ended unseen, and a session in reach may have taken up an
// address it listed, as one may of a session that ended. So where
// a session in reach goes by the name a seat says leads it, a
// session out of reach that lists that name too lends none of its
// own: a seat sending under its other name asks as no leader.
#[tokio::test]
async fn a_name_a_session_out_of_reach_listed_is_no_name_of_a_leader_in_reach() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _holdings) = led_worker_machine(dir.path(), Some("LEAD01")).await;
    let (_, wake, _) = hold_of(&shared);
    let mut far = presence("0e99", "OLD002");
    far["addresses"] = json!(["OLD002", "LEAD01"]);
    out_of_reach(&shared, "0e99", far);
    goes_by_elsewhere(&shared, "0a11", &["LEAD01"]);
    let mut under_old = line(1, ITS, "question");
    under_old["from"] = json!("OLD002");
    wakes_none(&shared, &[under_old]).await;
    let mut asked = line(2, ITS, "question");
    asked["from"] = json!("LEAD01");
    let asked = lands(&shared, &asked).await;
    assert_eq!(woken_for(&wake), Some(asked), "its leader's question");
}

// The same council (000122): the nearest reach was asked of the
// name a seat says alone, and every other name of the session
// that held it was lent unasked. One out of reach may have ended
// unseen and a session in reach taken up another address it
// listed: that session asked under it as the seat's leader, which
// the seat never said it was. A name a session in reach goes by is
// lent by none out of reach, read before it or after it, in
// whatever letters each lists it; each other name is lent still,
// and the name the seat says is its leader's still.
#[tokio::test]
async fn a_name_a_session_out_of_reach_lends_is_dropped_where_one_in_reach_goes_by_it() {
    for (far_as, under) in [
        ("0e99", "ALT003"),
        ("0011", "ALT003"),
        ("0e99", "LEAD01"),
        ("0011", "LEAD01"),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (shared, _holdings) = led_worker_machine(dir.path(), Some("LEAD01")).await;
        let (_, wake, _) = hold_of(&shared);
        let mut far = presence(far_as, "LEAD01");
        far["addresses"] = json!(["LEAD01", "OLD002", "ALT003"]);
        out_of_reach(&shared, far_as, far);
        goes_by_elsewhere(&shared, "0a11", &["old002"]);
        let mut under_old = line(1, ITS, "question");
        under_old["from"] = json!("OLD002");
        wakes_none(&shared, &[under_old]).await;
        let mut asked = line(2, ITS, "question");
        asked["from"] = json!(under);
        let asked = lands(&shared, &asked).await;
        assert_eq!(
            woken_for(&wake),
            Some(asked),
            "a question under {under}, beside {far_as} out of reach"
        );
    }
}

// The same council: a machine out of reach marks each presence it
// carried, whatever each says, so one that said it ended read as
// one that may run still: it lent its names, and its word of who
// led it stood level with a living session's there. A presence
// out of reach that says it ended is an ended session's: it lends
// no name, parked before it ended or not. One that says so on a
// machine in reach is read by what the node holds of its process,
// which these cases lay nothing of.
#[tokio::test]
async fn a_session_out_of_reach_whose_presence_says_it_ended_lends_no_name() {
    for parked in [true, false] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (shared, _holdings) = led_worker_machine(dir.path(), Some("LEAD01")).await;
        let (_, wake, _) = hold_of(&shared);
        let mut far = presence("0e99", "LEAD01");
        far["addresses"] = json!(["LEAD01", "OLD002"]);
        far["ended"] = json!("2026-11-24T07:05:00Z");
        if parked {
            far["state"] = json!("parked");
        }
        out_of_reach(&shared, "0e99", far);
        let mut under_old = line(1, ITS, "question");
        under_old["from"] = json!("OLD002");
        wakes_none(&shared, &[under_old]).await;
        let mut asked = line(2, ITS, "question");
        asked["from"] = json!("LEAD01");
        let asked = lands(&shared, &asked).await;
        assert_eq!(
            woken_for(&wake),
            Some(asked),
            "a question under the name the seat says, its park ended: {parked}"
        );
    }
}

// And its word of who led it is an ended session's: below that of
// one out of reach that says nothing of an end, whichever the node
// reads first.
#[tokio::test]
async fn news_of_a_session_out_of_reach_is_its_leaders_though_one_there_that_ended_named_another() {
    for ended_as in ["0e99", "0011"] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (shared, _holdings) = grouped_worker_machine(dir.path()).await;
        let (_, wake, _) = hold_of(&shared);
        let mut ended = presence(ended_as, "7WRKR1");
        ended["orchestratedBy"] = json!("OTHER1");
        ended["ended"] = json!("2026-11-24T07:05:00Z");
        out_of_reach(&shared, ended_as, ended);
        let mut led = presence("0a11", "7WRKR1");
        led["orchestratedBy"] = json!("3WRKR5");
        out_of_reach(&shared, "0a11", led);
        let told = lands(&shared, &news(0)).await;
        assert_eq!(
            woken_for(&wake),
            Some(told),
            "news of the session out of reach, read beside {ended_as}, which said it ended"
        );
    }
}

// And of two sessions that list one address, what the one in reach
// says of who leads it is read over the word of the one out of
// reach: its news wakes the leader it names, whatever the other
// said of another, read after it or, by its other id, before it.
#[tokio::test]
async fn news_of_a_session_in_reach_is_its_leaders_though_one_out_of_reach_named_another() {
    for far_as in ["0e99", "0011"] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (shared, _holdings) = grouped_worker_machine(dir.path()).await;
        let (_, wake, _) = hold_of(&shared);
        let mut far = presence(far_as, "7WRKR1");
        far["orchestratedBy"] = json!("OTHER1");
        out_of_reach(&shared, far_as, far);
        let mut led = presence("0a11", "7WRKR1");
        led["orchestratedBy"] = json!("3WRKR5");
        shared.store.start_elsewhere("0a11", "tern", led);
        shared.read_sessions();
        let told = lands(&shared, &news(0)).await;
        assert_eq!(
            woken_for(&wake),
            Some(told),
            "news of the session in reach, read beside {far_as}, out of reach"
        );
    }
}

// The other way about: a session in reach that says none leads it
// is led by none, whatever one out of reach that lists its address
// says. Its news wakes no seat as a leader's, until it says itself
// that the seat leads it.
#[tokio::test]
async fn news_of_a_session_in_reach_that_says_none_leads_it_is_no_leaders_by_a_word_out_of_reach() {
    for far_as in ["0e99", "0011"] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (shared, _holdings) = grouped_worker_machine(dir.path()).await;
        let (_, wake, _) = hold_of(&shared);
        let mut far = presence(far_as, "7WRKR1");
        far["orchestratedBy"] = json!("3WRKR5");
        out_of_reach(&shared, far_as, far);
        shared
            .store
            .start_elsewhere("0a11", "tern", presence("0a11", "7WRKR1"));
        shared.read_sessions();
        wakes_none(&shared, &[news(0)]).await;
        let mut led = presence("0a11", "7WRKR1");
        led["orchestratedBy"] = json!("3WRKR5");
        shared.store.start_elsewhere("0a11", "tern", led);
        shared.read_sessions();
        let told = lands(&shared, &news(1)).await;
        assert_eq!(
            woken_for(&wake),
            Some(told),
            "its news once it says itself that the seat leads it, beside {far_as} out of reach"
        );
    }
}

// Our council on the change that ranked a leader's word (000121, 10
// December 2026): the rank took any word a session says of who
// leads it as naming a leader, an empty one and one too long or
// too broken to name a session among them, though a seat that says
// such a word is led by none. A session that says one says nothing
// of who leads another beside it: read after a session that names
// its leader at an address both list, it hides that word no more
// than one that says none.
#[tokio::test]
async fn news_of_a_session_is_its_leaders_though_one_beside_it_says_a_word_that_names_none() {
    let (long, wide) = ("o".repeat(65), "\u{e9}".repeat(33));
    let words = ["", "7WRKR1 and more", "7WRKR1\tmore", "7WRKR1\nmore"];
    for word in words.into_iter().chain([long.as_str(), wide.as_str()]) {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (shared, _holdings) = grouped_worker_machine(dir.path()).await;
        let (_, wake, _) = hold_of(&shared);
        let mut led = presence("0a11", "7WRKR1");
        led["orchestratedBy"] = json!("3WRKR5");
        shared.store.start_elsewhere("0a11", "tern", led);
        let mut beside = presence("0b22", "7WRKR1");
        beside["orchestratedBy"] = json!(word);
        shared.store.start_elsewhere("0b22", "tern", beside);
        shared.read_sessions();
        let told = lands(&shared, &news(0)).await;
        assert_eq!(
            woken_for(&wake),
            Some(told),
            "news of the session that names the seat, beside one that says {} bytes",
            word.len()
        );
    }
}
