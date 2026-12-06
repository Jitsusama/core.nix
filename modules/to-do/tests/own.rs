//! The daemon's verdicts in a folder of its own: written there and in
//! the file beside the to-dos, and read at a start from there alone,
//! never from the file beside them, which anything running as the
//! account may write; a done found before its to-do was raised judged
//! again; and a folder that is a link written through by nothing, the
//! daemon running on and the file beside the to-dos still written, and
//! kept again once it is a folder.

use std::fs;
use std::io::{BufRead, BufReader};
use std::os::unix::fs::symlink;
use std::path::Path;
use std::process::Stdio;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use serde_json::{Value, json};

mod common;
use common::{Running, command, state, to_dos, until};

/// Starts the daemon over `dir` keeping its verdicts in `dir/own` too, a
/// folder it alone writes; the verdicts read are the ones it keeps there.
fn start_keeping(dir: &Path) -> Running {
    let mut command = command(dir, Path::new("none"));
    command.arg("--own").arg(dir.join("own"));
    Running {
        child: command.spawn().unwrap(),
        verdicts: dir.join("own/verdicts.json"),
    }
}

/// A file of verdicts that says each of `keys` done, as the daemon
/// writes one.
fn done(keys: &[&str]) -> String {
    let items: serde_json::Map<String, Value> = keys
        .iter()
        .map(|key| {
            let found =
                json!({"state": "done", "at": "2026-11-11T00:00:00Z", "how": {"by": "check"}});
            ((*key).to_owned(), found)
        })
        .collect();
    json!({"v": 1, "items": items}).to_string()
}

#[test]
fn its_verdicts_are_kept_in_a_folder_of_its_own_and_in_the_file_beside_the_to_dos() {
    let dir = tempfile::tempdir().unwrap();
    let running = start_keeping(dir.path());
    to_dos(
        dir.path(),
        "QEST-1",
        r#"{"id":"yes","title":"Y","doneWhen":{"check":"true"}}"#,
    );
    let found = until(&running, |v| state(v, "QEST-1:yes") == Some("done"));
    let beside = dir.path().join("verdicts.json");
    daemon_client::until("the file beside the to-dos says the same", || {
        fs::read_to_string(&beside)
            .ok()
            .and_then(|text| serde_json::from_str::<Value>(&text).ok())
            .as_ref()
            == Some(&found)
    });
}

#[test]
fn what_was_done_is_read_at_a_start_from_its_own_folder_never_from_the_file_beside_it() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join("own")).unwrap();
    fs::create_dir_all(dir.path().join("waiting")).unwrap();
    fs::write(dir.path().join("own/verdicts.json"), done(&["QEST-1:kept"])).unwrap();
    // Anything running as the account may write the file beside the to-dos.
    fs::write(
        dir.path().join("verdicts.json"),
        done(&["QEST-1:kept", "QEST-1:forged"]),
    )
    .unwrap();
    to_dos(
        dir.path(),
        "QEST-1",
        r#"{"id":"kept","title":"K","doneWhen":{"check":"false"}},
           {"id":"forged","title":"F","doneWhen":{"check":"false"}}"#,
    );
    let running = start_keeping(dir.path());
    let found = until(&running, |v| {
        state(v, "QEST-1:kept").is_some() && state(v, "QEST-1:forged").is_some()
    });
    assert_eq!(state(&found, "QEST-1:kept"), Some("done"));
    assert_eq!(state(&found, "QEST-1:forged"), Some("waiting"));
    // The file every reader knew first is put right as well.
    let beside = dir.path().join("verdicts.json");
    daemon_client::until("the file beside the to-dos says the same", || {
        fs::read_to_string(&beside)
            .ok()
            .and_then(|text| serde_json::from_str::<Value>(&text).ok())
            .as_ref()
            == Some(&found)
    });
}

#[test]
fn what_the_file_beside_says_done_is_judged_again_while_its_own_folder_holds_none() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join("waiting")).unwrap();
    // As the daemon before this one left it, at the first start after
    // it, or as anything running as the account wrote it.
    fs::write(dir.path().join("verdicts.json"), done(&["QEST-1:before"])).unwrap();
    to_dos(
        dir.path(),
        "QEST-1",
        r#"{"id":"before","title":"B","doneWhen":{"check":"false"}}"#,
    );
    let running = start_keeping(dir.path());
    let found = until(&running, |v| state(v, "QEST-1:before").is_some());
    assert_eq!(state(&found, "QEST-1:before"), Some("waiting"));
}

#[test]
fn a_done_found_before_its_to_do_was_raised_is_judged_again() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join("own")).unwrap();
    fs::create_dir_all(dir.path().join("waiting")).unwrap();
    // Found done on 11 November, as a folder left behind by a daemon
    // that kept none for a while still says.
    fs::write(
        dir.path().join("own/verdicts.json"),
        done(&["QEST-1:since", "QEST-1:same", "QEST-1:again"]),
    )
    .unwrap();
    to_dos(
        dir.path(),
        "QEST-1",
        r#"{"id":"since","title":"S","raisedAt":"2026-11-01T00:00:00Z",
            "doneWhen":{"check":"false"}},
           {"id":"same","title":"M","raisedAt":"2026-11-11T00:00:00Z",
            "doneWhen":{"check":"false"}},
           {"id":"again","title":"A","raisedAt":"2026-12-01T00:00:00Z",
            "doneWhen":{"check":"false"}}"#,
    );
    let running = start_keeping(dir.path());
    // Its own file says each done until the daemon has judged them.
    let found = until(&running, |v| state(v, "QEST-1:again") == Some("waiting"));
    assert_eq!(state(&found, "QEST-1:since"), Some("done"));
    // Found in the second it was raised, as a quick check is.
    assert_eq!(state(&found, "QEST-1:same"), Some("done"));
}

#[test]
fn a_folder_of_its_own_that_is_a_link_is_written_through_by_nothing_and_kept_once_a_folder() {
    let dir = tempfile::tempdir().unwrap();
    // A link leads where whatever made it may write.
    let elsewhere = dir.path().join("elsewhere");
    fs::create_dir_all(&elsewhere).unwrap();
    symlink(&elsewhere, dir.path().join("own")).unwrap();
    fs::create_dir_all(dir.path().join("waiting")).unwrap();
    let to_do = r#"{"id":"yes","title":"Y","doneWhen":{"check":"true"}}"#;
    to_dos(dir.path(), "QEST-1", to_do);
    let mut command = command(dir.path(), Path::new("none"));
    command.arg("--own").arg(dir.path().join("own"));
    let mut running = Running {
        child: command.stderr(Stdio::piped()).spawn().unwrap(),
        verdicts: dir.path().join("own/verdicts.json"),
    };
    // What the daemon says to its journal, a line at a time.
    let said = BufReader::new(running.child.stderr.take().unwrap());
    let (tell, told) = mpsc::channel();
    thread::spawn(move || {
        for line in said.lines().map_while(Result::ok) {
            if tell.send(line).is_err() {
                break;
            }
        }
    });
    let refused = loop {
        let line = told
            .recv_timeout(Duration::from_secs(5))
            .expect("the daemon said nothing of the link");
        if line.contains("couldn't be written") {
            break line;
        }
    };
    assert!(refused.contains("a link"), "it refused for more: {refused}");
    assert_eq!(running.child.try_wait().unwrap(), None, "the daemon ended");
    assert!(
        !elsewhere.join("verdicts.json").exists(),
        "a file behind it"
    );
    // Its readers are told all the same, in the file beside the to-dos.
    let beside = dir.path().join("verdicts.json");
    daemon_client::until("the file beside the to-dos says it done", || {
        fs::read_to_string(&beside)
            .ok()
            .and_then(|text| serde_json::from_str::<Value>(&text).ok())
            .is_some_and(|told| state(&told, "QEST-1:yes") == Some("done"))
    });
    assert!(
        !elsewhere.join("verdicts.json").exists(),
        "a file behind it"
    );
    // The link gone, its folder is made and kept at the next write.
    fs::remove_file(dir.path().join("own")).unwrap();
    to_dos(dir.path(), "QEST-1", to_do);
    until(&running, |v| state(v, "QEST-1:yes") == Some("done"));
    assert!(
        !elsewhere.join("verdicts.json").exists(),
        "a file behind it"
    );
}
