//! Which steers waiting unread in an inbox count. A park wakes no
//! parked session, so of the acts a node delivers it alone goes
//! uncounted. A file that can't be read, or holds no steer, is
//! counted, since what it asks can't be told.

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

#[test]
fn of_the_acts_a_node_delivers_only_a_park_goes_uncounted() {
    for act in ACTS {
        assert_eq!(
            counted(&json!({"act": act}).to_string()),
            usize::from(act != PARK),
            "whether a {act} waiting unread counts"
        );
    }
    let park = json!({"act": PARK, "at": "2026-11-24T22:00:00.000Z", "from": "OAR001"});
    assert_eq!(
        counted(&park.to_string()),
        0,
        "a park as a node delivers it counts for none"
    );
    assert_eq!(
        counted(&json!({"text": "carry on"}).to_string()),
        1,
        "words count"
    );
    for left in ["", "[]", "{\"act\": 7}"] {
        assert_eq!(counted(left), 1, "{left:?} waiting unread counts");
    }
    if rustix::process::geteuid().is_root() {
        eprintln!("asleep.rs: uid 0 reads any file, so a park that can't be read went unasked");
        return;
    }
    let (inboxes, shut) = holding(&park.to_string());
    fs::set_permissions(&shut, fs::Permissions::from_mode(0o000)).expect("shut");
    assert_eq!(
        unread(inboxes.path(), "AB12").expect("the inbox is read"),
        1,
        "a park that can't be read counts, as no steer read"
    );
}
