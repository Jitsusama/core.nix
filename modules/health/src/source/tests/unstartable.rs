// What health says of a history, a follower or a replay that can't
// start, and the command each is given that can't, on any platform.

use super::*;

/// `program`, which can't start on any platform. A missing program is
/// only found when the child's exec fails, and an Intel Linux build run
/// under Rosetta can lose that report, so the start comes back Ok. A NUL
/// in its environment is refused in health's own process, before any
/// child, and its name, which leaves the environment out, stays as it was.
pub(super) fn unstartable(program: &str) -> Command {
    let mut unstartable = Command::new(program);
    unstartable.env("HEALTH_TESTS_UNSTARTABLE", "\0");
    unstartable
}

#[test]
fn a_follower_that_cant_follow_on_is_an_error_naming_it() {
    let (send, _heard) = mpsc::channel();
    let replayed = replay(
        vec![(history(&[numbered(1, "a1")]), ())],
        None,
        |(), _| {
            let mut follower = unstartable("/nonexistent/journalctl");
            follower.args(["--follow", "-k"]);
            follower
        },
        &send,
        &Children::default(),
    );
    assert!(
        replayed.is_err_and(|error| error
            .to_string()
            .starts_with("/nonexistent/journalctl -k: ")),
        "a follower that couldn't start was let pass, or wasn't named"
    );
}

#[test]
fn a_history_that_cant_start_is_an_error_naming_it() {
    let mut history = unstartable("/nonexistent/journalctl");
    history.args(["--since=@1", "-k"]);
    assert!(
        History::of(history).is_err_and(|error| error
            .to_string()
            .starts_with("/nonexistent/journalctl -k: ")),
        "a history that couldn't start wasn't named"
    );
}

#[test]
fn a_replay_that_cant_start_sends_every_followers_end() {
    // Said as a failure, which health ends on, each way it can't, each
    // named for its way so the marks read are its own.
    let reading = || unstartable("/nonexistent/reading-journalctl");
    for (newest, history) in [
        (unstartable("/nonexistent/newest-journalctl"), None),
        (writing(&[]), Some(reading as fn() -> Command)),
    ] {
        let (send, heard) = mpsc::channel();
        let count = replayed_by(
            newest,
            move |_| history.map_or_else(|| writing(&[]), |start| start()),
            |_, _| writing(&[]),
            &send,
            &Children::default(),
        );
        drop(send);
        let heard = all_of(&heard);
        assert!(count > 0, "the replay said it starts no followers");
        assert_eq!(
            heard,
            vec![None; count],
            "a replay that couldn't start didn't send every follower's end, so health would rest \
             on its every sender being gone"
        );
    }
    for way in ["newest", "reading"] {
        assert_marked(
            &format!("a replay that couldn't start its {way}"),
            &[&format!(
                "the day's replay couldn't start: /nonexistent/{way}-journalctl"
            )],
            1,
            ERROR,
        );
    }
}
