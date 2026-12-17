//! What a held session's hold uses, asked of its own node by its
//! machine's name and the session's id. The end of a link asks its
//! node so for another machine, and so does whatever draws every
//! machine's sessions through one ask: the node answers what its
//! list of the sessions says, of the sessions named alone.

use tokio::io::{AsyncBufReadExt, BufReader};

use super::super::super::carried::{heard, said};
use super::*;

/// What skiff's node answers `ask`, said at its own socket as any
/// client's.
async fn asked(skiff: &Shared<Memory>, ask: &Value) -> Value {
    let (ours, nodes) = UnixStream::pair().expect("a pair of sockets");
    tokio::spawn(serve(nodes, skiff.clone()));
    let (reading, mut writing) = ours.into_split();
    said(&mut writing, ask).await;
    heard(&mut BufReader::new(reading).lines()).await
}

// A list of the sessions says every session the node holds, and
// reads every hold's scope to say it. Asked by its own machine's
// name of the sessions named, the node says the same reading of
// those alone, and leaves out one its list says no `uses` of.
#[tokio::test]
async fn asked_by_its_machines_name_a_node_says_what_its_list_says_of_the_sessions_named() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _holds) = one_in_its_scope(dir.path());

    let ask = json!({"UsesOn": {"machine": skiff.machine, "sessions": ["s-1", "s-none"]}});
    let answer = asked(&skiff, &ask).await;

    let said = &answer["Ok"]["Uses"];
    assert_eq!(
        *said,
        json!({"s-1": all_counted(&said["s-1"]["at"], SINCE)}),
        "every count of the session held in a scope, and no session it holds none of: \
         {answer}"
    );
    assert_eq!(
        said["s-1"],
        uses(&skiff, "s-1"),
        "the reading its list says, kept as that one is"
    );
}
