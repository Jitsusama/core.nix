//! What a worker's own node says under its machine's name.
//!
//! The owner's seat, 10 December 2026 (91392fa1): a room's node says
//! in its own voice how a carry it took on ended, to the session at
//! home that ordered it, and holds no presence, so home waited two
//! minutes on each such line for a presence no node holds and took
//! none: 97 in an hour. An end takes what the node of the worker at
//! the far end of its own link says under that machine's name, where
//! more than a hello names that worker, and nothing else under a
//! node's.

use super::*;

/// How a test shapes the connection skiff's end runs over.
type Shaped = fn(Connection) -> Connection;

/// A link of skiff's with `room`, a worker, over a connection as
/// `shaped` makes it, by a key pinned to the room's name where
/// `keyed` says so, the room having said its hello and that it has
/// nothing: skiff's store and the room's two halves of the link.
async fn skiff_hearing_a_worker(
    room: &'static str,
    shaped: Shaped,
    keyed: bool,
) -> (Memory, ReadHalf<DuplexStream>, WriteHalf<DuplexStream>) {
    let skiff = Memory::default();
    let store = skiff.clone();
    let (near, far) = tokio::io::duplex(1 << 16);
    let (reading, writing) = tokio::io::split(near);
    let made = Connection {
        worker: true,
        ..shaped(connection(reading, writing))
    };
    tokio::spawn(async move {
        if keyed {
            let by_its_key = Proven {
                by: realm("skiff"),
                far: room.to_owned(),
            };
            run(store, &by_its_key, made, None, None).await
        } else {
            run(store, &realm("skiff"), made, None, None).await
        }
    });
    let (far_reading, mut far_writing) = tokio::io::split(far);
    let have = Frame::Have {
        messages: Vec::new(),
        living: Some(Vec::new()),
    };
    says(&mut far_writing, &[Frame::Hello(realm(room).hello()), have]).await;
    (skiff, far_reading, far_writing)
}

/// A finding `id` signed `from`, told to a session at home, as a
/// node tells one how the carry it ordered ended.
fn found(id: &str, from: &str) -> Frame {
    Frame::Message {
        id: id.to_owned(),
        body: json!({"id": id, "from": from, "to": ["@WCJQSG"], "intent": "finding",
                     "text": "the carry you ordered was refused"}),
        path: Vec::new(),
    }
}

/// What skiff keeps of a finding sand-box-1's node signs with its
/// name, the room reached over a connection as `shaped` makes it and
/// by a key pinned to its name where `keyed`: who it is from and
/// which worker said it. A room is named with dashes and its node
/// says its name with each an underscore, as the 97 were signed.
async fn kept_of_its_node(shaped: Shaped, keyed: bool) -> Option<(String, String)> {
    let (skiff, _reading, mut writing) = skiff_hearing_a_worker("sand-box-1", shaped, keyed).await;
    let (nodes, after) = (recent(0, "MYCELIUM", 1), recent(0, "SAK9FZ", 2));
    says(
        &mut writing,
        &[
            found(&nodes, "mycelium@sand_box_1"),
            present("sak9fz"),
            found(&after, "SAK9FZ"),
        ],
    )
    .await;
    // A link takes its frames in turn, so once the line after is
    // kept, the one before it was taken or it waits.
    until(&skiff, |store| store.message(&after).is_some()).await;
    let kept = skiff.message(&nodes)?;
    Some((
        kept["from"].as_str()?.to_owned(),
        kept["worker"].as_str()?.to_owned(),
    ))
}

/// What is kept of a room's node's line taken as it comes: under
/// the node's name, labelled the worker's as any line of its is.
fn as_its_nodes() -> (String, String) {
    ("mycelium@sand_box_1".to_owned(), "sand-box-1".to_owned())
}

// The machine that made a room reaches it by a provider's program,
// whose dial pins the room's name: how home reaches every room.
#[tokio::test]
async fn a_room_its_makers_program_reached_has_its_node_heard_under_its_name() {
    assert_eq!(
        kept_of_its_node(dialled_by_a_program, false).await,
        Some(as_its_nodes()),
        "what the node of a room reached by a provider's program said is kept as it comes"
    );
}

#[tokio::test]
async fn a_worker_a_key_pinned_to_its_name_let_in_has_its_node_heard_under_its_name() {
    assert_eq!(
        kept_of_its_node(as_it_came, true).await,
        Some(as_its_nodes()),
        "what the node of a worker a key proved said is kept as it comes"
    );
}

#[tokio::test]
async fn a_worker_a_line_of_the_ssh_file_reached_has_its_node_heard_under_its_name() {
    assert_eq!(
        kept_of_its_node(dialled_by_a_line, false).await,
        Some(as_its_nodes()),
        "what the node of a worker a line of the SSH file reached said is kept as it comes"
    );
}

/// Whether skiff keeps neither of `signed`, each a line signed as a
/// node, that `room` says over a connection as `shaped` makes it,
/// ahead of a line of a session of its own, once that one is kept:
/// each waits for a presence, as any line whose sender holds none
/// does.
async fn waits_as_any_other(room: &'static str, shaped: Shaped, signed: [&str; 2]) -> bool {
    let (skiff, _reading, mut writing) = skiff_hearing_a_worker(room, shaped, false).await;
    let ids = [recent(0, "MYCELIUM", 1), recent(0, "MYCELIUM", 2)];
    let after = recent(0, "SAK9FZ", 3);
    says(
        &mut writing,
        &[
            found(&ids[0], signed[0]),
            found(&ids[1], signed[1]),
            present("sak9fz"),
            found(&after, "SAK9FZ"),
        ],
    )
    .await;
    until(&skiff, |store| store.message(&after).is_some()).await;
    ids.iter().all(|id| skiff.message(id).is_none())
}

// Only its hello says who an end is where no key let it in and no
// dial of this node's reached it, so a name it says for itself
// earns it no node's voice.
#[tokio::test]
async fn a_worker_only_its_hello_names_speaks_as_no_node() {
    assert!(
        waits_as_any_other("tern", as_it_came, ["mycelium@tern", "mycelium@wren"]).await,
        "a line signed as a node by a worker only its hello names waits for a presence"
    );
}

// A worker's node is that machine's and no other's, and is heard
// under the one spelling a node writes its name in.
#[tokio::test]
async fn a_worker_speaks_as_no_other_machines_node_nor_in_another_spelling() {
    let signed = ["mycelium@wren", "Mycelium@tern"];
    assert!(
        waits_as_any_other("tern", dialled_by_a_program, signed).await,
        "a line signed as another machine's node, or as its own spelled another way, waits"
    );
}
