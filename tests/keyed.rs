//! A node given more keys than one to take mycelium by: by its flag
//! given again, or by its unit's words in its environment, the first
//! where a build that knows one key alone reads it and the rest where
//! such a build reads past them. It says which names it takes builds
//! by, and takes none where any of what it was given is no key.

use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::DirBuilderExt;
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::process::{Child, Command, ExitStatus};
use std::sync::mpsc;
use std::time::Duration;

use process::{made, mycelium};

mod process;

/// How long the node has to start, and then to end.
const PATIENCE: Duration = Duration::from_secs(30);

/// A home whose runtime folder is made, for a node to serve in.
fn home() -> tempfile::TempDir {
    let home = tempfile::tempdir().expect("a home");
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(home.path().join("r"))
        .expect("its runtime folder is made");
    home
}

/// The node `starting` starts under `home`, once it serves, with the
/// watch that shows it does: it serves once it answers, since a
/// socket bound is not yet a node that hears its service manager's
/// stop. Its log is the file `said` there.
fn served(home: &Path, starting: &mut Command) -> (Child, UnixStream) {
    let said = fs::File::create(home.join("said")).expect("somewhere to say");
    let node = starting.stderr(said).spawn().expect("the node starts");
    let socket = home.join("r").join("mycelium").join("work.sock");
    made(&home.join("r"), &socket, PATIENCE);
    let mut watching = UnixStream::connect(&socket).expect("the node answers");
    watching
        .write_all(b"{\"Watch\":{\"groups\":\">\",\"recent\":0}}\n")
        .expect("a watch asked");
    let mut first = String::new();
    BufReader::new(&watching)
        .read_line(&mut first)
        .expect("the watch answered");
    assert!(first.contains("Watching"), "it serves: {first}");
    (node, watching)
}

/// What the node under `home` said in its log, once it is told to
/// stop and has ended well.
fn said_once_ended(home: &Path, mut node: Child) -> String {
    let pid = rustix::process::Pid::from_child(&node);
    rustix::process::kill_process(pid, rustix::process::Signal::TERM).expect("told to stop");
    let (ending, ended) = mpsc::channel::<ExitStatus>();
    std::thread::spawn(move || {
        let _ = ending.send(node.wait().expect("it ends"));
    });
    let status = ended.recv_timeout(PATIENCE).expect("the node ends");
    let said = fs::read_to_string(home.join("said")).unwrap_or_default();
    assert!(status.success(), "the node ended {status}: {said}");
    said
}

/// What `home`'s node answers a take of a build of mycelium, which a
/// node with no key refuses before nix is asked anything.
fn take_answered(home: &Path) -> String {
    let build = "/nix/store/0123456789abcdfghijklmnpqrsvwxyz-mycelium";
    let asked = mycelium(home, &["take", "tern", "mycelium", build])
        .output()
        .expect("a take is asked");
    format!(
        "{}{}",
        String::from_utf8_lossy(&asked.stdout),
        String::from_utf8_lossy(&asked.stderr)
    )
}

/// Stand-ins for nix in `dir`: a `nix-store` that fetches anything,
/// and a `nix` that keeps each word it is asked, a line apiece, in
/// `asked` there and finds no build signed. Each is put in place by
/// a child process, since another test's fork holding the file open
/// for writing would keep it from running.
fn nix_finding_none_signed(dir: &Path) {
    let asked = dir.join("asked");
    let nix = format!(
        "printf '%s\\n' \"$@\" >> '{}'\necho 'error: it is untrusted' >&2\nexit 1\n",
        asked.display()
    );
    for (name, body) in [("nix-store", "exit 0\n"), ("nix", nix.as_str())] {
        let text = dir.join(format!("{name}.sh"));
        fs::write(&text, format!("#!/bin/sh\n{body}")).expect("the stand-in is written");
        let put = Command::new("install")
            .args(["-m", "755"])
            .arg(&text)
            .arg(dir.join(name))
            .status()
            .expect("install runs");
        assert!(put.success(), "{name} is put in place");
    }
}

// KP0L6A c3d5c68f, 7 December 2026: every room's builds are to be
// signed by one key, and a node took mycelium by one key alone, so no
// room could take a build signed by the new key while it still took
// those of the old. A node is given each key by its flag, given again,
// and says in its log which names it takes builds by: whoever holds
// any one of them decides what the node runs as.
#[test]
fn a_node_given_its_flag_again_takes_mycelium_by_each_key_and_says_which() {
    let home = home();
    let home = home.path();
    let mut node = mycelium(home, &["node", "--machine", "tern"]);
    node.args(["--take-key", "house-1:a2V5", "--take-key=one-1:a2V5"]);
    let (node, _watching) = served(home, &mut node);
    let said = said_once_ended(home, node);
    assert!(
        said.contains("mycelium: this node takes a build of mycelium signed by house-1 or one-1"),
        "its log names each key it takes builds by: {said}"
    );
}

// What the keys are for: nix is asked of a build alone with each key
// the node was given trusted and no other, so a build any one of them
// signed is taken, and one none of them signed is refused in words
// naming them all. Nix is stood in for here, and finds none signed.
#[test]
fn a_node_asks_nix_of_a_build_by_every_key_it_was_given_and_no_other() {
    let home = home();
    let home = home.path();
    let nix = home.join("nix");
    fs::create_dir(&nix).expect("a folder for nix's stand-ins");
    nix_finding_none_signed(&nix);
    let path = std::env::var("PATH").unwrap_or_default();
    let mut node = mycelium(home, &["node", "--machine", "tern"]);
    node.args(["--take-key", "house-1:a2V5", "--take-key", "one-1:a2V5"])
        .env("PATH", format!("{}:{path}", nix.display()));
    let (node, _watching) = served(home, &mut node);
    let answered = take_answered(home);
    assert!(
        answered.contains("nix couldn't find a signature of house-1 or one-1 on /nix/store/"),
        "the refusal names each key the build could have been signed by: {answered}"
    );
    let asked = fs::read_to_string(nix.join("asked")).unwrap_or_default();
    let asked: Vec<&str> = asked.lines().collect();
    let trusted = asked.windows(2).find_map(|pair| match pair {
        ["trusted-public-keys", keys] => Some(*keys),
        _ => None,
    });
    assert_eq!(
        trusted,
        Some("house-1:a2V5 one-1:a2V5"),
        "nix is told to trust the node's keys and no other: {asked:?}"
    );
    said_once_ended(home, node);
}

// A unit starts whichever build its link names. A build that knows
// one key alone reads `MYCELIUM_TAKE_KEY` whole as that key, so given
// two there it would take no build, and never the one that reads
// both. The keys beside the first go in a variable of their own,
// which such a build reads past. Linux alone says what a process was
// started with.
#[cfg(target_os = "linux")]
#[test]
fn a_node_reads_the_keys_beside_its_first_from_a_variable_of_their_own() {
    let home = home();
    let home = home.path();
    let mut node = mycelium(home, &["node", "--machine", "tern"]);
    node.env("MYCELIUM_TAKE_KEY", "house-1:a2V5")
        .env("MYCELIUM_TAKE_KEY_ALSO", "one-1:a2V5  spare-1:a2V5\n");
    let (node, _watching) = served(home, &mut node);
    let started_with = |what: &str| {
        let read = fs::read(format!("/proc/{}/{what}", node.id())).expect("the system says");
        String::from_utf8_lossy(&read).replace('\0', " ")
    };
    let (variables, words) = (started_with("environ"), started_with("cmdline"));
    assert!(
        !variables.contains("MYCELIUM_TAKE_KEY"),
        "nothing it starts inherits a key: {variables}"
    );
    assert!(
        words.contains("--take-key=house-1:a2V5 --take-key=one-1:a2V5 --take-key=spare-1:a2V5 "),
        "it serves with each word as a key of its own, the first first: {words}"
    );
    let said = said_once_ended(home, node);
    assert!(
        said.contains("signed by house-1 or one-1 or spare-1"),
        "and its log names each: {said}"
    );
}

// The keys beside the first given and no first, a node takes builds
// by those: a unit whose first key was let go names what is left.
#[test]
fn a_node_given_keys_beside_no_first_takes_mycelium_by_those() {
    let home = home();
    let home = home.path();
    let mut node = mycelium(home, &["node", "--machine", "tern"]);
    node.env("MYCELIUM_TAKE_KEY", "")
        .env("MYCELIUM_TAKE_KEY_ALSO", "one-1:a2V5");
    let (node, _watching) = served(home, &mut node);
    let said = said_once_ended(home, node);
    assert!(
        said.contains("mycelium: this node takes a build of mycelium signed by one-1\n"),
        "its log names the one it has: {said}"
    );
}

// A list written wrongly widens nothing and narrows to nothing: one
// word among a node's keys that is no key, and it takes no mycelium,
// as a node given what is no key always has, saying which word. It
// starts all the same, since a node kept down could be mended by no
// take.
#[test]
fn a_node_given_what_is_no_key_among_its_keys_starts_and_takes_no_mycelium() {
    for by_flag in [false, true] {
        let home = home();
        let home = home.path();
        let mut node = mycelium(home, &["node", "--machine", "tern"]);
        if by_flag {
            node.args(["--take-key", "house-1:a2V5", "--take-key", "stranger"]);
        } else {
            node.env("MYCELIUM_TAKE_KEY", "house-1:a2V5")
                .env("MYCELIUM_TAKE_KEY_ALSO", "one-1:a2V5 stranger");
        }
        let (node, _watching) = served(home, &mut node);
        let answered = take_answered(home);
        assert!(
            answered.contains("was given no key"),
            "by its flag {by_flag}: it takes no mycelium, as a node given no key: {answered}"
        );
        let said = said_once_ended(home, node);
        assert!(
            said.contains("\"stranger\" is no key as nix writes one"),
            "by its flag {by_flag}: its log says which word is none: {said}"
        );
        assert!(
            !said.contains("takes a build of mycelium signed by"),
            "by its flag {by_flag}: and names no key it takes builds by: {said}"
        );
    }
}
