//! What a node says of the session that asks as it puts an ask
//! for a session on another machine to the link that reaches it:
//! that the session runs looser than strictly fenced, where the
//! node judged it so, and nothing of its fence where it didn't.

use super::*;
use crate::link::entries::Asker;

/// An ask tern's link is put: the session that asks, the entries
/// asked, where what tern's reader says goes, and where the
/// link's answer goes.
type Put = (
    Option<Asker>,
    crate::wire::Entries,
    mpsc::Sender<crate::wire::Entered>,
    tokio::sync::oneshot::Sender<Reply>,
);

/// Asks skiff's `node`, as the session whose pi asks below, for the
/// entries of [`FAR`], which the record shows on tern, and answers
/// what the node told tern's link, heard as `terns`, of who asks,
/// the ask answered and ended as tern's reader would.
async fn told_tern(
    node: &Shared<Memory>,
    terns: &mut mpsc::UnboundedReceiver<Put>,
) -> Option<Asker> {
    let mut said = asked(node, &entries_of(FAR)).await;
    let (asker, _, saying, answer) = tokio::select! {
        put = terns.recv() => put.expect("tern's link stands"),
        line = next(&mut said) => panic!("wanted the ask put to tern's link: {line}"),
    };
    let entering = Response::Entering {
        machine: "tern".to_owned(),
    };
    (answer.send(Ok(entering))).expect("the ask waits on its answer");
    (saying.send(crate::wire::Entered::Ended).await).expect("the ask waits on its end");
    assert_eq!(
        next(&mut said).await,
        read_on("tern"),
        "wanted the session told tern's reader reads them"
    );
    asker
}

// The person asked why only his own login could read the talk of a
// session he had recorded on a machine in the cloud. The node of
// the machine a session runs on is the one that reads it, and it
// can't see the fence a session of another machine runs in: only
// that session's own node judges that. So the node that proves
// which session asks says, beside its id, that it judged the
// session to run looser than strictly fenced, and the far node
// reads such a session a session it may send. A strictly fenced
// session may have read a stranger's words, and is read what it
// started and no more on any machine: of it the node says the
// session alone, and the far node judges it by its book of starts
// as it did.
#[tokio::test]
async fn a_session_is_said_to_the_machine_asked_as_looser_only_where_its_node_judged_it_so() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    reader_saying(dir.path(), &entry("e1", 5), "true");
    let node = skiff_unserved(dir.path());
    let far = on_quest(FAR, "FARAWY", "tern", "busy", "QEST-20261128-TERNAA");
    node.lock().state.set_sessions(vec![far]);
    let mut terns = node.asks.entries_asked_of("tern");

    stands_as(&node, dir.path(), (HERON, "fence", &["4HERON"]), P7002);
    let of_the_looser = told_tern(&node, &mut terns).await;
    stands(&node, dir.path(), OSPREY, P7001);
    let of_the_strict = told_tern(&node, &mut terns).await;

    assert_eq!(
        of_the_looser,
        Some(Asker {
            session: HERON.to_owned(),
            looser: true,
        }),
        "wanted tern told the session runs looser than strictly fenced"
    );
    assert_eq!(
        of_the_strict,
        Some(Asker {
            session: OSPREY.to_owned(),
            looser: false,
        }),
        "wanted tern told which session asks, and nothing of a looser fence"
    );
}
