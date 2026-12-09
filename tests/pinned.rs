//! A node told which of its SSH destinations is the machine that
//! keeps copies of the quests it shares: that one dial is held to the
//! one file of keys the word names, reading no configuration file,
//! in words said before all else, and a node whose word names none of its
//! destinations, or a file it doesn't take or that names no key,
//! doesn't start.

use std::collections::HashMap;
use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::{Child, Output, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use notify::{RecursiveMode, Watcher};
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
    let word = format!("mycelium@192.0.2.7={}", known.display());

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
    let word = format!("mycelium@192.0.2.7={}", known.display());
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
