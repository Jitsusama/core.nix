//! What a worker's own node says under its machine's name.
//!
//! The owner's seat, 10 December 2026 (91392fa1): a room's node says
//! in its own voice how a carry it took on ended, to the session at
//! home that ordered it, and holds no presence, so home waited two
//! minutes on each such line for a presence no node holds and took
//! none: 97 in an hour. An end takes what the node of the worker at
//! the far end of its own link says under that machine's name, where
//! something held that worker to the name before it said one, and
//! nothing else under a node's.
//!
//! Our council on that change (000015, F50, F51, F62), the same day:
//! it took such a line from a worker whose key was pinned from a way
//! passed on, from one a line of the SSH file reached, and from one
//! a program reached under a name it was first to say, each of which
//! holds a far end to no more than its own hello.

use super::*;

/// How a test shapes the connection skiff's end runs over.
type Shaped = fn(Connection) -> Connection;

/// What lets a worker's link in at skiff.
#[derive(Clone, Copy)]
enum LetIn {
    /// The realm alone: no key.
    Unkeyed,
    /// A key a hand pinned to the worker's name.
    AHandsKey,
    /// A key pinned to the worker's name from a way passed on.
    AWaysKey,
}

/// A link of skiff's with `machine`, a worker, over a connection as
/// `shaped` makes it, let in as `by` says, the room having said its
/// hello and that it has nothing: skiff's store and the room's two
/// halves of the link.
async fn skiff_hearing_a_worker(
    machine: &'static str,
    shaped: Shaped,
    by: LetIn,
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
        let by_its_key = Proven {
            by: realm("skiff"),
            far: machine.to_owned(),
        };
        match by {
            LetIn::Unkeyed => run(store, &realm("skiff"), made, None, None).await,
            LetIn::AHandsKey => run(store, &by_its_key, made, None, None).await,
            LetIn::AWaysKey => run(store, &FromAWay(by_its_key), made, None, None).await,
        }
    });
    let (far_reading, mut far_writing) = tokio::io::split(far);
    let have = Frame::Have {
        messages: Vec::new(),
        living: Some(Vec::new()),
    };
    says(
        &mut far_writing,
        &[Frame::Hello(realm(machine).hello()), have],
    )
    .await;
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

/// A connection as this node's dial of a machine a make of its
/// booked as sand-box-1 makes it: by a provider's program, the way
/// pinned to that name before the machine says one.
fn booked_by_a_make(connection: Connection) -> Connection {
    let name = "sand-box-1".to_owned();
    Connection {
        named: Some(Arc::new(OnceLock::from(name.clone()))),
        booked: Some(name),
        ..dialled_by_a_program(connection)
    }
}

/// What skiff keeps of a finding sand-box-1's node signs with its
/// name, the room reached over a connection as `shaped` makes it and
/// let in as `by` says: who it is from and which worker said it. A room is named with dashes and its node
/// says its name with each an underscore, as the 97 were signed.
async fn kept_of_its_node(shaped: Shaped, by: LetIn) -> Option<(String, String)> {
    let (skiff, _reading, mut writing) = skiff_hearing_a_worker("sand-box-1", shaped, by).await;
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
// over a way its make booked under the room's name: how home
// reaches every room.
#[tokio::test]
async fn a_machine_its_makers_program_reached_has_its_node_heard_under_its_name() {
    assert_eq!(
        kept_of_its_node(booked_by_a_make, LetIn::Unkeyed).await,
        Some(as_its_nodes()),
        "what the node of a room reached by a provider's program said is kept as it comes"
    );
}

#[tokio::test]
async fn a_worker_a_key_pinned_to_its_name_let_in_has_its_node_heard_under_its_name() {
    assert_eq!(
        kept_of_its_node(as_it_came, LetIn::AHandsKey).await,
        Some(as_its_nodes()),
        "what the node of a worker a key proved said is kept as it comes"
    );
}

// A key pinned from a way passed on is the word of whichever machine
// passed the way on, so a room beside could pin its own key to a
// name and be heard as that machine's node.
#[tokio::test]
async fn a_worker_let_in_by_a_key_pinned_from_a_way_passed_on_speaks_as_no_node() {
    assert_eq!(
        kept_of_its_node(as_it_came, LetIn::AWaysKey).await,
        None,
        "a line signed as its node by a worker a way's key let in waits for a presence"
    );
}

// A line of the SSH file pins the first name said over it and
// nothing before it, afresh at each start of its node.
#[tokio::test]
async fn a_worker_a_line_of_the_ssh_file_reached_speaks_as_no_node() {
    assert_eq!(
        kept_of_its_node(dialled_by_a_line, LetIn::Unkeyed).await,
        None,
        "a line signed as its node by a worker a line reached waits for a presence"
    );
}

// A program's way that no make booked a name for takes the first
// name said over it: the far end's own hello.
#[tokio::test]
async fn a_worker_a_program_reached_under_a_name_it_was_first_to_say_speaks_as_no_node() {
    assert_eq!(
        kept_of_its_node(dialled_by_a_program, LetIn::Unkeyed).await,
        None,
        "a line signed as its node by a worker first to say its name waits for a presence"
    );
}

/// Whether skiff keeps neither of `signed`, each a line signed as a
/// node, that `machine` says over a connection as `shaped` makes it,
/// ahead of a line of a session of its own, once that one is kept:
/// each waits for a presence, as any line whose sender holds none
/// does.
async fn waits_as_any_other(machine: &'static str, shaped: Shaped, signed: [&str; 2]) -> bool {
    let (skiff, _reading, mut writing) =
        skiff_hearing_a_worker(machine, shaped, LetIn::Unkeyed).await;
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
    let signed = ["mycelium@wren", "mycelium@sand-box-1"];
    assert!(
        waits_as_any_other("sand-box-1", booked_by_a_make, signed).await,
        "a line signed as another machine's node, or as its own spelled another way, waits"
    );
}

/// A connection as this node's dial by a provider's program makes
/// it where the place it dialled is the name sand-box-1.
fn placed_by_its_name(connection: Connection) -> Connection {
    Connection {
        way: Some("provider sand-box-1".to_owned()),
        ..dialled_by_a_program(connection)
    }
}

// Whoever told this node of the place wrote the name, and the
// provider carried the link to it.
#[tokio::test]
async fn a_worker_at_a_place_that_is_its_name_has_its_node_heard_under_its_name() {
    assert_eq!(
        kept_of_its_node(placed_by_its_name, LetIn::Unkeyed).await,
        Some(as_its_nodes()),
        "what the node of a worker dialled at a place of its name said is kept as it comes"
    );
}

// The owner's seat on that change (a2e959fa): nothing from outside
// is ever kept as this node's own voice, since a far end that says
// this machine's name is turned away before any line of it is
// judged.
#[tokio::test]
async fn a_far_end_that_says_this_machines_name_is_turned_away_before_it_says_a_line() {
    let (near, far) = tokio::io::duplex(1 << 16);
    let (reading, writing) = tokio::io::split(near);
    let made = Connection {
        worker: true,
        ..dialled_by_a_program(connection(reading, writing))
    };
    let ran =
        tokio::spawn(
            async move { run(Memory::default(), &realm("skiff"), made, None, None).await },
        );
    let (_far_reading, mut far_writing) = tokio::io::split(far);
    says(&mut far_writing, &[Frame::Hello(realm("skiff").hello())]).await;
    let refused = within_patience(ran)
        .await
        .expect("the link ends")
        .expect("the link's task ends whole")
        .expect_err("a hello that names this machine is refused");
    assert!(
        refused
            .to_string()
            .contains("which never links with itself"),
        "the refusal says a machine never links with itself: {refused}"
    );
}
