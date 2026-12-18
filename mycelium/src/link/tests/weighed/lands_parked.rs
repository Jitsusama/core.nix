//! Whether the machine at the other end of a link lands a session
//! parked, as that end said in its hello: what skiff's end says of
//! it in its own hello, what its node reads of tern off the link,
//! and what tern is never asked where it didn't say so.
//!
//! A session at rest moves with no pi started only where the end
//! of the link it lands through weighs the start that says so as
//! an arrival. An end from before that start reads it as any other
//! start, so the node a session leaves asks first, of the link the
//! carry is handed through, and gives the arrival that shape only
//! on the word. The word is the end's own, of what its build reads:
//! whether the machine's launcher lands one is the machine's to
//! declare.

use super::*;

/// Tern's hello as an end of this build says it, but for the word
/// that it lands a session parked: what an end from before the
/// word says.
fn from_before() -> Hello {
    let mut said = serde_json::to_value(realm("tern").hello()).expect("a hello is JSON");
    let words = said.as_object_mut().expect("a hello is a map");
    assert_eq!(
        words.remove("lands_parked"),
        Some(json!(true)),
        "an end of this build says it lands a session parked"
    );
    serde_json::from_value(said).expect("a hello from before the word reads")
}

/// The session `s1` as its carry's done file names it, and the order
/// of the cell ORCH01 that carries it.
fn carried() -> (crate::carry::Done, crate::carry::Ordered) {
    let one = crate::carry::Done {
        session: "s1".to_owned(),
        started_before: None,
    };
    let ordered = crate::carry::Ordered {
        by: "ORCH01".to_owned(),
        why: "its machine is full".to_owned(),
    };
    (one, ordered)
}

/// The start that lands `s1` of [`CARRIED`] parked on tern from
/// skiff, as the carry [`carried`] says gives it.
fn landing_on_tern() -> Start {
    let (one, ordered) = carried();
    crate::carry::parked_arriving(CARRIED, "skiff", "tern", &one, &ordered)
        .expect("a cell's order, with its reason, rides a parked arrival")
}

/// What skiff's end says to its node as it asks to carry what the
/// node asks of tern, over a link tern dialled and a pinned key
/// proved, tern having said `hello` as it connected.
async fn carry_said_of_tern_saying(hello: Hello) -> Value {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let kept = dir.path().join("worker");
    std::fs::create_dir_all(&kept).expect("its folder");
    let declared = serde_json::to_vec(&declares(true)).expect("a declaration");
    std::fs::write(kept.join("declared.json"), declared).expect("what it declares");
    let starting = Starting {
        asking: Some(Asking::Dialled),
        ..steering(&kept)
    };
    let mut asks = standing_node(&starting.node);
    let shares = places_in(&kept);
    std::fs::create_dir_all(&shares.state).expect("its state");
    let (near, far_end) = tokio::io::duplex(1 << 16);
    let (reading, writing) = tokio::io::split(near);
    let _end = tokio::spawn(async move {
        let end = connection(reading, writing);
        let (store, shares, starting) = (Memory::default(), Some(shares), Some(starting));
        let proven = keyed(member("skiff"), "tern");
        run(store, &proven, end, shares, starting).await
    });
    let (_far_reading, mut far_writing) = tokio::io::split(far_end);
    let have = Frame::Have {
        messages: Vec::new(),
        living: Some(Vec::new()),
    };
    let opening = [
        Frame::Hello(hello),
        have,
        tern_declaring(Some(declares(true))),
    ];
    says(&mut far_writing, &opening).await;
    loop {
        let asked = tokio::time::timeout(PATIENCE, asks.recv()).await;
        let asked = asked.expect("its node is asked in time");
        let asked = asked.expect("the node hears on");
        if asked.get("Carry").is_some() {
            return asked;
        }
    }
}

// The wire's owner gave the word: an end says in its hello that
// it weighs an arrival that lands parked as an arrival, under
// `lands_parked`, by its build alone, and a hello that leaves the
// word out is read as saying it lands none so.
#[test]
fn an_end_says_in_its_hello_that_it_lands_a_session_parked() {
    let said = serde_json::to_value(realm("skiff").hello()).expect("a hello is JSON");
    assert_eq!(
        said["lands_parked"],
        json!(true),
        "an end of this build says so: {said}"
    );
    let read = serde_json::to_value(from_before()).expect("a hello is JSON");
    assert_eq!(
        read["lands_parked"],
        json!(false),
        "and a hello from before the word is read as saying none of it: {read}"
    );
}

// A node asks a machine through a link it keeps in its own process
// or through the end of one that machine dialled. Kept in its own
// process, the link's end heard the hello itself, so the node reads
// the word off that link for as long as it stands.
#[tokio::test]
async fn a_node_reads_off_a_link_it_keeps_whether_the_machine_it_reaches_lands_parked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let hello = realm("tern").hello();
    let (_lines, _far_writing, asks) = skiff_asking_tern(dir.path(), hello).await;
    assert!(
        asks.lands_parked("tern"),
        "tern said it lands a session parked as it connected"
    );
    assert!(
        !asks.lands_parked("osprey"),
        "and a machine no link reaches said nothing"
    );
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (_lines, _far_writing, asks) = skiff_asking_tern(dir.path(), from_before()).await;
    assert!(
        !asks.lands_parked("tern"),
        "a machine whose hello left the word out lands none parked"
    );
}

// The end of a link the other machine dialled runs apart from its
// node, which heard no hello: it says the word for that machine as
// it asks to carry the node's asks of it, and only where that
// machine said it, so an end that said it of every link, or of
// none, is caught.
#[tokio::test]
async fn an_end_tells_its_node_a_machine_lands_parked_only_where_that_machine_said_so() {
    let said = carry_said_of_tern_saying(realm("tern").hello()).await;
    assert_eq!(said["Carry"]["machine"], "tern", "of the machine admitted");
    assert_eq!(
        said["Carry"]["lands_parked"], true,
        "tern said it, so its link says so to its node: {said}"
    );
    let said = carry_said_of_tern_saying(from_before()).await;
    assert_eq!(
        said["Carry"]["lands_parked"], false,
        "tern left the word out, so its link says it lands none parked: {said}"
    );
}

// The node asks first, and a link that took a machine's asks since
// may reach a node from before the start: an end that never said
// the word is sent no arrival that lands parked, and its asker is
// told so before anything starts, in the words it tells a build
// from before an ask by. The waking arrival of the same carry
// crosses as it did.
#[tokio::test]
async fn an_end_that_never_said_it_lands_a_session_parked_is_asked_no_parked_arrival() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut lines, mut far_writing, asks) = skiff_asking_tern(dir.path(), from_before()).await;
    assert_eq!(
        asks.ask("tern", landing_on_tern()).await,
        Ok(Err(
            "tern's mycelium is too old to land a session parked".to_owned()
        )),
        "refused here, with nothing sent"
    );
    let (one, ordered) = carried();
    let waking = crate::carry::arriving(CARRIED, "skiff", "tern", &one, Some(&ordered));
    let asking = tokio::spawn({
        let (asks, waking) = (asks.clone(), waking.clone());
        async move { asks.ask("tern", waking).await }
    });
    let heard = heard_until(&mut lines, |frame| matches!(frame, Frame::Start { .. })).await;
    let crossed: Vec<_> = heard
        .iter()
        .filter_map(|frame| match frame {
            Frame::Start { start, .. } => Some(start.command.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(
        crossed,
        [waking.command],
        "only the waking arrival crossed: {heard:?}"
    );
    asking.abort();
    drop(far_writing.shutdown().await);

    // An end that said the word is sent the parked arrival whole.
    let dir = tempfile::tempdir().expect("a temporary folder");
    let hello = realm("tern").hello();
    let (mut lines, mut far_writing, asks) = skiff_asking_tern(dir.path(), hello).await;
    let asking = tokio::spawn({
        let asks = asks.clone();
        async move { asks.ask("tern", landing_on_tern()).await }
    });
    let heard = heard_until(&mut lines, |frame| matches!(frame, Frame::Start { .. })).await;
    let crossed = heard.iter().any(
        |frame| matches!(frame, Frame::Start { start, .. } if start.command == landing_on_tern().command),
    );
    assert!(crossed, "the parked arrival crossed: {heard:?}");
    asking.abort();
    drop(far_writing.shutdown().await);
}
