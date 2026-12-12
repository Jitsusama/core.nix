//! The daemon's path through the terminal kit, whose stdout is the shell's
//! pipe: the kit writes no byte of its own there, whether the daemon ends
//! well, fails or panics, each said on stderr alone; and how a copier's
//! refusal is said from what it said as it ended.

use super::*;

/// What the kit says once the daemon's path ends as this stand-in does.
fn ended(daemon: impl FnOnce(&str, Option<&str>) -> Result<(), Failure>) -> terminal_kit::Ending {
    let args = ["daemon", "managers.json", "words.json"]
        .map(str::to_owned)
        .to_vec();
    terminal_kit::run(
        &cli::help(),
        "0",
        &terminal_kit::Environment::of([false; 3], &[]),
        args,
        |context| command_line(context, daemon),
    )
}

#[test]
fn the_daemons_path_leaves_the_shells_pipe_to_the_daemon() {
    let well = ended(|managers, words| {
        assert_eq!(
            (managers, words),
            ("managers.json", Some("words.json")),
            "the daemon wasn't handed what was typed"
        );
        Ok(())
    });
    assert_eq!(well.exit, Exit::Done, "{}", well.stderr);
    assert_eq!(
        well.stdout, "",
        "the kit wrote to the pipe of a daemon ending well"
    );
    assert_eq!(
        well.stderr, "",
        "the kit said something of a daemon ending well"
    );

    let failed = ended(|_, _| {
        Err(Failure::new(
            Exit::Config,
            "couldn't read the password managers",
        ))
    });
    assert_eq!(failed.exit, Exit::Config, "{}", failed.stderr);
    assert_eq!(
        failed.stdout, "",
        "the kit wrote a failure to the shell's pipe"
    );
    assert!(
        failed
            .stderr
            .contains("couldn't read the password managers"),
        "the failure wasn't said on stderr: {}",
        failed.stderr
    );

    let panicked = ended(|_, _| panic!("a manager's thread was gone"));
    assert_eq!(panicked.exit, Exit::Bug, "{}", panicked.stderr);
    assert_eq!(
        panicked.stdout, "",
        "the kit wrote a panic to the shell's pipe"
    );
}

/// A stand-in copier that has said `script`'s standard error and ended,
/// as a refused copy's has by the time its reason is read.
fn copier_ended_by(script: &str) -> Child {
    let mut child = Command::new("/bin/sh")
        .args(["-c", script])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .expect("sh runs");
    child.wait().expect("the stand-in ends");
    child
}

#[test]
fn a_copier_saying_nothing_is_refused_for_the_daemons_reason() {
    let said = refused_by(copier_ended_by("exit 1"), "it never said it was ready");
    assert_eq!(said, "couldn't copy: it never said it was ready");
}

#[test]
fn a_copiers_reason_is_its_first_line_with_words() {
    let script = r"printf '\n   \n  it is past 1 MiB  \nand more\n' >&2; exit 1";
    let said = refused_by(copier_ended_by(script), "it never said it was ready");
    assert_eq!(said, "couldn't copy: it is past 1 MiB");
}

#[test]
fn a_copiers_reason_is_read_no_further_than_4_kib() {
    // 8 KiB with no line break, then a line that's never reached.
    let script = r"i=0
        while [ $i -lt 128 ]; do
          printf '%s' xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx >&2
          i=$((i + 1))
        done
        printf '\nlater\n' >&2
        exit 1";
    let said = refused_by(copier_ended_by(script), "it never said it was ready");
    assert_eq!(said, format!("couldn't copy: {}", "x".repeat(4096)));
}

/// One way an ask of a manager is lost, with what each reader is told.
struct Loss {
    lost: Lost,
    /// On his launcher, after an act of his own.
    to_him: &'static str,
    /// On the row of a secret ask he said yes to.
    on_his_row: &'static str,
    /// In a session's answer.
    to_session: &'static str,
}

/// Every way an ask of a manager is lost, with what the person reads of
/// it on his launcher and on a secret ask's row, and what a session
/// reads in its ask's answer. Some are reached only once an ask has
/// waited out its whole patience, a minute or two, so all are read
/// here, whole, beside the ones the daemon's own cases walk to.
fn every_loss() -> Vec<Loss> {
    const NO_PROGRAM: &str = "1password names no program in passwords' settings, which \
         this machine's configuration sets (jitsusama.passwords.managers); a change there \
         mends it";
    const UNSTARTABLE: &str = "1password can't be started (No such file or directory (os \
         error 2)); passwords' settings name its program, which this machine's \
         configuration sets (jitsusama.passwords.managers); a change there mends it";
    vec![
        Loss {
            lost: Lost::Unnamed,
            to_him: "no password manager is called 1password; passwords' settings name them",
            on_his_row: "no password manager is called 1password; passwords' settings name \
                 them",
            to_session: "no password manager is called 1password, and no ask adds one; tell \
                 your orchestrator, as a finding",
        },
        Loss {
            lost: Lost::NoProgram,
            to_him: NO_PROGRAM,
            on_his_row: NO_PROGRAM,
            to_session: "1password names no program in passwords' settings, and no ask \
                 gives it one; tell your orchestrator, as a finding",
        },
        Loss {
            lost: Lost::Unstartable("No such file or directory (os error 2)".to_owned()),
            to_him: UNSTARTABLE,
            on_his_row: UNSTARTABLE,
            to_session: "1password can't be started (No such file or directory (os error \
                 2)), and no ask mends it; tell your orchestrator, as a finding",
        },
        Loss {
            lost: Lost::NotRunning,
            to_him: "1password isn't running; passwords tries to start it again within a \
                 minute, so try again then",
            on_his_row: "1password isn't running, so nothing was released; the session is \
                 told to ask again once",
            to_session: "1password isn't running; passwords tries to start it again within \
                 a minute, so ask again once; if it says this again, tell your \
                 orchestrator, as a finding",
        },
        Loss {
            lost: Lost::Stopped,
            to_him: "1password stopped before it answered; passwords tries to start it \
                 again within a minute, so try again then",
            on_his_row: "1password stopped before it answered, so nothing was released; the \
                 session is told to ask again once",
            to_session: "1password stopped before it answered; passwords tries to start it \
                 again within a minute, so ask again once; if it says this again, tell \
                 your orchestrator, as a finding",
        },
        Loss {
            lost: Lost::Silent(120_000),
            to_him: "1password didn't answer within 120 s; try again",
            on_his_row: "1password didn't answer within 120 s, so nothing was released; the \
                 session is told to ask again once",
            to_session: "1password didn't answer within the 120 s this ask waits; ask again \
                 once; if it says this again, tell your orchestrator, as a finding",
        },
        Loss {
            lost: Lost::Said("the vault is locked".to_owned()),
            to_him: "the vault is locked",
            on_his_row: "1password said: the vault is locked",
            to_session: "1password said: the vault is locked",
        },
    ]
}

#[test]
fn each_loss_of_a_manager_tells_the_person_what_mends_it_and_where() {
    for loss in every_loss() {
        assert_eq!(
            loss.lost.to_him("1password"),
            loss.to_him,
            "{:?} was said to the person another way",
            loss.lost
        );
    }
}

#[test]
fn each_loss_of_a_manager_tells_his_row_what_came_of_his_yes() {
    for loss in every_loss() {
        let said = loss.lost.on_his_row("1password");
        assert_eq!(
            said, loss.on_his_row,
            "{:?} was said on his row another way",
            loss.lost
        );
        assert!(
            !said.contains("orchestrator"),
            "his row tells him what is a session's to do: {said}"
        );
    }
}

#[test]
fn each_loss_of_a_manager_tells_a_session_the_call_that_works_or_who_to_tell() {
    for loss in every_loss() {
        assert_eq!(
            loss.lost.to_session("1password"),
            loss.to_session,
            "{:?} was said to a session another way",
            loss.lost
        );
    }
}

#[test]
fn a_manager_that_never_answered_says_how_long_it_was_given_in_whole_seconds() {
    for (patience, said) in [(120_000, "120 s"), (10_000, "10 s"), (1_500, "2 s")] {
        assert_eq!(
            Lost::Silent(patience).to_him("1password"),
            format!("1password didn't answer within {said}; try again"),
            "{patience} ms of patience was said another way"
        );
    }
}
