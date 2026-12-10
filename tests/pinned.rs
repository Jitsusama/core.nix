//! A node told which of its SSH destinations is the machine that
//! keeps copies of the quests it shares: that one dial is held to the
//! one file of keys the word names, reading no configuration file,
//! in words said before all else, and a node whose word names none of its
//! destinations, or a file it doesn't take or that names no key,
//! doesn't start; and, over the link two nodes make through that
//! dial, what that machine is sent and what is taken of it.
//!
//! Long because its tests of the link each start two whole nodes, and
//! share with the dial's tests the stand-ins that start one.

use std::collections::HashMap;
use std::ffi::OsString;
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Output, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use notify::{RecursiveMode, Watcher};
use process::{made, mycelium};
use serde_json::{Value, json};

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

/// Waits up to [`PATIENCE`] for the node in `home` to have said
/// `words` in its log there, hearing each change in `home`, and gives
/// back all the log said by then.
fn says(home: &Path, words: &str) -> String {
    let (telling, told) = mpsc::channel();
    let mut watcher = notify::recommended_watcher(telling).expect("a watcher");
    watcher
        .watch(home, RecursiveMode::NonRecursive)
        .expect("the folder is watched");
    let deadline = Instant::now() + PATIENCE;
    loop {
        let so_far = fs::read_to_string(home.join("log")).unwrap_or_default();
        if so_far.contains(words) {
            return so_far;
        }
        let left = deadline.saturating_duration_since(Instant::now());
        assert!(!left.is_zero(), "the node never said {words:?}: {so_far}");
        // A watch that fails or times out has the log read again.
        let _ = told.recv_timeout(left);
    }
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

/// A file of keys in `home` as `name`, saying `said`, which its user
/// alone may write, whatever the mask the test runs under would
/// leave it.
fn keys(home: &Path, name: &str, said: &str) -> PathBuf {
    let file = home.join(name);
    fs::write(&file, said).expect("a file of keys");
    fs::set_permissions(&file, fs::Permissions::from_mode(0o644))
        .expect("its user alone may write it");
    file
}

/// What a real SSH, the first on this test's own search path, reads
/// `words` before `destination` as, each option by its name in small
/// letters: asked what it would do (`ssh -G`), it dials nothing.
fn read_by_ssh(words: &[String], destination: &str) -> HashMap<String, String> {
    let path = std::env::var_os("PATH").unwrap_or_default();
    let ssh = std::env::split_paths(&path)
        .map(|folder| folder.join("ssh"))
        .find(|ssh| ssh.is_file())
        .expect("a real SSH is on the search path, as the checks give one");
    let read = std::process::Command::new(&ssh)
        .arg("-G")
        .args(words)
        .args(["--", destination])
        .stdin(Stdio::null())
        .output()
        .expect("SSH runs");
    assert!(
        read.status.success(),
        "{} takes {words:?} as no line of its own: {}",
        ssh.display(),
        String::from_utf8_lossy(&read.stderr)
    );
    String::from_utf8_lossy(&read.stdout)
        .lines()
        .filter_map(|line| line.split_once(' '))
        .map(|(name, value)| (name.to_owned(), value.to_owned()))
        .collect()
}

/// Every dial of a node's says these of itself, before all a node
/// was given.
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
// the command line before anything else could say otherwise, and no
// other dial changes. Round
// council-20261209T001848267-000033 (F1, F2, F15): a connection
// opened before would prove no key, so the dial rides none; and the
// same destination named in a file of SSH links too is dialled once,
// by the held dial, where one spelt another way is dialled as it
// always was. Round council-20261209T010421702-000035 (F5, F14, F25):
// that the file's line dials it no second time is read from the
// node's own word of each line it dials, said in the file's order,
// not from an instant at which no second run had come yet.
#[test]
fn the_dial_of_the_machine_that_keeps_copies_is_held_to_the_file_its_word_names() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let known = keys(home, "known", A_KEY);
    let word = format!("tern=mycelium@192.0.2.7={}", known.display());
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
        "-F",
        "/dev/null",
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
        "CheckHostIP=no",
        "-o",
        "NoHostAuthenticationForLocalhost=no",
        "-o",
        "ControlPath=none",
        "-o",
        "ControlMaster=no",
    ];
    assert_eq!(
        asked(home, &bin, "mycelium@192.0.2.7"),
        [held.as_slice(), &OWN, &given].concat(),
        "the dial of the machine that keeps copies reads no configuration file and says \
         what holds it to the file before all else, which SSH then reads past"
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
    let names = |destination: &str| format!("names ssh {destination}, dialled now");
    let log = says(home, &names("mycelium@192.0.2.9"));
    assert!(
        !log.contains(&names("mycelium@192.0.2.7")),
        "the file's line naming the same destination, read before the one it dialled, \
         dials it no second time, unheld: {log}"
    );
    let every = fs::read_to_string(bin.join("all-mycelium@192.0.2.7"))
        .expect("every run of SSH to it is kept");
    assert!(
        every.lines().all(|run| run.contains(&file)),
        "and every run of SSH to it so far was held: {every}"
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
    keys(home, "empty", "");
    keys(home, "remarks", "# no key yet\n\n");
    keys(home, "shared", A_KEY);
    fs::set_permissions(at("shared"), fs::Permissions::from_mode(0o664))
        .expect("its group may write it");
    fs::create_dir(at("folder")).expect("a folder");
    let dials = ["--ssh", "mycelium@192.0.2.7"];
    let to = |file: &str| format!("tern=mycelium@192.0.2.7={file}");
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
    let elsewhere = "tern=mycelium@192.0.2.9=/keys/known";
    let twice = [
        "--ssh-keeps-copies",
        "tern=mycelium@192.0.2.7=/keys/known",
        "--ssh-keeps-copies",
        "tern=mycelium@192.0.2.7=/keys/known",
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
        ("mycelium@192.0.2.7=/keys/known", "it says one `=`"),
        (
            "tern=mycelium@192.0.2.7=known",
            "is not whole from the root",
        ),
        ("tern==/keys/known", "names no destination, or no file"),
        (
            "tern=mycelium@192.0.2.7=",
            "names no destination, or no file",
        ),
        (
            "tern=mycelium@192.0.2.7=/keys/kn own",
            "more than a file's name",
        ),
        (
            "tern=mycelium@192.0.2.7=/keys/kn\town",
            "more than a file's name",
        ),
        (
            "tern=mycelium@192.0.2.7=/keys/%h",
            "more than a file's name",
        ),
        (
            "tern=mycelium@192.0.2.7=/keys/${HOME}",
            "more than a file's name",
        ),
        (
            "tern=mycelium@192.0.2.7=/keys/a=b",
            "more than a file's name",
        ),
        (
            "tern=mycelium@192.0.2.7=/keys/\"known\"",
            "more than a file's name",
        ),
        (
            "tern=mycelium@192.0.2.7=/keys/kn'own",
            "more than a file's name",
        ),
        (
            "tern=mycelium@192.0.2.7=/keys/kn\\own",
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

// The security seat's ruling of 9 December 2026: the dial of the
// machine that keeps copies reads no configuration file, the
// account's or the system's, since a file can say what an SSH knows
// and the node never heard of; the empty file stands in for both,
// said first of all. Round council-20261209T010421702-000035 (F3,
// F6, F18, F19, F30): what holds the dial is then the whole of what
// applies to it, and the far end's address is written into no file.
#[test]
fn the_dial_of_the_machine_that_keeps_copies_reads_no_configuration_file() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let known = keys(home, "known", A_KEY);
    let word = format!("tern=mycelium@192.0.2.7={}", known.display());

    let (_node, bin) = dialling(
        home,
        &[
            "--ssh",
            "mycelium@192.0.2.7",
            "--ssh-option",
            "CheckHostIP=yes",
            "--ssh-keeps-copies",
            &word,
        ],
    );

    let said = asked(home, &bin, "mycelium@192.0.2.7");
    assert_eq!(
        said.get(..2),
        Some(["-F", "/dev/null"].map(str::to_owned).as_slice()),
        "it says first of all that it reads no configuration file: {said:?}"
    );
    assert_eq!(
        said.iter().filter(|word| *word == "-F").count(),
        1,
        "and names no other after it, which SSH would read instead: {said:?}"
    );
    let at = |word: &str| said.iter().position(|one| one == word);
    assert!(
        matches!(
            (at("CheckHostIP=no"), at("CheckHostIP=yes")),
            (Some(held), Some(given)) if held < given
        ),
        "and that the far end's address is kept in no file, before the node's own \
         option could say otherwise: {said:?}"
    );
}

// Round council-20261209T010421702-000035 (F11, F29): what the words
// come to is asked of a real SSH, not read off a stand-in, with an
// option of the node's own saying the opposite of each. Round
// council-20261209T052250294-000040 (F3, F9, F18): that proves SSH
// takes the first it is told of each of the ten; it can't prove that
// no file is read, since SSH finds the account's file by the
// account's record and not by anything a test may set, so the empty
// file's place in the line is held by the words alone.
#[test]
fn a_real_ssh_reads_the_held_dial_as_held_whatever_the_node_was_given() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let known = keys(home, "known", A_KEY);
    let word = format!("tern=mycelium@192.0.2.7={}", known.display());
    let against = [
        "StrictHostKeyChecking=no",
        "VerifyHostKeyDNS=yes",
        "KnownHostsCommand=/bin/true",
        "UserKnownHostsFile=/dev/null",
        "GlobalKnownHostsFile=/etc/ssh/ssh_known_hosts",
        "UpdateHostKeys=yes",
        "CheckHostIP=yes",
        "NoHostAuthenticationForLocalhost=yes",
        "ControlPath=/run/master",
        "ControlMaster=auto",
    ];
    let mut words = vec![
        "--ssh",
        "mycelium@192.0.2.7",
        "--ssh-keeps-copies",
        word.as_str(),
    ];
    for option in against {
        words.extend(["--ssh-option", option]);
    }

    let (_node, bin) = dialling(home, &words);

    let said = asked(home, &bin, "mycelium@192.0.2.7");
    let read = read_by_ssh(&said, "mycelium@192.0.2.7");
    let known = known.display().to_string();
    let held: [(&str, &[&str]); 8] = [
        ("stricthostkeychecking", &["true", "yes"]),
        ("verifyhostkeydns", &["false", "no"]),
        ("userknownhostsfile", &[known.as_str()]),
        ("globalknownhostsfile", &["/dev/null"]),
        ("updatehostkeys", &["false", "no"]),
        ("checkhostip", &["false", "no"]),
        ("nohostauthenticationforlocalhost", &["false", "no"]),
        ("controlmaster", &["false", "no"]),
    ];
    for (name, so) in held {
        let reads = read.get(name).map(String::as_str);
        assert!(
            reads.is_some_and(|reads| so.contains(&reads)),
            "SSH reads {name} as {reads:?}, where the held dial says {so:?}: {said:?}"
        );
    }
    for name in ["controlpath", "knownhostscommand"] {
        let reads = read.get(name).map(String::as_str);
        assert!(
            reads.is_none_or(|reads| reads == "none"),
            "SSH reads {name} as {reads:?}, where the held dial says none: {said:?}"
        );
    }
}

/// A quest kestrel shares, one it shares after, and one tern began.
const QUEST: &str = "QEST-20261115-HARBOR";
const LATER: &str = "QEST-20261116-HARBOR";
const THEIRS: &str = "QEST-20261117-HARBOR";
const KEPT: &str = "QEST-20261118-HARBOR";

/// A line of a file of keys whose key reads whole, and that key's
/// fingerprint as `ssh-keygen -l` prints it.
const A_WHOLE_KEY: &str =
    "192.0.2.7 ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIAABAgMEBQYHCAkKCwwNDg8QERITFBUWFxgZGhscHR4f\n";
const ITS_PRINT: &str = "ssh-ed25519 SHA256:ZkAslGjFiUHdGf/WUL8rQvkib4PTvQatUV0OUQSncCA";

/// Where a node in `home` keeps the record of `quest`.
fn record(home: &Path, quest: &str) -> PathBuf {
    home.join("d/pi/agentic-harness.pi/quest-workflow/quests")
        .join(quest)
}

/// Where a node in `home` keeps the scratch of `quest`.
fn scratch(home: &Path, quest: &str) -> PathBuf {
    home.join("k/pi/agentic-harness.pi/quest-workspace")
        .join(quest)
}

/// Writes `said` as the file `name` of a folder, made where it isn't.
fn written(folder: &Path, name: &str, said: &str) {
    let file = folder.join(name);
    fs::create_dir_all(file.parent().expect("a file lies in a folder")).expect("its folder");
    fs::write(file, said).expect("the file is written");
}

/// kestrel's node in `home`, dialling the machine at 192.0.2.7 over
/// SSH, and tern's node in `far`, which is that machine: the stand-in
/// for SSH on kestrel's search path leaves the words it is given
/// unread and runs tern's own end of a link, under tern's folders, so
/// the two nodes link as over a real SSH. Where `keeps` gives a file
/// of keys its lines, kestrel is told that machine keeps copies, held
/// to that file; it is told of none where it gives nothing.
fn kestrel_beside_tern(home: &Path, far: &Path, keeps: Option<&str>) -> (Running, Running) {
    let (bin, path) = folders(home);
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(far.join("r"))
        .expect("tern's runtime folder is made");
    let at = |name: &str| far.join(name).display().to_string();
    let says = format!(
        "#!/bin/sh\n\
         export HOME='{home}' XDG_RUNTIME_DIR='{r}' XDG_CONFIG_HOME='{c}' \
         XDG_STATE_HOME='{s}' XDG_DATA_HOME='{d}' XDG_CACHE_HOME='{k}'\n\
         exec '{mycelium}' --realm work link --machine tern\n",
        home = far.display(),
        r = at("r"),
        c = at("c"),
        s = at("s"),
        d = at("d"),
        k = at("k"),
        mycelium = env!("CARGO_BIN_EXE_mycelium"),
    );
    fs::write(bin.join("ssh"), says).expect("the stand-in is written");
    let tern = mycelium(far, &["node", "--machine", "tern"])
        .stderr(fs::File::create(far.join("log")).expect("tern's log is kept"))
        .spawn()
        .expect("tern's node starts");
    let tern = Running(tern);
    let socket = |home: &Path| home.join("r").join("mycelium").join("work.sock");
    made(&far.join("r"), &socket(far), PATIENCE);
    let word = keeps.map(|said| {
        let known = keys(home, "known", said);
        format!("tern=mycelium@192.0.2.7={}", known.display())
    });
    let mut kestrel = mycelium(home, &["node"]);
    kestrel.args(["--machine", "kestrel", "--ssh", "mycelium@192.0.2.7"]);
    if let Some(word) = &word {
        kestrel.args(["--ssh-keeps-copies", word.as_str()]);
    }
    let kestrel = kestrel
        .env("PATH", path)
        .current_dir(home)
        .stderr(fs::File::create(home.join("log")).expect("its log is kept"))
        .spawn()
        .expect("the node starts");
    let kestrel = Running(kestrel);
    made(&home.join("r"), &socket(home), PATIENCE);
    (kestrel, tern)
}

/// Has the node in `home` share `quest` with every machine it links,
/// the folder `notes` of its scratch with it where `notes` says so.
fn shares(home: &Path, quest: &str, notes: bool) {
    let mut words = vec!["share", quest];
    if notes {
        words.extend(["--scratch", "notes"]);
    }
    let shared = mycelium(home, &words).output().expect("mycelium runs");
    assert!(
        shared.status.success(),
        "{quest} wasn't shared: {}",
        String::from_utf8_lossy(&shared.stderr)
    );
}

/// A quest's record in `home` with one of each kind of file a quest
/// holds, and a folder of its scratch.
fn a_quest_of_every_kind(home: &Path) {
    let ours = record(home, QUEST);
    written(&ours, "README.md", "# Harbour\n");
    written(&ours, "JOURNEY.md", "# Journey\n");
    written(&ours, "plans/PLAN-20261115-HARBOR.md", "# A plan\n");
    written(&ours, "harness.log", "a line of the harness\n");
    written(&ours, "attachments/chart.md", "a chart\n");
    written(&ours, "attachments/journey/2026-11-15.md", "a day\n");
    written(&scratch(home, QUEST), "notes/tide.md", "low at six\n");
    written(&record(home, LATER), "README.md", "# Later\n");
}

/// What an open view of a quest reads of the record
/// [`a_quest_of_every_kind`] writes, and what it doesn't.
const READ: [&str; 3] = ["README.md", "JOURNEY.md", "plans/PLAN-20261115-HARBOR.md"];
const UNREAD: [&str; 3] = [
    "harness.log",
    "attachments/chart.md",
    "attachments/journey/2026-11-15.md",
];

/// Every folder under `root` named `name`, however deep.
fn folders_named(root: &Path, name: &str) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut left = vec![root.to_owned()];
    while let Some(folder) = left.pop() {
        for entry in fs::read_dir(&folder).into_iter().flatten().flatten() {
            let path = entry.path();
            if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                if entry.file_name() == name {
                    found.push(path.clone());
                }
                left.push(path);
            }
        }
    }
    found
}

// The second commit of home's half: over the link the held dial made,
// the far end is sent what an open view of a quest reads and nothing
// else of it, with no mark of a gift written for it.
#[test]
fn the_machine_that_keeps_copies_is_sent_what_a_view_reads_and_no_more() {
    let home = tempfile::tempdir().expect("a home");
    let far = tempfile::tempdir().expect("tern's home");
    let (home, far) = (home.path(), far.path());
    a_quest_of_every_kind(home);
    let (_kestrel, _tern) = kestrel_beside_tern(home, far, Some(A_KEY));
    shares(home, QUEST, true);
    let theirs = record(far, QUEST);
    for read in READ {
        made(far, &theirs.join(read), PATIENCE);
    }
    // A quest shared after, and held there, is past the looks that
    // would have sent the rest of the first.
    shares(home, LATER, false);
    made(far, &record(far, LATER).join("README.md"), PATIENCE);
    for unread in UNREAD {
        assert!(
            !theirs.join(unread).exists(),
            "{unread} is none of what an open view reads, so it stays home"
        );
    }
    assert!(
        !scratch(far, QUEST).join("notes").exists(),
        "nothing of the quest's scratch is sent, nor is its folder named"
    );
    let ledger = far.join("s/mycelium/shared").join(format!("{QUEST}.json"));
    let ledger = fs::read_to_string(ledger).expect("tern's ledger of the quest");
    assert!(
        !ledger.contains("notes"),
        "no folder of its scratch is named in the ledger tern keeps of it: {ledger}"
    );
    assert_eq!(
        folders_named(home, "given"),
        Vec::<PathBuf>::new(),
        "and it is served by its link alone, no mark of a gift written"
    );
}

// Nothing that machine says of a quest is taken: not a quest it
// began, not what it wrote over its copy, not a document of its own;
// and the log says so once a link, however many quests it speaks of.
#[test]
fn nothing_the_machine_that_keeps_copies_says_of_a_quest_is_taken() {
    let home = tempfile::tempdir().expect("a home");
    let far = tempfile::tempdir().expect("tern's home");
    let (home, far) = (home.path(), far.path());
    written(&record(home, QUEST), "README.md", "# Harbour\n");
    written(&record(home, LATER), "README.md", "# Later\n");
    written(&record(far, THEIRS), "README.md", "# Tern's own\n");
    let (_kestrel, _tern) = kestrel_beside_tern(home, far, Some(A_KEY));
    // The first quest tern speaks of on the link is one it began.
    shares(far, THEIRS, false);
    says(
        home,
        "spoke of QEST-20261117-HARBOR, and nothing it says of a quest is taken",
    );
    shares(home, QUEST, false);
    let theirs = record(far, QUEST);
    made(far, &theirs.join("README.md"), PATIENCE);
    written(&theirs, "README.md", "# Harbour, as tern would have it\n");
    written(&theirs, "plans/PLAN-20261117-TERNS.md", "# Tern's plan\n");
    // A quest shared after, and held there, is past the looks that
    // would have taken what tern wrote.
    shares(home, LATER, false);
    made(far, &record(far, LATER).join("README.md"), PATIENCE);
    let ours = record(home, QUEST);
    assert_eq!(
        fs::read_to_string(ours.join("README.md")).expect("its README"),
        "# Harbour\n",
        "what tern wrote over its copy is not taken"
    );
    assert!(
        !ours.join("plans/PLAN-20261117-TERNS.md").exists(),
        "nor is a document tern wrote beside it"
    );
    assert!(
        !record(home, THEIRS).exists(),
        "nor is a quest tern began taken up"
    );
    let said = fs::read_to_string(home.join("log")).expect("the log");
    assert_eq!(
        said.matches(", spoke of ").count(),
        said.matches(" is linked as the machine that keeps copies")
            .count(),
        "the log says so once a link, of the first quest alone: {said}"
    );
}

// The log says once, as the link is taken, which machine is sent the
// copies, by which dial, and what the file of keys holds by
// fingerprint, so none of it is worked out from a start line.
#[test]
fn a_link_to_the_machine_that_keeps_copies_says_its_dial_and_its_keys() {
    let home = tempfile::tempdir().expect("a home");
    let far = tempfile::tempdir().expect("tern's home");
    let (home, far) = (home.path(), far.path());
    let (_kestrel, _tern) = kestrel_beside_tern(home, far, Some(A_WHOLE_KEY));
    let said = says(
        home,
        "tern is linked as the machine that keeps copies of the quests this machine shares",
    );
    let known = home.join("known");
    let wanted = format!(
        "reached at 192.0.2.7 by a dial that reads no SSH configuration file and \
         takes no key but one named in {}, which holds 1 line that could name a key \
         ({ITS_PRINT}) and which this node's account can write: it is sent what an open view \
         of each quest reads and no more, nothing it says of a quest is taken, and it is \
         refused all a worker is",
        known.display()
    );
    assert!(said.contains(&wanted), "{wanted:?} is said: {said}");
}

// A link over SSH the node was told nothing of shares a quest whole,
// as it always did: what the machine that keeps copies is left out of
// is left out by its word alone.
#[test]
fn a_machine_dialled_with_no_word_of_copies_is_shared_a_quest_whole() {
    let home = tempfile::tempdir().expect("a home");
    let far = tempfile::tempdir().expect("tern's home");
    let (home, far) = (home.path(), far.path());
    a_quest_of_every_kind(home);
    let (_kestrel, _tern) = kestrel_beside_tern(home, far, None);
    shares(home, QUEST, true);
    let theirs = record(far, QUEST);
    for sent in READ.into_iter().chain(UNREAD) {
        made(far, &theirs.join(sent), PATIENCE);
    }
    made(far, &scratch(far, QUEST).join("notes/tide.md"), PATIENCE);
    let said = fs::read_to_string(home.join("log")).expect("the log");
    assert!(
        !said.contains("keeps copies"),
        "and the log says of no machine that it keeps copies: {said}"
    );
}

// Our council on #1982 (000042, F2): an open view keeps more than a
// file's place tells. A quest whose README keeps its documents home
// is said by its id and no more, and a document holding something
// shaped like a token is kept; that machine was sent both whole.
#[test]
fn the_machine_that_keeps_copies_is_sent_nothing_an_open_view_would_keep() {
    let home = tempfile::tempdir().expect("a home");
    let far = tempfile::tempdir().expect("tern's home");
    let (home, far) = (home.path(), far.path());
    let ours = record(home, QUEST);
    written(&ours, "README.md", "# Harbour\n");
    written(&ours, "plans/PLAN-20261115-HARBOR.md", "# A plan\n");
    written(
        &ours,
        "plans/PLAN-20261116-PASSED.md",
        "clone https://kestrel:hunter2@forge.example/nest\n",
    );
    let kept = record(home, KEPT);
    written(
        &kept,
        "README.md",
        "---\ndocuments: home\n---\n# The matter itself\n",
    );
    written(&kept, "plans/PLAN-20261118-HARBOR.md", "# Its plan\n");
    written(&record(home, LATER), "README.md", "# Later\n");
    let (_kestrel, _tern) = kestrel_beside_tern(home, far, Some(A_KEY));
    shares(home, KEPT, false);
    shares(home, QUEST, false);
    let theirs = record(far, QUEST);
    made(far, &theirs.join("README.md"), PATIENCE);
    made(far, &theirs.join("plans/PLAN-20261115-HARBOR.md"), PATIENCE);
    // A quest shared after, and held there, is past the looks that
    // would have sent the rest of the first two.
    shares(home, LATER, false);
    made(far, &record(far, LATER).join("README.md"), PATIENCE);
    assert!(
        !theirs.join("plans/PLAN-20261116-PASSED.md").exists(),
        "a document holding a password stays home, as a view keeps it"
    );
    for unsent in ["README.md", "plans/PLAN-20261118-HARBOR.md"] {
        assert!(
            !record(far, KEPT).join(unsent).exists(),
            "{unsent} of a quest that keeps its documents home stays home"
        );
    }
}

// The name is what a link by another way is refused by, held to
// what a machine's record is kept under: a far end could say no
// other, so one that isn't is a wrong start line.
#[test]
fn a_word_of_copies_whose_name_no_record_is_kept_under_is_a_wrong_start_line() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let known = keys(home, "known", A_KEY);
    let long = "n".repeat(201);
    for name in ["tern.local", long.as_str()] {
        let word = format!("{name}=mycelium@192.0.2.7={}", known.display());
        let words = ["--ssh", "mycelium@192.0.2.7", "--ssh-keeps-copies", &word];
        let (ended, dialled) = ends(home, &words);
        let said = String::from_utf8_lossy(&ended.stderr);
        assert_eq!(
            (ended.status.code(), dialled),
            (Some(64), false),
            "it ends as a wrong ask, having dialled nothing: {said}"
        );
        assert!(
            said.contains("is no name a machine's record is kept under"),
            "saying what is wrong with the name: {said}"
        );
    }
}

// The name a node is told the machine that keeps copies says is
// held by the node and told to each link that comes in, which asks
// its node where it keeps its folders before it says hello, so
// nothing of the name lies on disk to be spoiled, swapped or taken
// away (the design row of 9 December 2026, second version).

/// A link that comes in beside `home`'s node, started by `words` as
/// SSH starts one for a far end that asked for a link, once its far
/// end has said hello as `far` in a hello otherwise the link's own.
/// Given back with each line it says after its own hello, and with
/// what its far end says to it, which goes as that is dropped.
fn greeted(
    home: &Path,
    words: &[&str],
    far: &str,
) -> (Running, mpsc::Receiver<String>, ChildStdin) {
    let mut end = Running(
        mycelium(home, words)
            .env("SSH_ORIGINAL_COMMAND", "mycelium link --realm work")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("the link starts"),
    );
    let says = end.0.stdout.take().expect("what it says is kept");
    let (telling, told) = mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(says).lines().map_while(Result::ok) {
            if telling.send(line).is_err() {
                return;
            }
        }
    });
    let Ok(hello) = told.recv_timeout(PATIENCE) else {
        panic!("the link said no hello: {}", ended(&mut end));
    };
    let mut ours: Value = serde_json::from_str(&hello)
        .unwrap_or_else(|error| panic!("no JSON line ({error}): {hello}"));
    ours["Hello"]["machine"] = json!(far);
    let mut hears = end.0.stdin.take().expect("what it hears is kept");
    writeln!(hears, "{ours}").expect("the far end says hello");
    (end, told, hears)
}

/// What a link said in error as it ended. One that still runs has
/// said nothing in time: it is stopped, so its words end.
fn ended(end: &mut Running) -> String {
    let _ = end.0.kill();
    let mut why = String::new();
    let mut errors = end.0.stderr.take().expect("why it ended is kept");
    errors.read_to_string(&mut why).expect("why it ended");
    why
}

/// How a link that comes in beside `home`'s node, started by
/// `words`, fares where its far end says hello as `far` and then
/// goes. It is let in where it says more after its own hello. Else
/// it is refused, and what it said as it ended is given.
fn came_by(home: &Path, words: &[&str], far: &str) -> Result<(), String> {
    let (mut end, told, hears) = greeted(home, words, far);
    // The far end says no more and goes: a link that let it in says
    // its machine all the same, and one that refused its hello ends
    // only once its far end has gone.
    drop(hears);
    match told.recv_timeout(PATIENCE) {
        Ok(_) => Ok(()),
        Err(_) => Err(ended(&mut end)),
    }
}

/// How a link that comes in by no key fares ([`came_by`]).
fn came_in(home: &Path, far: &str) -> Result<(), String> {
    came_by(home, &["link"], far)
}

/// The refusals `home`'s machine keeps, a line each, once it keeps
/// `most` of them or [`PATIENCE`] has run out, hearing each change
/// in its folder.
fn refusals(home: &Path, most: usize) -> Vec<Value> {
    let state = home.join("s").join("mycelium");
    let (telling, told) = mpsc::channel();
    let mut watcher = notify::recommended_watcher(telling).expect("a watcher");
    watcher
        .watch(&state, RecursiveMode::NonRecursive)
        .expect("the folder is watched");
    let deadline = Instant::now() + PATIENCE;
    loop {
        let kept = fs::read_to_string(state.join("refused-keys.jsonl")).unwrap_or_default();
        // A line still being written ends in no new line yet.
        let lines: Vec<Value> = (kept.split_inclusive('\n'))
            .filter(|line| line.ends_with('\n'))
            .map(|line| serde_json::from_str(line).expect("a JSON line"))
            .collect();
        let left = deadline.saturating_duration_since(Instant::now());
        if lines.len() >= most || left.is_zero() {
            return lines;
        }
        // A watch that fails or times out has the file read again.
        let _ = told.recv_timeout(left);
    }
}

/// What `home`'s node answers a link that asks where it keeps its
/// folders.
fn keeps(home: &Path) -> Value {
    let socket = home.join("r").join("mycelium").join("work.sock");
    let mut asking = UnixStream::connect(socket).expect("the node is reached");
    asking
        .set_read_timeout(Some(PATIENCE))
        .expect("its answer is waited for");
    asking
        .write_all(b"{\"Keeps\":{}}\n")
        .expect("the node is asked");
    let mut line = String::new();
    BufReader::new(asking)
        .read_line(&mut line)
        .expect("the node answers");
    let said: Value = serde_json::from_str(&line)
        .unwrap_or_else(|error| panic!("no JSON line ({error}): {line}"));
    said["Ok"]["Keeps"].clone()
}

/// A node serving in `home` as kestrel that has dialled, told tern
/// keeps copies where `told`, with the stand-in for SSH's folder.
fn kestrel_dialling(home: &Path, told: bool) -> (Running, PathBuf) {
    let known = keys(home, "known", A_KEY);
    let word = format!("tern=mycelium@192.0.2.7={}", known.display());
    let mut words = vec!["--ssh", "mycelium@192.0.2.7"];
    if told {
        words.extend(["--ssh-keeps-copies", word.as_str()]);
    }
    let (node, bin) = dialling(home, &words);
    let _ = asked(home, &bin, "mycelium@192.0.2.7");
    (node, bin)
}

#[test]
fn a_link_that_comes_in_is_told_the_name_for_copies_by_its_node_and_none_is_kept_on_disk() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let (_node, _) = kestrel_dialling(home, true);
    let kept = (home.join("s").join("mycelium").join("claims")).join(".copies-named");
    assert!(
        !kept.exists(),
        "nothing of the name is kept beside the claims"
    );
    for said in ["tern", "TERN"] {
        let why = came_in(home, said).expect_err("a far end that says the name the node is told");
        assert!(
            why.contains("is the machine that keeps copies"),
            "{said} is refused in words that say why: {why}"
        );
    }
    came_in(home, "osprey").unwrap_or_else(|why| panic!("another name was refused: {why}"));
}

// What a build from before this left beside the claims is read by
// nothing: the node is the one that says the name.
#[test]
fn a_link_that_comes_in_beside_a_node_told_no_name_for_copies_reads_none_from_disk() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let (_node, _) = kestrel_dialling(home, false);
    let kept = (home.join("s").join("mycelium").join("claims")).join(".copies-named");
    fs::write(&kept, "\"tern\"").expect("what an earlier build left there");
    came_in(home, "tern")
        .unwrap_or_else(|why| panic!("tern was refused by what lay on disk: {why}"));
}

#[test]
fn a_node_says_the_name_it_is_told_for_copies_with_its_folders() {
    let told = tempfile::tempdir().expect("a node's home");
    let (_node, _) = kestrel_dialling(told.path(), true);
    assert_eq!(
        keeps(told.path())["copies"],
        json!("tern"),
        "a node told the name says it to a link that asks where it keeps its folders"
    );
    let untold = tempfile::tempdir().expect("another node's home");
    let (_node, _) = kestrel_dialling(untold.path(), false);
    assert_eq!(
        keeps(untold.path())["copies"],
        Value::Null,
        "and one told no name says none"
    );
}

// A link that comes in says why it ends to the far end alone, so a
// refusal of the name left no trace on the machine that refused it
// (our council on the change that kept the name, 000061).
#[test]
fn a_link_refused_the_name_for_copies_is_kept_among_its_machines_refusals() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let (_node, _) = kestrel_dialling(home, true);
    let why = came_in(home, "tern").expect_err("a far end that says the name the node is told");
    let lines = refusals(home, 1);
    let [line] = &lines[..] else {
        panic!("one refusal is kept, of one link refused: {lines:?}; it said {why}");
    };
    assert_eq!(
        (&line["said"], &line["from"]),
        (&json!("tern"), &Value::Null),
        "with the name the far end said, and no key's machine where no key let it in: {line}"
    );
    assert!(
        (line["why"].as_str()).is_some_and(|why| why.contains("is the machine that keeps copies")),
        "with why it was refused: {line}"
    );
}

// Our council on the change that kept the line (000063): it was
// kept only as the link's process ended, which waits on its far
// end, so a far end that said the name and held on left no line
// for as long as it did, and none at all where the link was
// stopped meanwhile.
#[test]
fn a_far_end_that_says_the_name_for_copies_and_holds_on_is_kept_as_it_is_refused() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let (_node, _) = kestrel_dialling(home, true);
    let (_link, _says, _holds_on) = greeted(home, &["link"], "tern");
    let lines = refusals(home, 1);
    let [line] = &lines[..] else {
        panic!("one refusal is kept while the far end holds on: {lines:?}");
    };
    assert_eq!(line["said"], "tern", "with the name it said: {line}");
}

// The same council: the line named the name the far end said and
// not the machine whose key let the link in, so it named the one
// made out to be there and never the one that came.
#[test]
fn a_far_end_refused_the_name_for_copies_by_a_key_is_kept_under_the_keys_machine() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let (_node, _) = kestrel_dialling(home, true);
    let why = came_by(home, &["ssh", "--from", "osprey"], "tern")
        .expect_err("a far end that says the name the node is told");
    let lines = refusals(home, 1);
    let [line] = &lines[..] else {
        panic!("one refusal is kept, of one link refused: {lines:?}; it said {why}");
    };
    assert_eq!(
        (&line["from"], &line["said"], &line["asked"]),
        (&json!("osprey"), &json!("tern"), &Value::Null),
        "the machine its key proved, the name it said, and nothing asked: {line}"
    );
}

// Our council (000064): the line named the machine a key's line
// names and not how that line came by the name, though a line
// written from a way passed on is another machine's word for it.
#[test]
fn a_far_end_refused_the_name_for_copies_by_a_key_is_kept_with_how_the_key_was_pinned() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let (_node, _) = kestrel_dialling(home, true);
    came_by(home, &["ssh", "--from", "osprey"], "tern")
        .expect_err("a far end that says the name the node is told");
    came_in(home, "tern").expect_err("a far end that says the name the node is told");
    let lines = refusals(home, 2);
    let pinned: Vec<_> = lines.iter().map(|line| &line["pinned"]).collect();
    assert_eq!(
        pinned,
        [&json!("hand"), &Value::Null],
        "a key a hand pinned says so, and a link by no key says none: {lines:?}"
    );
}

// A far end refused the name dials again each minute, and a line a
// dial would grow the file of refusals without bound (the lead's
// row on the change that kept the line, 9 December 2026).
#[test]
fn a_far_end_refused_the_name_for_copies_again_is_kept_one_line_an_hour() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let (_node, _) = kestrel_dialling(home, true);
    let kept_in = home.join("s").join("mycelium").join("refused-keys.jsonl");
    let long_ago = json!({
        "at": "2026-01-01T00:00:00Z",
        "from": null,
        "asked": null,
        "said": "tern",
        "why": "said long ago",
    });
    // And what a key of that name asked and was refused just now,
    // which is no refusal of the name.
    let a_keys = json!({
        "at": jiff::Timestamp::now().to_string(),
        "from": "tern",
        "asked": "mycelium --realm work node",
        "why": "a key's ask",
    });
    fs::write(&kept_in, format!("{long_ago}\n{a_keys}\n")).expect("refusals kept before");
    for said in ["tern", "TERN", "tern"] {
        came_in(home, said).expect_err("a far end that says the name the node is told");
    }
    let by_none = fs::read_to_string(&kept_in).unwrap_or_default();
    assert_eq!(
        by_none.lines().count(),
        3,
        "the two kept before, and one for the three refused within the hour: {by_none}"
    );
    // Another machine's key that says the name is another that came.
    for _ in 0..2 {
        came_by(home, &["ssh", "--from", "osprey"], "tern")
            .expect_err("a far end that says the name the node is told");
    }
    let by_a_key = fs::read_to_string(&kept_in).unwrap_or_default();
    assert_eq!(
        by_a_key.lines().count(),
        4,
        "and one more for the two by osprey's key: {by_a_key}"
    );
}

// The security seat's row on a room (10 December 2026): the machine
// that keeps copies dials a room, let in by a line of the room's
// file of keys, and the room kept what it said of its machine as a
// machine ready for work. A node told that machine's name keeps no
// record of it, lets the name in by such a line alone, and goes by
// its own start line and the key's line both.

/// A node serving in `home` as kestrel, started with `words`, once
/// it answers on its socket.
fn kestrel_serving(home: &Path, words: &[&str]) -> Running {
    let (node, _) = dialling(home, words);
    let socket = home.join("r").join("mycelium").join("work.sock");
    made(home, &socket, PATIENCE);
    // A socket an earlier node left there answers nothing.
    let asked = Instant::now();
    while UnixStream::connect(&socket).is_err() {
        assert!(asked.elapsed() < PATIENCE, "the node never served");
        std::thread::yield_now();
    }
    node
}

/// How `home`'s node says `machine` stands, if it lists it.
fn stands(home: &Path, machine: &str) -> Option<String> {
    let said = mycelium(home, &["machines", "-o", "json"])
        .output()
        .expect("the word runs");
    let said = String::from_utf8_lossy(&said.stdout);
    let answer: Value = serde_json::from_str(said.lines().next().unwrap_or_default())
        .unwrap_or_else(|error| panic!("no JSON line ({error}): {said}"));
    let machines = answer["Ok"]["Machines"].as_array()?;
    let listed = machines.iter().find(|listed| listed["name"] == machine)?;
    listed["state"].as_str().map(str::to_owned)
}

/// A link that comes in beside `home`'s node by `words`, whose far
/// end said hello as `far` and then what the link said of its own
/// machine, under `far`'s name. It stands until what its far end
/// says to it is dropped.
fn linked_as(
    home: &Path,
    words: &[&str],
    far: &str,
) -> (Running, mpsc::Receiver<String>, ChildStdin) {
    let (mut end, told, mut hears) = greeted(home, words, far);
    loop {
        let Ok(line) = told.recv_timeout(PATIENCE) else {
            panic!("the link said no machine: {}", ended(&mut end));
        };
        let Ok(mut said) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        if said["Machine"].is_object() {
            said["Machine"]["name"] = json!(far);
            writeln!(hears, "{said}").expect("the far end says its machine");
            return (end, told, hears);
        }
    }
}

/// A link as [`linked_as`] makes one, whose far end then went, once
/// the link has ended.
fn linked_and_left(home: &Path, words: &[&str], far: &str) {
    let (mut end, told, hears) = linked_as(home, words, far);
    drop(hears);
    loop {
        match told.recv_timeout(PATIENCE) {
            Ok(_) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
            Err(mpsc::RecvTimeoutError::Timeout) => panic!("the link never ended"),
        }
    }
    let _ = end.0.wait();
}

#[test]
fn a_node_told_the_machine_that_keeps_copies_dials_it_keeps_no_record_of_it() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let _node = kestrel_serving(home, &["--copies-link-in", "tern"]);
    assert_eq!(
        keeps(home)["copies_in"],
        json!("tern"),
        "the node says the name to a link that asks where it keeps its folders"
    );
    // Seen to keep a machine that links: the same over a key's line
    // that says no such word, for another name.
    linked_and_left(home, &["ssh", "--from", "osprey"], "osprey");
    assert_eq!(
        stands(home, "osprey").as_deref(),
        Some("unreachable"),
        "a machine that linked and left is kept, out of reach"
    );
    linked_and_left(home, &["ssh", "--from", "tern", "--keeps-copies"], "tern");
    assert_eq!(
        stands(home, "tern"),
        None,
        "no record is kept of the machine the node is told keeps copies"
    );
}

#[test]
fn a_node_told_the_machine_that_keeps_copies_dials_it_lets_the_name_in_by_its_keys_word_alone() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let _node = kestrel_serving(home, &["--copies-link-in", "tern"]);
    let ways: [(&[&str], &str, &str); 4] = [
        (&["link"], "tern", "let in by such a key alone"),
        (
            &["ssh", "--from", "tern"],
            "tern",
            "let in by such a key alone",
        ),
        (
            &["ssh", "--from", "TERN", "--keeps-copies"],
            "TERN",
            "letter for letter",
        ),
        (
            &["ssh", "--from", "osprey", "--keeps-copies"],
            "osprey",
            "letter for letter",
        ),
    ];
    for (words, far, why) in ways {
        let said = came_by(home, words, far).expect_err("a far end no such line let in");
        assert!(
            said.contains(why) && said.contains("this node is told"),
            "{words:?} as {far} is refused in words that say why: {said}"
        );
    }
    let kept = refusals(home, ways.len());
    let said: Vec<&Value> = kept.iter().map(|line| &line["said"]).collect();
    assert_eq!(
        said,
        ["tern", "tern", "TERN", "osprey"],
        "each refusal is kept, a line a name and a key: {kept:?}"
    );
    came_by(home, &["ssh", "--from", "tern", "--keeps-copies"], "tern")
        .unwrap_or_else(|why| panic!("the name was refused by its own key's line: {why}"));
    came_by(home, &["ssh", "--from", "osprey"], "osprey")
        .unwrap_or_else(|why| panic!("another name was refused by its key: {why}"));
}

// The line kept of a far end refused the name is read by whoever
// opens the file, and that far end chose every letter of the name
// it gave. What refuses it says the name with its controls escaped;
// the line kept held it as given, so a reader that printed `said`
// printed what the far end chose (the security desk's row on the
// pins of the name's refusal, 10 December 2026).
#[test]
fn a_name_refused_by_the_key_for_copies_is_kept_with_its_controls_escaped() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let _node = kestrel_serving(home, &["--copies-link-in", "tern"]);
    let words = ["ssh", "--from", "osprey", "--keeps-copies"];
    let why = came_by(home, &words, "os\u{1b}[2Jprey").expect_err("a far end no such line let in");
    assert!(
        why.contains("os\\u{1b}[2Jprey said hello") && why.contains("letter for letter"),
        "it is refused in words that say the name with its control escaped: {why}"
    );
    let kept = refusals(home, 1);
    assert_eq!(
        kept.first().map(|line| &line["said"]),
        Some(&json!("os\\u{1b}[2Jprey")),
        "the line kept says the name as what refused it did: {kept:?}"
    );
}

// The owner's row of 10 December 2026 on the change that keeps every
// word of a refusal escaped: that the line kept of a name refused
// holds why escaped was the word of the one who wrote it alone,
// since what keeps the line writes why as it is handed. And our
// council's rows on the case above (000093): it said a name with
// one control, once. Here a name that turns the way the line reads
// is refused, then another, then the first again; what each link
// said as it ended is held to hold the escaped name, the why of
// each line kept to open with it, and neither to the other.
#[test]
fn each_word_kept_of_a_name_refused_twice_is_escaped_and_kept_once() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let _node = kestrel_serving(home, &["--copies-link-in", "tern"]);
    let words = ["ssh", "--from", "osprey", "--keeps-copies"];
    let fars = [
        ("os\u{202e}prey", "os\\u{202e}prey said hello"),
        ("os\u{1b}prey", "os\\u{1b}prey said hello"),
        ("os\u{202e}prey", "os\\u{202e}prey said hello"),
    ];
    for (far, opens) in fars {
        let why = came_by(home, &words, far).expect_err("a far end no such line let in");
        assert!(
            why.contains(opens) && why.contains("letter for letter"),
            "each is refused the name, in words that say the one it gave escaped: {why}"
        );
    }
    let kept = refusals(home, 2);
    let key: Vec<_> = (kept.iter())
        .map(|line| (&line["from"], &line["pinned"], &line["said"]))
        .collect();
    let osprey = (&json!("osprey"), &json!("copies"));
    assert_eq!(
        key,
        [
            (osprey.0, osprey.1, &json!("os\\u{202e}prey")),
            (osprey.0, osprey.1, &json!("os\\u{1b}prey")),
        ],
        "a name said again in the hour keeps no second line, and each is kept escaped: {kept:?}"
    );
    let as_it_came = |c: char| c.is_control() || c == '\u{202e}';
    let whys: Vec<_> = (kept.iter())
        .map(|line| line["why"].as_str().unwrap_or("\u{202e}"))
        .collect();
    assert!(
        !whys.iter().any(|why| why.contains(as_it_came)),
        "and why holds no letter of those as it came: {kept:?}"
    );
    assert!(
        whys.iter()
            .zip(fars)
            .all(|(why, (_, opens))| why.starts_with(opens)),
        "opening with each name as what refused it said it: {kept:?}"
    );
}

// Our councils' rows on the change that keeps every word of a
// refusal escaped (000094 and 000096, four reviewers of each):
// nothing failed where the line of a name refused kept its key's
// own name as the key's line gave it. That line is a hand's, and
// what it runs takes any name it gives. Here the key's own name
// holds an escape character and runs past the most a line keeps
// of a name, so its cut is held with its escape (our council
// 000098, four reviewers), in letters of two bytes each, so a cut
// by bytes fails it (000099, two): a plain name is refused by
// it, then a second, then the first again.
#[test]
fn a_keys_own_name_is_kept_escaped_in_each_line_of_a_name_it_is_refused() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let _node = kestrel_serving(home, &["--copies-link-in", "tern"]);
    let long = format!("os\u{1b}prey{}", "é".repeat(250));
    let words = ["ssh", "--from", long.as_str(), "--keeps-copies"];
    for far in ["osprey", "skiff", "osprey"] {
        let why = came_by(home, &words, far).expect_err("a far end no such line let in");
        assert!(
            why.contains(&format!("{far} said hello")) && why.contains("letter for letter"),
            "each is refused the name, for what it said: {why}"
        );
    }
    let kept = refusals(home, 2);
    let key: Vec<_> = (kept.iter())
        .map(|line| (&line["from"], &line["pinned"], &line["said"]))
        .collect();
    // Its first 200 characters, the escape character among them.
    let cut = format!("os\\u{{1b}}prey{}", "é".repeat(193));
    let by = (&json!(cut), &json!("copies"));
    assert_eq!(
        key,
        [
            (by.0, by.1, &json!("osprey")),
            (by.0, by.1, &json!("skiff"))
        ],
        "each line names its key cut then escaped, a name said again keeping none: {kept:?}"
    );
}

#[test]
fn a_record_an_earlier_link_left_of_the_machine_that_dials_in_goes_as_the_node_starts() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    {
        let _before = kestrel_serving(home, &[]);
        linked_and_left(home, &["ssh", "--from", "tern", "--keeps-copies"], "tern");
        assert_eq!(
            stands(home, "tern").as_deref(),
            Some("unreachable"),
            "a node told no name keeps what that machine said"
        );
    }
    let _node = kestrel_serving(home, &["--copies-link-in", "tern"]);
    let said = says(
        home,
        "the record an earlier link left of tern is taken away",
    );
    assert!(
        said.contains("of which no record is kept"),
        "the node says what it took away and why: {said}"
    );
    assert_eq!(stands(home, "tern"), None, "and the record is gone");
}

#[test]
fn a_node_given_both_words_of_copies_or_its_own_name_starts_and_takes_no_name_to_dial_in() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let known = keys(home, "known", A_KEY);
    let word = format!("tern=mycelium@192.0.2.7={}", known.display());
    let both = [
        "--ssh",
        "mycelium@192.0.2.7",
        "--ssh-keeps-copies",
        word.as_str(),
        "--copies-link-in",
        "tern",
    ];
    let (_node, bin) = dialling(home, &both);
    let _ = asked(home, &bin, "mycelium@192.0.2.7");
    let said = says(home, "--copies-link-in tern is not taken");
    assert!(
        said.contains("goes by that word alone"),
        "it says which word it goes by: {said}"
    );
    let kept = keeps(home);
    assert_eq!(
        (&kept["copies"], &kept["copies_in"]),
        (&json!("tern"), &Value::Null),
        "and its links are told the name of its own dial alone"
    );

    let own = tempfile::tempdir().expect("another node's home");
    let own = own.path();
    let _node = kestrel_serving(own, &["--copies-link-in", "KESTREL"]);
    let said = says(own, "--copies-link-in KESTREL is not taken");
    assert!(
        said.contains("this machine's own name"),
        "its own name is no other machine's: {said}"
    );
    assert_eq!(
        keeps(own)["copies_in"],
        Value::Null,
        "and its links are told none"
    );
}

// The lead's term on that row (10 December 2026): a node given no
// such name links that machine as it did, its record kept as ready
// while the link stands, as a room built before the name does.
#[test]
fn a_node_told_of_no_machine_that_keeps_copies_keeps_one_a_keys_line_lets_in_as_ready() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let _node = kestrel_serving(home, &[]);
    let words = ["ssh", "--from", "tern", "--keeps-copies"];
    let (_end, _told, _hears) = linked_as(home, &words, "tern");
    // Asked until the node has taken what the end was told, each ask
    // a process of its own.
    let asked = Instant::now();
    while stands(home, "tern").as_deref() != Some("ready") {
        assert!(asked.elapsed() < PATIENCE, "tern never read as linked");
    }
}

// And a node that dials that machine itself refuses its name by a
// key's line that says the word, as by any way but its own dial.
#[test]
fn a_node_that_dials_the_machine_that_keeps_copies_refuses_it_by_a_keys_line_with_the_word() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let (_node, _) = kestrel_dialling(home, true);
    let words = ["ssh", "--from", "tern", "--keeps-copies"];
    let why = came_by(home, &words, "tern").expect_err("the name by a key's line");
    assert!(
        why.contains("which is reached by that dial alone"),
        "refused in words that say why: {why}"
    );
}

// Our council on that change (000067, four reviewers): a key whose
// line gives the word to another name, whose far end says the name
// the node is told, is refused where the name is asked and kept as
// any refusal of the name is, where it was kept under the name on
// the word of a far end that is not that machine.
#[test]
fn a_key_given_the_word_for_another_name_is_refused_the_name_told_and_kept_as_any() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let _node = kestrel_serving(home, &["--copies-link-in", "tern"]);
    let words = ["ssh", "--from", "osprey", "--keeps-copies"];
    let said = came_by(home, &words, "tern").expect_err("a far end that key lets in as no tern");
    assert!(
        said.contains("which lets in no other name") && said.contains("this node is told"),
        "refused where the name is asked, saying why: {said}"
    );
    let kept = refusals(home, 1);
    let line: Vec<(&Value, &Value, &Value)> = (kept.iter())
        .map(|line| (&line["from"], &line["pinned"], &line["said"]))
        .collect();
    assert_eq!(
        line,
        [(&json!("osprey"), &json!("copies"), &json!("tern"))],
        "and the refusal is kept under the key's machine, as any of the name: {kept:?}"
    );
}

// The lead's ruling on the same council's question: a start line
// that drops a word says what follows from dropping it. Where the
// two words name different machines, the name not taken is linked
// as any machine; where they name one, it is refused by every way
// but the node's own dial, and nothing of the kind is said.
#[test]
fn a_node_given_both_words_of_copies_for_two_names_says_how_the_one_it_drops_is_linked() {
    for (dropped, linked) in [("osprey", true), ("tern", false), ("TERN", false)] {
        let home = tempfile::tempdir().expect("the node's home");
        let home = home.path();
        let known = keys(home, "known", A_KEY);
        let word = format!("tern=mycelium@192.0.2.7={}", known.display());
        let both = [
            "--ssh",
            "mycelium@192.0.2.7",
            "--ssh-keeps-copies",
            word.as_str(),
            "--copies-link-in",
            dropped,
        ];
        let (_node, bin) = dialling(home, &both);
        let _ = asked(home, &bin, "mycelium@192.0.2.7");
        let said = says(home, &format!("--copies-link-in {dropped} is not taken"));
        assert_eq!(
            said.contains(&format!(
                "so {dropped}, where it is another machine than this one, is linked as any"
            )),
            linked,
            "{dropped}: it says what follows of the name it drops, where anything does: {said}"
        );
    }
}

// The same council: a link of that machine standing from before the
// start that first takes the word keeps what it says until it ends,
// and the start's own line said only that no record is kept. It
// says both.
#[test]
fn a_node_that_takes_a_record_away_as_it_starts_says_a_link_from_before_keeps_its_own() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    {
        let _before = kestrel_serving(home, &[]);
        linked_and_left(home, &["ssh", "--from", "tern", "--keeps-copies"], "tern");
    }
    let _node = kestrel_serving(home, &["--copies-link-in", "tern"]);
    let said = says(
        home,
        "the record an earlier link left of tern is taken away",
    );
    assert!(
        said.contains("a link of tern that stands from before this start keeps"),
        "the node says what a standing link still does: {said}"
    );
}

// And the fold of letters over real links: the name in other
// letters by a way that is not the word's key is refused as the
// name itself is (our council, 000067).
#[test]
fn a_node_told_the_machine_that_dials_it_refuses_the_name_in_other_letters_by_any_other_way() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let _node = kestrel_serving(home, &["--copies-link-in", "tern"]);
    let ways: [(&[&str], &str); 2] = [(&["link"], "TERN"), (&["ssh", "--from", "Tern"], "Tern")];
    for (words, far) in ways {
        let said = came_by(home, words, far).expect_err("the name in other letters");
        assert!(
            said.contains("let in by such a key alone"),
            "{words:?} as {far} is refused as the name itself is: {said}"
        );
    }
}

// The filter on what crosses the link of the machine that dials a
// node (10 December 2026): what that machine asks of the node is
// answered by no frame and done by nobody, and the link says so.
#[test]
fn a_node_told_the_machine_that_dials_it_answers_nothing_that_machine_asks() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let _node = kestrel_serving(home, &["--copies-link-in", "tern"]);
    let words = ["ssh", "--from", "tern", "--keeps-copies"];
    let (mut end, told, mut hears) = linked_as(home, &words, "tern");
    let ask = json!({"Hypha": {"ask": 7, "quest": QUEST, "document": null, "by": "tern"}});
    writeln!(hears, "{ask}").expect("tern asks kestrel a quest");
    drop(hears);
    let mut kinds = Vec::new();
    loop {
        match told.recv_timeout(PATIENCE) {
            Ok(line) => {
                let said: Value = serde_json::from_str(&line).unwrap_or_default();
                let kind = said
                    .as_object()
                    .and_then(|fields| fields.keys().next().cloned());
                kinds.push(kind.unwrap_or(line));
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
            Err(mpsc::RecvTimeoutError::Timeout) => panic!("the link never ended"),
        }
    }
    let _ = end.0.wait();
    let said = ended(&mut end);
    assert!(
        kinds.iter().all(|kind| kind == "Machine"),
        "tern is said nothing after the hello but kestrel's machine, no answer among \
         it: {kinds:?}"
    );
    assert!(
        said.contains("said a frame of the kind Hypha, which is let go unanswered"),
        "and the link says what it let go: {said}"
    );
}

// Our council (000070): a node that drops the name to dial in said
// how that name is linked from then on, and nothing of a link of
// that name let in under the word before this start, which goes on
// leaving its record out until it ends.
#[test]
fn a_node_that_drops_the_name_to_dial_in_says_a_link_let_in_under_it_is_to_be_ended_once() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let known = keys(home, "known", A_KEY);
    let word = format!("tern=mycelium@192.0.2.7={}", known.display());
    let both = [
        "--ssh",
        "mycelium@192.0.2.7",
        "--ssh-keeps-copies",
        word.as_str(),
        "--copies-link-in",
        "osprey",
    ];
    let (_node, bin) = dialling(home, &both);
    let _ = asked(home, &bin, "mycelium@192.0.2.7");
    let said = says(home, "--copies-link-in osprey is not taken");
    assert!(
        said.contains(
            "a link of osprey let in under that word before this start goes on leaving \
             its record out until it ends, so it is to be ended once"
        ),
        "it says what a link let in under the word still does: {said}"
    );
}

// The same council: where the record an earlier link left can't be
// taken away as the node starts, no test read the line, and it said
// nothing of the link trying again as it is let in, nor of a link
// that stands from before the start.
#[test]
fn a_node_that_cant_take_a_record_away_as_it_starts_says_the_link_tries_again() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    // A folder where the record's file would be, which nothing
    // takes away as a file.
    let record = (home.join("s").join("mycelium").join("claims")).join("tern.machine");
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&record)
        .expect("a folder in the record's place");
    let _node = kestrel_serving(home, &["--copies-link-in", "tern"]);
    let said = says(
        home,
        "the record an earlier link left of tern can't be taken away",
    );
    assert!(
        said.contains("tries again to take it away") && said.contains("to be ended once"),
        "the node says what follows: {said}"
    );
}
