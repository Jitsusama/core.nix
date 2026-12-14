//! What `mycelium swarm pause` says of a session paused already, run
//! as its own process against a stand-in node, and the call that
//! refusal names run after it against the same stand-in, which keeps
//! each steer it is asked.
//!
//! A refusal ends with the call that works from where its asker
//! stands. A steer is asked of a node's socket, so the pause is asked
//! by the two roads one takes: the realm's own socket, and a socket
//! named with `--socket` in a folder whose name a shell must be handed
//! quoted, where the call names that socket too, since the realm's own
//! node is another.

use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};

use serde_json::{Value, json};

mod called;

/// What the stand-in answers `asked` in the daemon interface: its
/// hello; of the sessions, one in no team that its person paused; no
/// record of any other kind; and of a steer, that this machine has it.
fn answer(asked: &Value) -> Value {
    let id = &asked["id"];
    match asked["ask"].as_str() {
        Some("hello") => json!({
            "id": id, "version": 1, "domain": "node", "state": "answering", "kinds": {},
        }),
        Some("steer") => json!({"id": id, "steered": {"machine": "skiff"}}),
        _ if asked["kind"] == "session" => json!({"id": id, "took": 0, "records": [{
            "key": "session:MOOR01", "id": "03c7d045-d583-7000-8000-00000000cccc",
            "address": "MOOR01", "title": "Tar the quay ropes", "state": "idle",
            "machine": "skiff", "groups": [], "presence": {"state": "paused"},
        }]}),
        _ => json!({"id": id, "took": 0, "records": []}),
    }
}

/// A stand-in node answering at `path` for as long as the test runs,
/// and each steer it is asked, in the order asked.
fn stood(path: &Path) -> Arc<Mutex<Vec<Value>>> {
    let listener = UnixListener::bind(path).expect("the stand-in's socket");
    let steers = Arc::new(Mutex::new(Vec::new()));
    let kept = Arc::clone(&steers);
    std::thread::spawn(move || {
        for stream in listener.incoming().map_while(Result::ok) {
            let reading = BufReader::new(stream.try_clone().expect("the socket clones"));
            let mut writing = stream;
            for line in reading.lines().map_while(Result::ok) {
                let asked: Value = serde_json::from_str(&line).unwrap_or_default();
                if asked["ask"] == "steer" {
                    kept.lock().expect("the steers kept").push(asked.clone());
                }
                if writeln!(writing, "{}", answer(&asked)).is_err() {
                    break;
                }
            }
        }
    });
    steers
}

/// A folder for one test, short enough for a socket two folders down,
/// and the socket a stand-in answers at in it: the one the realm's
/// node is found at, or, where it is `named`, one in a folder whose
/// name holds a space and a quote.
fn quay(named: bool) -> (tempfile::TempDir, PathBuf) {
    let within = Some(std::env::temp_dir())
        .filter(|within| within.as_os_str().len() <= 40)
        .unwrap_or_else(|| "/tmp".into());
    let dir = tempfile::tempdir_in(within).expect("a folder for the test");
    let (folder, socket) = if named {
        ("a quay's", "node.sock")
    } else {
        ("mycelium", "work.sock")
    };
    let folder = dir.path().join(folder);
    std::fs::create_dir(&folder).expect("the socket's folder");
    (dir, folder.join(socket))
}

/// `mycelium --realm work` and `words`, asked at the realm's own
/// socket under `dir`, or at `named` where there is one, with nothing
/// of the login this test runs in.
fn asking(dir: &Path, named: Option<&Path>, words: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_mycelium"));
    command.args(["--realm", "work"]);
    if let Some(socket) = named {
        command.arg("--socket").arg(socket);
    }
    for folder in ["HOME", "XDG_RUNTIME_DIR", "XDG_STATE_HOME"] {
        command.env(folder, dir);
    }
    for told in [
        "AGENTS_RUNTIME_DIR",
        "MYCELIUM_REALM",
        "MYCELIUM_WORKER_SOCKET",
    ] {
        command.env_remove(told);
    }
    command.args(words).stdin(Stdio::null());
    command
}

#[test]
fn a_pause_of_a_session_paused_already_names_the_call_that_resumes_it_and_it_does() {
    for named in [false, true] {
        let (dir, socket) = quay(named);
        let steers = stood(&socket);
        let steered = || steers.lock().expect("the steers kept").clone();
        let words = ["swarm", "pause", "MOOR01"];
        let mut asked = asking(dir.path(), named.then_some(&socket), &words);
        let ran = asked.output().expect("mycelium runs");
        let said = String::from_utf8_lossy(&ran.stderr).into_owned();
        assert_eq!(
            ran.status.code(),
            Some(1),
            "named {named}: a pause of one paused already is refused: {said}"
        );
        let at = if named {
            let quoted = socket.display().to_string().replace('\'', r"'\''");
            format!(" --socket '{quoted}'")
        } else {
            String::new()
        };
        assert_eq!(
            said,
            format!(
                "mycelium: Tar the quay ropes is paused already: `mycelium --realm work{at} \
                 swarm resume MOOR01` resumes it\n"
            ),
            "named {named}: what it says, whole, with the call that resumes it at the node asked"
        );
        assert_eq!(
            steered(),
            Vec::<Value>::new(),
            "named {named}: and the node is asked no steer"
        );

        let ran = called::called(&said, &asked);
        let printed = String::from_utf8_lossy(&ran.stdout).into_owned();
        let said = String::from_utf8_lossy(&ran.stderr).into_owned();
        assert_eq!(
            (printed.as_str(), said.as_str()),
            ("resumed Tar the quay ropes\n", ""),
            "named {named}: the call it names says who it resumed, and nothing beside"
        );
        let steered = steered();
        let resumes: Vec<(&Value, &Value)> = steered
            .iter()
            .map(|asked| (&asked["address"], &asked["steer"]["act"]))
            .collect();
        assert_eq!(
            resumes,
            [(&json!("MOOR01"), &json!("resume"))],
            "named {named}: and the same stand-in was asked the one resume, of that session"
        );
    }
}
