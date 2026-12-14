//! Which steers waiting unread in an inbox count. A pause and a park
//! with no words beside them wake no parked session, so of the acts a
//! node delivers only those two go uncounted. A file that can't be
//! read, or holds no steer, is counted, since what it asks can't be
//! told.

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
fn of_the_acts_a_node_delivers_only_a_pause_and_a_park_go_uncounted() {
    let asleep = ["pause", PARK];
    for act in ACTS {
        assert_eq!(
            counted(&json!({"act": act}).to_string()),
            usize::from(!asleep.contains(&act)),
            "whether a {act} waiting unread counts"
        );
    }
    for act in asleep {
        let worded = json!({"act": act, "text": "not that"});
        assert_eq!(
            counted(&worded.to_string()),
            1,
            "a {act} with words beside it counts, as words do"
        );
        let blank = json!({"act": act, "text": " \t\n"});
        assert_eq!(
            counted(&blank.to_string()),
            0,
            "a {act} beside blank words counts for none"
        );
    }
    let unworded = json!({"act": "pause", "text": 7});
    assert_eq!(
        counted(&unworded.to_string()),
        0,
        "a pause beside a `text` that is no string counts for none"
    );
    let talked = json!({"act": "pause", "id": "t-1", "from": "joel"});
    assert_eq!(
        counted(&talked.to_string()),
        0,
        "a pause that opens a talk counts for none"
    );
    let odd = json!({"act": "pause", "text": "\u{85}"});
    assert_eq!(
        counted(&odd.to_string()),
        1,
        "a pause beside a blank that is not ASCII counts, as its session may read words"
    );
    assert_eq!(
        counted(&json!({"text": "carry on"}).to_string()),
        1,
        "words count"
    );
    for left in ["", "[]", "{\"act\": 7}"] {
        assert_eq!(counted(left), 1, "{left:?} waiting unread counts");
    }
    // No mode stops uid 0 reading a file, so there this is not asked.
    if !rustix::process::geteuid().is_root() {
        let (inboxes, shut) = holding(&json!({"act": "pause"}).to_string());
        fs::set_permissions(&shut, fs::Permissions::from_mode(0o000)).expect("shut");
        assert_eq!(
            unread(inboxes.path(), "AB12").expect("the inbox is read"),
            1,
            "a pause that can't be read counts, as no steer read"
        );
    }
}
