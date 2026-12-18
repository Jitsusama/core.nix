//! A page's feed with nothing to hear: the server waits on it and on
//! what its watches hear, and wakes for neither while neither comes. A
//! browser keeps a tab's feeds open for as long as the tab is, looked at
//! or not, so what a feed costs at rest is what the sites cost all day:
//! on 18 December eight feeds left open, each read every 20 ms, cost the
//! server 57 seconds of processor an hour.

use std::thread;
use std::time::Duration;

use serde_json::json;

use super::{Served, own_page, served, told, watch};

/// How long a feed is left at rest: long enough that a server waking on
/// a beat, as it once did 50 times a second, is told from one that
/// wakes for nothing.
const AT_REST: Duration = Duration::from_millis(500);

/// The most the whole server may wake while its feeds rest that long:
/// none is owed, and a few are left for what the machine does to any
/// process.
const WAKES_MOST: u64 = 5;

/// How often the server's threads have gone to sleep of their own
/// accord, all together, as the kernel counts each: a thread that waits
/// on a beat goes to sleep once a beat.
fn wakes(served: &Served) -> u64 {
    let tasks = format!("/proc/{}/task", served.child.id());
    let tasks = std::fs::read_dir(tasks).expect("the server's threads");
    let slept = tasks.flatten().filter_map(|task| {
        let status = std::fs::read_to_string(task.path().join("status")).ok()?;
        let line = status
            .lines()
            .find_map(|line| line.strip_prefix("voluntary_ctxt_switches:"))?;
        line.trim().parse::<u64>().ok()
    });
    slept.sum()
}

#[test]
fn feeds_with_nothing_to_hear_wake_the_server_for_nothing() {
    let served = served("rests");
    let mut pages = [(); 3].map(|()| own_page(&served, "node"));
    for page in &mut pages {
        watch(page, "session");
        // What the watch holds and that it is live, in either order,
        // with `connecting` before both only for the page that opened it.
        let mut opened = 0;
        while opened < 2 {
            opened += usize::from(told(page)["state"] != "connecting");
        }
    }
    let before = wakes(&served);
    thread::sleep(AT_REST);
    let woken = wakes(&served) - before;
    assert!(
        woken <= WAKES_MOST,
        "three feeds with nothing to hear woke the server {woken} times in {AT_REST:?}"
    );
    // A feed at rest still hears at once what comes.
    served
        .stand_in
        .say(json!({"changed": [{"key": "session:a", "title": "A again"}]}));
    for page in &mut pages {
        assert_eq!(
            told(page),
            json!({"id": 1, "changed": [{"key": "session:a", "title": "A again"}]}),
            "a feed that rested missed what its watch heard next"
        );
    }
    // And still answers what its page asks next.
    let [page, ..] = &mut pages;
    super::ask(page, &json!({"id": 2, "ask": "hello"}));
    assert_eq!(
        told(page)["id"],
        json!(2),
        "a feed that rested missed its page's ask"
    );
}
