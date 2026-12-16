//! What keeping the line of a look of a machine told to empty leaves
//! in the node's folder of eases.
//!
//! What a line says of emptying is kept whole in a file of its own,
//! `emptying.json`, until a line says none, whatever becomes of the
//! line in its day's file.

use std::fs;
use std::os::unix::fs::{MetadataExt as _, PermissionsExt as _};
use std::path::Path;

use serde_json::{Value, json};

use super::{emptying_beside, look, stays, turning, unmarked_look, worker, would_go};
use crate::carry::ease::tests::{ago, cell, now};
use crate::carry::easing::{DAY_HOLDS, Easing, keep};

/// An easing of skiff's with the first line it gives of S1, told to
/// empty beside a tern that would take it.
fn emptying() -> (Easing, Value) {
    let mut easing = Easing::default();
    let realm = emptying_beside(worker("tern", 4.6));
    let first = look(&mut easing, &realm, &[cell("s1")]).expect("a first look gives a line");
    (easing, first)
}

/// How many lines the day's file in `folder` holds.
fn days_lines(folder: &Path) -> usize {
    let day = fs::read_to_string(folder.join("2026-11-16.jsonl")).expect("the day's file");
    day.lines().count()
}

#[test]
fn what_a_look_says_of_emptying_is_kept_whole_in_a_file_of_its_own_until_it_says_none() {
    let state = tempfile::tempdir().expect("the node's state");
    let folder = state.path().join("eases");
    let said = folder.join("emptying.json");
    let kept_said = || -> Option<Value> {
        let text = fs::read_to_string(&said).ok()?;
        Some(serde_json::from_str(&text).expect("what a look said, whole"))
    };
    let (mut easing, first) = emptying();
    let realm = emptying_beside(worker("tern", 4.6));
    assert_eq!(keep(&folder, now(), &first, DAY_HOLDS).ok(), Some(true));
    let at = now().to_string();
    assert_eq!(
        kept_said(),
        Some(json!({"at": at, "empties": [would_go("s1", "tern")]}))
    );
    assert_eq!(
        days_lines(&folder),
        1,
        "the look's choice, with who would go"
    );
    // What a writing stopped part way left is in no later one's way.
    fs::write(folder.join("emptying.json.new"), "{\"at\"").expect("half a file");
    let first_file = fs::metadata(&said).expect("the file").ino();
    let again = look(&mut easing, &realm, &[cell("s1"), turning()]).expect("a line each look");
    assert_eq!(
        keep(&folder, now(), &again, DAY_HOLDS).ok(),
        Some(false),
        "a line saying only who would go joins no day's file"
    );
    assert_eq!(days_lines(&folder), 1);
    assert_eq!(
        kept_said(),
        Some(json!({
            "at": at, "empties": [would_go("s1", "tern"), stays("s2", "S2 is in a turn")],
        })),
        "in the place of what the look before said"
    );
    assert!(
        !folder.join("emptying.json.new").exists(),
        "written beside and moved in"
    );
    let moved_in = fs::metadata(&said).expect("the file");
    assert_ne!(
        moved_in.ino(),
        first_file,
        "another file than the one a reader may hold open, made while that one stood"
    );
    assert_eq!(
        moved_in.permissions().mode() & 0o777,
        0o600,
        "its owner's alone"
    );
    let mut later = again.clone();
    later["at"] = json!(ago(-1).to_string());
    assert_eq!(keep(&folder, ago(-1), &later, DAY_HOLDS).ok(), Some(false));
    assert_eq!(
        kept_said(),
        Some(json!({"at": ago(-1).to_string(), "empties": again["empties"]})),
        "a look that says what the last said moves the file's `at` on"
    );
    let none = json!({"at": at, "would": true, "empties": []});
    assert_eq!(keep(&folder, now(), &none, DAY_HOLDS).ok(), Some(false));
    assert_eq!(
        kept_said(),
        Some(json!({"at": at, "empties": []})),
        "a look that names none is kept as any, and the file stands"
    );
    let lifted = unmarked_look(&mut easing).expect("a line as its mark lifts");
    assert_eq!(keep(&folder, now(), &lifted, DAY_HOLDS).ok(), Some(true));
    assert_eq!(kept_said(), None, "told to empty no more, the file is gone");
    assert_eq!(days_lines(&folder), 2);
    assert_eq!(
        keep(&folder, now(), &lifted, DAY_HOLDS).ok(),
        Some(true),
        "with no file to take away"
    );
    assert_eq!(keep(&folder, now(), &first, DAY_HOLDS).ok(), Some(true));
    let unbegun = json!({
        "at": now().to_string(), "would": true, "choice": "nothing",
        "why": "the carries kept here can't be read",
    });
    assert_eq!(keep(&folder, now(), &unbegun, DAY_HOLDS).ok(), Some(true));
    assert_eq!(
        kept_said(),
        None,
        "a node that can't begin its looks says how nothing stands now"
    );
}

#[test]
fn what_a_look_says_of_emptying_is_kept_and_taken_away_though_its_days_file_is_full() {
    let state = tempfile::tempdir().expect("the node's state");
    let folder = state.path().join("eases");
    let (mut easing, first) = emptying();
    assert_eq!(
        keep(&folder, now(), &first, 0).ok(),
        Some(false),
        "the line is let go"
    );
    let said = fs::read_to_string(folder.join("emptying.json")).expect("what it said");
    assert_eq!(
        serde_json::from_str::<Value>(&said).ok(),
        Some(json!({"at": now().to_string(), "empties": [would_go("s1", "tern")]}))
    );
    let lifted = unmarked_look(&mut easing).expect("a line as its mark lifts");
    assert_eq!(keep(&folder, now(), &lifted, 0).ok(), Some(false));
    assert!(
        !folder.join("emptying.json").exists(),
        "the file is taken away though the line that says so is let go"
    );
}

#[test]
fn a_line_is_kept_in_its_days_file_though_what_it_says_of_emptying_cant_be() {
    let state = tempfile::tempdir().expect("the node's state");
    let folder = state.path().join("eases");
    let (mut easing, first) = emptying();
    assert_eq!(keep(&folder, now(), &first, DAY_HOLDS).ok(), Some(true));
    // A folder no file can be made in the place of, nor taken away as one.
    fs::create_dir(folder.join("emptying.json.new")).expect("a folder in the way");
    let unwritten = keep(&folder, now(), &first, DAY_HOLDS);
    let why = unwritten.expect_err("what can't be written beside the last is answered");
    let names = |name: &str, cause: &std::io::Error| {
        let written = "where what a look says of emptying is written";
        format!("{name}, {written}, can't be written or taken away ({cause})")
    };
    let cause = fs::remove_file(folder.join("emptying.json.new")).expect_err("it is a folder");
    let beside = names("emptying.json.new", &cause);
    assert_eq!(
        why.to_string(),
        beside,
        "what is in the way is named, with why, as the line itself is kept"
    );
    assert_eq!(days_lines(&folder), 2, "the line is kept all the same");
    let realm = emptying_beside(worker("tern", 4.6));
    let again = look(&mut easing, &realm, &[cell("s1")]).expect("a line each look");
    assert_eq!(
        keep(&folder, now(), &again, DAY_HOLDS).ok(),
        None,
        "and answered of a line that joins no day's file"
    );
    assert_eq!(days_lines(&folder), 2);
    let lifted = unmarked_look(&mut easing).expect("a line as its mark lifts");
    assert_eq!(
        keep(&folder, now(), &lifted, DAY_HOLDS).map_err(|why| why.to_string()),
        Err(beside),
        "what can't be taken away is named too"
    );
    assert_eq!(days_lines(&folder), 3);
    assert!(
        !folder.join("emptying.json").exists(),
        "the file is taken away, though what stands beside it can't be"
    );
    // A folder where the file itself stands, which nothing moves in over.
    let folder = state.path().join("others");
    fs::create_dir_all(folder.join("emptying.json")).expect("a folder in the file's place");
    fs::write(state.path().join("moved"), "").expect("a file to move in");
    let cause = fs::rename(state.path().join("moved"), folder.join("emptying.json"));
    assert_eq!(
        keep(&folder, now(), &first, DAY_HOLDS).map_err(|why| why.to_string()),
        Err(names("emptying.json", &cause.expect_err("it is a folder"))),
        "the file is named where it is what can't be moved in over"
    );
    let cause = fs::remove_file(folder.join("emptying.json")).expect_err("it is a folder");
    assert_eq!(
        keep(&folder, now(), &lifted, DAY_HOLDS).map_err(|why| why.to_string()),
        Err(names("emptying.json", &cause)),
        "and where it is what can't be taken away"
    );
    assert!(
        !folder.join("emptying.json.new").exists(),
        "what was written beside it is taken away all the same"
    );
}
