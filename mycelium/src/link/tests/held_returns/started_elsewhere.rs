//! The holds on other machines a machine's node's book names a
//! session's cell as starting, said by its end of a link.
//!
//! A cell that sprouts a lane on a machine beside its own is counted
//! by its own machine's book, and no end said what that book keeps:
//! a third machine heard the lane's machine name the cell its
//! starter, saw the cell's address on another machine, and kept
//! none of the word. An end reads no book, so it asks its node, by
//! the addresses its sessions go by, apart from the link's loop, and
//! says the holds beside the presence of the session that goes by
//! the address. The node here is a stand-in that reads the ask by
//! its words, so these tests name nothing that came with what they
//! hold.

use super::*;

/// The name the holds are kept under in a presence's body, as it is
/// ruled, spelt here.
pub(super) const STARTED_ON_AS: &str = "startedOnAs";

/// How a stand-in node answers an ask of the holds its book names
/// addresses as starting, as the test lets it.
#[derive(Debug, Clone)]
pub(super) enum Book {
    /// With these of OAR001, or with nothing of it where it is null.
    Naming(Value),
    /// As a node older than the ask does.
    Older,
}

/// A node on `node` answering each ask of the holds its book names
/// addresses as starting as `book` says when it comes, and telling
/// `asked` the addresses each such ask names. It names no starter
/// and no return, and refuses all else.
pub(super) fn book_node(
    node: &std::path::Path,
    book: watch::Receiver<Book>,
    asked: mpsc::UnboundedSender<Value>,
) {
    let listener = tokio::net::UnixListener::bind(node).expect("the node listens");
    tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            let book = book.clone();
            let asked = asked.clone();
            tokio::spawn(async move {
                let (reading, mut writing) = stream.into_split();
                let Ok(Some(line)) = BufReader::new(reading).lines().next_line().await else {
                    return;
                };
                let asks: Value = serde_json::from_str(&line).unwrap_or_default();
                let reply = if let Some(addresses) = asks.get("StartedOn") {
                    let _ = asked.send(addresses.clone());
                    match book.borrow().clone() {
                        Book::Naming(Value::Null) => json!({"Ok": {"StartedOn": {}}}),
                        Book::Naming(holds) => json!({"Ok": {"StartedOn": {"OAR001": holds}}}),
                        Book::Older => json!({"Err": format!(
                            "not a request: unknown variant `StartedOn`, expected one of \
                             `Health`, `Place`: {line}"
                        )}),
                    }
                } else if asks.get("StartedBy").is_some() {
                    json!({"Ok": {"StartedBy": {}}})
                } else if asks.get("Returns").is_some() {
                    json!({"Ok": {"Returns": {}}})
                } else {
                    json!({"Err": format!("not a request this node answers: {line}")})
                };
                let mut said = serde_json::to_vec(&reply).expect("a reply");
                said.push(b'\n');
                let _ = writing.write_all(&said).await;
            });
        }
    });
}

/// Kestrel's store, holding the session `0e50` that goes by OAR001
/// in no hold and lists beside it a word that is no address, and
/// what its end of a link starts with: its node on `node` and its
/// folders under `dir`.
fn kestrel_addressed(dir: &std::path::Path, node: PathBuf) -> (Memory, Starting) {
    let kestrel = Memory::default();
    let held = dir.join("held");
    std::fs::create_dir(&held).expect("the held folder");
    kestrel.start_here(
        "0e50",
        json!({"session": "0e50", "addresses": ["OAR001", "no address"], "groups": []}),
        true,
    );
    let starting = Starting {
        guarded: Guarded::of(&[]).into(),
        node,
        held,
        asking: None,
        steers: dir.join("steer"),
        parked: dir.join("parked"),
        health: None,
        sources: None,
        measure: None,
        lender: None,
        gates: None,
        relays: false,
        shown: None,
    };
    (kestrel, starting)
}

/// Skiff's store, and both ends of a link between it and kestrel as
/// [`kestrel_addressed`] makes it.
pub(super) fn hearing_kestrel(
    dir: &std::path::Path,
    node: PathBuf,
) -> (Memory, [tokio::task::JoinHandle<io::Result<()>>; 2]) {
    let (kestrel, starting) = kestrel_addressed(dir, node);
    let skiff = Memory::default();
    let (near, far) = tokio::io::duplex(1 << 16);
    let near = end(&skiff, "skiff", near);
    let (reading, writing) = tokio::io::split(far);
    let far = tokio::spawn(async move {
        let link = connection(reading, writing);
        let ran = run(kestrel, &realm("kestrel"), link, None, Some(starting)).await;
        ran.map(|_| ())
    });
    (skiff, [near, far])
}

/// What `store` keeps in the row of `0e50` as the holds its cell
/// started elsewhere, or null where it keeps none.
pub(super) fn listed(store: &Memory) -> Value {
    (store.presences().into_iter())
        .find(|presence| presence.session == "0e50")
        .map_or(Value::Null, |presence| presence.body[STARTED_ON_AS].clone())
}

// The node is asked by the address the session goes by, since a cell
// starts lanes whether or not a hold keeps its own session, and by
// nothing it lists that is no address, which would have the ask
// refused whole. The holds its book names cross beside the session's
// presence, to be kept in its row at the other end; a word of an
// entry that this end doesn't know, as a later node may say one, is
// read past.
#[tokio::test(start_paused = true)]
async fn the_holds_a_nodes_book_names_a_cell_as_starting_cross_beside_its_presence() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = dir.path().join("node.sock");
    let holds = json!([{"machine": "tern", "held": "aa000001"}]);
    let said = json!([{"machine": "tern", "held": "aa000001", "since": 7}]);
    let (_book, naming) = watch::channel(Book::Naming(said));
    let (asked, mut asks) = mpsc::unbounded_channel();
    book_node(&node, naming, asked);

    let (skiff, _ends) = hearing_kestrel(dir.path(), node);

    until(&skiff, |store| listed(store) == holds).await;
    assert_eq!(
        asks.recv().await,
        Some(json!(["OAR001"])),
        "wanted the node asked by the address its session goes by"
    );
}

// A cell starts another lane, or one of its lanes ends, while its
// session lives, so an address is asked about again: a hold more
// its node says later crosses by the next minute's keep though
// nothing of the presence changed, and so does the taking back of
// them all.
#[tokio::test(start_paused = true)]
async fn a_list_a_node_moves_or_takes_back_is_said_again_by_the_next_keep() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = dir.path().join("node.sock");
    let one = json!([{"machine": "tern", "held": "aa000001"}]);
    let (book, naming) = watch::channel(Book::Naming(one.clone()));
    let (asked, _asks) = mpsc::unbounded_channel();
    book_node(&node, naming, asked);
    let (skiff, _ends) = hearing_kestrel(dir.path(), node);
    until(&skiff, |store| listed(store) == one).await;

    let two = json!([
        {"machine": "wren", "held": "aa000002"},
        {"machine": "tern", "held": "aa000001"},
    ]);
    book.send(Book::Naming(two.clone()))
        .expect("the node says more");
    tokio::time::advance(KEEP_EVERY).await;
    until(&skiff, |store| listed(store) == two).await;

    book.send(Book::Naming(Value::Null))
        .expect("the node says none");
    tokio::time::advance(KEEP_EVERY).await;
    until(&skiff, |store| listed(store).is_null()).await;
}

/// The next frame of `lines`, kestrel's end as the far end reads it,
/// that is a presence of `0e50` or a patch of one, as its words.
async fn next_of_the_session(lines: &mut FarLines) -> Value {
    let next = async {
        loop {
            let line = lines.next_line().await.expect("the pipe reads");
            let line = line.expect("kestrel's end says more");
            let frame: Value = serde_json::from_str(&line).expect("a frame");
            let said = (frame.get("Presence")).or_else(|| frame.get("Patch"));
            if let Some(said) = said.filter(|said| said["session"] == "0e50") {
                break said.clone();
            }
        }
    };
    (tokio::time::timeout(KEEP_EVERY + PATIENCE, next).await)
        .expect("kestrel's end says its session within a keep")
}

// A working session says its presence every few seconds, and the
// holds its cell started move seldom: the list goes when it moves,
// and a presence said after it for another reason goes without it.
#[tokio::test(start_paused = true)]
async fn the_holds_go_when_they_move_and_not_with_each_presence_after() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = dir.path().join("node.sock");
    let holds = json!([{"machine": "tern", "held": "aa000001"}]);
    let (_book, naming) = watch::channel(Book::Naming(holds.clone()));
    let (asked, _asks) = mpsc::unbounded_channel();
    book_node(&node, naming, asked);
    let (kestrel, starting) = kestrel_addressed(dir.path(), node);
    let (near, far) = tokio::io::duplex(1 << 16);
    let (reading, writing) = tokio::io::split(near);
    let store = kestrel.clone();
    let _kestrel_end = tokio::spawn(async move {
        let link = connection(reading, writing);
        run(store, &realm("kestrel"), link, None, Some(starting)).await
    });
    let (far_reading, mut far_writing) = tokio::io::split(far);
    let opening = [
        Frame::Hello(realm("skiff").hello()),
        Frame::Have {
            messages: Vec::new(),
            living: Some(Vec::new()),
        },
    ];
    says(&mut far_writing, &opening).await;
    let mut lines = BufReader::new(far_reading).lines();
    loop {
        let said = next_of_the_session(&mut lines).await;
        if said.get("started_on").is_some() {
            assert_eq!(
                said["started_on"], holds,
                "wanted the holds as its node said them"
            );
            break;
        }
    }

    kestrel.start_here(
        "0e50",
        json!({"session": "0e50", "addresses": ["OAR001"], "groups": [], "title": "moved"}),
        true,
    );

    let said = next_of_the_session(&mut lines).await;
    assert_eq!(
        said.get("started_on"),
        None,
        "wanted the presence said for its title to go without the holds: {said}"
    );
}
