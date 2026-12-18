//! `mycelium ssh --from NAME`, run as a machine's pinned link key runs it:
//! what SSH says the key's client asked comes in `SSH_ORIGINAL_COMMAND`.

use std::process::{Command, Output};

/// Runs `mycelium --realm work ssh --from kestrel` with mycelium's
/// folder and runtime folder in `dir`, as SSH runs it for a client asking
/// `asked`.
fn asking(dir: &std::path::Path, asked: &str) -> Output {
    Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .args(["--realm", "work", "ssh", "--from", "kestrel", "--state"])
        .arg(dir)
        .env("SSH_ORIGINAL_COMMAND", asked)
        .env("XDG_RUNTIME_DIR", dir)
        // Council 000176 (F2, F6, F16): a line that says nothing of a
        // way, whatever the session running the tests was left.
        .env_remove("MYCELIUM_FROM_A_WAY")
        // Round council-20261206T214342956-000066 (F18): the node's
        // socket is looked for under this one first, so a login that
        // sets it would have a test here ask that login's own node.
        .env_remove("AGENTS_RUNTIME_DIR")
        .output()
        .expect("mycelium runs")
}

#[test]
fn the_acts_a_pinned_key_reaches_are_listed_a_line_each() {
    let listed = Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .args(["--realm", "work", "ssh", "--acts"])
        .output()
        .expect("mycelium runs");
    let said = String::from_utf8_lossy(&listed.stdout);

    assert!(listed.status.success(), "it lists: {listed:?}");
    let lines: Vec<&str> = said.lines().collect();
    assert_eq!(
        lines[..6],
        [
            "ask link",
            "ask attach",
            "ask attach-hosted",
            "ask attach-on",
            "ask bulk",
            "ask attach-back"
        ],
        "the asks first: {said}"
    );
    assert_eq!(
        lines[6..9],
        ["bulk part", "bulk chunk", "bulk fetch"],
        "then what a key says on a bulk stream: {said}"
    );
    assert!(
        lines.contains(&"frame Run") && lines.contains(&"share Piece"),
        "then the frames and the words of a share: {said}"
    );
}

#[test]
fn the_acts_are_listed_with_no_realm_said() {
    // As a node asks a build it is asked to take: by its program alone,
    // where the node was given its realm by flag and its environment
    // names none.
    let listed = Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .args(["ssh", "--acts"])
        .env_clear()
        .output()
        .expect("mycelium runs");
    let said = String::from_utf8_lossy(&listed.stdout);

    assert!(
        listed.status.success(),
        "the acts are the build's and no realm's, so it lists: {listed:?}"
    );
    assert!(
        said.lines().any(|act| act == "frame Take"),
        "the take among them, as a node taking this build looks for: {said}"
    );
}

#[test]
fn a_key_asking_anything_but_a_link_or_an_attach_is_refused_and_kept() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let refused = asking(dir.path(), "sh -c id");
    assert!(!refused.status.success(), "it is refused");
    assert_eq!(
        String::from_utf8_lossy(&refused.stderr),
        "mycelium: \"sh -c id\" isn't a link, an attach or a bulk stream, all a link key may \
         ask\n",
        "saying why, to the one who asked"
    );
    let kept = std::fs::read_to_string(dir.path().join("refused-keys.jsonl"))
        .expect("the refusal is kept");
    let line: serde_json::Value = serde_json::from_str(kept.trim()).expect("a JSON line");
    assert_eq!(
        (&line["from"], &line["asked"]),
        (
            &serde_json::json!("kestrel"),
            &serde_json::json!("sh -c id")
        ),
        "whose key asked what: {kept}"
    );
}

// The security seat's row of 10 December 2026 and the owner's order
// on it: a key's ask is any bytes it likes, and it was kept as given,
// so whoever printed the line kept ran its controls.
#[test]
fn what_a_key_asked_is_kept_with_its_controls_escaped() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let refused = asking(dir.path(), "sh -c \u{1b}[2Jid");
    assert!(!refused.status.success(), "it is refused");
    let kept = std::fs::read_to_string(dir.path().join("refused-keys.jsonl"))
        .expect("the refusal is kept");
    let line: serde_json::Value = serde_json::from_str(kept.trim()).expect("a JSON line");
    assert_eq!(
        (&line["from"], &line["asked"], &line["asked_chars"]),
        (
            &serde_json::json!("kestrel"),
            &serde_json::json!("sh -c \\u{1b}[2Jid"),
            &serde_json::json!(12)
        ),
        "whose key asked what, each control as a refusal says it: {kept}"
    );
}

#[test]
fn a_key_asking_to_attach_is_let_through_to_attach() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    for asked in [
        "mycelium --realm work attach 7bf12940",
        "mycelium --realm work holds 7bf12940 attach",
    ] {
        let attaching = asking(dir.path(), asked);
        assert_eq!(
            String::from_utf8_lossy(&attaching.stderr),
            "mycelium: nothing is held as 7bf12940; `mycelium holds` lists what is\n",
            "{asked} attaches, and nothing is held by that id"
        );
    }
    assert!(
        !dir.path().join("refused-keys.jsonl").exists(),
        "and nothing is kept as refused"
    );
}

// Round council-20261202T074457221-000004: a link key asking to attach
// a hold that had ended was told how and its last words, which are the
// login's own. WCJQSG (3 December): told nothing at all, Joel couldn't
// learn why a session on a room never lived, so it is told how and when,
// which are no words of the login's.
#[test]
fn a_key_asking_to_attach_an_ended_hold_is_told_how_but_not_its_words() {
    use std::os::unix::fs::DirBuilderExt as _;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let held = dir.path().join("mycelium").join("work.held");
    std::fs::DirBuilder::new()
        .mode(0o700)
        .recursive(true)
        .create(&held)
        .expect("the held folder");
    let ended = mycelium::hold::outcome::Outcome {
        id: "7bf12940".to_owned(),
        command: vec!["pi".to_owned()],
        since: "2026-12-01T19:00:00Z".to_owned(),
        at: "2026-12-01T19:00:01Z".to_owned(),
        code: Some(1),
        signal: None,
        tail: vec!["the login's own words".to_owned()],
        asked: false,
        typed: false,
        pid: None,
        counted: None,
    };
    mycelium::hold::outcome::write(&held, &ended).expect("how it ended is kept");
    let attaching = asking(dir.path(), "mycelium --realm work attach 7bf12940");
    assert_eq!(
        String::from_utf8_lossy(&attaching.stderr),
        "mycelium: nothing is held as 7bf12940: it exited 1 at 2026-12-01T19:00:01Z; \
         what it showed stays with this machine's login\n",
        "how and when, never its words"
    );
}

#[test]
fn a_key_pinned_to_no_realm_fails_rather_than_being_asked_wrongly() {
    // The pinned line is this machine's, not the dialler's words, and the
    // dialler passes the code on.
    for (words, said) in [
        (
            &["ssh", "--from", "kestrel"][..],
            "mycelium: say which realm, with --realm or MYCELIUM_REALM\n",
        ),
        (
            &["--realm", "no/such", "ssh", "--from", "kestrel"],
            "mycelium: \"no/such\" is not a realm: use letters, digits, - and _\n",
        ),
    ] {
        let ran = Command::new(env!("CARGO_BIN_EXE_mycelium"))
            .args(words)
            .env("SSH_ORIGINAL_COMMAND", "mycelium --realm work link")
            .env_remove("MYCELIUM_REALM")
            .env_remove("JOURNAL_STREAM")
            .output()
            .expect("mycelium runs");
        assert_eq!(ran.status.code(), Some(1), "{words:?}");
        assert_eq!(String::from_utf8_lossy(&ran.stderr), said, "{words:?}");
    }
}

#[test]
fn a_pinned_line_clap_refuses_fails_rather_than_being_asked_wrongly() {
    // A key line a newer mycelium wrote, with a word this one lacks after
    // `ssh`, is this machine's line, not the dialler's words, and the
    // dialler passes the code on; typed here, the same words are asked
    // wrongly. A line clap refuses before it reaches `ssh`, as one naming
    // no command or one with a flag this mycelium lacks before `ssh`,
    // still ends 64: a pinned line carries only `--realm` there.
    let words = ["--realm", "work", "ssh", "--from", "kestrel", "--newer"];
    let run = |original: Option<&str>| {
        let mut command = Command::new(env!("CARGO_BIN_EXE_mycelium"));
        command
            .args(words)
            .env_remove("SSH_ORIGINAL_COMMAND")
            .env_remove("JOURNAL_STREAM");
        if let Some(original) = original {
            command.env("SSH_ORIGINAL_COMMAND", original);
        }
        command.output().expect("mycelium runs")
    };
    let pinned = run(Some("mycelium --realm work link"));
    let typed = run(None);
    let said = String::from_utf8_lossy(&pinned.stderr);

    assert_eq!(pinned.status.code(), Some(1), "{said}");
    assert!(
        said.contains("unexpected argument '--newer' found"),
        "clap's refusal, said as ever: {said}"
    );
    assert_eq!(
        said,
        String::from_utf8_lossy(&typed.stderr),
        "in the same words as typed"
    );
    assert_eq!(typed.status.code(), Some(64), "typed, it is asked wrongly");

    // sshd sets the variable under any forced command, and every command
    // it starts inherits it, so only a line reaching `ssh` is a key's.
    let elsewhere = Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .args(["--realm", "work", "machines", "--newer"])
        .env("SSH_ORIGINAL_COMMAND", "tmux new -A")
        .env_remove("JOURNAL_STREAM")
        .output()
        .expect("mycelium runs");
    assert_eq!(
        elsewhere.status.code(),
        Some(64),
        "another command under a forced command is asked wrongly: {}",
        String::from_utf8_lossy(&elsewhere.stderr)
    );
}

#[test]
fn a_key_asking_for_no_host_fails_rather_than_being_asked_wrongly() {
    // The host is the client's word, not this command line's, so the
    // dialler's attach, which passes the code on, never ends 64 for it.
    let dir = tempfile::tempdir().expect("a temporary folder");
    let asked = "mycelium --realm work attach --host work-nowhere --session s1";
    let attaching = asking(dir.path(), asked);
    let refusal = String::from_utf8_lossy(&attaching.stderr);
    assert_eq!(attaching.status.code(), Some(1), "{refusal}");
    assert!(refusal.contains("is no host of realm work"), "{refusal}");
    // Kept as any refused ask is, since a key asking for no host is a key
    // asking what it may not.
    let kept = std::fs::read_to_string(dir.path().join("refused-keys.jsonl"))
        .expect("the refusal is kept");
    let line: serde_json::Value = serde_json::from_str(kept.trim()).expect("a JSON line");
    assert_eq!(
        (
            &line["asked"],
            line["why"].as_str().map(|why| why.contains("no host"))
        ),
        (&serde_json::json!(asked), Some(true)),
        "what it asked, and why it was refused: {kept}"
    );
}

/// As [`asking`], over a line of the file of keys that says, in
/// `word`, that its key was pinned from a way passed on to this
/// machine.
fn asking_from_a_way(dir: &std::path::Path, asked: &str, word: &str) -> Output {
    Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .args(["--realm", "work", "ssh", "--from", "kestrel", "--state"])
        .arg(dir)
        .env("SSH_ORIGINAL_COMMAND", asked)
        .env("MYCELIUM_FROM_A_WAY", word)
        .env("XDG_RUNTIME_DIR", dir)
        .env_remove("AGENTS_RUNTIME_DIR")
        .output()
        .expect("mycelium runs")
}

// Council 000176 (F1, F11, F17): a room joins a session held on the
// room beside it, where its maker asks through it, by asking that
// room an attach under its own link key, which the room beside holds
// from a way. So a line that says its key came from a way is
// answered an attach by a hold's id, or within a pi host, as any
// line is: refusing those would leave the person no session on a
// machine their own node can't dial.
#[test]
fn a_key_a_way_pinned_is_answered_an_attach_by_id_or_in_a_host_as_any_key_is() {
    let asks = [
        "mycelium --realm work attach 0123abcd",
        "mycelium --realm work holds 0123abcd attach",
        "mycelium --realm work attach --host work-attended --session s1",
    ];
    for word in ["1", "", "0"] {
        for asked in asks {
            let dir = tempfile::tempdir().expect("a temporary folder");
            let by_a_hand = asking(dir.path(), asked);
            let kept = || {
                std::fs::read_to_string(dir.path().join("refused-keys.jsonl")).unwrap_or_default()
            };
            let kept_by_a_hand = kept();
            let _ = std::fs::remove_file(dir.path().join("refused-keys.jsonl"));
            let by_a_way = asking_from_a_way(dir.path(), asked, word);
            assert_eq!(
                (by_a_way.status.code(), &by_a_way.stderr, &by_a_way.stdout),
                (
                    by_a_hand.status.code(),
                    &by_a_hand.stderr,
                    &by_a_hand.stdout
                ),
                "{asked}, its line saying {word:?}: answered as over a hand's line: {}",
                String::from_utf8_lossy(&by_a_way.stderr)
            );
            assert!(
                !String::from_utf8_lossy(&by_a_way.stderr).contains("from a way"),
                "{asked}, its line saying {word:?}: and nothing is said of its way"
            );
            assert_eq!(
                kept().lines().count(),
                kept_by_a_hand.lines().count(),
                "{asked}, its line saying {word:?}: nor is more kept as refused"
            );
        }
    }
}

#[test]
fn the_build_a_program_runs_as_is_said_with_no_realm_or_environment() {
    // As a link's far end asks the program its search path names.
    let asked = Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .args(mycelium::install::RUNS)
        .env_clear()
        .output()
        .expect("mycelium runs");
    let this = std::fs::canonicalize(env!("CARGO_BIN_EXE_mycelium")).expect("this program");

    assert!(asked.status.success(), "it says: {asked:?}");
    assert_eq!(
        mycelium::install::told(&asked.stdout),
        Some(this),
        "its own path, every link followed, as a far end hears it"
    );
}
