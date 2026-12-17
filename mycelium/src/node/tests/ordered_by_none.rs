//! No session orders another's carry.
//!
//! A steer whose act is `ordered-carry` is the line a node writes
//! into an inbox itself: of a session's carry of itself, of one a
//! program asks by its machine's unit, and of one the node makes
//! to ease its machine. Said at the node's socket it is read as
//! the act it is and refused in one sentence, whoever says it and
//! whatever any record says of who leads whom, with nothing
//! written: no line in the inbox of the session it names or of one
//! it names `with`, and no carry kept.

use super::told_ordered::claimed;
use super::*;

/// What skiff's node says of an order of HARBOR's carry.
const BY_NO_ORDER: &str = "a session carries only itself, so HARBOR is carried at no other \
                           session's order: tell it to carry itself";

/// What skiff's node answers an order of HARBOR's carry to tern
/// that names FERRY1 `with` it, asked as whoever asks now.
async fn orders(socket: &Path) -> Reply {
    let steer = json!({"act": "ordered-carry", "to": "tern",
                       "why": "skiff is short of memory", "with": ["ferry1"]});
    ask(
        socket.to_path_buf(),
        Request::Steer(Tell::to("harbor", steer)),
    )
    .await
}

/// Has a second session stand on skiff in HARBOR's hypha, going by
/// FERRY1.
async fn another_stands_beside(socket: &Path, store: &Memory) {
    let ferry = json!({
        "session": "s-ferry", "addresses": ["FERRY1"],
        "groups": ["#orchestration/wcjqsg"], "busy": false, "state": "listening",
        "at": jiff::Timestamp::now().to_string(), "quest": "QEST-20261115-HARBOR",
        "orchestratedBy": "WCJQSG", "fence": "strict",
        "owner": {"pid": P7004, "startTicks": started_at(P7004)},
    });
    store.start_here("s-ferry", ferry, true);
    pi_runs(socket, P7004, STRICT);
    holds_log(socket, P7004, "s-ferry");
    listed_as(socket.to_path_buf(), "s-ferry", crate::node::stands).await;
}

/// How many lines the inboxes of HARBOR and FERRY1 hold, and
/// whether skiff's node keeps any carry.
fn written(socket: &Path) -> (usize, usize, bool) {
    let lines =
        |address: &str| fs::read_dir(inboxes(socket).join(address)).map_or(0, Iterator::count);
    let kept = socket.with_file_name("carries.jsonl").exists();
    (lines("HARBOR"), lines("FERRY1"), kept)
}

// The session whose claim skiff's node keeps of HARBOR's hypha, and
// the person at their own login, each order HARBOR's carry and are
// each refused in the one sentence, with nothing written.
#[tokio::test]
async fn an_order_of_anothers_carry_is_refused_whoever_asks_with_nothing_written() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (socket, _places, _held) = claimed(dir.path(), &store).await;
    another_stands_beside(&socket, &store).await;
    asks_below(&socket, P7001);
    let agents = orders(&socket).await;
    assert_eq!(
        agents,
        Err(BY_NO_ORDER.to_owned()),
        "the session that claimed its hypha is refused as any other is"
    );
    assert_eq!(
        written(&socket),
        (0, 0, false),
        "no line in either inbox and no carry kept, after the agent's order"
    );
    asks_as_the_person(&socket);
    let persons = orders(&socket).await;
    assert_eq!(
        persons,
        Err(BY_NO_ORDER.to_owned()),
        "the person's own login is refused in the same words"
    );
    assert_eq!(
        written(&socket),
        (0, 0, false),
        "no line in either inbox and no carry kept, after the person's order"
    );
}
