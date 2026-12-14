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
fn of_the_acts_a_node_delivers_only_a_park_not_dated_ahead_goes_uncounted() {
    for act in ACTS {
        assert_eq!(
            counted(&json!({"act": act, "at": PAST}).to_string()),
            usize::from(act != PARK),
            "whether a {act} dated before now, waiting unread, counts"
        );
    }
    for at in [json!("2999-01-01T00:00:00Z"), json!("t"), json!(7)] {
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
