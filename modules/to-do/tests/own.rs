//! The daemon's verdicts in a folder of its own: written there and in
//! the file beside the to-dos, and read at a start from there alone,
//! never from the file beside them, which anything running as the
//! account may write; a done found before its to-do was raised judged
//! again; and a folder that is a link written through by nothing, the
//! daemon running on and the file beside the to-dos still written, and
//! kept again once it is a folder; each file written once, whatever
//! becomes of the other; each failure said; and the daemon's own writes
//! waking it to write nothing again.

use std::fs;
use std::io::{BufRead, BufReader};
use std::os::unix::fs::{MetadataExt, symlink};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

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

/// Starts the daemon as `start_keeping` does, with what it says to its
/// journal heard a line at a time.
fn start_heard(dir: &Path) -> (Running, mpsc::Receiver<String>) {
    let mut command = command(dir, Path::new("none"));
    command.arg("--own").arg(dir.join("own"));
    let mut running = Running {
        child: command.stderr(Stdio::piped()).spawn().unwrap(),
        verdicts: dir.join("own/verdicts.json"),
    };
    let said = BufReader::new(running.child.stderr.take().unwrap());
    let (tell, told) = mpsc::channel();
    thread::spawn(move || {
        for line in said.lines().map_while(Result::ok) {
            if tell.send(line).is_err() {
                break;
            }
        }
    });
    (running, told)
}

/// The next line the daemon says of verdicts it couldn't write, within
/// five seconds.
fn refusal(told: &mpsc::Receiver<String>) -> Option<String> {
    let deadline = Instant::now() + Duration::from_secs(5);
    while let Some(left) = deadline.checked_duration_since(Instant::now()) {
        match told.recv_timeout(left) {
            Ok(line) if line.contains("couldn't be written") => return Some(line),
            Ok(_) => {}
            Err(_) => break,
        }
    }
    None
}

/// How many lines the daemon says in the second from now, running on
/// at its end: after its first tick it has nothing to say until
/// something wakes it, so each line is a wake.
fn lines_in_a_second(running: &mut Running, told: &mpsc::Receiver<String>) -> usize {
    let deadline = Instant::now() + Duration::from_secs(1);
    let mut said = 0;
    while let Some(left) = deadline.checked_duration_since(Instant::now()) {
        if told.recv_timeout(left).is_err() {
            break;
        }
        said += 1;
    }
    assert_eq!(running.child.try_wait().unwrap(), None, "the daemon ended");
    said
}

/// A second name, in `dir`, for the file at `path` as it is now. The
/// daemon writes a file anew and renames it, so once it has written
/// again `path` names another file than this one, whatever the clock
/// says of either.
fn held(dir: &Path, path: &Path) -> PathBuf {
    let other = dir.join("held.json");
    fs::hard_link(path, &other).unwrap();
    other
}

/// Whether two names are one file.
fn one_file(a: &Path, b: &Path) -> bool {
    fs::metadata(a).unwrap().ino() == fs::metadata(b).unwrap().ino()
}

/// Whether the file at `path` says `key` done.
fn says_done(path: &Path, key: &str) -> bool {
    fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        .is_some_and(|said| state(&said, key) == Some("done"))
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
            .is_some_and(|found| state(&found, "QEST-1:yes") == Some("done"))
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

#[test]
fn the_file_beside_is_written_once_while_its_own_folder_stays_a_link() {
    let dir = tempfile::tempdir().unwrap();
    let elsewhere = dir.path().join("elsewhere");
    fs::create_dir_all(&elsewhere).unwrap();
    symlink(&elsewhere, dir.path().join("own")).unwrap();
    fs::create_dir_all(dir.path().join("waiting")).unwrap();
    let to_do = r#"{"id":"yes","title":"Y","doneWhen":{"check":"true"}}"#;
    to_dos(dir.path(), "QEST-1", to_do);
    let (_running, told) = start_heard(dir.path());
    let beside = dir.path().join("verdicts.json");
    daemon_client::until("the file beside the to-dos says it done", || {
        says_done(&beside, "QEST-1:yes")
    });
    let written = held(dir.path(), &beside);
    // What it said so far is of the ticks before this.
    while told.try_recv().is_ok() {}
    // Its to-dos written again wake it with nothing new to say. Twice,
    // since it says its own folder's refusal before it turns to the file
    // beside: by the second tick's line the first tick is over.
    for _ in 0..2 {
        to_dos(dir.path(), "QEST-1", to_do);
        let refused = refusal(&told).expect("no tick came of the to-dos written again");
        assert!(refused.contains("a link"), "it refused for more: {refused}");
    }
    assert!(
        one_file(&beside, &written),
        "the file beside was written again"
    );
}

#[test]
fn its_own_writes_never_wake_it_to_write_again() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join("own")).unwrap();
    fs::create_dir_all(dir.path().join("waiting")).unwrap();
    // A folder under the name it writes by, so the file beside can't be.
    fs::create_dir_all(dir.path().join("verdicts.json.writing")).unwrap();
    // A to-do waiting on a file in the daemon's own folder.
    let waited = dir.path().join("own/x");
    let to_do = format!(
        r#"{{"id":"f","title":"F","doneWhen":{{"signal":"file:{}"}}}}"#,
        waited.display()
    );
    to_dos(dir.path(), "QEST-1", &to_do);
    let (mut running, told) = start_heard(dir.path());
    refusal(&told).expect("the daemon said nothing of the file beside");
    let said = lines_in_a_second(&mut running, &told);
    assert_eq!(said, 0, "it went on writing: {said} lines in a second");
}

#[test]
fn each_file_it_could_not_write_is_said() {
    let dir = tempfile::tempdir().unwrap();
    let elsewhere = dir.path().join("elsewhere");
    fs::create_dir_all(&elsewhere).unwrap();
    symlink(&elsewhere, dir.path().join("own")).unwrap();
    fs::create_dir_all(dir.path().join("waiting")).unwrap();
    fs::create_dir_all(dir.path().join("verdicts.json.writing")).unwrap();
    let (_running, told) = start_heard(dir.path());
    // Named by what is in its way, the file it writes by.
    let beside = format!("{}:", dir.path().join("verdicts.json.writing").display());
    let mut heard = (false, false);
    while heard != (true, true) {
        let refused = refusal(&told).unwrap_or_else(|| {
            panic!("its own folder and the file beside, said of each: {heard:?}")
        });
        heard.0 |= refused.contains("a link");
        heard.1 |= refused.contains(&beside);
    }
}

#[test]
fn its_own_is_written_once_while_the_file_beside_can_not_be() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join("waiting")).unwrap();
    // A folder under the name it writes by, so the file beside can't be.
    fs::create_dir_all(dir.path().join("verdicts.json.writing")).unwrap();
    let to_do = r#"{"id":"yes","title":"Y","doneWhen":{"check":"true"}}"#;
    to_dos(dir.path(), "QEST-1", to_do);
    let (running, told) = start_heard(dir.path());
    until(&running, |v| state(v, "QEST-1:yes") == Some("done"));
    let written = held(dir.path(), &running.verdicts);
    // What it said so far is of the ticks before this.
    while told.try_recv().is_ok() {}
    // Its to-dos written again wake it with nothing new to say. Twice,
    // since a line of the tick before may still be on its way.
    for _ in 0..2 {
        to_dos(dir.path(), "QEST-1", to_do);
        refusal(&told).expect("no tick came of the to-dos written again");
    }
    assert!(
        one_file(&running.verdicts, &written),
        "its own file was written again"
    );
}

#[test]
fn its_own_writes_that_fail_never_wake_it_to_write_again() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join("waiting")).unwrap();
    // A folder where its own file would be, so each write there makes
    // the file it writes by and then can't rename it.
    fs::create_dir_all(dir.path().join("own/verdicts.json")).unwrap();
    let waited = dir.path().join("own/x");
    let to_do = format!(
        r#"{{"id":"f","title":"F","doneWhen":{{"signal":"file:{}"}}}}"#,
        waited.display()
    );
    to_dos(dir.path(), "QEST-1", &to_do);
    let (mut running, told) = start_heard(dir.path());
    refusal(&told).expect("the daemon said nothing of its own file");
    // Its readers are told all the same, in the file beside the to-dos.
    let beside = dir.path().join("verdicts.json");
    daemon_client::until("the file beside the to-dos says what was found", || {
        fs::read_to_string(&beside)
            .ok()
            .and_then(|text| serde_json::from_str::<Value>(&text).ok())
            .is_some_and(|found| state(&found, "QEST-1:f").is_some())
    });
    let said = lines_in_a_second(&mut running, &told);
    assert_eq!(said, 0, "it went on writing: {said} lines in a second");
}

/// A to-do waiting on `waited`, as `to_dos` takes one.
fn waits_on(waited: &Path) -> String {
    format!(
        r#"{{"id":"f","title":"F","doneWhen":{{"signal":"file:{}"}}}}"#,
        waited.display()
    )
}

#[test]
fn its_own_reached_by_another_name_never_wakes_it() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join("waiting")).unwrap();
    fs::create_dir_all(dir.path().join("own/verdicts.json")).unwrap();
    // Another name for its own folder, which the to-do waits through.
    symlink(dir.path().join("own"), dir.path().join("alias")).unwrap();
    to_dos(dir.path(), "QEST-1", &waits_on(&dir.path().join("alias/x")));
    let (mut running, told) = start_heard(dir.path());
    refusal(&told).expect("the daemon said nothing of its own file");
    let said = lines_in_a_second(&mut running, &told);
    assert_eq!(said, 0, "it went on writing: {said} lines in a second");
}

#[test]
fn a_folder_watched_before_it_became_its_own_never_wakes_it() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join("waiting")).unwrap();
    // A folder a to-do waits in, holding a folder under the name the
    // daemon's own file goes by.
    fs::create_dir_all(dir.path().join("w/verdicts.json")).unwrap();
    let to_do = waits_on(&dir.path().join("w/x"));
    to_dos(dir.path(), "QEST-1", &to_do);
    let (mut running, told) = start_heard(dir.path());
    until(&running, |v| state(v, "QEST-1:f") == Some("waiting"));
    // Its own folder moved aside and the watched one put in its place,
    // as whatever may write the folder holding both can.
    fs::rename(dir.path().join("own"), dir.path().join("gone")).unwrap();
    fs::rename(dir.path().join("w"), dir.path().join("own")).unwrap();
    fs::create_dir_all(dir.path().join("w")).unwrap();
    while told.try_recv().is_ok() {}
    // A to-do more, so there is something to write there.
    let more = format!(r#"{to_do},{{"id":"g","title":"G","doneWhen":{{"check":"false"}}}}"#);
    to_dos(dir.path(), "QEST-1", &more);
    refusal(&told).expect("the daemon said nothing of its own file");
    let said = lines_in_a_second(&mut running, &told);
    // The to-dos written just now made four events in their folder, and
    // one heard only after the refusal wakes it once more, to say it
    // again: a line each at the most, where its own writes waking it
    // say thousands.
    assert!(said <= 4, "it went on writing: {said} lines in a second");
}

#[test]
fn the_file_beside_that_fails_never_wakes_it() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join("waiting")).unwrap();
    // A folder where the file beside would be, so each write there makes
    // the file it writes by and then can't rename it; and a to-do waiting
    // on a file in the folder that holds it.
    fs::create_dir_all(dir.path().join("verdicts.json")).unwrap();
    to_dos(dir.path(), "QEST-1", &waits_on(&dir.path().join("x")));
    let (mut running, told) = start_heard(dir.path());
    refusal(&told).expect("the daemon said nothing of the file beside");
    let said = lines_in_a_second(&mut running, &told);
    assert_eq!(said, 0, "it went on writing: {said} lines in a second");
}

#[test]
fn the_folder_of_its_to_dos_is_heard_though_its_verdicts_are_written_there() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("root");
    fs::create_dir_all(root.join("proc")).unwrap();
    fs::write(root.join("proc/stat"), "cpu 1\nbtime 1794200000\n").unwrap();
    fs::create_dir_all(dir.path().join("waiting")).unwrap();
    // The file beside the to-dos, in their very folder.
    let verdicts = dir.path().join("waiting/verdicts.json");
    let child = Command::new(env!("CARGO_BIN_EXE_to-do"))
        .arg(dir.path().join("waiting"))
        .arg(&verdicts)
        .arg(dir.path().join("signins"))
        .arg(dir.path().join("core.git"))
        .args(["--follower", "none", "--systemctl", "none", "--root"])
        .arg(&root)
        .spawn()
        .unwrap();
    let running = Running { child, verdicts };
    until(&running, |v| v["items"].is_object());
    // Written after its first tick, so only a change heard there finds it.
    to_dos(
        dir.path(),
        "QEST-1",
        r#"{"id":"yes","title":"Y","doneWhen":{"check":"true"}}"#,
    );
    until(&running, |v| state(v, "QEST-1:yes") == Some("done"));
}

#[test]
fn what_a_link_in_its_own_place_leads_to_is_still_heard() {
    let dir = tempfile::tempdir().unwrap();
    let elsewhere = dir.path().join("elsewhere");
    fs::create_dir_all(&elsewhere).unwrap();
    symlink(&elsewhere, dir.path().join("own")).unwrap();
    fs::create_dir_all(dir.path().join("waiting")).unwrap();
    // The daemon writes nothing through the link, so a to-do waiting on
    // a file where it leads is heard as any other.
    to_dos(dir.path(), "QEST-1", &waits_on(&elsewhere.join("x")));
    let (_running, _told) = start_heard(dir.path());
    let beside = dir.path().join("verdicts.json");
    daemon_client::until("the file beside the to-dos says it waits", || {
        fs::read_to_string(&beside)
            .ok()
            .and_then(|text| serde_json::from_str::<Value>(&text).ok())
            .is_some_and(|found| state(&found, "QEST-1:f") == Some("waiting"))
    });
    fs::write(elsewhere.join("x"), "").unwrap();
    daemon_client::until("the file beside the to-dos says it done", || {
        says_done(&beside, "QEST-1:f")
    });
}

#[test]
fn a_file_waited_on_in_its_own_folder_is_found_at_the_next_tick() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join("own")).unwrap();
    let to_do = waits_on(&dir.path().join("own/x"));
    fs::create_dir_all(dir.path().join("waiting")).unwrap();
    to_dos(dir.path(), "QEST-1", &to_do);
    let running = start_keeping(dir.path());
    until(&running, |v| state(v, "QEST-1:f") == Some("waiting"));
    fs::write(dir.path().join("own/x"), "").unwrap();
    // Not heard as it comes; its to-dos written again are.
    to_dos(dir.path(), "QEST-1", &to_do);
    until(&running, |v| state(v, "QEST-1:f") == Some("done"));
}
