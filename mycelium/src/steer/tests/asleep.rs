//! Which steers waiting unread in an inbox count. A node wakes no
//! parked session for a park dated no later than its clock, so of
//! the acts it delivers such a park alone goes uncounted. A file
//! that can't be read, or holds no steer, is counted, since what it
//! asks can't be told.

use std::os::unix::fs::PermissionsExt;

use super::*;

/// A folder of inboxes where one file waits in AB12's, holding `left`,
/// and that file.
fn holding(left: &str) -> (tempfile::TempDir, PathBuf) {
    let inboxes = inboxes();
    let inbox = inboxes.path().join("AB12");
    fs::create_dir_all(&inbox).expect("an inbox");
    let file = inbox.join("left.json");
    fs::write(&file, left).expect("a steer left");
    (inboxes, file)
}

/// How many steers count as unread for AB12 where a file holding
/// `left` alone waits in its inbox.
fn counted(left: &str) -> usize {
    let (inboxes, _) = holding(left);
    unread(inboxes.path(), "AB12").expect("the inbox is read")
}

/// A time before now.
const PAST: &str = "2020-01-01T00:00:00Z";

#[test]
fn of_the_acts_a_node_delivers_only_a_park_dated_no_later_than_now_goes_uncounted() {
    // An again goes uncounted whenever it is dated (again.rs), and
    // so does a laid (laid.rs).
    for act in ACTS {
        assert_eq!(
            counted(&json!({"act": act, "at": PAST}).to_string()),
            usize::from(act != PARK && act != AGAIN && act != "laid"),
            "whether a {act} dated before now, waiting unread, counts"
        );
    }
    assert_eq!(
        counted(&json!({"act": PARK, "at": "2020-01-01T00:00:00.000Z"}).to_string()),
        0,
        "a park dated before now to the millisecond goes uncounted"
    );
    for at in [
        json!("2999-01-01T00:00:00Z"),
        json!("2020"),
        json!("t"),
        json!(7),
    ] {
        assert_eq!(
            counted(&json!({"act": PARK, "at": at}).to_string()),
            1,
            "a park whose `at` is {at} counts"
        );
    }
    assert_eq!(
        counted(&json!({"act": PARK}).to_string()),
        1,
        "a park that says no time counts"
    );
    for left in ["", "[]", "{\"act\": 7, \"at\": \"2020-01-01T00:00:00Z\"}"] {
        assert_eq!(counted(left), 1, "{left:?} waiting unread counts");
    }
    let park = json!({"act": PARK, "at": PAST, "from": "OAR001"});
    let (inboxes, left) = holding(&park.to_string());
    let words = json!({"text": "carry on", "at": PAST});
    fs::write(left.with_file_name("more.json"), words.to_string()).expect("words left");
    assert_eq!(
        unread(inboxes.path(), "AB12").expect("the inbox is read"),
        1,
        "words beside a park count, and the park for none"
    );
    if rustix::process::geteuid().is_root() {
        eprintln!("asleep.rs: uid 0 reads any file, so a park that can't be read went unasked");
        return;
    }
    fs::set_permissions(&left, fs::Permissions::from_mode(0o000)).expect("shut");
    assert_eq!(
        unread(inboxes.path(), "AB12").expect("the inbox is read"),
        2,
        "a park that can't be read counts, as no steer read"
    );
}

#[test]
fn a_park_leaves_a_session_asleep_from_the_time_it_says() {
    let times = [
        ["2026-12-14T10:00:00Z", "2026-12-14T12:00:00+02:00"],
        ["2026-12-14T10:00:00.257Z", "2026-12-14T12:00:00.257+02:00"],
    ];
    for [zulu, offset] in times {
        let said: jiff::Timestamp = zulu.parse().expect("a time");
        let before = said - jiff::SignedDuration::from_millis(1);
        for at in [zulu, offset] {
            let park = json!({"act": PARK, "at": at});
            let park: Map<String, Value> = serde_json::from_value(park).expect("an object");
            assert!(
                waking::asleep(&park, said),
                "a park dated {at} leaves a session asleep at the time it says"
            );
            assert!(
                !waking::asleep(&park, before),
                "a park dated {at} leaves none asleep a millisecond before it"
            );
        }
    }
}
