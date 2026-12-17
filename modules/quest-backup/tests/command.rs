//! The quest-backup command as home.nix runs it: a back-up published to a
//! remote, and a restore of it into another home, each saying what it did
//! and exiting as it should, and a back-up stopped with a push under way.

use std::fs;
use std::io::{Read, Write};
use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use quest_backup::scratch::Scratch;
use serde_json::{Value, json};

/// A home with the three stores, as a fresh harness leaves them, and one
/// quest: the settings that name them.
fn home(root: &Path) -> Value {
    let quests = root.join("quests");
    fs::create_dir_all(quests.join("QEST-20260924-AAAAAA")).unwrap();
    fs::write(quests.join("QEST-20260924-AAAAAA/README.md"), "# One\n").unwrap();
    fs::write(
        root.join("rules.json"),
        "[{\"id\": \"r1\", \"text\": \"one\"}]\n",
    )
    .unwrap();
    rusqlite::Connection::open(root.join("memory.db"))
        .unwrap()
        .execute_batch(
            "CREATE TABLE facts (id INTEGER PRIMARY KEY AUTOINCREMENT, scope TEXT NOT NULL, \
             text TEXT NOT NULL, created_at INTEGER NOT NULL);
             INSERT INTO facts (scope, text, created_at) VALUES ('global', 'a fact', 1);",
        )
        .unwrap();
    stores(root)
}

/// The settings that name a home's stores.
fn stores(root: &Path) -> Value {
    json!({
        "quests": root.join("quests"),
        "rules": root.join("rules.json"),
        "memory": root.join("memory.db"),
        "repository": root.join("backup/quests.git"),
    })
}

/// A command's words: its name, these settings written as a file under
/// `root`, one set's keys over the last's, and the words after them.
fn line(command: &str, root: &Path, settings: &[&Value], after: &[&str]) -> Vec<String> {
    let mut told = serde_json::Map::new();
    for set in settings {
        told.extend(set.as_object().unwrap().clone());
    }
    fs::create_dir_all(root).unwrap();
    let file = root.join("settings.json");
    fs::write(&file, Value::Object(told).to_string()).unwrap();
    [
        command.to_owned(),
        "--config".to_owned(),
        file.to_string_lossy().into_owned(),
    ]
    .into_iter()
    .chain(after.iter().map(|word| (*word).to_owned()))
    .collect()
}

/// The command, run to its end.
fn quest_backup(root: &Path, arguments: &[String]) -> Output {
    command(root, arguments).output().unwrap()
}

/// The command, kept from the machine's git settings.
fn command(root: &Path, arguments: &[String]) -> Command {
    let gitconfig = root.join("gitconfig");
    fs::write(
        &gitconfig,
        "[user]\n\tname = Test\n\temail = test@example.com\n",
    )
    .unwrap();
    let mut command = Command::new(env!("CARGO_BIN_EXE_quest-backup"));
    for (name, _) in
        std::env::vars_os().filter(|(name, _)| name.as_encoded_bytes().starts_with(b"GIT_"))
    {
        command.env_remove(name);
    }
    command
        .env("HOME", root)
        .env("GIT_CONFIG_GLOBAL", &gitconfig)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .args(arguments);
    command
}

fn run(tool: &str, arguments: &[&str]) -> String {
    let output = Command::new(tool).args(arguments).output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// The settings that publish as the machine `mac` to a new bare remote
/// under `root`, sealed to a key made there.
fn publishing_to_a_new_remote(root: &Path) -> Value {
    let identity: PathBuf = root.join("machine.txt");
    run("age-keygen", &["-o", &identity.to_string_lossy()]);
    let recipient = run("age-keygen", &["-y", &identity.to_string_lossy()]);
    let remote = root.join("remote.git");
    run(
        "git",
        &["init", "--quiet", "--bare", &remote.to_string_lossy()],
    );
    json!({
        "remote": remote,
        "machine": "mac",
        "recipients": [recipient.trim()],
        "identities": [identity],
    })
}

#[test]
fn backs_up_and_restores_through_the_command_line() {
    let scratch = Scratch::new().unwrap();
    let root = scratch.path();
    let publishing = publishing_to_a_new_remote(root);

    let mac = root.join("mac");
    let backing_up = line(
        "back-up",
        &mac,
        &[&home(&mac), &publishing],
        &["--retries", "0"],
    );
    let backed_up = quest_backup(root, &backing_up);

    let said = text(&backed_up.stdout);
    assert!(
        backed_up.status.success(),
        "{said}{}",
        text(&backed_up.stderr)
    );
    assert!(said.contains(" committed "), "{said}");
    assert!(
        regex::Regex::new(
            r"; sealed bundles/000001\.bundle\.age; pushed [0-9.]+ [KM]?B in [0-9]+ s\n$"
        )
        .unwrap()
        .is_match(&said),
        "{said}"
    );

    let linux = root.join("linux");
    let restoring = line(
        "restore",
        &linux,
        &[&stores(&linux), &publishing],
        &[
            "--from",
            "mac",
            "--snapshot",
            &root.join("snapshot").to_string_lossy(),
        ],
    );
    let restored = quest_backup(root, &restoring);

    assert!(restored.status.success(), "{}", text(&restored.stderr));
    assert_eq!(
        text(&restored.stdout),
        format!(
            "restored 1 new hyphae; 1 rules (r1) and 1 facts; the stores as they were are in {}\n",
            root.join("snapshot").display()
        )
    );
    assert_eq!(
        fs::read_to_string(linux.join("quests/QEST-20260924-AAAAAA/README.md")).unwrap(),
        "# One\n"
    );
}

/// Long enough for a busy builder to get through a step that takes an
/// idle one a moment.
const A_BUSY_BUILDER_GETS_THERE: Duration = Duration::from_mins(2);

/// A folder to put first on the PATH, holding a git whose push starts a
/// helper and waits on it for good, as a push whose answer was cut short
/// does. The helper says "here" into the FIFO at `gate` and holds it open
/// for as long as it lives. Every other call is git's own.
///
/// Written by a shell, so the file is open to write in no process that
/// outlives the writing: one written here could be found busy by the
/// command that starts it.
fn a_git_whose_push_hangs(root: &Path, gate: &Path) -> PathBuf {
    let path = std::env::var_os("PATH").expect("a PATH to find git on");
    let git = std::env::split_paths(&path)
        .map(|directory| directory.join("git"))
        .find(|git| git.is_file())
        .expect("git on the PATH");
    let folder = root.join("stand-ins");
    fs::create_dir_all(&folder).unwrap();
    let script = format!(
        "#!/bin/sh\nfor word; do\n  if [ \"$word\" = push ]; then\n    (echo here; exec sleep \
         600) > '{gate}' &\n    wait\n    exit 1\n  fi\ndone\nexec '{git}' \"$@\"\n",
        gate = gate.display(),
        git = git.display()
    );
    let mut writer = Command::new("sh")
        .args(["-c", "cat > \"$1\" && chmod 755 \"$1\"", "sh"])
        .arg(folder.join("git"))
        .stdin(Stdio::piped())
        .spawn()
        .unwrap();
    writer
        .stdin
        .take()
        .unwrap()
        .write_all(script.as_bytes())
        .unwrap();
    assert!(
        writer.wait().unwrap().success(),
        "the stand-in wasn't written"
    );
    folder
}

/// A back-up run until its push hangs, then sent each of `signals` in
/// turn: the signal that ended it, once what its push started has ended.
/// `starts` is the shell line that starts the command given as its
/// words, as `exec "$0" "$@"` does.
fn stopped_with_a_push_under_way(starts: &str, signals: &[&str]) -> Option<i32> {
    let scratch = Scratch::new().unwrap();
    let root = scratch.path();
    let publishing = publishing_to_a_new_remote(root);
    let gate = root.join("gate");
    run("mkfifo", &[&gate.to_string_lossy()]);
    let mut places = vec![a_git_whose_push_hangs(root, &gate)];
    places.extend(std::env::split_paths(&std::env::var_os("PATH").unwrap()));
    let mac = root.join("mac");
    let backing_up = line(
        "back-up",
        &mac,
        &[&home(&mac), &publishing],
        &["--retries", "0"],
    );
    // What the push's helper says, then that it has ended: the FIFO opens
    // once the helper has it open to write, and reads to its end once
    // nothing does.
    let (says, said) = mpsc::channel();
    let read = gate.clone();
    thread::spawn(move || {
        let mut here = [0; 5];
        let started = fs::File::open(read).and_then(|mut gate| {
            gate.read_exact(&mut here)?;
            let _ = says.send(String::from_utf8_lossy(&here).into_owned());
            gate.read_to_end(&mut Vec::new())
        });
        let _ = says.send(if started.is_ok() { "ended" } else { "unread" }.to_owned());
    });
    let errors = root.join("errors");
    let direct = command(root, &backing_up);
    let mut through_a_shell = Command::new("sh");
    through_a_shell
        .args(["-c", starts])
        .arg(direct.get_program())
        .args(direct.get_args());
    for (name, value) in direct.get_envs() {
        match value {
            Some(value) => through_a_shell.env(name, value),
            None => through_a_shell.env_remove(name),
        };
    }

    let mut running = through_a_shell
        .env("PATH", std::env::join_paths(places).unwrap())
        .stdout(Stdio::null())
        .stderr(fs::File::create(&errors).unwrap())
        .spawn()
        .unwrap();
    // What the back-up said and how it stands, for a failure to say why.
    let state = |running: &mut std::process::Child| {
        let ended = running.try_wait();
        let _ = running.kill();
        format!(
            "it ended as {ended:?} and said: {}",
            fs::read_to_string(&errors).unwrap_or_default()
        )
    };
    match said.recv_timeout(A_BUSY_BUILDER_GETS_THERE).as_deref() {
        Ok("here\n") => {}
        other => panic!(
            "the back-up never reached its push ({other:?}); {}",
            state(&mut running)
        ),
    }
    for signal in signals {
        run("sh", &["-c", &format!("kill -{signal} {}", running.id())]);
    }

    match said.recv_timeout(A_BUSY_BUILDER_GETS_THERE).as_deref() {
        Ok("ended") => {}
        other => panic!(
            "what the push started outlived the back-up ({other:?}); {}",
            state(&mut running)
        ),
    }
    running.wait().unwrap().signal()
}

#[test]
fn a_back_up_stopped_with_a_push_under_way_ends_what_the_push_started() {
    for (signal, number) in [("TERM", 15), ("INT", 2), ("HUP", 1)] {
        assert_eq!(
            stopped_with_a_push_under_way("exec \"$0\" \"$@\"", &[signal]),
            Some(number),
            "the back-up didn't end by the {signal} that stopped it"
        );
    }
}

#[test]
fn a_back_up_started_ignoring_a_signal_still_ignores_it() {
    assert_eq!(
        stopped_with_a_push_under_way("trap '' HUP; exec \"$0\" \"$@\"", &["HUP", "TERM"]),
        Some(15),
        "a back-up started ignoring HUP didn't run on to the TERM after it"
    );
}

/// The settings that name a remote nothing answers at.
fn a_remote_out_of_reach() -> Value {
    json!({"remote": "https://example.com/b"})
}

#[test]
fn a_restore_with_nothing_to_open_the_chain_is_asked_wrongly_and_says_what_to_try() {
    let scratch = Scratch::new().unwrap();
    let root = scratch.path();
    let restoring = line(
        "restore",
        root,
        &[&stores(root), &a_remote_out_of_reach()],
        &["--from", "mac"],
    );

    let refused = quest_backup(root, &restoring);

    assert_eq!(refused.status.code(), Some(64));
    let said = text(&refused.stderr);
    assert!(
        said.contains("nothing here can open the chain")
            && said.contains("try  quest-backup restore --from mac --yubikey"),
        "{said}"
    );
}

#[test]
fn publishing_without_a_recipient_is_configured_wrongly() {
    let scratch = Scratch::new().unwrap();
    let root = scratch.path();
    let backing_up = line(
        "back-up",
        root,
        &[&stores(root), &a_remote_out_of_reach()],
        &[],
    );

    let refused = quest_backup(root, &backing_up);

    assert_eq!(refused.status.code(), Some(78));
    assert!(
        text(&refused.stderr).contains("publishing needs at least one recipient"),
        "{}",
        text(&refused.stderr)
    );
}

#[test]
fn a_run_that_breaks_says_what_and_why_and_exits_1() {
    let scratch = Scratch::new().unwrap();
    let root = scratch.path();
    fs::write(root.join("file"), "").unwrap();
    let under_a_file = json!({"repository": root.join("file/quests.git")});
    let backing_up = line("back-up", root, &[&home(root), &under_a_file], &[]);

    let broke = quest_backup(root, &backing_up);

    assert_eq!(broke.status.code(), Some(1));
    let said = text(&broke.stderr);
    let lines: Vec<&str> = said.lines().collect();
    assert!(
        matches!(lines[..], [what, why]
            if what.ends_with("quest-backup broke") && why.starts_with("  making ")),
        "{said}"
    );
}

#[test]
fn retries_past_what_a_run_can_count_are_asked_wrongly() {
    let scratch = Scratch::new().unwrap();
    let root = scratch.path();
    let backing_up = line(
        "back-up",
        root,
        &[&stores(root)],
        &["--retries", "5000000000"],
    );

    let refused = quest_backup(root, &backing_up);

    assert_eq!(refused.status.code(), Some(64));
    assert!(
        text(&refused.stderr).contains("--retries takes a count of at most 4294967295"),
        "{}",
        text(&refused.stderr)
    );
}

#[test]
fn typed_bare_it_answers_its_help_and_each_command_its_own() {
    let scratch = Scratch::new().unwrap();
    let words =
        |words: &[&str]| -> Vec<String> { words.iter().map(|word| (*word).to_owned()).collect() };

    let bare = quest_backup(scratch.path(), &[]);
    let helped = quest_backup(scratch.path(), &words(&["back-up", "--help"]));
    let read = quest_backup(scratch.path(), &words(&["--help", "--format", "json"]));

    for (asked, answered) in [
        ("bare", &bare),
        ("back-up --help", &helped),
        ("as JSON", &read),
    ] {
        assert_eq!(
            (answered.status.code(), text(&answered.stderr)),
            (Some(0), String::new()),
            "{asked}"
        );
    }
    assert!(
        text(&bare.stdout).starts_with("Usage:  quest-backup"),
        "{}",
        text(&bare.stdout)
    );
    assert!(
        text(&helped.stdout).contains("--retries N") && !text(&helped.stdout).contains("--from"),
        "{}",
        text(&helped.stdout)
    );
    let facts: Value = serde_json::from_slice(&read.stdout).unwrap();
    assert_eq!(facts["schema"], "help/1");
}

#[test]
fn asked_for_json_a_back_up_answers_one_object_of_facts_and_no_line() {
    let scratch = Scratch::new().unwrap();
    let root = scratch.path();
    let backing_up = line("back-up", root, &[&home(root)], &["--json"]);

    let backed_up = quest_backup(root, &backing_up);

    assert!(backed_up.status.success(), "{}", text(&backed_up.stderr));
    let facts: Value = serde_json::from_slice(&backed_up.stdout).unwrap();
    assert_eq!(
        (&facts["schema"], &facts["tries"], &facts["pushed"]),
        (&json!("quest-backup.back-up/1"), &json!(1), &json!(false)),
        "{facts}"
    );
    assert!(
        facts["commit"].is_string(),
        "a first run committed nothing: {facts}"
    );
}
