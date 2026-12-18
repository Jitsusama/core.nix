//! The run as a command: its turn, a session going first, a base wrongly
//! asked, the system compared, options refused, help, and keeping main.

use std::fs;
use std::process::{Command, Output};
use std::time::Duration;

use super::{BASE, KEEPING, StandIn, WORKING, text};

mod sessions;

#[test]
fn a_run_evaluating_here_waits_its_turn_while_another_holds_it() {
    let stand_in = StandIn::new("turns");
    stand_in.checks("base", BASE);
    let lock = stand_in.path("cache/changed-checks/evaluating-here.lock");
    fs::create_dir_all(lock.parent().expect("its folder")).expect("made");
    let held = fs::File::create(&lock).expect("the lock");
    held.lock().expect("held");

    let mut running = stand_in.started(&["--system", "x86_64-linux", "--keep-base", "--here"], &[]);
    let mut said = std::io::BufReader::new(running.stderr.take().expect("its stderr"));
    let mut line = String::new();
    while !line.contains("another run evaluates on this machine, so this waits its turn") {
        line.clear();
        let read = std::io::BufRead::read_line(&mut said, &mut line).expect("read");
        assert_ne!(read, 0, "it ended without waiting its turn");
    }
    let kept = stand_in.path("cache/changed-checks/0123456789abcdef0123-x86_64-linux.json");
    assert!(!kept.exists(), "nothing is evaluated while it waits");
    drop(held);

    let ran = running.wait_with_output().expect("it runs");
    let rest = std::io::read_to_string(said).expect("read");
    assert!(ran.status.success(), "{rest}");
    assert!(kept.exists(), "kept once its turn came: {rest}");
}

#[test]
fn a_keep_on_a_builder_waits_for_another_keeping_the_same_base() {
    // Two keeps of one base trace into the same files, and one took
    // another's trace on 13 November: a keep cut off by a reboot ran on
    // through its grace while the next keep of that base began beside it.
    let stand_in = StandIn::new("keeps-one-at-a-time");
    stand_in.checks("base", BASE);
    let lock = stand_in.path("cache/changed-checks/0123456789abcdef0123-x86_64-linux.keeping.lock");
    fs::create_dir_all(lock.parent().expect("its folder")).expect("made");
    let held = fs::File::create(&lock).expect("the lock");
    held.lock().expect("held");

    let mut running = stand_in.started(&KEEPING, &[("CHANGED_CHECKS_HERE", "1")]);
    let mut said = std::io::BufReader::new(running.stderr.take().expect("its stderr"));
    let mut line = String::new();
    while !line.contains("another keep of 0123456789ab runs here, so this waits for it") {
        line.clear();
        let read = std::io::BufRead::read_line(&mut said, &mut line).expect("read");
        assert_ne!(read, 0, "it ended without waiting for the other keep");
    }
    let kept = stand_in.path("cache/changed-checks/0123456789abcdef0123-x86_64-linux.json");
    assert!(!kept.exists(), "nothing is kept while the other keeps it");
    drop(held);

    let ran = running.wait_with_output().expect("it runs");
    let rest = std::io::read_to_string(said).expect("read");
    assert!(ran.status.success(), "{rest}");
    assert!(kept.exists(), "kept once the other let go: {rest}");
}

#[test]
fn keeping_a_base_elsewhere_never_asks_for_a_builder_nor_goes_where_it_must() {
    let stand_in = StandIn::elsewhere("keeps-elsewhere");
    stand_in.checks("base", BASE);
    fs::create_dir_all(stand_in.path("repo")).expect("the repository");
    fs::write(stand_in.path("clean"), "").expect("written");
    let keeping = ["--system", "x86_64-linux", "--keep-base"];

    // A nix-offload that can't be told never to ask isn't sent the keep,
    // and it isn't evaluated here instead.
    let ran = stand_in.run(&keeping);
    assert_eq!(ran.status.code(), Some(75), "{}", text(&ran.stderr));
    let said = text(&ran.stderr);
    assert!(said.contains("so it's left unkept"), "{said}");
    assert!(said.contains("--here keeps it on this machine"), "{said}");
    assert!(!stand_in.path("changed").exists(), "it wasn't sent");
    let kept = stand_in.path("cache/changed-checks/0123456789abcdef0123-x86_64-linux.json");
    assert!(!kept.exists(), "nor kept here");

    fs::write(stand_in.path("takes-never-ask"), "").expect("written");
    let ran = stand_in.run(&keeping);
    assert!(ran.status.success(), "{}", text(&ran.stderr));
    let sent = fs::read_to_string(stand_in.path("changed")).expect("it was sent");
    assert!(
        sent.ends_with("there\n--never-ask\n--changed\n--system\nx86_64-linux\n--keep-base\n"),
        "{sent}"
    );
}

#[test]
fn a_session_asking_to_go_first_waits_its_turn_and_says_so() {
    let stand_in = StandIn::elsewhere("first");
    fs::create_dir_all(stand_in.path("repo")).expect("the repository");
    fs::write(stand_in.path("takes-first"), "").expect("written");
    fs::write(stand_in.path("clean"), "").expect("written");

    // A test runs outside the net's unit, as any session does.
    let ran = stand_in.run(&["--system", "x86_64-linux", "--name-only", "--first"]);
    assert!(ran.status.success(), "{}", text(&ran.stderr));
    assert!(
        text(&ran.stderr).contains("--first is the net's alone, so this run waits its turn"),
        "{}",
        text(&ran.stderr)
    );
    let sent = fs::read_to_string(stand_in.path("changed")).expect("it was sent");
    assert!(
        sent.ends_with("there\n--changed\n--system\nx86_64-linux\n--name-only\n"),
        "neither nix-offload nor the far side is told to go first: {sent}"
    );
}

#[test]
fn a_base_sharing_no_history_is_refused_as_asked_wrongly() {
    let stand_in = StandIn::new("unrelated");

    let ran = stand_in.run(&["--base", "elsewhere", "--system", "x86_64-linux"]);

    assert_eq!(ran.status.code(), Some(64));
    assert!(
        text(&ran.stderr).contains("elsewhere shares no history with HEAD"),
        "the refusal didn't say the base shares no history: {}",
        text(&ran.stderr)
    );
}

#[test]
fn unnamed_the_system_compared_is_the_one_with_the_most_checks() {
    // A run on a Mac compared its own checks and passed over the checks
    // about checks a repository held on Linux alone, as #1373 did.
    let stand_in = StandIn::new("busiest");
    stand_in.checks("base", BASE);
    stand_in.checks("working", WORKING);
    fs::write(
        stand_in.path("systems.json"),
        r#"{"aarch64-darwin": 9, "x86_64-linux": 4}"#,
    )
    .expect("written");

    let ran = stand_in.run(&["--name-only"]);

    assert!(ran.status.success(), "{}", text(&ran.stderr));
    assert!(
        text(&ran.stderr).contains("comparing aarch64-darwin's checks"),
        "{}",
        text(&ran.stderr)
    );
}

// Only a gate, a run that builds with the VM tests left aside, has a
// writer who can start them while it goes: the net's naming and a run
// that builds them whole say nothing of asking for their names.
#[test]
fn only_a_gate_says_where_the_vm_tests_names_are_had_while_it_runs() {
    let asking = "`merge-net needs --touched` names at once, with no evaluation";
    for (label, arguments, said) in [
        ("early-unasked", &["--system", "x86_64-linux"][..], true),
        (
            "early-gate",
            &["--system", "x86_64-linux", "--build", "--no-vm"][..],
            true,
        ),
        (
            "early-naming",
            &["--system", "x86_64-linux", "--name-only"][..],
            false,
        ),
        (
            "early-whole",
            &["--system", "x86_64-linux", "--build"][..],
            false,
        ),
    ] {
        let stand_in = StandIn::new(label);
        stand_in.checks("base", BASE);
        stand_in.checks("working", WORKING);

        let ran = stand_in.run(arguments);

        assert!(ran.status.success(), "{arguments:?}: {}", text(&ran.stderr));
        let heard = text(&ran.stderr);
        assert_eq!(
            heard.contains(asking),
            said,
            "{arguments:?} said, or left unsaid, where the VM tests' names are had: {heard}"
        );
        let first = heard.find("comparing x86_64-linux's checks");
        assert!(
            !said || first < heard.find(asking),
            "{arguments:?} said it ahead of the run's own first line: {heard}"
        );
        // A machine's own merge-net may be too old to take the option.
        assert_eq!(
            heard.contains("`nix run .#merge-net -- needs --touched` asks the tree's own"),
            said,
            "{arguments:?} named, or left unnamed, the tree's own merge-net: {heard}"
        );
    }
}

#[test]
fn an_option_it_doesnt_take_is_refused_naming_the_nearest() {
    let stand_in = StandIn::new("misused");

    let ran = stand_in.run(&["--bild"]);

    assert_eq!(ran.status.code(), Some(64), "{}", text(&ran.stderr));
    assert!(
        text(&ran.stderr).contains("changed-checks takes no --bild")
            && text(&ran.stderr).contains("did you mean --build?"),
        "it didn't name the option it meant: {}",
        text(&ran.stderr)
    );

    let ran = stand_in.run(&["keep-mian"]);

    assert_eq!(ran.status.code(), Some(64), "{}", text(&ran.stderr));
    assert!(
        text(&ran.stderr).contains("did you mean keep-main?"),
        "it didn't name the command it meant: {}",
        text(&ran.stderr)
    );

    let ran = stand_in.run(&["--build", "--name-only"]);

    assert_eq!(ran.status.code(), Some(64));
    assert!(
        text(&ran.stderr).contains("--build and --name-only"),
        "{}",
        text(&ran.stderr)
    );
}

#[test]
fn each_form_answers_its_own_help_and_starts_nothing() {
    let stand_in = StandIn::new("helped");

    let ran = stand_in.run(&["--help"]);

    assert_eq!(ran.status.code(), Some(0), "{}", text(&ran.stderr));
    for word in ["--name-only", "keep-main"] {
        assert!(
            text(&ran.stdout).contains(word),
            "its help leaves out {word}: {}",
            text(&ran.stdout)
        );
    }

    // The codes it ends with are a script's to read, so they're in the
    // help a script asks for and not the one a person does.
    let ran = stand_in.run(&["--help", "--json"]);

    assert_eq!(ran.status.code(), Some(0), "{}", text(&ran.stderr));
    assert!(
        text(&ran.stdout).contains("75"),
        "its help leaves out 75: {}",
        text(&ran.stdout)
    );

    let ran = stand_in.run(&["keep-main", "--help"]);

    assert_eq!(ran.status.code(), Some(0), "{}", text(&ran.stderr));
    assert!(
        text(&ran.stdout).starts_with("Usage:  changed-checks keep-main")
            && text(&ran.stdout).contains("--follow PATH"),
        "keep-main's help isn't its own: {}",
        text(&ran.stdout)
    );
    assert!(
        !text(&ran.stderr).contains("keeping each head"),
        "asking keep-main's help started the keeper: {}",
        text(&ran.stderr)
    );
}

#[test]
fn keeping_main_ends_before_its_next_look_once_another_build_is_installed() {
    // On 14 November each of the 5 switches that restarted the keeper did
    // so mid-keep, and at 14:47 one threw away 9 minutes of a keep.
    let stand_in = StandIn::new("followed");
    let ran = keeping_main_superseded(&stand_in, &["keep-main", "--follow"]);
    assert_eq!(ran.status.code(), Some(0), "{}", text(&ran.stderr));
    assert!(
        text(&ran.stderr).contains("another changed-checks is installed, so this one ends"),
        "it didn't say why it ended: {}",
        text(&ran.stderr)
    );
}

#[test]
fn the_keeper_tells_the_git_it_starts_its_own_clones_git_folder() {
    // A `commondir` file planted in the keeper's clone sends git to
    // another folder's config and hooks, unless git is told the clone's
    // own git folder, which the keeper says for all it starts.
    use std::os::unix::fs::PermissionsExt;
    let stand_in = StandIn::new("keeper-common");
    // Git that writes down what it was asked first and where it was told
    // a repository's shared files are, and says nothing of main's head.
    let git = stand_in.path("bin/git");
    let script = "#!/bin/sh\necho \"$1 ${GIT_COMMON_DIR-untold}\" >>\"$STAND_IN/told\"\n";
    {
        let _starting = super::starting();
        fs::write(&git, script).expect("a stand-in");
        fs::set_permissions(&git, fs::Permissions::from_mode(0o755)).expect("it runs");
    }
    let mut keeper = stand_in.started(&["keep-main"], &[]);
    // What git wrote down, once it has a whole line, for as long as a
    // keeper on a busy machine may take to ask: one that asks git
    // nothing, or ends, fails the case rather than holding it.
    let timed = test_pace::Timed::start();
    let told = loop {
        let told = fs::read_to_string(stand_in.path("told")).unwrap_or_default();
        let ended = keeper.try_wait().expect("the keeper says whether it ended");
        if told.ends_with('\n') || ended.is_some() || !timed.within(Duration::from_secs(10)) {
            break told;
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    let _ = keeper.kill();
    let _ = keeper.wait();
    assert_eq!(
        told.lines().next(),
        Some(
            format!(
                "ls-remote {}",
                stand_in.path("state/changed-checks/main/.git").display()
            )
            .as_str()
        ),
        "the keeper's git isn't told the git folder of the keeper's own clone, so a \
         commondir planted there sends it to another folder's config and hooks"
    );
}

/// What keep-main did, asked with `words` ending in `--follow`, when the
/// installed program it follows is another build than itself, with no
/// repository to fetch from and no builder to keep on.
fn keeping_main_superseded(stand_in: &StandIn, words: &[&str]) -> Output {
    let installed = stand_in.path("installed");
    fs::write(&installed, "").expect("written");
    Command::new(env!("CARGO_BIN_EXE_changed-checks"))
        .args(words)
        .arg(&installed)
        .env(
            "CHANGED_CHECKS_REPOSITORY",
            stand_in.path("no-such-repository"),
        )
        .env("XDG_STATE_HOME", stand_in.path("state"))
        .env("NIX_OFFLOAD_DIR", stand_in.path("offload"))
        .output()
        .expect("changed-checks runs")
}

#[test]
fn a_run_a_machine_that_builds_for_itself_turned_away_isnt_told_to_run_here() {
    // #8091's second round, F42 and F63: on a machine that builds for
    // itself, nix-offload runs the run there in one of four turns and
    // turns the fifth away, saying where to take it. This then said that
    // no builder took the run and that --here runs it on this machine,
    // which would have run it there beside the four.
    let stand_in = StandIn::elsewhere("turned-away");
    fs::create_dir_all(stand_in.path("repo")).expect("the repository");
    fs::write(stand_in.path("clean"), "").expect("written");
    fs::write(stand_in.path("takes-builds-itself"), "").expect("written");
    fs::write(stand_in.path("changed-exit"), "75").expect("written");
    let ran = stand_in.run(&["--system", "x86_64-linux"]);
    let said = text(&ran.stderr);
    assert_eq!(ran.status.code(), Some(75), "{said}");
    assert!(
        stand_in.path("changed").exists(),
        "it wasn't offered: {said}"
    );
    assert!(
        said.contains("this machine builds for itself and turned the run away")
            && said.contains("take it where nix-offload said"),
        "a run turned away didn't say so, or where its way on is said: {said}"
    );
    assert!(
        !said.contains("--here runs it") && !said.contains("no builder took the run"),
        "a run turned away was told to run here, or that a builder was asked: {said}"
    );
    assert_eq!(text(&ran.stdout), "", "nothing was evaluated here");
}

#[test]
fn nothing_of_a_run_is_evaluated_on_a_machine_that_holds_sessions() {
    // On 18 December two runs evaluated at once on a machine holding 74
    // sessions, which read a load of 99.5. nix-offload turns away what
    // it's sent on such a machine, and this must not evaluate beside the
    // sessions for `--here`, nor tell a run turned away that it would.
    let stand_in = StandIn::elsewhere("holds-sessions");
    stand_in.checks("base", BASE);
    stand_in.checks("working", WORKING);
    fs::create_dir_all(stand_in.path("repo")).expect("the repository");
    let here = ["--system", "x86_64-linux", "--here"];
    let ran = stand_in.run(&here);
    assert!(
        text(&ran.stdout).contains("changed  a"),
        "a run asked to run here wasn't evaluated on a machine that holds none: {}",
        text(&ran.stderr)
    );
    fs::write(stand_in.path("takes-holds-sessions"), "").expect("written");
    let unrun = |arguments: &[&str], code: i32, parts: &[&str]| {
        let ran = stand_in.run(arguments);
        let said = text(&ran.stderr);
        assert_eq!(ran.status.code(), Some(code), "{arguments:?}: {said}");
        for part in parts {
            assert!(
                said.contains(part),
                "{arguments:?} didn't say {part:?}: {said}"
            );
        }
        assert!(
            !said.contains("--here runs it") && !said.contains("runs it here in its turn"),
            "{arguments:?} was told it runs on a machine that holds sessions: {said}"
        );
        assert_eq!(text(&ran.stdout), "", "{arguments:?} was evaluated here");
    };

    // The far side's own run is evaluated where it was sent, and asks
    // nothing of the machine.
    let sent_here = stand_in.run_told(&here[..2], &[("CHANGED_CHECKS_HERE", "1")]);
    assert!(
        text(&sent_here.stdout).contains("changed  a"),
        "the far side's own run wasn't evaluated where it was sent: {}",
        text(&sent_here.stderr)
    );

    // Asked to run here, it is refused, and told how it's sent instead.
    let refused = [
        "this machine holds sessions, so --here evaluates nothing on it",
        "leave --here out, and nix-offload says where the run goes",
    ];
    unrun(&here, 77, &refused);
    assert!(
        !stand_in.path("changed").exists(),
        "a run asked to run here was sent"
    );

    // One that isn't sent, its edits in no commit, isn't told to run here.
    let unsent = [
        "uncommitted changes aren't sent",
        "the run went nowhere else and this machine holds sessions",
        "ask again, without --here",
    ];
    unrun(&here[..2], 75, &unsent);
    // Nor is one whose base origin's main doesn't hold, or one this
    // machine's nix-offload doesn't take: each way of going unsent says
    // so for itself.
    let unheld = [
        "origin's main doesn't hold",
        "the run went nowhere else and this machine holds sessions",
        "ask again, without --here",
    ];
    unrun(
        &["--base", "unpushed", "--system", "x86_64-linux"],
        75,
        &unheld,
    );
    fs::remove_file(stand_in.path("takes-changed")).expect("taken away");
    let untaking = [
        "this machine's nix-offload doesn't take the run",
        "the run went nowhere else and this machine holds sessions",
        "ask again, without --here",
    ];
    unrun(&here[..2], 75, &untaking);
    fs::write(stand_in.path("takes-changed"), "").expect("written");

    // On a machine that sends its runs away, one sent is told so, and
    // not what a machine that builds for itself says of turning it away.
    fs::write(stand_in.path("clean"), "").expect("written");
    let sent = ["sending the run elsewhere; this machine holds sessions, so --here evaluates"];
    unrun(&here[..2], 0, &sent);
    // One no builder took there isn't told to run here either, nor to
    // ask again, which meets the same absent builder: it has nothing of
    // its own to put right, and nix-offload has said where it goes.
    fs::write(stand_in.path("changed-exit"), "75").expect("written");
    let untaken = [
        "no builder took the run",
        "the run went nowhere else and this machine holds sessions",
        "take it where nix-offload said",
    ];
    unrun(&here[..2], 75, &untaken);

    // One nix-offload turns away there says whose word says where it goes.
    // The runs above were sent too, so what they left is cleared for
    // this one to show it was offered.
    fs::remove_file(stand_in.path("changed")).expect("cleared");
    fs::write(stand_in.path("takes-builds-itself"), "").expect("written");
    let turned_away = [
        "so none of the run is evaluated here and nix-offload says where it goes",
        "this machine holds sessions and turned the run away",
        "take it where nix-offload said",
    ];
    unrun(&here[..2], 75, &turned_away);
    assert!(stand_in.path("changed").exists(), "it wasn't offered");
}

#[test]
fn only_a_base_kept_ahead_asks_to_wait_for_its_turn_where_it_runs() {
    // #8091's second round, F64: main's keeper has no session to take its
    // run elsewhere, so with four runs held on a machine that builds for
    // itself it was turned away each minute and main's base went unkept.
    let stand_in = StandIn::elsewhere("keeper-waits");
    stand_in.checks("base", BASE);
    fs::create_dir_all(stand_in.path("repo")).expect("the repository");
    fs::write(stand_in.path("clean"), "").expect("written");
    fs::write(stand_in.path("takes-never-ask"), "").expect("written");
    let waits = || fs::read_to_string(stand_in.path("changed-waits")).expect("it was sent");
    let ran = stand_in.run(&["--system", "x86_64-linux", "--keep-base"]);
    assert!(ran.status.success(), "{}", text(&ran.stderr));
    assert_eq!(waits(), "1\n", "a base kept ahead didn't ask to wait");
    let ran = stand_in.run(&["--system", "x86_64-linux"]);
    assert!(ran.status.success(), "{}", text(&ran.stderr));
    assert_eq!(
        waits(),
        "unset\n",
        "a session's run asked to wait for its turn"
    );
}

#[test]
fn a_run_that_builds_where_the_machine_builds_for_itself_waits_behind_the_kept() {
    // 8 December: a gate that met four held turns on a machine that
    // builds for itself ended 75, and the script that asked for it read
    // no words, so each was asked again by hand. A run that builds asks
    // to wait behind the kept; one that only names what it would build
    // doesn't, since needs and the net's comparison read it in a minute.
    let stand_in = StandIn::elsewhere("gate-waits");
    stand_in.checks("base", BASE);
    fs::create_dir_all(stand_in.path("repo")).expect("the repository");
    fs::write(stand_in.path("clean"), "").expect("written");
    fs::write(stand_in.path("takes-builds-itself"), "").expect("written");
    let waits = || fs::read_to_string(stand_in.path("changed-waits")).expect("it was sent");
    // Council 000046, F5: an older nix-offload reads the value as not
    // waiting, so beside one the run was told it waits and was turned
    // away. It is asked only of one that says it takes it.
    let ran = stand_in.run(&["--system", "x86_64-linux"]);
    let said = text(&ran.stderr);
    assert!(ran.status.success(), "{said}");
    assert_eq!(
        waits(),
        "unset\n",
        "a run asked to wait behind of a nix-offload that doesn't say it takes that"
    );
    assert!(
        !said.contains("which it waits for"),
        "a run an older nix-offload turns away was told it waits: {said}"
    );
    fs::write(stand_in.path("takes-waits-behind"), "").expect("written");
    let ran = stand_in.run(&["--system", "x86_64-linux"]);
    let said = text(&ran.stderr);
    assert!(ran.status.success(), "{said}");
    assert_eq!(waits(), "after\n", "a run that builds didn't ask to wait");
    assert!(
        said.contains("which it waits for where every turn is held")
            && said.contains("NIX_OFFLOAD_WAITS_HERE=0 has it turned away"),
        "a run that waits wasn't told so, or how to decline: {said}"
    );
    let ran = stand_in.run(&["--system", "x86_64-linux", "--name-only"]);
    let said = text(&ran.stderr);
    assert!(ran.status.success(), "{said}");
    assert_eq!(
        waits(),
        "unset\n",
        "a run that builds nothing asked to wait"
    );
    assert!(
        !said.contains("which it waits for"),
        "a run that builds nothing was told it waits: {said}"
    );
    fs::remove_file(stand_in.path("takes-builds-itself")).expect("removed");
    let ran = stand_in.run(&["--system", "x86_64-linux"]);
    assert!(ran.status.success(), "{}", text(&ran.stderr));
    assert_eq!(
        waits(),
        "unset\n",
        "a run sent to a lent builder asked to wait"
    );
}

#[test]
fn a_word_about_waiting_reaches_only_a_run_it_can_mean_something_to() {
    // Council 000046, F20: a gate's own value reaches what the gate
    // starts, and a run among those that builds nothing waited an hour
    // behind for it. Council 000053. F1: a session that set 0, as a
    // waiting gate's line tells one to, had `merge-net needs` turned
    // away for a gate's mark with a turn free. F2: set to no word, a
    // gate was sent with no wait and took a free turn ahead of every
    // gate waiting behind. F3: a wait behind that was inherited was said
    // of a nix-offload that turns such a run away. So a run that builds
    // nothing carries no word, a base kept ahead its own whatever was
    // set, and no run the variable set to nothing.
    let stand_in = StandIn::elsewhere("asker-set");
    stand_in.checks("base", BASE);
    fs::create_dir_all(stand_in.path("repo")).expect("the repository");
    fs::write(stand_in.path("clean"), "").expect("written");
    fs::write(stand_in.path("takes-never-ask"), "").expect("written");
    let dropped = std::cell::Cell::new(false);
    let told = |more: &[&str], value: &str| {
        let words = [&["--system", "x86_64-linux"], more].concat();
        // Council 000059, F5: what an earlier run was sent is taken away,
        // so a run that was never sent can't pass on that one's word.
        fs::write(stand_in.path("changed-waits"), "not sent\n").expect("written");
        let ran = stand_in.run_told(&words, &[("NIX_OFFLOAD_WAITS_HERE", value)]);
        let said = text(&ran.stderr);
        assert!(ran.status.success(), "{value:?} {more:?}: {said}");
        dropped.set(said.contains("isn't passed on"));
        let sent = fs::read_to_string(stand_in.path("changed-waits")).expect("it was sent");
        (sent, said.contains("which it waits for"))
    };
    let lent = ((told(&["--name-only"], "1"), dropped.get()), told(&[], "1"));
    assert_eq!(
        lent,
        (
            (("unset\n".to_owned(), false), false),
            ("1\n".to_owned(), false)
        ),
        "sent to a lent builder, a run was told of a wait here its asker's `1` never meant"
    );
    fs::write(stand_in.path("takes-builds-itself"), "").expect("written");
    assert_eq!(
        (told(&[], "after"), told(&[], ""), told(&[], "1")),
        (
            ("after\n".to_owned(), false),
            ("unset\n".to_owned(), false),
            ("1\n".to_owned(), true)
        ),
        "beside a nix-offload that turns such a run away, one given a wait behind lost \
         it or was told it waits, one given no word was sent the variable, or one whose \
         asker has it wait with the kept wasn't told it waits"
    );
    fs::write(stand_in.path("takes-waits-behind"), "").expect("written");
    for (value, built) in [
        ("after", ("after\n", true)),
        ("0", ("0\n", false)),
        ("", ("after\n", true)),
        ("no", ("no\n", false)),
        ("1", ("1\n", true)),
    ] {
        assert_eq!(
            (told(&[], value), dropped.get()),
            ((built.0.to_owned(), built.1), false),
            "{value:?}: a run that builds was sent another word than its asker's, where \
             the asker set one, was told wrongly whether it waits for a turn, or was told \
             its word isn't passed on"
        );
        assert_eq!(
            (told(&["--name-only"], value), dropped.get()),
            (("unset\n".to_owned(), false), value == "1"),
            "{value:?}: a run that builds nothing was sent the variable, for a wait it \
             never makes, was told it waits, or wasn't told alone where its asker's \
             word to wait was dropped"
        );
        assert_eq!(
            (told(&["--keep-base"], value), dropped.get()),
            (("1\n".to_owned(), false), false),
            "{value:?}: a base kept ahead didn't ask to wait with the kept, whatever its \
             asker set, or was told it waits or that its word isn't passed on"
        );
    }
}

#[test]
fn keeping_main_here_is_asked_for_in_its_help_and_ends_as_it_does_elsewhere() {
    // On 5 December a machine that builds for itself kept no head of main,
    // since keep-main kept only where runs are sent and it lends no builder.
    let stand_in = StandIn::new("followed-here");

    let ran = stand_in.run(&["keep-main", "--help"]);

    assert_eq!(ran.status.code(), Some(0), "{}", text(&ran.stderr));
    assert!(
        text(&ran.stdout).contains("--here"),
        "keep-main's help leaves out --here: {}",
        text(&ran.stdout)
    );

    let ran = keeping_main_superseded(&stand_in, &["keep-main", "--here", "--follow"]);

    assert_eq!(ran.status.code(), Some(0), "{}", text(&ran.stderr));
    assert!(
        text(&ran.stderr).contains("main on this machine once it has stood")
            && text(&ran.stderr).contains("another changed-checks is installed, so this one ends"),
        "it didn't say where it keeps, or why it ended: {}",
        text(&ran.stderr)
    );

    // #8185's second round, F28: a mistyped option is refused by the
    // options every level lists, so only a word or another level's option
    // reaches what keep-main takes; and F27, `--follow --here`.
    for words in [
        &["keep-main", "--build"][..],
        &["keep-main", "--follow", "--here"],
    ] {
        let ran = stand_in.run(words);

        assert_eq!(ran.status.code(), Some(64), "{}", text(&ran.stderr));
        assert!(
            text(&ran.stderr).contains("keep-main takes only --follow PATH and --here"),
            "{words:?} isn't refused by what keep-main takes: {}",
            text(&ran.stderr)
        );
    }

    let ran = stand_in.run(&["keep-main", "--here", "--follow"]);

    assert_eq!(ran.status.code(), Some(64), "{}", text(&ran.stderr));
    assert!(
        text(&ran.stderr).contains("keep-main takes only --follow PATH and --here"),
        "--follow naming no program isn't refused by what keep-main takes: {}",
        text(&ran.stderr)
    );
}
