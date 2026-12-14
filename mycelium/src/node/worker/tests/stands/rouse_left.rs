//! Which names a session out of reach has left, as a room's node
//! reads a leader's names and a leader's word: each one a session
//! that ended went by, where that one's presence was written
//! later than its own. A name it lends is told left in whatever
//! letters the ended one listed it, and its word of who leads one
//! only where that one listed it letter for letter, as news finds
//! its sender. Each presence says when it was written,
//! and only that is read: a session in reach has left none, and a
//! time that does not read tells of none left.

use serde_json::{Value, json};

use super::super::presence;
use super::rouse::{hold_of, lands, line, woken_for};
use super::rouse_home::{
    ITS, goes_by_elsewhere, grouped_worker_machine, led_worker_machine, wakes_none,
};
use super::rouse_leads::{news, out_of_reach};
use crate::node::Shared;
use crate::store::memory::Memory;

/// When the presence each case lays says it was written, unless
/// the case says another time.
const WRITTEN: &str = "2026-11-24T07:00:00Z";

/// Five minutes after [`WRITTEN`].
const LATER: &str = "2026-11-24T07:05:00Z";

/// Has session `id` have ended on this machine as `said`, its
/// presence written at `at` where that says a time and saying none
/// otherwise, and the node judge its sessions.
fn ended_here(shared: &Shared<Memory>, id: &str, mut said: Value, at: Option<&str>) {
    written(&mut said, at);
    shared.store.start_here(id, said, false);
    shared.read_sessions();
}

/// Has the presence `said` say it was written at `at`, or say no
/// time where that is none.
fn written(said: &mut Value, at: Option<&str>) {
    said["at"] = at.map_or(Value::Null, |at| json!(at));
}

// Our council on the change that read a park an earlier boot wrote
// as out of reach (000124, 10 December 2026): a session out of
// reach lends each name it lists that none in reach goes by, and
// one such name may be an address it left to a session that has
// since ended. Only a session out of reach may have ended unseen,
// so only such a one can have left a name. One in reach that
// waits may say nothing new, so the time its presence says may
// stand still, and a helper that listed its quest's address beside it
// and ended later took nothing from it.
#[tokio::test]
async fn a_session_in_reach_that_waits_lends_each_name_though_one_that_ended_later_went_by_it() {
    for helper in ["0e99", "0011"] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (shared, _holdings) = led_worker_machine(dir.path(), Some("LEAD01")).await;
        let (_, wake, _) = hold_of(&shared);
        goes_by_elsewhere(&shared, "0a11", &["LEAD01", "QST004"]);
        ended_here(&shared, helper, presence(helper, "QST004"), Some(LATER));
        let mut asked = line(1, ITS, "question");
        asked["from"] = json!("QST004");
        let asked = lands(&shared, &asked).await;
        assert_eq!(
            woken_for(&wake),
            Some(asked),
            "a question under a name its leader in reach lists, beside the ended {helper}"
        );
    }
}

// And its word of who leads it is read over that helper's, at the
// address they both list.
#[tokio::test]
async fn news_of_a_session_in_reach_that_waits_is_its_leaders_though_one_that_ended_later_named_another()
 {
    for helper in ["0e99", "0011"] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (shared, _holdings) = grouped_worker_machine(dir.path()).await;
        let (_, wake, _) = hold_of(&shared);
        let mut led = presence("0a11", "7WRKR1");
        led["orchestratedBy"] = json!("3WRKR5");
        shared.store.start_elsewhere("0a11", "tern", led);
        let mut ended = presence(helper, "7WRKR1");
        ended["orchestratedBy"] = json!("OTHER1");
        ended_here(&shared, helper, ended, Some(LATER));
        let told = lands(&shared, &news(0)).await;
        assert_eq!(
            woken_for(&wake),
            Some(told),
            "news of the session in reach, read beside the ended {helper}"
        );
    }
}

// What tells a name left is the time each presence says, read as
// a time and not as its letters. An end that is no later leaves
// the name lent, and so does a time either does not say or that
// reads as none: a seat woken once for a name its leader left
// costs less than one that sleeps on its leader's question.
#[tokio::test]
async fn a_name_a_session_out_of_reach_lists_is_lent_where_no_later_end_is_read_beside_it() {
    for (far_at, ended_at) in [
        (Some(WRITTEN), Some("2026-11-24T06:55:00Z")),
        (Some(WRITTEN), Some(WRITTEN)),
        // Half past six by the clock the others read by, though
        // its letters sort after theirs.
        (Some(WRITTEN), Some("2026-11-24T08:30:00+02:00")),
        (Some("soon"), Some(LATER)),
        (Some(WRITTEN), Some("later")),
        (Some(WRITTEN), None),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (shared, _holdings) = led_worker_machine(dir.path(), Some("LEAD01")).await;
        let (_, wake, _) = hold_of(&shared);
        let mut far = presence("0a11", "LEAD01");
        far["addresses"] = json!(["LEAD01", "OLD002"]);
        written(&mut far, far_at);
        out_of_reach(&shared, "0a11", far);
        ended_here(&shared, "0b22", presence("0b22", "OLD002"), ended_at);
        let mut asked = line(1, ITS, "question");
        asked["from"] = json!("OLD002");
        let asked = lands(&shared, &asked).await;
        assert_eq!(
            woken_for(&wake),
            Some(asked),
            "a question under a name of its leader written at {far_at:?}, \
             beside one that ended at {ended_at:?}"
        );
    }
}

// The same council: a session out of reach may have left a name to
// one that took it up and has since ended, and an ended session
// goes by no name, so nothing in reach went by the name and the
// one out of reach lent it still: a question under an address its
// leader left woke the seat. A name it listed is left once a
// session that ended went by it, in whatever letters, and says a
// later time than its own, whichever the node reads first; each
// other name it lends still.
#[tokio::test]
async fn a_name_a_session_out_of_reach_left_to_one_that_ended_later_is_lent_no_more() {
    // Seven by the clock the others read by, in letters that sort
    // after five past seven.
    for (far_as, far_at) in [
        ("0e99", WRITTEN),
        ("0011", WRITTEN),
        ("0e99", "2026-11-24T09:00:00+02:00"),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (shared, _holdings) = led_worker_machine(dir.path(), Some("LEAD01")).await;
        let (_, wake, _) = hold_of(&shared);
        let mut far = presence(far_as, "LEAD01");
        far["addresses"] = json!(["LEAD01", "OLD002", "ALT003"]);
        written(&mut far, Some(far_at));
        out_of_reach(&shared, far_as, far);
        ended_here(&shared, "0a11", presence("0a11", "old002"), Some(LATER));
        let mut under_old = line(1, ITS, "question");
        under_old["from"] = json!("OLD002");
        wakes_none(&shared, &[under_old]).await;
        let mut asked = line(2, ITS, "question");
        asked["from"] = json!("ALT003");
        let asked = lands(&shared, &asked).await;
        assert_eq!(
            woken_for(&wake),
            Some(asked),
            "a question under a name {far_as}, written at {far_at}, lists and left to none"
        );
    }
}

// And where the name it left is the one a seat says leads it, it
// holds that name for the seat no more, so it lends the seat none
// of its others: the seat is woken by the name it says alone.
#[tokio::test]
async fn a_session_out_of_reach_that_left_the_name_another_says_lends_that_other_none() {
    for far_as in ["0e99", "0011"] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (shared, _holdings) = led_worker_machine(dir.path(), Some("LEAD01")).await;
        let (_, wake, _) = hold_of(&shared);
        let mut far = presence(far_as, "LEAD01");
        far["addresses"] = json!(["LEAD01", "ALT003"]);
        out_of_reach(&shared, far_as, far);
        ended_here(&shared, "0a11", presence("0a11", "LEAD01"), Some(LATER));
        let mut under_other = line(1, ITS, "question");
        under_other["from"] = json!("ALT003");
        wakes_none(&shared, &[under_other]).await;
        let mut asked = line(2, ITS, "question");
        asked["from"] = json!("LEAD01");
        let asked = lands(&shared, &asked).await;
        assert_eq!(
            woken_for(&wake),
            Some(asked),
            "a question under the name the seat says, beside {far_as} that left it"
        );
    }
}

// Nor is its word of who leads an address it left read, where the
// one that ended lists the address letter for letter: the word
// there is that of the session that took the address up and
// ended, whichever the node reads first.
#[tokio::test]
async fn news_of_a_session_that_ended_later_is_its_leaders_though_one_out_of_reach_named_another() {
    for far_as in ["0e99", "0011"] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (shared, _holdings) = grouped_worker_machine(dir.path()).await;
        let (_, wake, _) = hold_of(&shared);
        let mut far = presence(far_as, "7WRKR1");
        far["orchestratedBy"] = json!("OTHER1");
        out_of_reach(&shared, far_as, far);
        let mut ended = presence("0a11", "7WRKR1");
        ended["orchestratedBy"] = json!("3WRKR5");
        ended_here(&shared, "0a11", ended, Some(LATER));
        let told = lands(&shared, &news(0)).await;
        assert_eq!(
            woken_for(&wake),
            Some(told),
            "news of the session that ended later, read beside {far_as} out of reach"
        );
    }
}

// Of two sessions that ended listing one address, each naming a
// leader, the word read was that of the one the node read last,
// the greater id, which says nothing of which held the address
// last. It is that of the one whose presence says the later time,
// where each says one that reads, whichever is read last.
#[tokio::test]
async fn news_of_two_ended_sessions_is_the_leaders_the_one_written_later_named() {
    for (later_as, earlier_as) in [("0a11", "0b22"), ("0b22", "0a11")] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (shared, _holdings) = grouped_worker_machine(dir.path()).await;
        let (_, wake, _) = hold_of(&shared);
        let mut earlier = presence(earlier_as, "7WRKR1");
        earlier["orchestratedBy"] = json!("OTHER1");
        ended_here(&shared, earlier_as, earlier, Some(WRITTEN));
        let mut later = presence(later_as, "7WRKR1");
        later["orchestratedBy"] = json!("3WRKR5");
        ended_here(&shared, later_as, later, Some(LATER));
        let told = lands(&shared, &news(0)).await;
        assert_eq!(
            woken_for(&wake),
            Some(told),
            "news where {later_as}, written later, said the seat led it"
        );
    }
}

// Our council on the change that left such a name unlent (000126,
// 10 December 2026): a name is told left in whatever letters, and
// news finds its sender by an address a presence lists, letter for
// letter. Where the one that ended later lists the sender's very
// letters its word is the one read, whatever letters the one out of
// reach lists the address in.
#[tokio::test]
async fn news_is_read_by_the_word_of_the_one_that_ended_later_under_its_senders_letters() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _holdings) = grouped_worker_machine(dir.path()).await;
    let (_, wake, _) = hold_of(&shared);
    let mut far = presence("0e99", "7wrkr1");
    far["orchestratedBy"] = json!("OTHER1");
    out_of_reach(&shared, "0e99", far);
    let mut ended = presence("0a11", "7WRKR1");
    ended["orchestratedBy"] = json!("3WRKR5");
    ended_here(&shared, "0a11", ended, Some(LATER));
    let told = lands(&shared, &news(0)).await;
    assert_eq!(
        woken_for(&wake),
        Some(told),
        "news under the letters the ended one lists, beside one listing others"
    );
}

// The same council: the word under a name told left was dropped
// with it, in whatever letters, though the word of the one that
// ended is kept under the letters it lists alone. So where the one
// out of reach lists the sender's letters and the one that ended
// later lists the address in others, news found no word under its
// sender's letters and the seat slept on news of a session it
// leads. What the one out of reach says of who leads an address is
// read until one that ended later lists that address letter for
// letter. The two words sit under different letters, so no order
// of reading tells them apart, and the case lays one (our council
// 000130).
#[tokio::test]
async fn news_under_letters_no_later_end_lists_is_read_by_the_word_of_the_one_out_of_reach() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _holdings) = grouped_worker_machine(dir.path()).await;
    let (_, wake, _) = hold_of(&shared);
    let mut far = presence("0e99", "7WRKR1");
    far["orchestratedBy"] = json!("3WRKR5");
    out_of_reach(&shared, "0e99", far);
    let mut ended = presence("0a11", "7wrkr1");
    ended["orchestratedBy"] = json!("OTHER1");
    ended_here(&shared, "0a11", ended, Some(LATER));
    let told = lands(&shared, &news(0)).await;
    assert_eq!(
        woken_for(&wake),
        Some(told),
        "news under letters the one out of reach lists and the ended one does not"
    );
}

// Our council on the change that dropped such a word by its own
// letters (000129, 10 December 2026): the case above that lays the
// one out of reach under other letters than the news holds how a
// word is kept, not when one is dropped, and nothing held that
// alone. A word is kept under the letters its session lists and
// found by its sender's very letters, so one that lists the
// address in other letters says nothing of news under these.
#[tokio::test]
async fn news_finds_no_word_a_session_lists_under_other_letters_than_its_senders() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _holdings) = grouped_worker_machine(dir.path()).await;
    let mut far = presence("0e99", "7wrkr1");
    far["orchestratedBy"] = json!("3WRKR5");
    out_of_reach(&shared, "0e99", far);
    wakes_none(&shared, &[news(0)]).await;
}

// The same council: every case of a word laid the session out of
// reach with one address, so nothing held that its word is dropped
// name by name, as its names are lent. One that lists two, of
// which a later end took one letter for letter, still says who
// leads the other, and under the one it left the ended one's word
// is read.
#[tokio::test]
async fn a_session_out_of_reach_that_left_one_name_still_says_who_leads_another() {
    for (taken, far_says, ended_says) in [
        ("ALT002", "3WRKR5", "OTHER1"),
        ("7WRKR1", "OTHER1", "3WRKR5"),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (shared, _holdings) = grouped_worker_machine(dir.path()).await;
        let (_, wake, _) = hold_of(&shared);
        let mut far = presence("0e99", "7WRKR1");
        far["addresses"] = json!(["7WRKR1", "ALT002"]);
        far["orchestratedBy"] = json!(far_says);
        out_of_reach(&shared, "0e99", far);
        let mut ended = presence("0a11", taken);
        ended["orchestratedBy"] = json!(ended_says);
        ended_here(&shared, "0a11", ended, Some(LATER));
        let told = lands(&shared, &news(0)).await;
        assert_eq!(
            woken_for(&wake),
            Some(told),
            "news from 7WRKR1 where the one that ended later took {taken}"
        );
    }
}

// The same council, and our pair's read of that change: no case
// laid two later ends beside the one out of reach. Where one
// lists the sender's letters and another lists the address in
// others, the first drops the word and its own is read, whichever
// the node reads first.
#[tokio::test]
async fn of_two_later_ends_the_one_that_lists_the_senders_letters_says_who_leads_them() {
    for (exact_as, other_as) in [("0a11", "0b22"), ("0b22", "0a11")] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (shared, _holdings) = grouped_worker_machine(dir.path()).await;
        let (_, wake, _) = hold_of(&shared);
        let mut far = presence("0e99", "7WRKR1");
        far["orchestratedBy"] = json!("OTHER1");
        out_of_reach(&shared, "0e99", far);
        let mut other = presence(other_as, "7wrkr1");
        other["orchestratedBy"] = json!("OTHER1");
        ended_here(&shared, other_as, other, Some(LATER));
        let mut exact = presence(exact_as, "7WRKR1");
        exact["orchestratedBy"] = json!("3WRKR5");
        ended_here(&shared, exact_as, exact, Some(LATER));
        let told = lands(&shared, &news(0)).await;
        assert_eq!(
            woken_for(&wake),
            Some(told),
            "news where {exact_as} listed the sender's letters and {other_as} others"
        );
    }
}

// The same council: the word that stands under a left name is not
// always the later end's. Two ended words are ranked by whether
// each names a leader before the time each says, so an older ended
// one that names a leader is read over a later one that names
// none, though only the later one made the one out of reach leave
// the name. This holds what is read; whether the later end's none
// should stand is for the page's keeper to rule.
#[tokio::test]
async fn an_older_ended_word_that_names_a_leader_is_read_where_the_later_end_names_none() {
    for (older_as, later_as) in [("0a11", "0b22"), ("0b22", "0a11")] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (shared, _holdings) = grouped_worker_machine(dir.path()).await;
        let (_, wake, _) = hold_of(&shared);
        let mut far = presence("0e99", "7WRKR1");
        far["orchestratedBy"] = json!("OTHER1");
        out_of_reach(&shared, "0e99", far);
        let mut older = presence(older_as, "7WRKR1");
        older["orchestratedBy"] = json!("3WRKR5");
        ended_here(&shared, older_as, older, Some("2026-11-24T06:00:00Z"));
        ended_here(&shared, later_as, presence(later_as, "7WRKR1"), Some(LATER));
        let told = lands(&shared, &news(0)).await;
        assert_eq!(
            woken_for(&wake),
            Some(told),
            "news where {older_as} named the seat an hour before and {later_as} named none"
        );
    }
}
