//! A lane a worker's session sprouts with no repository. Asked by the
//! word `none` where its hold's tree holds nothing so named, it begins
//! below no tree: in a folder of its own this node makes, where its
//! sessions run as the node's account, and in their account's home,
//! with nothing made, where they run as another, as a room's do. A
//! folder so named in the tree is meant before the word, and on a
//! room beside the word is a folder still.
//! As a zone there, the word asks that machine for a folder of the
//! lane's own and no tree.
//!
//! The person, 10 December 2026: "it is possible that I will something
//! need to sprout something with no repo associated with it".

use std::os::unix::fs::PermissionsExt as _;

use super::beside::{a_machine, fenced_by, skiff_beside_machines, sprouts};
use super::what_works::WITHIN_ITS_TREE;
use super::*;

/// What a lane asked for by `folder`, and nothing else beside its
/// words, is answered on `machine`.
async fn sprouts_in(machine: &Shared<Memory>, folder: &str) -> Result<Started, String> {
    sprouts(
        machine,
        json!({"words": ["plan the trip"], "folder": folder}),
    )
    .await
}

// A seat's session asked `mycelium sprout --in none` on 11 December
// 2026 and was answered that `none` in its tree isn't there, so it
// sprouted nothing: the worker socket knew the word only as a folder
// within its asker's tree, where the person's own sprout begins such
// work in a folder of its own.
#[tokio::test]
async fn a_lane_sprouted_with_no_repository_begins_in_a_folder_of_its_own() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (machine, given, _) = a_machine(dir.path(), "skiff");
    let home = dir.path().join("worker");
    let mut began = Vec::new();
    for word in ["none", "None"] {
        let started = match sprouts_in(&machine, word).await {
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

// A worker's launcher runs its sessions as an account of their own, whose
// home this node's account can't write. There nothing is made, and the lane
// begins in that home, as a worker's sessions with no tree do and as the
// person's own sprout with no repository does there.
#[tokio::test]
async fn where_sessions_run_as_another_account_it_begins_in_that_accounts_home() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut machine, _, _) = a_machine(dir.path(), "skiff");
    let own = rustix::process::geteuid().as_raw();
    machine.launches_as = Some(u32::MAX - 2 - own % 2);
    let home = dir.path().join("worker");
    match sprouts_in(&machine, "none").await {
        Ok(started) => assert_eq!(started.folder, home, "in its sessions' home"),
        Err(why) => panic!("on a room a lane with no repository begins at home: {why}"),
    }
    assert_eq!(
        fs::read_dir(&home).expect("read").count(),
        0,
        "and nothing is made there"
    );
}

// The word asks for no repository only where nothing in the tree is
// so named: a folder `none` within its hold's tree is meant before
// it, as it was before the word meant anything.
#[tokio::test]
async fn a_folder_named_none_in_its_holds_tree_is_meant_before_the_word() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (machine, _, _) = a_machine(dir.path(), "skiff");
    let named = dir.path().join("none");
    fs::create_dir(&named).expect("a folder of that name");
    let named = fs::canonicalize(&named).expect("it is there");
    match sprouts_in(&machine, "none").await {
        Ok(started) => assert_eq!(started.folder, named, "in the folder so named"),
        Err(why) => panic!("a folder named none in its tree is begun in: {why}"),
    }
    assert!(
        fs::symlink_metadata(dir.path().join("worker/.local")).is_err(),
        "and no folder of its own is made"
    );
}

// What the tree holds by that name is meant before the word whatever
// it is: a file so named isn't a folder, and a link so named that
// leads nowhere isn't there. Each is refused as a folder named, with
// nothing begun and no folder of its own made, so the word never
// begins a lane beside something its asker's tree calls `none`.
#[tokio::test]
async fn a_file_or_a_link_to_nothing_named_none_is_refused_as_a_folder_named() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (machine, given, _) = a_machine(dir.path(), "skiff");
    let named = dir.path().join("none");
    fs::write(&named, "a file").expect("a file of that name");
    match sprouts_in(&machine, "none").await {
        Err(why) => assert!(
            why.contains("none isn't a folder"),
            "a file named none is no folder: {why}"
        ),
        Ok(started) => panic!("a file named none is meant, and is no folder: {started:?}"),
    }
    fs::remove_file(&named).expect("the file is taken away");
    std::os::unix::fs::symlink(dir.path().join("gone"), &named).expect("a link to nothing");
    match sprouts_in(&machine, "none").await {
        Err(why) => assert!(
            why.contains("none isn't there"),
            "a link named none that leads nowhere isn't there: {why}"
        ),
        Ok(started) => panic!("a link named none is meant, and leads nowhere: {started:?}"),
    }
    assert!(!given.exists(), "and nothing was started");
    assert!(
        fs::symlink_metadata(dir.path().join("worker/.local")).is_err(),
        "and no folder of its own is made"
    );
}

// A lane with no repository is a sprout of its hold as any other: the
// node's log says who asked and from which hold, never the words,
// which are the work's; it is fenced as its room fences a sprout
// below its hold; and the book keeps it as a sprout of that hold,
// started by the cell that asked, so it ends when the hold does and
// counts toward that cell. A trial on a room (11 December 2026) read
// each of these from a live node's log and book.
#[tokio::test]
async fn a_lane_with_no_repository_is_logged_fenced_and_booked_as_a_sprout_of_its_hold() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (machine, given, _) = a_machine(dir.path(), "skiff");
    let started = match sprouts_in(&machine, "none").await {
        Ok(started) => started,
        Err(why) => panic!("a lane begins with no repository: {why}"),
    };
    let log = crate::lines::said();
    assert!(
        (log.iter()).any(|line| line == "4UHC5Q in 5e551011 sprouts a lane with no repository"),
        "the log says who sprouts it and from which hold: {log:?}"
    );
    assert!(
        !log.iter().any(|line| line.contains("plan the trip")),
        "and never its words: {log:?}"
    );
    assert_eq!(
        fenced_by(&given),
        Some("FENCED=fence"),
        "fenced as a room fences a sprout below its hold"
    );
    let book = dir.path().join("mycelium").join("starts.jsonl");
    let kept = fs::read_to_string(&book).expect("a book");
    let line: Value = kept
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .find(|line| line["held"] == json!(started.held))
        .expect("the book keeps its start");
    assert_eq!(
        (&line["by"], &line["sprouted_from"], &line["started_by"]),
        (
            &json!({"Agent": "fence"}),
            &json!("5e551011"),
            &json!("4UHC5Q")
        ),
        "booked at that fence, a sprout of its hold, counted toward its cell: {line}"
    );
}

// Only the bare word asks: a path that ends in it names a folder,
// refused where the tree hasn't it, with nothing begun.
#[tokio::test]
async fn a_path_ending_in_the_word_names_a_folder_still() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (machine, given, _) = a_machine(dir.path(), "skiff");
    fs::create_dir(dir.path().join("below")).expect("a folder in its tree");
    for folder in ["./none", "below/none"] {
        match sprouts_in(&machine, folder).await {
            Err(why) => {
                assert!(
                    why.contains("none isn't there"),
                    "{folder} is a folder its tree hasn't: {why}"
                );
                let ending = format!("sprouts nothing there{WITHIN_ITS_TREE}");
                assert!(
                    why.ends_with(&ending),
                    "{folder} is refused ending on the sprout that works: {why}"
                );
            }
            Ok(started) => panic!("{folder} names a folder it hasn't: {started:?}"),
        }
    }
    assert!(!given.exists(), "and nothing was started");
}

// On a worker beside, the asker's tree isn't there and a lane begins in a
// tree cut for a zone, so the word is a folder still: refused as any folder
// named with a worker, before that machine is asked anything.
#[tokio::test]
async fn on_a_machine_beside_the_word_is_a_folder_and_refused_as_one() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (machine, _, _) = skiff_beside_machines(dir.path());
    let tern = machine.asks.starting_as("tern", "7e7e7e7e");
    let asked = json!({"words": ["plan the trip"], "on": "tern", "folder": "none"});
    match sprouts(&machine, asked).await {
        Err(why) => assert!(
            why.contains("a sprout on tern names no folder"),
            "a folder named with a room is refused: {why}"
        ),
        Ok(started) => panic!("the word names no zone a room cuts: {started:?}"),
    }
    assert!(
        tern.lock().expect("what tern was asked").is_empty(),
        "and tern is asked nothing"
    );
}

// Only the bare word is no zone: a zone whose path ends in it is one
// a tree is cut for on the machine named, its session told nothing of
// having no repository.
#[tokio::test]
async fn beside_a_zone_whose_path_only_ends_in_the_word_is_a_zone_still() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _, _) = skiff_beside_machines(dir.path());
    let tern = skiff.asks.starting_as("tern", "7e7e7e7e");
    let asked = json!({"words": ["plan the trip"], "on": "tern", "zone": "areas/none"});
    if let Err(why) = sprouts(&skiff, asked).await {
        panic!("a zone whose path ends in the word is asked of tern: {why}");
    }
    let asked = tern.lock().expect("what tern was asked").clone();
    let [start] = asked.as_slice() else {
        panic!("tern is asked one start: {asked:?}");
    };
    assert_eq!(
        (start.folder.as_deref(), start.zone.as_deref()),
        (None, Some(Path::new("areas/none"))),
        "in a tree tern cuts for the zone, and no folder: {start:?}"
    );
    let told = |word: &String| word.contains("asked for with no repository");
    assert!(
        !start.command.iter().any(told),
        "its session told nothing of having no repository: {start:?}"
    );
}

// The word named as a zone on a machine beside asks there what it
// asks here: the start names a folder of the lane's own, by an id
// made here, and no zone, as the person's own sprout with no
// repository on a machine named does. A node that knows no such word
// would look for it as a zone, so naming none is what has the machine
// it lands on cut no tree whatever build its node is.
#[tokio::test]
async fn beside_the_word_as_a_zone_asks_a_folder_of_the_lanes_own_and_no_tree() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, given, _) = skiff_beside_machines(dir.path());
    let tern = skiff.asks.starting_as("tern", "7e7e7e7e");
    let wren = skiff.asks.starting_as("wren", "3e3e3e3e");
    let mut named = Vec::new();
    for (machine, word, asks) in [("tern", "none", &tern), ("wren", "None", &wren)] {
        let asked = json!({"words": ["plan the trip"], "on": machine, "zone": word});
        if let Err(why) = sprouts(&skiff, asked).await {
            panic!("asked for {word} on {machine}, a lane begins with no repository: {why}");
        }
        let asked = asks.lock().expect("what it was asked").clone();
        let [start] = asked.as_slice() else {
            panic!("{machine} is asked one start: {asked:?}");
        };
        assert_eq!(
            start.zone, None,
            "{machine} is named no zone, so it cuts no tree: {start:?}"
        );
        let own = start.folder.as_deref().and_then(crate::sprout::own_id);
        assert!(
            own.is_some(),
            "{machine} is named a folder of the lane's own, by a sprout's id: {start:?}"
        );
        let told = |word: &String| {
            word.contains("plan the trip") && word.contains("asked for with no repository")
        };
        assert!(
            start.command.iter().any(told),
            "its session is told its words, and after them that it has no repository: {start:?}"
        );
        assert!(
            crate::sprout::is_a_sprouts(&start.command) && start.strict,
            "by a sprout's own command, begun only where it is named: {start:?}"
        );
        assert_eq!(
            start.work.fence.as_ref().map(|fence| fence.kind),
            Some(crate::placement::FenceKind::Fence),
            "declaring the agent fence, as any lane beside does: {start:?}"
        );
        named.push(start.folder.clone());
    }
    assert_ne!(named[0], named[1], "each a folder no other lane has");
    let log = crate::lines::said();
    for machine in ["tern", "wren"] {
        let line = format!("4UHC5Q in 5e551011 sprouts a lane on {machine}, with no repository");
        assert!(
            log.contains(&line),
            "the log says the lane on {machine} has no repository: {log:?}"
        );
    }
    assert!(
        !log.iter().any(|said| said.contains("in a tree cut there")),
        "and of no tree cut for it: {log:?}"
    );
    assert!(!given.exists(), "and nothing is started on skiff");
}
