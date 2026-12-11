//! A lane a worker's session sprouts with no repository. Asked by the
//! word `none` where its hold's tree holds nothing so named, it begins
//! below no tree: in a folder of its own this node makes, where its
//! sessions run as the node's account, and in their account's home,
//! with nothing made, where they run as another, as a room's do. A
//! folder so named in the tree is meant before the word, and on a
//! room beside the word is a folder still.
//!
//! The person, 10 December 2026: "it is possible that I will something
//! need to sprout something with no repo associated with it".

use std::os::unix::fs::PermissionsExt as _;

use super::beside::{a_room, sprouts};
use super::*;

/// What a lane asked for by `folder`, and nothing else beside its
/// words, is answered on `room`.
async fn sprouts_in(room: &Shared<Memory>, folder: &str) -> Result<Started, String> {
    sprouts(room, json!({"words": ["plan the trip"], "folder": folder})).await
}

// A seat's session asked `mycelium sprout --in none` on 11 December
// 2026 and was answered that `none` in its tree isn't there, so it
// sprouted nothing: the worker socket knew the word only as a folder
// within its asker's tree, where the person's own sprout begins such
// work in a folder of its own.
#[tokio::test]
async fn a_lane_sprouted_with_no_repository_begins_in_a_folder_of_its_own() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (room, given, _) = a_room(dir.path(), "skiff");
    let home = dir.path().join("worker");
    let mut began = Vec::new();
    for word in ["none", "None"] {
        let started = match sprouts_in(&room, word).await {
            Ok(started) => started,
            Err(why) => panic!("asked for {word}, a lane begins with no repository: {why}"),
        };
        let own = started.folder.strip_prefix(&home).map(Path::to_owned);
        assert!(
            own.is_ok_and(|own| crate::sprout::own_id(&own).is_some()),
            "in a folder of its own, by a sprout's id, under its sessions' home: {}",
            started.folder.display()
        );
        let open_to = fs::symlink_metadata(&started.folder)
            .expect("the folder is there")
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(
            open_to, 0o700,
            "which this node made, closed to every other account"
        );
        began.push(started.folder);
    }
    assert_ne!(began[0], began[1], "each in a folder no other lane has");
    let ran = fs::read_to_string(&given).expect("the holder was started");
    assert!(
        ran.contains("plan the trip") && ran.contains("asked for with no repository"),
        "told its words, and after them that it has no repository: {ran}"
    );
    assert!(
        ran.lines().any(|word| word == "--exactly"),
        "begun only in its folder as judged: {ran}"
    );
    assert!(
        fs::symlink_metadata(dir.path().join("none")).is_err(),
        "and nothing of that name is made in its hold's tree"
    );
}

// A room's launcher runs its sessions as an account of their own,
// whose home this node's account can't write. There nothing is made,
// and the lane begins in that home, as a room's sessions with no tree
// do and as the person's own sprout with no repository does there.
#[tokio::test]
async fn where_sessions_run_as_another_account_it_begins_in_that_accounts_home() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut room, _, _) = a_room(dir.path(), "skiff");
    let own = rustix::process::geteuid().as_raw();
    room.launches_as = Some(u32::MAX - 2 - own % 2);
    let home = dir.path().join("worker");
    match sprouts_in(&room, "none").await {
        Ok(started) => assert_eq!(started.folder, home, "in its sessions' home"),
        Err(why) => panic!("on a room a lane with no repository begins at home: {why}"),
    }
    assert_eq!(
        fs::read_dir(&home).expect("read").count(),
        0,
        "and nothing is made there"
    );
}
