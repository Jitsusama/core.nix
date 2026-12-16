//! Running tools' tests, in a file of their own since with the code they
//! passed 800 lines: how a failure reads what a tool said, and how a tool
//! given a time is ended with what it started.

use super::*;
use std::os::unix::process::ExitStatusExt;

fn failure(stderr: &str, raw_status: i32) -> Failure {
    Failure::new(
        "age",
        ExitStatus::from_raw(raw_status),
        stderr.as_bytes().to_vec(),
    )
}

#[test]
fn a_failed_git_call_is_named_by_its_subcommand() {
    let scratch = crate::scratch::Scratch::new().unwrap();
    let mut git_dir = OsString::from("--git-dir=");
    git_dir.push(scratch.join("none.git"));

    let failed = Tools::inherited()
        .tool("git")
        .arg(git_dir)
        .args(["ls-tree", "HEAD"])
        .output()
        .unwrap_err();

    let said = failed.to_string();
    assert!(said.starts_with("git ls-tree failed: "), "{said}");
}

#[test]
fn a_git_is_told_to_run_no_hook_beside_the_settings_its_environment_counts() {
    let tools = Tools::with_environment(vec![
        ("GIT_CONFIG_COUNT".into(), Some("1".into())),
        ("GIT_CONFIG_KEY_0".into(), Some("user.name".into())),
        ("GIT_CONFIG_VALUE_0".into(), Some("Somebody".into())),
    ]);
    let told = |name: &str| tools.tool("git").args(["config", "--get", name]).text();

    let hooks = told("core.hooksPath").unwrap_or_default();
    let name = told("user.name").unwrap_or_default();

    assert_eq!((hooks.trim(), name.trim()), ("/dev/null", "Somebody"));
}

#[test]
fn the_last_line_leaves_out_ages_request_for_reports() {
    let said = "age: error: no identity matched any of the recipients\n\
                age: report unexpected or unhelpful errors at https://filippo.io/age/report\n";
    assert_eq!(
        failure(said, 1 << 8).last_line(),
        "age: error: no identity matched any of the recipients"
    );
}

fn git_failure(stderr: &str) -> Failure {
    Failure::new(
        "git",
        ExitStatus::from_raw(128 << 8),
        stderr.as_bytes().to_vec(),
    )
}

#[test]
fn a_push_whose_remote_hung_up_dropped() {
    let failed = git_failure("fatal: the remote end hung up unexpectedly\n");
    assert!(failed.dropped(), "a hang-up was taken for a refusal");
    assert_eq!(failed.cause(), "fatal: the remote end hung up unexpectedly");
}

#[test]
fn a_push_whose_stream_broke_dropped_and_says_curl_s_error_first() {
    let failed = git_failure(
        "error: RPC failed; curl 92 HTTP/2 stream 7 was not closed cleanly: CANCEL (err 8)\n\
         send-pack: unexpected disconnect while reading sideband packet\n\
         fatal: the remote end hung up unexpectedly\n",
    );
    assert!(failed.dropped(), "a broken stream was taken for a refusal");
    assert_eq!(
        failed.cause(),
        "error: RPC failed; curl 92 HTTP/2 stream 7 was not closed cleanly: CANCEL (err 8); \
         fatal: the remote end hung up unexpectedly"
    );
}

#[test]
fn a_push_git_gave_up_as_stalled_dropped() {
    let failed = git_failure(
        "fatal: unable to access 'https://git.example/x/y.git/': Operation too slow. \
         Less than 1 bytes/sec transferred the last 600 seconds\n",
    );
    assert!(failed.dropped(), "a stalled push was taken for a refusal");
}

#[test]
fn a_push_the_server_timed_out_or_slowed_dropped() {
    for said in [
        "error: RPC failed; HTTP 408 curl 22 The requested URL returned error: 408\n\
         send-pack: unexpected disconnect while reading sideband packet\n\
         fatal: the remote end hung up unexpectedly\n",
        "error: RPC failed; HTTP 429 curl 22 The requested URL returned error: 429\n\
         fatal: the remote end hung up unexpectedly\n",
    ] {
        let failed = git_failure(said);
        assert!(
            failed.dropped(),
            "a slow server was taken for a refusal: {said}"
        );
        assert!(
            failed.cause().starts_with("error: RPC failed; HTTP 4"),
            "{}",
            failed.cause()
        );
    }
}

#[test]
fn a_push_the_server_turned_down_did_not_drop() {
    for said in [
        "error: RPC failed; HTTP 413 curl 22 The requested URL returned error: 413\n\
         fatal: the remote end hung up unexpectedly\n",
        "remote: Permission to x/y.git denied to z.\n\
         fatal: unable to access 'https://github.com/x/y/': The requested URL returned error: 403\n",
        " ! [remote rejected] carrier -> age/laptop (pre-receive hook declined)\n\
         error: failed to push some refs to 'https://github.com/x/y'\n",
        " ! [rejected]        carrier -> age/laptop (stale info)\n",
    ] {
        assert!(!git_failure(said).dropped(), "{said}");
    }
}

/// Long enough for a busy builder to get through a step that takes an
/// idle one a moment.
const A_BUSY_BUILDER_GETS_THERE: Duration = Duration::from_mins(2);

/// A FIFO for a helper to hold open to write for as long as it lives,
/// and what a reader of it got once nothing held it: what the helper
/// wrote, from one that started and has ended.
fn gate(scratch: &crate::scratch::Scratch) -> (std::path::PathBuf, mpsc::Receiver<String>) {
    let gate = scratch.join("gate");
    let made = Command::new("mkfifo").arg(&gate).status().unwrap();
    assert!(made.success(), "mkfifo made no {}", gate.display());
    let (ended, wait) = mpsc::channel();
    let read = gate.clone();
    thread::spawn(move || {
        // Opens once the helper has it open to write, and reads to
        // the end once nothing does.
        let said = std::fs::read_to_string(read).unwrap_or_default();
        let _ = ended.send(said);
    });
    (gate, wait)
}

#[test]
fn a_tool_that_ends_within_its_time_says_what_it_said() {
    let finished = Tools::inherited()
        .tool("sh")
        .args(["-c", "echo out; echo err >&2; exit 3"])
        .within(Duration::from_mins(10))
        .finish()
        .unwrap();

    assert_eq!(finished.status.code(), Some(3));
    assert_eq!(String::from_utf8_lossy(&finished.stdout), "out\n");
    assert_eq!(String::from_utf8_lossy(&finished.stderr), "err\n");
    assert!(!finished.late, "a tool that ended in time was ended late");
}

#[test]
fn a_tool_given_a_time_says_more_than_a_pipe_holds_on_both_streams() {
    let finished = Tools::inherited()
        .tool("sh")
        .args([
            "-c",
            "head -c 200000 /dev/zero; head -c 200000 /dev/zero >&2",
        ])
        .within(Duration::from_mins(10))
        .finish()
        .unwrap();

    assert_eq!(finished.status.code(), Some(0));
    assert_eq!(
        (finished.stdout.len(), finished.stderr.len()),
        (200_000, 200_000)
    );
}

#[test]
fn a_tool_still_running_past_its_time_is_ended_and_fails_as_a_drop() {
    let failed = Tools::inherited()
        .tool("sh")
        .args(["-c", "exec sleep 600"])
        .within(Duration::from_millis(100))
        .output()
        .unwrap_err();

    let Error::Failed(failure) = failed else {
        panic!("a tool past its time failed as something else: {failed}");
    };
    assert!(
        failure.dropped(),
        "a tool ended late was taken for a refusal: {}",
        failure.last_line()
    );
    assert_eq!(failure.last_line(), "ended, still running after 0 s");
}

/// The time given a tool that must get somewhere before it is ended:
/// long enough for a busy builder to start it, and what its test then
/// waits out.
const TIME_TO_GET_GOING: Duration = Duration::from_secs(15);

/// Run a tool to its end on a thread of its own and say how it finished,
/// failing where it is still waited on after a busy builder would have
/// ended it: a helper's `sleep 600` ends by itself in the end, and a tool
/// waited on until then would otherwise pass late.
fn finished(tool: Tool) -> Finished {
    let (ended, wait) = mpsc::channel();
    thread::spawn(move || {
        let _ = ended.send(tool.finish());
    });
    wait.recv_timeout(A_BUSY_BUILDER_GETS_THERE)
        .expect("the tool was waited on for what it started")
        .unwrap()
}

#[test]
fn a_tool_ended_late_dropped_whatever_it_had_said() {
    let finished = finished(
        Tools::inherited()
            .tool("sh")
            .args([
                "-c",
                "echo 'remote: Permission to x/y.git denied to z.' >&2; sleep 600",
            ])
            .within(TIME_TO_GET_GOING),
    );

    assert!(finished.late, "a tool past its time wasn't ended");
    assert_eq!(
        String::from_utf8_lossy(&finished.stderr),
        "remote: Permission to x/y.git denied to z.\nended, still running after 15 s\n"
    );
    let failure = finished.failure("git");
    assert!(
        failure.dropped(),
        "a tool ended late was taken for a refusal by what it had said"
    );
}

#[test]
fn a_tool_a_signal_ended_dropped_whatever_it_had_said() {
    let ended_by_hand = Failure::new(
        "git",
        ExitStatus::from_raw(15),
        b"remote: x/y - push by z\n".to_vec(),
    );

    assert!(
        ended_by_hand.dropped(),
        "a git ended by a signal was taken for a refusal"
    );
}

#[test]
fn a_tool_that_ends_by_itself_as_its_time_runs_out_was_not_ended_late() {
    let exited = ExitStatus::from_raw(1 << 8);
    let killed = ExitStatus::from_raw(9);

    assert!(
        was_ended_late(None, killed),
        "a tool ended past its time wasn't late"
    );
    assert!(
        !was_ended_late(None, exited),
        "a tool that exited as its time ran out was late"
    );
    assert!(
        !was_ended_late(Some(killed), killed),
        "a tool a signal ended within its time was late"
    );
}

#[test]
fn a_tool_ended_late_is_ended_with_what_it_started() {
    let scratch = crate::scratch::Scratch::new().unwrap();
    let (gate, helper_ended) = gate(&scratch);
    // The helper holds nothing of the tool's, so only the end of the
    // tool's group ends it.
    let script = format!(
        "(echo here; exec sleep 600) > '{}' 2>&1 & wait",
        gate.display()
    );

    let finished = finished(
        Tools::inherited()
            .tool("sh")
            .args(["-c", &script])
            .within(TIME_TO_GET_GOING),
    );

    assert!(finished.late, "a tool past its time wasn't ended");
    assert_eq!(
        helper_ended
            .recv_timeout(A_BUSY_BUILDER_GETS_THERE)
            .expect("the helper never started, or outlived the tool"),
        "here\n"
    );
}

#[test]
fn what_a_tool_leaves_holding_what_it_said_is_ended_and_not_waited_on() {
    let scratch = crate::scratch::Scratch::new().unwrap();
    let (gate, helper_ended) = gate(&scratch);
    let started = scratch.join("started");
    // The tool ends by itself once its helper is running, as a git
    // ended by hand leaves its helpers holding its errors open.
    let script = format!(
        "(: > '{started}'; echo here; exec sleep 600) > '{gate}' &\n\
         until [ -e '{started}' ]; do sleep 0.01; done\necho said; exit 3",
        started = started.display(),
        gate = gate.display()
    );

    let finished = finished(
        Tools::inherited()
            .tool("sh")
            .args(["-c", &script])
            .within(Duration::from_mins(10)),
    );

    assert_eq!(finished.status.code(), Some(3));
    assert_eq!(String::from_utf8_lossy(&finished.stdout), "said\n");
    assert!(!finished.late, "a tool that ended in time was ended late");
    assert_eq!(
        helper_ended
            .recv_timeout(A_BUSY_BUILDER_GETS_THERE)
            .expect("the helper never started, or outlived the tool"),
        "here\n"
    );
}

#[test]
fn a_tool_ended_after_minutes_says_how_many() {
    assert_eq!(
        String::from_utf8_lossy(&ended_late(Duration::from_mins(30))),
        "ended, still running after 30 min\n"
    );
}

#[test]
fn a_tool_that_said_nothing_says_how_it_ended() {
    assert_eq!(failure(" \n", 2 << 8).last_line(), "age exited 2");
    assert_eq!(failure("", 9).last_line(), "age exited -9");
}
