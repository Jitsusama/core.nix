//! `mycelium holds <id>` and `mycelium holds <id> attach` asked of a
//! hold that has ended, its outcome kept beside where its record was:
//! each fails as before, saying how it ended and the last its program
//! showed, so a hold that died as it started says why. And
//! `mycelium holds <id>` asked of a hold that stands, whose holder
//! kept a start of its program that failed: its line says that too.

use std::fs;
use std::os::unix::fs::DirBuilderExt;
use std::path::Path;
use std::process::{Command, Output, Stdio};

/// `mycelium holds` with `args`, its home `home`.
fn holds(home: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .args(["--realm", "work", "holds"])
        .args(args)
        .env("HOME", home)
        .env("XDG_RUNTIME_DIR", home.join("r"))
        .env("XDG_STATE_HOME", home.join("s"))
        .env_remove("AGENTS_RUNTIME_DIR")
        .env_remove("MYCELIUM_WORKER_SOCKET")
        .stdin(Stdio::null())
        .output()
        .expect("mycelium runs")
}

/// The realm's folder of held sessions under `home`, made.
fn held_in(home: &Path) -> std::path::PathBuf {
    let held = home.join("r").join("mycelium").join("work.held");
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&held)
        .expect("the held folder");
    held
}

#[test]
fn a_hold_that_ended_says_how_and_what_it_showed_last() {
    let home = tempfile::tempdir().expect("a home");
    let held = held_in(home.path());
    let outcome = serde_json::json!({
        "id": "gone1",
        "command": ["pi"],
        "since": "2026-12-01T19:00:00Z",
        "at": "2026-12-01T19:00:01Z",
        "code": 127,
        "tail": ["starting", "sh: pi: command not found"],
    });
    fs::write(held.join("gone1.ended"), outcome.to_string()).expect("its outcome");
    for asked in [&["gone1"][..], &["gone1", "attach"][..]] {
        let ran = holds(home.path(), asked);
        let stderr = String::from_utf8_lossy(&ran.stderr);
        assert_eq!(ran.status.code(), Some(1), "{asked:?} fails: {stderr}");
        assert!(
            stderr.contains("nothing is held as gone1: it exited 127 at 2026-12-01T19:00:01Z")
                && stderr.contains(r#"its last words: "starting", "sh: pi: command not found""#),
            "{asked:?} says how it ended and its last words: {stderr}"
        );
    }
    let ran = holds(home.path(), &["never1"]);
    assert!(
        String::from_utf8_lossy(&ran.stderr)
            .contains("nothing is held as never1; `mycelium holds` lists what is"),
        "one never held here is said as before"
    );
}

// A node that tells of a start that failed sends whoever it tells to
// this call on the hold's machine for what its holder tried, and no
// case ran it there: the reading stood on the function that prints
// the line alone. The hold here is a real holder's, since only a
// holder that runs, at a socket of its own, reads as held.
#[test]
fn a_hold_that_stands_says_by_its_id_what_its_holder_tried() {
    let within = Some(std::env::temp_dir())
        .filter(|within| within.as_os_str().len() <= 50)
        .unwrap_or_else(|| "/tmp".into());
    let home = tempfile::tempdir_in(within).expect("a home short enough for a holder's socket");
    let held = held_in(home.path());
    let folder = home.path().to_string_lossy().into_owned();
    let add = [
        "add",
        "--detached",
        "--folder",
        &folder,
        "--",
        "sleep",
        "120",
    ];
    let started = holds(home.path(), &add);
    let id = String::from_utf8_lossy(&started.stdout).trim().to_owned();
    assert!(
        started.status.success() && !id.is_empty(),
        "a hold is started: {}",
        String::from_utf8_lossy(&started.stderr)
    );
    let tried = serde_json::json!({
        "id": id, "at": "2026-12-18T05:44:10Z", "named": "next", "program": "pi-next",
        "words": 2, "error": "Permission denied (os error 13)", "errno": 13,
        "failed": "program", "as_held": "started",
    });
    let kept = serde_json::from_value(tried.clone()).expect("what a holder keeps");
    mycelium::hold::outcome::unstarted::keep(&held, &kept).expect("it is kept");

    let asked = holds(home.path(), &[&id]);

    let (printed, said) = (
        String::from_utf8_lossy(&asked.stdout),
        String::from_utf8_lossy(&asked.stderr),
    );
    let line: serde_json::Value = serde_json::from_str(printed.trim()).unwrap_or_default();
    // Its program is ended before anything is judged, and its holder
    // ends with it, so a case that fails leaves none behind either.
    // The program runs four times as long as a case may, so no load
    // on the machine has it end by itself under the asking.
    let ended = Command::new("kill").arg(line["pid"].to_string()).status();

    assert_eq!(
        line["id"],
        id.as_str(),
        "wanted the hold's own record: {printed}{said}"
    );
    assert_eq!(
        line["unstarted"], tried,
        "with what its holder tried under `unstarted`: {line}"
    );
    assert!(
        ended.is_ok_and(|ended| ended.success()),
        "its program ran still, under the number its line gives: {line}"
    );
}

#[test]
fn a_hold_killed_showing_nothing_says_so() {
    let home = tempfile::tempdir().expect("a home");
    let held = held_in(home.path());
    let outcome = serde_json::json!({
        "id": "quiet1",
        "command": ["pi"],
        "since": "2026-12-01T19:00:00Z",
        "at": "2026-12-01T19:00:01Z",
        "signal": 9,
    });
    fs::write(held.join("quiet1.ended"), outcome.to_string()).expect("its outcome");
    let ran = holds(home.path(), &["quiet1"]);
    let stderr = String::from_utf8_lossy(&ran.stderr);
    assert!(
        stderr.contains(
            "nothing is held as quiet1: it was killed by signal 9 at 2026-12-01T19:00:01Z, \
             showing nothing"
        ),
        "{stderr}"
    );
}

#[test]
fn a_hold_whose_word_wont_read_says_it_ended() {
    let home = tempfile::tempdir().expect("a home");
    let held = held_in(home.path());
    fs::write(held.join("torn1.ended"), b"{\"id\": \"to").expect("a torn one");
    let ran = holds(home.path(), &["torn1"]);
    let stderr = String::from_utf8_lossy(&ran.stderr);
    assert!(
        stderr.contains("nothing is held as torn1: it ended, but how can't be read"),
        "rather than as one never held: {stderr}"
    );
}
