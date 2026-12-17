//! The words nix-offload's units, gates and callers give it, each still
//! reaching the subcommand it names now that its ending is the kit's:
//! the kit hands every word on, so a lender's own flags are never
//! refused as unknown, and each refusal ends with the table's code.
//! Each call is asked wrongly on purpose, so it ends before it would
//! start a lender, a keeper or a build.

use std::process::{Command, Output};

/// nix-offload asked `words`, with every place it would write kept in a
/// folder of its own.
fn asked(words: &[&str]) -> (Output, String) {
    let home = tempfile::tempdir().expect("a home folder");
    let ran = Command::new(env!("CARGO_BIN_EXE_nix-offload"))
        .args(words)
        .env_clear()
        .env("PATH", "/nonexistent")
        .env("HOME", home.path())
        .env("XDG_STATE_HOME", home.path().join("state"))
        .env("XDG_CONFIG_HOME", home.path().join("config"))
        .env("XDG_RUNTIME_DIR", home.path().join("runtime"))
        .env("NIX_OFFLOAD_DIR", home.path().join("lender"))
        .output()
        .expect("nix-offload runs");
    let said = String::from_utf8_lossy(&ran.stderr).into_owned();
    (ran, said)
}

#[test]
fn each_call_its_units_and_gates_make_reaches_its_subcommand() {
    for (words, code, says) in [
        (
            &["serve", "--helper", "h", "--prefix", "p", "--rate", "free"][..],
            64,
            "--rate takes a price",
        ),
        (
            &["serve", "--helper", "h", "--prefix", "p", "--rate", "0.68"][..],
            64,
            "serve needs each of its settings",
        ),
        (
            &["report", "--rate", "free"][..],
            64,
            "--rate takes a price",
        ),
        // A flag the kit's help names for no subcommand, which a walk of
        // the words would refuse before serve read its rate.
        (
            &["serve", "--warm", "x", "-v", "--json", "--rate", "free"][..],
            64,
            "--rate takes a price",
        ),
        (&["progress"][..], 64, "progress takes one HOST"),
        (&["progress", "a", "b"][..], 64, "progress takes one HOST"),
        (&["stand"][..], 64, "stand needs --standing or --beside"),
        (&["lines"][..], 64, "lines needs --config"),
        (
            &["lines", "--config", "/nonexistent"][..],
            78,
            "can't be read",
        ),
        (&["prove-standing"][..], 64, "prove-standing needs --config"),
        (
            &["prove-standing", "--config", "/nonexistent"][..],
            78,
            "can't be read",
        ),
        (
            &["keep", "--folder", "/nonexistent"][..],
            64,
            "started by its socket",
        ),
        (&["door"][..], 64, "door needs -- COMMAND"),
        (&["door", "nix", "daemon"][..], 64, "door needs -- COMMAND"),
        (
            &["cargo", "--cargo", "cargo"][..],
            64,
            "cargo takes --cargo",
        ),
        (
            &["relay", "--listen", "a"][..],
            64,
            "relay needs --listen and --to",
        ),
        (&["passed"][..], 64, "passed takes forget COMMIT"),
        // The gates' calls: mycelium's answer, the harness's fence, and
        // the fenced session's way out, whose --lent-only the kit must
        // leave to it.
        (
            &["answer", "x"][..],
            64,
            "answer takes a hypha and a commit",
        ),
        (&["ask", "--quest"][..], 64, "--quest needs a value"),
        (&["scoped", "git"][..], 64, "scoped needs -- PROGRAM"),
        (
            &["outside", "--lent-only", "--", "nix"][..],
            64,
            "it runs only a `there` call",
        ),
    ] {
        let (ran, said) = asked(words);
        assert_eq!(ran.status.code(), Some(code), "{words:?}: {said}");
        assert!(said.contains(says), "{words:?} should say {says:?}: {said}");
        // The kit's own refusals, as it words them: an option's, by
        // either of its two, a command's and a word too many's.
        for refusal in [
            "no option called",
            " takes no -",
            " command called ",
            "takes no more words",
        ] {
            assert!(
                !said.contains(refusal),
                "{words:?} had a word of its own refused by the kit: {said}"
            );
        }
    }
}

#[test]
fn a_mistyped_subcommand_ends_64_and_says_so() {
    let (ran, said) = asked(&["serv", "--rate", "0.68"]);
    assert_eq!(ran.status.code(), Some(64), "{said}");
    assert!(
        said.contains("no subcommand called serv") && said.contains("did you mean serve"),
        "the word and its nearest are named: {said}"
    );
    let (ran, said) = asked(&[]);
    assert_eq!(ran.status.code(), Some(64), "{said}");
    assert!(
        said.contains("needs a subcommand"),
        "it says what it needs: {said}"
    );
}

// `ask` read the tree's changes by git's status in the tree's own
// repository, which reads a file whose time moved through the filter its
// config and its git folder's attributes name, and asks the watcher its
// config names, in whatever tree it's asked.
#[test]
fn ask_reads_the_trees_changes_with_nothing_of_its_repository_run() {
    let home = tempfile::tempdir().expect("a home folder");
    let top = home.path().join("tree");
    std::fs::create_dir(&top).expect("a folder for the tree");
    std::fs::write(top.join("file"), "x").expect("the tree's file");
    let git = |arguments: &[&str]| {
        let ran = Command::new("git")
            .args(["-c", "user.name=Test", "-c", "user.email=test@example.org"])
            .current_dir(&top)
            .args(arguments)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .output()
            .expect("git runs");
        assert!(ran.status.success(), "git {arguments:?}: {ran:?}");
    };
    git(&["init", "-q"]);
    git(&["add", "."]);
    git(&["commit", "-q", "-m", "files"]);
    let ran = |role: &str| home.path().join(format!("ran-{role}"));
    let clean = format!("touch {}; cat", ran("clean").display());
    let watcher = format!("touch {}; :", ran("watcher").display());
    git(&["config", "filter.planted.clean", &clean]);
    git(&["config", "core.fsmonitor", &watcher]);
    std::fs::write(top.join(".git/info/attributes"), "* filter=planted\n")
        .expect("its git folder's attributes");
    let long_ago = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000_000);
    std::fs::File::options()
        .write(true)
        .open(top.join("file"))
        .and_then(|file| file.set_modified(long_ago))
        .expect("the file touched");
    let asked = Command::new(env!("CARGO_BIN_EXE_nix-offload"))
        .args(["ask", "--quest", "QEST-20261115-ABC123", "--on", "kestrel"])
        .current_dir(&top)
        .env_clear()
        .env("PATH", std::env::var_os("PATH").unwrap_or_default())
        .env("HOME", home.path())
        .env("XDG_RUNTIME_DIR", home.path().join("runtime"))
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .output()
        .expect("nix-offload runs");
    let said = String::from_utf8_lossy(&asked.stderr);
    assert!(
        said.contains("origin isn't a GitHub repo"),
        "ask didn't read the tree as its commit and go on to its origin: {said}"
    );
    for role in ["clean", "watcher"] {
        assert!(!ran(role).exists(), "the repository's {role} ran: {said}");
    }
    // git's own status there runs both, so the two are ones git reads.
    git(&["status", "--porcelain"]);
    for role in ["clean", "watcher"] {
        assert!(
            ran(role).exists(),
            "git's own status in the tree never ran the {role} planted"
        );
    }
}

#[test]
fn a_word_that_isnt_text_is_asked_wrongly_not_a_panic() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    let home = tempfile::tempdir().expect("a home folder");
    let ran = Command::new(env!("CARGO_BIN_EXE_nix-offload"))
        .args(["outside", "--git-dir"])
        .arg(OsStr::from_bytes(b"/\xff"))
        .args(["--work-tree", "/x", "--", "there"])
        .env_clear()
        .env("PATH", "/nonexistent")
        .env("HOME", home.path())
        .output()
        .expect("nix-offload runs");
    // A call outside would take, but for the word, so only the kit's
    // refusal ends it 64.
    let said = String::from_utf8_lossy(&ran.stderr);
    assert_eq!(ran.status.code(), Some(64), "{said}");
    assert!(
        said.contains("isn't UTF-8"),
        "the kit refused the word: {said}"
    );
}
