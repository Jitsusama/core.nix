//! No session ends a hold as another's orchestrator. A session ends
//! the hold it runs in, and the hold this node's book says it
//! started; any other is refused, whatever a record of
//! orchestrations says of it, in words that end on a way it can
//! take, and the hold stands. An end for an ended starter's
//! orchestrator, which a client from before this may still say at
//! the socket, is read and refused so too, and asked of no machine.

use super::*;

/// What `address` is refused of `e0d4`, held on skiff, where it
/// neither runs in it nor started it.
fn neither(address: &str) -> Reply {
    Err(format!(
        "skiff ends e0d4 for the session that runs in it or the cell that started it, and \
         {address} is neither: tell that session to end its own, or end the hypha, whose end \
         ends its holds; the person ends it too"
    ))
}

/// Whether the hold `e0d4` in `held` stands as it was held, its
/// `holder` and `program` running.
fn stands(held: &Path, holder: u32, program: u32) -> bool {
    runs(holder) && runs(program) && held.join("e0d4.json").exists()
}

// WCJQSG orchestrates HARBOR by this node's record of orchestrations,
// by the list of hyphae and by the mesh's groups. It neither runs in
// HARBOR's hold nor started it, so it ends it no more than any other
// session does.
#[tokio::test]
async fn a_session_ends_no_hold_of_a_session_it_orchestrates() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let store = Memory::default();
    let (_stop, _node, _client) = orchestrated_in(&store, &socket, &orchestrations(), &[]).await;
    steward_claims(&socket).await;
    let (held, holder, program) = harbour_held(&store, &socket).await;
    let _let_go = LetGo(vec![holder, program]);

    assert_eq!(
        ends_e0d4(&socket, P7001).await,
        neither("WCJQSG"),
        "WCJQSG orchestrates HARBOR, and neither runs in its hold nor started it"
    );
    assert!(stands(&held, holder, program), "so HARBOR's hold stands");

    asks_as_the_person(&socket);
    let end = Request::End {
        held: "e0d4".to_owned(),
        tree: None,
    };
    assert_eq!(
        ask(socket.clone(), end).await,
        Ok(Response::Ended {
            machine: "skiff".to_owned(),
            held: "e0d4".to_owned(),
            ending: hold::end::Ending::Gently,
        }),
        "the person ends it, as they end any"
    );
}

// KESTRL started the hold and has ended, its hypha open or ended
// too, and OSPHT4 orchestrated it by every record. The end of what
// KESTRL started passes to nobody: OSPHT4 is refused as any session
// that neither runs in the hold nor started it, whatever it says of
// the hold's tree, and the lane in it, idle with nothing unread,
// runs on.
#[tokio::test]
async fn an_ended_starters_hold_is_ended_for_no_orchestrator_of_its_starter() {
    for ended in [false, true] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let socket = dir.path().join("skiff").join("work.sock");
        let store = Memory::default();
        let (_node, held, holder, program) = kestrels_start_held(&store, &socket, &[], ended).await;
        let _let_go = LetGo(vec![holder, program]);

        for tree in [None, Some(hold::end::Tree::Drop)] {
            assert_eq!(
                ends_e0d4_saying(&socket, P7002, tree).await,
                neither("OSPHT4"),
                "OSPHT4 orchestrated KESTRL, whose hypha ended: {ended}; of its tree: {tree:?}"
            );
        }
        assert!(
            stands(&held, holder, program),
            "so the hold KESTRL started stands, its hypha ended: {ended}"
        );
    }
}

// A client from before this may still say an ended starter's end for
// its orchestrator at the socket. It is read as the request it is and
// refused as itself: the same hold, asked of the same machine for
// its starter, ends, so nothing of the refusal is the starter's
// end's own.
#[tokio::test]
async fn an_end_orphan_asked_at_the_socket_ends_nothing_and_the_hold_stands() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(socket.parent().expect("its folder"))
        .expect("made");
    let at = jiff::Timestamp::now().as_millisecond();
    let line = json!({"at": at, "by": {"Agent": "fence"}, "started_by": "KESTRL",
                      "machine": "skiff", "held": "e0d4", "relayed_from": "wren"});
    fs::write(socket.with_file_name("starts.jsonl"), format!("{line}\n")).expect("a book");
    let store = Memory::default();
    let (_stop, _node, _client) = orchestrated_in(&store, &socket, &orchestrations(), &[]).await;
    let (held, holder, program) = harbour_held(&store, &socket).await;
    let _let_go = LetGo(vec![holder, program]);
    let said = json!({"EndOrphan": {"held": "e0d4", "from": "wren", "orphaned": {
        "starter": "KESTRL", "ender": "OSPHT4", "hypha": "QEST-20261120-KESTRL",
        "tree": "handed_back",
    }}});
    let orphans: Request = serde_json::from_value(said).expect("the word still reads");

    assert_eq!(
        ask(socket.clone(), orphans).await,
        Err(
            "skiff ends nothing for the orchestrator of a starter that has ended, so e0d4 \
             isn't ended for OSPHT4: tell its session to end its own, or end the hypha, whose \
             end ends its holds; the person ends it too"
                .to_owned()
        ),
        "HARBOR is idle with nothing unread, and its hold is ended for no orchestrator"
    );
    assert!(stands(&held, holder, program), "so HARBOR's hold stands");

    let starters = Request::EndStart {
        held: "e0d4".to_owned(),
        from: "wren".to_owned(),
        cell: "KESTRL".to_owned(),
    };
    assert_eq!(
        ask(socket.clone(), starters).await,
        Ok(Response::Ended {
            machine: "skiff".to_owned(),
            held: "e0d4".to_owned(),
            ending: hold::end::Ending::Gently,
        }),
        "its starter's end, relayed from wren as its start was, is taken as before"
    );
}

// The hold KESTRL started is on tern, and KESTRL has ended. OSPHT4,
// its orchestrator by every record, is told what any cell the book
// doesn't name its starter is told, and tern is asked nothing: no
// link reaches tern here, and no word of one is in the refusal.
#[tokio::test]
async fn an_ended_starters_hold_elsewhere_is_asked_of_no_machine_for_its_orchestrator() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(socket.parent().expect("its folder"))
        .expect("made");
    let at = jiff::Timestamp::now();
    let line = json!({"at": at.as_millisecond(), "by": {"Agent": "fence"},
                      "started_by": "KESTRL", "machine": "tern", "held": "e0d4"});
    fs::write(socket.with_file_name("starts.jsonl"), format!("{line}\n")).expect("a book");
    let mut quests = orchestrations();
    quests["quests"]
        .as_array_mut()
        .expect("a list")
        .push(json!({"id": "QEST-20261120-KESTRL", "address": "KESTRL",
                     "orchestrator": "OSPHT4", "sessions": ["s-kestrel"]}));
    let store = Memory::default();
    let _node = orchestrated_in(&store, &socket, &quests, &[]).await;
    let told = [
        (P7001, "QEST-20261007-WCJQSG", &["QEST-20261108-OSPHT4"][..]),
        (P7002, "QEST-20261108-OSPHT4", &["QEST-20261120-KESTRL"][..]),
    ];
    for (pid, heads, quests) in told {
        assert_eq!(
            claims(&socket, pid, Some(heads), quests).await,
            Ok(Response::Orchestrated),
            "{heads}'s orchestration of {quests:?} is recorded"
        );
    }
    let far = json!({"session": "s-harbour-far", "addresses": ["HARBOR"], "groups": [],
                     "busy": false, "state": "listening", "at": at.to_string(),
                     mesh::HELD_AS: "e0d4"});
    store
        .put_presence("s-harbour-far", "tern", &far)
        .expect("tern's session is kept");
    listed(socket.clone(), "s-harbour-far").await;

    for tree in [None, Some(hold::end::Tree::Pushed)] {
        assert_eq!(
            ends_e0d4_saying(&socket, P7002, tree).await,
            Err(
                "e0d4 is held on tern, and this node's book doesn't name OSPHT4 its starter: \
                 tell its session to end its own, or end the hypha, whose end ends its holds; \
                 its starter or the person ends it too"
                    .to_owned()
            ),
            "OSPHT4 didn't start it, and tern is asked nothing; of its tree: {tree:?}"
        );
    }
}
