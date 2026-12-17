//! The built command run whole against a stand-in mycelium and stand-in
//! programs: how it ends, which is all its unit and a person's shell are
//! told of a round, and what of its own environment a host's program is
//! handed, which only a process with an environment of its own can show.

mod common;

use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use common::executable;

use serde_json::json;

/// A mycelium whose node says the cells sense one repository of each of
/// two hosts, where `answers` is beside it, and takes whatever it's
/// handed. It keeps beside it what it was given of credentials, and
/// how it was asked to say the reader stands.
const MYCELIUM: &str = r#"#!/bin/sh
echo "${CREDENTIAL_FILE-none} ${CREDENTIALS_DIRECTORY-none}" > "$0.given"
case "$4" in
wants)
    [ -f "$(dirname "$0")/answers" ] || {
        echo "mycelium: no node answers at /run/$2.sock: refused" >&2
        exit 1
    }
    echo changes/keyed.example/jsama/tern
    echo changes/open.example/jsama/tern
    ;;
found)
    cat > /dev/null
    ;;
say)
    echo "$*" > "$0.said"
    ;;
esac
"#;

/// A program that keeps beside it which credential it was handed and
/// the folder credentials are in, says nothing and ends as its `.ends`
/// says.
const PROGRAM: &str = r#"#!/bin/sh
cat > /dev/null
echo "${CREDENTIAL_FILE-none} ${CREDENTIALS_DIRECTORY-none}" > "$0.given"
exit "$(cat "$0.ends")"
"#;

/// A machine's stand-ins in a folder of the test's own: mycelium, a
/// program for each of two hosts, of which `keyed.example` is handed a
/// credential, and the folder systemd would have loaded that into.
struct Machine {
    folder: tempfile::TempDir,
}

impl Machine {
    /// One whose node answers and whose programs end `keyed` and `open`.
    fn new(keyed: i32, open: i32) -> Self {
        let folder = tempfile::tempdir().expect("a folder");
        let at = |name: &str| folder.path().join(name);
        executable(&at("mycelium"), MYCELIUM);
        fs::write(at("answers"), "").expect("the node answers");
        for (name, ends) in [("keyed", keyed), ("open", open)] {
            executable(&at(name), PROGRAM);
            fs::write(at(&format!("{name}.ends")), ends.to_string()).expect("its end is written");
        }
        for made in ["state", "credentials"] {
            fs::create_dir(at(made)).expect("a folder of its own");
        }
        fs::write(at("credentials/tern-key"), "stand-in").expect("a credential");
        let hosts = json!({"hosts": {
            "keyed.example": {"programs": [at("keyed")], "credential": "tern-key", "every": 60},
            "open.example": {"programs": [at("open")], "credential": null, "every": 60},
        }});
        fs::write(at("hosts.json"), hosts.to_string()).expect("the hosts are told");
        Self { folder }
    }

    fn at(&self, name: &str) -> PathBuf {
        self.folder.path().join(name)
    }

    /// The command as its unit starts it, for one realm.
    fn command(&self) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_sense-reader"));
        command
            .arg("changes")
            .arg("--hosts")
            .arg(self.at("hosts.json"))
            .arg("--mycelium")
            .arg(self.at("mycelium"))
            .args(["--realm", "home"])
            .env("STATE_DIRECTORY", self.at("state"))
            .env("CREDENTIALS_DIRECTORY", self.at("credentials"));
        command
    }

    /// What the stand-in named `name` was handed, as it kept it.
    fn given(&self, name: &str) -> String {
        fs::read_to_string(self.at(&format!("{name}.given")))
            .expect("the stand-in ran")
            .trim_end()
            .to_owned()
    }
}

/// How `command` ended, with what it said of itself for a failed
/// assertion to show.
fn ends(command: &mut Command) -> (Option<i32>, String) {
    let ran = command.output().expect("the command runs");
    (
        ran.status.code(),
        String::from_utf8_lossy(&ran.stderr).into_owned(),
    )
}

#[test]
fn a_round_that_read_every_host_ends_well() {
    let machine = Machine::new(0, 0);
    let (code, said) = ends(&mut machine.command());
    assert_eq!(code, Some(0), "{said}");
}

#[test]
fn a_program_that_refused_some_units_still_read_its_host() {
    let machine = Machine::new(1, 0);
    let (code, said) = ends(&mut machine.command());
    assert_eq!(code, Some(0), "{said}");
}

#[test]
fn a_host_read_nothing_of_ends_the_round_short() {
    for unread in [64, 69, 78] {
        let machine = Machine::new(0, unread);
        let (code, said) = ends(&mut machine.command());
        assert_eq!(code, Some(1), "a program ending {unread}: {said}");
        assert!(said.contains("nothing read of open.example"), "{said}");
    }
}

// A reader that says nothing of itself is told how far apart its
// rounds come by a word of its own, and gives a daemon and a node
// that may be starting their time by it, still saying nothing.
#[test]
fn told_only_how_far_apart_its_rounds_come_it_waits_out_a_start_and_says_nothing() {
    for away in [69, 75] {
        let machine = Machine::new(0, away);
        let (code, said) = ends(machine.command().args(["--apart", "60"]));
        assert_eq!(code, Some(0), "a program ending {away}: {said}");
        assert!(
            said.contains("nothing was read of open.example")
                && said.contains("as one whose daemon is starting does"),
            "the round still says what it met: {said}"
        );
        assert!(
            !machine.at("mycelium.said").exists(),
            "it said itself a receptor, though told only how far apart its rounds come"
        );
    }
    let machine = Machine::new(0, 0);
    fs::remove_file(machine.at("answers")).expect("the node stops answering");
    let (code, said) = ends(machine.command().args(["--apart", "60"]));
    assert_eq!(code, Some(0), "a node newly silent: {said}");
    let both = ["--apart", "60", "--every", "60"];
    let (code, said) = ends(machine.command().args(both));
    assert_eq!(code, Some(64), "told both ways: {said}");
}

#[test]
fn no_node_answering_ends_it_well_while_each_may_be_starting_and_as_unavailable_otherwise() {
    let machine = Machine::new(0, 0);
    fs::remove_file(machine.at("answers")).expect("the node stops answering");
    let (code, said) = ends(&mut machine.command());
    assert_eq!(
        code,
        Some(69),
        "a reader not told how far apart its rounds come gives no silence any time: {said}"
    );
    let (code, said) = ends(machine.command().args(["--every", "60"]));
    assert_eq!(
        code,
        Some(0),
        "a node newly silent may be one starting, which is no failure of the reader's: {said}"
    );
    assert!(
        said.contains("the home realm's node didn't say what its cells sense, as one starting"),
        "the round still says what it met: {said}"
    );
    // First silent over an hour ago, and still so half a minute ago:
    // far enough back that no builder's stall between here and the
    // reader's own reading of the clock changes what is said of it.
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("a clock past the epoch")
        .as_secs();
    let long = json!({"home": [now - 5000, now - 30]}).to_string();
    fs::write(machine.at("state/silent.json"), &long).expect("an older silence is kept");
    let (code, said) = ends(machine.command().args(["--every", "60"]));
    assert_eq!(code, Some(69), "{said}");
    assert!(
        said.contains(", and first gave no answer "),
        "the silence was read and found long, which is why nobody is there to ask: {said}"
    );
    // One long silent beside one newly so: still nobody to ask.
    fs::write(machine.at("state/silent.json"), &long).expect("the older silence again");
    let both = ["--every", "60", "--realm", "work"];
    let (code, said) = ends(machine.command().args(both));
    assert_eq!(code, Some(69), "{said}");
    assert!(
        said.contains("the work realm's node didn't say what its cells sense, as one starting")
            && said.contains("systemctl --user status mycelium"),
        "the newly silent one is said as such, and where to look is still said: {said}"
    );
}

#[test]
fn no_state_folder_or_no_hosts_file_ends_it_as_misconfigured() {
    let machine = Machine::new(0, 0);
    let (code, said) = ends(machine.command().env_remove("STATE_DIRECTORY"));
    assert_eq!(code, Some(78), "with no state folder: {said}");
    fs::remove_file(machine.at("hosts.json")).expect("the hosts file goes");
    let (code, said) = ends(&mut machine.command());
    assert_eq!(code, Some(78), "with no hosts file: {said}");
}

#[test]
fn a_command_line_it_can_t_read_ends_it_as_misused() {
    let machine = Machine::new(0, 0);
    let (code, said) = ends(machine.command().arg("--often"));
    assert_eq!(code, Some(64), "{said}");
}

#[test]
fn a_program_is_handed_its_host_s_credential_and_nothing_of_the_reader_s_own() {
    let machine = Machine::new(0, 0);
    // What the reader itself was started with: every credential's
    // folder, and a file some caller of its own named.
    let (code, said) = ends(
        machine
            .command()
            .env("CREDENTIAL_FILE", machine.at("credentials/another")),
    );
    assert_eq!(code, Some(0), "{said}");
    assert_eq!(
        machine.given("keyed"),
        format!("{} none", machine.at("credentials/tern-key").display()),
        "the host that names a credential is handed that file alone"
    );
    assert_eq!(
        machine.given("open"),
        "none none",
        "the host that names none is handed none, nor where they are"
    );
    assert_eq!(
        machine.given("mycelium"),
        "none none",
        "mycelium, which reads no host, is handed none either"
    );
}

#[test]
fn told_how_often_its_rounds_are_made_it_says_itself_by_the_process_that_started_it() {
    let machine = Machine::new(0, 0);
    let (code, said) = ends(machine.command().args(["--every", "90"]));
    assert_eq!(code, Some(0), "{said}");
    let itself = fs::read_to_string(machine.at("mycelium.said")).expect("the reader said itself");
    // The round's own length, in whole tens of seconds, is said with
    // the wait, and here it is the builder's to set: a loaded one adds
    // to the 90 asked, which the round's own cases hold to the second.
    let every = itself
        .strip_prefix("--realm home receptors say changes --state reading --every ")
        .and_then(|rest| rest.strip_suffix(&format!(" --pid {}\n", std::process::id())))
        .and_then(|every| every.parse::<u64>().ok());
    assert!(
        every.is_some_and(|every| every >= 90 && every % 10 == 0),
        "the process that keeps its rounds coming is the one that started it, and its \
         sayings come the wait asked and the round's length apart: {itself}"
    );
}

#[test]
fn told_nothing_of_its_rounds_it_says_nothing_of_itself() {
    let machine = Machine::new(0, 0);
    let (code, said) = ends(&mut machine.command());
    assert_eq!(code, Some(0), "{said}");
    assert!(
        !machine.at("mycelium.said").exists(),
        "mycelium was run to say a receptor, though no round's length was given"
    );
}

#[test]
fn leaving_it_says_itself_off_by_a_process_of_its_own_and_reads_nothing() {
    let machine = Machine::new(0, 0);
    let mut command = Command::new(env!("CARGO_BIN_EXE_sense-reader"));
    command
        .args(["changes", "--off", "--every", "90", "--realm", "home"])
        .arg("--mycelium")
        .arg(machine.at("mycelium"));
    let ran = command.spawn().expect("the command starts");
    let leaving = ran.id();
    let ended = ran.wait_with_output().expect("the command ends");
    assert_eq!(ended.status.code(), Some(0), "leaving fails nothing");
    assert_eq!(
        fs::read_to_string(machine.at("mycelium.said")).expect("the reader said itself"),
        format!("--realm home receptors say changes --state off --every 90 --pid {leaving}\n"),
        "said off by its own process, which is gone once it has spoken"
    );
    assert!(
        !machine.at("keyed.given").exists() && !machine.at("open.given").exists(),
        "no host's program is run by a reader that is leaving"
    );
    // Named again, the last program named is the one run.
    let (code, said) = ends(command.args(["--mycelium", "/nowhere"]));
    assert_eq!(
        code,
        Some(0),
        "a node that can't be told fails nothing: {said}"
    );
    assert!(
        said.contains("the home realm's node wasn't told the reader is off"),
        "and is noted: {said}"
    );
    let mut bare = Command::new(env!("CARGO_BIN_EXE_sense-reader"));
    bare.args([
        "changes",
        "--off",
        "--realm",
        "home",
        "--mycelium",
        "/nowhere",
    ]);
    let (code, said) = ends(&mut bare);
    assert_eq!(code, Some(64), "with no seconds to be said by: {said}");
}

#[test]
fn a_count_of_seconds_that_is_none_ends_it_as_misused() {
    let machine = Machine::new(0, 0);
    for every in ["0", "-5", "often"] {
        let (code, said) = ends(machine.command().args(["--every", every]));
        assert_eq!(code, Some(64), "--every {every}: {said}");
        let (code, said) = ends(machine.command().args(["--apart", every]));
        assert_eq!(code, Some(64), "--apart {every}: {said}");
    }
}
