//! `mycelium rename` as its own process, over a home of its own: what
//! it says where its node gives no answer, and the call that refusal
//! names, run as its asker would run it once a stand-in node answers,
//! which gives the hypha its id under `HYPH` and prints what it did.

use std::fs;
use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde_json::{Value, json};

mod called;

const WAS: &str = "QEST-20261112-HARBOR";
const GIVEN: &str = "HYPH-20261112-HARBOR";

/// A home for one test, short enough for a socket two folders down.
fn harbour() -> tempfile::TempDir {
    let within = Some(std::env::temp_dir())
        .filter(|within| within.as_os_str().len() <= 40)
        .unwrap_or_else(|| "/tmp".into());
    tempfile::tempdir_in(within).expect("a home for the test")
}

/// `mycelium` and `words`, asked as a session of the realm `work`
/// asks it, its folders under `home`, with nothing of the login this
/// test runs in.
fn asking(home: &Path, words: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_mycelium"));
    let folders = [
        ("HOME", ""),
        ("XDG_RUNTIME_DIR", ""),
        ("XDG_STATE_HOME", "s"),
        ("XDG_DATA_HOME", "d"),
        ("XDG_CACHE_HOME", "k"),
        ("XDG_CONFIG_HOME", "c"),
    ];
    for (folder, under) in folders {
        command.env(folder, home.join(under));
    }
    command.env("MYCELIUM_REALM", "work");
    for told in ["AGENTS_RUNTIME_DIR", "MYCELIUM_WORKER_SOCKET"] {
        command.env_remove(told);
    }
    command.args(words).stdin(Stdio::null());
    command
}

/// Where the record of the hypha under `id` lies under `home`.
fn record(home: &Path, id: &str) -> PathBuf {
    home.join("d/pi/agentic-harness.pi/quest-workflow/quests")
        .join(id)
}

/// Where the scratch of the hypha under `id` lies under `home`.
fn scratch(home: &Path, id: &str) -> PathBuf {
    home.join("k/pi/agentic-harness.pi/quest-workspace")
        .join(id)
}

/// The README of the hypha as it goes by `id`, saying its id twice.
fn readme(id: &str) -> String {
    format!("---\nid: {id}\nstatus: active\n---\n# Harbour\n\nSee {id}.\n")
}

/// The hypha's record and scratch under `home`, by the id it has:
/// its README and a note that say the id, and a plan in its scratch.
fn recorded(home: &Path) {
    let attachments = record(home, WAS).join("attachments");
    fs::create_dir_all(&attachments).expect("its record made");
    fs::write(record(home, WAS).join("README.md"), readme(WAS)).expect("its README written");
    fs::write(attachments.join("note.md"), format!("of {WAS}\n")).expect("its note written");
    let notes = scratch(home, WAS).join("notes");
    fs::create_dir_all(&notes).expect("its scratch made");
    fs::write(notes.join("plan.md"), "plan\n").expect("its plan written");
}

/// A stand-in node answering at `socket` for as long as the test
/// runs: of its machines, this one alone, whose node reads a
/// hypha's newer id, and of its sessions, none.
fn stood(socket: &Path) {
    use mycelium::facts::{self, Readiness, Sources};
    use mycelium::wire::{Reply, Response};
    let mut here = facts::measure("kestrel", &Sources::here());
    here.state = Readiness::Ready;
    let written = |reply: Reply| serde_json::to_string(&reply).expect("a reply");
    let machines = written(Ok(Response::Machines(vec![here])));
    let sessions = written(Ok(Response::Sessions(Vec::new())));
    fs::create_dir_all(socket.parent().expect("a socket lies in a folder")).expect("its folder");
    let listener = UnixListener::bind(socket).expect("the stand-in's socket");
    std::thread::spawn(move || {
        for stream in listener.incoming().map_while(Result::ok) {
            let reading = BufReader::new(stream.try_clone().expect("the socket clones"));
            let mut writing = stream;
            for asked in reading.lines().map_while(Result::ok) {
                let reply = if asked.contains("Sessions") {
                    &sessions
                } else {
                    &machines
                };
                if writeln!(writing, "{reply}").is_err() {
                    break;
                }
            }
        }
    });
}

/// The JSON line `printed` is, or a panic saying what was `said`
/// beside it.
fn line_of(printed: &[u8], said: &[u8]) -> Value {
    let said = String::from_utf8_lossy(said);
    serde_json::from_slice(printed).unwrap_or_else(|error| {
        let printed = String::from_utf8_lossy(printed);
        panic!("wanted a JSON line, not {printed:?} ({error}); it said: {said}")
    })
}

// A refusal ends on the call that works from where its asker stands,
// and one that only reads those words holds their spelling. So the
// rename is asked with no node to answer, and the call its refusal
// names is run letter for letter once one does.
#[test]
fn a_rename_refused_for_a_silent_node_names_the_call_that_renames_once_it_answers() {
    let dir = harbour();
    let home = dir.path();
    recorded(home);
    let mut asked = asking(home, &["rename", WAS]);
    let ran = asked.output().expect("mycelium runs");
    let said = String::from_utf8_lossy(&ran.stderr).into_owned();
    assert!(
        !ran.status.success() && ran.stdout.is_empty(),
        "wanted a rename refused where no node answers, and nothing printed: {said}"
    );
    let refused = format!(
        "'s node doesn't answer, so who shares {WAS} and who lives on it can't be read, and \
         nothing is renamed: say `mycelium rename {WAS}` again once it does.\n"
    );
    assert!(
        said.contains("mycelium: ") && said.ends_with(&refused),
        "wanted the refusal to open on the machine and end on the call that works: {said}"
    );
    assert!(
        record(home, WAS).join("README.md").is_file() && !record(home, GIVEN).exists(),
        "wanted nothing moved by a rename refused"
    );
    assert_eq!(
        called::named(&said),
        format!("mycelium rename {WAS}"),
        "wanted the call it names to be the rename, asked again"
    );

    stood(&home.join("mycelium/work.sock"));
    let ran = called::called(&said, &asked);
    let line = line_of(&ran.stdout, &ran.stderr);
    assert_eq!(
        [
            &line["quest"],
            &line["was"],
            &line["mentions"],
            &line["files"]
        ],
        [&json!(GIVEN), &json!(WAS), &json!(3), &json!(2)],
        "wanted the call it names to rename the hypha once its node answers: {line}"
    );
    let told = line["said"].as_str().unwrap_or_default();
    let ends = format!(
        ": 3 mentions rewritten in 2 files. Each machine that shares it takes the rename at \
         its link's next look, and a call that names {WAS} finds it."
    );
    assert!(
        told.starts_with(&format!("{WAS} is {GIVEN} on ")) && told.ends_with(&ends),
        "wanted what it says to whoever asked, whole: {told}"
    );
    assert_eq!(
        fs::read_to_string(record(home, GIVEN).join("README.md")).ok(),
        Some(readme(GIVEN)),
        "wanted the README under the id given, saying that id"
    );
    assert_eq!(
        fs::read_to_string(record(home, GIVEN).join("attachments/note.md")).ok(),
        Some(format!("of {GIVEN}\n")),
        "wanted the note rewritten with it"
    );
    assert!(
        scratch(home, GIVEN).join("notes/plan.md").is_file()
            && !scratch(home, WAS).exists()
            && !record(home, WAS).exists(),
        "wanted the scratch moved too, and nothing left under the id it had"
    );

    let ran = called::called(&said, &asked);
    let line = line_of(&ran.stdout, &ran.stderr);
    let told = line["said"].as_str().unwrap_or_default();
    assert!(
        line["mentions"] == 0 && told.contains(" already. Each machine that shares it"),
        "wanted the call run again to answer that the hypha is renamed already: {line}"
    );
}

// A machine another made takes each rename from the one that made
// it, so the command there moves nothing and says who to ask.
#[test]
fn a_rename_asked_on_a_machine_another_made_is_refused_naming_that_machine() {
    let dir = harbour();
    let home = dir.path();
    recorded(home);
    fs::create_dir_all(home.join("s/mycelium")).expect("its state made");
    fs::write(home.join("s/mycelium/made-by"), "skiff\n").expect("its maker recorded");
    let mut asked = asking(home, &["rename", WAS, "--machine", "tern"]);
    let ran = asked.output().expect("mycelium runs");
    let said = String::from_utf8_lossy(&ran.stderr).into_owned();
    let refused = format!(
        "mycelium: tern renames no hypha: one is renamed on a machine no machine made, and \
         skiff made this one. Ask a session there to run `mycelium rename {WAS}`.\n"
    );
    assert!(
        !ran.status.success() && said.ends_with(&refused),
        "wanted the rename refused in these words: {said}"
    );
    assert!(
        record(home, WAS).join("README.md").is_file() && !record(home, GIVEN).exists(),
        "wanted nothing moved"
    );
}
