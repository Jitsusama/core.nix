//! `nix-offload cargo` run as a dev shell's cargo runs it, on a machine
//! that says it sends its builds away: what compiles is handed to the
//! machine's program or refused aloud, and never runs where it was asked
//! unless its caller typed so. Each run has a stand-in for cargo and for
//! the machine's program that record what they were given, in a home of
//! its own.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::time::Duration;

/// The longest a run of the binary is waited for on an idle host, and a
/// busy one is allowed more (test-pace). One that never ends, as a
/// builder asked again for ever, then fails its case rather than holding
/// the whole suite.
const LONGEST: Duration = Duration::from_secs(30);

/// A machine in a folder of its own: its home, the tree cargo is asked
/// in, and the stand-ins.
struct Machine {
    home: tempfile::TempDir,
}

impl Machine {
    /// A machine whose `nix-offload/sends-away` holds `away`, with a tree
    /// of one commit no remote holds.
    fn sending(away: &str) -> Self {
        let machine = Self {
            home: tempfile::tempdir().expect("a home folder"),
        };
        let config = machine.at("config/nix-offload");
        fs::create_dir_all(&config).expect("the config folder");
        fs::write(config.join("sends-away"), away).expect("the machine's file");
        fs::create_dir_all(machine.tree()).expect("the tree");
        fs::write(machine.tree().join("a"), "a\n").expect("a file");
        for words in [
            &["init", "--quiet", "--initial-branch", "main"][..],
            &["add", "a"],
            &["commit", "--quiet", "--message", "a"],
        ] {
            machine.git(words);
        }
        for (name, script) in [
            (
                "cargo",
                "#!/bin/sh\necho \"$*\" > \"$(dirname \"$0\")/cargo-ran\"\n",
            ),
            (
                "hand-over",
                "#!/bin/sh\nhere=$(dirname \"$0\")\nprintf '%s\\n' \"$@\" > \"$here/handed\"\n\
                 exit \"$(cat \"$here/status\")\"\n",
            ),
        ] {
            let path = machine.at(name);
            fs::write(&path, script).expect("a stand-in");
            fs::set_permissions(&path, fs::Permissions::from_mode(0o755))
                .expect("a stand-in that runs");
        }
        fs::write(machine.at("status"), "0").expect("the program's status");
        machine
    }

    /// A machine that names its stand-in program, saying where else to go.
    fn handing() -> Self {
        let machine = Self::sending("{}");
        fs::write(
            machine.at("config/nix-offload/sends-away"),
            format!(
                r#"{{"through":"{}","says":"or start the work on a machine in the cloud"}}"#,
                machine.at("hand-over").display()
            ),
        )
        .expect("the machine's file");
        machine
    }

    fn at(&self, name: &str) -> PathBuf {
        self.home.path().join(name)
    }

    fn tree(&self) -> PathBuf {
        self.at("tree")
    }

    /// git asked `words` in the tree, reading no config but the tree's.
    fn git(&self, words: &[&str]) -> String {
        let ran = Command::new("git")
            .arg("-C")
            .arg(self.tree())
            .args(words)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_AUTHOR_NAME", "a")
            .env("GIT_AUTHOR_EMAIL", "a@example.com")
            .env("GIT_COMMITTER_NAME", "a")
            .env("GIT_COMMITTER_EMAIL", "a@example.com")
            .output()
            .expect("git runs");
        assert!(
            ran.status.success(),
            "git {words:?} failed: {}",
            String::from_utf8_lossy(&ran.stderr)
        );
        String::from_utf8_lossy(&ran.stdout).trim().to_owned()
    }

    /// The tree's commit, held by a branch of the remote it names.
    fn pushed(&self) -> String {
        let head = self.git(&["rev-parse", "HEAD"]);
        self.git(&["remote", "add", "origin", "https://github.com/o/r"]);
        self.git(&["update-ref", "refs/remotes/origin/main", &head]);
        head
    }

    /// `nix-offload cargo` given `words` in the tree, as an agent's dev
    /// shell asks it, with `set` in its environment, started: what it
    /// says goes to the home's `said`.
    fn started(&self, words: &[&str], set: &[(&str, &str)]) -> Child {
        self.started_in(&self.tree(), words, set)
    }

    /// [`Self::started`], asked in `folder`.
    fn started_in(&self, folder: &Path, words: &[&str], set: &[(&str, &str)]) -> Child {
        let said = fs::File::create(self.at("said")).expect("a file for what it says");
        Command::new(env!("CARGO_BIN_EXE_nix-offload"))
            .args(["cargo", "--cargo"])
            .arg(self.at("cargo"))
            .arg("--")
            .args(words)
            .current_dir(folder)
            .env_clear()
            .env("PATH", std::env::var("PATH").expect("a path"))
            .env("HOME", self.home.path())
            .env("XDG_STATE_HOME", self.at("state"))
            .env("XDG_CONFIG_HOME", self.at("config"))
            .env("XDG_RUNTIME_DIR", self.at("runtime"))
            .env("XDG_CACHE_HOME", self.at("cache"))
            .env("NIX_OFFLOAD_DIR", self.at("lender"))
            .env("NIX_OFFLOAD_MORE_DIR", self.at("lender-more"))
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .envs(set.iter().copied())
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(said)
            .spawn()
            .expect("nix-offload runs")
    }

    /// How a run `started` ended, within [`LONGEST`], and what it said,
    /// each run of space closed to one.
    fn ended(&self, mut run: Child) -> (Ran, String) {
        let since = test_pace::Timed::start();
        let status = loop {
            if let Some(status) = run.try_wait().expect("the run is waited for") {
                break status;
            }
            if !since.within(LONGEST) {
                run.kill().expect("the run is stopped");
                panic!(
                    "nix-offload hadn't ended, and {}, having said: {}",
                    since.said(LONGEST),
                    fs::read_to_string(self.at("said")).unwrap_or_default()
                );
            }
            std::thread::sleep(Duration::from_millis(5));
        };
        let said = fs::read_to_string(self.at("said"))
            .expect("what it said")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        (Ran { status }, said)
    }

    /// `nix-offload cargo` given `words`, run to its end ([`Self::started`],
    /// [`Self::ended`]).
    fn cargo(&self, words: &[&str], set: &[(&str, &str)]) -> (Ran, String) {
        self.ended(self.started(words, set))
    }

    /// What the stand-in cargo was given, where it ran.
    fn cargo_ran(&self) -> Option<String> {
        fs::read_to_string(self.at("cargo-ran"))
            .ok()
            .map(|words| words.trim().to_owned())
    }

    /// What the machine's program was given, a word a line, where it ran.
    fn handed(&self) -> Option<Vec<String>> {
        fs::read_to_string(self.at("handed"))
            .ok()
            .map(|words| words.lines().map(str::to_owned).collect())
    }
}

/// How a run of the binary ended.
struct Ran {
    status: ExitStatus,
}

/// That `said` holds each of `words`.
fn says(said: &str, words: &[&str]) {
    for word in words {
        assert!(said.contains(word), "it didn't say {word:?}: {said}");
    }
}

fn exists(path: &Path) -> bool {
    path.exists()
}

// From 02:30 to 03:30 UTC on 18 December an agent's named tests, clippy
// and debug builds all compiled on a machine a person sits at, which
// lends no builder: 495 processor seconds, said at most as running here
// in their turn.
#[test]
fn with_nowhere_to_send_it_what_compiles_is_refused_and_never_runs_here() {
    let machine = Machine::sending("{}");
    machine.pushed();
    for words in [
        &["test", "reads_the_lease"][..],
        &["build"],
        &["clippy", "--all-targets"],
        &["run", "--bin", "a"],
        &["nextest", "run"],
        &["test", "--no-run", "--message-format=json"],
    ] {
        let (ran, said) = machine.cargo(words, &[]);
        assert_eq!(ran.status.code(), Some(77), "cargo {words:?}: {said}");
        says(
            &said,
            &[
                &format!(
                    "cargo {} wasn't run, since no lent builder stands",
                    words[0]
                ),
                "this machine names no program to hand it to",
                "this machine sends its builds away, so none runs here unasked",
                "NIX_OFFLOAD_CARGO=here runs here a build that must touch this machine's hardware",
            ],
        );
        assert_eq!(machine.cargo_ran(), None, "cargo {words:?} ran here");
    }
}

#[test]
fn a_tree_with_changes_is_refused_saying_to_commit_them() {
    let machine = Machine::handing();
    machine.pushed();
    fs::write(machine.tree().join("a"), "changed\n").expect("a change");
    let (ran, said) = machine.cargo(&["test"], &[]);
    assert_eq!(ran.status.code(), Some(77), "{said}");
    says(
        &said,
        &[
            "cargo test wasn't run, since the tree has changes not committed",
            "commit them and ask again",
            "or start the work on a machine in the cloud",
        ],
    );
    assert_eq!(machine.cargo_ran(), None, "cargo ran here");
    assert_eq!(
        machine.handed(),
        None,
        "a tree with changes was handed over"
    );
}

#[test]
fn a_commit_its_remote_lacks_is_refused_saying_to_push_it() {
    let machine = Machine::handing();
    let (ran, said) = machine.cargo(&["test"], &[]);
    assert_eq!(ran.status.code(), Some(77), "{said}");
    says(
        &said,
        &["cargo test wasn't run, since the tree names no origin"],
    );
    machine.git(&["remote", "add", "origin", "https://github.com/o/r"]);
    let (ran, said) = machine.cargo(&["test"], &[]);
    assert_eq!(ran.status.code(), Some(77), "{said}");
    says(
        &said,
        &[
            "cargo test wasn't run, since its commit is on no branch of its origin",
            "push it and ask again",
        ],
    );
    // A branch of another remote holds it, and origin, which the program
    // is told to fetch from, still doesn't.
    let head = machine.git(&["rev-parse", "HEAD"]);
    machine.git(&["update-ref", "refs/remotes/fork/main", &head]);
    let (ran, said) = machine.cargo(&["test"], &[]);
    assert_eq!(ran.status.code(), Some(77), "{said}");
    says(&said, &["its commit is on no branch of its origin"]);
    assert_eq!(machine.cargo_ran(), None, "cargo ran here");
    assert_eq!(
        machine.handed(),
        None,
        "a commit no remote holds was handed over"
    );
}

#[test]
fn a_pushed_commit_is_handed_to_the_machines_program_and_ends_as_it_did() {
    let machine = Machine::handing();
    let head = machine.pushed();
    for (status, words) in [
        ("0", &["test", "-p", "a", "--offline"][..]),
        ("3", &["build"]),
    ] {
        fs::write(machine.at("status"), status).expect("the program's status");
        let (ran, said) = machine.cargo(words, &[]);
        assert_eq!(
            ran.status.code(),
            status.parse().ok(),
            "cargo {words:?} didn't end as the program did: {said}"
        );
        says(
            &said,
            &[
                &format!(
                    "nix-offload: cargo {} of {} is handed to",
                    words[0],
                    &head[..12]
                ),
                "since this machine sends its builds away",
                "what it builds stays where it runs",
            ],
        );
        assert!(
            !said.contains("NIX_OFFLOAD_CARGO"),
            "a run that went away, with nothing to work round, was told the way round: {said}"
        );
        assert_eq!(machine.cargo_ran(), None, "cargo {words:?} ran here too");
    }
    assert_eq!(
        machine.handed().expect("the program ran"),
        [
            "run",
            "https://github.com/o/r",
            &head,
            ".",
            "nix",
            "develop",
            "-c",
            "cargo",
            "build"
        ],
        "the program wasn't given the origin, the commit, the folder and the words"
    );
    fs::write(machine.at("status"), "0").expect("the program's status");
    machine.cargo(&["test", "-p", "a", "--offline"], &[]);
    let (_, said) = machine.cargo(&["test", "-p", "a", "--offline"], &[]);
    assert_eq!(
        machine.handed().expect("the program ran")[8..],
        ["test", "-p", "a", "--locked"],
        "a run asked offline wasn't handed over held to its lockfile"
    );
    // Unsaid, a run asked offline that fetched its crates elsewhere read
    // as one that had ignored the word.
    says(
        &said,
        &["asked offline, it goes online where it runs, held to the lockfile"],
    );
}

#[test]
fn the_program_is_handed_the_folder_asked_in_and_an_origin_with_no_token() {
    let machine = Machine::handing();
    let below = machine.tree().join("crates/a");
    fs::create_dir_all(&below).expect("a folder below the tree's top");
    fs::write(below.join("b"), "b\n").expect("a file");
    machine.git(&["add", "crates"]);
    machine.git(&["commit", "--quiet", "--message", "b"]);
    let head = machine.pushed();
    // A token in the origin, as a checkout cloned with one keeps it: the
    // program's words are read by every process of the machine.
    machine.git(&[
        "remote",
        "set-url",
        "origin",
        "https://x-access-token:a-secret@github.com/o/r",
    ]);
    let (ran, said) = machine.ended(machine.started_in(&below, &["check"], &[]));
    assert_eq!(ran.status.code(), Some(0), "{said}");
    assert_eq!(
        machine.handed().expect("the program ran")[..5],
        ["run", "https://github.com/o/r", &head, "crates/a", "nix"],
        "the program wasn't given the folder asked in, or was given the origin's token"
    );
    assert!(!said.contains("a-secret"), "the token was said: {said}");
}

#[test]
fn with_nowhere_to_go_a_tree_isnt_told_to_commit_or_push_first() {
    // Told to commit, then to push, a run was refused a third time for
    // having nowhere to go, which no commit changes.
    let machine = Machine::sending("{}");
    fs::write(machine.tree().join("a"), "changed\n").expect("a change");
    let (ran, said) = machine.cargo(&["test"], &[]);
    assert_eq!(ran.status.code(), Some(77), "{said}");
    says(
        &said,
        &["cargo test wasn't run, since no lent builder stands, and this machine names no program"],
    );
    assert!(
        !said.contains("commit them") && !said.contains("push it"),
        "a run with nowhere to go was told what wouldn't send it: {said}"
    );
    assert_eq!(machine.cargo_ran(), None, "cargo ran here");
}

// The lent road was run by no case: with the line that stops asking a
// builder that took nothing taken out, the run was sent again for ever.
#[test]
fn a_lent_builder_that_takes_nothing_leaves_the_run_to_the_machines_program() {
    let machine = Machine::handing();
    let head = machine.pushed();
    // A builder stands, by its lender's word, and ssh can't reach it.
    fs::create_dir_all(machine.at("lender")).expect("the lender's folder");
    fs::write(
        machine.at("lender/store"),
        "ssh-ng://nix-offload?ssh-key=/key&base64-ssh-public-host-key=c3NoLWVkMjU1MTkgQUFBQQ==\n",
    )
    .expect("the builder's store");
    let bin = machine.at("bin");
    fs::create_dir_all(&bin).expect("a folder of stand-ins");
    fs::write(bin.join("ssh"), "#!/bin/sh\nexit 255\n").expect("an ssh that reaches nothing");
    fs::set_permissions(bin.join("ssh"), fs::Permissions::from_mode(0o755))
        .expect("a stand-in that runs");
    let path = format!(
        "{}:{}",
        bin.display(),
        std::env::var("PATH").expect("a path")
    );
    let vouched = machine.at("no-lent");
    let (ran, said) = machine.cargo(
        &["test"],
        &[
            ("PATH", &path),
            (
                "NIX_OFFLOAD_KEEP_UNIT",
                "/nonexistent/nix-offload-keep.socket",
            ),
            (
                "NIX_OFFLOAD_VOUCHED",
                vouched.to_str().expect("a path in UTF-8"),
            ),
            // No VM builder of this machine's own either, as `there`'s
            // cases keep theirs off it.
            ("NIX_OFFLOAD_VM_DIR", "/nonexistent/nix-offload-vm"),
            (
                "NIX_OFFLOAD_VM_MORE_DIR",
                "/nonexistent/nix-offload-vm-more",
            ),
            ("NIX_OFFLOAD_VM_EXTRA_DIRS", "/nonexistent/nix-offload-vm-3"),
            ("NIX_OFFLOAD_MAC_SETTLE", "0"),
        ],
    );
    assert_eq!(ran.status.code(), Some(0), "{said}");
    let sent = said
        .find("cargo test goes to a lent builder")
        .unwrap_or_else(|| panic!("it wasn't sent to the builder that stands: {said}"));
    let untaken = said
        .find("no lent builder took cargo test")
        .unwrap_or_else(|| panic!("it didn't say no builder took it: {said}"));
    assert!(sent < untaken, "{said}");
    assert_eq!(
        machine.handed().expect("the program ran")[..3],
        ["run", "https://github.com/o/r", &head],
        "what no builder took wasn't handed to the machine's program"
    );
    assert_eq!(machine.cargo_ran(), None, "cargo ran here");
}

#[test]
fn a_program_that_finds_no_machine_or_cant_start_is_a_refusal() {
    let machine = Machine::handing();
    machine.pushed();
    fs::write(machine.at("status"), "75").expect("the program's status");
    let (ran, said) = machine.cargo(&["test"], &[]);
    assert_eq!(ran.status.code(), Some(77), "{said}");
    says(
        &said,
        &[
            "cargo test wasn't run, since",
            "hand-over found no machine to run it",
            "ask again once one has room",
        ],
    );
    fs::remove_file(machine.at("hand-over")).expect("the program is gone");
    let (ran, said) = machine.cargo(&["test"], &[]);
    assert_eq!(ran.status.code(), Some(77), "{said}");
    says(
        &said,
        &["cargo test wasn't run, since", "hand-over couldn't start"],
    );
    assert_eq!(machine.cargo_ran(), None, "cargo ran here");
}

// Until 18 December a program had one code for a run nothing took, one
// it wouldn't take and one whose end it never heard: each read here as
// «ask again once one has room», of a run that might still be going.
#[test]
fn a_program_that_wont_take_the_ask_isnt_told_to_ask_again() {
    let machine = Machine::handing();
    machine.pushed();
    fs::write(machine.at("status"), "77").expect("the program's status");
    let (ran, said) = machine.cargo(&["test"], &[]);
    assert_eq!(ran.status.code(), Some(77), "{said}");
    says(
        &said,
        &[
            "cargo test wasn't run, since",
            "hand-over won't take it as it was asked, as it said above",
        ],
    );
    assert!(
        !said.contains("ask again"),
        "an ask refused as it stands was told to ask again: {said}"
    );
    assert_eq!(machine.cargo_ran(), None, "cargo ran here");
}

#[test]
fn a_run_whose_end_never_came_home_isnt_said_as_not_run() {
    let machine = Machine::handing();
    machine.pushed();
    fs::write(machine.at("status"), "69").expect("the program's status");
    let (ran, said) = machine.cargo(&["test"], &[]);
    assert_eq!(ran.status.code(), Some(69), "{said}");
    says(
        &said,
        &[
            "cargo test was handed over by",
            "and its end never came home",
            "it may still be running where it went",
        ],
    );
    assert!(
        !said.contains("wasn't run") && !said.contains("ask again"),
        "a run that may still be going was said as one that never ran: {said}"
    );
    assert_eq!(machine.cargo_ran(), None, "cargo ran here");
}

/// A machine whose program writes its process's number to the home's
/// `program-is` and goes on until it is told to stop, which it writes
/// to `program-stopped` before it ends 69.
fn handing_one_that_goes_on() -> Machine {
    let machine = Machine::handing();
    machine.pushed();
    fs::write(
        machine.at("hand-over"),
        "#!/bin/sh\nhere=$(dirname \"$0\")\n\
         trap 'kill $!; echo stopped > \"$here/program-stopped\"; exit 69' TERM\n\
         sleep 300 &\necho $$ > \"$here/program-is\"\nwait\n",
    )
    .expect("a program that goes on");
    machine
}

#[test]
fn a_program_that_outlasts_its_time_is_told_to_stop() {
    let machine = handing_one_that_goes_on();
    let (ran, said) = machine.cargo(&["test"], &[("NIX_OFFLOAD_HANDED_LONGEST", "1")]);
    assert_eq!(ran.status.code(), Some(69), "{said}");
    says(
        &said,
        &[
            "cargo test was handed to",
            "which hadn't ended after 1 s",
            "was told to stop, and the run it started is its to stop too",
        ],
    );
    assert!(
        exists(&machine.at("program-stopped")),
        "a program that outlasted its time was never told to stop: {said}"
    );
    assert_eq!(machine.cargo_ran(), None, "cargo ran here");
}

#[test]
fn a_stop_sent_here_reaches_the_machines_program() {
    let machine = handing_one_that_goes_on();
    let run = machine.started(&["test"], &[]);
    let since = test_pace::Timed::start();
    while !exists(&machine.at("program-is")) {
        assert!(
            since.within(LONGEST),
            "the program never started, and {}",
            since.said(LONGEST)
        );
        std::thread::sleep(Duration::from_millis(5));
    }
    // The stop goes to nix-offload alone: waited for with no more, the
    // program went on, and so did the run it had started elsewhere.
    let asked = i32::try_from(run.id()).expect("a process's number");
    // SAFETY: kill reads nothing of this process but its arguments.
    assert_eq!(unsafe { libc::kill(asked, libc::SIGTERM) }, 0, "the stop");
    let (ran, said) = machine.ended(run);
    assert_eq!(ran.status.code(), Some(69), "{said}");
    assert!(
        exists(&machine.at("program-stopped")),
        "the program was never told of the stop sent to nix-offload: {said}"
    );
}

#[test]
fn what_compiles_nothing_runs_here_as_asked() {
    let machine = Machine::sending("{}");
    let (ran, said) = machine.cargo(&["fmt", "--check"], &[]);
    assert_eq!(ran.status.code(), Some(0), "{said}");
    assert_eq!(machine.cargo_ran().as_deref(), Some("fmt --check"));
    assert_eq!(said, "", "a light command said more than cargo does");
    // A subcommand that compiles, asked only its version, compiles
    // nothing: refused, it read as a tool that was missing.
    let (ran, said) = machine.cargo(&["clippy", "--version"], &[]);
    assert_eq!(ran.status.code(), Some(0), "{said}");
    assert_eq!(machine.cargo_ran().as_deref(), Some("clippy --version"));
    assert_eq!(said, "", "a version asked said more than cargo does");
    // The dev shell's cargo asks with no words, to learn whether this
    // nix-offload knows `cargo` at all.
    let (ran, said) = machine.cargo(&[], &[]);
    assert_eq!(ran.status.code(), Some(0), "asked with no words: {said}");
}

#[test]
fn a_subcommand_nothing_knows_runs_here_and_says_so() {
    let machine = Machine::sending("{}");
    let (ran, said) = machine.cargo(&["deny", "check"], &[]);
    assert_eq!(ran.status.code(), Some(0), "{said}");
    assert_eq!(machine.cargo_ran().as_deref(), Some("deny check"));
    says(
        &said,
        &["cargo deny is no subcommand nix-offload knows to compile, so it runs here"],
    );
}

#[test]
fn what_changes_files_where_it_runs_is_refused_whatever_stands() {
    let machine = Machine::handing();
    machine.pushed();
    for words in [&["fix", "--allow-dirty"][..], &["clippy", "--fix"]] {
        let (ran, said) = machine.cargo(words, &[]);
        assert_eq!(ran.status.code(), Some(77), "cargo {words:?}: {said}");
        says(&said, &["wasn't run, since it changes files where it runs"]);
        assert!(
            !exists(&machine.at("handed")),
            "cargo {words:?} was handed over"
        );
        assert_eq!(machine.cargo_ran(), None, "cargo {words:?} ran here");
    }
    // Sent away, a watch would see no file change here and never end.
    let (ran, said) = machine.cargo(&["watch", "-x", "test"], &[]);
    assert_eq!(ran.status.code(), Some(77), "{said}");
    says(
        &said,
        &["cargo watch wasn't run, since it compiles again at each change of the files here"],
    );
    assert_eq!(machine.handed(), None, "a watch was handed over");
    assert_eq!(machine.cargo_ran(), None, "a watch ran here");
}

#[test]
fn a_folder_in_no_git_tree_isnt_told_to_commit() {
    let machine = Machine::handing();
    fs::remove_dir_all(machine.tree().join(".git")).expect("the tree's git folder goes");
    let (ran, said) = machine.cargo(&["test"], &[]);
    assert_eq!(ran.status.code(), Some(77), "{said}");
    says(
        &said,
        &["cargo test wasn't run, since this folder is at no commit of a git tree"],
    );
    assert!(
        !said.contains("commit them"),
        "a folder with nothing to commit to was told to commit: {said}"
    );
    assert_eq!(machine.cargo_ran(), None, "cargo ran here");
}

#[test]
fn a_build_its_caller_typed_for_here_runs_here_and_says_so() {
    let machine = Machine::handing();
    machine.pushed();
    let here = [("NIX_OFFLOAD_CARGO", "here"), ("PI_SESSION_ID", "0198-a")];
    let (ran, said) = machine.cargo(&["build", "--release"], &here);
    assert_eq!(ran.status.code(), Some(0), "{said}");
    assert_eq!(machine.cargo_ran().as_deref(), Some("build --release"));
    // From 04:30 to 05:30 UTC on 18 December a clippy typed for here said
    // only that it ran here, to its session alone: what it cost the
    // machine, and how often the way round was taken, nothing kept.
    // The seconds are whatever a busy host made them.
    let (first, cost) = said
        .split_once(" nix-offload: cargo build took ")
        .unwrap_or_else(|| panic!("it didn't say what the build took: {said}"));
    assert_eq!(
        first,
        "nix-offload: cargo build runs on this machine, as NIX_OFFLOAD_CARGO=here asked"
    );
    let cost: Vec<&str> = cost.split(' ').collect();
    assert_eq!(
        (&cost[1..7], &cost[8..]),
        (
            &["processor", "seconds", "of", "this", "machine", "over"][..],
            &["s,", "as", "NIX_OFFLOAD_CARGO=here", "asked"][..]
        ),
        "{said}"
    );
    let kept = fs::read_to_string(machine.at("state/nix-offload/typed-here.jsonl"))
        .expect("the journal of builds typed for here");
    let line: serde_json::Value = serde_json::from_str(kept.trim()).expect("one line of JSON");
    assert_eq!(
        (
            line["subcommand"].as_str(),
            line["session"].as_str(),
            line["status"].as_i64(),
        ),
        (Some("build"), Some("0198-a"), Some(0)),
        "the build typed for here wasn't kept as it ran: {kept}"
    );
    assert!(
        !kept.contains("--release"),
        "the journal kept cargo's words, which may hold what isn't ours to keep: {kept}"
    );
    assert_eq!(
        machine.handed(),
        None,
        "a build typed for here was handed over"
    );
    let (_, said) = machine.cargo(&["fmt"], &here);
    assert_eq!(
        said, "",
        "a light command typed for here said more than cargo does"
    );
    // It ends as cargo did, the cost said all the same.
    fs::write(machine.at("cargo"), "#!/bin/sh\nexit 101\n").expect("a cargo that fails");
    let (ran, said) = machine.cargo(&["test"], &here);
    assert_eq!(ran.status.code(), Some(101), "{said}");
    says(&said, &["nix-offload: cargo test took "]);
}

#[test]
fn a_typed_build_is_counted_only_where_builds_are_sent_away() {
    // On a machine that never said so, cargo takes the process's place
    // as it always did: one line, and nothing kept.
    let machine = Machine::sending("{}");
    fs::remove_file(machine.at("config/nix-offload/sends-away")).expect("the file goes");
    let here = [("NIX_OFFLOAD_CARGO", "here"), ("PI_SESSION_ID", "0198-a")];
    let (ran, said) = machine.cargo(&["build"], &here);
    assert_eq!(ran.status.code(), Some(0), "{said}");
    assert_eq!(machine.cargo_ran().as_deref(), Some("build"));
    assert_eq!(
        said,
        "nix-offload: cargo build runs on this machine, as NIX_OFFLOAD_CARGO=here asked"
    );
    assert!(
        !exists(&machine.at("state/nix-offload/typed-here.jsonl")),
        "a machine that sends no build away journalled one typed for here"
    );
    // And a named test, asked with no word more, compiles where it was
    // asked, as it did before any machine sent its builds away.
    let (ran, said) = machine.cargo(&["test", "reads_the_lease"], &[]);
    assert_eq!(ran.status.code(), Some(0), "{said}");
    assert_eq!(machine.cargo_ran().as_deref(), Some("test reads_the_lease"));
}

#[test]
fn the_processors_a_typed_build_took_are_its_own() {
    let machine = Machine::handing();
    // A cargo that works two seconds, each look at the clock a process
    // of its own, as a compiler is cargo's.
    fs::write(
        machine.at("cargo"),
        "#!/bin/sh\nend=$(($(date +%s) + 2))\n\
         while [ \"$(date +%s)\" -lt \"$end\" ]; do :; done\n",
    )
    .expect("a cargo that works");
    let (ran, said) = machine.cargo(&["build"], &[("NIX_OFFLOAD_CARGO", "here")]);
    assert_eq!(ran.status.code(), Some(0), "{said}");
    let kept = fs::read_to_string(machine.at("state/nix-offload/typed-here.jsonl"))
        .expect("the journal of builds typed for here");
    let line: serde_json::Value = serde_json::from_str(kept.trim()).expect("one line of JSON");
    let (processors, wall) = (
        line["processor_seconds"].as_u64().expect("its processors"),
        line["seconds"].as_u64().expect("its seconds"),
    );
    assert!(
        processors >= 1 && wall >= 1,
        "a cargo that worked two seconds was counted as {processors} processor seconds \
         over {wall} s"
    );
    assert_eq!(line["session"], serde_json::Value::Null, "{kept}");
}

#[test]
fn a_typed_build_its_caller_stops_ends_cargo_and_is_counted() {
    let machine = Machine::handing();
    fs::write(
        machine.at("cargo"),
        "#!/bin/sh\necho $$ > \"$(dirname \"$0\")/cargo-is\"\nexec sleep 300\n",
    )
    .expect("a cargo that goes on");
    let run = machine.started(&["build"], &[("NIX_OFFLOAD_CARGO", "here")]);
    let since = test_pace::Timed::start();
    let cargo = loop {
        if let Some(cargo) = fs::read_to_string(machine.at("cargo-is"))
            .ok()
            .and_then(|pid| pid.trim().parse::<i32>().ok())
        {
            break cargo;
        }
        assert!(
            since.within(LONGEST),
            "cargo never started, and {}",
            since.said(LONGEST)
        );
        std::thread::sleep(Duration::from_millis(5));
    };
    // The stop goes to nix-offload alone, as a harness that knows only
    // the process it started sends one: waited for with no more, cargo
    // went on compiling, and a stop to both left nothing said or kept.
    let asked = i32::try_from(run.id()).expect("a process's number");
    // SAFETY: kill reads nothing of this process but its arguments.
    assert_eq!(unsafe { libc::kill(asked, libc::SIGTERM) }, 0, "the stop");
    let (ran, said) = machine.ended(run);
    assert_eq!(ran.status.code(), Some(1), "{said}");
    says(&said, &["nix-offload: cargo build took "]);
    // SAFETY: as above; signal 0 asks only whether the process is there.
    assert_eq!(
        unsafe { libc::kill(cargo, 0) },
        -1,
        "cargo went on after its caller stopped the build"
    );
    let kept = fs::read_to_string(machine.at("state/nix-offload/typed-here.jsonl"))
        .expect("the journal of builds typed for here");
    let line: serde_json::Value = serde_json::from_str(kept.trim()).expect("one line of JSON");
    assert_eq!(
        (line["subcommand"].as_str(), line["status"].is_null()),
        (Some("build"), true),
        "a build stopped wasn't kept as one a signal ended: {kept}"
    );
}
