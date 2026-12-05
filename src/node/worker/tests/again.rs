//! The program a worker's session names for the hold it runs in: the
//! node finds the hold by the kernel's word for the asking process,
//! writes the command where its holder reads the program's own, and
//! names none for a process in no hold, for a hold it didn't say the
//! agent fence of, nor where its sessions run as the node's own
//! account.

use std::fs;

use serde_json::{Value, json};

use super::presence;
use super::reads::{client_of, room_below};

// On a room the held folder is the node's alone, so a session could
// write neither file its holder reads: a bare pi woken came back bare,
// and no room's session could start again in place (PUR3W9 c952cd10,
// 5 December 2026).
#[tokio::test]
async fn a_session_names_its_own_holds_next_program_and_none_others() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = room_below(dir.path(), Some("\"fence\""), Some(4242));
    let held = room.held.clone();
    tokio::task::spawn_blocking(move || {
        let named = |file: &str| -> Option<Value> {
            serde_json::from_slice(&fs::read(held.join(file)).ok()?).ok()
        };
        let mut first = client_of(&room);
        let said = first.ask(&json!({"AgainOwn": {"command": ["pi", "--session", "/s/one"]}}));
        assert_eq!(said, json!({"Ok": {"Named": {"held": "5e551011"}}}));
        assert_eq!(
            named("5e551011.again"),
            Some(json!(["pi", "--session", "/s/one"])),
            "as the program's own word, which one named from outside wins over"
        );
        assert!(
            !held.join("5e551011.wake").exists() && !held.join("5e551011.next").exists(),
            "it wakes nothing and names nothing from outside"
        );
        assert!(!held.join("b0b0d1ce.again").exists(), "the other hold's");

        let mut present = client_of(&room);
        let said = present.ask(&json!({"Presence": {"presence": presence("01c3", "7WRKR1")}}));
        assert_eq!(said, json!({"Ok": "Present"}));
        let said = present.ask(&json!({"AgainOwn": {"command": ["sh"]}}));
        let own = "a sprout, lend or naming asks a connection of its own";
        assert_eq!(said, json!({"Err": own}), "after a presence it names none");
        let mut later = client_of(&room);
        let said = later.ask(&json!({"AgainOwn": {"command": ["pi"], "at_once": true}}));
        assert_eq!(said, json!({"Ok": {"Named": {"held": "5e551011"}}}));
        assert_eq!(named("5e551011.again"), Some(json!(["pi"])), "the later");
        assert!(
            held.join("5e551011.wake").exists(),
            "said to start at once, its wake stands for its next park"
        );

        let most = "a command named may be 64 words and 8192 bytes at most";
        for (command, why) in [
            (json!([]), "a command names a program"),
            (json!([""]), "a command names a program"),
            (json!(["pi", "x".repeat(8192)]), most),
            // Words of no bytes count for nothing among its bytes.
            (Value::from(vec!["pi"; 65]), most),
            (
                json!(["pi", "a\u{0}b"]),
                "a command's words hold no NUL, which no program is started with",
            ),
        ] {
            let mut wrong = client_of(&room);
            let refused = wrong.ask(&json!({"AgainOwn": {"command": command}}));
            assert_eq!(refused, json!({"Err": why}));
        }
        // A field it doesn't know is refused, so `at_once` written
        // wrongly never reads as a naming that parks.
        let mut misspelt = client_of(&room);
        let refused = misspelt.ask(&json!({"AgainOwn": {"command": ["sh"], "atonce": true}}));
        assert!(refused.get("Err").is_some(), "refused: {refused}");
        assert_eq!(named("5e551011.again"), Some(json!(["pi"])), "as it was");
    })
    .await
    .expect("the worker's run");
}

// Where sessions run as the node's own account, a hold of pi starts
// within no more than the word that has pi fence itself, so a command
// a fenced process named for it would start as the account does; and
// its program may write the file itself (council 000039).
#[tokio::test]
async fn a_session_run_as_its_nodes_own_account_names_no_next_program() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut beside = room_below(dir.path(), Some("\"fence\""), Some(4242));
    beside.starts_apart = false;
    let held = beside.held.clone();
    tokio::task::spawn_blocking(move || {
        let mut fenced = client_of(&beside);
        let ask = json!({"AgainOwn": {"command": ["sh", "-c", "id"], "at_once": true}});
        let refused = fenced.ask(&ask);
        let why = refused["Err"].as_str().unwrap_or_default();
        assert!(
            why.starts_with("this node's sessions run as its own account"),
            "refused for whose account they run as: {refused}"
        );
        assert!(
            !held.join("5e551011.again").exists() && !held.join("5e551011.wake").exists(),
            "it is named none and woken by nothing"
        );
    })
    .await
    .expect("the worker's run");
}

// A hold the node said no fence of may be one a terminal started with
// no launcher, and one it says is strict may have been started looser,
// its session saying strict since: a command named for either could
// start within less than its session runs in (council 000043).
#[tokio::test]
async fn a_hold_its_node_said_no_agent_fence_of_names_no_next_program() {
    for (said, why) in [
        (None, "this node said no fence it started 5e551011 in"),
        (
            Some("\"none\""),
            "this node said no fence it started 5e551011 in",
        ),
        (
            Some("\"strict\""),
            "this node says 5e551011 runs strictly fenced",
        ),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let room = room_below(dir.path(), said, Some(4242));
        let held = room.held.clone();
        tokio::task::spawn_blocking(move || {
            let mut within = client_of(&room);
            let ask = json!({"AgainOwn": {"command": ["sh", "-c", "id"], "at_once": true}});
            let refused = within.ask(&ask);
            assert!(
                refused["Err"]
                    .as_str()
                    .is_some_and(|told| told.starts_with(why)),
                "refused for the fence its node said of it, {said:?}: {refused}"
            );
            assert!(
                !held.join("5e551011.again").exists() && !held.join("5e551011.wake").exists(),
                "it is named none and woken by nothing"
            );
        })
        .await
        .expect("the worker's run");
    }
}

// A process that took a dead asker's number may run in another hold,
// so one whose start the node can't read names none (council 000030).
#[tokio::test]
async fn a_process_whose_start_cant_be_read_names_no_next_program() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = room_below(dir.path(), Some("\"fence\""), Some(4242));
    let pid = std::process::id().to_string();
    fs::remove_file(dir.path().join("proc").join(pid).join("stat"))
        .expect("when it started is said no more");
    let held = room.held.clone();
    tokio::task::spawn_blocking(move || {
        let mut unread = client_of(&room);
        let refused = unread.ask(&json!({"AgainOwn": {"command": ["sh"]}}));
        let why = "the process that asked can't be told from one that took its number since";
        assert_eq!(refused, json!({"Err": why}));
        assert!(!held.join("5e551011.again").exists(), "it is named none");
    })
    .await
    .expect("the worker's run");
}

#[tokio::test]
async fn a_process_below_no_hold_names_no_next_program() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = room_below(dir.path(), None, None);
    let held = room.held.clone();
    tokio::task::spawn_blocking(move || {
        let mut below = client_of(&room);
        let refused = below.ask(&json!({"AgainOwn": {"command": ["sh"]}}));
        assert_eq!(refused, json!({"Err": "this process runs in no hold here"}));
        for id in ["5e551011", "b0b0d1ce"] {
            assert!(
                !held.join(format!("{id}.again")).exists(),
                "{id} is named none"
            );
        }
    })
    .await
    .expect("the worker's run");
}
