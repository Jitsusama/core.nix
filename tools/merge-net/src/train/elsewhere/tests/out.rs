//! The ways out of a ride, and git as the train hears it there.

use std::process::ExitCode;

use super::*;

// The ref is taken back as a ride ends, which asks the remote and
// may take as long as a push's bound. The unit still goes then and
// reads no riders, so a change that boards meanwhile hears a train
// that goes, starts none, and was left aboard a train that ended:
// told to push nothing, with nothing to ride. So a ride that finds
// a rider aboard once its ref is back rides on.
#[test]
fn a_change_that_boards_as_a_rides_ref_is_taken_back_is_ridden_for() {
    for boards in [false, true] {
        let (remote, state, main) = cloned(&format!("elsewhere-rides-on-{boards}"));
        let asked = RefCell::new(Vec::new());
        let takes = asking(&state, &asked, |_| false);
        put_up(&state, &takes, &main, NOW).unwrap();
        let (rides, boarder) = (Cell::new(0), "a".repeat(40));
        let boarding = asking(&state, &asked, |arguments| {
            if boards && arguments[0] == "push" {
                aboard(&state, &boarder);
            }
            false
        });
        let ride = || {
            rides.set(rides.get() + 1);
            assert!(
                rides.get() < 4,
                "the train rode on after a ride that failed"
            );
            match rides.get() {
                1 => Ok(ExitCode::SUCCESS),
                _ => Err("the ride after the first".to_owned()),
            }
        };
        let ridden = ride_out(&state, ride, &boarding);
        assert!(
            rides.get() == 1 + usize::from(boards)
                && ridden.is_err() == boards
                && names_up(&remote).is_empty(),
            "a train whose ride ended, a change {} as its ref was taken back, rode {} \
             times and ended as {ridden:?}, its ref {:?}",
            if boards { "boarding" } else { "not boarding" },
            rides.get(),
            names_up(&remote)
        );
        for folder in [&remote, &state] {
            fs::remove_dir_all(folder).unwrap();
        }
    }
}

// `timeout` kills what outlasts its second bound, and by the same
// signal itself, so it then leaves no exit code: read as git's own
// failure, that was a refusal with no words, and a push it may well
// have sent was let go. And a bound that can't be run is named, as
// "running git" sent its reader to look at git.
#[test]
fn a_git_its_bound_had_to_kill_was_stopped_and_a_bound_that_cant_be_run_is_named() {
    let folder = root("elsewhere-killed-bound");
    fs::create_dir_all(&folder).unwrap();
    let killed = run_git_within(&["sh", "-c", "kill -9 $$", "sh"], &folder, &["push"]);
    assert!(
        matches!(&killed, Err(why) if why.ends_with(STOPPED)),
        "a git whose bound was killed by signal wasn't read as stopped: {killed:?}"
    );
    let unrun = run_git_within(&["no-such-bound"], &folder, &["push"]);
    assert!(
        matches!(&unrun, Err(why) if why.contains("running no-such-bound")),
        "a bound that couldn't be run wasn't named: {unrun:?}"
    );
    fs::remove_dir_all(&folder).unwrap();
}

// What a remote says as it refuses a push is its own to word, over
// as many lines as it likes, and it reaches the train's log, each
// fallen rider's reason and its asker's session. So it is said on
// as one line of bounded length, the train's own words after it
// kept whole.
#[test]
fn what_git_said_of_a_failed_push_is_said_on_as_one_bounded_line() {
    let (remote, state, main) = cloned("elsewhere-wordy");
    let asked = RefCell::new(Vec::new());
    let takes = asking(&state, &asked, |_| false);
    let up = put_up(&state, &takes, &main, 100).unwrap();
    let wordy = format!("remote: denied\nremote: {}", "x ".repeat(400));
    let refuses = asking_as(&state, &asked, |arguments| arguments[0] == "push", &wordy);
    let put = put_up(&state, &refuses, &main, 200).unwrap_err();
    let said = follow(&state, &Ended::Otherwise, &refuses).unwrap_or_default();
    // With the listing failing as wordily, both are said so.
    let unlisted = asking_as(&state, &asked, reaches, &wordy);
    let unread = put_up(&state, &unlisted, &main, 300).unwrap_err();
    for (what, words, ends) in [
        ("put", &put, "its leave to write there"),
        (
            "put with what is up unread",
            &unread,
            "nor could what is up be read",
        ),
        ("take-back", &said, "takes it away"),
    ] {
        assert!(
            !words.contains('\n') && words.len() < 800 && words.contains(ends),
            "what git said of a failed {what} reached the log over several lines, or \
             unbounded, or cut the train's own words short: {} bytes, {words:?}",
            words.len()
        );
    }
    assert!(
        said.contains(&up),
        "the take-back didn't name its ref: {said:?}"
    );
    for folder in [&remote, &state] {
        fs::remove_dir_all(folder).unwrap();
    }
}
