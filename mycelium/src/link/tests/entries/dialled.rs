//! A session's entries asked of the machine that dialled: which
//! links prove who asks, so that the end hands the ask to its
//! node, and what its refusal over any other says would prove one.
//!
//! Of two machines only one dials. An end that handed entries on
//! only over a link a key let in left the machine that dialled
//! saying none to the other: the person's laptop dials each
//! machine it makes, so no session on one was read a session that
//! runs on the laptop, whatever either node judged.

use super::looser::put_next;
use super::*;

/// How kestrel is linked to skiff as it asks skiff for entries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Linked {
    /// kestrel dialled skiff, let in by a key pinned to its name.
    ByKey,
    /// skiff dialled it by a line of its SSH file that a hand wrote.
    ByAHandsLine,
    /// skiff's program dialled it, a worker, at the place named
    /// kestrel.
    ByAPlace,
    /// skiff's program dialled it, a worker, at a place that isn't
    /// its name, over a way a make of skiff's booked as kestrel.
    ByABookedName,
    /// As `ByABookedName`, no make having booked the name: kestrel
    /// is the first word said over the way.
    ByAProgram,
    /// kestrel dialled skiff, and no key pinned to its name let it
    /// in.
    Unkeyed,
    /// skiff dialled it by a line of the file written from the ways
    /// it holds, which names nothing for that line.
    ByAWaysLine,
}

/// What every link that proved nothing is refused entries with.
const ONLY: &str = "skiff says a session's entries only over a link that proved who asks: a \
                    key pinned to its name, or its own dial of a line of its SSH file or of a \
                    machine it booked or placed; ask from a machine linked so";

/// Skiff, which keeps no record of who made it, linked with
/// kestrel as `linked` says, its node answering each ask for
/// entries and hanging up.
async fn skiff_linked(linked: Linked) -> Skiff {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let starting = steering(dir.path());
    let answers = vec![ENTERING.to_owned(), "\"Ended\"".to_owned()];
    let (asks, left) = reading_node(&starting.node, answers, false);
    let shares = places_in(dir.path());
    let (near, far) = tokio::io::duplex(1 << 16);
    let (reading, writing) = tokio::io::split(near);
    tokio::spawn(async move {
        let end = connection(reading, writing);
        let a_workers = |end: Connection| Connection {
            releases: true,
            worker: true,
            ..end
        };
        let end = match linked {
            Linked::ByKey | Linked::Unkeyed => end,
            Linked::ByAHandsLine => dialled_by_a_line(end),
            Linked::ByAPlace => Connection {
                way: Some("lend kestrel".to_owned()),
                ..a_workers(dialled_by_a_line(end))
            },
            Linked::ByABookedName => Connection {
                named: Some(Arc::new(OnceLock::from("kestrel".to_owned()))),
                booked: Some("kestrel".to_owned()),
                ..a_workers(pinned_over_a_way(end))
            },
            Linked::ByAProgram => a_workers(pinned_over_a_way(end)),
            Linked::ByAWaysLine => Connection {
                lined: Some(dial::Lined::unnamed_of_ways()),
                ..dialled_by_a_line(end)
            },
        };
        let (store, shares, starting) = (Memory::default(), Some(shares), Some(starting));
        if linked == Linked::ByKey {
            let by_key = keyed(member("skiff"), "kestrel");
            run(store, &by_key, end, shares, starting).await
        } else {
            run(store, &member("skiff"), end, shares, starting).await
        }
    });
    let (far_reading, mut far_writing) = tokio::io::split(far);
    let lines = BufReader::new(far_reading).lines();
    let have = Frame::Have {
        messages: Vec::new(),
        living: Some(Vec::new()),
    };
    says(
        &mut far_writing,
        &[Frame::Hello(realm("kestrel").hello()), have],
    )
    .await;
    Skiff {
        lines,
        far: far_writing,
        asks,
        left,
        _dir: dir,
    }
}

/// The frame by which the session `s-kestrel-01` asks, as `ask`,
/// for the entries of `s1`, said looser than strictly fenced where
/// `looser`.
fn a_sessions(ask: u64, looser: bool) -> Value {
    let mut asked = json!({"ask": ask, "asked": {"session": "s1"}, "asker": "s-kestrel-01"});
    if looser {
        asked["looser"] = json!(true);
    }
    json!({ "Entries": asked })
}

/// What skiff's node is put for that session's ask over a link
/// that proved kestrel: as kestrel's, proven, never as its maker's.
fn handed(looser: bool) -> Value {
    let mut asked = json!({"EntriesAs": {
        "from": "kestrel", "asker": "s-kestrel-01", "asked": {"session": "s1"},
        "proven": true,
    }});
    if looser {
        asked["EntriesAs"]["looser"] = json!(true);
    }
    asked
}

// The person's laptop dials each machine it makes by its
// provider's program, and takes in no key of theirs: so its end
// read every such link as proving nothing, and a session on a made
// machine was refused every session that runs on the laptop before
// the laptop's node was asked. A dial of this node's own program
// that held its far end to a name before its hello, the place
// dialled or a name a make booked, proves who asks as a key coming
// in does, and so does its dial of a line of its SSH file: the ask
// goes to its node, which judges what the session is read.
#[tokio::test]
async fn a_sessions_ask_goes_to_the_node_over_a_dial_that_held_its_far_end_to_a_name() {
    for linked in [
        Linked::ByKey,
        Linked::ByAHandsLine,
        Linked::ByAPlace,
        Linked::ByABookedName,
    ] {
        let mut skiff = skiff_linked(linked).await;
        skiff.hears(&a_sessions(1, true)).await;
        assert_eq!(
            put_next(&mut skiff).await,
            handed(true),
            "{linked:?}: wanted its node put the ask as kestrel's session's, said looser"
        );
        let (ask, entered) = skiff.entered().await;
        assert_eq!(ask, 1, "{linked:?}: of the ask that began them");
        assert!(
            entered.get("Failed").is_none(),
            "{linked:?}: wanted what its node answers sent back, got {entered}"
        );
    }
}

// What a dial proves is the machine, and no more: an ask so handed
// on is never said its maker's, which only a key a hand pinned
// and this machine's record of its maker say. So a session that
// runs strictly fenced, which the node reads only what its maker
// vouches for, and the machine's own ask, which the node answers
// its maker alone, are put to the node bare of that word, and a
// worker's own ask is refused here as it was.
#[tokio::test]
async fn an_ask_over_a_dial_is_handed_on_as_no_makers_and_a_workers_own_is_refused() {
    for linked in [Linked::ByAPlace, Linked::ByABookedName] {
        let mut skiff = skiff_linked(linked).await;
        skiff.hears(&a_sessions(1, false)).await;
        assert_eq!(
            put_next(&mut skiff).await,
            handed(false),
            "{linked:?}: wanted a strict session's ask put as kestrel's and no maker's"
        );
        skiff.asked(2).await;
        let own = loop {
            let (ask, entered) = skiff.entered().await;
            if ask == 2 {
                break entered;
            }
        };
        assert_eq!(
            own,
            json!({ "Failed": "skiff says no session's entries for a worker" }),
            "{linked:?}: wanted a worker's own ask refused as before"
        );
        assert_eq!(
            skiff.node_asked(),
            [Value::Null; 0],
            "{linked:?}: and its node asked nothing for it"
        );
    }
    let mut skiff = skiff_linked(Linked::ByAHandsLine).await;
    skiff.asked(1).await;
    assert_eq!(
        put_next(&mut skiff).await,
        for_machine("kestrel", false),
        "wanted the own ask of a machine a line reached put as kestrel's and no maker's"
    );
}

// A way no make booked holds its far end to the first name said
// over it, a hello's word, and a line written from the ways this
// node holds to nothing a hand wrote: neither proves who asks, and
// nor does a link that came in by no pinned key. Each is refused
// with its node asked nothing, in words that say what proves a
// link and end on a way, whole in the 240 characters a reader
// shows where the machine's name is 34.
#[tokio::test]
async fn entries_asked_over_a_link_that_proved_nothing_are_refused_in_words_that_end_on_a_way() {
    for linked in [Linked::Unkeyed, Linked::ByAProgram, Linked::ByAWaysLine] {
        let mut skiff = skiff_linked(linked).await;
        skiff.hears(&a_sessions(1, true)).await;
        assert_eq!(
            skiff.entered().await,
            (1, json!({ "Failed": ONLY })),
            "{linked:?}: wanted it refused in words that say what proves a link"
        );
        assert_eq!(
            skiff.node_asked(),
            [Value::Null; 0],
            "{linked:?}: wanted its node asked nothing"
        );
    }
    let longest = ONLY.len() - "skiff".len() + 34;
    assert!(
        longest <= 240,
        "wanted the refusal whole in 240 characters, got {longest}"
    );
}
