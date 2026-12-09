//! A hold on another machine that two living sessions claim. This
//! node's book names one starter of a start, and can't say which of
//! two sessions in its hold that cell started, so it is ended for no
//! starter from here, as a hold held here is: the cell the book names
//! is refused in words that say so, and nothing is asked of the
//! machine that holds it.

use super::*;

/// The hold tern holds in these tests.
const HELD: &str = "7e7e7e7e";

/// Keeps `session` in `store` as one tern says it holds as [`HELD`].
fn claims_it(store: &Memory, session: &str, address: &str) {
    let says = json!({"session": session, "addresses": [address], "groups": [],
                      "busy": false, "state": "listening", "heldAs": HELD,
                      "at": jiff::Timestamp::now().to_string()});
    store
        .put_presence(session, "tern", &says)
        .expect("tern's session is kept");
}

/// What skiff's node at `socket` answers ASKER1, asking it to end
/// [`HELD`].
async fn ends_it(socket: &Path) -> Reply {
    let held = HELD.to_owned();
    ask(socket.to_owned(), Request::End { held, tree: None }).await
}

// G2E0EI's finding (30cc017b, 9 December 2026): a start held here
// that two living sessions claim is ended for no starter, since the
// book can't say which of them it started, and the same start gone to
// another machine was sent there to end for the cell the book names,
// read without that.
#[tokio::test]
async fn a_hold_elsewhere_two_sessions_claim_is_sent_to_end_for_no_starter() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    declares_runs(&socket, true);
    let at = jiff::Timestamp::now().as_millisecond();
    let line = json!({"at": at, "by": {"Agent": "fence"}, "started_by": "ASKER1",
                      "machine": "tern", "held": HELD});
    fs::write(socket.with_file_name("starts.jsonl"), format!("{line}\n")).expect("a book");
    let store = Memory::default();
    store.start_here(
        "s-asker",
        json!({"session": "s-asker", "addresses": ["ASKER1"], "groups": [],
               "busy": false, "state": "listening", "fence": "strict",
               "at": jiff::Timestamp::now().to_string(),
               "owner": {"pid": P7001, "startTicks": started_at(P7001)}}),
        true,
    );
    store
        .put_machine(&fenced("tern", &["remote"]))
        .expect("what tern said is kept");
    let (stop, node) = node(&store, "skiff", Vec::<Piped>::new(), None, &socket);
    asks_below(&socket, P7001);
    holds_log(&socket, P7001, "s-asker");

    // One session in it alone: the book's starter is its starter, and
    // its end goes to tern, which no link reaches here.
    claims_it(&store, "s-lane", "LANE01");
    listed(socket.clone(), "s-lane").await;
    let alone = ends_it(&socket).await;
    assert_eq!(
        alone,
        Err("7e7e7e7e wasn't asked to end on tern: no link reaches tern now".to_owned()),
        "a hold one session claims is sent to tern to end"
    );
    let sent = "asking tern to end 7e7e7e7e, for ASKER1, whose start it is";
    assert!(
        crate::lines::said().iter().any(|line| line.contains(sent)),
        "and for its starter, by the log"
    );

    // A second living session claims it: the book can't say which of
    // the two ASKER1 started.
    claims_it(&store, "s-twin", "TWIN01");
    listed(socket.clone(), "s-twin").await;
    let before = crate::lines::said().len();
    let shared = ends_it(&socket).await;
    assert_eq!(
        shared,
        Err(
            "7e7e7e7e is held on tern, and more than one session there claims it, so this \
             node's book can't say which of them ASKER1 started: only the person ends it \
             from here"
                .to_owned()
        ),
        "a hold two sessions claim is ended for no starter"
    );
    let since = crate::lines::said().split_off(before);
    assert!(
        !since.iter().any(|line| line.contains("asking tern to end")),
        "and nothing is asked of tern: {since:?}"
    );

    drop(stop);
    let stopped = node.await.expect("the node runs to its end");
    assert!(stopped.is_ok(), "the node stops cleanly: {stopped:?}");
}
