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

/// A node that serves, ended as it is let go where nothing told it to
/// stop: a test that fails before it reads the node's log left it
/// running, holding whatever the test's own output went to, and
/// whatever read that waited on it for good (council 000168, F23).
struct Serving(Option<Child>);

impl Serving {
    /// What the system knows the node by. It is read only where the
    /// system says, under `/proc`, what a program was started with,
    /// so it is built only there, as what reads it is.
    #[cfg(target_os = "linux")]
    fn id(&self) -> u32 {
        self.0.as_ref().expect("a node that serves").id()
    }
}

impl Drop for Serving {
    fn drop(&mut self) {
        if let Some(mut node) = self.0.take() {
            let _ = node.kill();
            let _ = node.wait();
        }
    }
}

/// The node `starting` starts under `home`, once it serves, with the
/// watch that shows it does: it serves once it answers, since a
/// socket bound is not yet a node that hears its service manager's
/// stop. Its log is the file `said` there.
fn served(home: &Path, starting: &mut Command) -> (Serving, UnixStream) {
    let said = fs::File::create(home.join("said")).expect("somewhere to say");
    let node = Serving(Some(
        starting.stderr(said).spawn().expect("the node starts"),
    ));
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
fn said_once_ended(home: &Path, mut node: Serving) -> String {
    use rustix::process::{Pid, Signal, kill_process};
    // Told while its guard still holds it, and ended by this where
    // it doesn't end in time: the wait takes it from its guard
    // (council 000171: F2, F7, F11, F18).
    let pid = Pid::from_child(node.0.as_ref().expect("a node that serves"));
    kill_process(pid, Signal::TERM).expect("told to stop");
    let mut node = node.0.take().expect("a node that serves");
    let (ending, ended) = mpsc::channel::<ExitStatus>();
    std::thread::spawn(move || {
        let _ = ending.send(node.wait().expect("it ends"));
    });
    let status = ended.recv_timeout(PATIENCE);
    let said = || fs::read_to_string(home.join("said")).unwrap_or_default();
    // One that doesn't end in time is ended here, and what it said
    // is shown: a red with no log said nothing of why (council
    // 000175, F18).
    let Ok(status) = status else {
        let _ = kill_process(pid, Signal::KILL);
        panic!("the node didn't end within {PATIENCE:?}: {}", said());
    };
    let said = said();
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

// A node says a revision only as a build of its store that holds one,
// and one that says none takes no build, since it can't tell a take
// forward from one back. A node cargo built is no build of any store,
// so a real one given keys refuses by its machine's name, and nix,
// stood in for here, is asked nothing.
#[test]
fn a_node_that_is_no_build_of_its_store_refuses_a_take_by_its_machines_name() {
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
        answered.contains(&format!(
            "tern's node runs a program that lies in no build of its store, so it says no \
             revision and /nix/store/0123456789abcdfghijklmnpqrsvwxyz-mycelium isn't taken: \
             a switch that names a build for its nodes that says its commit mends it, as \
             does making a cloud machine anew from an image that holds one; no call of \
             mycelium's does: {}",
            mycelium::acts::TELLS
        )),
        "the refusal names its machine, what its node runs and what mends that: {answered}"
    );
    assert_eq!(
        fs::read_to_string(nix.join("asked")).unwrap_or_default(),
        "",
        "nix is asked nothing of a build the node refuses for what it runs itself"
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

// Council 000168 (F14, F19 and F20): the keys beside the first given
// and no first, a node takes no mycelium. A unit keeps a machine out
// of takes by setting its first key to nothing, and a build from
// before the second variable leaves it in the environment of all it
// starts, where a node started by a session would else have taken
// builds by keys nobody gave it. So the keys beside one are read only
// beside it, and the node says in its log that it read none.
#[test]
fn a_node_given_keys_beside_no_first_takes_no_mycelium() {
    // A first key of blanks is no first key either: what is no key
    // as nix writes one leaves a node none, and the keys beside it
    // aren't read to find that out (council 000171: F3, F9, F12).
    for first in [Some(""), None, Some(" \n")] {
        let home = home();
        let home = home.path();
        let mut node = mycelium(home, &["node", "--machine", "tern"]);
        node.env_remove("MYCELIUM_TAKE_KEY")
            .env("MYCELIUM_TAKE_KEY_ALSO", "one-1:a2V5");
        if let Some(first) = first {
            node.env("MYCELIUM_TAKE_KEY", first);
        }
        let (node, _watching) = served(home, &mut node);
        let answered = take_answered(home);
        assert!(
            answered.contains("was given no key"),
            "its first key {first:?}: it takes no mycelium, as a node given no key: {answered}"
        );
        // What it starts inherits the keys it read none of no more
        // than any other (council 000171: F8, F13).
        #[cfg(target_os = "linux")]
        {
            let read = fs::read(format!("/proc/{}/environ", node.id())).expect("the system says");
            let variables = String::from_utf8_lossy(&read).replace('\0', " ");
            assert!(
                !variables.contains("MYCELIUM_TAKE_KEY"),
                "its first key {first:?}: nothing it starts inherits a key: {variables}"
            );
        }
        let said = said_once_ended(home, node);
        assert!(
            said.contains(
                "mycelium: this node reads no key from MYCELIUM_TAKE_KEY_ALSO: \
                 MYCELIUM_TAKE_KEY names no first key, and the keys beside one are read only \
                 beside it\n"
            ),
            "its first key {first:?}: its log says why it read none: {said}"
        );
        assert!(
            !said.contains("takes a build of mycelium signed by"),
            "its first key {first:?}: and names no key it takes builds by: {said}"
        );
    }
}

// Council 000168 (F4, F7): the flag given, the unit's words of a key
// are left unread, each of them: the one place the two could be
// summed, and a node would take builds by keys its flag never named.
#[test]
fn a_node_given_its_key_by_flag_reads_none_its_unit_says() {
    let home = home();
    let home = home.path();
    let mut node = mycelium(
        home,
        &["node", "--machine", "tern", "--take-key", "house-1:a2V5"],
    );
    node.env("MYCELIUM_TAKE_KEY", "one-1:a2V5")
        .env("MYCELIUM_TAKE_KEY_ALSO", "spare-1:a2V5");
    let (node, _watching) = served(home, &mut node);
    // Council 000171 (F8): and nothing it starts inherits them.
    #[cfg(target_os = "linux")]
    {
        let started_with = |what: &str| {
            let read = fs::read(format!("/proc/{}/{what}", node.id())).expect("the system says");
            String::from_utf8_lossy(&read).replace('\0', " ")
        };
        let (variables, words) = (started_with("environ"), started_with("cmdline"));
        assert!(
            !variables.contains("MYCELIUM_TAKE_KEY"),
            "nothing it starts inherits a key: {variables}"
        );
        assert_eq!(
            words.matches("--take-key").count(),
            1,
            "it serves with the flag's key alone: {words}"
        );
    }
    let said = said_once_ended(home, node);
    assert!(
        said.contains("mycelium: this node takes a build of mycelium signed by house-1\n"),
        "its log names the flag's key and no other: {said}"
    );
}

// Council 000171 (F4, F10): a node says it read no key of the keys
// beside its first only where it was given some and read none. The
// flag given, its unit's words are left unread and nothing is said
// of them; and blanks beside no first key are no keys to say it of.
#[test]
fn a_node_says_nothing_of_keys_beside_its_first_where_it_was_given_none_to_read() {
    for by_flag in [true, false] {
        let home = home();
        let home = home.path();
        let mut node = mycelium(home, &["node", "--machine", "tern"]);
        node.env_remove("MYCELIUM_TAKE_KEY");
        if by_flag {
            node.args(["--take-key", "house-1:a2V5"])
                .env("MYCELIUM_TAKE_KEY_ALSO", "spare-1:a2V5");
        } else {
            node.env("MYCELIUM_TAKE_KEY_ALSO", " \n");
        }
        let (node, _watching) = served(home, &mut node);
        let said = said_once_ended(home, node);
        assert!(
            !said.contains("MYCELIUM_TAKE_KEY_ALSO"),
            "by its flag {by_flag}: nothing is said of keys it wasn't given to read: {said}"
        );
        assert_eq!(
            said.contains("takes a build of mycelium signed by house-1\n"),
            by_flag,
            "by its flag {by_flag}: and it takes builds by the flag's key or by none: {said}"
        );
    }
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

// Council 000175 (F7): a node that reads keys beside a first key
// says nothing of reading none, and (F9, F12) a first word that is
// no key leaves it none whatever stands beside: the keys beside are
// read, and what is no key among a node's keys narrows it to none.
#[test]
fn a_node_given_a_first_word_reads_the_keys_beside_it_and_says_no_line_of_reading_none() {
    for (first, takes) in [("house-1:a2V5", true), ("stranger", false)] {
        let home = home();
        let home = home.path();
        let mut node = mycelium(home, &["node", "--machine", "tern"]);
        node.env("MYCELIUM_TAKE_KEY", first)
            .env("MYCELIUM_TAKE_KEY_ALSO", "one-1:a2V5");
        let (node, _watching) = served(home, &mut node);
        // Asked only of the node that holds no key, which refuses
        // before nix is asked anything (council 000178, F5).
        if !takes {
            let answered = take_answered(home);
            assert!(
                answered.contains("was given no key"),
                "its first word {first:?}: it takes no mycelium: {answered}"
            );
        }
        let said = said_once_ended(home, node);
        assert!(
            !said.contains("reads no key from"),
            "its first word {first:?}: it says nothing of reading none: {said}"
        );
        assert_eq!(
            said.contains("takes a build of mycelium signed by house-1 or one-1\n"),
            takes,
            "its first word {first:?}: and names its keys only where each is one: {said}"
        );
        assert_eq!(
            said.contains("\"stranger\" is no key as nix writes one"),
            !takes,
            "its first word {first:?}: or says which word is none: {said}"
        );
    }
}

// Council 000178 (F4, F9, F14): the flag given, the unit's words of
// a key are left unread, a first key of blanks among them, and
// nothing is said of it: the node takes builds by the flag's key.
#[test]
fn a_node_given_its_key_by_flag_says_nothing_of_a_first_key_of_blanks() {
    let home = home();
    let home = home.path();
    let mut node = mycelium(
        home,
        &["node", "--machine", "tern", "--take-key", "house-1:a2V5"],
    );
    node.env("MYCELIUM_TAKE_KEY", " \n");
    let (node, _watching) = served(home, &mut node);
    let said = said_once_ended(home, node);
    assert!(
        !said.contains("reads no key from"),
        "nothing is said of a key it left unread: {said}"
    );
    assert!(
        said.contains("mycelium: this node takes a build of mycelium signed by house-1\n"),
        "and it takes builds by the flag's key: {said}"
    );
}

// A unit keeps a machine out of takes by setting its first key to
// nothing, or by setting none: that is meant, and nothing is said of
// it, as nothing was.
#[test]
fn a_node_given_no_first_key_and_nothing_beside_says_nothing_of_keys() {
    for first in [None, Some("")] {
        let home = home();
        let home = home.path();
        let mut node = mycelium(home, &["node", "--machine", "tern"]);
        node.env_remove("MYCELIUM_TAKE_KEY")
            .env_remove("MYCELIUM_TAKE_KEY_ALSO");
        if let Some(first) = first {
            node.env("MYCELIUM_TAKE_KEY", first);
        }
        let (node, _watching) = served(home, &mut node);
        let said = said_once_ended(home, node);
        assert!(
            !said.contains("reads no key from") && !said.contains("takes a build of mycelium"),
            "its first key {first:?}: it says nothing of keys: {said}"
        );
    }
}

// HBZALA 4ac8b859 and council 000175 (F2, F6, F11, F15): a first key
// of blanks gave the node no key and no word of why, where a build
// from before the keys beside read only beside a first said which
// word was no key. A unit that means a key and names blanks takes no
// build and can be mended by no take, so the node says it. And (F1,
// F5, F10, F16) the blanks are handed on to the node started again
// as no key of its own: its words hold none.
#[test]
fn a_node_given_a_first_key_of_blanks_says_it_reads_no_key_of_it() {
    for also in [None, Some("one-1:a2V5")] {
        let home = home();
        let home = home.path();
        let mut node = mycelium(home, &["node", "--machine", "tern"]);
        node.env("MYCELIUM_TAKE_KEY", " \n")
            .env_remove("MYCELIUM_TAKE_KEY_ALSO");
        if let Some(also) = also {
            node.env("MYCELIUM_TAKE_KEY_ALSO", also);
        }
        let (node, _watching) = served(home, &mut node);
        let answered = take_answered(home);
        assert!(
            answered.contains("was given no key"),
            "beside it {also:?}: it takes no mycelium, as a node given no key: {answered}"
        );
        #[cfg(target_os = "linux")]
        {
            let read = fs::read(format!("/proc/{}/cmdline", node.id())).expect("the system says");
            let words = String::from_utf8_lossy(&read).replace('\0', " ");
            assert!(
                !words.contains("--take-key"),
                "beside it {also:?}: it is started again with no key in its words: {words}"
            );
        }
        let said = said_once_ended(home, node);
        assert!(
            said.contains(
                "mycelium: this node reads no key from MYCELIUM_TAKE_KEY: it holds blanks \
                 alone, which name no key, so this node takes no build of mycelium\n"
            ),
            "beside it {also:?}: its log says its first key names none: {said}"
        );
        assert_eq!(
            said.contains("reads no key from MYCELIUM_TAKE_KEY_ALSO"),
            also.is_some(),
            "beside it {also:?}: and of the keys beside only where it was given some: {said}"
        );
    }
}
