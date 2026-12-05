//! What a watch a worker's session opens is first sent: the latest of
//! what the session itself may hear, after its marker, however much
//! the node took for others meanwhile, read while the node answers
//! everyone else.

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
        let first = |mut watch: Client| {
            let state = watch.next();
            let messages = state["MessagesChanged"]["messages"].as_array().cloned();
            let ids: Vec<String> = (messages.expect("a first state").iter())
                .filter_map(|message| message["id"].as_str().map(str::to_owned))
                .collect();
            ids
        };
        let began = Instant::now();
        while !first(watching(1)).contains(&word) {
            assert!(
                began.elapsed() < Duration::from_secs(10),
                "the node read what was said"
            );
            std::thread::yield_now();
        }

        // Let go as this ends, however it ends, so a node that waits
        // on a read is let on and the test fails rather than hangs.
        let reads = held.hold_reads();
        let slow = watching(1);
        assert_eq!(
            first(watching(0)),
            Vec::<String>::new(),
            "another watch is answered while the first reads its messages"
        );
        drop(reads);
        assert_eq!(
            first(slow),
            [word],
            "and the first is sent its state once the store gives it"
        );
    })
    .await
    .expect("the worker's run");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}
