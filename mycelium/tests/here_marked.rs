//! A node given `--here-mark` says with its machine whether the
//! person is at it, as the file named holds the one word, and when
//! that file was last written; a file that isn't there or holds any
//! other word is said as nothing.

use std::fs;
use std::os::unix::fs::DirBuilderExt;
use std::path::Path;
use std::process::Child;
use std::time::{Duration, UNIX_EPOCH};

use process::{made, mycelium};
use serde_json::Value;

mod process;

/// How long the node has to start.
const PATIENCE: Duration = Duration::from_secs(30);

/// A node that is stopped once the test is done with it, however it ends.
struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// What the node under `home` says of whether the person is at its
/// machine, as `mycelium machine` prints it.
fn said(home: &Path) -> Option<Value> {
    let said = mycelium(home, &["machine"])
        .output()
        .expect("mycelium runs");
    let said: Value = serde_json::from_slice(&said.stdout).expect("its machine, as JSON");
    said.pointer("/Ok/Machine/here_mark")
        .or_else(|| said.pointer("/Machine/here_mark"))
        .or_else(|| said.get("here_mark"))
        .cloned()
}

/// When `file` was last written, in milliseconds since 1970.
fn written(file: &Path) -> u128 {
    let at = fs::metadata(file).and_then(|file| file.modified());
    let since = at.expect("its time").duration_since(UNIX_EPOCH);
    since.expect("after 1970").as_millis()
}

#[test]
fn a_node_given_the_file_says_whether_the_person_is_at_its_machine() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(home.join("r"))
        .expect("its runtime folder is made");
    let mark = home.join("here-or-away");
    let journal = home.join("journal");
    let node = Running(
        mycelium(
            home,
            &[
                "node",
                "--machine",
                "kestrel",
                "--here-mark",
                mark.to_str().expect("a path"),
            ],
        )
        .stderr(fs::File::create(&journal).expect("its journal is made"))
        .spawn()
        .expect("the node starts"),
    );
    let socket = home.join("r").join("mycelium").join("work.sock");
    made(&home.join("r"), &socket, PATIENCE);
    assert_eq!(said(home), None, "no file is there yet, so nothing is said");

    for word in ["away\n", "here", " away \n"] {
        fs::write(&mark, word).expect("the desktop writes its word");
        let said = said(home).expect("the word is said");
        assert_eq!(said["mark"], word.trim(), "the word the file holds: {said}");
        assert_eq!(
            said["written"].as_u64().map(u128::from),
            Some(written(&mark)),
            "and when the file was last written: {said}"
        );
        assert_eq!(
            said.get("heard"),
            None,
            "a machine says no hearing of its own"
        );
    }
    for other in ["", "Here", "here and more", "asleep", "away\nhere\n"] {
        fs::write(&mark, other).expect("another word is written");
        assert_eq!(said(home), None, "{other:?} is neither word alone");
    }
    fs::write(&mark, "here").expect("the word again");
    assert!(said(home).is_some(), "said again once the file holds one");
    fs::remove_file(&mark).expect("the file goes");
    fs::create_dir(&mark).expect("a folder in its place");
    assert_eq!(said(home), None, "a folder is no plain file");
    drop(node);
}
