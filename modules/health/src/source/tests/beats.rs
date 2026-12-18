//! The journal's followers held asleep between beats (`beat.rs`): on
//! stand-ins, that each is stopped between beats and let run at each; and
//! on systemd's own journalctl, that one held says what was written
//! meanwhile once it's let run, and once it's asked to end.

use std::fs;
use std::thread;

use jiff::Timestamp;

use super::beat::Pace;
use super::followers::pids_of;
use super::real_journal::{BOOTS, FOLLOWING, Journal, Line, here_in, said};
use super::*;
use crate::journal;

/// A beat quick enough to see several of in a test, its quiet long
/// enough for a journalctl on a busy builder to say its lines in.
const QUICK: Pace = Pace {
    every: Duration::from_millis(200),
    quiet: Duration::from_millis(500),
    at_most: Duration::from_secs(2),
};

/// Whether the process `pid` names is stopped, as `/proc` says it.
fn stopped(pid: &str) -> bool {
    fs::read_to_string(format!("/proc/{pid}/stat"))
        .ok()
        .and_then(|stat| Some(stat.rsplit_once(')')?.1.trim_start().starts_with('T')))
        .unwrap_or(false)
}

/// Wait for `holds`, failing as `what` hasn't come ten seconds on.
fn until(what: &str, holds: impl Fn() -> bool) {
    let by = Instant::now() + Duration::from_secs(10);
    while !holds() {
        assert!(Instant::now() < by, "{what}");
        thread::sleep(Duration::from_millis(1));
    }
}

/// Followers whose beat keeps `pace`, ended as they're dropped, so a
/// test that fails leaves none behind.
fn held_at(pace: Pace) -> Followers {
    Followers {
        children: Children::paced(pace),
    }
}

#[test]
fn the_followers_are_stopped_between_beats_and_let_run_at_each() {
    // Ended as the test ends, however it does.
    let followers = held_at(QUICK);
    let children = &followers.children;
    let (send, heard) = mpsc::channel();
    replay(
        vec![(history(&[]), ()), (history(&[]), ())],
        None,
        |(), _| sh("echo $$; exec sleep 60"),
        &send,
        children,
    )
    .expect("every follower starts");
    drop(send);
    let pids = pids_of(&heard, 2);
    let all = |held: bool| pids.iter().all(|pid| stopped(pid) == held);
    until("the followers were never stopped", || all(true));
    until("the followers stopped were never let run", || all(false));
    until("the followers let run weren't stopped again", || all(true));
    children.end();
    assert_eq!(
        (pids.iter().any(|pid| stopped(pid)), all_of(&heard)),
        (false, vec![]),
        "a follower held asleep outlived health's end, or sent its end as it went"
    );
}

#[test]
fn followers_held_say_what_was_written_meanwhile_in_order_and_their_last_as_health_ends() {
    // The warnings' follower and the reloads', on systemd's journalctl,
    // over a journal written on while they're held: journalctl stopped
    // says nothing, let run says what it missed, and asked to end while
    // stopped says it before it ends (systemd 262, 18 December).
    let now = Timestamp::now().as_second();
    let warning = |message: &str| vec!["PRIORITY=4".to_owned(), format!("MESSAGE={message}")];
    let reload = |message: &str| {
        vec![
            "PRIORITY=5".to_owned(),
            "CODE_FUNC=manager_log_caller".to_owned(),
            format!("MESSAGE={message}"),
        ]
    };
    let line = |at: i64, fields: Vec<String>| Line {
        boot: BOOTS[0],
        at: now - 600 + at,
        fields,
    };
    let journal = Journal::of(&[line(0, warning("w1"))]);
    let followed = journal::followed();
    let asked = vec![followed[0].clone(), followed[2].clone()];
    let folder = journal.folder.path().to_owned();
    let followers = held_at(QUICK);
    let children = &followers.children;
    let (send, heard) = mpsc::channel();
    replay(
        asked
            .into_iter()
            .map(|asked| (history(&[]), asked))
            .collect(),
        None,
        move |asked: &Vec<String>, _| {
            here_in(&folder, &journal::following(asked, None, now - 3_600))
        },
        &send,
        children,
    )
    .expect("every follower starts");
    drop(send);
    let next = |count: usize| -> Vec<String> {
        (0..count)
            .map(|_| {
                let line = heard.recv_timeout(FOLLOWING).ok().flatten();
                said(&line.expect("a follower says its line")).message
            })
            .collect()
    };
    assert_eq!(next(1), ["w1"], "the line written before they started");

    // Written under the children's lock, which the beat needs to let
    // them run, so they're held for as long as the lines are written.
    let write_held = |lines: &[Line], before: usize| {
        until("the followers were never held", || {
            let held = children.running();
            if held.held {
                journal.add(lines, before);
            }
            held.held
        });
    };
    // Each follower says its own all at once, the reloads' before the
    // warnings' or after, so only the beat's order is the journal's.
    write_held(
        &[
            line(1, warning("w2")),
            line(2, reload("r3")),
            line(3, warning("w4")),
            line(4, reload("r5")),
        ],
        1,
    );
    assert_eq!(
        next(4),
        ["w2", "r3", "w4", "r5"],
        "what was written while they were held wasn't said at a beat in the order written"
    );

    write_held(&[line(5, reload("r6")), line(6, warning("w7"))], 5);
    children.end();
    assert!(
        children.heard_out(LAST_WORDS_WITHIN),
        "followers a beat held weren't waited for as health ended"
    );
    let last: Vec<String> = all_of(&heard)
        .into_iter()
        .map(|line| said(&line.expect("no follower health ended sends its end")).message)
        .collect();
    assert_eq!(
        last,
        ["r6", "w7"],
        "what was written since the last beat wasn't said, in order, as health ended them"
    );
}
