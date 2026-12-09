//! A node told which of its SSH destinations is the machine that
//! keeps copies of the quests it shares: that one dial is held to the
//! one file of keys the word names, in words said before any other
//! option the node was given, and a node whose word names none of its
//! destinations, or a file it doesn't take or that names no key,
//! doesn't start.

use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::{Child, Output, Stdio};
use std::sync::mpsc;
use std::time::Duration;

use process::{made, mycelium};

mod process;

/// How long the node has to start, and then to dial, or to say why it
/// doesn't.
const PATIENCE: Duration = Duration::from_secs(30);

/// A line a file of keys may hold.
const A_KEY: &str = "192.0.2.7 ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIA\n";

/// A node that is stopped once the test is done with it, however it ends.
struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// The folders a node in `home` serves from, and one of programs,
/// given back with the search path it is first on. In it is a
/// stand-in for SSH that reaches nothing: each time it is run it
/// adds the words it was run with before the destination, as one
/// line, to `all-DESTINATION` there, and the first time it is asked
/// to go somewhere it keeps those words, a line each, in
/// `asked-DESTINATION` and then makes `went-DESTINATION`.
fn folders(home: &Path) -> (PathBuf, OsString) {
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(home.join("r").join("mycelium"))
        .expect("its runtime folder is made");
    let bin = home.join("bin");
    fs::create_dir_all(&bin).expect("a folder of programs");
    let ssh = bin.join("ssh");
    let says = "#!/bin/sh\nsaid=\nline=\n\
                while [ \"$1\" != -- ]; do said=\"$said$1\n\"; line=\"$line $1\"; shift; done\n\
                printf '%s\\n' \"$line\" >> \"${0%/*}/all-$2\"\n\
                [ -e \"${0%/*}/went-$2\" ] && exit 1\n\
                printf %s \"$said\" > \"${0%/*}/asked-$2\"\n: > \"${0%/*}/went-$2\"\nexit 1\n";
    fs::write(&ssh, says).expect("the stand-in is written");
    fs::set_permissions(&ssh, fs::Permissions::from_mode(0o755)).expect("it may run");
    let path = std::env::var_os("PATH").unwrap_or_default();
    let path =
        std::env::join_paths(std::iter::once(bin.clone()).chain(std::env::split_paths(&path)))
            .expect("a search path");
    (bin, path)
}

/// A node serving in `home` as kestrel, started with `words`, its log
/// kept in `home`'s `log`, the stand-in for SSH first on its search
/// path, in the folder given back.
fn dialling(home: &Path, words: &[&str]) -> (Running, PathBuf) {
    let (bin, path) = folders(home);
    let log = fs::File::create(home.join("log")).expect("its log is kept");
    let node = mycelium(home, &["node"])
        .args(["--machine", "kestrel"])
        .args(words)
        .env("PATH", path)
        .current_dir(home)
        .stderr(log)
        .spawn()
        .expect("the node starts");
    (Running(node), bin)
}

/// The words SSH was first run with to reach `destination`, before it.
fn asked(home: &Path, bin: &Path, destination: &str) -> Vec<String> {
    made(home, &bin.join(format!("went-{destination}")), PATIENCE);
    let said = fs::read_to_string(bin.join(format!("asked-{destination}")))
        .expect("what SSH was asked is kept");
    said.lines().map(str::to_owned).collect()
}

/// How a node in `home` started with `words` ends, where it does
/// within [`PATIENCE`], and whether it ran SSH at all: one that runs
/// on is stopped, and the test fails.
fn ends(home: &Path, words: &[&str]) -> (Output, bool) {
    let (bin, path) = folders(home);
    let node = mycelium(home, &["node"])
        .args(["--machine", "kestrel"])
        .args(words)
        .env("PATH", path)
        .current_dir(home)
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the node starts");
    let pid = rustix::process::Pid::from_child(&node);
    let (telling, told) = mpsc::channel();
    std::thread::spawn(move || telling.send(node.wait_with_output()));
    let Ok(ended) = told.recv_timeout(PATIENCE) else {
        let _ = rustix::process::kill_process(pid, rustix::process::Signal::KILL);
        panic!("a node started with {words:?} runs on");
    };
    let dialled = fs::read_dir(&bin)
        .expect("the folder of programs is read")
        .filter_map(Result::ok)
        .any(|entry| entry.file_name() != "ssh");
    (ended.expect("how it ended is read"), dialled)
}

/// Every dial of a node's says these of itself, before all else.
const OWN: [&str; 6] = [
    "-o",
    "BatchMode=yes",
    "-o",
    "ServerAliveInterval=15",
    "-o",
    "ServerAliveCountMax=3",
];

// The security seat's terms for home's half of a quest read that needs
// no machine of the person's awake (8 and 9 December 2026): the one
// dial of the machine that keeps copies proves the far end's key
// itself and takes none but one in the file its word names, said on
// the command line before anything else the node was given could say
// otherwise, and no other dial changes. Round
// council-20261209T001848267-000033 (F1, F2, F15): a connection
// opened before would prove no key, so the dial rides none; and the
// same destination named in a file of SSH links too is dialled once,
// by the held dial, where one spelt another way is dialled as it
// always was.
#[test]
fn the_dial_of_the_machine_that_keeps_copies_is_held_to_the_file_its_word_names() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let known = home.join("known");
    fs::write(&known, A_KEY).expect("a file of keys");
    let word = format!("mycelium@192.0.2.7={}", known.display());
    let links = home.join("links");
    fs::write(&links, "mycelium@192.0.2.7\nmycelium@192.0.2.9\n").expect("a file of SSH links");
    fs::set_permissions(&links, fs::Permissions::from_mode(0o644)).expect("it is the node's own");
    let links = links.display().to_string();
    let given = [
        "-o",
        "UserKnownHostsFile=/dev/null",
        "-o",
        "StrictHostKeyChecking=no",
        "-o",
        "ControlPath=/run/master",
    ];

    let (_node, bin) = dialling(
        home,
        &[
            "--ssh",
            "mycelium@192.0.2.7",
            "--ssh",
            "other@192.0.2.7",
            "--ssh-file",
            &links,
            "--ssh-option",
            given[1],
            "--ssh-option",
            given[3],
            "--ssh-option",
            given[5],
            "--ssh-keeps-copies",
            &word,
        ],
    );

    let file = format!("UserKnownHostsFile={}", known.display());
    let held = [
        "-o",
        "StrictHostKeyChecking=yes",
        "-o",
        "VerifyHostKeyDNS=no",
        "-o",
        "KnownHostsCommand=none",
        "-o",
        file.as_str(),
        "-o",
        "GlobalKnownHostsFile=/dev/null",
        "-o",
        "UpdateHostKeys=no",
        "-o",
        "NoHostAuthenticationForLocalhost=no",
        "-o",
        "ControlPath=none",
        "-o",
        "ControlMaster=no",
    ];
    assert_eq!(
        asked(home, &bin, "mycelium@192.0.2.7"),
        [OWN.as_slice(), &held, &given].concat(),
        "the dial of the machine that keeps copies says what holds it to the file \
         before any option the node was given, which SSH then reads past"
    );
    assert_eq!(
        asked(home, &bin, "other@192.0.2.7"),
        [OWN.as_slice(), &given].concat(),
        "and a dial spelt any other way says what it always did, whatever it reaches"
    );
    assert_eq!(
        asked(home, &bin, "mycelium@192.0.2.9"),
        [OWN.as_slice(), &given].concat(),
        "as does one the file of SSH links names, read by now"
    );
    let every = fs::read_to_string(bin.join("all-mycelium@192.0.2.7"))
        .expect("every run of SSH to it is kept");
    assert!(
        every.lines().all(|run| run.contains(&file)),
        "the file's line naming the same destination dials it no second time, unheld: {every}"
    );
}

// A word the node can't keep lets nothing in by being ignored, but
// whoever wrote it would read a node that runs as one that keeps it.
// Round council-20261209T001848267-000033 (F3, F4, F6, F7, F17): a
// file that names no key, or that the node wouldn't take as a links
// file of its own, is one it can't keep the word by; each letter SSH
// reads as more than a name is refused by itself; and a node that
// doesn't start dials nothing.
#[test]
fn a_node_whose_word_of_copies_it_cannot_keep_does_not_start() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let at = |name: &str| home.join(name).display().to_string();
    fs::write(at("empty"), "").expect("a file of no keys");
    fs::write(at("remarks"), "# no key yet\n\n").expect("a file of remarks");
    fs::write(at("shared"), A_KEY).expect("a file of keys");
    fs::set_permissions(at("shared"), fs::Permissions::from_mode(0o664))
        .expect("its group may write it");
    fs::create_dir(at("folder")).expect("a folder");
    let dials = ["--ssh", "mycelium@192.0.2.7"];
    let to = |file: &str| format!("mycelium@192.0.2.7={file}");
    let unkept = "as the one file mycelium@192.0.2.7's key is read from, and";

    for (file, why) in [
        (at("none"), "it isn't taken: No such file"),
        (at("empty"), "it holds no line that could name a key"),
        (at("remarks"), "it holds no line that could name a key"),
        (
            at("shared"),
            "it isn't taken: its group or anyone may write it",
        ),
        (at("folder"), "it isn't taken: it isn't a plain file"),
        (
            "/dev/zero".to_owned(),
            "it isn't taken: it isn't a plain file",
        ),
    ] {
        let word = to(&file);
        let (ended, dialled) = ends(
            home,
            &[dials.as_slice(), &["--ssh-keeps-copies", word.as_str()]].concat(),
        );
        let said = String::from_utf8_lossy(&ended.stderr);
        assert_eq!(
            ended.status.code(),
            Some(1),
            "{file}: it ends as a run that failed: {said}"
        );
        assert!(
            said.contains(unkept) && said.contains(why),
            "{file}: it doesn't say why it won't start: {said}"
        );
        assert!(!dialled, "{file}: and it dialled nothing");
    }
}

// Round council-20261209T001848267-000033 (F7, F8): a word naming no
// dial of the node's own is the start line asked wrongly, as one
// given twice or naming a file SSH would read as more than a name is.
#[test]
fn a_word_of_copies_that_names_no_dial_or_no_plain_file_is_a_wrong_start_line() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let dials = ["--ssh", "mycelium@192.0.2.7"];
    let elsewhere = "mycelium@192.0.2.9=/keys/known";
    let twice = [
        "--ssh-keeps-copies",
        "mycelium@192.0.2.7=/keys/known",
        "--ssh-keeps-copies",
        "mycelium@192.0.2.7=/keys/known",
    ];
    let wrong = [
        (
            [dials.as_slice(), &["--ssh-keeps-copies", elsewhere]].concat(),
            "which is none of this node's --ssh destinations (mycelium@192.0.2.7)",
        ),
        (
            vec!["--ssh-keeps-copies", elsewhere],
            "which is none of this node's --ssh destinations (it has none)",
        ),
        (
            [dials.as_slice(), &twice].concat(),
            "cannot be used multiple times",
        ),
    ];
    for (words, why) in wrong {
        let (ended, dialled) = ends(home, &words);
        let said = String::from_utf8_lossy(&ended.stderr);
        assert_eq!(
            ended.status.code(),
            Some(64),
            "{words:?}: it ends as a wrong ask: {said}"
        );
        assert!(
            said.contains(why),
            "{words:?}: it doesn't say what is wrong with it: {said}"
        );
        assert!(!dialled, "{words:?}: and it dialled nothing");
    }
    for (word, why) in [
        ("mycelium@192.0.2.7", "it says no `=`"),
        ("mycelium@192.0.2.7=known", "is not whole from the root"),
        ("=/keys/known", "names no destination, or no file"),
        ("mycelium@192.0.2.7=", "names no destination, or no file"),
        ("mycelium@192.0.2.7=/keys/kn own", "more than a file's name"),
        (
            "mycelium@192.0.2.7=/keys/kn\town",
            "more than a file's name",
        ),
        ("mycelium@192.0.2.7=/keys/%h", "more than a file's name"),
        (
            "mycelium@192.0.2.7=/keys/${HOME}",
            "more than a file's name",
        ),
        ("mycelium@192.0.2.7=/keys/a=b", "more than a file's name"),
        (
            "mycelium@192.0.2.7=/keys/\"known\"",
            "more than a file's name",
        ),
        ("mycelium@192.0.2.7=/keys/kn'own", "more than a file's name"),
        (
            "mycelium@192.0.2.7=/keys/kn\\own",
            "more than a file's name",
        ),
    ] {
        let (ended, dialled) = ends(
            home,
            &[dials.as_slice(), &["--ssh-keeps-copies", word]].concat(),
        );
        let said = String::from_utf8_lossy(&ended.stderr);
        assert_eq!(
            ended.status.code(),
            Some(64),
            "{word}: it ends as a wrong ask: {said}"
        );
        assert!(
            said.contains(why),
            "{word}: it doesn't say what is wrong with it: {said}"
        );
        assert!(!dialled, "{word}: and it dialled nothing");
    }
}

// A node given no such word dials as it always did.
#[test]
fn a_node_given_no_word_of_copies_holds_no_dial_to_a_file() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();

    let (_node, bin) = dialling(
        home,
        &[
            "--ssh",
            "mycelium@192.0.2.7",
            "--ssh-option",
            "IdentitiesOnly=yes",
        ],
    );

    assert_eq!(
        asked(home, &bin, "mycelium@192.0.2.7"),
        [OWN.as_slice(), &["-o", "IdentitiesOnly=yes"]].concat(),
        "its own three words, then the options it was given"
    );
}
