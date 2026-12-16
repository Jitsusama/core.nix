//! What an end does with a bidding the other end tells, over a link
//! run whole: asks its node to keep one a proven machine or the
//! machine that made this one told, and gives its node none a worker,
//! a machine no key proved, a machine this one made or any other
//! over a link it dialled tells.

use super::*;

/// Whether no ask that waits at the socket of the node behind
/// `listener` brings a bidding: each that waits now is read and
/// answered that this node answers none such, and none is waited
/// for. Asked once the log has said why the end let a bidding go,
/// which it says only of one it gave its node nothing of.
async fn bidden_nothing(listener: &UnixListener) -> bool {
    loop {
        let called = tokio::select! {
            biased;
            call = listener.accept() => Some(call),
            () = std::future::ready(()) => None,
        };
        let Some(call) = called else {
            return true;
        };
        let (stream, _) = call.expect("the node takes the call");
        let (reading, mut writing) = stream.into_split();
        let mut lines = BufReader::new(reading).lines();
        let line = tokio::time::timeout(PATIENCE, lines.next_line())
            .await
            .expect("the ask is read in time")
            .expect("the ask is read");
        let asked: Value =
            serde_json::from_str(&line.expect("an ask is said")).expect("an ask is JSON");
        if asked.get("Bidden").is_some() {
            return false;
        }
        let other = json!({"Err": "a node of these cases answers a bidding alone"});
        // Its asker may have hung up by now.
        let _ = writing.write_all(format!("{other}\n").as_bytes()).await;
    }
}

// A machine a key proved, over a link this machine's node dialled and
// so keeps, tells a bidding: the node is asked to keep it as one that
// machine told, whole as it was told.
#[tokio::test]
async fn a_link_its_node_keeps_asks_the_node_to_keep_a_bidding_a_proven_machine_told() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let listener = UnixListener::bind(dir.path().join("node.sock")).expect("the node listens");
    let linked = Linked {
        tern: Tern::Proven,
        kept: true,
    };
    let _tern = tern_tells_skiff(dir.path(), &linked, a_bidding("o/r#7")).await;
    let kept = json!({"Ok": {"Bidding": a_bidding("o/r#7")}});
    assert_eq!(
        bidden_next(&listener, &kept).await,
        json!({"Bidden": {"from": "tern", "bidding": a_bidding("o/r#7")}}),
        "what skiff's node is asked"
    );
}

// A worker speaks for its own sessions and never for the person, a
// machine no key proved is whoever it says it is, and a machine this
// one made holds what its sessions hold: a bidding any of them tells
// reaches no node, and the log says which it was. Nor does one past
// its bound from a machine that is believed: the next its node is
// asked to keep is the one that machine told after it.
#[tokio::test]
async fn a_bidding_a_worker_or_a_machine_no_key_proved_tells_reaches_no_node() {
    let linked = |tern: Tern| Linked { tern, kept: true };
    let (told, long) = (a_bidding("o/r#8"), a_bidding(&"r".repeat(LONGEST)));
    let cases = [
        (Tern::Unproved, &told, "over a link its key didn't prove"),
        (
            Tern::Worker,
            &told,
            "which is taken only over a link whose two ends",
        ),
        (
            Tern::Made,
            &told,
            "which is taken from no machine this one made",
        ),
        (Tern::Proven, &long, "longer than 4096 bytes"),
    ];
    for (tern, told, why) in cases {
        let linked = linked(tern);
        let dir = tempfile::tempdir().expect("a temporary folder");
        let listener = UnixListener::bind(dir.path().join("node.sock")).expect("the node listens");
        let before = crate::lines::said_holding("tern told a bidding").len();
        let mut skiff = tern_tells_skiff(dir.path(), &linked, told.clone()).await;
        let said = said_of("tern told a bidding", before + 1).await;
        assert!(
            said.last().is_some_and(|line| line.contains(why)),
            "the line said of it, which holds {why:?}: {said:?}"
        );
        if tern != Tern::Proven {
            assert!(
                bidden_nothing(&listener).await,
                "the node was asked to keep it, the log having said {why:?}"
            );
            continue;
        }
        let after = Frame::Bidding {
            bidding: a_bidding("o/r#13"),
        };
        send(&mut Counted::new(&mut skiff.tern, 0), &after)
            .await
            .expect("tern speaks");
        let kept = json!({"Ok": {"Bidding": a_bidding("o/r#13")}});
        assert_eq!(
            bidden_next(&listener, &kept).await,
            json!({"Bidden": {"from": "tern", "bidding": a_bidding("o/r#13")}}),
            "the next skiff's node is asked to keep, the log having said {why:?}"
        );
    }
}

// The way an end came in by says whether it made the other machine,
// and neither hello's word of what it shows changes that: one such a
// machine tells is refused as a made machine's where the two tell
// each other no carries too.
#[tokio::test]
async fn a_bidding_a_machine_this_one_made_tells_is_refused_as_that_whatever_its_hello_shows() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let listener = UnixListener::bind(dir.path().join("node.sock")).expect("the node listens");
    let linked = Linked {
        tern: Tern::Made,
        kept: true,
    };
    let unshown = Hello {
        shows: false,
        ..tern_hello()
    };
    let before = crate::lines::said_holding("tern told a bidding").len();
    let mut skiff = skiff_linked(dir.path(), &linked, unshown, starts::Asks::default()).await;
    let told = Frame::Bidding {
        bidding: a_bidding("o/r#11"),
    };
    send(&mut Counted::new(&mut skiff.tern, 0), &told)
        .await
        .expect("tern speaks");
    let said = said_of("tern told a bidding", before + 1).await;
    let why = "which is taken from no machine this one made";
    assert!(
        said.last().is_some_and(|line| line.contains(why)),
        "the line said of it, which holds {why:?}: {said:?}"
    );
    assert!(
        bidden_nothing(&listener).await,
        "the node was asked to keep one a made machine told"
    );
}

// A link the other machine dialled runs apart from this machine's
// node, which takes a bidding from such an end only where that
// machine made this one: one a machine that made nothing here told
// over it is let go, and said so once however many are told.
#[tokio::test]
async fn a_bidding_told_over_a_link_the_other_machine_dialled_is_let_go_and_said_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let linked = Linked {
        tern: Tern::Proven,
        kept: false,
    };
    let mut skiff = tern_tells_skiff(dir.path(), &linked, a_bidding("o/r#9")).await;
    let again = Frame::Bidding {
        bidding: a_bidding("o/r#10"),
    };
    let sentinel = Frame::Bidding {
        bidding: json!("unread by a node, and told last"),
    };
    let presence = Frame::presence("tern01".to_owned(), json!({"session": "tern01"}));
    for frame in [&again, &sentinel, &presence] {
        send(&mut Counted::new(&mut skiff.tern, 0), frame)
            .await
            .expect("tern speaks");
    }
    let said = said_of("tern told a bidding", 1).await;
    // Heard in the order told, so once skiff keeps tern's next word,
    // its session, all three were.
    let kept = tokio::time::timeout(PATIENCE, async {
        while !(skiff.store.presences().iter()).any(|one| one.session == "tern01") {
            tokio::time::sleep(Duration::from_millis(2)).await;
        }
    });
    assert!(
        kept.await.is_ok(),
        "skiff kept the session tern said after its biddings, in time"
    );
    assert_eq!(
        crate::lines::said_holding("tern told a bidding"),
        said,
        "what is said of three told is what was said of the first"
    );
    assert_eq!(
        said,
        [
            "mycelium: tern told a bidding over a link it dialled, which is taken only from \
             the machine that made this one, so it is dropped"
        ],
        "the one line"
    );
}

// The person bids at the machine their worker machines are made
// from, which dials each: a worker's end of that link runs apart from
// its node, and asks it at its socket to keep what that machine
// told, whole and under its name, as an end the node keeps does.
#[tokio::test]
async fn a_link_the_machine_that_made_this_one_dialled_asks_the_node_to_keep_what_it_told() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let listener = UnixListener::bind(dir.path().join("node.sock")).expect("the node listens");
    let linked = Linked {
        tern: Tern::Maker,
        kept: false,
    };
    let _tern = tern_tells_skiff(dir.path(), &linked, a_bidding("o/r#12")).await;
    let kept = json!({"Ok": {"Bidding": a_bidding("o/r#12")}});
    assert_eq!(
        bidden_next(&listener, &kept).await,
        json!({"Bidden": {"from": "tern", "bidding": a_bidding("o/r#12")}}),
        "what skiff's node is asked"
    );
}
