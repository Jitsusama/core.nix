//! The groups a worker's session says to and hears: any group of the
//! mesh's but the machine's, a whole kind named alone and the
//! receptors' network, heard by what its presence lists now, the first
//! few of the mesh's shape, which the presence kept lists as the mesh
//! writes them.

use super::*;

// A lane on a cloud machine works with cells of other quests: the cell
// that orchestrates it, those of its repository, and any group it
// joined. Its node let it say only to peers by address and to its own
// quest, so what it said to any other group was refused (ruled open on
// 4 December 2026: a worker says to any group, and still steers none).
#[test]
fn a_worker_says_to_any_group_of_the_mesh() {
    let to = ["#quest/wcjqsg", "#repo/mycelium", "#orchestration/wcjqsg"];
    for intent in ["fyi", "question", "finding"] {
        let (_, body) = rebuilt(&message(NOW, &to, intent), &holding(), PID, NOW)
            .expect("a message a worker may say");
        assert_eq!(body["to"], json!(to));
        assert_eq!(body["intent"], intent);
    }
    // Our round on #793 (F33): a group is written as the mesh writes
    // it, however the session spelled it, so the file, the link and a
    // watch agree on which it is. And F31: a group of one part that
    // sessions join by name is said to like any. Our round on #802
    // (F42): one of 128 bytes, the longest a group may be, is said to.
    let longest = format!("#repo/{}", "r".repeat(122));
    let spelled = [
        "#Repo.Mycelium",
        "#Quest/WCJQSG/Kp0l6a",
        "#harness",
        "@P9R1KI",
        longest.as_str(),
    ];
    let (_, body) = rebuilt(&message(NOW, &spelled, "fyi"), &holding(), PID, NOW)
        .expect("a message a worker may say");
    assert_eq!(
        body["to"],
        json!([
            "#repo/mycelium",
            "#quest/wcjqsg/kp0l6a",
            "#harness",
            "@P9R1KI",
            longest
        ])
    );
    // Our round on #819 (F40): each it goes to is said once, however
    // often and however spelled, and 64 of them are said to.
    let twice = ["#Repo.Mycelium", "#repo/mycelium", "@P9R1KI", "@P9R1KI"];
    let (_, body) = rebuilt(&message(NOW, &twice, "fyi"), &holding(), PID, NOW)
        .expect("a message a worker may say");
    assert_eq!(body["to"], json!(["#repo/mycelium", "@P9R1KI"]));
    let most: Vec<String> = (0..64).map(|n| format!("#repo/r{n}")).collect();
    let most: Vec<&str> = most.iter().map(String::as_str).collect();
    let (_, body) = rebuilt(&message(NOW, &most, "fyi"), &holding(), PID, NOW)
        .expect("a message to the most a worker may say to");
    assert_eq!(body["to"].as_array().map(Vec::len), Some(64));
}

// Our round on #802 (F38): hearing a group hands a session the ids of
// others' questions there, and what waits on an answer takes one for
// withdrawn on a `supersedes` naming it, whoever said so.
#[test]
fn a_worker_withdraws_only_a_message_of_its_own() {
    let mut said = message(NOW, &["#repo/mycelium"], "fyi");
    said["supersedes"] = json!("17-7wrkr1-42-ab1");
    let (_, body) = rebuilt(&said, &holding(), PID, NOW).expect("one of its own");
    assert_eq!(body["supersedes"], "17-7wrkr1-42-ab1");
    for anothers in ["17-P9R1KI-42-ab1", "17-7WRKR1X-42-ab1", "no id"] {
        said["supersedes"] = json!(anothers);
        let refused = rebuilt(&said, &holding(), PID, NOW).expect_err("another's");
        assert!(refused.contains("withdraws only what it said"), "{refused}");
    }
    // Our round on #819 (F33): a session writes its presence as it
    // likes, so a name it merely lists, as one of a session this node
    // doesn't know, let it withdraw that session's question. It
    // withdraws what the name it speaks as said.
    let mut listing = presence("01b2", "7WRKR1");
    listing["addresses"] = json!(["7WRKR1", "P9R1KI"]);
    let listing = holding_of(&listing).expect("a presence of a session");
    said["supersedes"] = json!("17-P9R1KI-42-ab1");
    let refused = rebuilt(&said, &listing, PID, NOW).expect_err("a name it lists");
    assert!(refused.contains("isn't from 7WRKR1"), "{refused}");
}

// Our round on #793 (F37): no test said a group through the socket,
// so the lift was shown only below it. What goes to a group of
// another's is kept, and what goes to the machine's, or answers what
// it said, is refused, saying the one way to answer.
#[tokio::test]
async fn a_worker_says_to_a_group_and_never_the_machines_through_the_node() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let worker = dir.path().join("worker").join("socket");
    let (stop, node) = alone_with(&store, &socket, worker_beside(dir.path(), own_uid()));
    let held = store.clone();
    tokio::task::spawn_blocking(move || {
        let mut present = Client::connect(&worker);
        let asked = present.ask(&json!({"Presence": {"presence": presence("01b2", "7WRKR1")}}));
        assert_eq!(asked, json!({"Ok": "Present"}));

        let now = jiff::Timestamp::now().as_millisecond();
        let to_group = message(now, &["#Repo.Mycelium"], "fyi");
        let sent = present.ask(&json!({"Send": {"message": to_group}}));
        let kept = format!("{now}-7WRKR1-4242-ab12cd");
        assert_eq!(sent["Ok"]["Sent"]["id"], json!(kept), "{sent}");
        assert_eq!(
            held.message(&kept).expect("what it said to a group")["to"],
            json!(["#repo/mycelium"]),
            "as the mesh writes the group"
        );

        let to_machine = message(now + 1, &["#machine"], "fyi");
        let refused = present.ask(&json!({"Send": {"message": to_machine}}));
        let why = refused["Err"].as_str().unwrap_or_default();
        assert!(why.contains("whole machine's"), "{refused}");
        // Our round on #819 (F39): it answers nothing, so it is told
        // no way to answer.
        assert!(!why.contains("naming none it answers"), "{refused}");

        let said_there = format!("{now}-P9R1KI-1-b");
        held.send_here(
            &said_there,
            json!({
                "v": 1, "id": said_there, "from": "P9R1KI", "to": ["#machine"],
                "intent": "hold", "text": "a restart",
            }),
        );
        let mut answering = message(now + 2, &["@P9R1KI"], "fyi");
        answering["re"] = json!(said_there);
        let refused = present.ask(&json!({"Send": {"message": answering}}));
        let why = refused["Err"].as_str().unwrap_or_default();
        assert!(why.contains("naming none it answers"), "{refused}");
    })
    .await
    .expect("the worker's run");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// A watch judged by the presence its session held as it began, so a
// group the session joined after was never heard on it.
#[tokio::test]
async fn a_watch_hears_a_group_its_session_joined_since_it_began() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let worker = dir.path().join("worker").join("socket");
    let (stop, node) = alone_with(&store, &socket, worker_beside(dir.path(), own_uid()));
    let held = store.clone();
    tokio::task::spawn_blocking(move || {
        let mut present = Client::connect(&worker);
        let mut said = presence("01b2", "7WRKR1");
        let asked = present.ask(&json!({"Presence": {"presence": said}}));
        assert_eq!(asked, json!({"Ok": "Present"}));
        let mut watch = Client::connect(&worker).patient(Duration::from_secs(10));
        let watching = watch.ask(&json!({"Watch": {"session": "01b2"}}));
        assert_eq!(watching, json!({"Ok": "Watching"}));
        assert_eq!(watch.next(), json!({"MessagesChanged": {"messages": []}}));

        said["groups"] = json!(["#orchestration/wcjqsg"]);
        let asked = present.ask(&json!({"Presence": {"presence": said}}));
        assert_eq!(asked, json!({"Ok": "Present"}));
        let now = jiff::Timestamp::now();
        let id = format!("{}-P9R1KI-1-a", now.as_millisecond());
        held.send_here(
            &id,
            json!({
                "v": 1, "id": id, "at": now.to_string(), "from": "P9R1KI",
                "to": ["#orchestration/wcjqsg"], "intent": "pivot", "text": "turn",
            }),
        );
        let heard = watch.next();
        assert_eq!(
            heard["Message"]["message"]["id"],
            json!(id),
            "its orchestrator's pivot isn't heard: {heard}"
        );

        // Our round on #793 (F36): the watch hears as the session
        // holds now in what it left too. One that kept what it once
        // listed would hear a group its session left, for as long as
        // the watch lived.
        said["groups"] = json!([]);
        let asked = present.ask(&json!({"Presence": {"presence": said}}));
        assert_eq!(asked, json!({"Ok": "Present"}));
        let said_to = |n: u8, to: &str| {
            let id = format!("{}-P9R1KI-1-{n}", now.as_millisecond());
            held.send_here(
                &id,
                json!({
                    "v": 1, "id": id, "at": now.to_string(), "from": "P9R1KI",
                    "to": [to], "intent": "fyi", "text": "more",
                }),
            );
            id
        };
        said_to(1, "#orchestration/wcjqsg");
        let by_address = said_to(2, "@7WRKR1");
        let heard = watch.next();
        assert_eq!(
            heard["Message"]["message"]["id"],
            json!(by_address),
            "what went to a group it left is heard: {heard}"
        );
    })
    .await
    .expect("the worker's run");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// A lane on a cloud machine heard only what went to its own addresses
// and its own quest, so a pivot its orchestrator sent its orchestration
// never reached it, nor anything said to its repository's group.
#[test]
fn a_watch_hears_the_groups_its_presence_lists() {
    let mut present = presence("01b2", "7WRKR1");
    present["groups"] = json!([
        "#orchestration/wcjqsg",
        "#quest/wcjqsg/kp0l6a",
        "#Repo/Mycelium",
        "#peer/p9r1ki",
        "#peer/p9r1ki/under",
        "@4UHC5Q",
        7,
        "#quest/abc123/def456",
    ]);
    let watch = Watch {
        holding: holding_of(&present).expect("a presence of a session"),
        client: (1, None),
        groups: None,
        since: None,
    };
    let to = |to: &str| -> Message {
        let group = mesh::group_for(to).expect("a group");
        serde_json::from_value(json!({
            "id": "21-P9R1KI-1-a", "at": "", "from": "P9R1KI", "groups": [group],
            "intent": "pivot", "text": ""
        }))
        .expect("a message")
    };
    for heard in [
        "#orchestration/wcjqsg",
        "#quest/wcjqsg/kp0l6a",
        "#quest/wcjqsg",
        "#quest/kp0l6a",
        // Our round on #793 (F35): a quest it lists, named anywhere
        // down another's chain, which only the mesh's rule for quests
        // hears.
        "#quest/other/wcjqsg",
        // Our round on #802 (F51): a chain it lists that isn't its own
        // quest's, heard by each quest the chain names.
        "#quest/def456",
        "#quest/abc123",
        "#repo/mycelium",
        // The group above one it lists, as the mesh judges who hears.
        "#repo",
        // Its own machine's, which every session there hears, listed
        // or not: a hold before a restart is said there.
        "#machine",
        "#all",
        "#global",
        "@7WRKR1",
    ] {
        assert!(watch.reaches(&to(heard)), "{heard} isn't heard");
    }
    for unheard in [
        "#orchestration/other",
        "#quest/wcjqsg/other",
        "#repo/core",
        // F35: what is below a group it lists isn't its to hear, or a
        // session listing a repository would hear every group under it.
        "#repo/mycelium/link",
        "#orchestration/wcjqsg/sub",
        "#quest/abc123/other",
        "#peer/p9r1ki/under",
        "@P9R1KI",
        "@4UHC5Q",
    ] {
        assert!(!watch.reaches(&to(unheard)), "{unheard} is heard");
    }

    // What the watch asked for narrows it still.
    let narrowed = Watch {
        groups: Some(Pattern::new("repo.*").expect("a pattern")),
        ..watch
    };
    assert!(narrowed.reaches(&to("#repo/mycelium")), "what it asked for");
    assert!(
        !narrowed.reaches(&to("#orchestration/wcjqsg")),
        "what it didn't ask for"
    );
}

// Our round on #793 (F34, F39): the bound on what a presence lists
// had no test, so dropping it, counting what doesn't read against it,
// or miscounting it passed. The first 64 of the mesh's shape count,
// whatever else is listed among them, each no longer than 128 bytes.
#[test]
fn only_the_first_groups_a_presence_lists_of_the_meshs_shape_count() {
    let mut listed = vec![
        json!("repo/unmarked"),
        json!("#"),
        json!(7),
        json!("#machine"),
        json!("@4UHC5Q"),
        json!(format!("#repo/{}", "r".repeat(123))),
        // Our round on #802 (F42): the longest a group may be counts.
        json!(format!("#repo/{}", "r".repeat(122))),
    ];
    listed.extend((1..=64).map(|n| json!(format!("#repo/r{n}"))));
    let mut present = presence("01b2", "7WRKR1");
    present["groups"] = json!(listed);
    let watch = Watch {
        holding: holding_of(&present).expect("a presence of a session"),
        client: (1, None),
        groups: None,
        since: None,
    };
    let to = |to: &str| -> Message {
        let group = mesh::group_for(to).expect("a group");
        serde_json::from_value(json!({
            "id": "21-P9R1KI-1-a", "at": "", "from": "P9R1KI", "groups": [group],
            "intent": "fyi", "text": ""
        }))
        .expect("a message")
    };
    assert!(
        watch.reaches(&to(&format!("#repo/{}", "r".repeat(122)))),
        "the first it lists, of 128 bytes"
    );
    assert!(watch.reaches(&to("#repo/r63")), "the 64th it lists");
    assert!(!watch.reaches(&to("#repo/r64")), "the 65th it lists");
    assert!(
        !watch.reaches(&to(&format!("#repo/{}", "r".repeat(123)))),
        "one of 129 bytes, longer than a group may be"
    );
}

// Our round on #802 (F37, F41, F43, F47): the watch counted and
// spelled a presence's groups its way while the presence kept, which a
// link reads to judge what to carry the session, listed them the
// session's way, so the two disagreed on what it was in, and the
// link's list had no bound. The presence kept lists what counts, as
// the mesh writes it; the log names the first that don't, and says so
// again only when there are more than it said before.
#[tokio::test]
async fn a_presence_is_kept_listing_the_groups_that_count_as_the_mesh_writes_them() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let worker = dir.path().join("worker").join("socket");
    let (stop, node) = alone_with(&store, &socket, worker_beside(dir.path(), own_uid()));
    let held = store.clone();
    tokio::task::spawn_blocking(move || {
        let mut present = Client::connect(&worker);
        let mut said = presence("01b2", "7WRKR1");
        // Our round on the answer (F32): each answer tells of as many
        // as don't count, the same the log counts below.
        let mut kept_listing = |groups: Value, uncounted: usize| {
            said["groups"] = groups;
            let asked = present.ask(&json!({"Presence": {"presence": said}}));
            assert_eq!(uncounted_told(&asked), uncounted, "{asked}");
            let kept = held
                .presences()
                .into_iter()
                .find(|kept| kept.session == "01b2");
            kept.expect("its presence, kept").body["groups"].clone()
        };
        let listed = json!([
            "#Repo.Mycelium",
            "#machine",
            "#repo/mycelium",
            "#peer/p9r1ki/under",
            7,
            format!("#a\nb{}", "x".repeat(60)),
            8,
            "#harness",
            9,
        ]);
        let kept = kept_listing(listed, 5);
        assert_eq!(
            kept,
            json!(["#repo/mycelium", "#harness"]),
            "what counts, once each, as the mesh writes it"
        );
        // Fewer that don't count, as many, then more: said of the
        // session a moment ago, none is said again. Our round on #819
        // (F38): nor is it over a connection made anew, where the
        // count began again and a line was the session's to write at
        // will.
        kept_listing(json!(["#peer/p9r1ki/under"]), 1);
        kept_listing(json!([7, 8, 9, 10, 11]), 5);
        let kept = kept_listing(json!([7, 8, 9, 10, 11, 12, "#harness"]), 6);
        assert_eq!(kept, json!(["#harness"]));
        // F43: one that lists no groups is kept listing none, and one
        // whose groups are no list is kept with none that count.
        let kept = kept_listing(json!("#harness"), 1);
        assert_eq!(kept, json!([]), "groups that are no list");
        drop(present);
        let began = Instant::now();
        while held.presences().iter().any(|kept| kept.session == "01b2") {
            assert!(
                began.elapsed() < Duration::from_secs(10),
                "the presence was never let go"
            );
            std::thread::sleep(Duration::from_millis(20));
        }
        let mut anew = Client::connect(&worker);
        let mut said = presence("01b2", "7WRKR1");
        let asked = anew.ask(&json!({"Presence": {"presence": said}}));
        assert_eq!(asked, json!({"Ok": "Present"}));
        let kept = (held.presences().into_iter()).find(|kept| kept.session == "01b2");
        let kept = kept.expect("its presence, kept");
        assert!(kept.body.get("groups").is_none(), "it listed none");
        said["groups"] = json!([1, 2, 3, 4, 5, 6, 7, 8]);
        let asked = anew.ask(&json!({"Presence": {"presence": said}}));
        assert_eq!(uncounted_told(&asked), 8, "{asked}");
    })
    .await
    .expect("the worker's run");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
    let said: Vec<String> = (crate::lines::said().into_iter())
        .filter(|line| line.contains("groups that don't count"))
        .collect();
    assert_eq!(said.len(), 1, "said once a minute of a session: {said:?}");
    // F43, F44: the first three alone, each as JSON writes it and cut
    // to 40 characters, so a word of any length or kind is one short
    // word of the line.
    let third = json!(format!("#a\nb{}", "x".repeat(60))).to_string();
    let third: String = third.chars().take(40).collect();
    assert!(
        third.starts_with("\"#a\\nbxxx"),
        "as JSON writes it: {third}"
    );
    // Our round on the answer (F42): each with why, in the words the
    // session is told, where the line gave one list of every reason.
    let shown = format!(
        "01b2 lists 5 groups that don't count, the first of them \"#peer/p9r1ki/under\" \
         (a peer's own, which only its address reaches), 7 (not a word), {third} (of no \
         shape the mesh reads);"
    );
    assert!(
        said[0].contains(&crate::declared::controls_escaped(&shown)),
        "{said:?}"
    );
}

// Our round on #802 (F39, F48): hearing the machine's group was shown
// only below the socket, and a watch that heard a hold said there
// never heard its end where that went to another by address, since it
// judged a message by where it went alone. What answers a word of the
// machine's group is heard as the word was.
#[tokio::test]
async fn a_watch_hears_what_the_machines_group_says_and_what_answers_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let worker = dir.path().join("worker").join("socket");
    let (stop, node) = alone_with(&store, &socket, worker_beside(dir.path(), own_uid()));
    let held = store.clone();
    tokio::task::spawn_blocking(move || {
        let mut present = Client::connect(&worker);
        let said = json!({"Presence": {"presence": presence("01b2", "7WRKR1")}});
        assert_eq!(present.ask(&said), json!({"Ok": "Present"}));
        let mut watch = Client::connect(&worker).patient(Duration::from_secs(10));
        let watching = watch.ask(&json!({"Watch": {"session": "01b2"}}));
        assert_eq!(watching, json!({"Ok": "Watching"}));
        assert_eq!(watch.next(), json!({"MessagesChanged": {"messages": []}}));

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
        let mut next = || watch.next()["Message"]["message"]["id"].clone();
        let parking = said_here("a", "#machine", json!({"intent": "hold"}));
        assert_eq!(next(), json!(parking), "a hold the machine's group said");
        let over = json!({"re": parking, "endsHold": true});
        let end = said_here("b", "@16V6F4", over);
        assert_eq!(next(), json!(end), "its end, sent to another by address");

        // What answers a word that went to another alone isn't its.
        // Our round on #819 (F32): nor is a reply to the hold that
        // ends none and goes to another by address, which is theirs.
        let aside = said_here("c", "@16V6F4", json!({}));
        said_here("d", "@16V6F4", json!({"re": aside}));
        said_here("f", "@16V6F4", json!({"re": parking}));
        let own = said_here("e", "@7WRKR1", json!({}));
        assert_eq!(next(), json!(own), "an answer to another's word is heard");
    })
    .await
    .expect("the worker's run");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// Our round on #819 (F34, F42): no test put a message through a
// watch's first state, which a client asks for again as its groups
// change, so that state could hold every message whoever it went to,
// or miss the end of a hold, and pass. Nor did any narrow a watch
// that hears the machine's group, so one narrowed to its repositories
// could be handed the end of a hold said to another.
#[tokio::test]
async fn a_watchs_first_state_holds_only_what_its_session_hears_and_asked_for() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let worker = dir.path().join("worker").join("socket");
    let (stop, node) = alone_with(&store, &socket, worker_beside(dir.path(), own_uid()));
    let held = store.clone();
    tokio::task::spawn_blocking(move || {
        let mut present = Client::connect(&worker);
        let mut said = presence("01b2", "7WRKR1");
        said["groups"] = json!(["#repo/mycelium"]);
        let asked = present.ask(&json!({"Presence": {"presence": said}}));
        assert_eq!(asked, json!({"Ok": "Present"}));

        let now = jiff::Timestamp::now();
        let said_here = |tail: &str, to: &str, more: Value| {
            let id = format!("{}-P9R1KI-1-{tail}", now.as_millisecond());
            let mut body = json!({
                "v": 1, "id": id, "at": now.to_string(), "from": "P9R1KI",
                "to": [to], "text": "a word",
            });
            for (field, value) in more.as_object().into_iter().flatten() {
                body[field] = value.clone();
            }
            held.send_here(&id, body);
            id
        };
        let listed = said_here("a", "#repo/mycelium", json!({}));
        said_here("b", "#repo/another", json!({}));
        let parking = said_here("c", "#machine", json!({"intent": "hold"}));
        let end = said_here("d", "@16V6F4", json!({"re": parking, "endsHold": true}));
        said_here("e", "@16V6F4", json!({"re": parking}));
        // Said last, to a group it lists, so it is the one a first
        // state is waited for, and nothing judged below is.
        let last = said_here("f", "#repo/mycelium", json!({}));

        let first = |groups: Option<&str>| {
            let mut watch = Client::connect(&worker).patient(Duration::from_secs(10));
            let mut ask = json!({"session": "01b2", "recent": 100});
            if let Some(groups) = groups {
                ask["groups"] = json!(groups);
            }
            assert_eq!(watch.ask(&json!({"Watch": ask})), json!({"Ok": "Watching"}));
            let state = watch.next();
            let messages = state["MessagesChanged"]["messages"].as_array().cloned();
            let mut ids: Vec<String> = (messages.expect("a first state").iter())
                .filter_map(|message| message["id"].as_str().map(str::to_owned))
                .collect();
            ids.sort();
            ids
        };
        // The node reads each as its store says it came, so the last
        // heard is all of them read: a first state asked sooner held
        // fewer, or none, and this failed on a busy machine.
        let began = Instant::now();
        while !first(None).contains(&last) {
            assert!(
                began.elapsed() < Duration::from_secs(10),
                "the node read what was said"
            );
            std::thread::yield_now();
        }
        assert_eq!(
            first(None),
            [listed.clone(), parking.clone(), end.clone(), last.clone()],
            "what went to a group it lists, the machine's hold and its end"
        );
        assert_eq!(
            first(Some("repo.*")),
            [listed, last],
            "narrowed to its repositories"
        );
        assert_eq!(
            first(Some("machine")),
            [parking, end],
            "narrowed to the machine's group, whose hold's end went elsewhere"
        );
    })
    .await
    .expect("the worker's run");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// Only the node's log said which of the groups a presence lists don't
// count, and a fenced session can't read that, so it said to a group
// it thought it had joined and heard nothing back, with no word why.
// Its answer names each that doesn't count, as it listed it, and why,
// so its harness can say so; one that lists none such is answered as
// it always was.
#[tokio::test]
async fn a_presence_is_answered_with_the_groups_it_lists_that_dont_count() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let worker = dir.path().join("worker").join("socket");
    let (stop, node) = alone_with(&store, &socket, worker_beside(dir.path(), own_uid()));
    tokio::task::spawn_blocking(move || {
        let mut present = Client::connect(&worker);
        let mut said = presence("01b3", "7WRKR3");
        let mut answered = |groups: Value| {
            said["groups"] = groups;
            present.ask(&json!({"Presence": {"presence": said}}))
        };
        let long = format!("#{}", "x".repeat(200));
        let cut: String = long.chars().take(40).collect();
        // Our second round on the answer (F20): the machine's and one
        // listed twice stand before the rest, so a place counted past
        // what is skipped shows.
        let asked = answered(json!([
            "#harness",
            "#machine",
            "#Harness",
            "#peer/p9r1ki",
            7,
            long,
            "harness",
        ]));
        let peers = "a peer's own, which only its address reaches";
        assert_eq!(
            asked,
            json!({"Ok": {"Present": {"uncounted": [
                {"at": 3, "group": "#peer/p9r1ki", "why": peers},
                {"at": 4, "group": "7", "why": "not a word"},
                {"at": 5, "group": cut, "why": "longer than 128 bytes"},
                {"at": 6, "group": "harness", "why": "of no shape the mesh reads"},
            ]}}}),
            "each that doesn't count, where it was listed, and why; the machine's \
             and one listed twice are none of them"
        );
        // Past the first 64 that count, each is told so, by the name
        // it was listed under; the answer names 64 and counts the rest.
        let many: Vec<String> = (0..134).map(|n| format!("#Group{n}")).collect();
        let asked = answered(json!(many));
        let told = asked["Ok"]["Present"]["uncounted"]
            .as_array()
            .expect("those that don't count")
            .clone();
        assert_eq!(told.len(), 64, "the answer is bounded: {asked}");
        assert_eq!(
            told[0],
            json!({"at": 64, "group": "#Group64", "why": "past the first 64"})
        );
        assert_eq!(told[63]["group"], json!("#Group127"));
        assert_eq!(asked["Ok"]["Present"]["more"], json!(6), "{asked}");
        assert_eq!(
            answered(json!(["#harness", "#machine"])),
            json!({"Ok": "Present"}),
            "one whose groups all count is answered as before"
        );
    })
    .await
    .expect("the worker's run");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

/// How many groups that don't count `asked`, a presence's answer,
/// tells of, those past its list among them: none where it is the
/// bare word.
fn uncounted_told(asked: &Value) -> usize {
    if *asked == json!({"Ok": "Present"}) {
        return 0;
    }
    let told = &asked["Ok"]["Present"];
    let listed = told["uncounted"].as_array().map(Vec::len);
    let listed = listed.unwrap_or_else(|| panic!("no answer to a presence: {asked}"));
    let more = told.get("more").map(|more| more.as_u64().expect("a count"));
    listed + usize::try_from(more.unwrap_or(0)).expect("a count that fits")
}

// Our round on the answer (F31, F33, F35, F37): a word told by its
// letters alone could be another the session listed, since a long one
// is cut and a number reads as the word of its digits, so each is
// told with where it was listed; groups that are no list were
// answered as though all counted; an address was told it had no
// shape; and nothing pinned the cut on a word of many bytes, the
// count's edge, or one that counts listed again past the 64.
#[tokio::test]
async fn each_group_that_doesnt_count_is_told_by_where_it_was_listed() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let worker = dir.path().join("worker").join("socket");
    let (stop, node) = alone_with(&store, &socket, worker_beside(dir.path(), own_uid()));
    let held = store.clone();
    tokio::task::spawn_blocking(move || {
        let mut present = Client::connect(&worker);
        let mut said = presence("01b4", "7WRKR4");
        let mut answered = |groups: Value| {
            said["groups"] = groups;
            present.ask(&json!({"Presence": {"presence": said}}))
        };
        let short = format!("#{}", "x".repeat(39));
        let long = format!("#{}", "x".repeat(200));
        let wide = format!("#{}", "é".repeat(100));
        let wide_cut = format!("#{}", "é".repeat(39));
        // Our second round on the answer (F22, F25): a word under an
        // address is a peer's own too, and a word's control and
        // format characters come escaped, as the log has them.
        let raw = "#a\u{1b}b\u{202e}c\u{2028}d";
        let listed = json!([short, long, 7, "7", "@P9R1KI", wide, "@p9r1ki.under", raw]);
        let asked = answered(listed);
        let peers = "a peer's own, which only its address reaches";
        assert_eq!(
            asked,
            json!({"Ok": {"Present": {"uncounted": [
                {"at": 1, "group": short, "why": "longer than 128 bytes"},
                {"at": 2, "group": "7", "why": "not a word"},
                {"at": 3, "group": "7", "why": "of no shape the mesh reads"},
                {"at": 4, "group": "@P9R1KI", "why": peers},
                {"at": 5, "group": wide_cut, "why": "longer than 128 bytes"},
                {"at": 6, "group": "@p9r1ki.under", "why": peers},
                {
                    "at": 7,
                    "group": "#a\\u{1b}b\\u{202e}c\\u{2028}d",
                    "why": "of no shape the mesh reads",
                },
            ]}}}),
            "each by where it was listed, its word cut by characters"
        );

        // 64 that count, then some that don't, then one that counts
        // again: as many as the answer holds brings no `more`, one
        // further brings one, and the one listed again is none.
        let listing = |uncounted: usize| {
            let counted = (0..64).map(|n| json!(format!("#group{n}")));
            let numbers = (0..uncounted).map(|n| json!(n));
            Value::Array(counted.chain(numbers).chain([json!("#Group0")]).collect())
        };
        let asked = answered(listing(64));
        let told = &asked["Ok"]["Present"];
        assert_eq!(told["uncounted"].as_array().map(Vec::len), Some(64));
        assert_eq!(told["uncounted"][0]["at"], json!(64), "{asked}");
        assert!(told.get("more").is_none(), "none more: {asked}");
        let asked = answered(listing(65));
        let told = &asked["Ok"]["Present"];
        assert_eq!(told["uncounted"].as_array().map(Vec::len), Some(64));
        assert_eq!(told["more"], json!(1), "{asked}");
        let kept = (held.presences().into_iter()).find(|kept| kept.session == "01b4");
        let kept = kept.expect("its presence, kept").body["groups"].clone();
        let counted: Vec<String> = (0..64).map(|n| format!("#group{n}")).collect();
        assert_eq!(kept, json!(counted), "the 64 that count are kept");

        assert_eq!(
            answered(json!("#harness")),
            json!({"Ok": {"Present": {"uncounted": [
                {"group": "#harness", "why": "not a list"},
            ]}}}),
            "groups that are no list are told so, with no place in one"
        );
        assert_eq!(
            answered(Value::Null),
            json!({"Ok": "Present"}),
            "groups that are nothing are none listed"
        );
        // Our second round on the answer (F23): whatever the groups
        // are that is no list, as JSON writes it, cut; and the log
        // says it of a session it has said nothing of.
        let object = json!({"#harness": true, "long": "x".repeat(200)});
        let cut: String = object.to_string().chars().take(40).collect();
        assert_eq!(
            answered(object),
            json!({"Ok": {"Present": {"uncounted": [{"group": cut, "why": "not a list"}]}}}),
        );
        let mut other = Client::connect(&worker);
        let mut said = presence("01b5", "7WRKR5");
        said["groups"] = json!("#harness");
        let asked = other.ask(&json!({"Presence": {"presence": said}}));
        assert_eq!(uncounted_told(&asked), 1, "{asked}");
    })
    .await
    .expect("the worker's run");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
    let shown =
        "01b5 lists 1 groups that don't count, the first of them \"#harness\" (not a list);";
    let said = crate::lines::said();
    assert!(
        (said.iter()).any(|line| line.contains(&crate::declared::controls_escaped(shown))),
        "{said:?}"
    );
}
