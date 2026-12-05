//! What a watch a worker's session opens is first sent: the latest of
//! what the session itself may hear, after its marker, however much
//! the node took for others meanwhile, read while the node answers
//! everyone else. And what becomes of a watch that leaves as that
//! state is read: let go at once, and said on the log once a minute.

use super::*;

// A watch's first state was cut to the latest the node held for
// anyone and only then to what its session hears, so a session whose
// watch opened again, as after a harness's reload or a socket slow to
// take a line, lost each word sent it meanwhile once more than it
// asked for had since gone to others, with no word to it or to
// whoever sent them.
#[tokio::test]
async fn a_watchs_first_state_holds_its_sessions_latest_however_much_went_to_others() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let worker = dir.path().join("worker").join("socket");
    let (stop, node) = alone_with(&store, &socket, worker_beside(dir.path(), own_uid()));
    let held = store.clone();
    tokio::task::spawn_blocking(move || {
        let mut present = Client::connect(&worker);
        let mut said = presence("01b5", "7WRKR5");
        said["groups"] = json!(["#repo/mycelium"]);
        let asked = present.ask(&json!({"Presence": {"presence": said}}));
        assert_eq!(asked, json!({"Ok": "Present"}));

        let now = jiff::Timestamp::now();
        let said_here = |tail: &str, to: &str, ends: Option<&str>| {
            let id = format!("{}-P9R1KI-1-{tail}", now.as_millisecond());
            let mut body = json!({
                "v": 1, "id": id, "at": now.to_string(), "from": "P9R1KI",
                "to": [to], "text": "a word",
            });
            if let Some(hold) = ends {
                body["re"] = json!(hold);
                body["endsHold"] = json!(true);
            }
            held.send_here(&id, body);
            id
        };
        let listed = said_here("0", "#repo/mycelium", None);
        let first = said_here("a", "@7WRKR5", None);
        let second = said_here("b", "@7WRKR5", None);
        let anothers = said_here("c", "@16V6F4", None);
        said_here("d", "@16V6F4", None);
        // Our round on this (000052 F1, F4): the end of a hold between
        // two others is judged only as it is written, so it stood in
        // the count and took a word's place there.
        for tail in ["e", "f"] {
            said_here(tail, "@16V6F4", Some(&anothers));
        }
        let last = said_here("g", "@7WRKR5", None);

        let state = |ask: Value| {
            let mut watch = Client::connect(&worker).patient(Duration::from_secs(10));
            assert_eq!(watch.ask(&json!({"Watch": ask})), json!({"Ok": "Watching"}));
            let state = watch.next();
            let messages = state["MessagesChanged"]["messages"].as_array().cloned();
            let ids: Vec<String> = (messages.expect("a first state").iter())
                .filter_map(|message| message["id"].as_str().map(str::to_owned))
                .collect();
            ids
        };
        // The node reads each as its store says it came, so the last
        // heard is all of them read.
        let began = Instant::now();
        while !state(json!({"session": "01b5", "recent": 100})).contains(&last) {
            assert!(
                began.elapsed() < Duration::from_secs(10),
                "the node read what was said"
            );
            std::thread::yield_now();
        }
        assert_eq!(
            state(json!({"session": "01b5", "recent": 2})),
            [second.clone(), last.clone()],
            "its own latest two, though four went to another between them, two \
             of them ends of a hold"
        );
        assert_eq!(
            state(json!({"session": "01b5", "recent": 1, "groups": "repo.*"})),
            [listed],
            "the latest of the groups it asked for, though its own came since"
        );
        assert_eq!(
            state(json!({"session": "01b5", "recent": 3, "since": first})),
            [second.clone(), last.clone()],
            "what came after its marker, of its own"
        );
        assert_eq!(
            state(json!({"session": "01b5", "since": first})),
            [second, last],
            "and with no count named, as a watch opened again asks"
        );
    })
    .await
    .expect("the worker's run");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// Our round on #945 (F15, F18, F19, F21): an end of a hold that
// reaches a session only by the hold it ends was kept in a first state
// uncounted, but only as many as the count asked, of anyone's, before
// any was judged: so ends of holds between others took the places and
// a session was sent the machine's hold without its end, to stay
// parked on a hold that was over.
#[tokio::test]
async fn a_watchs_first_state_holds_the_end_of_its_hold_whatever_others_ended() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let worker = dir.path().join("worker").join("socket");
    let (stop, node) = alone_with(&store, &socket, worker_beside(dir.path(), own_uid()));
    let held = store.clone();
    tokio::task::spawn_blocking(move || {
        let mut present = Client::connect(&worker);
        let said = json!({"Presence": {"presence": presence("01b6", "7WRKR6")}});
        assert_eq!(present.ask(&said), json!({"Ok": "Present"}));

        let now = jiff::Timestamp::now();
        let said_here = |tail: &str, to: &str, more: Value| {
            let id = format!("{}-P9R1KI-1-{tail}", now.as_millisecond());
            let mut body = json!({
                "v": 1, "id": id, "at": now.to_string(), "from": "P9R1KI",
                "to": [to], "text": "a restart",
            });
            for (field, value) in more.as_object().into_iter().flatten() {
                body[field] = value.clone();
            }
            held.send_here(&id, body);
            id
        };
        let parking = said_here("a", "#machine", json!({"intent": "hold"}));
        let end = said_here("b", "@16V6F4", json!({"re": parking, "endsHold": true}));
        let anothers = said_here("c", "@16V6F4", json!({"intent": "hold"}));
        for tail in ["d", "e"] {
            said_here(tail, "@16V6F4", json!({"re": anothers, "endsHold": true}));
        }
        let last = said_here("f", "@7WRKR6", json!({}));

        let state = |ask: Value| {
            let mut watch = Client::connect(&worker).patient(Duration::from_secs(10));
            assert_eq!(watch.ask(&json!({"Watch": ask})), json!({"Ok": "Watching"}));
            let state = watch.next();
            let messages = state["MessagesChanged"]["messages"].as_array().cloned();
            let ids: Vec<String> = (messages.expect("a first state").iter())
                .filter_map(|message| message["id"].as_str().map(str::to_owned))
                .collect();
            ids
        };
        let began = Instant::now();
        while !state(json!({"session": "01b6", "recent": 100})).contains(&last) {
            assert!(
                began.elapsed() < Duration::from_secs(10),
                "the node read what was said"
            );
            std::thread::yield_now();
        }
        assert_eq!(
            state(json!({"session": "01b6", "recent": 2})),
            [parking.clone(), end.clone(), last.clone()],
            "the hold, its end though two between others came since, and its own word"
        );
        // Our round on #953 (000055): what holds already, pinned. A
        // marker at the hold or past it leaves its end heard, by the
        // hold it answers, and nothing at or before the marker.
        assert_eq!(
            state(json!({"session": "01b6", "recent": 2, "since": parking})),
            [end.clone(), last.clone()],
            "after a marker at the hold, its end is heard still"
        );
        assert_eq!(
            state(json!({"session": "01b6", "recent": 2, "since": end})),
            std::slice::from_ref(&last),
            "and after one at its end, only what came since"
        );
        // A second end of the hold is heard as the first is, counting
        // for nothing, and one sent the session itself counts as any
        // word sent it does.
        let more = json!({"re": parking, "endsHold": true});
        let again = said_here("g", "@16V6F4", more.clone());
        let own = said_here("h", "@7WRKR6", more);
        let began = Instant::now();
        while !state(json!({"session": "01b6", "recent": 100})).contains(&own) {
            assert!(
                began.elapsed() < Duration::from_secs(10),
                "the node read what was said"
            );
            std::thread::yield_now();
        }
        assert_eq!(
            state(json!({"session": "01b6", "recent": 2})),
            [last.clone(), again.clone(), own.clone()],
            "its own end counts, and the other's between takes no place"
        );
        assert_eq!(
            state(json!({"session": "01b6", "recent": 3})),
            [parking, end, last, again, own],
            "and both ends between others are heard beside the hold"
        );
    })
    .await
    .expect("the worker's run");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// The follow-up to #953: a watch's first state read each message it
// holds on the node's one thread, a thousand files for a watch opened
// again from a marker. So while a disk was slow to open them the node
// answered nobody, a person's own asks among them.
#[tokio::test]
async fn a_watchs_first_state_is_read_while_the_node_answers_others() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let worker = dir.path().join("worker").join("socket");
    let (stop, node) = alone_with(&store, &socket, worker_beside(dir.path(), own_uid()));
    let held = store.clone();
    tokio::task::spawn_blocking(move || {
        let mut present = Client::connect(&worker);
        let said = json!({"Presence": {"presence": presence("01b7", "7WRKR7")}});
        assert_eq!(present.ask(&said), json!({"Ok": "Present"}));

        let now = jiff::Timestamp::now();
        let word = format!("{}-P9R1KI-1-a", now.as_millisecond());
        let body = json!({
            "v": 1, "id": word, "at": now.to_string(), "from": "P9R1KI",
            "to": ["@7WRKR7"], "text": "a word",
        });
        held.send_here(&word, body);

        let watching = |recent: usize| {
            let mut watch = Client::connect(&worker).patient(Duration::from_secs(10));
            let asked = json!({"Watch": {"session": "01b7", "recent": recent}});
            assert_eq!(watch.ask(&asked), json!({"Ok": "Watching"}));
            watch
        };
        let first = |watch: &mut Client| {
            let state = watch.next();
            let messages = state["MessagesChanged"]["messages"].as_array().cloned();
            let ids: Vec<String> = (messages.expect("a first state").iter())
                .filter_map(|message| message["id"].as_str().map(str::to_owned))
                .collect();
            ids
        };
        let began = Instant::now();
        while !first(&mut watching(1)).contains(&word) {
            assert!(
                began.elapsed() < Duration::from_secs(10),
                "the node read what was said"
            );
            std::thread::yield_now();
        }

        // Let go as this ends, however it ends, so a node that waits
        // on a read is let on and the test fails rather than hangs.
        let reads = held.hold_reads();
        let mut slow = watching(1);
        assert_eq!(
            first(&mut watching(0)),
            Vec::<String>::new(),
            "another watch is answered while the first reads its messages"
        );
        // Our round on that (000007 F1, F7, F8): a word that lands
        // while the state is read is in no state and lost by none.
        let later = format!("{}-P9R1KI-1-b", now.as_millisecond());
        let body = json!({
            "v": 1, "id": later, "at": now.to_string(), "from": "P9R1KI",
            "to": ["@7WRKR7"], "text": "a later word",
        });
        held.send_here(&later, body);
        drop(reads);
        assert_eq!(
            first(&mut slow),
            [word],
            "and the first is sent its state once the store gives it"
        );
        assert_eq!(
            slow.next()["Message"]["message"]["id"],
            json!(later),
            "then the word that landed as it was read, after the state"
        );
    })
    .await
    .expect("the worker's run");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// Our round on #986 (000007 F3, F10, F13, F16): a session that hung
// up while its first state was read was heard only once the read was
// over. So on a disk slow to open files, each watch a harness opened
// and left kept its place among the node's watches and a thread
// reading up to a thousand files for nobody.
#[tokio::test]
async fn a_watch_left_as_its_first_state_is_read_is_let_go_at_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let worker = dir.path().join("worker").join("socket");
    let (stop, node) = alone_with(&store, &socket, worker_beside(dir.path(), own_uid()));
    let watching = |worker: &Path| {
        let mut watch = Client::connect(worker).patient(Duration::from_secs(10));
        let asked = json!({"Watch": {"session": "01b8", "recent": 2}});
        assert_eq!(watch.ask(&asked), json!({"Ok": "Watching"}));
        watch
    };
    let first = |watch: &mut Client| {
        let state = watch.next();
        let messages = state["MessagesChanged"]["messages"].as_array().cloned();
        let ids: Vec<String> = (messages.expect("a first state").iter())
            .filter_map(|message| message["id"].as_str().map(str::to_owned))
            .collect();
        ids
    };
    let (held, at) = (store.clone(), worker.clone());
    let (present, words, reads, read) = tokio::task::spawn_blocking(move || {
        let mut present = Client::connect(&at);
        let said = json!({"Presence": {"presence": presence("01b8", "7WRKR8")}});
        assert_eq!(present.ask(&said), json!({"Ok": "Present"}));

        let now = jiff::Timestamp::now();
        let words = ["a", "b"].map(|tail| {
            let id = format!("{}-P9R1KI-1-{tail}", now.as_millisecond());
            let body = json!({
                "v": 1, "id": id, "at": now.to_string(), "from": "P9R1KI",
                "to": ["@7WRKR8"], "text": "a word",
            });
            held.send_here(&id, body);
            id
        });
        let began = Instant::now();
        while first(&mut watching(&at)) != words {
            assert!(
                began.elapsed() < Duration::from_secs(10),
                "the node read what was said"
            );
            std::thread::yield_now();
        }

        // Let go as the test ends, however it ends, so a node that
        // waits on a read is let on and the test fails rather than
        // hangs.
        let read = held.messages_read();
        let reads = held.hold_reads();
        drop(watching(&at));
        (present, words, reads, read)
    })
    .await
    .expect("the worker's run");

    // The node says so on its own thread, which is this one.
    let began = Instant::now();
    let left = "a worker's watch for 01b8 left as its first state was read";
    while !(crate::lines::said().iter()).any(|line| line.starts_with(left)) {
        assert!(
            began.elapsed() < Duration::from_secs(5),
            "its leaving is heard while the store still holds the read: {:?}",
            crate::lines::said()
        );
        tokio::time::sleep(Duration::from_millis(5)).await;
    }

    let held = store.clone();
    tokio::task::spawn_blocking(move || {
        drop(reads);
        assert_eq!(
            first(&mut watching(&worker)),
            words,
            "a watch opened again is sent its state"
        );
        // The watch that left was reading one file at most as it was
        // heard, and the watch after it read two.
        assert!(
            held.messages_read() <= read + 3,
            "the read nobody waits for stops at the file it is in: {} since",
            held.messages_read() - read
        );
        drop(present);
    })
    .await
    .expect("the worker's run");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// Our round on #997 (000010 F1, F2, F12): the line saying a watch left
// as its first state was read was said of each one, so a worker that
// opened watches and left them filled its node's log, where what else
// a worker has the node say is paced; and no test held a client that
// says something more as its state is read.
#[tokio::test]
async fn watches_left_as_their_state_is_read_are_said_once_a_minute() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let worker = dir.path().join("worker").join("socket");
    let (stop, node) = alone_with(&store, &socket, worker_beside(dir.path(), own_uid()));
    let (held, at) = (store.clone(), worker.clone());
    let (present, reads) = tokio::task::spawn_blocking(move || {
        let mut present = Client::connect(&at);
        let said = json!({"Presence": {"presence": presence("01b8", "7WRKR8")}});
        assert_eq!(present.ask(&said), json!({"Ok": "Present"}));

        let now = jiff::Timestamp::now();
        let id = format!("{}-P9R1KI-1-a", now.as_millisecond());
        let body = json!({
            "v": 1, "id": id, "at": now.to_string(), "from": "P9R1KI",
            "to": ["@7WRKR8"], "text": "a word",
        });
        held.send_here(&id, body);
        let began = Instant::now();
        loop {
            let state = watching_01b8(&at).next();
            if state["MessagesChanged"]["messages"][0]["id"] == json!(id) {
                break;
            }
            assert!(
                began.elapsed() < Duration::from_secs(10),
                "the node read what was said"
            );
            std::thread::yield_now();
        }

        // Each says something more while the store holds its read, and
        // is hung up on as one that says it later is: the node has
        // heard both leave by then. This is what holds that a client
        // which says more mid-read is let go (#997's F2), whatever is
        // made of the log's pace below.
        let reads = held.hold_reads();
        for which in ["the first", "the second"] {
            leaves_mid_read(&at, which);
        }
        (present, reads)
    })
    .await
    .expect("the worker's run");

    // The node says so on its own thread, which is this one.
    let left = "a worker's watch for 01b8 left as its first state was read";
    let said = crate::lines::said();
    let lines: Vec<&String> = (said.iter())
        .filter(|line| line.starts_with(left))
        .collect();
    assert_eq!(
        lines.len(),
        1,
        "two left within a minute and one is said: {said:?}"
    );

    tokio::task::spawn_blocking(move || {
        drop(reads);
        drop(present);
    })
    .await
    .expect("the worker's run");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// Our rounds on #1017 (000014 H2, H7, H15; 000015 1 to 4, 6, 7): every
// watch in the test below is for one session, so "named as the last"
// held for whichever session the node kept; and one that left at the
// minute's edge, ahead of the count, took the count onto its own line
// and named none of theirs. Held here over instants, a session each:
// the count names the last to leave, and one that leaves while any
// wait to be counted is counted with them, whatever the time.
#[test]
fn watches_left_unsaid_name_the_last_to_leave_whoever_left_first_or_at_the_edge() {
    use super::super::watch::{Leaving, Left};
    let began = tokio::time::Instant::now();
    let at = |seconds: u64| began + Duration::from_secs(seconds);
    let unsaid = |leaving: &Leaving| matches!(leaving, Leaving::Later(_) | Leaving::Counted);
    let named = |count: u64, last: &str| Some((count, last.to_owned()));
    let mut left = Left::default();

    assert!(!unsaid(&left.says(at(0), "01a0")), "the first is said");
    assert_eq!(
        left.says(at(1), "01b1"),
        Leaving::Later(Duration::from_secs(59)),
        "the next goes unsaid, until the minute since that line is over"
    );
    assert_eq!(left.says(at(2), "01c2"), Leaving::Counted);
    assert_eq!(left.over(at(59)), None, "none is said inside the minute");
    assert_eq!(
        left.says(at(60), "01d3"),
        Leaving::Counted,
        "one that leaves at the minute's edge, ahead of the count, is counted with them"
    );
    assert_eq!(
        left.over(at(60)),
        named(3, "01d3"),
        "and the count names the last to leave, not the first that went unsaid"
    );
    assert_eq!(left.over(at(61)), None, "once said, they aren't again");

    assert_eq!(
        left.says(at(90), "01e4"),
        Leaving::Later(Duration::from_secs(30)),
        "the minute after is paced from the count's line"
    );
    assert_eq!(
        left.over(at(120)),
        named(1, "01e4"),
        "and its count names its own last, none of the minute before"
    );
    assert!(
        !unsaid(&left.says(at(180), "01f5")),
        "one that leaves a minute after a count is said"
    );
    assert_eq!(left.over(at(240)), None, "and none is counted after it");
}

/// A watch for 01b8 opened at `worker`, answered that it watches.
fn watching_01b8(worker: &Path) -> Client {
    let mut watch = Client::connect(worker).patient(Duration::from_secs(10));
    let asked = json!({"Watch": {"session": "01b8", "recent": 2}});
    assert_eq!(watch.ask(&asked), json!({"Ok": "Watching"}));
    watch
}

/// Opens a watch for 01b8 at `worker` that says something more while
/// the store holds its read, and is hung up on as one that says it
/// later is: the node has heard it leave by then.
fn leaves_mid_read(worker: &Path, which: &str) {
    let mut watch = watching_01b8(worker);
    watch.say(&json!("more"));
    let mut line = String::new();
    let read = watch.lines.read_line(&mut line);
    assert!(
        matches!(read, Ok(0)),
        "{which} is hung up on as it says more while its state is read, sent no state and \
         left waiting for none: {read:?}, {line:?}"
    );
}

/// The lines the node said on this thread that start with `start`.
fn said_starting(start: &str) -> Vec<String> {
    let mut said = crate::lines::said();
    said.retain(|line| line.starts_with(start));
    said
}

/// The lines the node said on this thread that count watches left
/// unsaid, whatever their count.
fn said_counting() -> Vec<String> {
    let counts = " more of this node's workers' watches left as their first state was read";
    let mut said = crate::lines::said();
    said.retain(|line| line.contains(counts));
    said
}

/// Moves a paused clock on by `seconds` and lets the node's tasks run.
/// The clock moves only here: the reads the store holds are blocking
/// tasks still out, and tokio moves no paused clock by itself while
/// one is. So nothing waits on time, and a task the clock woke needs
/// only turns of the one thread to say its line, two as counted and
/// eight given.
async fn a_clock_on(seconds: u64) {
    tokio::time::advance(Duration::from_secs(seconds)).await;
    for _ in 0..8 {
        tokio::task::yield_now().await;
    }
}

// Our round on #1007 (000011 F1, F2, F3): the pace was pinned inside
// one instant, so nothing held that a line is said again a minute on;
// those that left unsaid reached the log only with a later one that
// left, hours on or never; and their count read as the one session's.
// They are said by their count once the minute is over, as the
// node's, and the minute after is paced from that line. Round 000014
// on this change (H1, H3): one that leaves inside the minute after
// that line must wait for its own count, and that count names the
// last session, so a worker that keeps leaving is named each minute.
#[tokio::test(start_paused = true)]
async fn watches_left_unsaid_are_said_by_their_count_once_their_minute_is_over() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let worker = dir.path().join("worker").join("socket");
    let (stop, node) = alone_with(&store, &socket, worker_beside(dir.path(), own_uid()));
    let (held, at) = (store.clone(), worker.clone());
    let (present, reads) = tokio::task::spawn_blocking(move || {
        let mut present = Client::connect(&at);
        let said = json!({"Presence": {"presence": presence("01b8", "7WRKR8")}});
        assert_eq!(present.ask(&said), json!({"Ok": "Present"}));
        let now = jiff::Timestamp::now();
        let id = format!("{}-P9R1KI-1-a", now.as_millisecond());
        let body = json!({
            "v": 1, "id": id, "at": now.to_string(), "from": "P9R1KI",
            "to": ["@7WRKR8"], "text": "a word",
        });
        held.send_here(&id, body);
        let began = Instant::now();
        while watching_01b8(&at).next()["MessagesChanged"]["messages"][0]["id"] != json!(id) {
            assert!(
                began.elapsed() < Duration::from_secs(10),
                "the node read what was said"
            );
            std::thread::yield_now();
        }
        let reads = held.hold_reads();
        for which in ["the first", "the second", "the third"] {
            leaves_mid_read(&at, which);
        }
        (present, reads)
    })
    .await
    .expect("the worker's run");

    let left = "a worker's watch for 01b8 left as its first state was read";
    let more = |count: u8| {
        format!(
            "{count} more of this node's workers' watches left as their first state was read in \
             the minute now over, the last for 01b8"
        )
    };
    assert_eq!(said_starting(left).len(), 1, "three left and one is said");
    a_clock_on(59).await;
    assert_eq!(
        said_counting(),
        Vec::<String>::new(),
        "the two unsaid aren't said before the minute is over"
    );
    a_clock_on(1).await;
    assert_eq!(
        said_counting(),
        vec![more(2)],
        "the minute over, the two unsaid are said by their count, as the node's"
    );

    // The minute after is paced from that line: one that leaves half
    // a minute on, a minute and a half after the first, is unsaid, and
    // is counted once that minute is over and no sooner.
    a_clock_on(30).await;
    let at = worker.clone();
    tokio::task::spawn_blocking(move || leaves_mid_read(&at, "the fourth"))
        .await
        .expect("the worker's run");
    a_clock_on(29).await;
    let said = (said_starting(left), said_counting());
    assert_eq!(
        (said.0.len(), said.1.len()),
        (1, 1),
        "one that leaves inside the minute after the count is said by no line yet: {said:?}"
    );
    a_clock_on(1).await;
    assert_eq!(
        said_counting(),
        vec![more(2), more(1)],
        "and is counted once that minute is over, named as the last"
    );

    // One that leaves a minute after that count is said, and counts
    // none said already.
    a_clock_on(60).await;
    let at = worker.clone();
    tokio::task::spawn_blocking(move || leaves_mid_read(&at, "the fifth"))
        .await
        .expect("the worker's run");
    let said = said_starting(left);
    assert_eq!(
        said.len(),
        2,
        "one that leaves a minute on is said: {said:?}"
    );
    assert!(
        said[1].ends_with("seconds in"),
        "and counts none said already: {said:?}"
    );

    tokio::task::spawn_blocking(move || {
        drop(reads);
        drop(present);
    })
    .await
    .expect("the worker's run");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}
