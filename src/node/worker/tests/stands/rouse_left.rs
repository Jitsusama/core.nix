//! Which names a session out of reach has left, as a room's node
//! reads a leader's names and a leader's word: each one a session
//! that ended went by, where that one's presence was written
//! later than its own. Each presence says when it was written,
//! and only that is read: a session in reach has left none, and a
//! time that does not read tells of none left.

use serde_json::{Value, json};

use super::super::presence;
use super::rouse::{hold_of, lands, line, woken_for};
use super::rouse_home::{ITS, goes_by_elsewhere, grouped_room, led_room};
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
// waits says nothing new, so the time its presence says stands
// still, and a helper that listed its quest's address beside it
// and ended later took nothing from it.
#[tokio::test]
async fn a_session_in_reach_that_waits_lends_each_name_though_one_that_ended_later_went_by_it() {
    for helper in ["0e99", "0011"] {
        let room = tempfile::tempdir().expect("a temporary folder");
        let (shared, _holdings) = led_room(room.path(), Some("LEAD01")).await;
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
        let room = tempfile::tempdir().expect("a temporary folder");
        let (shared, _holdings) = grouped_room(room.path()).await;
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
        let room = tempfile::tempdir().expect("a temporary folder");
        let (shared, _holdings) = led_room(room.path(), Some("LEAD01")).await;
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
