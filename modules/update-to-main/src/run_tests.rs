//! The running of an update's programs, tested beside it so `run.rs` reads
//! as how a command is run, watched and told alone.

use super::*;

#[test]
fn a_log_past_its_most_keeps_its_last_part() {
    let folder = std::env::temp_dir().join(format!("update-to-main-log-{}", std::process::id()));
    fs::create_dir_all(&folder).unwrap();
    let log = folder.join("activation.log");
    let mut said = vec![b'a'; usize::try_from(LOG_MOST).unwrap()];
    said.extend(b"the failed switch said this");
    fs::write(&log, &said).unwrap();
    let (file, began) = locked(&log, "activating").unwrap();
    drop(file);
    let kept = fs::read(&log).unwrap();
    let _ = fs::remove_dir_all(&folder);
    assert_eq!(
        began, LOG_KEPT,
        "the part a command adds begins past what was kept"
    );
    assert_eq!(
        kept[..],
        said[said.len() - usize::try_from(LOG_KEPT).unwrap()..],
        "the log didn't keep its last part"
    );
}

#[test]
fn a_build_that_goes_quiet_is_stopped() {
    let mut sh = Command::new(std::env::var_os("BASH").unwrap_or_else(|| "sh".into()));
    sh.args([
        "-c",
        "echo 'building x on y'; echo 'x> compiling'; sleep 30",
    ]);
    let started = Instant::now();
    let failed = built(
        sh,
        "building",
        std::iter::empty::<&str>(),
        Duration::from_secs(1),
    )
    .unwrap_err();
    assert!(
        started.elapsed() < Duration::from_secs(10),
        "it waited for the end"
    );
    assert_eq!(
        failed.why,
        "building said nothing for 0 minutes and its pieces did no work, so it was stopped"
    );
    assert_eq!(
        failed.lines,
        ["building x on y"],
        "the log's lines are left out"
    );
}

#[test]
fn a_quiet_build_whose_pieces_work_runs_on_but_not_for_ever() {
    let quiet = |then: &str, done: &dyn Fn(libc::pid_t) -> Option<u64>| {
        let mut sh = Command::new(std::env::var_os("BASH").unwrap_or_else(|| "sh".into()));
        sh.args([
            "-c",
            &format!("echo 'these 2 derivations will be built:'; {then}"),
        ]);
        built_watching(
            sh,
            "building",
            std::iter::empty::<&str>(),
            Duration::from_millis(500),
            done,
        )
    };
    let work = std::sync::atomic::AtomicU64::new(0);
    let working = |_| Some(work.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1);
    let worked = quiet("sleep 1.6; echo done", &working);
    assert!(
        worked.is_ok(),
        "a quiet build whose pieces work was stopped: {worked:?}"
    );
    // Its pieces stopped working, so it's stopped at the next look.
    let started = Instant::now();
    let failed = quiet("sleep 30", &|_| Some(7)).unwrap_err();
    assert!(
        started.elapsed() < Duration::from_secs(10),
        "it waited for the end"
    );
    assert!(failed.why.contains("did no work"), "{}", failed.why);
    // Working however long, it's quiet no more than the most.
    let started = Instant::now();
    let failed = quiet("sleep 30", &working).unwrap_err();
    let took = started.elapsed();
    assert!(
        took >= Duration::from_millis(2500) && took < Duration::from_secs(10),
        "{took:?}"
    );
    assert!(failed.why.contains("said nothing for"), "{}", failed.why);
    assert!(!failed.why.contains("did no work"), "{}", failed.why);
}

#[test]
fn a_quiet_build_on_a_builder_it_can_t_read_waits_the_longest() {
    let quiet = |then: &str| {
        let mut sh = Command::new(std::env::var_os("BASH").unwrap_or_else(|| "sh".into()));
        sh.args([
            "-c",
            &format!("echo 'these 2 derivations will be built:'; {then}"),
        ]);
        built_watching(
            sh,
            "building",
            std::iter::empty::<&str>(),
            Duration::from_millis(200),
            &|_| None,
        )
    };
    // A kernel's link may say nothing for many minutes on a busy
    // builder, which can't be told from a stuck one, so it runs on.
    assert_eq!(quiet("sleep 1.6; echo done").err().map(|f| f.why), None);
    // Still, it's quiet no longer than a copy back may be, the most.
    let started = Instant::now();
    let failed = quiet("sleep 30").unwrap_err();
    let took = started.elapsed();
    assert!(
        took >= Duration::from_millis(3000) && took < Duration::from_secs(10),
        "{took:?}"
    );
    assert_eq!(
        failed.why,
        "building said nothing for 0 minutes and its builders can't say what its pieces \
         did, so it was stopped"
    );
}

#[test]
fn a_build_that_keeps_talking_runs_to_its_end() {
    let mut sh = Command::new(std::env::var_os("BASH").unwrap_or_else(|| "sh".into()));
    sh.args([
        "-c",
        "for i in 1 2 3 4; do echo \"x> $i\" >&2; sleep 0.4; done; echo done",
    ]);
    let said = built(
        sh,
        "building",
        std::iter::empty::<&str>(),
        Duration::from_secs(1),
    );
    assert_eq!(said.unwrap(), "done");
}

#[test]
fn a_copy_back_may_stay_quiet_longer_but_not_for_ever() {
    let copying = |then: &str| {
        let mut sh = Command::new(std::env::var_os("BASH").unwrap_or_else(|| "sh".into()));
        sh.args([
            "-c",
            &format!("echo \"copying path '/nix/store/a-x' from 'ssh-ng://builder'...\"; {then}"),
        ]);
        built(
            sh,
            "building",
            std::iter::empty::<&str>(),
            Duration::from_secs(1),
        )
    };
    assert_eq!(
        copying("sleep 1.6; echo done").unwrap(),
        "copying path '/nix/store/a-x' from 'ssh-ng://builder'...\ndone"
    );
    let started = Instant::now();
    let failed = copying("sleep 30").unwrap_err();
    assert!(
        started.elapsed() < Duration::from_secs(10),
        "it waited for the end"
    );
    assert!(failed.why.contains("said nothing"), "{}", failed.why);
    assert!(
        !is_copy_back("copying path '/nix/store/a-x' to 'ssh-ng://builder'..."),
        "a copy up to a builder was read as one coming back"
    );
}

#[test]
fn a_piece_building_may_stay_quiet_longer_but_waiting_for_one_may_not() {
    let after = |first: &str| {
        let mut sh = Command::new(std::env::var_os("BASH").unwrap_or_else(|| "sh".into()));
        sh.args(["-c", &format!("echo \"{first}\"; sleep 1.6; echo done")]);
        built(
            sh,
            "building",
            std::iter::empty::<&str>(),
            Duration::from_secs(1),
        )
    };
    // A compile that says nothing for a while still works.
    for first in [
        "building '/nix/store/a-x.drv' on 'ssh-ng://builder'...",
        "building '/nix/store/a-x.drv'...",
    ] {
        let ran = after(first);
        assert!(
            ran.is_ok(),
            "a quiet piece after {first:?} was stopped: {ran:?}"
        );
    }
    // Before any piece builds, a quiet build is one waiting on a
    // builder that doesn't answer.
    let failed = after("these 2 derivations will be built:").unwrap_err();
    assert!(failed.why.contains("said nothing"), "{}", failed.why);
}

#[test]
fn a_build_log_line_is_told_from_nix_s_own() {
    for (line, logged) in [
        ("linux-7.3.1> CC kernel/fork.o", true),
        (
            "building '/nix/store/a-b.drv' on 'ssh-ng://builder'...",
            false,
        ),
        ("error: builder failed > 1", false),
    ] {
        assert_eq!(is_log(line), logged, "{line:?}");
    }
}

#[test]
fn said_gives_both_streams_and_output_only_what_was_printed() {
    let both = || {
        // The shell the integration tests' stand-ins run on, which a
        // build's sandbox has where it has no /bin/sh.
        let shell = std::env::var("STAND_IN_SHELL").unwrap_or_else(|_| "/bin/sh".to_owned());
        let mut sh = Command::new(shell);
        sh.arg("-c").arg("echo printed; echo said >&2");
        sh
    };
    assert_eq!(output(both(), "saying", [""; 0]).unwrap(), "printed");
    assert_eq!(said(both(), "saying", [""; 0]).unwrap(), "printed\nsaid");
}

#[test]
fn a_tail_keeps_the_last_lines_that_say_something() {
    let said = (1..=30).fold(String::new(), |mut said, n| {
        said.push_str(&n.to_string());
        said.push_str("\n\n");
        said
    });
    let kept = tail(&said);
    assert_eq!(kept.len(), TAIL);
    assert_eq!(kept.first().map(String::as_str), Some("11"));
    assert_eq!(kept.last().map(String::as_str), Some("30"));
}

/// One of Nix's errors for a piece, its reason and its output.
fn cannot_build(piece: &str, reason: &str) -> String {
    format!(
        "error: Cannot build '/nix/store/{piece}.drv'.\n       Reason: {reason}.\n       \
         Output paths:\n         /nix/store/{piece}\n"
    )
}

#[test]
fn a_tail_starts_at_the_piece_that_failed_not_those_waiting_on_it() {
    let mut said = "building the system\n".to_owned();
    said.push_str(&cannot_build("guard", "builder failed with exit code 101"));
    said.push_str("       Last 25 log lines:\n       > test a_guard_holds ... FAILED\n");
    for piece in ["guard-user", "home-path", "system-path", "unit", "system"] {
        said.push_str(&cannot_build(piece, "1 dependency failed"));
    }
    let kept = tail(&said);
    assert_eq!(
        kept.first().map(String::as_str),
        Some("error: Cannot build '/nix/store/guard.drv'.")
    );
    assert!(
        kept.iter().any(|l| l.contains("a_guard_holds ... FAILED")),
        "the failed test's line was left out: {kept:?}"
    );
    assert_eq!(kept.len(), TAIL);
}

#[test]
fn a_tail_starts_at_an_older_nix_builder_failing() {
    let said = "error: builder for '/nix/store/guard.drv' failed with exit code 1;\n       \
                last 25 log lines:\n       > it broke\n\
                error: 1 dependencies of derivation '/nix/store/system.drv' failed to build\n";
    let kept = tail(said);
    assert_eq!(kept.len(), 4);
    assert!(
        kept[0].starts_with("error: builder for '/nix/store/guard.drv'"),
        "the tail didn't start at the builder failing: {kept:?}"
    );
}

#[test]
fn a_quiet_build_running_on_says_the_piece_it_is_on_and_for_how_long() {
    let said = "these 2 derivations will be built:\n\
                building '/nix/store/abc-zlib-1.3.drv' on 'ssh-ng://lent'...\n\
                copying path '/nix/store/def-zlib-1.3' from 'ssh-ng://lent'...\n\
                building '/nix/store/ghi-linux-6.12.drv' on 'ssh-ng://lent'...\n";
    let piece = system::building_now(said);
    assert_eq!(piece.as_deref(), Some("linux-6.12 on ssh-ng://lent"));
    let slow_first = "building '/nix/store/ghi-linux-6.12.drv' on 'ssh-ng://lent'...\n\
                      building '/nix/store/abc-zlib-1.3.drv' on 'ssh-ng://lent'...\n\
                      copying path '/nix/store/def-zlib-1.3-dev' from 'ssh-ng://lent'...\n";
    assert_eq!(
        system::building_now(slow_first).as_deref(),
        Some("linux-6.12 on ssh-ng://lent"),
        "a piece copied back since was named over the slow one still building"
    );
    let fetched_alike = "building '/nix/store/ghi-systemd-257.5.drv' on 'ssh-ng://lent'...\n\
                         copying path '/nix/store/jkl-systemd-257.5' from 'https://cache.example'...\n\
                         building '/nix/store/abc-zlib-1.3.drv' on 'ssh-ng://other'...\n\
                         copying path '/nix/store/def-zlib-1.3' from 'ssh-ng://lent'...\n";
    assert_eq!(
        system::building_now(fetched_alike).as_deref(),
        Some("zlib-1.3 on ssh-ng://other"),
        "a copy from another builder was taken for the piece's own"
    );
    let from_a_cache = "building '/nix/store/ghi-systemd-257.5.drv' on 'ssh-ng://lent'...\n\
                        copying path '/nix/store/jkl-systemd-257.5' from 'https://cache.example'...\n";
    assert_eq!(
        system::building_now(from_a_cache).as_deref(),
        Some("systemd-257.5 on ssh-ng://lent"),
        "a same-named piece fetched from a cache was taken for the piece's own"
    );
    // As nix 2.34 says them: the building line names the builder with its
    // settings, the copy back without.
    let with_settings = "building '/nix/store/ghi-linux-6.12.drv' on 'ssh-ng://hook@lent?compress=true'...\n\
                         building '/nix/store/abc-zlib-1.3.drv' on 'ssh-ng://hook@lent?compress=true'...\n\
                         copying path '/nix/store/def-zlib-1.3' from 'ssh-ng://hook@lent'...\n";
    assert_eq!(
        system::building_now(with_settings).as_deref(),
        Some("linux-6.12 on ssh-ng://hook@lent?compress=true"),
        "a copy back from a builder named with its settings wasn't taken for the piece's own"
    );
    let an_output = "building '/nix/store/ghi-linux-6.12.drv' on 'ssh-ng://lent'...\n\
                     building '/nix/store/abc-zlib-1.3.drv' on 'ssh-ng://lent'...\n\
                     copying path '/nix/store/def-zlib-1.3-man' from 'ssh-ng://lent'...\n";
    assert_eq!(
        system::building_now(an_output).as_deref(),
        Some("linux-6.12 on ssh-ng://lent"),
        "a piece's man output copied back wasn't taken for the piece"
    );
    let another_piece = "building '/nix/store/abc-zlib-1.3.drv' on 'ssh-ng://lent'...\n\
                         copying path '/nix/store/def-zlib-1.3-extras' from 'ssh-ng://lent'...\n";
    assert_eq!(
        system::building_now(another_piece).as_deref(),
        Some("zlib-1.3 on ssh-ng://lent"),
        "a piece named past this one's name, not for an output, was taken for it"
    );
    let all_back = "building '/nix/store/ghi-linux-6.12.drv' on 'ssh-ng://lent'...\n\
                    copying path '/nix/store/jkl-linux-6.12' from 'ssh-ng://lent'...\n";
    assert_eq!(
        system::building_now(all_back),
        None,
        "a piece copied back was named as still building"
    );
    assert_eq!(
        working_on(
            "building the system on the machine's builders",
            piece.as_deref(),
            Duration::from_mins(25),
            Duration::from_mins(4),
            Pieces::Worked,
        ),
        "building the system on the machine's builders: last started linux-6.12 on \
         ssh-ng://lent, 1500s in, quiet 240s"
    );
    assert_eq!(
        working_on(
            "building",
            None,
            Duration::from_secs(9),
            Duration::from_secs(4),
            Pieces::Unseen
        ),
        "building: its pieces, its builder saying nothing of it, 9s in, quiet 4s"
    );
}

#[test]
fn a_tail_of_only_waiting_pieces_keeps_the_last_lines() {
    let said = (0..8).fold(String::new(), |said, n| {
        said + &cannot_build(&format!("piece{n}"), "1 dependency failed")
    });
    let kept = tail(&said);
    assert_eq!(kept.len(), TAIL);
    assert_eq!(
        kept.last().map(String::as_str).map(str::trim),
        Some("/nix/store/piece7")
    );
}

/// A shell that says one line and then waits, saying nothing more, as a
/// git wrapper waits on the git it runs.
fn saying_then_waiting() -> Command {
    let mut sh = Command::new(std::env::var_os("BASH").unwrap_or_else(|| "sh".into()));
    sh.args(["-c", "echo first; sleep 30"]);
    sh
}

#[test]
fn a_read_that_has_heard_enough_ends_its_command_at_once() {
    let started = Instant::now();
    let (first, status) = reading(saying_then_waiting(), "reading", |said| {
        let mut first = String::new();
        BufReader::new(said).read_line(&mut first).unwrap();
        (first, Hearing::Enough)
    })
    .unwrap();
    ended();
    assert!(
        started.elapsed() < Duration::from_secs(10),
        "it waited for the command to end"
    );
    assert_eq!(first, "first\n", "the read wasn't given the command's line");
    assert!(!status.success(), "the command wasn't ended: {status}");
}

#[test]
fn a_stop_ends_a_command_read_to_its_end() {
    let (begun, has_begun) = std::sync::mpsc::channel();
    let reader = thread::spawn(move || {
        let started = Instant::now();
        let outcome = reading(saying_then_waiting(), "walking", move |said| {
            let mut said = BufReader::new(said);
            let mut line = String::new();
            said.read_line(&mut line).unwrap();
            begun.send(()).unwrap();
            said.read_to_string(&mut line).unwrap();
            ((), Hearing::All)
        });
        ended();
        (
            outcome
                .map(|((), status)| status)
                .map_err(|failed| failed.why),
            started.elapsed(),
        )
    });
    has_begun.recv().unwrap();
    assert_eq!(
        stop(reader.thread().id(), Granted::Ends),
        Some(1),
        "the stop found no command of the update's to end"
    );
    let (outcome, took) = reader.join().unwrap();
    assert_eq!(
        outcome,
        Err("walking: the update was stopped".to_owned()),
        "a stopped command didn't end the read as stopped"
    );
    assert!(
        took < Duration::from_secs(10),
        "the stop didn't end the command"
    );
}
